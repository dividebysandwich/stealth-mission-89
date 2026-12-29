//! The six-degree-of-freedom flight model: a Rust port of JSBSim (`stealth_fdm`) flies the
//! aircraft from its file in `assets/fdm`; this is what lies between it and the game.
//!
//! - The control laws (`modern::control_laws`) ask for roll, pitch and yaw rates. `Fcs` turns
//!   them into surface deflections: from what the aircraft's rotation does now, the model's own
//!   word on what each surface is worth in this air, and the surfaces' limits and speeds
//!   (incremental dynamic inversion). So one loop flies every type, stable or not.
//! - The engine's rpm, afterburner, starting, damage and fuel are the game's (`engine`); the
//!   model makes thrust of them.
//! - The ground is the plane under the aircraft (runway, hill, a carrier's moving deck), its
//!   struts and tyres are the model's; landings, crashes and the mission's end are judged as in
//!   the other models (`judge_contact`). The catapult and the wire pull with the force that
//!   gives the speeds `catapult_speed` and `wire_speed` ask for.
//!
//! The model works in feet, 1 to a world unit; its axes are north, east, down and forward,
//! right, down. Its position is the centre of gravity, the game's (`WorldPos`) the point under
//! it that stands on the ground.

use std::sync::OnceLock;

use stealth_fdm::glam::{DMat3, DQuat, DVec3};
use stealth_fdm::{Controls, EngineInput, External, G, Ground, GroundPoint, Model, P};

use super::modern::{self, Aero, AirData, control_laws};
use super::*;

/// What the game knows of an aircraft beside its file.
pub struct Airframe {
    pub model: Model,
    /// How far the elevator, aileron and rudder go (rad), and how fast (rad/s).
    limits: DVec3,
    speeds: DVec3,
    /// Sets the surfaces that go by themselves (leading edge flaps) or by a lever.
    others: fn(&Aircraft, &AirData, &mut Vec<(P, f64)>),
}

/// The aircraft with a file, each read the first time it is asked for.
static AIRFRAMES: [(&str, OnceLock<Option<Airframe>>); 8] = [
    ("f16", OnceLock::new()),
    ("f22", OnceLock::new()),
    ("f117", OnceLock::new()),
    ("f35c", OnceLock::new()),
    ("fa18e", OnceLock::new()),
    ("rafale", OnceLock::new()),
    ("typhoon", OnceLock::new()),
    ("tornado", OnceLock::new()),
];

/// The aircraft of file `name`.
pub fn airframe(name: &str) -> Option<&'static Airframe> {
    let (name, frame) = AIRFRAMES.iter().find(|(n, _)| *n == name)?;
    frame
        .get_or_init(|| {
            let model = load(name)?;
            Some(match *name {
                "f16" => Airframe {
                    model,
                    limits: DVec3::new(0.436, 0.375, 0.524),
                    speeds: DVec3::new(1.05, 2.5, 2.1),
                    others: f16_surfaces,
                },
                "f22" => Airframe {
                    model,
                    limits: DVec3::new(0.5236, 0.436, 0.524),
                    speeds: DVec3::new(1.05, 2.5, 2.1),
                    others: f22_surfaces,
                },
                _ => Airframe {
                    model,
                    limits: DVec3::new(0.436, 0.35, 0.5),
                    speeds: DVec3::new(1.05, 2.0, 1.6),
                    others: levers,
                },
            })
        })
        .as_ref()
}

