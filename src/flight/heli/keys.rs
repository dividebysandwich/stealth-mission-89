//! Keyboard flying (`FlightControls::keys_fly`), the way Gunship 2000 flew: a key held sets an
//! attitude or a rate, released the helicopter settles by itself, so taps never add up.
//!
//! - Cyclic: left and right bank it (up to `BANK` at full deflection); released it rolls level,
//!   and slow it stops drifting sideways. Forward and back pitch it from the attitude that holds
//!   the speed (up to `PITCH` either way); released it holds the speed it has then (slower than
//!   `STOP_KNOTS`: a hover).
//! - Pedals: turn the nose at a rate (up to `YAW_RATE`), the torque taken out (no pedal to hold
//!   against the collective); released, slow, the turn stops; at speed the turns coordinate.
//! - Collective keys (and the gamepad's triggers): climb or descend (up to `CLIMB`, the descent
//!   slowing near the ground for a soft touchdown); released it holds the altitude; on the ground
//!   the collective goes down. Out of fuel they move the collective as before (autorotation),
//!   and an analog lever (a HOTAS throttle, the VR lever) sets it as always.
//!
//! On the ground the cyclic and the pedals are the keys' as they are.

use bevy::prelude::*;

use super::{Aircraft, COLLECTIVE_RATE, FlightControls, G, KNOT, Rotor, collective, smoothstep};

/// Bank and pitch from the speed's attitude at full deflection (rad).
const BANK: f32 = 0.7;
const PITCH: f32 = 0.35;
/// Yaw rate at full pedal (rad/s), the UH-60's (the others' by their pedals).
const YAW_RATE: f32 = 0.9;
/// Climb and descent at full collective (ft/s), and the descent near the ground: this much on
/// it, rising this much per foot above it.
const CLIMB: f32 = 25.0;
const SINK_GROUND: f32 = 5.0;
const SINK_PER_FT: f32 = 0.2;
/// Released slower than this (knots over the ground), the cyclic holds a hover.
const STOP_KNOTS: f32 = 4.0;
/// How quickly the attitude follows (natural frequency rad/s, damping ratio): the UH-60's, the
/// others' by their cyclic (a scout snappier, a Chinook heavier).
const PITCH_WN: f32 = 3.0;
const ROLL_WN: f32 = 4.0;
const ZETA: f32 = 0.9;

/// What the keys released hold.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(in crate::flight) struct Hold {
    /// Ground speed along the heading (ft/s); none while a pitch key is held.
    speed: Option<f32>,
    /// Altitude (ft); none while a collective key is held.
    alt: Option<f32>,
    /// The speed hold's integrator (rad of pitch).
    pitch_i: f32,
    /// The collective's integrator: off the hover collective's.
    coll_i: f32,
}

/// The fastest the collective moves (percent per second).
const LEVER_RATE: f32 = 150.0;

