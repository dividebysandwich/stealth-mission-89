//! Helicopters on the six-degree-of-freedom model (`jsb`): the collective, the cyclic and the
//! pedals set the blades' pitch, the rotors do the rest.
//!
//! - The rigging (`Rig`, worked out from the model once): the sticks centred and the collective at
//!   `Rotor::hover_collective` it hovers, fully fuelled, in still air. A tandem's cyclic moves the
//!   lift between its rotors to pitch, its pedals tilt them apart.
//! - Flown by hand, the stick tilts the disc: as much as turns the helicopter the way
//!   `Rotor` has it at full stick, by the model's own word on what the blades' pitch does here
//!   and now. The stability augmentation makes the rotors' own damping up to `Rotor::sas` and
//!   takes off what the air blows the disc back with speed and aside with drift, down to
//!   `Rotor::flapback`, `dihedral` and the stall's figures. Those, the torque and the gusts are
//!   left to the pilot (and the auto trim).
//! - The autopilot, the auto-hover and the keys ask for angular accelerations, and the blades'
//!   pitch goes where the helicopter turns so (as `jsb` moves a jet's surfaces).
//! - On the ground the cyclic only leans it a little on its wheels, and without pedals the tail
//!   rotor holds the heading against the torque.
//! - A governor holds the rotor speed with the engines' power, up to the torque limit; what is
//!   missing the rotor loses. Without engines the air turns it (autorotation).

use bevy::prelude::*;
use stealth_fdm::glam::{DMat3, DQuat, DVec3};
use stealth_fdm::{Controls, EngineInput, G, Model, RotorState, State as Motion};

use super::super::jsb::{self, Airframe, Plane};
use super::super::{judge_contact, look_down};
use super::{
    Aircraft, DRAWN_REVS, FlightConstants, FlightControls, FlightEnd, KNOT, Moves, Rotor, Theater,
    WorldPos, bevy_to_wu, hands, smoothstep, touchdown, wu_to_bevy,
};

/// How far the blades' pitch goes for roll, pitch and yaw (rad), and how fast (rad/s).
const LIMITS: DVec3 = DVec3::new(0.25, 0.35, 0.5);
const SPEED: DVec3 = DVec3::new(3.0, 3.0, 3.0);
/// The collective's servo (rad/s of blade pitch).
const COLLECTIVE_SPEED: f64 = 0.6;
/// Below this effect (rad/s^2 per rad) a control is not driven to its stops for what it can't do.
const WEAK: f64 = 0.3;
/// Seconds between looks at what the controls do.
const LOOK_EVERY: f32 = 0.05;
/// How slowly what is seen there is taken over (s).
const FOLLOW: f32 = 0.25;
/// Below this share of its travel the collective takes the blades' pitch down further than in
/// proportion, by this much at the bottom (rad): flat enough to sit still on the ground and to keep
/// the rotor turning without engines.
const LOW: f64 = 0.25;
const LOWER: f64 = 0.05;
/// Over the hover's it takes it up further, by this much at the top: into the wind of flying fast
/// the blades need it.
const HIGHER: f64 = 0.11;
/// The governor: how quickly it makes a rotor speed error good (1/s), the engines' lag (s).
const GOVERN: f64 = 2.5;
const ENGINE_LAG: f64 = 0.15;
/// How fast the wind of flying blows the ground's cushion away (per ft/s).
const CUSHION: f64 = 0.02;
/// A tandem's discs are tilted forward with its speed (rad at 100 knots, and at most), as the
/// Chinook's cyclic trim does.
const TRIM_FORWARD: f32 = 0.075;
const MOST_FORWARD: f32 = 0.12;
/// On the ground: how far full cyclic leans it (rad), how firmly (1/s^2, 1/s).
const LEAN: f64 = 0.05;
const STAND: (f64, f64) = (8.0, 4.0);
/// Between these speeds (knots) the stability augmentation starts coordinating turns.
const COORDINATED: (f32, f32) = (30.0, 60.0);
/// Taken over by hand, what the autopilot or the ground held beyond the sticks fades away (s).
const FADE: f32 = 1.5;
/// The push sideways is averaged over this (s).
const SIDE: f32 = 0.5;
/// Leaning more than this (rad) on the ground it has rolled over.
const ROLLED_OVER: f32 = 0.8;

