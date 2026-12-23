//! Flying a custom mission: the mission it is flown as, the player's aircraft and wingmen, the
//! flight's setup, as the single mission screen's FLY does it.

use bevy::prelude::*;
use stealth_mission::custom::{CustomMission, UnitKind};

use crate::aircraft::AircraftKind;
use crate::mission::{ActiveMission, MissionData, PlannedRoute};
use crate::settings::{MissionSetup, Settings};

/// The aircraft and wingmen the player flies a custom mission in.
pub fn player_aircraft(cm: &CustomMission) -> (AircraftKind, u8) {
    match cm.player().map(|u| &u.kind) {
        Some(UnitKind::Player { aircraft, wingmen }) => {
            (AircraftKind::parse(aircraft).unwrap_or_default(), (*wingmen).min(3))
        }
        _ => (AircraftKind::default(), 0),
    }
}

/// The mission a custom mission is flown as, in the aircraft it names.
pub fn mission(cm: &CustomMission, data: &MissionData) -> anyhow::Result<stealth_mission::Mission> {
    let (aircraft, _) = player_aircraft(cm);
    let mut m = stealth_mission::custom::to_mission(&data.0, cm, "Pilot")?;
    m.settings.helicopter = aircraft.spec().helicopter;
    m.settings.plane = if aircraft.lockheed() {
        stealth_mission::Plane::Lockheed
    } else {
        stealth_mission::Plane::Fictional
    };
    Ok(m)
}

/// Sets up the flight of a custom mission with the stores and the start chosen for it (the caller enters `AppState::Flight`). The
/// player's aircraft and wingmen become the chosen ones, as on the single mission screen.
pub fn fly(
    commands: &mut Commands,
    p: super::preflight::Preflight,
    settings: &mut Settings,
    setup: &mut MissionSetup,
    start_dir: &[i16],
) {
    let (aircraft, wingmen) = player_aircraft(&p.mission);
    let (m, loadout) = (p.flown, p.loadout);
    settings.aircraft = aircraft;
    settings.wingmen = wingmen;
    settings.apron_start = p.apron_start;
    settings.cold_start = p.cold_start;
    loadout.remember(&m);
    *setup = crate::mission::setup_from_mission(&m, start_dir);
    commands.insert_resource(PlannedRoute::of(&m));
    commands.insert_resource(loadout);
    commands.insert_resource(ActiveMission(m));
    commands.remove_resource::<crate::career::CareerFlight>();
}

/// `--custom-mission <name|file.json>`: fly a saved (or exported) custom mission at once.
pub fn from_args(app: &mut App) {
    let args: Vec<String> = std::env::args().collect();
    let Some(which) = args.windows(2).find(|w| w[0] == "--custom-mission").map(|w| w[1].clone())
    else {
        return;
    };
    let cm = if which.ends_with(".json") {
        std::fs::read_to_string(&which)
            .map_err(anyhow::Error::from)
            .and_then(|t| CustomMission::from_json(&t))
    } else {
        super::store::load(&super::store::slug(&which))
    };
    let cm = match cm {
        Ok(cm) => cm,
        Err(e) => {
            error!("--custom-mission {which}: {e:#}");
            return;
        }
    };
    let data = MissionData::load().expect("mission data");
    let tables = crate::flight::SimTables::load();
    let m = match mission(&cm, &data) {
        Ok(m) => m,
        Err(e) => {
            error!("--custom-mission {which}: {e:#}");
            return;
        }
    };
    let (aircraft, wingmen) = player_aircraft(&cm);
    if let Some(mut s) = app.world_mut().get_resource_mut::<Settings>() {
        s.aircraft = aircraft;
        s.wingmen = wingmen;
    }
    let setup = crate::mission::setup_from_mission(&m, &tables.start_dir);
    app.insert_resource(setup)
        .insert_resource(PlannedRoute::of(&m))
        .insert_resource(crate::loadout::PlannedLoadout::remembered(&m, aircraft))
        .insert_resource(ActiveMission(m))
        .insert_resource(data)
        .insert_state(crate::settings::AppState::Flight);
}
