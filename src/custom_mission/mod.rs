//! Custom missions: the main menu's CUSTOM MISSION, the list of the player's own missions
//! (new, edit, fly, duplicate, delete, export, import) and the mission editor
//! ([`editor`]). The missions themselves are [`stealth_mission::custom::CustomMission`]s,
//! flown as missions the simulation spawns their units for ([`stealth_sim::custom`]).

mod compass;
pub mod editor;
pub mod launch;
pub(crate) mod list;
mod map;
pub mod preflight;
pub mod store;

use bevy::prelude::*;
use bevy_egui::egui;
use stealth_mission::custom::{CustomMission, Issue};
use stealth_mission::{Era, GameData, MissionWorld};

use crate::mission::MissionData;
use crate::settings::Settings;

pub use list::ui;

/// The CUSTOM MISSION window (the list, or the editor over it).
#[derive(Resource, Default)]
pub struct CustomMissionWindow {
    pub open: bool,
    /// The saved missions, as last read.
    list: Vec<store::Entry>,
    /// The list's row picked.
    picked: Option<String>,
    /// The mission whose DELETE was clicked (its slug), awaiting confirmation.
    confirm_delete: Option<String>,
    /// What the last action did (an export's file, an error), and whether it is an error.
    message: Option<(String, bool)>,
    /// The importable files in the exports folder (desktop), while the import list is open.
    importing: Option<Vec<(String, std::path::PathBuf)>>,
    /// Android: the import's text field (the mission's JSON pasted in).
    pasted: Option<String>,
    /// The mission being edited.
    pub editor: Option<editor::Editor>,
    /// The unit and radar types the editor offers (loaded on first use).
    tables: Option<std::sync::Arc<Tables>>,
    /// FLY was clicked: the stores and the start to choose before the flight.
    preflight: Option<preflight::Preflight>,
    /// A mission to fly (taken by the menu, which starts the flight).
    pub fly: Option<preflight::Preflight>,
}

impl CustomMissionWindow {
    pub fn show(&mut self) {
        self.open = true;
        self.refresh();
    }

    /// Flying a mission failed: why, on the list (or the editor).
    pub fn fail(&mut self, why: String) {
        self.message = Some((why.clone(), true));
        if let Some(e) = self.editor.as_mut() {
            e.fail(why);
        }
    }

    /// FLY on `m`: the screen before the flight.
    fn prepare(&mut self, m: CustomMission, data: &MissionData, settings: &Settings) {
        match preflight::Preflight::new(m, data, settings) {
            Ok(p) => self.preflight = Some(p),
            Err(e) => self.fail(format!("{e:#}")),
        }
    }

    fn refresh(&mut self) {
        self.list = store::list();
        if self.picked.as_ref().is_some_and(|p| !self.list.iter().any(|e| e.slug == *p)) {
            self.picked = None;
        }
    }

    /// `--custom-editor [name]`: the window open at start, the named mission in the editor (a
    /// new one on Central Europe without a name).
    pub fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let Some(at) = args.iter().position(|a| a == "--custom-editor") else {
            // `--custom-list`: the list open at start.
            let mut w = Self::default();
            if args.iter().any(|a| a == "--custom-list") {
                w.show();
            }
            return w;
        };
        let mut w = Self::default();
        w.show();
        w.editor = Some(match args.get(at + 1).filter(|a| !a.starts_with("--")) {
            Some(name) => match store::load(&store::slug(name)) {
                Ok(m) => editor::Editor::open(m, Some(store::slug(name))),
                Err(e) => {
                    w.message = Some((format!("{e:#}"), true));
                    editor::Editor::blank()
                }
            },
            None => editor::Editor::blank(),
        });
        // `--custom-fly`: its FLY clicked (the stores and the start to choose).
        if args.iter().any(|a| a == "--custom-fly")
            && let Some(m) = w.editor.as_ref().map(|e| e.mission.clone())
            && let Ok(data) = MissionData::load()
        {
            w.prepare(m, &data, &Settings::from_args());
        }
        // `--custom-select <unit id>`: that unit selected (its card), `--custom-page units`.
        if let Some(e) = w.editor.as_mut() {
            let get = |f: &str| args.windows(2).find(|a| a[0] == f).map(|a| a[1].clone());
            if let Some(id) = get("--custom-select").and_then(|s| s.parse().ok()) {
                e.selected = editor::Selection::Unit(id);
            }
            if get("--custom-page").as_deref() == Some("units") {
                e.show_units();
            }
        }
        w
    }
}