/// How a type's controls move its blades.
#[derive(Debug, Clone, Copy)]
pub struct Rig {
    /// Two rotors fore and aft, not one and a tail rotor.
    tandem: bool,
    /// Hovering: the main blades' pitch at the root, and the roll, pitch and yaw controls (rad).
    pitch: f64,
    centre: DVec3,
    /// The collective there (0..1), and the blade pitch of all of its travel.
    hover: f64,
    travel: f64,
    /// The engines' power there, of all of it.
    power: f64,
}

/// Where the controls are.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(in crate::flight) struct Swash {
    /// Roll, pitch and yaw controls off the rigging's centre, the collective's pitch (rad).
    at: DVec3,
    collective: f64,
    /// The engines' power, of all of it.
    power: f64,
    /// What a radian of each control does (rad/s^2, a column each), what the air and the rotors
    /// do to a turn (1/s, a column each axis) and when that was looked at last.
    effect: DMat3,
    natural: DMat3,
    /// What blowing the disc back and aside does (rad/s^2), over `Rotor`'s figures for it.
    blown: DVec3,
    looked: f32,
    /// The push sideways it flies with (ft/s^2 to the right), over a second or so.
    pub(super) side: f32,
    /// Held beyond the sticks, fading.
    fade: DVec3,
    by_hand: bool,
    /// The autopilot or the keys flew it last.
    automatic: bool,
    ready: bool,
    /// The velocity the game was told.
    told: Vec3,
}

impl super::State {
    /// Started again from the aircraft's speed and attitude, the rotor as it turns.
    pub(in crate::flight) fn restarted(&self) -> Self {
        Self { nr: self.nr, angle: self.angle, ..default() }
    }
}

impl Rig {
    pub fn of(model: &Model, r: &Rotor) -> Self {
        let tandem = model.rotor(1).is_some_and(|(r, _)| r.source().is_none());
        let fuel = model.fuel_capacity();
        let (weight, _, inertia) = model.mass(fuel, 0.0);
        let rotors = if tandem { 2.0 } else { 1.0 };
        let Some((main, _)) = model.rotor(0) else { unreachable!("a helicopter has a rotor") };
        let air = stealth_fdm::atmosphere::air(0.0).density;
        let (pitch, _, slope) = main.hover(weight / rotors, air, main.nominal_rpm);
        let hover = r.hover_collective() as f64;
        let travel = r.thrust_slope as f64 * weight / rotors / slope;
        let mut rig = Self { tandem, pitch, centre: DVec3::ZERO, hover, travel, power: 0.0 };
        // Out of the closed form into the model's own balance.
        let mut s = Motion::new(DVec3::ZERO, DVec3::ZERO, DQuat::IDENTITY);
        s.rotors = turning(model, 1.0, 1e4);
        let mut c = Controls { fuel, ..default() };
        let mut swash = Swash::default();
        for _ in 0..12 {
            c.engines = rig.inputs(DVec3::ZERO, rig.pitch, 0.0);
            model.settle(&mut s, &c);
            (swash.effect, _) = rig.look(model, &s, &c.engines, inertia);
            let (force, moment) = model.rotors_with(&s, &c.engines, DVec3::ZERO, DVec3::ZERO);
            rig.centre -= swash.controls_for(inertia.inverse() * moment);
            rig.pitch += (weight + force.z) / rotors / slope;
        }
        if let (Some((main, rated)), Some(Some(st))) = (model.rotor(0), s.rotors.first()) {
            rig.power = main.power_for(st, main.nominal_rpm, 0.0) / rated;
        }
        rig
    }

    /// The blades' pitch with the collective `c` (0..1).
    fn collective(&self, c: f64) -> f64 {
        let low = ((LOW - c) / LOW).max(0.0);
        let high = ((c - self.hover) / (1.0 - self.hover)).max(0.0);
        self.pitch + (c - self.hover) * self.travel - LOWER * low * low + HIGHER * high * high
    }

