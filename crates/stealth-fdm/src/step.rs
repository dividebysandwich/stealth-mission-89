//! One step of an aircraft's motion (FGPropagate, FGAuxiliary, FGAerodynamics, FGAircraft,
//! FGAccelerations), in JSBSim's order: the motion goes on with the last step's accelerations,
//! then the forces are worked out where that leaves the aircraft.

use glam::{DMat3, DQuat, DVec3};
use serde::{Deserialize, Serialize};

use crate::atmosphere;
use crate::gear::{ContactState, Friction, Situation, solve};
use crate::model::{Axes, Model, to_body};
use crate::props::P;
use crate::propulsion::{EngineInput, Flow, PropellerState};
use crate::rotor::{RotorFlow, RotorState};
use crate::{G, SLUG_TO_LB};

/// The ground (or the deck) under a point.
#[derive(Debug, Clone, Copy)]
pub struct GroundPoint {
    /// ft above the sea.
    pub height: f64,
    /// Up out of the ground, and how the ground moves (ft/s): local axes (north, east, down).
    pub normal: DVec3,
    pub velocity: DVec3,
}

pub trait Ground {
    /// The ground under a place, ft north and east.
    fn at(&self, north: f64, east: f64) -> GroundPoint;
}

/// Level ground at a height.
pub struct Level(pub f64);

impl Ground for Level {
    fn at(&self, _: f64, _: f64) -> GroundPoint {
        GroundPoint { height: self.0, normal: DVec3::NEG_Z, velocity: DVec3::ZERO }
    }
}

/// A force from outside: a catapult, a wire, a jet of air.
#[derive(Debug, Clone, Copy, Default)]
pub struct External {
    /// Where it acts: structural, inches.
    pub at: DVec3,
    /// lbs and ft lbs in body axes.
    pub force: DVec3,
    pub moment: DVec3,
}

/// Everything the flight control system and the world set for a step.
#[derive(Debug, Clone, Default)]
pub struct Controls {
    /// Control surfaces and whatever else the aircraft's file reads, by property: rad,
    /// trailing edge down, right aileron up, rudder left positive.
    pub surfaces: Vec<(P, f64)>,
    pub engines: Vec<EngineInput>,
    /// The landing gear, 0 up to 1 down.
    pub gear: f64,
    /// Left, right, centre, 0..1.
    pub brakes: [f64; 3],
    /// The nose wheel, -1..1 (right) of what it turns.
    pub steer: f64,
    /// lbs of fuel and of stores.
    pub fuel: f64,
    pub stores: f64,
    /// The air's motion: ft/s in local axes, and its turning (rad/s, body axes).
    pub wind: DVec3,
    pub gust_rates: DVec3,
    pub external: Vec<External>,
}

/// An aircraft's motion.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// The centre of gravity: ft north, east, and down from the sea.
    pub position: DVec3,
    /// ft/s in local axes.
    pub velocity: DVec3,
    /// Turns body axes into local ones.
    pub attitude: DQuat,
    /// Roll, pitch and yaw rate, rad/s in body axes.
    pub rates: DVec3,
    pub contacts: Vec<ContactState>,
    /// The engines' propellers, for those that have one.
    pub propellers: Vec<Option<PropellerState>>,
    /// The engines' rotors, for those that have one.
    pub rotors: Vec<Option<RotorState>>,
    /// The centre of gravity in the structure (inches).
    pub cg: DVec3,
    /// What the pilot feels: ft/s^2 in body axes, gravity left out.
    pub felt: DVec3,
    /// The change of the body-axes velocity and rates, and of the velocity in local axes.
    uvw_dot: DVec3,
    pub pqr_dot: DVec3,
    pub accel: DVec3,
    /// The step before's acceleration, the two steps before's velocity and the last two steps'
    /// lengths (s), for the Adams-Bashforth integration.
    past_accel: DVec3,
    past_velocity: [DVec3; 2],
    past_dt: [f64; 2],
    /// Lift coefficient squared, stall hysteresis.
    cl_squared: f64,
    stalled: f64,
    /// The first step has been prepared.
    ready: bool,
    /// The properties of the last step.
    #[serde(skip)]
    props: Vec<f64>,
}

impl State {
    pub fn new(position: DVec3, velocity: DVec3, attitude: DQuat) -> Self {
        Self { position, velocity, attitude, ..Default::default() }
    }

    /// ft above the sea.
    pub fn altitude(&self) -> f64 {
        -self.position.z
    }

