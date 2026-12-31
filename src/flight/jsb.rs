//! The six-degree-of-freedom flight model: a Rust port of JSBSim (`stealth_fdm`) flies the
//! aircraft from its file in `assets/fdm`; this is what lies between it and the game.
//!
//! - The control laws (`modern::control_laws`) ask for roll, pitch and yaw rates. `Fcs` turns
//!   them into surface deflections: from what the aircraft's rotation does now, the model's own
//!   word on what each surface is worth in this air, and the surfaces' limits and speeds
//!   (incremental dynamic inversion). So one loop flies every type, stable or not.
//! - The older types' stick moves the surfaces themselves (`State::fly_by_hand`), helped by
//!   dampers and geared to the speed; the autopilot and the crash protection fly them by the
//!   loop too.
//! - Helicopters turn on their rotors (`heli::rotors`).
//! - The engine's rpm, afterburner, starting, damage and fuel are the game's (`engine`); the
//!   model makes thrust of them.
//! - The ground is the plane under the aircraft (runway, hill, a carrier's moving deck), its
//!   struts and tyres are the model's; landings, crashes and the mission's end are judged as in
//!   the classic model (`judge_contact`). The catapult and the wire pull with the force that
//!   gives the speeds `catapult_speed` and `wire_speed` ask for.
//!
//! The model works in feet, 1 to a world unit; its axes are north, east, down and forward,
//! right, down. Its position is the centre of gravity, the game's (`WorldPos`) the point under
//! it that stands on the ground.

use std::f32::consts::PI;
use std::sync::OnceLock;

use stealth_fdm::glam::{DMat3, DQuat, DVec3};
use stealth_fdm::{Controls, EngineInput, External, G, Ground, GroundPoint, Model, P};

use super::modern::{self, Aero, AirData, RateCommand, control_laws};
use super::*;

/// What the game knows of an aircraft beside its file.
pub struct Airframe {
    pub model: Model,
    /// How far the elevator, aileron and rudder go (rad), and how fast (rad/s).
    limits: DVec3,
    speeds: DVec3,
    /// The stick moves the surfaces, no flight computer between them.
    by_hand: bool,
    /// Sets the surfaces that go by themselves (leading edge flaps) or by a lever.
    others: fn(&Aircraft, &AirData, &mut Vec<(P, f64)>),
    /// A helicopter's controls as they are rigged.
    pub(super) rig: Option<heli::rotors::Rig>,
}

/// The aircraft with a file, each read the first time it is asked for, and whether the stick
/// moves the surfaces of each.
static AIRFRAMES: [(&str, bool, OnceLock<Option<Airframe>>); 24] = [
    ("f16", false, OnceLock::new()),
    ("f22", false, OnceLock::new()),
    ("f117", false, OnceLock::new()),
    ("f35c", false, OnceLock::new()),
    ("fa18e", false, OnceLock::new()),
    ("rafale", false, OnceLock::new()),
    ("typhoon", false, OnceLock::new()),
    ("tornado", false, OnceLock::new()),
    ("f4e", true, OnceLock::new()),
    ("f15e", true, OnceLock::new()),
    ("f14b", true, OnceLock::new()),
    ("f111", true, OnceLock::new()),
    ("a6", true, OnceLock::new()),
    ("a10", true, OnceLock::new()),
    ("av8b", true, OnceLock::new()),
    ("c5", true, OnceLock::new()),
    ("c130", true, OnceLock::new()),
    ("uh60", true, OnceLock::new()),
    ("ah1z", true, OnceLock::new()),
    ("rah66", true, OnceLock::new()),
    ("oh58", true, OnceLock::new()),
    ("ah64", true, OnceLock::new()),
    ("ch47", true, OnceLock::new()),
    ("mh60r", true, OnceLock::new()),
];

/// The aircraft of file `name`; `None` if it can't be read, or (in the browser) not yet.
pub fn airframe(name: &str) -> Option<&'static Airframe> {
    let (name, by_hand, frame) = AIRFRAMES.iter().find(|(n, ..)| *n == name)?;
    if frame.get().is_none() && !files::ready(name) {
        return None;
    }
    let read = || {
        let model = load(name)?;
        let (limits, speeds, others): (_, _, fn(&Aircraft, &AirData, &mut Vec<(P, f64)>)) =
            match *name {
                "f16" => {
                    (DVec3::new(0.436, 0.375, 0.524), DVec3::new(1.05, 2.5, 2.1), f16_surfaces)
                }
                "f22" => {
                    (DVec3::new(0.5236, 0.436, 0.524), DVec3::new(1.05, 2.5, 2.1), f22_surfaces)
                }
                "c5" | "c130" => (DVec3::new(0.436, 0.35, 0.5), DVec3::new(0.7, 0.9, 0.8), levers),
                _ => (DVec3::new(0.436, 0.35, 0.5), DVec3::new(1.05, 2.0, 1.6), levers),
            };
        let rotor = match *name {
            "uh60" => Some(heli::Rotor::UH60),
            "ah1z" => Some(heli::Rotor::AH1Z),
            "rah66" => Some(heli::Rotor::RAH66),
            "oh58" => Some(heli::Rotor::OH58),
            "ah64" => Some(heli::Rotor::AH64),
            "ch47" => Some(heli::Rotor::CH47),
            "mh60r" => Some(heli::Rotor::MH60R),
            _ => None,
        };
        let rig = rotor.map(|r| heli::rotors::Rig::of(&model, &r));
        Some(Airframe { model, limits, speeds, by_hand: *by_hand, others, rig })
    };
    frame.get_or_init(read).as_ref()
}

fn load(name: &str) -> Option<Model> {
    let model =
        files::read(name).and_then(|text| Model::parse(&text, &|part| files::read(part).ok()));
    model.inspect_err(|e| error!("flight model {name}: {e:#}")).ok()
}

/// What goes by the pilot's levers and the engines, as shares of their travel.
fn levers(a: &Aircraft, _: &AirData, out: &mut Vec<(P, f64)>) {
    let thrust = (a.thrust as f64 / 100.0).clamp(0.0, 1.0);
    out.push((P::FlapNorm, a.flap_extension() as f64));
    out.push((P::SpeedbrakeNorm, a.fdm.speedbrake));
    out.push((P::BayDoor, if a.bay_open { 1.0 } else { 0.0 }));
    out.push((P::WingSweep, a.wing_sweep as f64));
    out.push((P::IdleDrag, (1.0 - thrust).powi(2)));
    out.push((P::ThrustNorm, thrust));
}

