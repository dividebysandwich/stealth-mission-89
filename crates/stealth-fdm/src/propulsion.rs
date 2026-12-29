//! Engines: how hard each pushes at the thrust setting the game's engine model has it at
//! (FGTurbine::Run, FGForce), and the propellers some of them turn (FGPropeller, at a constant
//! speed), or the rotor (`rotor`). Spooling, starting and fuel flow are the game's.
//!
//! As in JSBSim, a `<turbine_engine>` with a propeller gives it its "thrust" as power: such a
//! file's `<milthrust>` is in ft lbs/s (550 a horsepower). An `<electric_engine>` (FGElectric) is
//! nothing but a power: helicopters use it for their turbines, as JSBSim's own do.

use anyhow::{Context, Result};
use glam::{DMat3, DVec3};
use roxmltree::Node;
use serde::{Deserialize, Serialize};

use crate::function::Function;
use crate::props::Names;
use crate::rotor::Rotor;
use crate::table::Table;
use crate::xml::{child, children, location, number, triplet};

/// An engine's state this step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct EngineInput {
    /// Turning over under its own power.
    pub running: bool,
    /// Core speed from idle (0) to military power (1).
    pub spool: f64,
    /// Afterburner, 0..1.
    pub augment: f64,
    /// What is left of its thrust (damage), 0..1.
    pub health: f64,
    /// The nozzle turned (rad): up, right, on top of how the engine sits.
    pub pitch: f64,
    pub yaw: f64,
    /// A rotor's blade pitch (rad, at the root), its cyclic (rad: right, forward) and the share
    /// of the ground effect it feels (the wind of flying blows the cushion away).
    pub collective: f64,
    pub cyclic: [f64; 2],
    pub ground_effect: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct Engine {
    /// lbs at sea level, standing still.
    mil: f64,
    max: f64,
    /// The share of `mil` at idle, and of `mil` and `max` as height and speed change them.
    idle: Option<Function>,
    mil_factor: Option<Function>,
    max_factor: Option<Function>,
    /// Structural, inches.
    pub at: DVec3,
    /// How it points: roll, pitch, yaw (rad).
    orientation: DVec3,
    propeller: Option<Propeller>,
    pub rotor: Option<Rotor>,
}

/// A propeller whose governor turns the blades to hold the most rpm.
#[derive(Debug, Clone)]
struct Propeller {
    /// slug ft^2, ft.
    ixx: f64,
    diameter: f64,
    /// Degrees; fully coarse is where it goes with the engine off (feathered).
    min_pitch: f64,
    max_pitch: f64,
    max_rpm: f64,
    /// Clockwise seen from behind 1, else -1.
    sense: f64,
    p_factor: f64,
    /// By the advance ratio and the pitch.
    thrust: Table,
    power: Table,
}

/// How a propeller turns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PropellerState {
    pub rpm: f64,
    /// Blade angle (degrees).
    pub pitch: f64,
    /// lbs.
    pub thrust: f64,
}

/// The air at an engine.
pub(crate) struct Flow {
    /// ft/s in body axes, there; rad/s.
    pub velocity: DVec3,
    pub rates: DVec3,
    pub density: f64,
    pub dt: f64,
}

impl Propeller {
    fn read(mount: Node, n: Node) -> Result<Self> {
        let need = |n: Node, tag: &str, unit: &str| -> Result<f64> {
            number(n, tag, unit)?.with_context(|| format!("propeller without {tag}"))
        };
        let table = |name: &str| {
            let t = children(n, "table").find(|t| t.attribute("name") == Some(name));
            Table::read_plain(t.with_context(|| format!("propeller without {name}"))?)
        };
        Ok(Self {
            ixx: need(n, "ixx", "SLUG*FT2")?,
            diameter: need(n, "diameter", "FT")?,
            min_pitch: need(n, "minpitch", "")?,
            max_pitch: need(n, "maxpitch", "")?,
            max_rpm: need(n, "maxrpm", "")?,
            sense: number(mount, "sense", "")?.map_or(1.0, f64::signum),
            p_factor: number(mount, "p_factor", "")?.unwrap_or(0.0),
            thrust: table("C_THRUST")?,
            power: table("C_POWER")?,
        })
    }