    /// The rotors' controls: `u` off the centre, the main blades' pitch, the engines' power.
    fn inputs(&self, u: DVec3, pitch: f64, power: f64) -> Vec<EngineInput> {
        let u = self.centre + u;
        let main = EngineInput {
            running: true,
            health: 1.0,
            spool: power,
            collective: pitch,
            cyclic: [u.x, u.y],
            ground_effect: 1.0,
            ..default()
        };
        if self.tandem {
            let front = EngineInput { collective: pitch - u.y, cyclic: [u.x - u.z, 0.0], ..main };
            let aft = EngineInput { collective: pitch + u.y, cyclic: [u.x + u.z, 0.0], ..main };
            return vec![front, aft];
        }
        vec![main, EngineInput { collective: u.z, cyclic: [0.0; 2], ..main }]
    }

    /// What a radian of each control does to the rotation, and a rad/s of each turn.
    fn look(
        &self,
        model: &Model,
        s: &Motion,
        now: &[EngineInput],
        inertia: DMat3,
    ) -> (DMat3, DMat3) {
        let inverse = inertia.inverse();
        const BY: f64 = 0.01;
        let shifted = |by: DVec3| -> Vec<EngineInput> {
            let (to, from) = (self.inputs(by, 0.0, 0.0), self.inputs(DVec3::ZERO, 0.0, 0.0));
            let moved = now.iter().zip(to.iter().zip(&from));
            moved
                .map(|(n, (t, f))| EngineInput {
                    collective: n.collective + t.collective - f.collective,
                    cyclic: [0, 1].map(|i| n.cyclic[i] + t.cyclic[i] - f.cyclic[i]),
                    ..*n
                })
                .collect()
        };
        let control = |axis: DVec3| {
            let there = model.rotors_with(s, &shifted(axis * BY), DVec3::ZERO, DVec3::ZERO).1;
            let back = model.rotors_with(s, &shifted(-axis * BY), DVec3::ZERO, DVec3::ZERO).1;
            inverse * (there - back) / (2.0 * BY)
        };
        let turn = |axis: DVec3| {
            let there = model.rotors_with(s, now, axis * BY, DVec3::ZERO).1;
            let back = model.rotors_with(s, now, -axis * BY, DVec3::ZERO).1;
            inverse * (there - back) / (2.0 * BY)
        };
        let each =
            |f: &dyn Fn(DVec3) -> DVec3| DMat3::from_cols(f(DVec3::X), f(DVec3::Y), f(DVec3::Z));
        (each(&control), each(&turn))
    }
}

impl Swash {
    /// The change of the controls that changes the rotation's acceleration by `by`.
    fn controls_for(&self, by: DVec3) -> DVec3 {
        let e = self.effect;
        let square = e.transpose() * e + DMat3::from_diagonal(DVec3::splat(WEAK * WEAK));
        square.inverse() * (e.transpose() * by)
    }

    fn move_to(&mut self, to: DVec3, dt: f64) {
        let step = SPEED * dt;
        self.at += (to.clamp(-LIMITS, LIMITS) - self.at).clamp(-step, step);
    }
}

/// The rotors turning at a share of their speed.
fn turning(model: &Model, nr: f32, height: f64) -> Vec<Option<RotorState>> {
    let rotor = |i| model.rotor(i).map(|(r, _)| r.nominal_rpm * nr as f64);
    (0..model.engine_count()).map(|i| Some(RotorState::turning(rotor(i)?, height))).collect()
}