    /// Velocity in body axes.
    pub fn uvw(&self) -> DVec3 {
        self.attitude.conjugate() * self.velocity
    }

    /// A property's value in the last step; 0 before the first.
    pub fn get(&self, p: P) -> f64 {
        self.property(p as usize)
    }

    /// The property at a [`Model::property`] place.
    pub fn property(&self, i: usize) -> f64 {
        self.props.get(i).copied().unwrap_or(0.0)
    }

    pub fn on_ground(&self) -> bool {
        self.contacts.iter().any(|c| c.touching)
    }

    /// Load along the pilot's spine, 1 in level flight.
    pub fn load(&self) -> f64 {
        -self.felt.z / G
    }

    /// Forget the past: after the motion was set from outside.
    pub fn restart(&mut self) {
        self.ready = false;
        self.contacts.clear();
    }

    pub fn is_finite(&self) -> bool {
        self.position.is_finite()
            && self.velocity.is_finite()
            && self.attitude.is_finite()
            && self.rates.is_finite()
    }
}

impl Model {
    /// Move the aircraft on by `dt` seconds.
    pub fn step(&self, s: &mut State, c: &Controls, ground: &dyn Ground, dt: f64) {
        if !s.ready {
            s.cg = self.mass(c.fuel, c.stores).1;
            s.past_velocity = [s.velocity; 2];
            s.past_dt = [dt; 2];
            self.accelerate(s, c, ground, 0.0);
            s.past_accel = s.accel;
            s.ready = true;
        }

        let q = s.attitude;
        let dq = q * DQuat::from_xyzw(s.rates.x, s.rates.y, s.rates.z, 0.0);
        s.attitude = (q + dq * (0.5 * dt)).normalize();
        s.rates += s.pqr_dot * dt;
        // Adams-Bashforth of the third order for the position and of the second for the velocity,
        // written for steps of any length (JSBSim's are all the same).
        let [v1, v2] = s.past_velocity;
        let [h1, h2] = s.past_dt;
        let slope = (s.velocity - v1) / h1;
        let curve = (slope - (v1 - v2) / h2) / (h1 + h2);
        s.past_velocity = [s.velocity, v1];
        s.position +=
            (s.velocity + slope * (dt / 2.0) + curve * (dt * dt / 3.0 + h1 * dt / 2.0)) * dt;
        s.velocity += (s.accel + (s.accel - s.past_accel) * (dt / (2.0 * h1))) * dt;
        s.past_dt = [dt, h1];
        s.past_accel = s.accel;

        self.accelerate(s, c, ground, dt);
    }

