//! The liveries there are, and which one each aircraft wears.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use stealth_formats::Era;
use stealth_livery::{Catalogue, Livery, Side};

use super::shop::{Paint, Wears};
use crate::settings::AppState;

/// The players' choices, by aircraft type (`config/`).
const FILE: &str = "liveries.json";

/// What a player has chosen for a type of aircraft.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pick {
    /// The theater's.
    #[default]
    Automatic,
    /// The plain model.
    Unpainted,
    /// One of the game's (`Catalogue`).
    Game(String),
}

/// On an aircraft model's root: whose livery it wears.
#[derive(Component, Debug, Clone)]
pub struct Wearer {
    /// The model's root node (`aircraft_024`).
    pub model: String,
    pub who: Who,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// The player's own aircraft (and the menus' picture of it).
    Own,
    /// Another pilot's.
    Remote,
    /// One of a side's.
    Side(Side),
    /// An aircraft shown for itself (the menus' scenes): of the side that flies its type.
    Shown,
}

impl Wearer {
    pub fn new(model: impl Into<String>, who: Who) -> Self {
        Self { model: model.into(), who }
    }

    pub fn side(model: impl Into<String>, friendly: bool) -> Self {
        Self::new(model, Who::Side(if friendly { Side::Blue } else { Side::Red }))
    }
}

/// Where and when an aircraft flies.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    theater: String,
    era: Era,
}

#[derive(Resource)]
pub struct Liveries {
    pub catalogue: Arc<Catalogue>,
    /// `--livery`: what every aircraft wears (a file), or the player's (a name).
    test: Option<Arc<Paint>>,
    picks: BTreeMap<String, Pick>,
    /// The theater flown in or behind the menus, and the one chosen in a menu.
    here: Place,
    chosen: Place,
    flying: bool,
    /// The game's liveries made so far, by name and aircraft.
    made: Mutex<HashMap<(String, String), Arc<Paint>>>,
}

impl FromWorld for Liveries {
    fn from_world(_: &mut World) -> Self {
        let catalogue = Catalogue::load(stealth_host::assets::read_to_string).unwrap_or_else(|e| {
            error!("no liveries: {e:#}");
            Catalogue::default()
        });
        let args: Vec<String> = std::env::args().collect();
        let named = args.iter().position(|a| a == "--livery").and_then(|i| args.get(i + 1));
        let mut picks: BTreeMap<String, Pick> = crate::prefs::load_json(FILE).unwrap_or_default();
        let mut test = None;
        if let Some(name) = named {
            if let Some(e) = catalogue.get(name) {
                for a in &e.aircraft {
                    picks.insert(a.clone(), Pick::Game(e.id.clone()));
                }
            } else if name == "none" {
                let plain = Livery::new("", "", vec![]);
                test = Some(Paint::new(plain));
            } else {
                test = std::fs::read_to_string(name)
                    .map_err(anyhow::Error::from)
                    .and_then(|t| Livery::from_json(&t))
                    .map_err(|e| warn!("livery {name}: {e:#}"))
                    .ok()
                    .map(Paint::new);
            }
        }
        let place = Place { theater: String::new(), era: Era::ColdWar };
        Self {
            catalogue: Arc::new(catalogue),
            test,
            picks,
            here: place.clone(),
            chosen: place,
            flying: false,
            made: default(),
        }
    }
}

impl Liveries {
    /// A livery of the game's for a type of aircraft.
    fn game(&self, id: &str, aircraft: &str) -> Option<Arc<Paint>> {
        let e = self.catalogue.get(id)?;
        let mut made = self.made.lock().unwrap();
        let paint = made
            .entry((id.into(), aircraft.into()))
            .or_insert_with(|| Paint::new(self.catalogue.livery(e, aircraft)));
        Some(paint.clone())
    }

    /// What a side's aircraft of a type wears in a theater.
    fn automatic(&self, aircraft: &str, side: Side, place: &Place) -> Option<Arc<Paint>> {
        let era = place.era.in_theater(&place.theater).code();
        let e = self.catalogue.automatic(aircraft, side, &place.theater, era)?;
        self.game(&e.id, aircraft)
    }

    pub fn pick(&self, aircraft: &str) -> Pick {
        self.picks.get(aircraft).cloned().unwrap_or_default()
    }

    fn worn(&self, w: &Wearer) -> Wears {
        let own = w.who == Who::Own;
        let paint = || {
            if let Some(t) = &self.test {
                return Some(t.clone());
            }
            let aircraft = self.catalogue.type_of(&w.model)?;
            match w.who {
                Who::Own => {
                    let place = if self.flying { &self.here } else { &self.chosen };
                    match self.pick(aircraft) {
                        Pick::Unpainted => None,
                        Pick::Game(id) => self.game(&id, aircraft),
                        Pick::Automatic => self.automatic(aircraft, Side::Blue, place),
                    }
                }
                Who::Remote => self.automatic(aircraft, Side::Blue, &self.here),
                Who::Side(side) => self.automatic(aircraft, side, &self.here),
                Who::Shown => {
                    use crate::aircraft::AircraftKind;
                    let flown = AircraftKind::ALL.iter().any(|k| k.spec().model == w.model);
                    let side = if flown { Side::Blue } else { Side::Red };
                    self.automatic(aircraft, side, &self.here)
                }
            }
        };
        Wears { model: w.model.clone(), paint: paint(), own }
    }
}

/// The theater and era flown in (or behind the menus).
pub(super) fn follow_flight(
    mut liveries: ResMut<Liveries>,
    theater: Option<Res<crate::world::Theater>>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    state: Res<State<AppState>>,
) {
    let Some(theater) = theater else { return };
    let flying = *state.get() != AppState::Menu;
    let era = mission.filter(|_| flying).map_or(Era::Native, |m| m.0.settings.era);
    let here = Place { theater: theater.id.clone(), era };
    if liveries.here != here || liveries.flying != flying {
        (liveries.here, liveries.flying) = (here, flying);
    }
}

/// Gives every aircraft its livery, and another when the choices change.
pub(super) fn choose(
    mut commands: Commands,
    liveries: Res<Liveries>,
    wearers: Query<(Entity, Ref<Wearer>)>,
) {
    for (e, w) in &wearers {
        if liveries.is_changed() || w.is_changed() {
            commands.entity(e).insert(liveries.worn(&w));
        }
    }
}