/// Sets the motion up from the game's: its velocity, attitude and rotor speed.
fn set_up(a: &mut Aircraft, r: &Rotor, f: &Airframe, rig: &Rig, c: &mut Controls) {
    if !a.heli.init {
        a.heli.init = true;
        a.heli.vel = if a.on_ground {
            Vec3::ZERO
        } else {
            // Airborne start: the collective that holds the altitude.
            a.set_thrust = (r.hover_collective() * 100.0).round();
            a.orientation * Vec3::NEG_Z * (a.velocity / 16.0)
        };
    }
    let mut swash = Swash { ready: true, by_hand: true, told: a.heli.vel, ..default() };
    (swash.effect, swash.natural) = (DMat3::ZERO, DMat3::ZERO);
    swash.collective = rig.collective(a.set_thrust as f64 / 100.0);
    let mut s = Motion::new(
        DVec3::new(0.0, 0.0, -a.altitude as f64),
        jsb::to_ned(a.heli.vel),
        jsb::attitude_ned(a.orientation),
    );
    s.rotors = turning(&f.model, a.heli.nr, (a.altitude - a.ground_altitude) as f64);
    c.engines = rig.inputs(swash.at, swash.collective, 0.0);
    f.model.settle(&mut s, c);
    // (Settled out of the ground's reach.)
    let above = (a.altitude - a.ground_altitude) as f64 + jsb::foot(f, c).z;
    s.rotors.iter_mut().flatten().for_each(|r| r.height = [above; 2]);
    s.restart();
    s.rates = jsb::to_ned(a.heli.rates);
    a.fdm = jsb::State::default();
    a.fdm.motion = s;
    // (The position with the next step's `place`.)
    a.fdm.told = (f64::NAN, 0.0, 0.0);
    if let Some((rotor, rated)) = f.model.rotor(0)
        && let Some(Some(st)) = a.fdm.motion.rotors.first()
    {
        swash.power = (rotor.power_for(st, st.rpm, 0.0) / rated).clamp(0.0, 1.0);
    }
    a.heli.swash = swash;
}

