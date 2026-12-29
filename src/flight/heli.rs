//! Helicopter flight model (UH-60A): the main rotor's thrust along the mast, set by the
//! collective (the throttle controls), tilted by the cyclic (the stick); the pedals (rudder)
//! against the rotor's torque.
//!
//! - Thrust: linear in the collective, times rotor speed squared, with translational lift
//!   (more thrust once the rotor flies into clean air, 12..30 kt) and ground effect (within about
//!   one rotor diameter of the ground). The inflow damps the speed along the mast: climbs and
//!   descents, and at speed the disc tilted forward loses thrust (more collective to hold the
//!   altitude), tilted back gains it.
//! - Rotation: the cyclic and pedals command angular accelerations; a stability augmentation
//!   damps the rates but holds no attitude (released, the helicopter stays where it was left
//!   and drifts). Flapback pitches the nose up with forward speed and rolls away from sideways
//!   drift; the tail fin weathervanes the nose into the wind with speed, so turns coordinate.
//! - Speed: past about 140 kt the retreating blade stalls: thrust falls away (full collective no
//!   longer holds the altitude), the nose pitches up and rolls left.
//! - Torque: grows with the collective (less in translational lift); its reaction yaws the nose
//!   right (the rotor turns anticlockwise seen from above) beyond the tail rotor's rigging, so
//!   raising the collective needs left pedal. Past the torque limit the rotor speed droops. Out
//!   of fuel, the rotor keeps turning only in a descent with the collective down.
//! - Autopilot (`Aircraft::autopilot`): flies to the waypoint at the speed it was engaged at
//!   (within `AP_KNOTS`) and holds the altitude it was engaged at with the collective; slow, it
//!   turns on the pedals before it picks up speed. The cyclic, the collective keys or the lever
//!   moved take it out.
//! - Auto-hover (`engage_hover`, at most `HOVER_KNOTS`): the autopilot holds the heading and
//!   the altitude and flies back over the spot where it was engaged, at walking pace.
//! - Keyboard flying (`FlightControls::keys_fly`, `keys`): a key held sets an attitude, a turn
//!   rate or a climb rate; released the helicopter levels, holds its speed, heading and altitude.
//! - Ground: wheels anywhere flat; touching down too hard, too fast or tilted is a crash (none
//!   with the "no crashes" landing skill). A helicopter needs no runway: the base it lands at is
//!   its whole airfield (`landing_corridor`).
//!
//! Units: feet (= world units), seconds; `vel` is in the Bevy frame (x east, y up, -z north),
//! `rates` in the body frame (x pitch up, y yaw left, z roll left; rad/s).

use bevy::prelude::*;

mod keys;
pub(super) mod rotors;

use super::{
    Aircraft, FlightConstants, FlightControls, FlightEnd, Theater, WorldPos, bam, bevy_to_wu,
    ground_contact, stick_released, wu_to_bevy,
};

const G: f32 = 32.174;
/// ft/s per knot (`Aircraft::velocity` is knots * 27 = ft/s * 16).
const KNOT: f32 = 27.0 / 16.0;
/// Rotor revolutions per second drawn at 100% rotor speed (the AI helicopters' rate).
pub(super) const DRAWN_REVS: f32 = 0.94;

/// Rotor and airframe constants.
#[derive(Debug, Clone, Copy)]
pub struct Rotor {
    /// Thrust to weight at flat pitch and its rise to full collective (out of ground effect,
    /// no wind, 100% rotor speed): hovers at about 0.58 collective.
    pub thrust_flat: f32,
    pub thrust_slope: f32,
    /// Translational lift: thrust gained, between these airspeeds (knots).
    pub etl_gain: f32,
    pub etl_knots: (f32, f32),
    /// Ground effect: thrust gained on the ground, fading out by this wheel height (wu, about
    /// one rotor diameter as drawn).
    pub ge_gain: f32,
    pub ge_height: f32,
    /// Damping of the speed along the mast (1/s): the climb and descent rates, and the thrust
    /// lost pitching forward at speed.
    pub heave_damping: f32,
    /// Angular accelerations at full cyclic, full pedal (rad/s^2).
    pub pitch_accel: f32,
    pub roll_accel: f32,
    pub pedal_accel: f32,
    /// Rate damping of the stability augmentation (1/s): the full cyclic rates are
    /// accel / damping.
    pub sas: Vec3,
    /// Flapback: nose-up per ft/s forward, roll away per ft/s sideways (rad/s^2).
    pub flapback: f32,
    pub dihedral: f32,
    /// Retreating blade stall: between these airspeeds (knots) the blade going back (on the
    /// left) stalls, losing this fraction of the thrust at the upper one, pitching the nose up
    /// and rolling left (rad/s^2 there). Past the lower one full collective no longer holds the
    /// altitude: the maximum level speed.
    pub stall_knots: (f32, f32),
    pub stall_loss: f32,
    pub stall_pitch: f32,
    pub stall_roll: f32,
    /// Torque reaction: yaw (nose right) per torque fraction beyond the tail rotor's rigging.
    pub torque_yaw: f32,
    pub torque_rigging: f32,
    /// Torque at flat pitch and its rise to full collective; the torque limit (fractions).
    pub torque_flat: f32,
    pub torque_slope: f32,
    pub torque_limit: f32,
    /// Tail fin: yaw towards sideways airflow per ft/s, at speed (rad/s^2).
    pub weathervane: f32,
    /// Drag: linear (1/s) and quadratic (1/ft) along the body axes (x side, z fore-aft).
    pub drag_linear: f32,
    pub drag: Vec3,
    /// Rotor speed response time (s).
    pub rotor_lag: f32,
    /// Fuel burnt at 100% torque (lb/s).
    pub fuel_burn: f32,
    /// Touchdown limits (easy landing skill; realistic takes 3/4): sink rate (ft/s), pitch or
    /// bank (rad), ground speed (kt).
    pub max_sink: f32,
    pub max_tilt: f32,
    pub max_knots: f32,
    /// Retractable wheels (else fixed gear): lowered they add this fraction to the fore-aft
    /// drag, and touching down with them up wrecks the helicopter.
    pub retract_gear: Option<f32>,
}

impl Rotor {
    pub const UH60: Rotor = Rotor {
        thrust_flat: 0.38,
        thrust_slope: 1.07,
        etl_gain: 0.15,
        etl_knots: (12.0, 30.0),
        ge_gain: 0.12,
        ge_height: 34.0,
        heave_damping: 0.3,
        pitch_accel: 2.2,
        roll_accel: 5.0,
        pedal_accel: 2.4,
        sas: Vec3::new(4.0, 2.2, 5.0),
        flapback: 0.002,
        dihedral: 0.004,
        stall_knots: (140.0, 190.0),
        stall_loss: 0.35,
        stall_pitch: 1.2,
        stall_roll: 1.5,
        torque_yaw: 1.2,
        torque_rigging: 0.55,
        torque_flat: 0.12,
        torque_slope: 0.88,
        torque_limit: 1.05,
        weathervane: 0.025,
        drag_linear: 0.01,
        drag: Vec3::new(4.0e-4, 0.0, 6.0e-5),
        rotor_lag: 1.5,
        fuel_burn: 0.35,
        max_sink: 15.0,
        max_tilt: 0.26,
        max_knots: 45.0,
        retract_gear: None,
    };

    /// AH-1Z: lighter and more powerful for its size, quicker on the cyclic and pedals, a
    /// slimmer fuselage and a stiffer four-blade rotor that stalls later (the level speed tops
    /// out near 180 kt).
    pub const AH1Z: Rotor = Rotor {
        thrust_flat: 0.40,
        thrust_slope: 1.12,
        ge_height: 30.0,
        pitch_accel: 3.0,
        roll_accel: 7.0,
        pedal_accel: 3.0,
        stall_knots: (170.0, 215.0),
        stall_loss: 0.4,
        torque_yaw: 1.0,
        drag: Vec3::new(3.0e-4, 0.0, 4.5e-5),
        rotor_lag: 1.2,
        fuel_burn: 0.3,
        ..Rotor::UH60
    };

    /// RAH-66: the AH-1Z's power on a slimmer, smoother airframe with its wheels tucked away and
    /// a five-blade bearingless rotor that stalls later (the level speed tops out near 195 kt),
    /// but heavier on the cyclic: it rolls and pitches more slowly. The shrouded fan keeps the
    /// pedals as quick.
    pub const RAH66: Rotor = Rotor {
        pitch_accel: 2.6,
        roll_accel: 5.6,
        stall_knots: (190.0, 240.0),
        drag: Vec3::new(2.6e-4, 0.0, 3.3e-5),
        retract_gear: Some(0.12),
        ..Rotor::AH1Z
    };

    /// OH-58D: a light scout with a small four-blade rotor, quicker than the AH-1Z on the
    /// cyclic and the pedals and answering the collective sooner, but draggier with its mast
    /// sight and pylons and stalling earlier (the level speed tops out near 130 kt); a small
    /// turbine that burns little.
    pub const OH58: Rotor = Rotor {
        pitch_accel: 3.6,
        roll_accel: 8.4,
        pedal_accel: 3.7,
        stall_knots: (115.0, 150.0),
        drag: Vec3::new(8.0e-4, 0.0, 1.1e-4),
        rotor_lag: 0.9,
        fuel_burn: 0.11,
        ..Rotor::AH1Z
    };

    /// AH-64D: heavier than the AH-1Z, with its wide stub wings, sponsons and stores draggier,
    /// and slower on the cyclic; the same four-blade rotor stalls earlier (the level speed tops
    /// out near 160 kt); two bigger turbines that burn more.
    pub const AH64: Rotor = Rotor {
        thrust_slope: 1.10,
        pitch_accel: 2.6,
        roll_accel: 6.0,
        pedal_accel: 2.8,
        sas: Vec3::new(4.0, 2.4, 5.2),
        stall_knots: (158.0, 205.0),
        drag: Vec3::new(4.0e-4, 0.0, 5.4e-5),
        rotor_lag: 1.3,
        fuel_burn: 0.36,
        ..Rotor::AH1Z
    };

    /// CH-47: two big three-blade rotors in tandem turning opposite ways, so no torque reaction
    /// to hold with the pedals and no tail fin to weathervane (the long fuselage still does a
    /// little); the pedals yaw it by tilting the rotors apart, the cyclic pitches it by moving
    /// lift between them. Heavy: slower in roll and yaw than the UH-60 and slow to change its
    /// rotor speed; ground effect reaches higher under the wide discs; it cruises fast for its
    /// size (the level speed tops out near 160 kt); two big turbines that burn a lot.
    pub const CH47: Rotor = Rotor {
        etl_gain: 0.12,
        ge_height: 60.0,
        pitch_accel: 1.8,
        roll_accel: 3.4,
        pedal_accel: 1.7,
        sas: Vec3::new(3.6, 1.9, 4.2),
        stall_knots: (160.0, 205.0),
        torque_yaw: 0.0,
        weathervane: 0.012,
        drag: Vec3::new(6.0e-4, 0.0, 6.5e-5),
        rotor_lag: 2.0,
        fuel_burn: 0.85,
        max_knots: 40.0,
        ..Rotor::UH60
    };

    /// MH-60R: the UH-60's rotor on a heavier airframe (sonar, sonobuoys, the radar and stores):
    /// more collective to hover, a little slower on the cyclic, more drag from the pylons and
    /// sponsons (the level speed tops out near 145 kt); the T700-401C turbines burn more.
    pub const MH60R: Rotor = Rotor {
        thrust_flat: 0.36,
        thrust_slope: 1.06,
        pitch_accel: 2.0,
        roll_accel: 4.6,
        stall_knots: (135.0, 185.0),
        drag: Vec3::new(4.4e-4, 0.0, 6.6e-5),
        fuel_burn: 0.40,
        ..Rotor::UH60
    };