    /// The forces on the aircraft where it is, and what they do to its motion.
    fn accelerate(&self, s: &mut State, c: &Controls, ground: &dyn Ground, dt: f64) {
        let (weight, cg, inertia) = self.mass(c.fuel, c.stores);
        let (mass, inverse_inertia) = (weight / SLUG_TO_LB, inertia.inverse());
        // A centre of gravity that moves through the structure takes the position with it.
        s.position += s.attitude * to_body(cg, s.cg);
        s.cg = cg;

        let to_local = DMat3::from_quat(s.attitude);
        let body = to_local.transpose();
        let uvw = body * s.velocity;
        let mut p = std::mem::take(&mut s.props);
        p.clear();
        p.extend_from_slice(&self.defaults);
        set_surfaces(&mut p, &c.surfaces);

        // The air the aircraft meets.
        let v = uvw - body * c.wind;
        let rates = s.rates - c.gust_rates;
        let speed = v.length();
        let uw2 = v.x * v.x + v.z * v.z;
        let (mut alpha, mut beta, mut alpha_dot, mut beta_dot) = (0.0, 0.0, 0.0, 0.0);
        if speed > 0.001 {
            beta = v.y.atan2(uw2.sqrt());
            if uw2 >= 1e-6 {
                let a = s.uvw_dot;
                alpha = v.z.atan2(v.x);
                alpha_dot = (v.x * a.z - v.z * a.x) / uw2;
                beta_dot = (a.y * speed - v.y * v.dot(a) / speed) / (speed * uw2.sqrt());
            }
        }
        let altitude = s.altitude();
        let air = atmosphere::air(altitude);
        let half_rho = 0.5 * air.density;
        let qbar = half_rho * speed * speed;
        let agl = (altitude - ground.at(s.position.x, s.position.y).height).min(1e6);
        let aero_ref = to_body(self.aero_ref, cg);
        // (Standing still, JSBSim keeps the last values; the coefficients have no pressure to
        // act with either way.)
        let (span, chord) = if speed > 0.0 {
            (self.span / (2.0 * speed), self.chord / (2.0 * speed))
        } else {
            (0.0, 0.0)
        };
        let (stall, unstall) = self.hysteresis;
        if stall != 0.0 && unstall != 0.0 {
            if alpha > stall {
                s.stalled = 1.0;
            } else if alpha < unstall {
                s.stalled = 0.0;
            }
        }
        for (k, x) in [
            (P::Qbar, qbar),
            (P::QbarUw, half_rho * uw2),
            (P::QbarUv, half_rho * (v.x * v.x + v.y * v.y)),
            (P::Alpha, alpha),
            (P::AlphaDeg, alpha.to_degrees()),
            (P::Beta, beta),
            (P::BetaDeg, beta.to_degrees()),
            (P::MagBeta, beta.abs()),
            (P::AlphaDot, alpha_dot),
            (P::BetaDot, beta_dot),
            (P::Bi2Vel, span),
            (P::Ci2Vel, chord),
            (P::ClSquared, s.cl_squared),
            (P::HbMac, (agl - (to_local * aero_ref).z) / self.span),
            (P::HbCg, agl / self.span),
            (P::StallHyst, s.stalled),
            (P::Mach, speed / air.sound),
            (P::Vt, speed),
            (P::UAero, v.x),
            (P::VAero, v.y),
            (P::WAero, v.z),
            (P::PAero, rates.x),
            (P::QAero, rates.y),
            (P::RAero, rates.z),
            (P::Rho, air.density),
            (P::DensityAltitude, altitude),
            (P::Pressure, air.pressure),
            (P::Temperature, air.temperature),
            (P::HAgl, agl),
            (P::Hsl, altitude),
            (P::Weight, weight),
            (P::CgX, cg.x),
            (P::GearNorm, c.gear),
        ] {
            p[k as usize] = x;
        }

        let (mut force, mut moment) = (DVec3::ZERO, DVec3::ZERO);
        let (f, m) = self.rotors(&mut p, &mut s.rotors, cg, &c.engines, DVec3::ZERO, dt);
        force += f;
        moment += m;
        s.propellers.resize(self.engines.len(), None);
        for ((engine, input), turning) in self.engines.iter().zip(&c.engines).zip(&mut s.propellers)
        {
            if engine.rotor.is_some() {
                continue;
            }
            let at = to_body(engine.at, cg);
            let flow =
                Flow { velocity: v + rates.cross(at), rates: s.rates, density: air.density, dt };
            let (thrust, off, twist) = engine.push(input, turning, &flow, &mut p);
            force += thrust;
            moment += (at + off).cross(thrust) + twist;
        }

        let (aero, twist) = self.aerodynamics(&mut p, cg);
        force += aero;
        moment += twist;
        if qbar > 1.0 {
            let lift = (wind_axes(alpha, beta).transpose() * aero).z;
            s.cl_squared = (lift / (self.wing_area * qbar)).powi(2);
        }

        for e in &c.external {
            force += e.force;
            moment += to_body(e.at, cg).cross(e.force) + e.moment;
        }

        // The ground.
        s.contacts.resize(self.contacts.len(), ContactState::default());
        let mut friction: Vec<Friction> = Vec::new();
        let mut ground_velocity = DVec3::ZERO;
        for (i, (contact, st)) in self.contacts.iter().zip(&mut s.contacts).enumerate() {
            let arm = to_body(contact.at, cg);
            let at = s.position + to_local * arm;
            let g = ground.at(at.x, at.y);
            let velocity = body * g.velocity;
            let situation = Situation {
                arm,
                uvw: uvw - velocity,
                pqr: s.rates,
                height: -at.z - g.height,
                normal: g.normal,
                normal_body: body * g.normal,
                gear: c.gear,
                brakes: c.brakes,
                steer: c.steer,
                dt,
            };
            let (f, arm) = contact.run(i, st, &situation, &mut friction);
            if st.touching {
                ground_velocity = velocity;
            }
            force += f;
            moment += arm.cross(f);
        }

        let turning = s.rates.cross(uvw);
        let gravity = body * DVec3::new(0.0, 0.0, G);
        s.felt = force / mass;
        s.uvw_dot = s.felt - turning + gravity;
        s.pqr_dot = inverse_inertia * (moment - s.rates.cross(inertia * s.rates));
        if !friction.is_empty() {
            // On top, what would stop the motion over the ground within the step.
            let stop = if dt > 0.0 { 1.0 / dt } else { 0.0 };
            let accel = s.uvw_dot + (uvw - ground_velocity) * stop;
            let turn = s.pqr_dot + s.rates * stop;
            let (f, m) = solve(&friction, &mut s.contacts, mass, inverse_inertia, accel, turn);
            s.felt += f / mass;
            s.uvw_dot += f / mass;
            s.pqr_dot += inverse_inertia * m;
        }
        s.accel = to_local * s.felt + DVec3::new(0.0, 0.0, G);
        s.props = p;
    }