#[allow(clippy::too_many_arguments)]
pub(in crate::flight) fn step(
    a: &mut Aircraft,
    pos: &mut WorldPos,
    tf: &mut Transform,
    dt: f32,
    controls: &FlightControls,
    k: &FlightConstants,
    r: &Rotor,
    f: &Airframe,
    theater: Option<&Theater>,
) {
    let Some(rig) = &f.rig else { return };
    a.time += dt;
    if a.ended.is_some() {
        return;
    }
    let h = dt as f64;
    let (east, north, _) = bevy_to_wu(pos.0);
    let down = r.retract_gear.is_none() || a.gear_down;
    let mut c = Controls {
        fuel: a.fuel as f64,
        gear: if down { 1.0 } else { 0.0 },
        wind: jsb::to_ned(a.wind),
        ..default()
    };
    if !a.heli.init || !a.heli.swash.ready {
        set_up(a, r, f, rig, &mut c);
    }
    if a.fdm.told != (north, east, a.altitude) || a.fdm.told_attitude != a.orientation {
        jsb::place(a, f, &c, north, east);
    }
    if a.heli.swash.told != a.heli.vel {
        // Moved from outside.
        a.fdm.motion.velocity = jsb::to_ned(a.heli.vel);
        a.fdm.motion.restart();
    }
    let hands = hands(a, controls, r, dt);
    let under = look_down(a, k, true, east, north, theater);
    let plane = Plane::under(a, under.deck_rate, north, east);
    let was_on_ground = a.on_ground;

    // --- the blades' pitch
    let mut swash = a.heli.swash;
    let want = rig.collective(hands.collective as f64);
    let most = COLLECTIVE_SPEED * h;
    swash.collective += (want - swash.collective).clamp(-most, most);
    let through = a.heli.vel - a.wind;
    let cushion = (-CUSHION * through.length() as f64).exp();
    let ahead = (-(a.orientation.inverse() * through).z / KNOT / 100.0).max(0.0);
    let trim = (TRIM_FORWARD * ahead).min(MOST_FORWARD) as f64;
    let set = |swash: &Swash| {
        let mut e = rig.inputs(swash.at, swash.collective, swash.power);
        e.iter_mut().for_each(|e| e.ground_effect = cushion);
        if rig.tandem {
            e.iter_mut().for_each(|e| e.cyclic[1] = trim);
        }
        e
    };
    let (_, _, inertia) = f.model.mass(c.fuel, c.stores);
    let now = set(&swash);
    swash.looked -= dt;
    if swash.looked <= 0.0 {
        swash.looked = LOOK_EVERY;
        let m = &a.fdm.motion;
        let (effect, natural) = rig.look(&f.model, m, &now, inertia);
        // Slowly: tilting the disc changes the thrust and with it what tilting does.
        let first = swash.effect == DMat3::ZERO;
        let part = if first { 1.0 } else { (LOOK_EVERY / FOLLOW) as f64 };
        swash.effect += (effect - swash.effect) * part;
        swash.natural += (natural - swash.natural) * part;
        let air = m.attitude.conjugate() * jsb::to_ned(through);
        let stalled = m.rotors.first().copied().flatten().map_or(0.0, |r| r.stalled);
        let ours = DVec3::new(
            -(r.dihedral as f64) * air.y - r.stall_roll as f64 * stalled,
            r.flapback as f64 * air.x + r.stall_pitch as f64 * stalled,
            r.torque_yaw as f64 * (swash.power - rig.power),
        );
        // (Off the straight line through what the controls do where they are now.)
        let has = inertia.inverse() * f.model.rotors_with(m, &now, DVec3::ZERO, DVec3::ZERO).1;
        let to = has - effect * swash.at - natural * m.rates - ours;
        swash.blown += (to - swash.blown) * part;
    }
    let rates = a.fdm.motion.rates;
    let nr2 = (a.heli.nr * a.heli.nr) as f64;
    // In the model's axes: roll right, pitch up, yaw right.
    let full = DVec3::new(r.roll_accel as f64, r.pitch_accel as f64, r.pedal_accel as f64) * nr2;
    let sas = DVec3::new(r.sas.z as f64, r.sas.x as f64, r.sas.y as f64);
    let fault = DVec3::new(hands.fault.x as f64, hands.fault.y as f64, 0.0);
    let shaken = jitter(a, was_on_ground);
    let sticks = |s: Vec3| (s.as_dvec3() + fault).clamp(DVec3::NEG_ONE, DVec3::ONE) + shaken;
    let vb = a.orientation.inverse() * through;
    let turn = match hands.moves {
        Moves::Turn(t) => Some(jsb::to_ned(t) + fault * full),
        // The autopilot's sticks turn it as `Rotor` has it, the nose going into the wind.
        Moves::Sticks(s) if hands.automatic => {
            let fin = smoothstep(15.0, 60.0, through.with_y(0.0).length() / KNOT);
            let wind = DVec3::Z * (r.weathervane * fin * vb.x) as f64;
            Some(sticks(s) * full - sas * rates + wind)
        }
        Moves::Sticks(_) => None,
    };
    match (hands.moves, turn) {
        _ if was_on_ground => {
            let s = match hands.moves {
                Moves::Sticks(s) => sticks(s),
                Moves::Turn(_) => DVec3::ZERO,
            };
            let (_, pitch, roll) = a.euler();
            let lean = Vec3::new(roll - a.ground_slope.1, pitch - a.ground_slope.0, 0.0).as_dvec3();
            let to = DVec3::new(s.x, s.y, 0.0) * LEAN - lean;
            let want = (to * STAND.0 - rates * STAND.1) * nr2 + DVec3::Z * s.z * full.z;
            // Of the rotors' and the air's moments, not the wheels': these push back.
            let has = inertia.inverse()
                * f.model.rotors_with(&a.fdm.motion, &now, DVec3::ZERO, DVec3::ZERO).1;
            swash.move_to(swash.at + swash.controls_for(want - has), h);
            (swash.by_hand, swash.automatic) = (false, false);
        }
        (_, Some(want)) => {
            swash.move_to(swash.at + swash.controls_for(want - a.fdm.motion.pqr_dot), h);
            (swash.by_hand, swash.automatic) = (false, true);
        }
        (Moves::Sticks(mut s), None) => {
            // As much of the damping as the rotors do not have themselves; where they have more,
            // the stick is geared up for the same turn.
            let own = swash.natural.to_cols_array_2d();
            let own = -DVec3::new(own[0][0], own[1][1], own[2][2]);
            let damping = own.max(sas);
            // (Banked at speed the yaw damper lets the nose go round with the turn.)
            let still =
                -damping * (rates - coordinated(a, through)) - swash.natural * rates - swash.blown;
            if !swash.by_hand {
                // Taken over: with the stick let go the controls stay where they are. From the
                // autopilot the trim holds them (the pedals fade), off the ground they fade.
                swash.by_hand = true;
                let held = swash.effect * (swash.at - swash.controls_for(still));
                if swash.automatic {
                    let trim = (held * sas / (full * damping).max(DVec3::splat(0.1))).as_vec3();
                    let by = trim.truncate() - a.stick_trim;
                    a.move_trim(by);
                    s += by.extend(0.0);
                    swash.fade = DVec3::Z * swash.at.z;
                } else {
                    let trim = (a.stick_trim.extend(0.0)).as_dvec3() * full * damping / sas;
                    swash.fade = swash.controls_for(held - trim);
                }
                swash.automatic = false;
            }
            let to = swash.controls_for(sticks(s) * full * damping / sas + still);
            swash.fade *= (1.0 - dt / FADE).max(0.0) as f64;
            swash.move_to(to + swash.fade, h);
        }
        (Moves::Turn(_), None) => unreachable!("turns are flown"),
    }

    // --- the engines hold the rotor speed
    let limit = a.damage.throttle_cap.map_or(r.torque_limit, |cap| r.torque_limit.min(cap / 100.0));
    let drive = a.rotor_drive.unwrap_or(1.0) as f64;
    let mut torque = 0.0;
    let mut nr = a.heli.nr as f64;
    let motion = &a.fdm.motion;
    if let Some((rotor, rated)) = f.model.rotor(0)
        && let Some(Some(st)) = motion.rotors.first()
    {
        // (Started, it comes up as slowly as it has always.)
        let rate = if drive < 1.0 || nr < 0.9 { 1.0 / r.rotor_lag as f64 } else { GOVERN };
        let needs = rotor.power_for(st, rotor.nominal_rpm * drive, rate) / rated;
        let most = limit as f64 * nr.clamp(0.2, 1.0);
        let to = if a.fuel > 0.0 { needs.clamp(0.0, most) } else { 0.0 };
        swash.power += (to - swash.power) * (h / ENGINE_LAG).min(1.0);
        nr = st.rpm / rotor.nominal_rpm;
        torque = swash.power / nr.max(0.2);
    }
    c.engines = set(&swash);
    if rig.tandem && a.fdm.motion.rotors.len() > 1 {
        // (The same gearbox turns both.)
        if let (Some((aft, rated)), Some(st)) = (f.model.rotor(1), a.fdm.motion.rotors[1])
            && a.fuel > 0.0
        {
            let rpm = nr * aft.nominal_rpm;
            c.engines[1].spool = (aft.power_for(&st, rpm, 10.0) / rated).max(0.0);
        }
    }
    let idle = hands.collective < 0.1 && a.heli.vel.length() < jsb::PARKED;
    if a.brakes || (was_on_ground && idle) {
        c.brakes = [1.0; 3];
    } else if was_on_ground {
        let [left, right] = controls.toe_brakes.map(f64::from);
        c.brakes = [left, right, 0.0];
    }

    // --- the model
    let before = a.heli.vel;
    f.model.step(&mut a.fdm.motion, &c, &plane, h);
    if !a.fdm.motion.is_finite() {
        // Never seen; should it happen, it flies on from where it was.
        warn!("the flight model lost its numbers; starting it again");
        a.restart_motion();
        return;
    }
    let touching = a.fdm.motion.on_ground();
    let touched = touching && !was_on_ground;
    if touched {
        // (Judged as it came down; without crashes, or gently enough, the wheels take it.)
        let sink = before - Vec3::Y * under.deck_rate;
        let (.., roll) = a.euler();
        touchdown(a, k, r, sink, roll);
        jsb::soften(a, f, k, &plane, -before.y as f64, under.deck_rate);
    }
    let (_, pitch, roll) = a.euler();
    if touching && (pitch.abs() > ROLLED_OVER || roll.abs() > ROLLED_OVER) {
        if k.landing == 0 && !a.damage.fragile {
            jsb::soften(a, f, k, &plane, 0.0, under.deck_rate);
        } else {
            info!("helicopter crash: rolled over");
            a.ended = Some(FlightEnd::Crash);
        }
    }

    // --- what the game sees
    let m = &a.fdm.motion;
    let foot = m.position + m.attitude * jsb::foot(f, &c);
    a.orientation = jsb::attitude_bevy(m.attitude);
    let vel = jsb::to_bevy(m.velocity);
    a.gees = (-m.felt.z / G * 16.0).clamp(-64.0, 64.0) as f32;
    a.heli.rates = jsb::to_bevy(m.rates);
    a.altitude = -foot.z as f32;
    if touching {
        // Struts pressed in further than at rest: the picture stays on the ground.
        a.altitude = a.altitude.max(plane_height(&plane, foot.x, foot.y));
    }
    a.altitude = a.altitude.min(60000.0);
    if let Some(Some(st)) = m.rotors.first()
        && let Some((rotor, _)) = f.model.rotor(0)
    {
        a.heli.nr = (st.rpm / rotor.nominal_rpm) as f32;
    }
    let shown = swash.effect * swash.at * sas / full.max(DVec3::splat(0.1));
    a.roll_input = shown.x.clamp(-1.0, 1.0) as f32 * 126.0;
    a.pitch_input = shown.y.clamp(-1.0, 1.0) as f32 * 42.0;
    let st = &mut a.heli;
    st.vel = vel;
    st.torque = if a.fuel > 0.0 { torque as f32 } else { 0.0 };
    let horizontal = (vel - a.wind).with_y(0.0).length() / KNOT;
    st.etl = smoothstep(r.etl_knots.0, r.etl_knots.1, horizontal);
    st.angle = (st.angle + st.nr * DRAWN_REVS * std::f32::consts::TAU * dt)
        .rem_euclid(std::f32::consts::TAU);
    swash.side += (m.felt.y as f32 - swash.side) * (dt / SIDE).min(1.0);
    swash.told = vel;
    st.swash = swash;
    a.climb_rate = vel.y;
    a.ground_vel = vel;
    if a.fuel > 0.0 {
        let leak = if hands.collective > 0.0 { a.damage.fuel_leak / 2.0 } else { 0.0 };
        a.burn((r.fuel_burn * a.heli.torque + leak) * dt);
        a.fuel = a.fuel.max(0.0);
    }
    let (north, east) = (foot.x, foot.y);
    let (.., roll) = a.euler();
    judge_contact(a, k, &under, touching, false, roll, east, north, theater, dt);
    // Through the air; on the wheels over the ground (the airspeed reads nothing useful there).
    let speed = if a.on_ground { vel.length() } else { (vel - a.wind).length() };
    a.velocity = speed * 16.0;
    a.thrust = a.heli.torque * 100.0;
    a.stall_speed = 0.0;
    a.fpm = 0.0;
    a.trim = 0.0;
    a.lift = 512.0;
    pos.0 = wu_to_bevy(east, north, a.view_z() as f64);
    let (east, north, _) = bevy_to_wu(pos.0);
    a.fdm.told = (north, east, a.altitude);
    a.fdm.told_attitude = a.orientation;
    tf.rotation = a.orientation;
}

fn plane_height(p: &Plane, north: f64, east: f64) -> f32 {
    stealth_fdm::Ground::at(p, north, east).height as f32
}

/// The yaw rate (rad/s, about the body's axis) of a turn without sideslip at this bank and speed:
/// from 60 knots on, none below 30.
fn coordinated(a: &Aircraft, through: Vec3) -> DVec3 {
    let speed = through.with_y(0.0).length();
    let fast = smoothstep(COORDINATED.0, COORDINATED.1, speed / KNOT);
    let (_, pitch, roll) = a.euler();
    let rate = super::G * roll.sin() * pitch.cos() / speed.max(COORDINATED.0 * KNOT);
    DVec3::Z * (rate * fast) as f64
}

/// Damaged controls jitter in flight (roll, pitch stick).
fn jitter(a: &Aircraft, on_ground: bool) -> DVec3 {
    if a.damage.stick_jitter <= 0.0 || on_ground {
        return DVec3::ZERO;
    }
    let j = a.damage.stick_jitter as f64 / 126.0;
    DVec3::new(rand::random_range(-j..j), rand::random_range(-j..j), 0.0)
}
