//! Six-degree-of-freedom flight dynamics of one aircraft: a Rust port of the core of JSBSim
//! (<https://github.com/JSBSim-Team/jsbsim>).
//!
//! JSBSim is Copyright (C) 1999-2026 Jon S. Berndt, Tony Peden, David Megginson, David Culp,
//! Erik Hofman, Thomas Kreitler, Bertrand Coconnier and the other JSBSim developers, licensed under
//! the GNU Lesser General Public License, version 2 or (at your option) any later version. Each
//! module names the JSBSim classes it is ported from. This port is part of Stealth Mission 89
//! and licensed under the GPL-3.0-only with it.
//!
//! What differs from JSBSim:
//! - The world is flat and does not turn: the local north-east-down frame is the inertial one.
//! - The flight control system is the caller's: it sets the surfaces' positions, the brakes and
//!   the engines' state each step ([`Controls`]). An aircraft's `<flight_control>` and `<system>`
//!   elements are not read.
//! - The ground is what the caller's [`Ground`] says is under each wheel.
//!
//! An aircraft is read from JSBSim's XML ([`Model::parse`]) once and shared; its motion is a
//! small [`State`], stepped at a fixed rate ([`Model::step`]; JSBSim's and ours is 120 Hz).
//!
//! Units are JSBSim's: feet, seconds, slugs, pounds, radians. Frames: "local" is x north, y east,
//! z down; "body" is x forward, y right, z down, at the centre of gravity; "structural" is x aft,
//! y right, z up in inches from the aircraft file's own origin.

pub mod atmosphere;
mod function;
mod gear;
mod model;
mod props;
mod propulsion;
mod rotor;
mod step;
mod table;
mod xml;

pub use gear::{Contact, ContactState};
pub use glam;
pub use model::Model;
pub use props::P;
pub use propulsion::{EngineInput, PropellerState};
pub use rotor::{Rotor, RotorState};
pub use step::{Controls, External, Ground, GroundPoint, Level, State};

/// JSBSim's slug to pound factor, and with it the standard gravity (ft/s^2).
pub const SLUG_TO_LB: f64 = 32.174049;
pub const G: f64 = SLUG_TO_LB;
pub(crate) const IN_TO_FT: f64 = 1.0 / 12.0;