/// The F-22's leading edge flaps follow the angle of attack.
fn f22_surfaces(a: &Aircraft, d: &AirData, out: &mut Vec<(P, f64)>) {
    levers(a, d, out);
    out.push((P::Lef, if a.on_ground { 0.0 } else { d.alpha.clamp(0.0, 0.6) as f64 }));
}

/// The F-16's leading edge flaps follow the angle of attack and the air (NASA TP-1538's
/// schedule); the flaps are its flaperons, both drooped.
fn f16_surfaces(a: &Aircraft, d: &AirData, out: &mut Vec<(P, f64)>) {
    let (_, sound) = modern::atmosphere(a.altitude);
    let q_over_p = 0.7 * (d.speed / sound).powi(2);
    let lef = (1.38 * d.alpha.to_degrees() - 9.05 * q_over_p + 1.45).clamp(-2.0, 25.0);
    out.push((P::Lef, if a.on_ground { -0.035 } else { lef.to_radians() as f64 }));
    out.push((P::Flaperon, 0.7 * a.flap_extension() as f64));
    let brake = if a.gear_down { 0.75 } else { 1.05 };
    out.push((P::SpeedbrakeRad, a.fdm.speedbrake * brake));
}

/// How hard the rates are chased (1/s), and the most angular acceleration asked for (rad/s^2):
/// roll, pitch, yaw.
const CHASE: DVec3 = DVec3::new(8.0, 9.0, 6.0);
const MOST_TURN: DVec3 = DVec3::new(30.0, 12.0, 6.0);
/// The share of the elevator's power that pitch commands use: the rest trims and stops them.
const PITCH_SHARE: f64 = 0.5;
/// The most the response asked for runs ahead of the aircraft's (rad/s: roll, pitch, yaw).
const MOST_AHEAD: Vec3 = Vec3::new(2.0, 0.2, 0.2);
/// The step of the pitch rate (rad/s) the elevator is to follow at its full speed.
const QUICK_STEP: f32 = 0.4;
/// Seconds between looks at what the surfaces are worth.
const LOOK_EVERY: f32 = 0.05;
/// Below this effect (rad/s^2 per rad) a surface is not driven to its stops for what it can't do.
const WEAK: f64 = 0.4;
/// The speed brake's travel (s).
const SPEEDBRAKE_TIME: f64 = 1.0;
/// Hard landings that count as good: the struts take this much sink (ft/s), the rest is lost.
const MOST_SINK: f64 = 12.0;
/// Rolling: the most sideways load the nose wheel steers (g).
const STEER_LOAD: f32 = 0.3;
/// Rolling faster than this (ft/s) with the steering let go, the nose wheel keeps it straight.
const STRAIGHT_FROM: f32 = 10.0;
/// How firmly it does (1/s).
const STRAIGHTEN: f32 = 2.5;
/// Sliding sideways by more than this share of its speed it isn't held.
const MOST_SLIDE: f32 = 0.05;
/// What it turns the wheel by against a steady push to the side: of the error a second, and at
/// most (rad).
const CRAB: f32 = 1.0;
const MOST_CRAB: f32 = 0.15;
/// A stopped aircraft at idle stands on its brakes below this speed (ft/s).
pub(super) const PARKED: f32 = 1.5;
/// By hand: the most the dampers move the elevator for a pitch rate (s), the least elevator (rad)
/// for a g, and how far past its stall's angle of attack a full pull takes a slow aircraft.
const MOST_DAMPING: f64 = 0.6;
const LEAST_PER_G: f64 = 0.004;
const PULL_PAST_STALL: f32 = 1.15;
/// By hand: the damping of the short period the damper makes up to, and the yaw's (1/s).
const DAMPED: f64 = 0.8;
const YAW_DAMPING: f64 = 2.0;
/// Auto trim by hand: seconds it takes to trim an error out, how fast the trim moves (rad/s) and
/// how it goes after the flight path (1/s).
const TRIM_TIME: f64 = 1.0;
const TRIM_SPEED: f64 = 0.12;
const TRIM_PATH: f32 = 0.35;
/// With the stick held the auto trim leaves this much of a difference alone (g, and as much
/// again for each g the stick asks for).
const TRIM_SLACK: f64 = 0.25;
/// Banks less than this (rad) the auto trim takes out.
const LEVELLED: f32 = 0.06;
/// What the reaction jets turn the aircraft by at full stick with their valves open (rad/s^2:
/// pitch, roll, yaw).
const JETS: DVec3 = DVec3::new(1.5, 3.0, 1.0);
/// On its tail or a wing at less than this speed (ft/s) it is set back on its wheels.
const TOPPLED_BELOW: f32 = 20.0;
/// How firmly the catapult and the wire hold the speed they want (of the error a step).
const HOLD: f64 = 0.3;

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct State {
    pub(super) motion: stealth_fdm::State,
    /// Where the elevator, aileron and rudder are (rad), and the speed brake (0..1).
    surfaces: DVec3,
    speedbrake: f64,
    /// What a radian of each surface does to the rotation (rad/s^2, a column each), and when
    /// that was looked at last.
    effect: DMat3,
    looked: f32,
    /// The pitch acceleration (rad/s^2) the elevator gives at its stop.
    pitch_power: f64,
    /// The load (g) a radian more angle of attack gives; 0 not known yet.
    per_alpha: f32,
    /// How fast the wing turns the nose back per radian of angle of attack (1/s^2), and how the
    /// air slows a roll and a pitch rate (1/s): negative.
    stiffness: f64,
    damping: (f64, f64),
    /// Flown by hand: where the elevator, aileron and rudder are trimmed to (rad), what the
    /// pilot's trim showed of it, and whether it was flown so last step.
    trim: DVec3,
    trim_shown: Vec2,
    by_hand: bool,
    /// What the catapult or the wire pulls beyond its first answer (ft/s^2).
    held: f64,
    /// Rolling with the steering let go: the heading kept.
    heading: f32,
    crabbed: f32,
    rolling: bool,
    /// The rates wanted last (body axes).
    wanted: DVec3,
    /// Where the game was told the aircraft is: north, east, altitude, attitude. Moved from
    /// outside since, the motion is moved along.
    pub(super) told: (f64, f64, f32),
    pub(super) told_attitude: Quat,
}