    /// Collective that hovers out of ground effect, in still air.
    pub fn hover_collective(&self) -> f32 {
        (1.0 - self.thrust_flat) / self.thrust_slope
    }
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct State {
    /// Velocity (ft/s, Bevy frame).
    vel: Vec3,
    /// Body rates: x pitch up, y yaw left, z roll left (rad/s).
    rates: Vec3,
    /// Rotor speed (1 = 100%).
    pub(super) nr: f32,
    /// Torque (1 = 100%).
    pub(super) torque: f32,
    /// Main rotor angle (rad), as drawn.
    pub(super) angle: f32,
    /// Translational lift 0..1, for the blade slap.
    pub(super) etl: f32,
    /// Auto trim: the pitch and bank (rad) the cyclic was released at.
    trim_hold: (Option<f32>, Option<f32>),
    init: bool,
    /// The autopilot's, while it is engaged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ap: Option<Autopilot>,
    /// What keyboard flying holds, while the keys fly it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keys: Option<keys::Hold>,
    /// The six-degree-of-freedom model's controls.
    #[serde(default)]
    swash: rotors::Swash,
}

/// What a pilot, keys or autopilot, asks of the helicopter's rotation.
#[derive(Debug, Clone, Copy)]
enum Moves {
    /// The cyclic (roll, pitch) and the pedals, -1..1.
    Sticks(Vec3),
    /// Angular accelerations: pitch up, yaw left, roll left (rad/s^2).
    Turn(Vec3),
}

/// Who flies it and how.
struct Hands {
    moves: Moves,
    /// The control faults (roll, pitch stick).
    fault: Vec2,
    /// 0..1.
    collective: f32,
    /// The autopilot does.
    automatic: bool,
}

/// The autopilot's speed and the integrators of its pitch attitude and pedals.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Autopilot {
    /// Speed it flies at (ft/s).
    speed: f32,
    /// The collective lever where it was engaged (none on the keys).
    lever: Option<f32>,
    pitch: f32,
    pedal: f32,
    /// Auto-hover, in place of flying to the waypoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hover: Option<Hover>,
}

/// Auto-hover: the heading it holds and how far it has drifted from the spot where it was
/// engaged (ft, Bevy x and z).
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Hover {
    heading: f32,
    drift: Vec2,
}

impl State {
    pub(super) fn turning() -> Self {
        Self { nr: 1.0, ..default() }
    }

    pub(super) fn velocity(&self) -> Option<Vec3> {
        (self.init && self.vel.length_squared() > 1.0).then(|| self.vel.normalize())
    }
}

fn smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The collective (`set_thrust`, 0..100): an analog lever sets it, the held collective keys or
/// triggers move it.
fn collective(a: &mut Aircraft, controls: &FlightControls, dt: f32) -> f32 {
    if let Some(t) = controls.throttle {
        a.set_thrust = t.clamp(0.0, 1.0) * 100.0;
    } else {
        a.set_thrust =
            (a.set_thrust + controls.collective_rate * COLLECTIVE_RATE * dt).clamp(0.0, 100.0);
    }
    a.set_thrust / 100.0
}

/// Auto trim: trim (stick) per second per rad/s of pitch or roll rate, and per radian off the
/// attitude the cyclic was released at.
const TRIM_GAIN: f32 = 2.5;
const TRIM_HOLD_GAIN: f32 = 2.0;

/// Yaw acceleration the wheels' grip holds against the torque with the full weight on them
/// (rad/s^2).
const WHEEL_YAW_GRIP: f32 = 2.0;

/// Collective travel per second with the keys held (percent).
pub const COLLECTIVE_RATE: f32 = 40.0;

/// Autopilot: the slowest it flies to the waypoint, and how far under the retreating blade
/// stall it stays (knots).
const AP_KNOTS: (f32, f32) = (80.0, 30.0);
/// Cyclic deflection and collective lever travel that take the autopilot out.
const AP_STICK: f32 = 0.06;
const AP_LEVER: f32 = 0.05;

/// Engages the autopilot (airborne only): it holds the altitude and the speed (within
/// `AP_KNOTS`).
pub(super) fn engage_autopilot(a: &mut Aircraft, r: &Rotor) {
    if a.on_ground || !a.heli.init {
        return;
    }
    let knots =
        (a.heli.vel.with_y(0.0).length() / KNOT).clamp(AP_KNOTS.0, r.stall_knots.0 - AP_KNOTS.1);
    // Above 0, which is off.
    a.autopilot_alt = a.view_z().max(1.0);
    a.heli.ap = Some(Autopilot { speed: knots * KNOT, ..default() });
}

/// The autopilot (engaged if it is not) slowing down to a stop, toward an auto-hover.
pub(super) fn slow_down(a: &mut Aircraft, r: &Rotor) {
    if a.heli.ap.is_none() {
        engage_autopilot(a, r);
    }
    if let Some(ap) = a.heli.ap.as_mut()
        && ap.hover.is_none()
    {
        ap.speed = 0.0;
    }
}

/// The autopilot (engaged if it is not, out of the hover) flies to the waypoint at `knots`
/// (the AI pilot's approach to a landing spot, `crew_landing`).
pub(crate) fn fly_at(a: &mut Aircraft, r: &Rotor, knots: f32) {
    if a.heli.ap.is_none_or(|ap| ap.hover.is_some()) {
        engage_autopilot(a, r);
    }
    if let Some(ap) = a.heli.ap.as_mut() {
        ap.speed = knots.max(0.0) * KNOT;
    }
}

/// Auto-hover (engaged if slow enough) over the spot `off` (wu, Bevy x and z) from here: it
/// moves back over it as over the spot it was engaged at. False if too fast to hover.
pub(crate) fn hover_over(a: &mut Aircraft, off: Vec2) -> bool {
    if !a.heli.hovering() && !engage_hover(a) {
        return false;
    }
    if let Some(hv) = a.heli.ap.as_mut().and_then(|ap| ap.hover.as_mut()) {
        hv.drift = -off;
    }
    true
}

/// The AI pilot's lift-off (its pilot in the other seat, `crew_takeoff`): the collective this
/// much over the hover's, until this high (ft) over the ground, where the auto-hover takes it.
const LIFT_COLLECTIVE: f32 = 1.12;
const LIFT_CLEAR: f32 = 6.0;