    /// The rotors' force and moment about the centre of gravity `cg` in body axes, in the air the
    /// properties tell of, turning faster by `more` (rad/s): `states` moves on by `dt`.
    fn rotors(
        &self,
        p: &mut [f64],
        states: &mut Vec<Option<RotorState>>,
        cg: DVec3,
        inputs: &[EngineInput],
        more: DVec3,
        dt: f64,
    ) -> (DVec3, DVec3) {
        let (mut force, mut moment) = (DVec3::ZERO, DVec3::ZERO);
        states.resize(self.engines.len(), None);
        let get = |k: P| p[k as usize];
        let body = DVec3::new(get(P::UAero), get(P::VAero), get(P::WAero));
        let rates = DVec3::new(get(P::PAero), get(P::QAero), get(P::RAero)) + more;
        let (density, height) = (get(P::Rho), get(P::HAgl));
        let mut first = None;
        for (i, (engine, input)) in self.engines.iter().zip(inputs).enumerate() {
            let Some(rotor) = &engine.rotor else { continue };
            let at = to_body(engine.at, cg);
            let source = rotor.source().and_then(|j| states[j]).map_or(0.0, |s| s.rpm);
            let hub = body + rates.cross(at);
            let flow = RotorFlow { hub, body, rates, density, height, source, dt };
            let s = states[i].get_or_insert_with(RotorState::still);
            let (f, m) = rotor.run(s, input, engine.power(input), &flow);
            force += f;
            moment += m + at.cross(f);
            first.get_or_insert((*s, input.cyclic[1]));
        }
        if let Some((s, cyclic)) = first {
            for (k, x) in [
                (P::RotorMu, s.mu),
                (P::RotorInduced, s.induced),
                (P::RotorWashForward, s.downwash[0]),
                (P::RotorWashLeft, s.downwash[1]),
                (P::RotorCyclic, cyclic),
            ] {
                p[k as usize] = x;
            }
        }
        (force, moment)
    }

    /// The force (lbs) and moment (ft lbs) of the rotors and the air on the body in the last
    /// step's flight, in body axes, had the rotors been set like this, the aircraft turned faster by
    /// `more` (rad/s) and met the air faster by `air` (ft/s).
    pub fn rotors_with(
        &self,
        s: &State,
        inputs: &[EngineInput],
        more: DVec3,
        air: DVec3,
    ) -> (DVec3, DVec3) {
        let mut p = s.props.clone();
        if p.is_empty() {
            return (DVec3::ZERO, DVec3::ZERO);
        }
        for (k, by) in [(P::UAero, air.x), (P::VAero, air.y), (P::WAero, air.z)] {
            p[k as usize] += by;
        }
        let mut states = s.rotors.clone();
        let (force, moment) = self.rotors(&mut p, &mut states, s.cg, inputs, more, 0.0);
        for (k, by) in [(P::PAero, more.x), (P::QAero, more.y), (P::RAero, more.z)] {
            p[k as usize] += by;
        }
        let (push, twist) = self.aerodynamics(&mut p, s.cg);
        (force + push, moment + twist)
    }

    /// The air's force and moment about the centre of gravity `cg`, in body axes, by the
    /// properties: from the file's axes into the body's.
    fn aerodynamics(&self, p: &mut [f64], cg: DVec3) -> (DVec3, DVec3) {
        let (alpha, beta) = (p[P::Alpha as usize], p[P::Beta as usize]);
        let (sa, ca) = alpha.sin_cos();
        let stability =
            DMat3::from_cols(DVec3::new(ca, 0.0, sa), DVec3::Y, DVec3::new(-sa, 0.0, ca));
        let wind = wind_axes(alpha, beta);
        for f in &self.pre {
            f.run(p);
        }
        let mut sums = [0.0; 6];
        for (sum, axis) in sums.iter_mut().zip(&self.aero) {
            *sum = axis.iter().map(|f| f.run(p)).sum();
        }
        let [x, y, z, l, m, n] = sums;
        let aft = DVec3::new(-x, y, -z);
        let force = match self.force_axes {
            Axes::Body => DVec3::new(x, y, z),
            Axes::Wind => wind * aft,
            Axes::Stability => stability * aft,
            Axes::AxialNormal => aft,
        };
        let twist = DVec3::new(l, m, n);
        let moment = match self.moment_axes {
            Axes::Wind => wind * twist,
            Axes::Stability => stability * twist,
            _ => twist,
        };
        (force, moment + to_body(self.aero_ref, cg).cross(force))
    }