/// What an aircraft flown by hand is flown with.
struct Hand {
    /// Roll, pitch, pedals (right), -1..1, and the first two let go.
    stick: Vec3,
    pitch_free: bool,
    roll_free: bool,
    auto_trim: bool,
    /// The most load (g) a pull and a push take it from where it is trimmed; the roll rate of the
    /// full stick (rad/s).
    pull: f32,
    push: f32,
    roll_rate: f32,
    /// The load now, that of straight flight at this attitude, and the one to be trimmed to.
    load: f32,
    level: f32,
    hold: f32,
    bank: f32,
    /// The yaw rate of a clean turn at this bank.
    turn: f32,
    speed: f32,
    qbar: f32,
    alpha: f32,
    per_alpha: f32,
}

/// The game's directions (Bevy: east, up, south) and the model's (north, east, down).
pub(super) fn to_ned(v: Vec3) -> DVec3 {
    DVec3::new(-v.z as f64, v.x as f64, -v.y as f64)
}

pub(super) fn to_bevy(v: DVec3) -> Vec3 {
    Vec3::new(v.y as f32, -v.z as f32, -v.x as f32)
}

pub(super) fn attitude_ned(q: Quat) -> DQuat {
    let v = to_ned(Vec3::new(q.x, q.y, q.z));
    DQuat::from_xyzw(v.x, v.y, v.z, q.w as f64).normalize()
}

pub(super) fn attitude_bevy(q: DQuat) -> Quat {
    let v = to_bevy(DVec3::new(q.x, q.y, q.z));
    Quat::from_xyzw(v.x, v.y, v.z, q.w as f32).normalize()
}

/// The ground around the aircraft: a plane.
pub(super) struct Plane {
    north: f64,
    east: f64,
    height: f64,
    normal: DVec3,
    velocity: DVec3,
}

impl Plane {
    pub(super) fn under(a: &Aircraft, deck_rate: f32, north: f64, east: f64) -> Self {
        let f = a.orientation * Vec3::NEG_Z;
        let fwd = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::NEG_Z);
        let right = Vec3::new(-fwd.z, 0.0, fwd.x);
        let (pitch, roll) = a.ground_slope;
        let normal = (Vec3::Y - fwd * pitch.tan() + right * roll.tan()).normalize();
        Self {
            north,
            east,
            height: a.ground_altitude as f64,
            normal: to_ned(normal),
            velocity: DVec3::new(0.0, 0.0, -deck_rate as f64),
        }
    }
}

impl Ground for Plane {
    fn at(&self, north: f64, east: f64) -> GroundPoint {
        let n = self.normal;
        let rise = ((north - self.north) * n.x + (east - self.east) * n.y) / n.z;
        GroundPoint { height: self.height + rise, normal: n, velocity: self.velocity }
    }
}

/// The surfaces' positions as the model takes them.
fn positions(s: DVec3, others: &[(P, f64)]) -> Vec<(P, f64)> {
    let mut v = others.to_vec();
    v.extend([(P::Elevator, s.x), (P::Aileron, s.y), (P::Rudder, s.z)]);
    // (Nozzles that turn the thrust, the F-22's, go with the elevator.)
    v.push((P::Tvc, s.x * 0.667));
    v
}

impl State {
    /// Looks at what each surface does to the rotation in this air, helped by the reaction
    /// jets' `help` (rad/s^2 per radian).
    fn look(&mut self, f: &Airframe, inverse_inertia: DMat3, others: &[(P, f64)], help: DMat3) {
        const BY: f64 = 0.03;
        let column = |axis: DVec3| {
            // Away from the stops.
            let by = if (self.surfaces.dot(axis)) > 0.0 { -BY } else { BY };
            let there =
                f.model.moment_with(&self.motion, &positions(self.surfaces + axis * by, others));
            let here = f.model.moment_with(&self.motion, &positions(self.surfaces, others));
            inverse_inertia * (there - here) / by
        };
        self.effect = DMat3::from_cols(column(DVec3::X), column(DVec3::Y), column(DVec3::Z));
        self.effect += help;
        self.pitch_power = self.effect.x_axis.y.abs() * f.limits.x;
        if f.by_hand {
            let turned = |alpha: f64, rates: DVec3| {
                inverse_inertia
                    * (f.model.moment_at(&self.motion, alpha, rates)
                        - f.model.moment_at(&self.motion, -alpha, -rates))
                    / 2.0
            };
            self.stiffness = turned(BY, DVec3::ZERO).y / BY;
            let turning = |axis: DVec3| turned(0.0, axis * 0.1).dot(axis) / 0.1;
            self.damping = (turning(DVec3::X), turning(DVec3::Y));
        }
    }

    /// The change of the surfaces that changes the rotation's acceleration by `by`.
    fn surfaces_for(&self, by: DVec3) -> DVec3 {
        let e = self.effect;
        let square = e.transpose() * e + DMat3::from_diagonal(DVec3::splat(WEAK * WEAK));
        square.inverse() * (e.transpose() * by)
    }

    /// Moves the surfaces to turn the aircraft at `wanted` (rad/s, body axes).
    fn steer(&mut self, f: &Airframe, wanted: DVec3, dt: f64) {
        let turn = (wanted - self.wanted) / dt + (wanted - self.motion.rates) * CHASE;
        self.wanted = wanted;
        let by = turn.clamp(-MOST_TURN, MOST_TURN) - self.motion.pqr_dot;
        self.move_to(f, self.surfaces + self.surfaces_for(by), dt);
    }

