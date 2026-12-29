//! Engines: how hard each pushes at the thrust setting the game's engine model has it at
//! (FGTurbine::Run, FGForce). Spooling, starting and fuel flow are the game's.

use anyhow::{Context, Result};
use glam::DVec3;
use roxmltree::Node;
use serde::{Deserialize, Serialize};

use crate::function::Function;
use crate::props::Names;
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
}

impl Engine {
    /// `mount` is the aircraft file's `<engine>`, `n` the engine file's `<turbine_engine>`.
    pub fn read(mount: Node, n: Node, names: &mut Names) -> Result<Self> {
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
        })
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