/// What keeps `m` from being flown: [`CustomMission::validate`] and what takes knowing the
/// player's aircraft.
fn issues(m: &CustomMission, world: &MissionWorld) -> Vec<Issue> {
    let mut issues = m.validate(world);
    if m.primary.iter().chain(&m.secondary).any(|&t| m.is_pickup(t))
        && m.player().is_some()
        && !launch::player_aircraft(m).0.spec().helicopter
    {
        issues.push(Issue::SoldierNoHelicopter);
    }
    issues
}

/// An AI aircraft type the editor offers.
#[derive(Debug, Clone)]
pub struct PlaneType {
    pub id: String,
    pub name: String,
    pub helicopter: bool,
    /// The friendly side's type (its default side).
    pub friendly: bool,
    pub years: stealth_formats::Years,
}

/// A SAM site's radar type the editor offers.
#[derive(Debug, Clone)]
pub struct RadarType {
    pub id: String,
    pub name: String,
}

/// The types the editor offers: the AI aircraft, the SAM sites' radars.
#[derive(Debug, Clone, Default)]
pub struct Tables {
    pub planes: Vec<PlaneType>,
    pub radars: Vec<RadarType>,
    /// The way the runways and carriers point, by theater (1 north, -1 south).
    pub start_dir: Vec<i16>,
}

impl Tables {
    fn load(data: &GameData) -> Self {
        let sim = stealth_host::theater::sim_tables().ok();
        let planes = data
            .tables
            .planes
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let t = sim.as_ref().and_then(|s| s.aircraft.get(i));
                let kind = t.map_or(stealth_sim::AircraftKind::Plane, |t| t.kind);
                (kind != stealth_sim::AircraftKind::Drone && !p.id.is_empty()).then(|| PlaneType {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    helicopter: kind == stealth_sim::AircraftKind::Helicopter,
                    friendly: t.is_some_and(|t| t.radar == -1),
                    years: p.years,
                })
            })
            .collect();
        let radars = data
            .tables
            .radars
            .iter()
            .enumerate()
            .filter(|&(t, _)| data.tables.sam_radars.get(t).copied().unwrap_or(false))
            .map(|(t, id)| RadarType {
                id: id.clone(),
                name: sim
                    .as_ref()
                    .and_then(|s| s.threats.get(t))
                    .map_or_else(|| id.to_ascii_uppercase(), |th| th.name.clone()),
            })
            .collect();
        let start_dir = crate::flight::SimTables::load().start_dir;
        Tables { planes, radars, start_dir }
    }

    pub fn plane(&self, id: &str) -> Option<&PlaneType> {
        self.planes.iter().find(|p| p.id == id)
    }

    /// The heading (degrees) of an aircraft on a base of theater `t`.
    pub fn runway(&self, t: Option<usize>) -> u16 {
        let south = t.and_then(|t| self.start_dir.get(t)).is_some_and(|&d| d < 0);
        if south { 180 } else { 0 }
    }

    pub fn radar_name(&self, id: &str) -> String {
        self.radars
            .iter()
            .find(|r| r.id == id)
            .map_or_else(|| id.to_uppercase(), |r| r.name.clone())
    }
}

/// The theater's world a mission is edited on (its era's).
pub fn world_of<'a>(
    data: &'a GameData,
    m: &CustomMission,
) -> Option<&'a stealth_mission::MissionWorld> {
    let th = data.theaters.get(m.theater_index()?)?;
    Some(th.world_for(if th.offers(m.era) { m.era } else { Era::Native }))
}

/// The theater code of the mission being edited, for the map picture (`planner::prepare_map`).
pub fn editing_theater(w: &CustomMissionWindow) -> Option<String> {
    w.editor.as_ref().filter(|_| w.open).map(|e| e.mission.theater.clone())
}

/// A small, dim line of text.
fn dim(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(egui::RichText::new(text.into()).small().color(crate::menu::DIM));
}