    /// The pilot's stick and pedals move the surfaces. The stick's gearing goes with the air: a
    /// full pull is the elevator for the load limit, or slow for a little more than the stall's
    /// angle of attack; nothing holds it short of either once there. Dampers steady what is left
    /// of the motion; the trim holds the elevator the pilot (or the auto trim) sets.
    fn fly_by_hand(&mut self, f: &Airframe, h: &Hand, dt: f64) {
        let e = self.effect;
        // What a radian of elevator, aileron and rudder does (never nothing, nor the other way).
        let elevator = e.x_axis.y.min(-WEAK);
        let aileron = e.y_axis.x.max(WEAK);
        let rudder = e.z_axis.z.min(-WEAK);
        let v = h.speed.max(50.0) as f64;
        let per_alpha = h.per_alpha.max(0.05) as f64;
        let rates = self.motion.rates;

        // --- pitch
        let needed = self.stiffness / per_alpha + self.damping.1 * G / v;
        let per_g = (-needed / elevator).min(-LEAST_PER_G);
        // The rate that goes with the path's turning is not damped, only the rest.
        let natural = -self.damping.1 + per_alpha * G / v;
        let omega = (-self.stiffness).max(1.0).sqrt();
        let damper = ((2.0 * DAMPED * omega - natural) / -elevator).clamp(0.0, MOST_DAMPING);
        let turning = (h.load - h.level) as f64 * G / v;
        let taken_over = !self.by_hand;
        if taken_over {
            // Taken over from the wheels or the autopilot: trimmed as the aircraft flies now. By
            // all that turns it, the engines' push too (below the centre of gravity they raise
            // the nose), but for what slows the rotation it leaves the runway with: trimmed
            // against that, the nose went on up by itself.
            self.by_hand = true;
            let steady = self.motion.pqr_dot.y - self.damping.1 * (rates.y - turning);
            let still = self.surfaces.x - steady / elevator;
            self.trim.x = still + per_g * (h.hold - h.load) as f64;
            self.trim.y = if rates.x.abs() < 0.05 { self.surfaces.y } else { 0.0 };
            self.trim.z = 0.0;
        }
        let pull = h.stick.y as f64;
        let load = pull * if pull >= 0.0 { h.pull } else { h.push } as f64;
        if h.auto_trim && !taken_over {
            let mut error = (h.hold - h.load) as f64;
            if !h.pitch_free {
                // The stick held: the trim gives way where the aircraft does more than the stick
                // asks for (a lag is not that), and never adds to a pull, which may be into the
                // stall. (Left alone meanwhile, the trim of a slow aircraft was worth several g
                // once it was fast, more than the whole push of the stick: the nose could not
                // be brought down.)
                let over = error + load;
                let slack = TRIM_SLACK * (1.0 + load.abs());
                error = if over < 0.0 {
                    (over + slack).min(0.0)
                } else if pull < 0.0 {
                    (over - slack).max(0.0)
                } else {
                    0.0
                };
            }
            let want = error * per_g / TRIM_TIME.max(2.0 / omega);
            self.trim.x += want.clamp(-TRIM_SPEED, TRIM_SPEED) * dt;
        }
        let to_pitch = self.trim.x + per_g * load + damper * (rates.y - turning);

        // --- roll: the aileron that turns it at the rate the stick asks for.
        let roll_damping = (-self.damping.0).max(0.2);
        let more = (4.0 - roll_damping).max(0.0);
        if h.auto_trim && h.roll_free {
            // (Near level it is levelled: the propellers' torque leaves it leaning.)
            let lean = if h.bank.abs() < LEVELLED { h.bank as f64 * 0.3 } else { 0.0 };
            // Against the rate the roll is settling at, not the one it still has: a roll that is
            // dying out by itself after the stick was let go would be trimmed against all the
            // way, and the aircraft rolled back by as much as it had coasted.
            let settling = rates.x + self.motion.pqr_dot.x / (roll_damping + more);
            let by = -(settling + lean) * (roll_damping + more) / aileron;
            self.trim.y += by.clamp(-TRIM_SPEED, TRIM_SPEED) * dt;
        }
        let rate = (h.stick.x * h.roll_rate) as f64;
        let to_roll = self.trim.y + (rate * (roll_damping + more) - rates.x * more) / aileron;

        // --- yaw: the pedals, a damper for what a clean turn does not have.
        let clean = rates.x * h.alpha.clamp(-0.3, 0.5).tan() as f64 + h.turn as f64;
        let share = (modern::ROLL_Q_FULL / h.qbar.max(1.0)).min(1.0) as f64;
        let to_yaw = self.trim.z - h.stick.z as f64 * f.limits.z * share
            + (rates.z - clean) * YAW_DAMPING / -rudder;

        self.trim = self.trim.clamp(-f.limits * 0.8, f.limits * 0.8);
        self.move_to(f, DVec3::new(to_pitch, to_roll, to_yaw), dt);
        self.wanted = rates;
    }

    fn move_to(&mut self, f: &Airframe, to: DVec3, dt: f64) {
        let step = f.speeds * dt;
        let to = to.clamp(-f.limits, f.limits);
        self.surfaces += (to - self.surfaces).clamp(-step, step);
    }
}

/// The engines at the game's thrust setting and afterburner: the model's thrust goes with the
/// square of the core speed, the game's as `THROTTLE_CURVE` has it. The nozzles turn it, the open reaction jets take some off.
fn engines(a: &Aircraft, ae: &Aero, n: usize) -> Vec<EngineInput> {
    let bleed = ae.vtol.map_or(1.0, |v| 1.0 - v.rcs_bleed * modern::bleed_open(a.nozzle)) as f64;
    let t = (a.thrust / 100.0).clamp(0.0, 1.0);
    let e = EngineInput {
        running: a.thrust > 0.0 || (a.fuel > 0.0 && a.cores.iter().all(Option::is_none)),
        spool: t.powf(modern::THROTTLE_CURVE / 2.0) as f64,
        augment: a.afterburner as f64,
        health: bleed,
        // (Along the nose without nozzles that turn.)
        pitch: a.nozzle as f64,
        ..default()
    };
    vec![e; n]
}

/// What the reaction jets turn the aircraft by per radian of the surfaces they go with.
fn jets(a: &Aircraft, ae: &Aero, f: &Airframe) -> DMat3 {
    let open = ae.vtol.map_or(0.0, |_| modern::bleed_open(a.nozzle)) as f64;
    let power = JETS * open * (a.thrust as f64 / 100.0).clamp(0.0, 1.0) / f.limits;
    DMat3::from_cols(DVec3::Y * -power.x, DVec3::X * power.y, DVec3::Z * -power.z)
}

