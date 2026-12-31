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
    /// One of the player's own files (`store`).
    Own(String),
}

/// On an aircraft model's root: whose livery it wears.
#[derive(Component, Debug, Clone)]
pub struct Wearer {
    /// The model's root node (`aircraft_024`).
    pub model: String,
    pub who: Who,
    /// For one shown for itself: what it wears (the REFERENCE window's choice).
    pub pick: Pick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// The player's own aircraft (and the menus' picture of it).
    Own,
    /// Another player's (his number).
    Remote(u8),
    /// One of a side's.
    Side(Side),
    /// An aircraft shown for itself (the menus' scenes) or a ground unit: of the side that has
    /// its type.
    Shown,
}

impl Wearer {
    pub fn new(model: impl Into<String>, who: Who) -> Self {
        Self { model: model.into(), who, pick: Pick::Automatic }
    }

    /// A ground unit or SAM site, None for a model that takes no paint.
    pub fn ground(model: &str) -> Option<Self> {
        stealth_livery::ramps::vehicle(model)?;
        Some(Self::new(model, Who::Shown))
    }

    pub fn side(model: impl Into<String>, friendly: bool) -> Self {
        Self::new(model, Who::Side(if friendly { Side::Blue } else { Side::Red }))
    }
}

/// Where and when an aircraft flies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub theater: String,
    pub era: Era,
}