    /// The air's moment (ft lbs, body axes) in the last step's flight had the surfaces been set
    /// like this.
    pub fn moment_with(&self, s: &State, surfaces: &[(P, f64)]) -> DVec3 {
        let mut p = s.props.clone();
        if p.is_empty() {
            return DVec3::ZERO;
        }
        set_surfaces(&mut p, surfaces);
        self.aerodynamics(&mut p, s.cg).1
    }

    /// The air's moment (ft lbs, body axes) in the last step's flight at `alpha` more angle of
    /// attack, turning faster by `rates` (rad/s, body axes).
    pub fn moment_at(&self, s: &State, alpha: f64, rates: DVec3) -> DVec3 {
        let mut p = s.props.clone();
        if p.is_empty() {
            return DVec3::ZERO;
        }
        let a = p[P::Alpha as usize] + alpha;
        p[P::Alpha as usize] = a;
        p[P::AlphaDeg as usize] = a.to_degrees();
        for (k, by) in [(P::PAero, rates.x), (P::QAero, rates.y), (P::RAero, rates.z)] {
            p[k as usize] += by;
        }
        self.aerodynamics(&mut p, s.cg).1
    }

    /// How much more lift (lbs) a radian more angle of attack gives in the last step's flight.
    pub fn lift_slope(&self, s: &State) -> f64 {
        const BY: f64 = 0.02;
        if s.props.is_empty() {
            return 0.0;
        }
        let lift = |by: f64| {
            let mut p = s.props.clone();
            let alpha = p[P::Alpha as usize] + by;
            p[P::Alpha as usize] = alpha;
            p[P::AlphaDeg as usize] = alpha.to_degrees();
            let force = self.aerodynamics(&mut p, s.cg).0;
            -(wind_axes(alpha, p[P::Beta as usize]).transpose() * force).z
        };
        (lift(BY) - lift(-BY)) / (2.0 * BY)
    }

    /// The forces on the aircraft as it is in the air, without moving it: its accelerations and
    /// properties are filled in.
    pub fn weigh(&self, s: &mut State, c: &Controls) {
        s.restart();
        s.cg = self.mass(c.fuel, c.stores).1;
        self.accelerate(s, c, &Level(f64::NEG_INFINITY), 0.0);
    }

    /// The same once the air through the rotors, turning at the speeds they have, has settled.
    pub fn settle(&self, s: &mut State, c: &Controls) {
        s.restart();
        s.cg = self.mass(c.fuel, c.stores).1;
        let rpm: Vec<f64> = s.rotors.iter().map(|r| r.map_or(0.0, |r| r.rpm)).collect();
        for _ in 0..80 {
            self.accelerate(s, c, &Level(f64::NEG_INFINITY), 1.0 / 120.0);
            for (r, rpm) in s.rotors.iter_mut().zip(&rpm) {
                if let Some(r) = r {
                    (r.rpm, r.engine_rpm) = (*rpm, *rpm);
                }
            }
        }
    }
}

/// Wind axes into body axes.
fn wind_axes(alpha: f64, beta: f64) -> DMat3 {
    let (sa, ca) = alpha.sin_cos();
    let (sb, cb) = beta.sin_cos();
    DMat3::from_cols(
        DVec3::new(ca * cb, sb, sa * cb),
        DVec3::new(-ca * sb, cb, -sa * sb),
        DVec3::new(-sa, 0.0, ca),
    )
}

/// Sets the surfaces, and what goes with them: the ailerons' two sides.
fn set_surfaces(p: &mut [f64], surfaces: &[(P, f64)]) {
    for &(surface, v) in surfaces {
        p[surface as usize] = v;
        match surface {
            P::Aileron => {
                p[P::LeftAileron as usize] = v;
                p[P::RightAileron as usize] = -v;
            }
            P::Elevator => p[P::MagElevator as usize] = v.abs(),
            _ => {}
        }
    }
}