/// Sets the motion up from the game's speed and attitude: on the ground at rest on its wheels,
/// in the air trimmed, the nose raised above the flight path by what holds it.
fn set_up(a: &mut Aircraft, ae: &Aero, f: &Airframe, north: f64, east: f64, c: &mut Controls) {
    a.modern = modern::State::default();
    a.modern.init = true;
    a.modern.flap_pos = if a.flaps { 1.0 } else { 0.0 };
    let speed = a.velocity / 16.0;
    let mut vel = a.orientation * Vec3::NEG_Z * speed;
    if a.on_ground {
        vel.y = 0.0;
    }
    a.modern.vel = vel;
    let mut s = State::default();
    s.motion = stealth_fdm::State::new(
        DVec3::new(north, east, -a.altitude as f64),
        to_ned(vel),
        attitude_ned(a.orientation),
    );
    if !a.on_ground {
        let flat = a.orientation;
        let (_, _, roll) = a.euler();
        let gamma = vel.normalize_or_zero().y.clamp(-1.0, 1.0).asin();
        let load = modern::neutral_load(gamma, roll).max(0.0);
        let (sigma, _) = modern::atmosphere(a.altitude);
        let qbar = 0.5 * stealth_fdm::atmosphere::SL_DENSITY as f32 * sigma * speed * speed;
        let (per_alpha, _) = modern::wing(ae, a, qbar, sigma);
        let mut alpha = 0.0;
        let inverse_inertia = f.model.mass(c.fuel, c.stores).2.inverse();
        if per_alpha > 0.1 {
            for _ in 0..12 {
                a.orientation = (flat * Quat::from_rotation_x(alpha)).normalize();
                s.motion.attitude = attitude_ned(a.orientation);
                let d = AirData { alpha, ..air_data(a, ae, f, &s, vel) };
                let mut others = Vec::new();
                (f.others)(a, &d, &mut others);
                c.surfaces = positions(s.surfaces, &others);
                f.model.weigh(&mut s.motion, c);
                let lift =
                    s.motion.felt.dot(DVec3::new(alpha.sin() as f64, 0.0, -alpha.cos() as f64));
                s.look(f, inverse_inertia, &others, DMat3::ZERO);
                let pitch = DVec3::new(0.0, -s.motion.pqr_dot.y, 0.0);
                s.surfaces = (s.surfaces + s.surfaces_for(pitch)).clamp(-f.limits, f.limits);
                alpha = (alpha + (load - lift as f32 / G as f32) / per_alpha * 0.8)
                    .clamp(-0.1, modern::alpha_limit(ae, a));
            }
        }
        s.motion.restart();
        a.modern.hold = Some(gamma);
        a.modern.released = modern::HOLD_LATEST;
    }
    a.fdm = s;
    place(a, f, c, north, east);
}

/// Puts the centre of gravity over the game's position.
pub(super) fn place(a: &mut Aircraft, f: &Airframe, c: &Controls, north: f64, east: f64) {
    a.fdm.motion.attitude = attitude_ned(a.orientation);
    a.fdm.motion.position =
        DVec3::new(north, east, -a.altitude as f64) - a.fdm.motion.attitude * foot(f, c);
}

/// The game's position from the centre of gravity (ft, body axes): the point under it that is on
/// the ground when the aircraft stands there.
pub(super) fn foot(f: &Airframe, c: &Controls) -> DVec3 {
    let (height, pitch) = f.model.at_rest(c.fuel, c.stores);
    DVec3::new(-pitch.sin() * height, 0.0, pitch.cos() * height)
}