#[derive(Resource)]
pub struct Liveries {
    pub catalogue: Arc<Catalogue>,
    /// `--livery`: what every aircraft wears (a file), or the player's (a name).
    test: Option<Arc<Paint>>,
    picks: BTreeMap<String, Pick>,
    /// `--livery`'s picks, before the player's own and never saved.
    asked: BTreeMap<String, Pick>,
    /// The player's own, by file.
    pub(super) own: BTreeMap<String, Arc<Paint>>,
    /// The theater flown in or behind the menus, and the one chosen in a menu.
    here: Place,
    chosen: Place,
    flying: bool,
    /// What the other players' aircraft are painted with, by number: the type and the choice
    /// (`Pick::Own` with its paint).
    pub(super) others: HashMap<u8, (String, Pick, Option<Arc<Paint>>)>,
    /// Those they painted themselves are shown (`Settings::other_liveries`).
    show_others: bool,
    /// The player whose aircraft this one is a crewman of.
    ridden: Option<u8>,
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
        let mut asked = BTreeMap::new();
        let mut test = None;
        if let Some(name) = named {
            if let Some(e) = catalogue.get(name) {
                for a in &e.aircraft {
                    asked.insert(a.clone(), Pick::Game(e.id.clone()));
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
            picks: crate::prefs::load_json(FILE).unwrap_or_default(),
            asked,
            own: super::store::list(),
            here: place.clone(),
            chosen: place,
            flying: false,
            others: HashMap::new(),
            show_others: true,
            ridden: None,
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

    /// The player's choice for a type; the theater's livery for one that is gone.
    pub fn pick(&self, aircraft: &str) -> Pick {
        let pick = self.asked.get(aircraft).or_else(|| self.picks.get(aircraft));
        match pick {
            Some(Pick::Game(id)) if self.catalogue.get(id).is_none() => Pick::Automatic,
            Some(Pick::Own(slug)) if !self.own.contains_key(slug) => Pick::Automatic,
            p => p.cloned().unwrap_or_default(),
        }
    }

    /// The player chooses: remembered.
    pub fn set_pick(&mut self, aircraft: &str, pick: Pick) {
        self.asked.remove(aircraft);
        self.picks.insert(aircraft.into(), pick);
        if let Err(e) = crate::prefs::save_json(FILE, &self.picks) {
            warn!("{FILE}: {e:#}");
        }
    }

    /// Where the player's aircraft flies: the menu's choice, or the flight's.
    pub fn place(&self) -> &Place {
        if self.flying { &self.here } else { &self.chosen }
    }

    /// The game's livery the player's aircraft wears by itself.
    pub fn standard(&self, aircraft: &str) -> Option<&stealth_livery::catalogue::Entry> {
        let p = self.place();
        let era = p.era.in_theater(&p.theater).code();
        self.catalogue.automatic(aircraft, Side::Blue, &p.theater, era)
    }

    /// The paint of a choice for a type; None for the plain model.
    pub fn paint_of(&self, aircraft: &str, pick: &Pick) -> Option<Arc<Paint>> {
        match pick {
            Pick::Unpainted => None,
            Pick::Game(id) => self.game(id, aircraft),
            Pick::Own(slug) => self.own.get(slug).cloned(),
            Pick::Automatic => self.automatic(aircraft, Side::Blue, self.place()),
        }
    }

    /// What player `p`'s aircraft wears: the theater's until he says something else.
    fn other(&self, p: u8, aircraft: &str) -> Option<Arc<Paint>> {
        let automatic = || self.automatic(aircraft, Side::Blue, &self.here);
        match self.others.get(&p).filter(|o| o.0 == aircraft) {
            Some((_, Pick::Unpainted, _)) => None,
            Some((_, Pick::Game(id), _)) => self.game(id, aircraft).or_else(automatic),
            Some((_, Pick::Own(_), Some(paint))) if self.show_others => Some(paint.clone()),
            _ => automatic(),
        }
    }

    /// The game's livery an aircraft or a ground unit shown for itself wears: of the side that
    /// flies its type.
    pub fn shown(&self, model: &str) -> Option<&stealth_livery::catalogue::Entry> {
        let aircraft = self.catalogue.type_of(model)?;
        let flown = crate::aircraft::AircraftKind::ALL.iter().any(|k| k.spec().model == model);
        let blue = flown || aircraft == stealth_livery::ramps::BLUE_VEHICLE;
        // (Some types only the friendly side's AI flies: the F-15C, the Hornets, the A-4.)
        let sides = if blue { [Side::Blue, Side::Red] } else { [Side::Red, Side::Blue] };
        let era = self.here.era.in_theater(&self.here.theater).code();
        let of = |s| self.catalogue.automatic(aircraft, s, &self.here.theater, era);
        sides.into_iter().find_map(of)
    }

    fn worn(&self, w: &Wearer) -> Wears {
        let own = w.who == Who::Own;
        let paint = || {
            if let Some(t) = &self.test {
                return Some(t.clone());
            }
            let aircraft = self.catalogue.type_of(&w.model)?;
            match w.who {
                Who::Own if let Some(p) = self.ridden => self.other(p, aircraft),
                Who::Own => self.paint_of(aircraft, &self.pick(aircraft)),
                Who::Remote(p) => self.other(p, aircraft),
                Who::Side(side) => self.automatic(aircraft, side, &self.here),
                Who::Shown if w.pick != Pick::Automatic => self.paint_of(aircraft, &w.pick),
                Who::Shown => self.game(&self.shown(&w.model)?.id, aircraft),
            }
        };
        Wears { model: w.model.clone(), paint: paint(), live: None, own }
    }
}

/// The theater and era flown in (or behind the menus).
pub(super) fn follow_flight(
    mut liveries: ResMut<Liveries>,
    theater: Option<Res<crate::world::Theater>>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    state: Res<State<AppState>>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
) {
    let ridden = manning.filter(|m| m.remote_gunner()).map(|m| m.unit as u8);
    let show = settings.other_liveries;
    if (liveries.ridden, liveries.show_others) != (ridden, show) {
        (liveries.ridden, liveries.show_others) = (ridden, show);
    }
    let Some(theater) = theater else { return };
    let flying = *state.get() != AppState::Menu;
    let era = mission.filter(|_| flying).map_or(Era::Native, |m| m.0.settings.era);
    let here = Place { theater: theater.id.clone(), era };
    if liveries.here != here || liveries.flying != flying {
        (liveries.here, liveries.flying) = (here, flying);
    }
}

/// A menu's choice of where and when to fly.
pub fn choose_place(liveries: &mut ResMut<Liveries>, theater: &str, era: Era) {
    if liveries.chosen.theater != theater || liveries.chosen.era != era {
        liveries.chosen = Place { theater: theater.into(), era };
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
            // (It may go in the same frame.)
            commands.entity(e).try_insert(liveries.worn(&w));
        }
    }
}
