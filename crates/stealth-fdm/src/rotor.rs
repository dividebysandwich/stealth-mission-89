//! A helicopter's main or tail rotor: thrust, inflow, flapping and torque in closed form, blade
//! by blade element theory (FGRotor, after NASA TP-1285 and TM-73254), and the gears between it
//! and its engine (FGTransmission).
//!
//! Beyond JSBSim, for files that ask for it: the retreating blade stalling ([`Stall`]), which
//! its rotor knows nothing of.

use std::f64::consts::{PI, TAU};

use anyhow::{Context, Result, bail};
use glam::{DMat3, DVec3};
use roxmltree::Node;
use serde::{Deserialize, Serialize};

use crate::propulsion::EngineInput;
use crate::xml::{child, number, text};

const HP: f64 = 550.0;

#[derive(Debug, Clone)]
pub struct Rotor {
    /// ft.
    pub radius: f64,
    pub nominal_rpm: f64,
    min_rpm: f64,
    max_rpm: f64,
    blades: f64,
    chord: f64,
    lift_slope: f64,
    /// Blade twist from root to tip (rad) and the flapping hinge's distance from the hub (ft).
    twist: f64,
    hinge: f64,
    /// Flapping inertia (slug ft^2) and mass moment (slug ft) of a blade; of the whole rotor
    /// about its shaft.
    mass_moment: f64,
    pub polar: f64,
    tip_loss: f64,
    /// Seconds the inflow takes to follow the thrust.
    inflow_lag: f64,
    ground_exp: f64,
    ground_shift: f64,
    /// The Lock number over the air's density; blade area over disc area.
    lock: f64,
    solidity: f64,
    /// Anticlockwise seen from above 1, clockwise -1.
    pub sense: f64,
    gear_ratio: f64,
    /// Turned by another engine's gearbox: which.
    source: Option<usize>,
    gears: Gears,
    /// Turns the thruster's axes into the body's.
    axes: DMat3,
    stall: Option<Stall>,
}

/// The blade going back stalls at speed: thrust is lost, the nose goes up and the rotor tips to
/// the side it goes back on. By the advance ratio, less of it the harder the blades work.
#[derive(Debug, Clone, Copy)]
struct Stall {
    /// Where it starts and is complete, with this much thrust coefficient over solidity.
    start: f64,
    full: f64,
    loading: f64,
    /// The share of the thrust lost, and the flapping it causes back and to the side (rad).
    loss: f64,
    back: f64,
    side: f64,
}

/// FGTransmission: the engine's side turns the rotor through a freewheel.
#[derive(Debug, Clone)]
struct Gears {
    /// slug ft^2 as the rotor feels it; lost in friction (ft lbs/s).
    engine_moment: f64,
    friction: f64,
}

/// How a rotor turns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RotorState {
    pub rpm: f64,
    /// The engine's side of the freewheel, at the rotor's speed.
    pub engine_rpm: f64,
    /// The freewheel gripping, and smoothed.
    grip: [f64; 2],
    /// The height over the ground, and smoothed (ft).
    pub height: [f64; 2],
    /// Induced and whole inflow through the disc, over the tip speed.
    pub nu: f64,
    pub lambda: f64,
    /// Advance ratio.
    pub mu: f64,
    /// lbs, ft lbs.
    pub thrust: f64,
    pub torque: f64,
    /// The disc tilted back and to the right against the shaft, and the blades' coning (rad).
    pub flap: [f64; 2],
    pub coning: f64,
    /// ft/s downwards through the disc; its direction (rad): forward, left.
    pub induced: f64,
    pub downwash: [f64; 2],
    /// How far the retreating blade is stalled, 0..1.
    pub stalled: f64,
}

/// The air at a rotor.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RotorFlow {
    /// ft/s at the hub and at the centre of gravity, rad/s: body axes.
    pub hub: DVec3,
    pub body: DVec3,
    pub rates: DVec3,
    pub density: f64,
    /// ft over the ground.
    pub height: f64,
    /// The rpm of the gearbox that turns it, if it has none of its own, at that one's engine.
    pub source: f64,
    pub dt: f64,
}