/// The air the aircraft flies in, at velocity `vel` over the ground.
fn air_data(a: &Aircraft, ae: &Aero, f: &Airframe, s: &State, vel: Vec3) -> AirData {
    let through = vel - a.wind;
    let speed = through.length();
    let vhat = if speed > 1.0 { through / speed } else { a.orientation * Vec3::NEG_Z };
    let vb = a.orientation.inverse() * through;
    let (alpha, beta) =
        if speed > 1.0 { ((-vb.y).atan2(-vb.z), vb.x.atan2(-vb.z)) } else { (0.0, 0.0) };
    let (sigma, _) = modern::atmosphere(a.altitude);
    let qbar = 0.5 * stealth_fdm::atmosphere::SL_DENSITY as f32 * sigma * speed * speed;
    let (per_alpha, stall_1g) = modern::wing(ae, a, qbar, sigma);
    // Past the stall the slope is no guide.
    let per_alpha = if s.per_alpha > 0.0 { s.per_alpha.max(per_alpha * 0.5) } else { per_alpha };
    let up = a.orientation * Vec3::Y;
    let lift = (up - vhat * up.dot(vhat)).normalize_or(up);
    let felt = to_bevy(s.motion.attitude * s.motion.felt);
    // In thin air no quicker than the elevator can follow: it moves far there, and would still be
    // on its way back long after the stick is let go, the nose going on up.
    let rate = (s.effect.x_axis.y.abs() * f.speeds.x) as f32;
    AirData {
        speed,
        vhat,
        alpha,
        beta,
        qbar,
        accel: to_bevy(s.motion.accel),
        climb: vel.y,
        per_alpha,
        load: Some(felt.dot(lift) / G as f32),
        pitch_power: (s.pitch_power * PITCH_SHARE) as f32,
        quickness: (rate / QUICK_STEP).sqrt().clamp(1.5, modern::PITCH_OMEGA),
        jet: ae.vtol.map_or(0.0, |v| v.jet_borne(a.nozzle, qbar)),
        stall_1g,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn step(
    a: &mut Aircraft,
    pos: &mut WorldPos,
    tf: &mut Transform,
    dt: f32,
    controls: &FlightControls,
    k: &FlightConstants,
    f: &Airframe,
    theater: Option<&Theater>,
) {
    let ae = &k.aero.swept(a.wing_sweep);
    a.time += dt;
    if a.ended.is_some() {
        return;
    }
    let h = dt as f64;
    let (east, north, _) = bevy_to_wu(pos.0);
    let mut c = Controls {
        engines: engines(a, ae, f.model.engine_count()),
        fuel: a.fuel as f64,
        gear: if a.gear_down { 1.0 } else { 0.0 },
        ..Default::default()
    };
    if !a.modern.init {
        set_up(a, ae, f, north, east, &mut c);
    } else if a.fdm.told != (north, east, a.altitude) || a.fdm.told_attitude != a.orientation {
        place(a, f, &c, north, east);
    }
    modern::move_flaps(a, dt);
    if let Some(v) = &ae.vtol {
        modern::move_nozzles(a, v, controls, dt);
    }
    let sticks = modern::shaped_sticks(a, controls, k);
    engine(a, controls, k, dt);
    c.engines = engines(a, ae, f.model.engine_count());
    c.fuel = a.fuel as f64;
    let under = look_down(a, k, false, east, north, theater);
    let plane = Plane::under(a, under.deck_rate, north, east);

    // --- the controls
    let was_on_ground = a.on_ground;
    let vel = a.modern.vel;
    let mut d = air_data(a, ae, f, &a.fdm, vel);
    let load = (a.gees / 16.0).max(1.0);
    // (Jet-borne the engine holds it up: no stall warnings.)
    a.stall_speed = d.stall_1g * load.sqrt() * 16.0 * (1.0 - 2.0 * d.jet).max(0.0);
    if d.jet > 0.5 {
        a.autopilot_alt = 0.0;
    }
    let brake = if a.brakes && !was_on_ground { 1.0 } else { 0.0 };
    let travel = h / SPEEDBRAKE_TIME;
    a.fdm.speedbrake += (brake - a.fdm.speedbrake).clamp(-travel, travel);
    let mut others = Vec::new();
    (f.others)(a, &d, &mut others);
    let (weight, _, inertia) = f.model.mass(c.fuel, c.stores);
    let mass = weight / G;
    let help = jets(a, ae, f);
    a.fdm.looked -= dt;
    if a.fdm.looked <= 0.0 {
        a.fdm.looked = LOOK_EVERY;
        a.fdm.look(f, inertia.inverse(), &others, help);
        a.fdm.per_alpha = (f.model.lift_slope(&a.fdm.motion) / weight) as f32;
    }
    let (heading, pitch, _) = a.euler();
    if was_on_ground {
        let flat = Vec3::new(heading.sin(), 0.0, -heading.cos());
        let along = vel.dot(flat);
        // The catapult throws it, the wire pulls it in, by the speeds they have it at.
        let launch = if ae.vtol.is_none() { a.catapult_speed(dt) } else { None };
        let wire = a.wire_speed(dt);
        if let Some(v) = wire.or(launch) {
            let across = Vec3::new(-flat.z, 0.0, flat.x);
            let want = flat * (v / 16.0);
            let error = want - vel.with_y(0.0);
            // (Sideways it only holds; the tyres do the rest.)
            let force =
                (flat * error.dot(flat) + across * error.dot(across) * 0.3) * (HOLD as f32 / dt);
            let body = a.fdm.motion.attitude.conjugate() * (to_ned(force) * mass);
            // The hook is behind the centre of gravity and below it; the shuttle pulls level.
            let mut at = a.fdm.motion.cg;
            if wire.is_some() {
                let height = f.model.at_rest(c.fuel, c.stores).0;
                at += DVec3::new(height, 0.0, -0.15 * height) * 12.0;
            }
            c.external.push(External { at, force: body, moment: DVec3::ZERO });
        } else {
            a.fdm.held = 0.0;
        }
        // The stick raises the nose once there is the air for it, up to where the tail is safe;
        // released it comes down gently.
        let rest = a.ground_slope.0 + f.model.at_rest(c.fuel, c.stores).1 as f32;
        a.fdm.by_hand = false;
        let nose_up = pitch - rest > 0.012;
        let pull = controls.pitch.clamp(-1.0, 1.0);
        let rate = if launch.is_some() || wire.is_some() {
            None
        } else if pull > 0.05 {
            let room = (modern::MAX_GROUND_PITCH + rest - pitch) * 3.0;
            Some((pull * ae.rotate_rate).min(room))
        } else {
            nose_up.then_some(-0.5 * ae.rotate_rate)
        };
        match rate {
            Some(q) if d.qbar > 5.0 => {
                a.fdm.steer(f, DVec3::new(0.0, q as f64, 0.0), h);
                // The wheels hold it level and straight.
                a.fdm.surfaces.y *= 1.0 - h;
                a.fdm.surfaces.z *= 1.0 - h;
            }
            _ => {
                let to = DVec3::new(0.0, 0.0, 0.0);
                a.fdm.wanted = a.fdm.motion.rates;
                a.fdm.move_to(f, to, h);
            }
        }
        let st = &mut a.modern;
        (st.rates, st.q_dot, st.released, st.hold) = (Vec3::ZERO, 0.0, 0.0, None);
        // The nose wheel by the rudder, else the stick: the angle that turns it as fast as asked.
        if launch.is_none() && wire.is_none() {
            // (One toe brake turns it as well, hands off or not.)
            let steer = if sticks.z != 0.0 { sticks.z } else { sticks.x };
            let steer = (steer + controls.brake_steer()).clamp(-1.0, 1.0);
            let v = along.max(1.0);
            // Hands off it rolls straight on, whatever the propellers' torque or the wind do.
            // (Not while it slides sideways off a crooked landing: held so it would tip over.)
            let across = vel.dot(Vec3::new(-flat.z, 0.0, flat.x));
            let slides = across.abs() > MOST_SLIDE * v;
            if steer != 0.0 || v < STRAIGHT_FROM || !a.fdm.rolling || slides {
                a.fdm.heading = heading;
                a.fdm.crabbed = 0.0;
            }
            let off = (a.fdm.heading - heading + PI).rem_euclid(TAU) - PI;
            a.fdm.crabbed = (a.fdm.crabbed + off * CRAB * dt).clamp(-MOST_CRAB, MOST_CRAB);
            let rate = off * STRAIGHTEN
                + steer
                    * (0.6 * (1.0 - v / 250.0))
                        .clamp(0.06, 0.6)
                        .min(super::taxi_yaw_limit(v))
                        .min(STEER_LOAD * G as f32 / v);
            let wheels = |ahead: bool| {
                let on = f.model.contacts.iter().filter(move |c| c.wheel);
                on.map(|c| c.at.x).fold(if ahead { f64::MAX } else { f64::MIN }, |m, x| {
                    if ahead { m.min(x) } else { m.max(x) }
                })
            };
            let base = (wheels(false) - wheels(true)) / 12.0;
            let most = f.model.contacts.iter().map(|c| c.max_steer).fold(0.01, f64::max);
            let angle = (rate as f64 * base / v as f64).atan() + a.fdm.crabbed as f64;
            c.steer = (angle / most).clamp(-1.0, 1.0);
        } else {
            // It rolls on the way the catapult or the wire leaves it.
            a.fdm.heading = heading;
            a.fdm.crabbed = 0.0;
        }
        let idle = a.set_thrust <= 0.0 && a.catapult.is_none();
        if a.brakes || (idle && vel.length() < PARKED) {
            c.brakes = [1.0; 3];
        } else {
            let [left, right] = controls.toe_brakes.map(f64::from);
            c.brakes = [left, right, 0.0];
        }
        a.roll_input = 0.0;
        a.pitch_input = 0.0;
        a.fdm.rolling = true;
    } else {
        a.catapult = None;
        a.fdm.rolling = false;
        // Flown by hand the trim is the elevator's, not the control laws' (which would add it to
        // the rates they ask for); what the pilot has moved it since is moved there.
        let moved = a.stick_trim - a.fdm.trim_shown;
        if f.by_hand {
            a.fdm.trim.x -= moved.y as f64 * f.limits.x;
            a.fdm.trim.y += moved.x as f64 * f.limits.y;
            a.stick_trim = Vec2::ZERO;
        }
        let want = control_laws(a, controls, k, ae, &d, sticks, dt);
        if f.by_hand && !want.automatic && d.jet <= 0.0 {
            let hand = hand(a, controls, ae, &d, sticks);
            a.fdm.fly_by_hand(f, &hand, h);
            // The loop takes over from the motion as it is.
            let r = a.fdm.motion.rates;
            a.modern.rates = Vec3::new(r.x as f32, r.y as f32, r.z as f32);
            a.modern.q_dot = 0.0;
        } else {
            a.fdm.by_hand = false;
            follow(a, f, &want, &d, dt);
        }
        if f.by_hand {
            let t = a.fdm.trim / f.limits;
            let shown = Vec2::new(t.y as f32, -t.x as f32);
            a.stick_trim = shown.clamp(Vec2::splat(-TRIM_MAX), Vec2::splat(TRIM_MAX));
            a.fdm.trim_shown = a.stick_trim;
        }
        a.roll_input = a.modern.rates.x / ae.roll_rate * 126.0;
        a.pitch_input = sticks.y * 42.0;
    }
    // --- the model
    c.surfaces = positions(a.fdm.surfaces, &others);
    c.wind = to_ned(a.wind);
    if let Some(v) = &ae.vtol {
        let at = a.fdm.motion.cg;
        let turn = inertia * (help * a.fdm.surfaces);
        // The air the engine swallows has to be brought up to speed.
        let drag = v.momentum_drag * (a.thrust / 100.0).clamp(0.0, 1.0) * d.jet;
        let drag = a.fdm.motion.attitude.conjugate() * to_ned((a.wind - vel) * drag) * mass;
        c.external.push(External { at, force: drag, moment: turn });
    }
    let sink = a.fdm.motion.velocity.z;
    f.model.step(&mut a.fdm.motion, &c, &plane, h);
    if !a.fdm.motion.is_finite() {
        // Never seen; should it happen, it flies on from where it was.
        warn!("the flight model lost its numbers; starting it again");
        a.restart_motion();
        return;
    }
    let touching = a.fdm.motion.on_ground();
    let touched = touching && !was_on_ground;
    // (Come to rest on its tail or a wing it would stay there.)
    let (_, pitch, roll) = a.euler();
    let toppled =
        touching && vel.length() < TOPPLED_BELOW && (pitch.abs() > 0.4 || roll.abs() > 0.3);
    if touched || toppled {
        soften(a, f, k, &plane, sink, under.deck_rate);
    }

    // --- what the game sees
    let m = &a.fdm.motion;
    let foot = m.position + m.attitude * foot(f, &c);
    a.orientation = attitude_bevy(m.attitude);
    let vel = to_bevy(m.velocity);
    let felt = -m.felt.z as f32 / G as f32;
    let flat_ground = plane.at(foot.x, foot.y).height as f32;
    a.altitude = -foot.z as f32;
    if touching {
        // Struts pressed in further than at rest: the picture stays on the ground.
        a.altitude = a.altitude.max(flat_ground);
    }
    a.altitude = a.altitude.min(60000.0);
    let (north, east) = (foot.x, foot.y);
    a.climb_rate = if touched { -sink as f32 } else { vel.y };
    a.modern.vel = vel;
    a.ground_vel = vel;
    a.gees = if touching { 16.0 } else { (felt * 16.0).clamp(-k.max_gees, k.max_gees) };
    let (_, _, roll) = a.euler();
    judge_contact(a, k, &under, touching, touched, roll, east, north, theater, dt);
    d = air_data(a, ae, f, &a.fdm, vel);
    a.velocity = if a.on_ground {
        // On its wheels the airspeed is the air's along the nose, as in the classic model.
        let nose = (a.orientation * Vec3::NEG_Z).with_y(0.0).normalize_or_zero();
        (vel - a.wind).dot(nose).max(0.0) * 16.0
    } else {
        d.speed * 16.0
    };
    let alpha = if d.speed > 1.0 && !a.on_ground { d.alpha } else { 0.0 };
    a.fpm = to_bam(alpha);
    a.trim = a.fpm * roll.cos();
    a.lift = a.fpm + 512.0;
    pos.0 = wu_to_bevy(east, north, a.view_z() as f64);
    let (east, north, _) = bevy_to_wu(pos.0);
    a.fdm.told = (north, east, a.altitude);
    a.fdm.told_attitude = a.orientation;
    tf.rotation = a.orientation;
}

/// Flies the rates the control laws want.
fn follow(a: &mut Aircraft, f: &Airframe, want: &RateCommand, d: &AirData, dt: f32) {
    // Their response: pitch of the second order, roll and yaw with a short lag, as the point-mass
    // model's.
    let omega = d.quickness;
    let st = &mut a.modern;
    st.q_dot +=
        (omega * omega * (want.q - st.rates.y) - 2.0 * modern::PITCH_ZETA * omega * st.q_dot) * dt;
    st.q_dot = st.q_dot.clamp(-d.pitch_power, d.pitch_power);
    st.rates.y += st.q_dot * dt;
    st.rates.x += (want.p - st.rates.x) * (dt / modern::TAU_ROLL).min(1.0);
    st.rates.z += (want.r - st.rates.z) * (dt / modern::TAU_RATE).min(1.0);
    // What the surfaces can't do is not asked for ever harder. (What it does now, about the same
    // axes: the roll's, which is not quite the body's, and the wings' and the spine's.)
    let m = &a.fdm.motion;
    let axis = m.attitude.conjugate() * to_ned(want.roll_axis);
    let roll = m.rates.x / axis.x.max(0.3);
    let got = (m.rates - axis * roll).as_vec3();
    let near = |want: f32, got: f32, by: f32| want.clamp(got - by, got + by);
    st.rates.x = near(st.rates.x, roll as f32, MOST_AHEAD.x);
    st.rates.y = near(st.rates.y, got.y, MOST_AHEAD.y);
    st.rates.z = near(st.rates.z, got.z, MOST_AHEAD.z);
    let r = st.rates;
    let axes = a.orientation;
    let turn = want.roll_axis * r.x + axes * Vec3::X * r.y - axes * Vec3::Y * r.z;
    let turn = a.fdm.motion.attitude.conjugate() * to_ned(turn);
    a.fdm.steer(f, turn, dt as f64);
}

/// The pilot's hand on an aircraft without a flight computer, and what there is to fly.
fn hand(a: &Aircraft, controls: &FlightControls, ae: &Aero, d: &AirData, sticks: Vec3) -> Hand {
    let (_, _, roll) = a.euler();
    let gamma = d.vhat.y.clamp(-1.0, 1.0).asin();
    let load = d.load.unwrap_or(1.0);
    let v = d.speed.max(50.0);
    let g = G as f32;
    // Let go, it holds its path (the load of a turn at this bank, 1 g out of a steep dive), and
    // goes back to the one it had.
    let level = modern::neutral_load(gamma, roll);
    let steep = modern::smooth(
        (-gamma - modern::HOLD_STEEPEST) / (modern::ONE_G_FROM - modern::HOLD_STEEPEST),
    );
    let mut hold = level + (modern::neutral_load(0.0, roll) - level) * steep;
    if let Some(path) = a.modern.hold {
        hold += (path - gamma) * TRIM_PATH * roll.cos() * v / g;
    }
    // (No more of the stall's angle of attack than the fly-by-wire types take.)
    // (The slope of the figures: the file's has kinks that would jolt the gearing.)
    let (sigma, _) = modern::atmosphere(a.altitude);
    let per_alpha = modern::wing(ae, a, d.qbar, sigma).0.max(1e-3);
    hold = hold.min(load + (modern::ALPHA_FREE - d.alpha) * per_alpha);
    // The stick's ends, from 1 g: the load limits, slow the stall.
    let stall = ae.alpha_stall + ae.alpha_flaps * a.flap_extension();
    let trimmed = d.alpha + (1.0 - load) / per_alpha;
    let pull = (ae.n_max - 1.0).min((stall * PULL_PAST_STALL - trimmed) * per_alpha).max(0.1);
    let push = (1.0 - ae.n_min).min((trimmed - ae.alpha_stall_neg) * per_alpha).max(0.1);
    let (roll_fault, pitch_fault) = a.damage.control_bias(a.time);
    let rate = ae.roll_rate * (d.qbar / modern::ROLL_Q_FULL).clamp(0.25, 1.0);
    let (roll_free, _) = stick_released(controls);
    Hand {
        stick: sticks + Vec3::new(roll_fault, pitch_fault, 0.0),
        // (The pilot's own: the turbulence that shakes it with the gear out is not his hand,
        // and it kept the auto trim off while the aircraft sank back to the runway.)
        pitch_free: controls.pitch.powi(2) < modern::STICK_FREE,
        roll_free,
        auto_trim: a.auto_trim,
        pull,
        push,
        roll_rate: rate,
        load,
        level: gamma.cos() * roll.cos(),
        hold,
        bank: roll,
        turn: g * roll.sin() * gamma.cos() / v,
        speed: d.speed,
        qbar: d.qbar,
        alpha: d.alpha,
        per_alpha,
    }
}

/// A first touch the landing rules let pass is one the struts take: the sink past what they are
/// made for is lost; without crashes the aircraft is set down on its wheels however it came.
pub(super) fn soften(
    a: &mut Aircraft,
    f: &Airframe,
    k: &FlightConstants,
    p: &Plane,
    sink: f64,
    deck: f32,
) {
    let m = &mut a.fdm.motion;
    let over = sink + deck as f64 - MOST_SINK;
    if over > 0.0 {
        m.velocity.z = MOST_SINK - deck as f64;
        m.restart();
    }
    if k.landing > 0 {
        return;
    }
    let q = attitude_bevy(m.attitude);
    a.orientation = q;
    let (heading, pitch, roll) = a.euler();
    if roll.abs() < 0.15 && (-0.03..modern::MAX_GROUND_PITCH + 0.05).contains(&pitch) {
        return;
    }
    a.orientation = Aircraft::from_euler(heading, pitch.clamp(0.0, modern::MAX_GROUND_PITCH), 0.0);
    let m = &mut a.fdm.motion;
    m.attitude = attitude_ned(a.orientation);
    m.rates = DVec3::ZERO;
    m.velocity.z = -deck as f64;
    // Its lowest wheel on the ground.
    let low = f.model.contacts.iter().filter(|c| c.wheel).map(|c| {
        let r = DVec3::new(m.cg.x - c.at.x, c.at.y - m.cg.y, m.cg.z - c.at.z) / 12.0;
        let at = m.position + m.attitude * r;
        -at.z - p.at(at.x, at.y).height
    });
    let low = low.fold(f64::MAX, f64::min);
    if low.is_finite() && low < f64::MAX {
        m.position.z += low;
    }
    m.restart();
}

pub mod files;

#[cfg(test)]
mod tests;
