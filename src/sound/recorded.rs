//! What a recording being played makes heard (`recordings::sounds` fills it every frame): the
//! flight's own sound systems take it in place of the simulation and the player's aircraft,
//! which a playback has not.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Engine;
#[cfg(not(target_arch = "wasm32"))]
use super::{CannonLoop, FireSiren, SeekerTone};
use crate::aircraft::AircraftKind;
use crate::flight::{Aircraft, Player};
use crate::settings::Settings;

#[derive(Resource, Default)]
pub(crate) struct Recorded {
    /// The player's aircraft, its engines as they ran, while the camera goes with it; and where
    /// it is.
    pub own: Option<(AircraftKind, Aircraft)>,
    pub at: DVec3,
    /// The camera goes with the player's aircraft: his cockpit is heard.
    pub cockpit: bool,
    pub gun: bool,
    pub fire: bool,
    /// The Sidewinder seeker's tone (`SeekerTone`).
    pub seeker: Option<usize>,
    /// What each object of the recording sounds like (None: no aircraft), kept from frame to
    /// frame.
    pub engines: Vec<Option<Engine>>,
    /// The other aircraft with their engines running: the recording's object, where.
    pub others: Vec<(usize, Engine, DVec3)>,
    /// This frame's missile launches and explosions.
    pub launches: Vec<DVec3>,
    pub booms: Vec<DVec3>,
    /// The time jumped: what was on its way to the ear is not any more.
    pub jumped: bool,
}

/// The aircraft whose engines are the player's own to hear: the one he flies, or a recording's.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Flown<'w, 's> {
    player: Query<'w, 's, &'static Aircraft, With<Player>>,
    recorded: Option<Res<'w, Recorded>>,
}

impl Flown<'_, '_> {
    pub fn aircraft(&self) -> Option<&Aircraft> {
        match &self.recorded {
            Some(r) => r.own.as_ref().map(|o| &o.1),
            None => self.player.single().ok(),
        }
    }

    /// A recording's aircraft type (None in a flight).
    pub fn recorded_kind(&self) -> Option<AircraftKind> {
        self.recorded.as_ref()?.own.as_ref().map(|o| o.0)
    }

    pub fn kind(&self, settings: &Settings) -> AircraftKind {
        self.recorded_kind().unwrap_or(settings.aircraft)
    }
}

/// The cockpit's lasting sounds playing now, for the recording of the flight.
#[cfg(not(target_arch = "wasm32"))]
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct CockpitLoops<'w, 's> {
    gun: Query<'w, 's, (), With<CannonLoop>>,
    fire: Query<'w, 's, (), With<FireSiren>>,
    seeker: Query<'w, 's, &'static SeekerTone>,
}

#[cfg(not(target_arch = "wasm32"))]
impl CockpitLoops<'_, '_> {
    /// The gun firing, the fire siren, the seeker's tone.
    pub fn now(&self) -> (bool, bool, Option<usize>) {
        (!self.gun.is_empty(), !self.fire.is_empty(), self.seeker.iter().next().map(|s| s.0))
    }
}