/// A first-order lag as JSBSim's `Filter` works it out.
fn lag(coeff: f64, dt: f64, s: &mut [f64; 2], x: f64) -> f64 {
    let d = 2.0 + coeff * dt;
    s[1] = (x + s[0]) * coeff * dt / d + s[1] * (2.0 - coeff * dt) / d;
    s[0] = x;
    s[1]
}

fn smoothstep(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Rotor {
    /// `mount` is the aircraft file's `<thruster>`, `n` the thruster file's `<rotor>`;
    /// `orientation` how it sits (rad). `gear_ratio` gives an earlier engine's rotor's.
    pub fn read(
        mount: Node,
        n: Node,
        orientation: DVec3,
        gear_ratio: &dyn Fn(usize) -> Option<f64>,
    ) -> Result<Self> {
        let get = |tag: &str, unit: &str, or: f64| -> Result<f64> {
            Ok(number(n, tag, unit)?.unwrap_or(or))
        };
        let need = |tag: &str, unit: &str| -> Result<f64> {
            number(n, tag, unit)?.with_context(|| format!("rotor without {tag}"))
        };
        let radius = 0.5 * need("diameter", "FT")?;
        let blades = need("numblades", "")?.trunc();
        let nominal_rpm = need("nominalrpm", "")?;
        let chord = need("chord", "FT")?;
        let lift_slope = get("liftcurveslope", "", 6.0)?;
        let hinge = get("hingeoffset", "FT", 0.05 * radius)?;
        let guess = chord.powi(2) * (radius - hinge).powi(2) * 0.57;
        let flapping = get("flappingmoment", "SLUG*FT2", guess)?;
        let guess = 3.0 * flapping / (radius * radius) * 0.45 * radius;
        let mass_moment = get("massmoment", "", guess)?;
        let polar = get("polarmoment", "SLUG*FT2", 1.1 * flapping * blades)?;
        let lock = lift_slope * chord * radius.powi(4) / flapping;
        let omega = nominal_rpm / 60.0 * TAU;
        let inflow_lag = get("inflowlag", "", 16.0 / (lock * 0.002356 * omega))?;
        let source = number(n, "ExternalRPM", "")?.map(|i| i as usize);
        let own = get("gearratio", "", 1.0)?;
        match child(n, "controlmap").map(text) {
            None | Some("TAIL" | "TANDEM" | "MAIN") => {}
            Some(m) => bail!("unknown control map {m}"),
        }
        // (JSBSim's guess of the power, to guess the losses by.)
        let power = 0.5 * blades * chord * radius * radius;
        let stall = child(n, "retreatingstall")
            .map(|s| -> Result<Stall> {
                let need = |tag: &str| {
                    number(s, tag, "")?.with_context(|| format!("retreatingstall without {tag}"))
                };
                Ok(Stall {
                    start: need("start")?,
                    full: need("full")?,
                    loading: need("loading")?,
                    loss: need("loss")?,
                    back: need("back")?,
                    side: need("side")?,
                })
            })
            .transpose()?;
        let (sr, cr) = orientation.x.sin_cos();
        let (sp, cp) = orientation.y.sin_cos();
        let (sy, cy) = orientation.z.sin_cos();
        let axes = DMat3::from_cols(
            DVec3::new(cp * cy, cp * sy, -sp),
            DVec3::new(sr * sp * cy - cr * sy, sr * sp * sy + cr * cy, sr * cp),
            DVec3::new(cr * cy * sp + sr * sy, cr * sy * sp - sr * cy, cr * cp),
        );
        let gear_ratio = match source {
            // Its rpm is the source's times this.
            Some(i) => gear_ratio(i).context("rotor turned by an engine without one")? / own,
            None => own,
        };
        let min_rpm = get("minrpm", "", 1.0)?.clamp(1.0, nominal_rpm - 1.0);
        Ok(Self {
            radius,
            nominal_rpm,
            min_rpm,
            max_rpm: get("maxrpm", "", 2.0 * nominal_rpm)?.max(nominal_rpm),
            blades,
            chord,
            lift_slope,
            twist: get("twist", "RAD", -0.17)?,
            hinge,
            mass_moment,
            polar,
            tip_loss: get("tiplossfactor", "", 1.0)?,
            inflow_lag: inflow_lag.clamp(1e-6, 2.0),
            ground_exp: get("groundeffectexp", "", 0.0)?,
            ground_shift: get("groundeffectshift", "FT", 0.0)?,
            lock,
            solidity: blades * chord / (PI * radius),
            sense: match number(mount, "sense", "")?.unwrap_or(1.0) {
                s if s < -0.1 => -1.0,
                s if s < 0.1 => 0.0,
                _ => 1.0,
            },
            gear_ratio,
            source,
            gears: Gears {
                engine_moment: get("gearmoment", "SLUG*FT2", 0.1 * polar)?.max(1e-6),
                friction: get("gearloss", "HP", 0.0025 * power)?.max(0.0) * HP,
            },
            axes,
            stall,
        })
    }

    /// Which engine's gearbox turns it, without one of its own.
    pub fn source(&self) -> Option<usize> {
        self.source
    }

    pub(crate) fn gear_ratio(&self) -> f64 {
        self.gear_ratio
    }

    /// The power (ft lbs/s) that holds it at `rpm`, brings it there at `rate` (1/s) of the
    /// difference and makes up the gears' losses.
    pub fn power_for(&self, s: &RotorState, rpm: f64, rate: f64) -> f64 {
        let omega = s.rpm.max(1.0) / 60.0 * TAU;
        let more = (rpm - s.rpm) / 60.0 * TAU * rate * (self.polar + self.gears.engine_moment);
        self.gears.friction + (s.torque + more) * omega
    }

    /// The blade pitch (rad, at the root) that gives `thrust` (lbs) hovering out of ground effect
    /// at `rpm`, the torque that takes (ft lbs) and how much more thrust a radian more gives.
    pub fn hover(&self, thrust: f64, density: f64, rpm: f64) -> (f64, f64, f64) {
        let tip = rpm / 60.0 * TAU * self.radius;
        let area = self.blades * self.chord * self.radius;
        let load = thrust / (area * density * tip * tip);
        let ct = load * self.solidity;
        let sign = thrust.signum();
        let nu = sign * (ct.abs() / 2.0).sqrt();
        let b = self.tip_loss;
        let per_pitch = self.lift_slope / 2.0 * b.powi(3) / 3.0;
        let twist = b.powi(4) / 4.0 * self.twist;
        let pitch = (load / (self.lift_slope / 2.0) - twist + nu * b * b / 2.0) * 3.0 / b.powi(3);
        let drag = 0.009 + 0.3 * (6.0 * load / self.lift_slope).powi(2);
        let torque = density * area * drag * tip * tip * self.radius / 8.0
            + thrust * nu.abs() * sign * self.radius;
        let inflow = self.lift_slope / 2.0 * b * b / 2.0 * self.solidity / (4.0 * nu.abs());
        let slope = per_pitch / (1.0 + inflow) * area * density * tip * tip;
        (pitch, torque, slope)
    }

    /// FGRotor::Calculate with `power` ft lbs/s: the force (lbs) and moment (ft lbs) at the hub in
    /// body axes.
    pub(crate) fn run(
        &self,
        s: &mut RotorState,
        e: &EngineInput,
        power: f64,
        flow: &RotorFlow,
    ) -> (DVec3, DVec3) {
        let (force, moment) = self.turn(s, e, flow);
        if self.source.is_none() {
            self.drive(s, power, flow.dt);
            s.rpm = s.rpm.clamp(self.min_rpm, self.max_rpm);
        }
        (force, moment)
    }

    /// FGRotor::CalcRotorState.
    fn turn(&self, s: &mut RotorState, e: &EngineInput, flow: &RotorFlow) -> (DVec3, DVec3) {
        let (r, rho, dt) = (self.radius, flow.density, flow.dt);
        if self.source.is_some() {
            s.rpm = flow.source * self.gear_ratio;
        }
        s.rpm = s.rpm.clamp(self.min_rpm, self.max_rpm);
        let omega = s.rpm / 60.0 * TAU;
        let tip = omega * r;
        let [lateral, longitudinal] = e.cyclic;
        let pitch = e.collective;

        let mut ground = 1.0;
        if self.ground_exp > 1e-5 {
            let height = lag(1.0, dt, &mut s.height, flow.height.max(0.0)) + self.ground_shift;
            let near = (-height * self.ground_exp).exp() * s.rpm / self.nominal_rpm;
            // (JSBSim takes this off the inflow every step: as much with steps of its length.)
            ground = (1.0 - e.ground_effect * near).clamp(0.5, 1.0).powf(dt * 120.0);
        }

        // Thruster axes (x along the shaft, up) into shaft axes (z down along it).
        let to_shaft = |v: DVec3| {
            let v = self.axes.transpose() * v;
            DVec3::new(v.z, v.y, -v.x)
        };
        let from_shaft = |v: DVec3| self.axes * DVec3::new(-v.z, v.y, v.x);

        // The air in the control axes, turned into its direction.
        let v = to_shaft(flow.hub);
        let (sb, cb) = v.y.atan2(v.x).sin_cos();
        let (uw, ww) = (v.x * cb + v.y * sb, v.z - longitudinal * v.x - lateral * v.y);
        let w = to_shaft(flow.rates);
        let (p, q) = (w.x * cb + w.y * sb, -w.x * sb + w.y * cb);

        // --- inflow and thrust
        let b = self.tip_loss;
        let mu = (uw / tip).min(0.7);
        let mu2 = mu * mu;
        let half_slope = self.lift_slope / 2.0;
        let by_pitch = (b.powi(3) / 3.0 + 0.5 * b * mu2 - 4.0 / (9.0 * PI) * mu * mu2) * pitch;
        let by_twist = (b.powi(4) / 4.0 + 0.25 * b * b * mu2) * self.twist;
        let per_inflow = 0.5 * b * b + 0.25 * mu2;
        let steady = half_slope * (per_inflow * s.lambda + by_pitch + by_twist) * self.solidity
            / (2.0 * (mu2 + s.lambda * s.lambda).sqrt() + 1e-15);
        s.nu = ground * ((s.nu - steady) * (-dt / self.inflow_lag).exp() + steady);
        s.lambda = ww / tip - s.nu;
        let lambda = s.lambda;
        let mut load = half_slope * (per_inflow * lambda + by_pitch + by_twist);
        s.stalled = 0.0;
        if let Some(st) = &self.stall {
            // (Bounded: sinking loads the blades more, and it would never come out again.)
            let work = (load / st.loading).max(0.0).sqrt().clamp(0.9, 1.05);
            s.stalled = smoothstep(st.start, st.full, mu * work);
            load *= 1.0 - st.loss * s.stalled;
        }
        let area = self.blades * self.chord * r;
        s.thrust = area * rho * tip * tip * load;
        s.mu = mu;
        s.induced = s.nu * tip;

        // --- coning and flapping
        let lock = self.lock * rho;
        let at_75 = pitch + 0.75 * self.twist;
        let coning = lock
            * ((1.0 / 6.0 + 0.04 * mu * mu2) * lambda
                + (1.0 + mu2) / 8.0 * pitch
                + (0.1 + mu2 / 12.0) * self.twist);
        s.coning = coning;
        let back = (2.0 * lambda + 8.0 / 3.0 * at_75) * mu;
        let mut a1 = (back + p / omega - 16.0 * q / (lock * omega)) / (1.0 - mu2 / 2.0);
        let mut b1 =
            (4.0 / 3.0 * mu * coning - q / omega - 16.0 * p / (lock * omega)) / (1.0 + mu2 / 2.0);
        let less = if load.abs() > 1e-9 { 1.0 - 0.29 * at_75 / load } else { 1.0 };
        let dragged = (back - 24.0 * q / (lock * omega) * less) / (1.0 - mu2 / 2.0);
        if let Some(st) = &self.stall {
            a1 += st.back * s.stalled;
            b1 -= st.side * s.stalled * self.sense;
        }

        // --- drag, side force and torque
        let drag = s.thrust * dragged;
        let side = half_slope
            * (0.75 * b1 * lambda - 1.5 * coning * mu * lambda + 0.25 * a1 * b1 * mu
                - coning * a1 * mu2
                + coning * a1 / 6.0
                - (0.75 * mu * coning - b1 / 3.0 - 0.5 * mu2 * b1) * at_75);
        let side = area * rho * tip * tip * side;
        let blade_drag = 0.009 + 0.3 * (6.0 * load / self.lift_slope).powi(2);
        let blade_drag = blade_drag * (1.0 + s.stalled);
        s.torque = rho * area * blade_drag * tip * tip * r * (1.0 + 4.5 * mu2) / 8.0
            - (s.thrust * lambda + drag * mu) * r;

        // --- in shaft axes, then the body's
        let flap_back = a1 * cb + b1 * sb - longitudinal;
        let flap_side = b1 * cb - a1 * sb + lateral;
        s.flap = [flap_back, flap_side];
        let body = to_shaft(flow.body);
        let down = s.induced - body.z;
        s.downwash = [(-body.x).atan2(down) + flap_back, body.y.atan2(down) + flap_side];
        let force = DVec3::new(
            -drag * cb - side * sb + s.thrust * longitudinal,
            -drag * sb + side * cb + s.thrust * lateral,
            -s.thrust,
        );
        let hub = 0.5 * self.hinge * self.blades * omega * omega * self.mass_moment;
        let moment = DVec3::new(hub * flap_side, hub * flap_back, s.torque * self.sense);
        (from_shaft(force), from_shaft(moment))
    }

    /// FGTransmission::Calculate, clutch in and rotor brake off.
    fn drive(&self, s: &mut RotorState, power: f64, dt: f64) {
        let g = &self.gears;
        let to_omega = TAU / 60.0;
        let (engine, rotor) = (s.engine_rpm * to_omega, s.rpm * to_omega);
        let torque = (power - g.friction) / engine.max(0.1);
        let load = s.torque;
        let slower = rotor - load / self.polar * dt > engine + torque / g.engine_moment * dt;
        let k = lag(200.0, dt, &mut s.grip, if slower { 0.0 } else { 1.0 });
        if k < 0.999999 {
            let d_engine = (torque - load * k) / (self.polar * k + g.engine_moment) * dt;
            let d_rotor = (torque * k - load) / (self.polar + g.engine_moment * k) * dt;
            s.engine_rpm += d_engine / to_omega;
            s.rpm += d_rotor / to_omega;
            let k2 = k * k;
            s.engine_rpm = (1.0 - k2) * s.engine_rpm + k2 * 0.02 * (49.0 * s.engine_rpm + s.rpm);
            s.rpm = (1.0 - k2) * s.rpm + k2 * 0.02 * (s.engine_rpm + 49.0 * s.rpm);
            if (s.engine_rpm - s.rpm).abs() < 1e-3 {
                s.rpm = 0.5 * (s.engine_rpm + s.rpm);
                s.engine_rpm = s.rpm;
            }
        } else {
            s.rpm += (torque - load) / (self.polar + g.engine_moment) * dt / to_omega;
            s.engine_rpm = s.rpm;
        }
        s.engine_rpm = s.engine_rpm.max(0.0);
        s.rpm = s.rpm.max(0.0);
    }
}

impl RotorState {
    /// Turning at `rpm` at this height (ft) over the ground, the gears gripping.
    pub fn turning(rpm: f64, height: f64) -> Self {
        let height = height.max(0.0);
        let rest = Self { lambda: -0.001, nu: 0.001, ..Default::default() };
        Self { rpm, engine_rpm: rpm, grip: [1.0; 2], height: [height; 2], ..rest }
    }

    /// Standing still, as JSBSim starts one.
    pub fn still() -> Self {
        Self { lambda: -0.001, nu: 0.001, ..Default::default() }
    }
}