fn load(name: &str) -> Option<Model> {
    let read = |name: &str| crate::asset_path::read_to_string(&format!("fdm/{name}.xml"));
    let model = read(name).and_then(|text| Model::parse(&text, &|engine| read(engine).ok()));
    model.inspect_err(|e| error!("assets/fdm/{name}.xml: {e:#}")).ok()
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
/// A stopped aircraft at idle stands on its brakes below this speed (ft/s).
const PARKED: f32 = 1.5;
/// How firmly the catapult and the wire hold the speed they want (of the error a step).
const HOLD: f64 = 0.3;

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct State {
    motion: stealth_fdm::State,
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
    /// What the catapult or the wire pulls beyond its first answer (ft/s^2).
    held: f64,
    /// The rates wanted last (body axes).
    wanted: DVec3,
    /// Where the game was told the aircraft is: north, east, altitude, attitude. Moved from
    /// outside since, the motion is moved along.
    told: (f64, f64, f32),
    told_attitude: Quat,
}

/// The game's directions (Bevy: east, up, south) and the model's (north, east, down).
fn to_ned(v: Vec3) -> DVec3 {
    DVec3::new(-v.z as f64, v.x as f64, -v.y as f64)
}

fn to_bevy(v: DVec3) -> Vec3 {
    Vec3::new(v.y as f32, -v.z as f32, -v.x as f32)
}

fn attitude_ned(q: Quat) -> DQuat {
    let v = to_ned(Vec3::new(q.x, q.y, q.z));
    DQuat::from_xyzw(v.x, v.y, v.z, q.w as f64).normalize()
}

fn attitude_bevy(q: DQuat) -> Quat {
    let v = to_bevy(DVec3::new(q.x, q.y, q.z));
    Quat::from_xyzw(v.x, v.y, v.z, q.w as f32).normalize()
}

/// The ground around the aircraft: a plane.
struct Plane {
    north: f64,
    east: f64,
    height: f64,
    normal: DVec3,
    velocity: DVec3,
}

impl Plane {
    fn under(a: &Aircraft, deck_rate: f32, north: f64, east: f64) -> Self {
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
    /// Looks at what each surface does to the rotation in this air.
    fn look(&mut self, f: &Airframe, inverse_inertia: DMat3, others: &[(P, f64)]) {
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
        self.pitch_power = self.effect.x_axis.y.abs() * f.limits.x;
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

    fn move_to(&mut self, f: &Airframe, to: DVec3, dt: f64) {
        let step = f.speeds * dt;
        let to = to.clamp(-f.limits, f.limits);
        self.surfaces += (to - self.surfaces).clamp(-step, step);
    }
}

/// The engines at the game's thrust setting and afterburner: the model's thrust goes with the
/// square of the core speed, the game's as `THROTTLE_CURVE` has it.
fn engines(a: &Aircraft, n: usize) -> Vec<EngineInput> {
    let t = (a.thrust / 100.0).clamp(0.0, 1.0);
    let e = EngineInput {
        running: a.thrust > 0.0 || (a.fuel > 0.0 && a.cores.iter().all(Option::is_none)),
        spool: t.powf(modern::THROTTLE_CURVE / 2.0) as f64,
        augment: a.afterburner as f64,
        health: 1.0,
        ..Default::default()
    };
    vec![e; n]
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
                let d = AirData { alpha, ..air_data(a, ae, &s, vel) };
                let mut others = Vec::new();
                (f.others)(a, &d, &mut others);
                c.surfaces = positions(s.surfaces, &others);
                f.model.weigh(&mut s.motion, c);
                let lift =
                    s.motion.felt.dot(DVec3::new(alpha.sin() as f64, 0.0, -alpha.cos() as f64));
                s.look(f, inverse_inertia, &others);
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
fn place(a: &mut Aircraft, f: &Airframe, c: &Controls, north: f64, east: f64) {
    a.fdm.motion.attitude = attitude_ned(a.orientation);
    a.fdm.motion.position =
        DVec3::new(north, east, -a.altitude as f64) - a.fdm.motion.attitude * foot(f, c);
}

/// The game's position from the centre of gravity (ft, body axes): the point under it that is on
/// the ground when the aircraft stands there.
fn foot(f: &Airframe, c: &Controls) -> DVec3 {
    let (height, pitch) = f.model.at_rest(c.fuel, c.stores);
    DVec3::new(-pitch.sin() * height, 0.0, pitch.cos() * height)
}

/// The air the aircraft flies in, at velocity `vel` over the ground.
fn air_data(a: &Aircraft, ae: &Aero, s: &State, vel: Vec3) -> AirData {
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
        jet: 0.0,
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
        engines: engines(a, f.model.engine_count()),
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
    let sticks = modern::shaped_sticks(a, controls, k);
    engine(a, controls, k, dt);
    c.engines = engines(a, f.model.engine_count());
    c.fuel = a.fuel as f64;
    let under = look_down(a, k, false, east, north, theater);
    let plane = Plane::under(a, under.deck_rate, north, east);

    // --- the controls
    let was_on_ground = a.on_ground;
    let vel = a.modern.vel;
    let mut d = air_data(a, ae, &a.fdm, vel);
    let load = (a.gees / 16.0).max(1.0);
    a.stall_speed = d.stall_1g * load.sqrt() * 16.0;
    let brake = if a.brakes && !was_on_ground { 1.0 } else { 0.0 };
    let travel = h / SPEEDBRAKE_TIME;
    a.fdm.speedbrake += (brake - a.fdm.speedbrake).clamp(-travel, travel);
    let mut others = Vec::new();
    (f.others)(a, &d, &mut others);
    let (weight, _, inertia) = f.model.mass(c.fuel, c.stores);
    let mass = weight / G;
    a.fdm.looked -= dt;
    if a.fdm.looked <= 0.0 {
        a.fdm.looked = LOOK_EVERY;
        a.fdm.look(f, inertia.inverse(), &others);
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
        let rest = a.ground_slope.0;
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
            let steer = if sticks.z != 0.0 { sticks.z } else { sticks.x };
            let v = along.max(1.0);
            let rate = steer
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
            c.steer = ((rate as f64 * base / v as f64).atan() / most).clamp(-1.0, 1.0);
        }
        let idle = a.set_thrust <= 0.0 && a.catapult.is_none();
        if a.brakes || (idle && vel.length() < PARKED) {
            c.brakes = [1.0; 3];
        }
        a.roll_input = 0.0;
        a.pitch_input = 0.0;
    } else {
        a.catapult = None;
        let want = control_laws(a, controls, k, ae, &d, sticks, dt);
        // The response to them: pitch of the second order, roll and yaw with a short lag, as the
        // point-mass model's.
        // In thin air no quicker than the elevator can follow: it moves far there, and would
        // still be on its way back long after the stick is let go, the nose going on up.
        let follow = (a.fdm.effect.x_axis.y.abs() * f.speeds.x) as f32;
        let omega = (follow / QUICK_STEP).sqrt().clamp(1.5, modern::PITCH_OMEGA);
        let st = &mut a.modern;
        st.q_dot += (omega * omega * (want.q - st.rates.y)
            - 2.0 * modern::PITCH_ZETA * omega * st.q_dot)
            * dt;
        st.q_dot = st.q_dot.clamp(-d.pitch_power, d.pitch_power);
        st.rates.y += st.q_dot * dt;
        st.rates.x += (want.p - st.rates.x) * (dt / modern::TAU_ROLL).min(1.0);
        st.rates.z += (want.r - st.rates.z) * (dt / modern::TAU_RATE).min(1.0);
        // What the surfaces can't do is not asked for ever harder. (What it does now, about the
        // same axes: the roll's, which is not quite the body's, and the wings' and the spine's.)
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
        a.fdm.steer(f, turn, h);
        a.roll_input = r.x / ae.roll_rate * 126.0;
        a.pitch_input = sticks.y * 42.0;
    }
    // --- the model
    c.surfaces = positions(a.fdm.surfaces, &others);
    c.wind = to_ned(a.wind);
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
    if touched {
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
    d = air_data(a, ae, &a.fdm, vel);
    a.velocity = if a.on_ground {
        // On its wheels the airspeed is the air's along the nose, as in the other models.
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

/// A first touch the landing rules let pass is one the struts take: the sink past what they are
/// made for is lost; without crashes the aircraft is set down on its wheels however it came.
fn soften(a: &mut Aircraft, f: &Airframe, k: &FlightConstants, p: &Plane, sink: f64, deck: f32) {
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

#[cfg(test)]
mod tests;