    /// FGPropeller::Calculate with `power` ft lbs/s; `axes` turns the propeller's axes into the
    /// body's. The thrust (lbs), how far out of the hub it acts (ft, body axes) and the moment.
    fn run(
        &self,
        s: &mut PropellerState,
        power: f64,
        running: bool,
        axes: DMat3,
        flow: &Flow,
    ) -> (f64, DVec3, DVec3) {
        let air = axes.transpose() * flow.velocity;
        let (d, rho) = (self.diameter, flow.density);
        let rps = s.rpm / 60.0;
        let advance = if rps > 0.01 { air.x / (d * rps) } else { air.x / d };
        if !running {
            s.pitch += (self.max_pitch - s.pitch) * (flow.dt / 2.5).min(1.0);
        } else if s.rpm > 200.0 {
            s.pitch -= (self.max_rpm - s.rpm) * flow.dt;
        }
        s.pitch = s.pitch.clamp(self.min_pitch, self.max_pitch);
        let slow = rps.max(0.01);
        let needs = self.power.at(advance, s.pitch) * slow.powi(3) * d.powi(5) * rho;
        s.thrust = self.thrust.at(advance, s.pitch) * rps * rps * d.powi(4) * rho;
        let mut off = DVec3::ZERO;
        let across = air.y.hypot(air.z);
        if self.p_factor > 1e-4 && across > 1e-4 {
            let area = 0.25 * d * d * std::f64::consts::PI;
            let sum = air.x * air.x.abs() + 2.0 * s.thrust / (rho * area);
            let induced = 0.5 * (-air.x + sum.abs().sqrt() * sum.signum());
            let angle = across.atan2(air.x + induced);
            let by = self.sense * self.p_factor * angle / across / 12.0;
            // (Structural: y right, z up.)
            off = DVec3::new(0.0, by * air.z, -by * air.y);
        }
        let omega = rps * std::f64::consts::TAU;
        let torque = DVec3::X * (-self.sense * power / omega.max(0.01));
        let spin = DVec3::X * (self.ixx * omega * self.sense);
        let excess = (power - needs) / if omega > 0.01 { omega } else { 1.0 };
        s.rpm = ((rps + excess / self.ixx / std::f64::consts::TAU * flow.dt) * 60.0).max(0.0);
        (s.thrust, off, flow.rates.cross(axes * spin) + axes * torque)
    }

    /// Turning steadily in this air.
    fn settled(&self, power: f64, running: bool, axes: DMat3, flow: &Flow) -> PropellerState {
        let rpm = if running { self.max_rpm } else { 0.0 };
        let mut s = PropellerState { rpm, pitch: self.min_pitch, thrust: 0.0 };
        let flow = Flow { dt: 1.0 / 120.0, ..*flow };
        for _ in 0..2400 {
            self.run(&mut s, power, running, axes, &flow);
        }
        s
    }
}

impl Engine {
    /// `mount` is the aircraft file's `<engine>`, `n` the engine file's `<turbine_engine>`,
    /// `propeller` the thruster file's `<propeller>` if it drives one.
    pub fn read(mount: Node, n: Node, propeller: Option<Node>, names: &mut Names) -> Result<Self> {
        let mil = number(n, "milthrust", "LBS")?.context("turbine without milthrust")?;
        let mut find = |name: &str| {
            children(n, "function")
                .find(|f| f.attribute("name") == Some(name))
                .map(|f| Function::read(f, names).map(Function::unnamed))
                .transpose()
        };
        let thruster = child(mount, "thruster");
        let holder = |tag: &str| thruster.filter(|t| child(*t, tag).is_some()).unwrap_or(mount);
        Ok(Self {
            mil,
            max: number(n, "maxthrust", "LBS")?.unwrap_or(mil),
            idle: find("IdleThrust")?,
            mil_factor: find("MilThrust")?,
            max_factor: find("AugThrust")?,
            at: location(holder("location"), None)?.unwrap_or(DVec3::ZERO),
            orientation: child(holder("orient"), "orient")
                .map(|o| triplet(o, "RAD"))
                .transpose()?
                .unwrap_or(DVec3::ZERO),
            propeller: propeller
                .map(|n| Propeller::read(thruster.unwrap_or(mount), n))
                .transpose()?,
            rotor: None,
        })
    }