/// The cyclic (roll, pitch), pedals and collective (0..1, also into `set_thrust`) the keys ask
/// for.
pub(super) fn fly(
    a: &mut Aircraft,
    r: &Rotor,
    controls: &FlightControls,
    dt: f32,
) -> (f32, f32, f32, f32) {
    // Taking over in the air (from the lever, the autopilot): the collective where it is.
    let mut hold = a.heli.keys.unwrap_or(Hold {
        coll_i: if a.on_ground { 0.0 } else { a.set_thrust / 100.0 - r.hover_collective() },
        ..default()
    });
    let vel = a.heli.vel;
    let rates = a.heli.rates;
    let up = controls.collective_rate.clamp(-1.0, 1.0);

    // --- collective: a climb rate, released the altitude
    // (An analog lever in hand, or out of fuel, the collective is moved as before.)
    let c = if a.fuel <= 0.0 || controls.throttle.is_some() {
        hold.alt = None;
        hold.coll_i = a.set_thrust / 100.0 - r.hover_collective();
        collective(a, controls, dt)
    } else if a.on_ground && up <= 0.0 {
        hold.alt = None;
        hold.coll_i = 0.0;
        a.set_thrust = (a.set_thrust - COLLECTIVE_RATE * dt).max(0.0);
        a.set_thrust / 100.0
    } else {
        let climb = if up != 0.0 {
            hold.alt = None;
            let height = (a.altitude - a.ground_altitude).max(0.0);
            up * if up > 0.0 { CLIMB } else { (SINK_GROUND + SINK_PER_FT * height).min(CLIMB) }
        } else {
            // Released climbing or sinking: the altitude it comes to a stop at.
            let alt = *hold.alt.get_or_insert(a.altitude + 0.6 * vel.y);
            (0.5 * (alt - a.altitude)).clamp(-15.0, 15.0)
        };
        // The hover collective, what the inflow takes at this climb rate, and the error.
        let err = climb - vel.y;
        // (On the ground the lever comes up at its pace until it lifts.)
        hold.coll_i =
            if a.on_ground { 0.0 } else { (hold.coll_i + 0.003 * err * dt).clamp(-0.6, 0.5) };
        let ff = r.heave_damping * climb / (G * r.thrust_slope);
        let hc = r.hover_collective();
        let want = (hc + hold.coll_i + ff + 0.03 * err).clamp(hc - 0.45, hc + 0.4).clamp(0.0, 1.0);
        let step = LEVER_RATE * dt;
        a.set_thrust =
            (a.set_thrust + (want * 100.0 - a.set_thrust).clamp(-step, step)).clamp(0.0, 100.0);
        a.set_thrust / 100.0
    };

    if a.on_ground {
        hold.speed = None;
        hold.pitch_i = 0.0;
        a.heli.keys = Some(hold);
        return (controls.roll, controls.pitch, controls.yaw, c);
    }

    let (h, p, b) = a.euler();
    let vb = a.orientation.inverse() * (vel - a.wind);
    let fwd = Vec3::new(h.sin(), 0.0, -h.cos());
    let along = vel.dot(fwd);
    let across = vel.dot(Vec3::new(h.cos(), 0.0, h.sin()));
    // Turns by bank at speed, on the pedals slow.
    let fast = smoothstep(25.0, 50.0, along / KNOT);

    // --- pitch: the attitude whose thrust balances the drag at this airspeed, the keys tilting
    // it, released the speed held
    let air = -vb.z;
    let trim = -((r.drag_linear * air + r.drag.z * air * air.abs()) / G).atan();
    let pitch_cmd = if controls.pitch != 0.0 {
        hold.speed = None;
        trim + controls.pitch * PITCH
    } else {
        let speed =
            *hold.speed.get_or_insert(if along.abs() < STOP_KNOTS * KNOT { 0.0 } else { along });
        let err = along - speed;
        hold.pitch_i = (hold.pitch_i + 0.0015 * err * dt).clamp(-0.1, 0.1);
        (trim + hold.pitch_i + 0.012 * err).clamp(-0.3, 0.2)
    };

    // --- bank: the keys', released level (slow, against the drift sideways)
    let bank_cmd = if controls.roll != 0.0 {
        controls.roll * BANK
    } else {
        (-0.015 * across * (1.0 - fast)).clamp(-0.25, 0.25)
    };

    // The cyclic onto the attitude, as a second-order response over the SAS's own damping, the
    // flapback and the roll away from sideways drift taken out.
    let nr2 = (a.heli.nr * a.heli.nr).max(0.25);
    let uh60 = Rotor::UH60;
    let pitch_wn = PITCH_WN * (r.pitch_accel / uh60.pitch_accel).sqrt();
    let roll_wn = ROLL_WN * (r.roll_accel / uh60.roll_accel).sqrt();
    let pitch = (pitch_wn * pitch_wn * (pitch_cmd - p)
        - (2.0 * ZETA * pitch_wn - r.sas.x) * rates.x
        - r.flapback * air)
        / (r.pitch_accel * nr2);
    let roll = (roll_wn * roll_wn * (bank_cmd - b)
        + (2.0 * ZETA * roll_wn - r.sas.z) * rates.z
        + r.dihedral * vb.x)
        / (r.roll_accel * nr2);

    // --- pedals: the torque taken out; slow a yaw rate (none released), at speed the keys' plus
    // the sideslip out
    let torque = -r.torque_yaw * (a.heli.torque - r.torque_rigging) / r.pedal_accel;
    let target = -controls.yaw * YAW_RATE * r.pedal_accel / uh60.pedal_accel;
    let rate = -(5.0 * (target - rates.y) + r.sas.y * rates.y) / (r.pedal_accel * nr2);
    let pedal = torque + (1.0 - fast) * rate + fast * (controls.yaw + 0.04 * vb.x);

    a.heli.keys = Some(hold);
    (roll, pitch, pedal, c)
}