/// The AI pilot lifts a helicopter off where it stands: the collective a little over the
/// hover's, the cyclic holding it level and the pedals on `heading` (into `c`), until it is clear
/// of the ground and the auto-hover holds it. True once it does (the controls then left alone).
pub(crate) fn lift_off(a: &mut Aircraft, r: &Rotor, heading: f32, c: &mut FlightControls) -> bool {
    if !a.on_ground && a.altitude - a.ground_altitude > LIFT_CLEAR && engage_hover(a) {
        return true;
    }
    a.set_thrust = (r.hover_collective() * LIFT_COLLECTIVE * 100.0).min(100.0);
    let (h, p, b) = a.euler();
    let dh = (h - heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    let rates = a.heli.rates;
    c.yaw = (-6.0 * dh + 1.0 * rates.y).clamp(-1.0, 1.0);
    c.roll = (-2.0 * b + 0.5 * rates.z).clamp(-1.0, 1.0);
    c.pitch = (-2.0 * p - 0.5 * rates.x).clamp(-1.0, 1.0);
    false
}

/// The fastest auto-hover engages at (knots over the ground).
pub const HOVER_KNOTS: f32 = 30.0;
/// Auto-hover: ground speed back towards the spot per foot off it (1/s), and at most (ft/s).
const HOVER_RETURN: f32 = 0.15;
const HOVER_RETURN_MAX: f32 = 8.0;

/// Engages auto-hover (airborne, at most `HOVER_KNOTS`): it holds the heading and the altitude
/// over the spot it was engaged at. False if it is too fast (or on the ground).
pub(super) fn engage_hover(a: &mut Aircraft) -> bool {
    if a.on_ground || !a.heli.init || a.heli.vel.with_y(0.0).length() > HOVER_KNOTS * KNOT {
        return false;
    }
    let (heading, ..) = a.euler();
    a.autopilot_alt = a.view_z().max(1.0);
    let hover = Some(Hover { heading, drift: Vec2::ZERO });
    a.heli.ap = Some(Autopilot { hover, ..default() });
    true
}

impl State {
    /// Auto-hover is engaged.
    pub(super) fn hovering(&self) -> bool {
        self.ap.is_some_and(|ap| ap.hover.is_some())
    }
}

/// The autopilot's cyclic (roll, pitch) and pedals, and its collective into `set_thrust` (0..1
/// returned): towards the waypoint's bearing at its speed, at its altitude.
fn autopilot(a: &mut Aircraft, ap: &mut Autopilot, dt: f32) -> (f32, f32, f32, f32) {
    let (h, p, b) = a.euler();
    let rates = a.heli.rates;
    let vel = a.heli.vel;
    let vb = a.orientation.inverse() * vel;
    let fwd = Vec3::new(h.sin(), 0.0, -h.cos());
    let along = vel.dot(fwd);
    let across = vel.dot(Vec3::new(h.cos(), 0.0, h.sin()));
    let wrap = |x: f32| {
        (x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
    };
    // Flying to the waypoint: its bearing and the speed; hovering: the heading held, and slowly
    // back over the spot (`side` the speed to the right).
    let (e, fast, speed, side) = match &mut ap.hover {
        Some(hv) => {
            hv.drift += Vec2::new(vel.x, vel.z) * dt;
            let back = (-HOVER_RETURN * hv.drift).clamp_length_max(HOVER_RETURN_MAX);
            let back = Vec3::new(back.x, 0.0, back.y);
            (wrap(hv.heading - h), 0.0, back.dot(fwd), back.dot(Vec3::new(h.cos(), 0.0, h.sin())))
        }
        None => {
            let e = wrap(bam(a.waypoint_bearing) - h);
            // Turns by bank at speed, on the pedals slow.
            let fast = smoothstep(25.0, 50.0, along / KNOT);
            // Slow and off the bearing, it turns before it picks up speed.
            (e, fast, ap.speed * fast.max((1.0 - e.abs() / 0.5).clamp(0.0, 1.0)), 0.0)
        }
    };

    // Pitch: the attitude for the speed (its integrator the trim attitude), the cyclic onto it
    // (the stick trim takes out what holds it there, against flapback).
    let err = along - speed;
    ap.pitch = (ap.pitch + 0.0015 * err * dt).clamp(-0.25, 0.1);
    let pitch_cmd = (ap.pitch + 0.006 * err).clamp(-0.3, 0.15);
    a.move_trim(Vec2::new(0.0, 0.8 * (pitch_cmd - p) * dt));
    let pitch = a.stick_trim.y + 3.0 * (pitch_cmd - p) - 1.0 * rates.x;

    // Roll: banked towards the bearing at speed (up to 25 degrees), slow the drift sideways
    // stopped.
    let bank_cmd = (1.5 * e).clamp(-0.44, 0.44) * fast - 0.01 * (across - side) * (1.0 - fast);
    a.move_trim(Vec2::new(0.8 * (bank_cmd - b) * dt, 0.0));
    let roll = a.stick_trim.x + 3.0 * (bank_cmd - b) + 0.5 * rates.z;

    // Pedals: onto the bearing slow, the sideslip out at speed; the integrator takes the torque.
    let yaw_err = (1.0 - fast) * (2.0 * e).clamp(-1.0, 1.0) + fast * 0.04 * vb.x;
    ap.pedal = (ap.pedal + 0.6 * yaw_err * dt).clamp(-0.6, 0.6);
    let pedal = ap.pedal + yaw_err + (1.0 - fast) * rates.y;

    // Collective: the climb rate towards the altitude, the collective integrating it.
    let climb = (0.25 * (a.autopilot_alt - a.view_z())).clamp(-15.0, 15.0);
    let err = climb - vel.y;
    a.set_thrust = (a.set_thrust + 2.0 * err * dt).clamp(0.0, 100.0);
    let c = (a.set_thrust / 100.0 + 0.02 * err).clamp(0.0, 1.0);
    (roll, pitch, pedal, c)
}

/// The controls as the pilot, the keys or the autopilot (moved controls take it out) hold them.
fn hands(a: &mut Aircraft, controls: &FlightControls, r: &Rotor, dt: f32) -> Hands {
    // --- autopilot: the cyclic, the collective keys or the lever moved take it out
    if let Some(ap) = &mut a.heli.ap {
        let lever = controls.throttle.map(|t| t.clamp(0.0, 1.0));
        if ap.lever.is_none() {
            ap.lever = lever;
        }
        let moved = lever.zip(ap.lever).is_some_and(|(l, l0)| (l - l0).abs() > AP_LEVER);
        if controls.roll.abs() > AP_STICK
            || controls.pitch.abs() > AP_STICK
            || controls.collective_rate != 0.0
            || moved
            || a.on_ground
            || a.damage.autopilot_failed
            || !a.autopilot()
        {
            a.autopilot_alt = 0.0;
        }
    }
    if !a.autopilot() {
        a.heli.ap = None;
    }
    let mut ap = a.heli.ap;
    let flown = ap.as_mut().map(|ap| autopilot(a, ap, dt));
    a.heli.ap = ap;
    // Keyboard flying: the keys' attitudes and rates, the helicopter settling released.
    let keyed = (flown.is_none() && controls.keys_fly).then(|| keys::fly(a, r, controls, dt));
    if keyed.is_none() {
        a.heli.keys = None;
    } else {
        a.heli.trim_hold = (None, None);
    }
    let c = match (flown, keyed) {
        (Some((.., c)), _) | (_, Some((_, c))) => c,
        _ => collective(a, controls, dt),
    };

    // --- controls (damaged controls add their bias, jitter while flying)
    // Auto trim: with the cyclic released, the trim takes out the pitch and roll rates, so the
    // attitude stays where it was left (against flapback at speed).
    let (roll_free, pitch_free) = stick_released(controls);
    if a.auto_trim && !a.on_ground && flown.is_none() && keyed.is_none() {
        let (_, p, b) = a.euler();
        let rates = a.heli.rates;
        let hold = &mut a.heli.trim_hold;
        let (p0, b0) = (*hold.0.get_or_insert(p), *hold.1.get_or_insert(b));
        let d = Vec2::new(
            if roll_free { TRIM_GAIN * rates.z - TRIM_HOLD_GAIN * (b - b0) } else { 0.0 },
            if pitch_free { -TRIM_GAIN * rates.x - TRIM_HOLD_GAIN * (p - p0) } else { 0.0 },
        );
        a.move_trim(d * dt);
    }
    if !roll_free || !a.auto_trim || a.on_ground {
        a.heli.trim_hold.1 = None;
    }
    if !pitch_free || !a.auto_trim || a.on_ground {
        a.heli.trim_hold.0 = None;
    }
    let (bias_roll, bias_pitch) = a.damage.control_bias(a.time);
    let moves = match (flown, keyed) {
        (Some((roll, pitch, pedal, _)), _) => {
            Moves::Sticks(Vec3::new(roll, pitch, pedal + controls.yaw))
        }
        (None, Some((moves, _))) => moves,
        (None, None) => Moves::Sticks(Vec3::new(
            controls.roll + a.stick_trim.x,
            controls.pitch + a.stick_trim.y,
            controls.yaw,
        )),
    };
    let fault = Vec2::new(bias_roll, bias_pitch);
    Hands { moves, fault, collective: c, automatic: flown.is_some() }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn step(
    a: &mut Aircraft,
    pos: &mut WorldPos,
    tf: &mut Transform,
    dt: f32,
    controls: &FlightControls,
    k: &FlightConstants,
    r: &Rotor,
    theater: Option<&Theater>,
) {
    a.time += dt;
    if a.ended.is_some() {
        return;
    }
    if !a.heli.init {
        a.heli.init = true;
        a.heli.vel = a.orientation * Vec3::NEG_Z * (a.velocity / 16.0);
        if a.on_ground {
            a.heli.vel = Vec3::ZERO;
        } else {
            // Airborne start: the collective that holds the altitude.
            a.set_thrust = (r.hover_collective() * 100.0).round();
        }
    }
    let hands = hands(a, controls, r, dt);
    let c = hands.collective;
    let (roll, pitch, pedal) = match hands.moves {
        Moves::Sticks(s) => (s.x, s.y, s.z),
        Moves::Turn(t) => {
            // The sticks that turn it so, over the SAS's own damping, with the flapback, the roll
            // away from sideways drift and the torque taken out.
            let nr2 = (a.heli.nr * a.heli.nr).max(0.25);
            let vb = a.orientation.inverse() * (a.heli.vel - a.wind);
            let w = a.heli.rates;
            let torque = -r.torque_yaw * (a.heli.torque - r.torque_rigging) / r.pedal_accel;
            (
                (r.dihedral * vb.x - t.z - r.sas.z * w.z) / (r.roll_accel * nr2),
                (t.x + r.sas.x * w.x + r.flapback * vb.z) / (r.pitch_accel * nr2),
                torque - (t.y + r.sas.y * w.y + r.weathervane * vb.x) / (r.pedal_accel * nr2),
            )
        }
    };
    let (roll, pitch) = (roll + hands.fault.x, pitch + hands.fault.y);
    let (mut roll, mut pitch, pedal) =
        (roll.clamp(-1.0, 1.0), pitch.clamp(-1.0, 1.0), pedal.clamp(-1.0, 1.0));
    if a.damage.stick_jitter > 0.0 && !a.on_ground {
        let j = a.damage.stick_jitter / 126.0;
        roll += rand::random_range(-j..j);
        pitch += rand::random_range(-j..j);
    }

    // --- air data: the rotor and the body meet the moving air (`vel` is over the ground; the
    // hover autopilot holds that against the wind).
    let mut vel = a.heli.vel;
    let mut rates = a.heli.rates;
    let wind = if a.on_ground { Vec3::new(a.wind.x, 0.0, a.wind.z) } else { a.wind };
    let v_air = vel - wind;
    let inv = a.orientation.inverse();
    let vb = inv * v_air;
    let horizontal = Vec3::new(v_air.x, 0.0, v_air.z).length() / KNOT;
    let etl = smoothstep(r.etl_knots.0, r.etl_knots.1, horizontal);
    let height = (a.altitude - a.ground_altitude).max(0.0);
    let ge = 1.0 - (height / r.ge_height).clamp(0.0, 1.0);
    let ge = 1.0 + r.ge_gain * ge * ge;

    // --- engines and rotor speed
    let torque_need = (r.torque_flat + r.torque_slope * c) * (1.0 - 0.18 * etl)
        + 0.25 * smoothstep(110.0, 170.0, horizontal);
    let limit = a.damage.throttle_cap.map_or(r.torque_limit, |cap| r.torque_limit.min(cap / 100.0));
    let nr_target = if a.fuel <= 0.0 {
        // Engines out: the airflow up through a descending rotor keeps it turning, the
        // collective's pitch slows it.
        let up_flow = (-vb.y / 40.0).clamp(0.0, 1.2);
        (0.25 + 0.9 * up_flow - 0.6 * c).clamp(0.0, 1.05)
    } else if torque_need > limit {
        (1.0 - (torque_need - limit) * 1.5).max(0.6)
    } else {
        1.0
    };
    // Engines being started or held back drive it only so fast (`Aircraft::rotor_drive`).
    let nr_target = match a.rotor_drive {
        Some(drive) if a.fuel > 0.0 => nr_target.min(drive),
        _ => nr_target,
    };
    let st = &mut a.heli;
    st.nr += (nr_target - st.nr) * (dt / r.rotor_lag).min(1.0);
    st.torque = if a.fuel <= 0.0 { 0.0 } else { torque_need.min(limit) };
    st.etl = etl;
    let nr2 = st.nr * st.nr;
    st.angle = (st.angle + st.nr * DRAWN_REVS * std::f32::consts::TAU * dt)
        .rem_euclid(std::f32::consts::TAU);
    let torque = st.torque;

    // --- forces (accelerations, ft/s^2)
    let stall = smoothstep(r.stall_knots.0, r.stall_knots.1, v_air.length() / KNOT);
    let thrust = (r.thrust_flat + r.thrust_slope * c).max(0.0)
        * nr2
        * (1.0 + r.etl_gain * etl)
        * ge
        * (1.0 - r.stall_loss * stall);
    let up = a.orientation * Vec3::Y;
    let mut accel_body = Vec3::Y * thrust * G;
    // Drag along the body's side and fore-aft axes.
    accel_body.x -= r.drag_linear * vb.x + r.drag.x * vb.x * vb.x.abs();
    let gear_drag = 1.0 + r.retract_gear.filter(|_| a.gear_down).unwrap_or(0.0);
    accel_body.z -= r.drag_linear * vb.z + r.drag.z * gear_drag * vb.z * vb.z.abs();
    // The inflow: air flowing down through the disc costs thrust, up through it adds some. It
    // damps climbs and descents, and at speed the disc tilted forward meets the air from above:
    // pitching forward sinks unless the collective comes up (a flare lifts).
    accel_body.y -= r.heave_damping * vb.y;
    let mut accel = a.orientation * accel_body - Vec3::Y * G;

    // --- rotation
    let fin = smoothstep(15.0, 60.0, horizontal);
    let pedal_yaw = -r.pedal_accel * pedal * nr2;
    let torque_yaw = -r.torque_yaw * (torque - r.torque_rigging) * nr2;
    let mut rate_dot = Vec3::new(
        r.pitch_accel * pitch * nr2 + r.flapback * (-vb.z) + r.stall_pitch * stall * nr2
            - r.sas.x * rates.x,
        pedal_yaw + torque_yaw + r.weathervane * fin * (-vb.x) - r.sas.y * rates.y,
        -r.roll_accel * roll * nr2 + r.dihedral * vb.x + r.stall_roll * stall * nr2
            - r.sas.z * rates.z,
    );

    // --- ground: the wheels hold it at the ground's slope and stop it sliding
    if a.on_ground {
        let (_, p, b) = a.euler();
        let (p, b) = (p - a.ground_slope.0, b - a.ground_slope.1);
        // Weight on the wheels: what the rotor does not lift.
        let wow = (1.0 - thrust * up.y).clamp(0.0, 1.0);
        rate_dot.x += wow * (-60.0 * p - 12.0 * rates.x);
        rate_dot.z += wow * (60.0 * b - 12.0 * rates.z);
        // The wheels hold the heading against the torque (as much as the weight on them
        // grips: lifting off, the pedals take over); the pedals still turn it slowly. Held and
        // without pedals, a slow turn stops dead.
        let hold = wow * WHEEL_YAW_GRIP;
        let torque_left = torque_yaw - torque_yaw.clamp(-hold, hold);
        rate_dot.y =
            pedal_yaw * (1.0 - 0.8 * wow) + torque_left - r.sas.y * rates.y - wow * 20.0 * rates.y;
        if pedal.abs() < 0.05 && torque_left == 0.0 && (rates.y + rate_dot.y * dt).abs() < 0.05 {
            rates.y = 0.0;
            rate_dot.y = 0.0;
        }
        let flat = Vec3::new(vel.x, 0.0, vel.z);
        let fwd = (a.orientation * Vec3::NEG_Z).with_y(0.0).normalize_or_zero();
        let side = Vec3::new(-fwd.z, 0.0, fwd.x);
        let along = flat.dot(fwd);
        let across = flat.dot(side);
        let roll_friction = if a.brakes { 0.5 } else { 0.03 } * G * wow;
        let side_friction = 0.8 * G * wow;
        let stop = |v: f32, f: f32| if v.abs() <= f * dt { -v / dt } else { -f * v.signum() };
        accel += fwd * stop(along, roll_friction) + side * stop(across, side_friction);
        if accel.y < 0.0 && vel.y <= 0.0 {
            accel.y = 0.0;
        }
    }

    rates += rate_dot * dt;
    a.orientation = (a.orientation * Quat::from_scaled_axis(rates * dt)).normalize();
    vel += accel * dt;
    let (_, _, roll_now) = a.euler();
    a.gees = ((accel + Vec3::Y * G).dot(up) / G * 16.0).clamp(-64.0, 64.0);
    a.roll_input = roll * 126.0;
    a.pitch_input = pitch * 42.0;

    // --- fuel
    if a.fuel > 0.0 {
        let leak = if c > 0.0 { a.damage.fuel_leak / 2.0 } else { 0.0 };
        a.burn((r.fuel_burn * torque + leak) * dt);
        a.fuel = a.fuel.max(0.0);
    }

    // --- integration and the ground
    let prev_alt = a.altitude;
    let was_on_ground = a.on_ground;
    a.altitude += vel.y * dt;
    a.climb_rate = vel.y;
    let (mut east, mut north, _) = bevy_to_wu(pos.0);
    east += (vel.x * dt) as f64;
    north += (-vel.z * dt) as f64;
    // Touchdown: judged before the ground contact rules see it.
    if a.altitude <= a.ground_altitude && prev_alt > a.ground_altitude && !was_on_ground {
        touchdown(a, k, r, vel, roll_now);
    }
    ground_contact(a, k, true, roll_now, prev_alt, east, north, theater, dt);
    if a.on_ground && vel.y < 0.0 {
        vel.y = 0.0;
    }
    a.heli.vel = vel;
    a.heli.rates = rates;
    a.ground_vel = vel;
    // Through the air; on the wheels over the ground (the airspeed reads nothing useful there).
    let speed = if a.on_ground { vel.length() } else { (vel - wind).length() };
    a.velocity = speed * 16.0;
    a.thrust = torque * 100.0;
    a.stall_speed = 0.0;
    a.fpm = 0.0;
    a.trim = 0.0;
    a.lift = 512.0;
    pos.0 = wu_to_bevy(east, north, a.view_z() as f64);
    tf.rotation = a.orientation;
}

/// A hard, fast or tilted touchdown, or one with the retractable wheels up, wrecks the
/// helicopter (not with the "no crashes" skill).
fn touchdown(a: &mut Aircraft, k: &FlightConstants, r: &Rotor, vel: Vec3, roll: f32) {
    if k.landing == 0 && !a.damage.fragile {
        return;
    }
    if r.retract_gear.is_some() && !a.gear_down {
        a.ended = Some(FlightEnd::Crash);
        info!("helicopter crash: touched down with the wheels up");
        return;
    }
    let f = if k.landing >= 2 { 0.75 } else { 1.0 };
    let sink = -vel.y;
    let knots = Vec3::new(vel.x, 0.0, vel.z).length() / KNOT;
    // Tilted against the ground's slope.
    let (_, pitch, _) = a.euler();
    let tilt = (pitch - a.ground_slope.0).abs().max((roll - a.ground_slope.1).abs());
    if sink > r.max_sink * f || tilt > r.max_tilt * f || knots > r.max_knots * f {
        a.ended = Some(FlightEnd::Crash);
        info!(
            "helicopter crash: sink {sink:.0} ft/s, tilt {:.0} deg, {knots:.0} kt",
            tilt.to_degrees()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flies the UH-60A for `secs` (no theater: flat ground at 0, no bases).
    fn fly(
        a: Aircraft,
        secs: f32,
        landing: u8,
        ctl: impl FnMut(&Aircraft, &mut FlightControls),
    ) -> (Aircraft, Vec3) {
        fly_as(FlightConstants::uh60(), a, secs, landing, ctl)
    }

    fn fly_as(
        mut k: FlightConstants,
        mut a: Aircraft,
        secs: f32,
        landing: u8,
        mut ctl: impl FnMut(&Aircraft, &mut FlightControls),
    ) -> (Aircraft, Vec3) {
        k.landing = landing;
        let r = k.heli.unwrap();
        let f = super::super::jsb::airframe(k.fdm.unwrap()).unwrap();
        // (No more than fits in.)
        a.fuel = a.fuel.min(k.fuel);
        let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
        let mut tf = Transform::default();
        let mut c = FlightControls::default();
        let dt = 1.0 / 120.0;
        for _ in 0..(secs / dt) as usize {
            ctl(&a, &mut c);
            rotors::step(&mut a, &mut pos, &mut tf, dt, &c, &k, &r, f, None);
        }
        let (e, n, _) = bevy_to_wu(pos.0);
        let alt = a.altitude;
        (a, Vec3::new(e as f32, alt, n as f32))
    }

    /// A heading either side of north.
    fn wrapped(h: f32) -> f32 {
        if h > std::f32::consts::PI { h - std::f32::consts::TAU } else { h }
    }

    fn hovering(alt: f32) -> Aircraft {
        let mut a = Aircraft::new_on_runway(2400.0);
        a.heli = State::turning();
        a.altitude = alt;
        a.on_ground = false;
        a.has_flown = true;
        a
    }

    /// Holds the heading with the pedals (a pilot's feet), the wings level with the cyclic.
    fn pilot(a: &Aircraft, c: &mut FlightControls, heading: f32) {
        let (h, p, b) = a.euler();
        let mut dh = h - heading;
        if dh > std::f32::consts::PI {
            dh -= std::f32::consts::TAU;
        }
        let rates = a.heli.rates;
        c.yaw = (-6.0 * dh + 1.0 * rates.y).clamp(-1.0, 1.0);
        c.roll = (-2.0 * b + 0.5 * rates.z).clamp(-1.0, 1.0);
        c.pitch = (-2.0 * p - 0.5 * rates.x).clamp(-1.0, 1.0);
    }

    #[test]
    fn hovers_at_the_hover_collective() {
        let hc = Rotor::UH60.hover_collective();
        let (a, p) = fly(hovering(200.0), 10.0, 1, |a, c| {
            c.throttle = Some(hc);
            pilot(a, c, 0.0);
        });
        println!(
            "hover: collective {hc:.2} alt {:.0} climb {:.1} drift {:.0}",
            a.altitude,
            a.climb_rate,
            p.xz().length()
        );
        assert!((0.5..0.66).contains(&hc));
        assert!(a.climb_rate.abs() < 2.0, "climb {}", a.climb_rate);
        assert!(a.knots() < 10.0, "{} kt", a.knots());
        assert!(a.heli.torque > 0.5 && a.heli.torque < 0.9, "torque {}", a.heli.torque);
    }

    #[test]
    fn ground_effect_and_translational_lift() {
        // Climb after 3 s at the hover collective: in ground effect (5 wu up) and out of it.
        let hc = Rotor::UH60.hover_collective();
        let climb = |alt: f32| {
            fly(hovering(alt), 3.0, 0, |a, c| {
                c.throttle = Some(hc);
                pilot(a, c, 0.0);
            })
            .0
            .climb_rate
        };
        let (low, high) = (climb(5.0), climb(300.0));
        println!("climb at the hover collective: 5 wu {low:.1}, 300 wu {high:.1}");
        assert!(low > high + 1.0);
        // At 40 kt the same collective climbs.
        let mut a0 = hovering(300.0);
        a0.velocity = 40.0 * 27.0;
        let (a, _) = fly(a0, 2.0, 1, |a, c| {
            c.throttle = Some(hc);
            pilot(a, c, 0.0);
        });
        println!("at 40 kt: climb {:.1}", a.climb_rate);
        assert!(a.climb_rate > high + 2.0);
    }

    #[test]
    fn torque_yaws_the_nose_right() {
        let hc = Rotor::UH60.hover_collective();
        let (a, _) = fly(hovering(300.0), 3.0, 1, |_, c| c.throttle = Some(hc.min(1.0) + 0.2));
        let (h, ..) = a.euler();
        println!("3 s without pedals, collective up: heading {:.0}", h.to_degrees());
        assert!(h.to_degrees() > 10.0 && h.to_degrees() < 180.0);
        // The pilot's feet hold it.
        let (a, _) = fly(hovering(300.0), 5.0, 1, |a, c| {
            c.throttle = Some(hc + 0.2);
            pilot(a, c, 0.0);
        });
        let (h, ..) = a.euler();
        let h = if h > std::f32::consts::PI { h - std::f32::consts::TAU } else { h };
        assert!(h.to_degrees().abs() < 5.0, "heading {}", h.to_degrees());
    }

    #[test]
    fn rates_damped_but_no_attitude_hold() {
        let hc = Rotor::UH60.hover_collective();
        let mut t = 0.0;
        let (a, _) = fly(hovering(500.0), 3.0, 1, |_, c| {
            t += 1.0 / 120.0;
            c.throttle = Some(hc);
            c.roll = if t < 0.5 { 0.6 } else { 0.0 };
        });
        let (_, _, roll) = a.euler();
        println!(
            "roll after a cyclic pulse {:.0} deg, rate {:.3}",
            roll.to_degrees(),
            a.heli.rates.z
        );
        assert!(a.heli.rates.z.abs() < 0.05);
        assert!(roll.to_degrees() > 5.0, "the bank stays");
    }

    #[test]
    fn forward_flight_speed() {
        // Nose down 10 degrees, the altitude held with the collective.
        let (a, _) = fly(hovering(500.0), 60.0, 1, |a, c| {
            pilot(a, c, 0.0);
            let (_, p, _) = a.euler();
            c.pitch = (-8.0 * (p + 0.17) - 1.0 * a.heli.rates.x).clamp(-1.0, 1.0);
            c.throttle =
                Some((0.6 + (500.0 - a.altitude) * 0.01 - a.climb_rate * 0.02).clamp(0.0, 1.0));
        });
        println!(
            "10 deg nose down: {:.0} kt alt {:.0} pitch {:.1} torque {:.2}",
            a.knots(),
            a.altitude,
            a.euler().1.to_degrees(),
            a.heli.torque
        );
        assert!((100.0..190.0).contains(&a.knots()), "{} kt", a.knots());
    }

    /// Holds a pitch attitude with the cyclic, the altitude with the collective if `hold`.
    fn cruise(a: Aircraft, secs: f32, pitch: f32, hold: Option<f32>, c0: f32) -> (Aircraft, f32) {
        let mut sum = 0.0;
        let mut n = 0.0;
        let (a, _) = fly(a, secs, 1, |a, c| {
            pilot(a, c, 0.0);
            let (_, p, _) = a.euler();
            c.pitch = (-8.0 * (p - pitch) - 1.0 * a.heli.rates.x).clamp(-1.0, 1.0);
            c.throttle = Some(match hold {
                Some(alt) => (c0 + (alt - a.altitude) * 0.01 - a.climb_rate * 0.03).clamp(0.0, 1.0),
                None => c0,
            });
            sum += c.throttle.unwrap();
            n += 1.0;
        });
        (a, sum / n)
    }

    #[test]
    fn pitching_forward_at_speed_takes_collective() {
        // Trimmed at about 80 kt, the altitude held.
        let mut a0 = hovering(1000.0);
        a0.velocity = 80.0 * 27.0;
        let (a, _) = cruise(a0, 30.0, -0.08, Some(1000.0), 0.6);
        let c0 = a.set_thrust / 100.0;
        let (a, trim) = cruise(a, 5.0, -0.08, Some(1000.0), c0);
        // Nose 8 degrees further down, the collective left: it sinks.
        let (sunk, _) = cruise(a.clone(), 4.0, -0.22, None, trim);
        // Held level: more collective.
        let (_, more) = cruise(a.clone(), 10.0, -0.22, Some(a.altitude), trim);
        println!(
            "{:.0} kt collective {trim:.2}; nose down: climb {:.1} ft/s, to hold {more:.2}",
            a.knots(),
            sunk.climb_rate
        );
        assert!(sunk.climb_rate < -8.0, "climb {}", sunk.climb_rate);
        assert!(more > trim + 0.04, "collective {trim} -> {more}");
    }

    /// Cyclic released in cruise: without the auto trim flapback raises the nose, with it the
    /// attitude stays where it was left.
    #[test]
    fn auto_trim_holds_the_attitude() {
        let mut a0 = hovering(2000.0);
        a0.velocity = 120.0 * 27.0;
        let (a, c0) = cruise(a0, 20.0, -0.12, Some(2000.0), 0.6);
        let start = a.euler().1;
        let released = |auto: bool| {
            let mut a = a.clone();
            a.auto_trim = auto;
            let mut highest = f32::MIN;
            let (a, _) = fly(a, 10.0, 1, |a, c| {
                c.pitch = 0.0;
                c.roll = 0.0;
                c.throttle = Some(c0);
                highest = highest.max(a.euler().1);
            });
            (highest, a)
        };
        let ((free, _), (trimmed, a)) = (released(false), released(true));
        println!(
            "{:.0} kt, pitch {:.1}: released, highest {:.1}; auto trim {:.1} (trim {:.2})",
            a.knots(),
            start.to_degrees(),
            free.to_degrees(),
            trimmed.to_degrees(),
            a.stick_trim.y
        );
        assert!(free > start + 0.2, "the nose rose without trim");
        assert!(trimmed < start + 0.06, "{} -> {}", start.to_degrees(), trimmed.to_degrees());
        assert!((a.euler().1 - start).abs() < 0.015, "pitch {}", a.euler().1.to_degrees());
        assert!(a.stick_trim.y < -0.05, "trimmed nose down: {}", a.stick_trim.y);
    }

    #[test]
    fn maximum_level_speed() {
        // Full collective, the nose held down: climbs at 150 kt, past 160 kt the retreating
        // blade stalls and it sinks.
        let full = |deg: f32| {
            let mut a0 = hovering(3000.0);
            a0.velocity = 100.0 * 27.0;
            cruise(a0, 60.0, -deg.to_radians(), None, 1.0).0
        };
        let (fast, faster) = (full(13.0), full(17.0));
        println!(
            "full collective: {:.0} kt climb {:.1}, {:.0} kt climb {:.1}",
            fast.knots(),
            fast.climb_rate,
            faster.knots(),
            faster.climb_rate
        );
        assert!(fast.knots() > 145.0 && fast.climb_rate > 5.0);
        assert!(faster.knots() > 160.0 && faster.climb_rate < -10.0);
    }

    #[test]
    fn lands_anywhere_flat() {
        let hc = Rotor::UH60.hover_collective();
        // Settles onto the ground at 4 ft/s, collective down on contact: stays on its wheels,
        // the flight goes on.
        let (a, _) = fly(hovering(20.0), 20.0, 1, |a, c| {
            let hold = hc - 0.04 + (-4.0 - a.climb_rate) * 0.05;
            c.throttle = Some(if a.on_ground { 0.0 } else { hold.clamp(0.0, 1.0) });
            pilot(a, c, 0.0);
        });
        assert!(a.on_ground && a.ended.is_none(), "{:?} ground {}", a.ended, a.on_ground);
        // Collective down on the ground: it stays there, level.
        let (a, _) = fly(a, 5.0, 1, |_, c| c.throttle = Some(0.0));
        let (_, p, b) = a.euler();
        assert!(a.on_ground && a.ended.is_none());
        assert!(p.abs() < 0.02 && b.abs() < 0.02, "pitch {p} roll {b}");
        // Lifts off again.
        let (a, _) = fly(a, 4.0, 1, |a, c| {
            c.throttle = Some(hc + 0.1);
            pilot(a, c, 0.0);
        });
        assert!(!a.on_ground && a.altitude > 5.0, "alt {}", a.altitude);
    }

    #[test]
    fn holds_its_heading_on_the_ground() {
        // Parked with the rotor turning and the collective down: the wheels hold it still.
        let mut a0 = Aircraft::new_on_runway(2400.0);
        a0.heli = State::turning();
        let (a, _) = fly(a0, 60.0, 1, |_, c| c.throttle = Some(0.0));
        let (h, ..) = a.euler();
        assert!(a.on_ground && a.heli.rates.y.abs() < 1e-6, "yaw rate {}", a.heli.rates.y);
        assert!(wrapped(h).abs() < 0.01, "heading {:.1}", h.to_degrees());
        // The pedals still turn it.
        let (a, _) = fly(a, 3.0, 1, |_, c| {
            c.throttle = Some(0.0);
            c.yaw = 1.0;
        });
        let (h, ..) = a.euler();
        assert!(h.abs() > 0.1, "heading {:.1}", h.to_degrees());
    }

    #[test]
    fn hard_landings_crash() {
        let cases = [
            ("sink", Vec3::new(0.0, -25.0, 0.0), 0.0),
            ("fast", Vec3::new(0.0, -2.0, -100.0), 0.0),
            ("bank", Vec3::new(0.0, -3.0, 0.0), 0.5),
        ];
        for (name, v, bank) in cases {
            for landing in [0, 1] {
                let mut a0 = hovering(0.5);
                a0.orientation = Aircraft::from_euler(0.0, 0.0, bank);
                a0.heli.vel = v;
                a0.heli.init = true;
                let (a, _) = fly(a0, 0.5, landing, |_, c| c.throttle = Some(0.3));
                let crashed = a.ended == Some(FlightEnd::Crash);
                assert_eq!(crashed, landing != 0, "{name} landing skill {landing}");
            }
        }
    }

    #[test]
    fn collective_keys_and_lever() {
        let mut a = hovering(500.0);
        a.set_thrust = 0.0;
        a.heli.init = true;
        let (a, _) = fly(a, 1.0, 1, |_, c| c.collective_rate = 1.0);
        assert!((a.set_thrust - COLLECTIVE_RATE).abs() < 1.0, "{}", a.set_thrust);
        let (a, _) = fly(a, 0.1, 1, |_, c| c.throttle = Some(0.7));
        assert!((a.set_thrust - 70.0).abs() < 0.01);
    }

    #[test]
    fn ah1z_hovers_and_outruns_the_uh60() {
        let r = Rotor::AH1Z;
        let hc = r.hover_collective();
        let (a, _) = fly_as(FlightConstants::ah1z(), hovering(200.0), 10.0, 1, |a, c| {
            c.throttle = Some(hc);
            pilot(a, c, 0.0);
        });
        assert!((0.45..0.6).contains(&hc), "hover collective {hc}");
        assert!(a.climb_rate.abs() < 2.0, "climb {}", a.climb_rate);
        // Full collective, the nose held down: level speed between the UH-60's and 200 kt.
        let full = |deg: f32| {
            let mut a0 = hovering(3000.0);
            a0.velocity = 120.0 * 27.0;
            fly_as(FlightConstants::ah1z(), a0, 60.0, 1, |a, c| {
                pilot(a, c, 0.0);
                let (_, p, _) = a.euler();
                c.pitch = (-8.0 * (p + deg.to_radians()) - 1.0 * a.heli.rates.x).clamp(-1.0, 1.0);
                c.throttle = Some(1.0);
            })
            .0
        };
        let (fast, faster) = (full(14.0), full(19.0));
        println!(
            "AH-1Z full collective: {:.0} kt climb {:.1}, {:.0} kt climb {:.1}",
            fast.knots(),
            fast.climb_rate,
            faster.knots(),
            faster.climb_rate
        );
        assert!(fast.knots() > 160.0 && fast.climb_rate > 0.0);
        assert!(faster.knots() < 230.0 && faster.climb_rate < 0.0);
    }

    /// The AH-64: hovers at a sane collective; its level speed tops out between the UH-60's and
    /// the AH-1Z's (about 150-175 kt at full collective, the nose down 14 degrees).
    #[test]
    fn ah64_hovers_and_tops_out_near_160_kt() {
        let hc = Rotor::AH64.hover_collective();
        assert!((0.45..0.6).contains(&hc), "hover collective {hc}");
        let (a, _) = fly_as(FlightConstants::ah64(), hovering(200.0), 10.0, 1, |a, c| {
            c.throttle = Some(hc);
            pilot(a, c, 0.0);
        });
        assert!(a.climb_rate.abs() < 2.0, "climb {}", a.climb_rate);
        let (fast, faster) = (
            full_collective(FlightConstants::ah64(), 10.0),
            full_collective(FlightConstants::ah64(), 16.0),
        );
        println!(
            "AH-64 full collective: {:.0} kt climb {:.1}, {:.0} kt climb {:.1}",
            fast.knots(),
            fast.climb_rate,
            faster.knots(),
            faster.climb_rate
        );
        assert!(fast.knots() > 135.0 && fast.climb_rate > 0.0);
        assert!(faster.knots() < 200.0 && faster.climb_rate < 0.0);
    }

    /// Full collective with the nose held `deg` down from 120 kt, the wheels up: the speed and
    /// climb rate after a minute.
    fn full_collective(k: FlightConstants, deg: f32) -> Aircraft {
        let mut a0 = hovering(3000.0);
        a0.velocity = 120.0 * 27.0;
        a0.gear_down = false;
        fly_as(k, a0, 60.0, 1, |a, c| {
            pilot(a, c, 0.0);
            let (_, p, _) = a.euler();
            c.pitch = (-8.0 * (p + deg.to_radians()) - 1.0 * a.heli.rates.x).clamp(-1.0, 1.0);
            c.throttle = Some(1.0);
        })
        .0
    }

    /// The CH-47: no torque to hold (the collective raised in a hover with the pedals centred
    /// leaves the heading alone), slower in roll than the UH-60, and fast: the level speed tops
    /// out between 150 and 190 kt.
    #[test]
    fn ch47_needs_no_pedal_and_cruises_fast() {
        let r = Rotor::CH47;
        let (a, _) = fly_as(FlightConstants::ch47(), hovering(500.0), 5.0, 1, |a, c| {
            let mut free = FlightControls::default();
            pilot(a, &mut free, 0.0);
            c.roll = free.roll;
            c.pitch = free.pitch;
            c.yaw = 0.0;
            c.throttle = Some((r.hover_collective() + 0.3).min(1.0));
        });
        let (h, ..) = a.euler();
        assert!(
            wrapped(h).to_degrees().abs() < 2.0 && a.climb_rate > 5.0,
            "heading {h} climb {}",
            a.climb_rate
        );
        let (chinook, hawk) =
            (bank_after(FlightConstants::ch47(), 0.5), bank_after(FlightConstants::uh60(), 0.5));
        assert!(chinook < hawk * 0.9, "bank {chinook} vs UH-60 {hawk}");
        let (fast, faster) = (
            full_collective(FlightConstants::ch47(), 14.0),
            full_collective(FlightConstants::ch47(), 20.0),
        );
        println!(
            "CH-47 full collective: {:.0} kt climb {:.1}, {:.0} kt climb {:.1}",
            fast.knots(),
            fast.climb_rate,
            faster.knots(),
            faster.climb_rate
        );
        assert!(fast.knots() > 150.0 && fast.climb_rate > 0.0);
        assert!(faster.knots() < 190.0 && faster.climb_rate < 0.0);
    }

    /// The bank after `secs` of full right cyclic from level flight at 120 kt.
    fn bank_after(k: FlightConstants, secs: f32) -> f32 {
        let hc = k.heli.unwrap().hover_collective();
        let mut a0 = hovering(3000.0);
        a0.velocity = 120.0 * 27.0;
        let (a, _) = fly_as(k, a0, secs, 1, |_, c| {
            c.throttle = Some(hc);
            c.roll = 1.0;
        });
        a.euler().2.abs()
    }

    #[test]
    fn rah66_outruns_the_ah1z_but_turns_slower() {
        let r = Rotor::RAH66;
        let hc = r.hover_collective();
        let (a, _) = fly_as(FlightConstants::rah66(), hovering(200.0), 10.0, 1, |a, c| {
            c.throttle = Some(hc);
            pilot(a, c, 0.0);
        });
        assert!((0.45..0.6).contains(&hc), "hover collective {hc}");
        assert!(a.climb_rate.abs() < 2.0, "climb {}", a.climb_rate);
        // 14 degrees nose down both still climb, the Comanche over 10 kt faster (level near 192 kt
        // against the AH-1Z's 178); 16 degrees down it sinks, short of 215 kt.
        let (viper, comanche) = (
            full_collective(FlightConstants::ah1z(), 14.0),
            full_collective(FlightConstants::rah66(), 14.0),
        );
        let top = full_collective(FlightConstants::rah66(), 16.0);
        println!(
            "14 deg: AH-1Z {:.0} kt climb {:.1}, RAH-66 {:.0} kt climb {:.1}; 16 deg: RAH-66 {:.0} kt climb {:.1}",
            viper.knots(),
            viper.climb_rate,
            comanche.knots(),
            comanche.climb_rate,
            top.knots(),
            top.climb_rate
        );
        assert!(comanche.knots() > viper.knots() + 10.0 && comanche.climb_rate > 0.0);
        assert!(top.knots() < 215.0 && top.climb_rate < 0.0);
        // Half a second of full cyclic banks it a fifth less than the AH-1Z.
        let (viper, comanche) =
            (bank_after(FlightConstants::ah1z(), 0.5), bank_after(FlightConstants::rah66(), 0.5));
        println!(
            "bank after 0.5 s: AH-1Z {:.1} deg, RAH-66 {:.1} deg",
            viper.to_degrees(),
            comanche.to_degrees()
        );
        assert!(comanche < viper * 0.9);
    }

    #[test]
    fn oh58_turns_quicker_than_the_ah1z_but_is_slower() {
        let hc = Rotor::OH58.hover_collective();
        let (a, _) = fly_as(FlightConstants::oh58(), hovering(200.0), 10.0, 1, |a, c| {
            c.throttle = Some(hc);
            pilot(a, c, 0.0);
        });
        assert!(a.climb_rate.abs() < 2.0, "climb {}", a.climb_rate);
        let (viper, kiowa) = (
            full_collective(FlightConstants::ah1z(), 14.0),
            full_collective(FlightConstants::oh58(), 14.0),
        );
        println!(
            "14 deg: AH-1Z {:.0} kt climb {:.1}, OH-58D {:.0} kt climb {:.1}",
            viper.knots(),
            viper.climb_rate,
            kiowa.knots(),
            kiowa.climb_rate
        );
        assert!((115.0..140.0).contains(&kiowa.knots()), "OH-58D {:.0} kt", kiowa.knots());
        assert!(kiowa.knots() < viper.knots() - 25.0);
        // Half a second of full cyclic banks it more than the AH-1Z.
        let (viper, kiowa) =
            (bank_after(FlightConstants::ah1z(), 0.5), bank_after(FlightConstants::oh58(), 0.5));
        println!(
            "bank after 0.5 s: AH-1Z {:.1} deg, OH-58D {:.1} deg",
            viper.to_degrees(),
            kiowa.to_degrees()
        );
        assert!(kiowa > viper * 1.1);
    }

    /// The autopilot, engaged in a hover with the waypoint off to the right and in cruise with
    /// it behind: turns onto it, flies at its speed and holds the altitude.
    #[test]
    fn autopilot_flies_to_the_waypoint() {
        for (name, k) in [
            ("UH-60A", FlightConstants::uh60()),
            ("AH-1Z", FlightConstants::ah1z()),
            ("RAH-66", FlightConstants::rah66()),
            ("OH-58D", FlightConstants::oh58()),
            ("CH-47F", FlightConstants::ch47()),
        ] {
            let r = k.heli.unwrap();
            for (case, knots, bearing) in [("hover", 0.0, 90.0f32), ("cruise", 120.0, 200.0)] {
                let mut a0 = hovering(500.0);
                a0.velocity = knots * 27.0;
                a0.set_thrust = r.hover_collective() * 100.0;
                a0.gear_down = false;
                a0.waypoint_bearing = bearing / 360.0 * 65536.0;
                // A step to start the model, then the autopilot.
                let (mut a, _) = fly_as(k.clone(), a0, 0.01, 1, |_, _| {});
                engage_autopilot(&mut a, &r);
                let mut worst = 0.0f32;
                let mut t = 0.0;
                let (a, _) = fly_as(k.clone(), a, 90.0, 1, |a, _| {
                    t += 1.0 / 120.0;
                    if t > 1.0 && t % 10.0 < 1.0 / 120.0 {
                        let (h, p, b) = a.euler();
                        println!(
                            "  {name} {case} t {t:.0}: hdg {:.0} pitch {:.1} bank {:.1} {:.0} kt alt {:.0} coll {:.0}",
                            h.to_degrees(),
                            p.to_degrees(),
                            b.to_degrees(),
                            a.knots(),
                            a.altitude,
                            a.set_thrust
                        );
                    }
                    worst = worst.max((a.altitude - 500.0).abs());
                });
                let (h, ..) = a.euler();
                let off = (h.to_degrees() - bearing + 540.0).rem_euclid(360.0) - 180.0;
                println!(
                    "{name} {case}: heading off {off:.1}, {:.0} kt, alt {:.0} (worst {worst:.0})",
                    a.knots(),
                    a.altitude
                );
                assert!(a.autopilot() && a.ended.is_none(), "{name} {case}");
                assert!(off.abs() < 3.0, "{name} {case}: heading off {off}");
                assert!(worst < 60.0 && (a.altitude - 500.0).abs() < 10.0, "{name} {case}: alt");
                let want = knots.clamp(AP_KNOTS.0, r.stall_knots.0 - AP_KNOTS.1);
                assert!((a.knots() - want).abs() < 5.0, "{name} {case}: {} kt", a.knots());
            }
        }
    }

    /// Auto-hover, engaged at 25 kt with a crosswind drift: stops, comes back over the spot and
    /// holds it, the heading and the altitude. Faster than `HOVER_KNOTS` it does not engage.
    #[test]
    fn auto_hover_holds_the_spot() {
        for (name, k) in [
            ("UH-60A", FlightConstants::uh60()),
            ("AH-1Z", FlightConstants::ah1z()),
            ("RAH-66", FlightConstants::rah66()),
            ("OH-58D", FlightConstants::oh58()),
            ("CH-47F", FlightConstants::ch47()),
        ] {
            let r = k.heli.unwrap();
            let mut a0 = hovering(300.0);
            a0.velocity = 25.0 * 27.0;
            a0.set_thrust = r.hover_collective() * 100.0;
            a0.gear_down = false;
            let (mut a, _) = fly_as(k.clone(), a0, 0.01, 1, |_, _| {});
            a.heli.vel.x += 8.0;
            let (h0, ..) = a.euler();
            assert!(engage_hover(&mut a) && a.auto_hover(), "{name}");
            let mut worst = 0.0f32;
            let (a, p) =
                fly_as(k.clone(), a, 60.0, 1, |a, _| worst = worst.max((a.altitude - 300.0).abs()));
            let (h, ..) = a.euler();
            let off = ((h - h0).to_degrees() + 540.0).rem_euclid(360.0) - 180.0;
            let away = p.xz().length() * crate::world::WU as f32;
            println!(
                "{name}: {:.1} kt, {away:.0} m from the spot, heading off {off:.1}, alt {:.0} (worst {worst:.0})",
                a.knots(),
                a.altitude
            );
            assert!(a.auto_hover() && a.ended.is_none(), "{name}");
            assert!(a.heli.vel.with_y(0.0).length() / KNOT < 2.0, "{name}: still moving");
            assert!(away < 25.0, "{name}: {away:.0} m off the spot");
            assert!(off.abs() < 3.0, "{name}: heading off {off}");
            assert!(worst < 40.0 && (a.altitude - 300.0).abs() < 10.0, "{name}: alt");

            let mut a0 = hovering(300.0);
            a0.velocity = 40.0 * 27.0;
            let (mut a, _) = fly_as(k.clone(), a0, 0.01, 1, |_, _| {});
            assert!(!engage_hover(&mut a) && !a.autopilot(), "{name}: engaged at 40 kt");
        }
    }

    /// In a 20 kt wind auto-hover holds the spot all the same, the rotor meeting the wind.
    #[test]
    fn auto_hover_holds_the_spot_in_a_wind() {
        let k = FlightConstants::uh60();
        let r = k.heli.unwrap();
        let mut a0 = hovering(300.0);
        a0.set_thrust = r.hover_collective() * 100.0;
        a0.gear_down = false;
        let (mut a, _) = fly_as(k.clone(), a0, 0.01, 1, |_, _| {});
        a.wind = Vec3::new(20.0 * KNOT, 0.0, 0.0);
        assert!(engage_hover(&mut a));
        let (a, p) = fly_as(k, a, 90.0, 1, |_, _| {});
        let away = p.xz().length() * crate::world::WU as f32;
        println!("20 kt wind: {away:.0} m off the spot, {:.1} kt through the air", a.knots());
        assert!(a.auto_hover() && a.ended.is_none());
        assert!(away < 40.0, "{away:.0} m off the spot");
        assert!((a.knots() - 20.0).abs() < 4.0, "airspeed {}", a.knots());
        assert!(a.ground_knots() < 2.0, "ground speed {}", a.ground_knots());
    }

    /// Engaged low it holds that altitude, not climbing to a floor.
    #[test]
    fn autopilot_holds_a_low_altitude() {
        let k = FlightConstants::rah66();
        let r = k.heli.unwrap();
        let mut a0 = hovering(60.0);
        a0.set_thrust = r.hover_collective() * 100.0;
        a0.gear_down = false;
        let (mut a, _) = fly_as(k.clone(), a0, 0.01, 1, |_, _| {});
        engage_autopilot(&mut a, &r);
        let mut worst = 0.0f32;
        let (a, _) = fly_as(k, a, 60.0, 1, |a, _| worst = worst.max((a.altitude - 60.0).abs()));
        println!("engaged at 60 ft: {:.0} kt alt {:.0} (worst {worst:.0})", a.knots(), a.altitude);
        assert!(a.autopilot() && a.ended.is_none());
        assert!(worst < 20.0 && (a.altitude - 60.0).abs() < 5.0, "alt {}", a.altitude);
    }

    /// The cyclic or the collective takes the autopilot out; on the ground it does not engage.
    #[test]
    fn autopilot_disengages() {
        let k = FlightConstants::uh60();
        let r = k.heli.unwrap();
        let engaged = || {
            let (mut a, _) = fly_as(k.clone(), hovering(500.0), 0.01, 1, |_, _| {});
            engage_autopilot(&mut a, &r);
            assert!(a.autopilot());
            a
        };
        let (a, _) = fly_as(k.clone(), engaged(), 1.0, 1, |_, c| c.pitch = 0.3);
        assert!(!a.autopilot(), "cyclic");
        let (a, _) = fly_as(k.clone(), engaged(), 1.0, 1, |_, c| c.collective_rate = 1.0);
        assert!(!a.autopilot(), "collective keys");
        let mut lever = 0.6;
        let (a, _) = fly_as(k.clone(), engaged(), 2.0, 1, |_, c| {
            c.throttle = Some(lever);
            lever += 0.001;
        });
        assert!(!a.autopilot(), "lever");
        // Held still, the lever leaves it in.
        let (a, _) = fly_as(k.clone(), engaged(), 2.0, 1, |_, c| c.throttle = Some(0.3));
        assert!(a.autopilot(), "lever held");
        let mut a = Aircraft::new_on_runway(2400.0);
        a.heli = State::turning();
        let (mut a, _) = fly_as(k.clone(), a, 0.01, 1, |_, _| {});
        engage_autopilot(&mut a, &r);
        assert!(!a.autopilot(), "on the ground");
    }

    /// The Comanche's wheels: lowered they slow it, a touchdown without them wrecks it.
    #[test]
    fn rah66_lands_on_its_wheels() {
        let k = FlightConstants::rah66();
        let hc = Rotor::RAH66.hover_collective();
        let land = |gear: bool| {
            let mut a0 = hovering(20.0);
            a0.gear_down = gear;
            fly_as(k.clone(), a0, 20.0, 1, |a, c| {
                let hold = hc - 0.04 + (-4.0 - a.climb_rate) * 0.05;
                c.throttle = Some(if a.on_ground { 0.0 } else { hold.clamp(0.0, 1.0) });
                pilot(a, c, 0.0);
            })
            .0
        };
        let (down, up) = (land(true), land(false));
        assert!(down.on_ground && down.ended.is_none(), "{:?}", down.ended);
        assert_eq!(up.ended, Some(FlightEnd::Crash));
        let mut a0 = hovering(3000.0);
        a0.velocity = 150.0 * 27.0;
        let coast = |gear: bool| {
            let mut a = a0.clone();
            a.gear_down = gear;
            fly_as(k.clone(), a, 5.0, 1, |_, c| c.throttle = Some(hc)).0.knots()
        };
        assert!(coast(true) < coast(false));
    }

    /// Flies the UH-60A on the keys: `keys` sets the stick keys (roll, pitch, yaw, collective,
    /// as the keyboard gives them) at a time.
    fn keyboard(
        a: Aircraft,
        secs: f32,
        landing: u8,
        mut keys: impl FnMut(f32) -> (f32, f32, f32, f32),
    ) -> Aircraft {
        let mut t = 0.0;
        fly(a, secs, landing, |_, c| {
            (c.roll, c.pitch, c.yaw, c.collective_rate) = keys(t);
            c.keys_fly = true;
            t += 1.0 / 120.0;
        })
        .0
    }

    const KEY: f32 = crate::input::KEY_DEFLECTION;

    fn knots_over_ground(a: &Aircraft) -> f32 {
        a.heli.vel.with_y(0.0).length() / KNOT
    }

    /// Taps on a key never add up: released, the helicopter levels and stops where it is.
    #[test]
    fn keyboard_taps_settle() {
        // Five quick taps left, then hands off.
        let tapping = |t: f32| (if t < 2.5 && t % 0.5 < 0.15 { -KEY } else { 0.0 }, 0.0, 0.0, 0.0);
        let a = keyboard(hovering(500.0), 8.0, 1, tapping);
        let (h, p, b) = a.euler();
        println!(
            "after taps: bank {:.1} pitch {:.1} heading {:.1} drift {:.1} kt alt {:.0}",
            b.to_degrees(),
            p.to_degrees(),
            h.to_degrees(),
            knots_over_ground(&a),
            a.altitude
        );
        assert!(b.abs() < 2f32.to_radians() && p.abs() < 3f32.to_radians(), "bank, pitch");
        assert!(knots_over_ground(&a) < 3.0, "drift");
        assert!((a.altitude - 500.0).abs() < 15.0, "altitude");
        assert!(a.heli.rates.length() < 0.02, "rates {:?}", a.heli.rates);
    }

    /// Forward held picks up speed; released it holds it; back held slows to a hover, which
    /// stays put.
    #[test]
    fn keyboard_speed_and_hover() {
        let a = keyboard(hovering(500.0), 10.0, 1, |_| (0.0, -KEY, 0.0, 0.0));
        let picked = knots_over_ground(&a);
        let a = keyboard(a, 15.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let held = knots_over_ground(&a);
        let (h, p, _) = a.euler();
        println!(
            "forward: {picked:.0} kt, released {held:.0} kt pitch {:.1} heading {:.1} alt {:.0}",
            p.to_degrees(),
            h.to_degrees(),
            a.altitude
        );
        assert!(picked > 40.0, "speed {picked}");
        assert!((held - picked).abs() < 0.1 * picked, "held {held} of {picked}");
        assert!((a.altitude - 500.0).abs() < 40.0, "altitude {}", a.altitude);
        assert!(wrapped(h).abs() < 5f32.to_radians(), "heading");
        // Back until slow, then released: a hover.
        let mut slowed = false;
        let mut a = a;
        for _ in 0..600 {
            if knots_over_ground(&a) < 3.0 {
                slowed = true;
                break;
            }
            a = keyboard(a, 0.1, 1, |_| (0.0, KEY, 0.0, 0.0));
        }
        assert!(slowed, "never slowed: {:.0} kt", knots_over_ground(&a));
        let a = keyboard(a, 15.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let (_, p, b) = a.euler();
        println!(
            "hover: {:.1} kt pitch {:.1} bank {:.1} alt {:.0}",
            knots_over_ground(&a),
            p.to_degrees(),
            b.to_degrees(),
            a.altitude
        );
        assert!(knots_over_ground(&a) < 2.0, "hover drift");
        assert!(b.abs() < 2f32.to_radians(), "bank");
    }

    /// A bank held turns at speed; released it rolls out on the new heading, at its speed and
    /// altitude.
    #[test]
    fn keyboard_turns_at_speed() {
        let a = keyboard(hovering(1000.0), 12.0, 1, |_| (0.0, -KEY, 0.0, 0.0));
        let a = keyboard(a, 4.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let (h0, ..) = a.euler();
        let knots = knots_over_ground(&a);
        let a = keyboard(a, 4.0, 1, |_| (KEY, 0.0, 0.0, 0.0));
        let a = keyboard(a, 5.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let (h1, _, b) = a.euler();
        let turned = (h1 - h0).rem_euclid(std::f32::consts::TAU);
        let (h2, ..) = keyboard(a.clone(), 3.0, 1, |_| (0.0, 0.0, 0.0, 0.0)).euler();
        println!(
            "turn: {knots:.0} kt turned {:.0} deg bank {:.1} then {:.1} deg in 3 s, {:.0} kt alt {:.0}",
            turned.to_degrees(),
            b.to_degrees(),
            (h2 - h1).to_degrees(),
            knots_over_ground(&a),
            a.altitude
        );
        assert!((0.3..2.5).contains(&turned), "turned right {:.0} deg", turned.to_degrees());
        assert!(b.abs() < 2f32.to_radians(), "rolled out");
        assert!((h2 - h1).abs() < 2f32.to_radians(), "still turning");
        assert!((knots_over_ground(&a) - knots).abs() < 0.12 * knots, "speed");
        assert!((a.altitude - 1000.0).abs() < 60.0, "altitude {}", a.altitude);
    }

    /// The collective keys climb (the torque swinging no nose), released the altitude holds;
    /// the pedals turn the nose, released it stops.
    #[test]
    fn keyboard_climb_and_pedals() {
        let a = keyboard(hovering(300.0), 3.0, 1, |_| (0.0, 0.0, 0.0, 1.0));
        let climbing = a.climb_rate;
        let a = keyboard(a, 6.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let top = a.altitude;
        let a = keyboard(a, 5.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let (h, ..) = a.euler();
        println!(
            "climb {climbing:.0} ft/s, top {top:.0} then {:.0}, heading {:.1}",
            a.altitude,
            h.to_degrees()
        );
        assert!(climbing > 15.0, "climb {climbing}");
        assert!((a.altitude - top).abs() < 5.0 && a.climb_rate.abs() < 1.5, "holds altitude");
        assert!(
            wrapped(h).abs() < 3f32.to_radians(),
            "torque swung the nose {:.1}",
            h.to_degrees()
        );
        let a = keyboard(a, 1.5, 1, |_| (0.0, 0.0, KEY, 0.0));
        let (h1, ..) = a.euler();
        let a = keyboard(a, 3.0, 1, |_| (0.0, 0.0, 0.0, 0.0));
        let (h2, ..) = a.euler();
        let (h3, ..) = keyboard(a.clone(), 3.0, 1, |_| (0.0, 0.0, 0.0, 0.0)).euler();
        println!("pedal: {:.0} deg, then {:.1} deg", h1.to_degrees(), (h3 - h2).to_degrees());
        assert!(h1 > 0.5, "turned right {:.0}", h1.to_degrees());
        assert!((h3 - h2).abs() < 1f32.to_radians(), "kept turning");
    }

    /// On the keys alone: up lifts off, down sets it down softly enough for the realistic
    /// landing skill, released on the ground it stays there.
    #[test]
    fn keyboard_lift_off_and_land() {
        let mut a = Aircraft::new_on_runway(2400.0);
        a.heli = State::turning();
        let a = keyboard(a, 4.0, 2, |_| (0.0, 0.0, 0.0, 1.0));
        let lifted = a.altitude - a.ground_altitude;
        let a = keyboard(a, 4.0, 2, |_| (0.0, 0.0, 0.0, 0.0));
        let held = a.altitude - a.ground_altitude;
        let mut a = a;
        let (mut t, mut touching) = (0.0, 0.0);
        while !a.on_ground && t < 60.0 {
            if a.climb_rate < -0.1 {
                touching = -a.climb_rate;
            }
            a = keyboard(a, 0.1, 2, |_| (0.0, 0.0, 0.0, -1.0));
            t += 0.1;
        }
        println!(
            "lifted {lifted:.0} ft, held {held:.0} ft, landed after {t:.1} s at {touching:.1} ft/s"
        );
        assert!(lifted > 30.0, "lifted {lifted}");
        assert!(a.on_ground && a.ended.is_none(), "{:?}", a.ended);
        assert!(touching < 8.0, "touched down at {touching:.1} ft/s");
        let a = keyboard(a, 5.0, 2, |_| (0.0, 0.0, 0.0, 0.0));
        assert!(a.on_ground && a.set_thrust == 0.0, "collective {}", a.set_thrust);
    }

    /// Every helicopter on the keys: a turn at speed rolls out level, a stop ends in a still
    /// hover at the same altitude, the nose where it was left.
    #[test]
    fn keyboard_flies_every_helicopter() {
        for (name, k) in every_type() {
            let (mut t, mut slowed) = (0.0, false);
            let (a, _) = fly_as(k, hovering(800.0), 40.0, 1, |a, c| {
                c.keys_fly = true;
                (c.roll, c.pitch, c.yaw, c.collective_rate) = (0.0, 0.0, 0.0, 0.0);
                slowed |= t > 20.0 && knots_over_ground(a) < 3.0;
                // Forward 12 s, a turn right 3 s, then back until slow.
                if t < 12.0 {
                    c.pitch = -KEY;
                } else if (14.0..17.0).contains(&t) {
                    c.roll = KEY;
                } else if t > 20.0 && !slowed {
                    c.pitch = KEY;
                }
                t += 1.0 / 120.0;
            });
            let (h, p, b) = a.euler();
            println!(
                "{name}: heading {:.0} pitch {:.1} bank {:.1} {:.1} kt alt {:.0} rates {:.3}",
                h.to_degrees(),
                p.to_degrees(),
                b.to_degrees(),
                knots_over_ground(&a),
                a.altitude,
                a.heli.rates.length()
            );
            assert!(a.ended.is_none(), "{name} {:?}", a.ended);
            assert!(knots_over_ground(&a) < 2.0, "{name} drifting");
            assert!(b.abs() < 2f32.to_radians() && p.abs() < 4f32.to_radians(), "{name} attitude");
            assert!((a.altitude - 800.0).abs() < 60.0, "{name} altitude {}", a.altitude);
            assert!(a.heli.rates.length() < 0.02, "{name} rates");
        }
    }

    /// Flown on the keys with an analog lever in hand: the lever sets the collective.
    #[test]
    fn keyboard_cyclic_with_a_lever() {
        let (a, _) = fly(hovering(500.0), 2.0, 1, |_, c| {
            c.keys_fly = true;
            c.throttle = Some(0.8);
        });
        assert!((a.set_thrust - 80.0).abs() < 0.01, "collective {}", a.set_thrust);
        assert!(a.climb_rate > 5.0, "climb {}", a.climb_rate);
    }

    fn every_type() -> [(&'static str, FlightConstants); 7] {
        [
            ("UH-60A", FlightConstants::uh60()),
            ("AH-1Z", FlightConstants::ah1z()),
            ("RAH-66", FlightConstants::rah66()),
            ("OH-58D", FlightConstants::oh58()),
            ("MH-60R", FlightConstants::mh60r()),
            ("AH-64D", FlightConstants::ah64()),
            ("CH-47F", FlightConstants::ch47()),
        ]
    }

    /// Every helicopter stands still on its wheels or skids, the brakes off: the rotor stopped,
    /// turning, and brought up to speed from a standstill (a cold start).
    #[test]
    fn every_helicopter_stands_still() {
        for (name, k) in every_type() {
            for (nr, drive) in [(0.0, Some(0.0)), (1.0, None), (0.0, Some(1.0))] {
                let mut a = Aircraft::new_on_runway(k.fuel);
                a.heli = State::turning();
                a.heli.nr = nr;
                a.rotor_drive = drive;
                a.brakes = false;
                let (a, p) = fly_as(k.clone(), a, 40.0, 2, |_, c| c.throttle = Some(0.0));
                let (h, pitch, b) = a.euler();
                println!(
                    "{name} rotor {nr} {drive:?}: moved {:.2} ft, heading {:.2} pitch {:.2} bank {:.2} nr {:.2} torque {:.2}",
                    p.with_y(0.0).length(),
                    wrapped(h).to_degrees(),
                    pitch.to_degrees(),
                    b.to_degrees(),
                    a.heli.nr,
                    a.heli.torque
                );
                assert!(a.on_ground && a.ended.is_none(), "{name}: {:?}", a.ended);
                assert!(p.with_y(0.0).length() < 1.0, "{name} moved {p}");
                assert!(wrapped(h).abs() < 1f32.to_radians(), "{name} turned");
                assert!(pitch.abs().max(b.abs()) < 1.5f32.to_radians(), "{name} leans");
                let turning = drive != Some(0.0);
                assert!((a.heli.nr - f32::from(turning)).abs() < 0.03, "{name} {}", a.heli.nr);
            }
        }
    }

    /// Those with wheels taxi on a little collective and forward cyclic, and the brakes stop them.
    #[test]
    fn taxies_and_brakes() {
        for (name, k) in every_type().into_iter().filter(|(n, _)| !["AH-1Z", "OH-58D"].contains(n))
        {
            let hc = k.heli.unwrap().hover_collective();
            let mut a = Aircraft::new_on_runway(k.fuel);
            a.heli = State::turning();
            a.brakes = false;
            let (mut a, p) = fly_as(k.clone(), a, 15.0, 2, |_, c| {
                c.throttle = Some(0.7 * hc);
                c.pitch = -1.0;
            });
            let rolling = a.knots();
            a.brakes = true;
            let (a, _) = fly_as(k.clone(), a, 15.0, 2, |_, c| c.throttle = Some(0.0));
            println!("{name}: {rolling:.1} kt after {:.0} ft, then {:.2} kt", p.z, a.knots());
            assert!(rolling > 3.0 && p.z > 10.0 && a.on_ground, "{name} {rolling} {p}");
            assert!(a.ended.is_none() && a.knots() < 0.2, "{name} {:?} {}", a.ended, a.knots());
        }
    }

    /// Out of fuel, the collective lowered: the air keeps every rotor turning, and there is
    /// enough left in it to cushion the landing.
    #[test]
    fn every_helicopter_autorotates() {
        for (name, k) in every_type() {
            let hc = k.heli.unwrap().hover_collective();
            let mut a = hovering(2000.0);
            a.fuel = 0.0;
            a.velocity = 70.0 * 27.0;
            let (a, _) = fly_as(k.clone(), a, 20.0, 1, |a, c| {
                pilot(a, c, 0.0);
                c.throttle = Some(((a.heli.nr - 1.0) * 2.0).clamp(0.0, 0.5 * hc));
            });
            println!("{name}: nr {:.2} sink {:.0} {:.0} kt", a.heli.nr, a.climb_rate, a.knots());
            assert!(a.ended.is_none() && a.heli.torque == 0.0);
            assert!((0.75..1.25).contains(&a.heli.nr), "{name} rotor {}", a.heli.nr);
            assert!((-75.0..-10.0).contains(&a.climb_rate), "{name} sinks at {}", a.climb_rate);
            let (b, _) = fly_as(k, a.clone(), 2.0, 1, |a, c| {
                pilot(a, c, 0.0);
                c.throttle = Some(1.0);
            });
            println!("  collective up: {:.0}, nr {:.2}", b.climb_rate, b.heli.nr);
            assert!(b.climb_rate > 0.6 * a.climb_rate, "{name} {}", b.climb_rate);
        }
    }

    /// The AI pilot lifts every helicopter off into a hover and sets it down again, the last of the
    /// height with the cyclic let go (as `crew_takeoff` and `crew_landing` do).
    #[test]
    fn the_crew_lifts_off_and_sets_down() {
        for (name, k) in every_type() {
            let r = k.heli.unwrap();
            let mut a = Aircraft::new_on_runway(k.fuel);
            a.heli = State::turning();
            let f = super::super::jsb::airframe(k.fdm.unwrap()).unwrap();
            let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
            let mut tf = Transform::default();
            let dt = 1.0 / 120.0;
            let (mut up, mut touch, mut lean) = (None, None::<f32>, 0.0f32);
            let mut sink = 0.0;
            for i in 0..120 * 90 {
                let mut c = FlightControls::default();
                let t = i as f32 * dt;
                if up.is_none() {
                    if lift_off(&mut a, &r, 0.0, &mut c) {
                        up = Some(t);
                        a.autopilot_alt = super::super::view_z(40.0);
                    }
                } else if let Some(touch) = &mut touch {
                    *touch += dt;
                    a.autopilot_alt = 0.0;
                    a.set_thrust =
                        r.hover_collective() * 100.0 * (0.95f32 - 0.05 * *touch).max(0.5);
                } else if t > up.unwrap() + 20.0 {
                    a.autopilot_alt = super::super::view_z(-3.0).max(1.0);
                    if a.altitude < 8.0 {
                        touch = Some(0.0);
                    }
                }
                sink = -a.climb_rate;
                rotors::step(&mut a, &mut pos, &mut tf, dt, &c, &k, &r, f, None);
                let (_, p, b) = a.euler();
                lean = lean.max(p.abs()).max(b.abs());
                if touch.is_some() && a.on_ground {
                    break;
                }
            }
            println!(
                "{name}: up after {up:?} s, down at {sink:.1} ft/s, moved {:.0} ft, leaned {:.0} deg",
                pos.0.with_y(0.0).length() / 0.488,
                lean.to_degrees()
            );
            assert!(up.is_some_and(|t| t < 15.0), "{name} did not lift off");
            assert!(a.on_ground && a.ended.is_none(), "{name} {:?} at {}", a.ended, a.altitude);
            assert!(sink < 6.0, "{name} down at {sink}");
            assert!(pos.0.with_y(0.0).length() / 0.488 < 30.0, "{name} drifted {}", pos.0);
        }
    }

    /// Pulled round a steep turn at speed with the feet off the pedals and the collective left
    /// alone, the nose follows the turn: it does not rear up and climb.
    #[test]
    fn every_helicopter_turns_with_its_nose() {
        for (name, k) in every_type() {
            let mut a = hovering(2000.0);
            a.velocity = 85.0 * 27.0;
            a.auto_trim = true;
            let (mut coll, mut t, mut highest, mut top) = (0.5f32, 0.0f32, 0.0f32, 0.0f32);
            let (a, _) = fly_as(k, a, 22.0, 1, |a, c| {
                let (_, p, b) = a.euler();
                let w = a.heli.rates;
                t += 1.0 / 120.0;
                if t < 12.0 {
                    coll -= (a.climb_rate + (a.altitude - 2000.0) * 0.2) * 0.0002;
                    pilot(a, c, 0.0);
                    let want = ((a.knots() - 85.0) * 0.01).clamp(-0.3, 0.2);
                    c.pitch = (3.0 * (want - p) - w.x).clamp(-1.0, 1.0);
                    highest = a.altitude;
                } else {
                    c.yaw = 0.0;
                    c.roll = (2.0 * (60f32.to_radians() - b) + 0.5 * w.z).clamp(-1.0, 1.0);
                    c.pitch = 0.3;
                    top = top.max(p);
                    highest = highest.max(a.altitude);
                }
                c.throttle = Some(coll.clamp(0.0, 1.0));
            });
            println!(
                "{name}: nose up to {:.0} deg, highest {highest:.0}, then {:.0} ft, climb {:.0}",
                top.to_degrees(),
                a.altitude,
                a.climb_rate
            );
            assert!(top < 20f32.to_radians(), "{name} reared up {:.0}", top.to_degrees());
            assert!(highest < 2050.0 && a.climb_rate < 0.0, "{name} climbs in the turn");
        }
    }

    /// The controls thrown about, in gusts, with steps of any length, the fuel running out and the
    /// skill without crashes: the numbers stay numbers.
    #[test]
    fn every_helicopter_survives_anything() {
        for (name, mut k) in every_type() {
            k.landing = 0;
            let r = k.heli.unwrap();
            let f = super::super::jsb::airframe(k.fdm.unwrap()).unwrap();
            let mut a = hovering(1500.0);
            a.fuel = 300.0;
            let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
            let mut tf = Transform::default();
            let mut c = FlightControls::default();
            for i in 0..24000 {
                let t = i as f32 * 0.01;
                c.pitch = (t * 1.3).sin();
                c.roll = (t * 0.7).cos();
                c.yaw = (t * 2.1).sin();
                c.throttle = Some(0.5 + 0.5 * (t * 0.31).sin());
                c.keys_fly = i % 5000 > 3500;
                a.wind = Vec3::new((t * 3.0).sin() * 40.0, 10.0 * t.cos(), 30.0);
                if i == 18000 {
                    a.fuel = 0.0;
                }
                let dt = [1.0 / 120.0, 0.001, 0.004][i % 3];
                rotors::step(&mut a, &mut pos, &mut tf, dt, &c, &k, &r, f, None);
                assert!(a.altitude.is_finite() && a.velocity.is_finite(), "{name} at {i}");
                assert!(a.altitude >= -0.01 && a.velocity < 700.0 * 27.0, "{name} {}", a.velocity);
                assert!((0.0..2.0).contains(&a.heli.nr), "{name} rotor {}", a.heli.nr);
            }
        }
    }
}

impl Aircraft {
    /// The rotor standing still (a cold start).
    pub fn stop_rotor(&mut self) {
        self.heli.nr = 0.0;
    }

    /// The rotor's speed eased towards `target` (tests: as `step` does).
    #[cfg(test)]
    pub fn spin_rotor_towards(&mut self, target: f32, dt: f32) {
        self.heli.nr += (target - self.heli.nr) * (dt / 2.0).min(1.0);
    }
}