    /// An `<electric_engine>` `n` that turns the thruster file's `<rotor>`; `before` are the
    /// engines read already.
    pub fn read_rotor(mount: Node, n: Node, rotor: Node, before: &[Self]) -> Result<Self> {
        let thruster = child(mount, "thruster").context("rotor without a place")?;
        let orient = child(thruster, "orient").context("rotor without an orientation")?;
        let orientation = triplet(orient, "RAD")?;
        let ratio = |i: usize| before.get(i)?.rotor.as_ref().map(Rotor::gear_ratio);
        Ok(Self {
            mil: number(n, "power", "HP")?.context("engine without a power")? * 550.0,
            max: 0.0,
            idle: None,
            mil_factor: None,
            max_factor: None,
            at: location(thruster, None)?.context("rotor without a location")?,
            orientation,
            propeller: None,
            rotor: Some(Rotor::read(thruster, rotor, orientation, &ratio)?),
        })
    }

    /// The power (ft lbs/s) of an engine that turns a rotor: all of it, and what it gives now.
    pub fn rated_power(&self) -> f64 {
        self.mil
    }

    pub fn power(&self, e: &EngineInput) -> f64 {
        if e.running { self.mil * e.spool * e.health } else { 0.0 }
    }

    /// The thrust (lbs) in body axes, where it acts from the engine's place (ft) and the moment
    /// beside (ft lbs). `state` is its propeller's, set up when there is none.
    pub fn push(
        &self,
        e: &EngineInput,
        state: &mut Option<PropellerState>,
        flow: &Flow,
        p: &mut [f64],
    ) -> (DVec3, DVec3, DVec3) {
        let (thrust, dir) = self.run(e, p);
        let Some(prop) = &self.propeller else {
            return (thrust * dir, DVec3::ZERO, DVec3::ZERO);
        };
        let (sp, cp) = (self.orientation.y + e.pitch).sin_cos();
        let (sy, cy) = (self.orientation.z + e.yaw).sin_cos();
        let axes =
            DMat3::from_cols(dir, DVec3::new(-sy, cy, 0.0), DVec3::new(sp * cy, sp * sy, cp));
        let state = state.get_or_insert_with(|| prop.settled(thrust, e.running, axes, flow));
        let (thrust, off, moment) = prop.run(state, thrust, e.running, axes, flow);
        (thrust * dir, off, moment)
    }

    /// Thrust (lbs) and its direction in body axes.
    pub fn run(&self, e: &EngineInput, p: &mut [f64]) -> (f64, DVec3) {
        let pitch = self.orientation.y + e.pitch;
        let yaw = self.orientation.z + e.yaw;
        let dir = DVec3::new(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), -pitch.sin());
        if !e.running {
            return (0.0, dir);
        }
        let mut get = |f: &Option<Function>, or: f64| f.as_ref().map_or(or, |f| f.run(p));
        let idle = self.mil * get(&self.idle, 0.0);
        let mil = (self.mil - idle) * get(&self.mil_factor, 1.0);
        let mut thrust = idle + mil * e.spool * e.spool;
        if e.augment > 0.0 {
            let max = self.max * get(&self.max_factor, 1.0);
            thrust += (max - thrust) * e.augment.min(1.0);
        }
        (thrust * e.health, dir)
    }
}
