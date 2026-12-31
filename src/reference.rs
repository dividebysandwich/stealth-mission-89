//! The main menu's REFERENCE window: every unit of both sides in a list, filtered by type and
//! by side, and the chosen one's model in a 3D preview that the mouse turns (drag) and zooms
//! (wheel); in the headset the controller's aim is the mouse, so its trigger turns and its
//! thumbstick zooms. Aircraft, helicopters, drones and missiles are shown in the air (gear up),
//! vehicles and air defences on a patch of ground, ships on a patch of water.
//!
//! The preview is drawn as the menus' aircraft preview is (`aircraft_preview.rs`): an offscreen
//! camera draws the model, alone on its own layer far from the menu's scene, into a picture egui
//! shows, with daylight twins of the scene's materials. A theater library's model (the ships,
//! the SAM sites) is drawn with that theater's day palette, and its file is loaded when it is
//! first looked at.
//!
//! A seat's view draws the cockpit as the flight does: near the origin (a part a millimetre over
//! the panel would shake and flicker against it as the view turns far from it), with the MSAA
//! option and the eye camera's mip bias.

use std::collections::HashMap;

use bevy::camera::RenderTarget;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use bevy_egui::egui;
use stealth_i18n::{t, t_lines};
use stealth_mission::{Era, Years};
use stealth_sim::aaa::GroundKind;

use crate::aircraft::AircraftKind;
use crate::aircraft_preview::{DayLit, Twins, day_globals, twin};
use crate::camera::{OffscreenCamera, PREVIEW_LAYER};
use crate::cockpit3d::scene::{SceneCockpits, SceneScreens, Screen, Seat};
use crate::layout::{Split, screen_window};
use crate::livery::{Liveries, Pick, Wearer, Who};
use crate::menu::{AMBER, BRIGHT, DIM, GREEN, Panel, big_button, facts, footer_rule, icon};
use crate::mfd::MfdSide;
use crate::models::{LodBias, LodMesh, ModelAssets, ModelLibrary, ModelState};
use crate::palette::VgaPalette;
use crate::palette_material::{
    FLAG_LINE, Globals, LEVEL_AIRCRAFT, PaletteMaterial, PaletteParams, mesh_tag,
};
use crate::rotor_blur::RotorMaterial;
use crate::settings::{AppState, Settings};

/// The window's size, frame included (smaller where the screen is).
const SIZE: egui::Vec2 = egui::vec2(1432.0, 900.0);
/// The list's width beside the preview, and the window width under which the preview goes
/// above the list instead.
const LIST_WIDTH: f32 = 330.0;
const NARROW: f32 = 760.0;
/// Picture size (pixels).
const W: u32 = 1200;
const H: u32 = 700;
/// Where the model stands: far below the menu's scene and away from the aircraft preview's.
const AT: Vec3 = Vec3::new(8000.0, -30_000.0, 0.0);
/// Where a seat's cockpit stands: near the origin, where `f32` positions are a hundredth of a
/// millimetre apart (two millimetres at `AT`), like the flight's eye with its floating origin.
/// Only the preview's camera draws its layer, so the menu's scene there does not matter.
const COCKPIT_AT: Vec3 = Vec3::new(0.0, -200.0, 0.0);
/// Vertical field of view (degrees).
const FOV: f32 = 30.0;
const COCKPIT_FOV: f32 = 62.0;
const COCKPIT_ZOOM: (f32, f32) = (0.8, 3.0);
const COCKPIT_TILT: (f32, f32) = (-1.25, 1.25);
/// How much of the distance that shows the whole box round the model the view keeps at zoom 1
/// (a model fills far less than its box).
const FRAMED: f32 = 0.72;
/// How fast the view turns by itself until it is dragged (radians a second).
const TURN: f32 = 0.35;
/// Where the view starts: round the model from behind it (radians), and above it.
const START: (f32, f32) = (2.5, 0.28);
/// The view's turn per dragged point (radians), and the zoom's range and step per scrolled point.
const DRAG: f32 = 0.008;
const ZOOM: (f32, f32) = (0.5, 8.0);
const ZOOM_STEP: f32 = 0.004;
/// How far the view tilts: all round a unit in the air, never under the ground or the water.
const TILT_AIR: (f32, f32) = (-1.4, 1.4);
const TILT_SURFACE: (f32, f32) = (0.04, 1.4);
/// The patch under a unit on the ground or the water: its radius by the model's, and how far
/// under the model's own ground polygons it lies (m).
const PATCH: f32 = 1.5;
const PATCH_DROP: f32 = 0.04;
/// The patches' colours and the sky's behind them (sRGB): the patches are drawn in the nearest
/// colour of the palette.
const WATER: [f32; 3] = [0.08, 0.35, 0.62];
const GROUND: [f32; 3] = [0.30, 0.46, 0.18];
const SKY: [u8; 3] = [112, 158, 204];

pub struct ReferencePlugin;

impl Plugin for ReferencePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ReferenceWindow::from_args())
            .add_systems(
                Update,
                (
                    update,
                    update_cockpit,
                    (draw_cockpit_screens, draw_cockpit_instruments)
                        .after(crate::menu_scene::ShotSet),
                )
                    .chain()
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_exists::<crate::palette::Palette>),
            )
            .add_systems(OnExit(AppState::Menu), cleanup);
    }
}

/// What kind of unit it is (the type filter's buttons).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Category {
    Aircraft,
    Helicopter,
    Vehicle,
    AirDefence,
    Drone,
    Missile,
    Ship,
}

impl Category {
    const ALL: [Category; 7] = [
        Category::Aircraft,
        Category::Helicopter,
        Category::Vehicle,
        Category::AirDefence,
        Category::Drone,
        Category::Missile,
        Category::Ship,
    ];

    fn title_id(self) -> &'static str {
        match self {
            Category::Aircraft => "debrief-aircraft",
            Category::Helicopter => "ref-helicopters",
            Category::Vehicle => "ref-vehicles",
            Category::AirDefence => "ops-tab-air-defence",
            Category::Drone => "debrief-drones",
            Category::Missile => "ref-missiles",
            Category::Ship => "ref-ships",
        }
    }

    fn setting(self) -> Setting {
        match self {
            Category::Vehicle | Category::AirDefence => Setting::Ground,
            Category::Ship => Setting::Water,
            _ => Setting::Air,
        }
    }
}

/// Where a unit is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setting {
    Air,
    Ground,
    Water,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    External,
    Front,
    Back,
    Side,
}

impl View {
    const ALL: [Self; 4] = [Self::External, Self::Front, Self::Back, Self::Side];

    fn title(self) -> &'static str {
        t!(match self {
            Self::External => "ref-view-external",
            Self::Front => "ref-view-front",
            Self::Back => "ref-view-back",
            Self::Side => "ref-view-side",
        })
    }

    fn zoom_range(self) -> (f32, f32) {
        if self == Self::External { ZOOM } else { COCKPIT_ZOOM }
    }
}

/// A cockpit model and the camera's displacement from its design eye.
#[derive(Clone, Copy)]
struct CockpitView {
    seat: Seat,
    offset: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Blue,
    Red,
}

impl Side {
    fn title_id(self) -> &'static str {
        match self {
            Side::Blue => "ops-friendly",
            Side::Red => "ops-enemy",
        }
    }
}

/// A unit's name: a designation (the same in every language) or a message id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitName {
    Plain(&'static str),
    Id(&'static str),
}

impl UnitName {
    fn text(self) -> &'static str {
        match self {
            UnitName::Plain(s) => s,
            UnitName::Id(id) => t!(id),
        }
    }
}

/// A unit of the list: its model is `node` of the model file `file`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    name: UnitName,
    category: Category,
    side: Side,
    file: &'static str,
    node: String,
    /// Years in service (the era filter's).
    years: Years,
}

/// Years a unit of the list is in service, by its name (any time for one not listed).
fn years_of(name: &str) -> Years {
    let (from, to) = match name {
        "F-15 Eagle" => (1976, None),
        "F/A-18C Hornet" => (1983, None),
        "A-4E Skyhawk" => (1956, Some(2003)),
        "F/A-18D Hornet" => (1988, None),
        "F-4E Phantom II" => (1960, None),
        "EF-111 Raven" => (1981, Some(1998)),
        "MiG-17 Fresco" => (1952, None),
        "MiG-19 Farmer" => (1955, None),
        "Il-28 Beagle" => (1950, None),
        "Su-22 Fitter" => (1970, None),
        "Su-24 Fencer" => (1974, None),
        "Su-25 Frogfoot" => (1981, None),
        "Mi-8 Hip" => (1967, None),
        "MiG-21 Fishbed" => (1959, None),
        "MiG-23 Flogger" => (1970, None),
        "MiG-25 Foxbat / MiG-31 Foxhound" => (1970, None),
        "MiG-29 Fulcrum" => (1983, None),
        "Su-27 Flanker / Su-34" => (1985, None),
        "Su-35 Flanker-E" => (2014, None),
        "Su-33 Flanker-D" => (1998, None),
        "Su-30SM Flanker-H" => (2012, None),
        "Yak-38 Forger" => (1976, Some(1991)),
        "Mirage F1" => (1973, None),
        "F-5 Tiger" => (1964, None),
        "F-14A Tomcat" => (1974, None),
        "Tu-95 Bear" => (1956, None),
        "A-50 Mainstay" => (1984, None),
        "An-72 Coaler" => (1977, None),
        "Mi-24 Hind" => (1972, None),
        "FP-2" | "Stork-100" | "Interceptor" | "Geran-3" => (2023, None),
        "X-12" | "FP-7" | "FP-5 Flamingo" => (2025, None),
        "Geran-2" => (2021, None),
        "Iskander-M" | "Iskander TEL" => (2006, None),
        "Kh-101" => (2012, None),
        "BGM-109 Tomahawk" => (1983, None),
        "RIM-66 SM-2MR" => (1983, None),
        "RIM-174 SM-6" => (2013, None),
        "R-77 (AA-12 Adder)" => (1994, None),
        "Arleigh Burke" => (1991, None),
        "Leopard 2" => (1979, None),
        "M2 Bradley" => (1981, None),
        "FP-7 launcher" | "Flamingo launcher" => (2025, None),
        "T-90" => (1992, None),
        "BMP-2" => (1980, None),
        "Gepard" => (1976, Some(2010)),
        "Patriot" | "Patriot radar" => (1984, None),
        "NASAMS" | "NASAMS radar" => (1998, None),
        "ZSU-23-4" => (1965, None),
        "ZSU-57-2" => (1957, Some(2000)),
        "S-60" => (1950, None),
        "SA-14" => (1974, None),
        "SA-9" => (1968, None),
        "SA-13" => (1976, None),
        "USV" => (2022, None),
        "Stinger" => (1981, None),
        "Phalanx CIWS" => (1980, None),
        "T-72" => (1973, None),
        "T-55" => (1958, None),
        "BTR-60" => (1961, None),
        "M48 Patton" => (1953, Some(1997)),
        "M113" => (1960, None),
        "M163 VADS" => (1969, Some(2000)),
        "M48 Chaparral" => (1969, Some(1998)),
        "I-Hawk launcher" | "I-Hawk radar" => (1960, Some(2010)),
        "KS-19" => (1949, None),
        "SON-9 Fire Can" => (1955, None),
        "Scud TEL" => (1964, None),
        "S-75 (SA-2) launcher" | "S-75 (SA-2) Fan Song radar" => (1957, None),
        "S-300 (SA-10) launcher" | "S-300 (SA-10) radar" => (1978, None),
        "Hawk launcher" | "Hawk radar" => (1960, None),
        "9K33 Osa (SA-8)" => (1971, None),
        "9K330 Tor (SA-15)" | "Tor (SA-15) battery" => (1986, None),
        "Buk-M2 (SA-17) launcher" | "Buk-M2 (SA-17) radar" => (2008, None),
        "Pantsir-S1 (SA-22)" | "Pantsir-S1 (SA-22) battery" => (2012, None),
        "Krivak" => (1970, None),
        "Typhoon" => (1981, None),
        _ => return Years::ANY,
    };
    Years::new(from, to)
}

impl Entry {
    /// Entries sharing an airframe model share its cockpit options.
    fn aircraft(&self) -> Option<AircraftKind> {
        crate::menu::AIRCRAFT.into_iter().find(|k| k.spec().model == self.node)
    }

    fn cockpit_view(kind: AircraftKind, view: View) -> Option<CockpitView> {
        let spec = kind.spec();
        let seat = match view {
            View::External => return None,
            View::Front => Seat::Cockpit(kind),
            View::Back | View::Side => {
                if let Some(crew) = &spec.gunner_seat {
                    let alongside = (crew.eye.x - spec.eye.x).abs() > 0.1;
                    if alongside == (view == View::Side) {
                        return Some(CockpitView { seat: Seat::Crew(kind), offset: Vec3::ZERO });
                    }
                }
                match view {
                    // These flight decks include both seats, mirrored about the centreline.
                    View::Side
                        if matches!(
                            kind,
                            AircraftKind::UH60
                                | AircraftKind::MH60R
                                | AircraftKind::CH47
                                | AircraftKind::C5
                                | AircraftKind::AC130
                        ) =>
                    {
                        return Some(CockpitView {
                            seat: Seat::Cockpit(kind),
                            offset: Vec3::X * (-2.0 * spec.eye.x),
                        });
                    }
                    View::Back if kind == AircraftKind::AC130 => {
                        Seat::Console(crate::cockpit3d::GUNNER_CONSOLE_MODEL)
                    }
                    View::Back => Seat::Console(spec.console.as_ref()?.model),
                    _ => return None,
                }
            }
        };
        Some(CockpitView { seat, offset: Vec3::ZERO })
    }

    /// Metres per model unit, as the game draws it.
    fn scale(&self) -> f32 {
        match self.file {
            "aircraft" | "aircraft_blue" | "aircraft_red" | "drones" | "aaa" => {
                crate::player::AIRCRAFT_MODEL_SCALE as f32
            }
            // (The carriers and the escorts are built 4 world units to the model unit.)
            "carrier" | "ships" => crate::models::tile_model_scale(&self.node, 4.0),
            _ => crate::models::tile_model_scale(&self.node, 1.0),
        }
    }

    /// The theater whose palette colours it (None: the menu scene's own).
    fn theater(&self) -> Option<&'static str> {
        (!matches!(
            self.file,
            "aircraft" | "aircraft_blue" | "aircraft_red" | "drones" | "aaa" | "carrier" | "ships"
        ))
        .then_some(self.file)
    }
}

/// The AI's aircraft, drones and missiles: (name, type, side, model number), the model in
/// the file holding it (`model_files::file_of`).
const FLIGHTS: [(&str, Category, Side, u16); 43] = {
    use Category::{Aircraft as A, Drone as D, Helicopter as H, Missile as M};
    use Side::{Blue as B, Red as R};
    [
        ("F-15 Eagle", A, B, 21),
        ("F/A-18C Hornet", A, B, 26),
        ("F/A-18D Hornet", A, B, 3),
        ("A-4E Skyhawk", A, B, 211),
        ("EF-111 Raven", A, B, 29),
        ("MiG-17 Fresco", A, R, 18),
        ("MiG-19 Farmer", A, R, 2),
        ("MiG-21 Fishbed", A, R, 28),
        ("MiG-23 Flogger", A, R, 7),
        ("MiG-25 Foxbat / MiG-31 Foxhound", A, R, 0),
        ("MiG-29 Fulcrum", A, R, 16),
        ("Su-27 Flanker / Su-34", A, R, 22),
        ("Su-35 Flanker-E", A, R, 38),
        ("Su-33 Flanker-D", A, R, 39),
        ("Su-30SM Flanker-H", A, R, 40),
        ("Yak-38 Forger", A, R, 13),
        ("Mirage F1", A, R, 19),
        ("F-5 Tiger", A, R, 20),
        ("F-4E Phantom II", A, R, 8),
        ("F-14A Tomcat", A, R, 5),
        ("Su-22 Fitter", A, R, 17),
        ("Su-24 Fencer", A, R, 31),
        ("Su-25 Frogfoot", A, R, 33),
        ("Il-28 Beagle", A, R, 4),
        ("Tu-95 Bear", A, R, 14),
        ("A-50 Mainstay", A, R, 9),
        ("An-72 Coaler", A, R, 6),
        ("Mi-24 Hind", H, R, 102),
        ("Mi-8 Hip", H, R, 107),
        ("FP-2", D, B, 103),
        ("Stork-100", D, B, 104),
        ("Interceptor", D, B, 105),
        ("X-12", D, B, 106),
        ("Geran-2", D, R, 100),
        ("Geran-3", D, R, 101),
        ("FP-7", M, B, 89),
        ("FP-5 Flamingo", M, B, 90),
        ("BGM-109 Tomahawk", M, B, 97),
        ("RIM-66 SM-2MR", M, B, 98),
        ("RIM-174 SM-6", M, B, 99),
        ("Iskander-M", M, R, 87),
        ("Kh-101", M, R, 88),
        ("R-77 (AA-12 Adder)", M, R, 41),
    ]
};

/// The simulation's ground units (`sim_render::unit_model`), named by the simulation.
pub(crate) const UNITS: [(GroundKind, Category, Side); 33] = {
    use Category::{AirDefence as D, Ship as S, Vehicle as V};
    use GroundKind as K;
    use Side::{Blue as B, Red as R};
    [
        (K::Leopard2, V, B),
        (K::Bradley, V, B),
        (K::M48, V, B),
        (K::M113, V, B),
        (K::Fp7Launcher, V, B),
        (K::FlamingoLauncher, V, B),
        (K::T90, V, R),
        (K::Bmp2, V, R),
        (K::T72, V, R),
        (K::T55, V, R),
        (K::Btr60, V, R),
        (K::IskanderTel, V, R),
        (K::ArmyTruck, V, R),
        (K::CivTruck, V, R),
        (K::Technical, V, R),
        (K::Gepard, D, B),
        (K::PatriotLauncher, D, B),
        (K::PatriotRadar, D, B),
        (K::NasamsLauncher, D, B),
        (K::NasamsRadar, D, B),
        (K::M163, D, B),
        (K::Chaparral, D, B),
        (K::HawkLauncher, D, B),
        (K::HawkRadar, D, B),
        (K::Zsu, D, R),
        (K::Zsu572, D, R),
        (K::S60, D, R),
        (K::Ks19, D, R),
        (K::FireCan, D, R),
        (K::Manpads, D, R),
        (K::Sa9, D, R),
        (K::Sa13, D, R),
        (K::Usv, S, R),
    ]
};

/// The theater libraries' ships, SAM sites and vehicles (tools/theater/libraries, the shape
/// numbers as `models::REAL_SCALE` has them): (name, type, side, file, shape).
const TILES: [(UnitName, Category, Side, &str, u16); 23] = {
    use Category::{AirDefence as D, Ship as S, Vehicle as V};
    use Side::{Blue as B, Red as R};
    use UnitName::{Id, Plain as P};
    [
        (P("Scud TEL"), V, R, "desert_storm", 20),
        (P("S-75 (SA-2) launcher"), D, R, "cuba", 33),
        (P("S-75 (SA-2) Fan Song radar"), D, R, "cuba", 38),
        (P("S-300 (SA-10) launcher"), D, R, "central_europe", 33),
        (P("S-300 (SA-10) radar"), D, R, "central_europe", 38),
        (P("Hawk launcher"), D, R, "persian_gulf", 47),
        (P("Hawk radar"), D, R, "persian_gulf", 52),
        (P("9K33 Osa (SA-8)"), D, R, "libya", 76),
        (P("9K330 Tor (SA-15)"), D, R, "central_europe", 76),
        (P("Tor (SA-15) battery"), D, R, "central_europe", 83),
        (P("Buk-M2 (SA-17) launcher"), D, R, "central_europe", 87),
        (P("Buk-M2 (SA-17) radar"), D, R, "central_europe", 88),
        (P("Pantsir-S1 (SA-22)"), D, R, "central_europe", 89),
        (P("Pantsir-S1 (SA-22) battery"), D, R, "central_europe", 90),
        (Id("obj-aegis-cruiser"), S, B, "persian_gulf", 89),
        (Id("obj-destroyer"), S, R, "north_cape", 64),
        (P("Krivak"), S, R, "ships", 2),
        (P("Typhoon"), S, R, "north_cape", 75),
        (Id("obj-missile-boat"), S, R, "cuba", 53),
        (Id("obj-patrol-boat"), S, R, "central_europe", 53),
        (Id("ref-fishing-boat"), S, R, "korea", 76),
        (Id("ref-trawler"), S, R, "cuba", 76),
        (Id("obj-oil-tanker"), S, R, "persian_gulf", 25),
    ]
};

/// Every unit of the list, in its order.
pub(crate) fn catalogue() -> Vec<Entry> {
    let mut list = Vec::new();
    // (The Retro F-117 is the F-117A's airframe.)
    for kind in
        crate::menu::AIRCRAFT.into_iter().filter(|&k| k != crate::aircraft::AircraftKind::F117Retro)
    {
        let spec = kind.spec();
        list.push(Entry {
            name: UnitName::Plain(kind.name()),
            category: if spec.helicopter { Category::Helicopter } else { Category::Aircraft },
            side: Side::Blue,
            file: crate::model_files::file_of_node(spec.model),
            node: spec.model.to_string(),
            years: crate::era::aircraft_years(kind),
        });
    }
    for (name, category, side, model) in FLIGHTS {
        let file = crate::model_files::file_of(model.into());
        let node = crate::model_files::node_of(model.into());
        let years = years_of(name);
        list.push(Entry { name: UnitName::Plain(name), category, side, file, node, years });
    }
    let unit = |kind: GroundKind| format!("aaa_{:03}", crate::sim_render::unit_model(kind));
    for (kind, category, side) in UNITS {
        // The teams on the friendly side carry Stingers: the same model.
        let name = UnitName::Plain(kind.name());
        let years = years_of(kind.name());
        list.push(Entry { name, category, side, file: "aaa", node: unit(kind), years });
    }
    list.push(Entry {
        name: UnitName::Plain("Stinger"),
        category: Category::AirDefence,
        side: Side::Blue,
        file: "aaa",
        node: unit(GroundKind::Manpads),
        years: years_of("Stinger"),
    });
    list.push(Entry {
        name: UnitName::Plain("Phalanx CIWS"),
        category: Category::AirDefence,
        side: Side::Blue,
        file: "aaa",
        node: format!("aaa_{:03}", crate::sim_render::PHALANX_MODEL),
        years: years_of("Phalanx CIWS"),
    });
    list.push(Entry {
        name: UnitName::Id("quick-drones"),
        category: Category::Drone,
        side: Side::Blue,
        file: "aaa",
        node: unit(GroundKind::DroneCenter),
        years: Years::since(2023),
    });
    list.push(Entry {
        name: UnitName::Id("mt-carrier"),
        category: Category::Ship,
        side: Side::Blue,
        file: "carrier",
        node: "carrier_000".into(),
        years: Years::ANY,
    });
    list.push(Entry {
        name: UnitName::Plain("Arleigh Burke"),
        category: Category::Ship,
        side: Side::Blue,
        file: crate::ship_models::FILE,
        node: "ships_000".into(),
        years: years_of("Arleigh Burke"),
    });
    list.push(Entry {
        name: UnitName::Id("ref-submarine"),
        category: Category::Ship,
        side: Side::Red,
        file: "aaa",
        node: format!("aaa_{:03}", crate::sim_render::SUB_MODEL),
        years: Years::ANY,
    });
    for (name, category, side, file, shape) in TILES {
        let years = match name {
            UnitName::Plain(n) => years_of(n),
            UnitName::Id(_) => Years::ANY,
        };
        let node = format!("{file}_{shape:03}");
        list.push(Entry { name, category, side, file, node, years });
    }
    // By type, the friendly side first, otherwise as listed.
    let order =
        |e: &Entry| (Category::ALL.iter().position(|&c| c == e.category), e.side == Side::Red);
    list.sort_by_key(order);
    list
}

/// The window, and its preview's picture and what draws it.
#[derive(Resource)]
pub struct ReferenceWindow {
    pub open: bool,
    entries: Vec<Entry>,
    /// The filters (None: all) and the chosen unit (of `entries`).
    category: Option<Category>,
    side: Option<Side>,
    /// The era filter ([`Era::Native`]: every era).
    era: Era,
    selected: usize,
    /// The livery it is shown in.
    livery: Pick,
    view: View,
    cockpit_look: Vec2,
    cockpit_zoom: f32,
    cockpit: Option<(usize, View, Entity)>,
    /// The view round the model: its turn and tilt (radians) and zoom, and whether it still
    /// turns by itself.
    yaw: f32,
    pitch: f32,
    zoom: f32,
    turning: bool,
    /// The chosen unit is scrolled into the list's view (it was chosen with the keys).
    reveal: bool,
    image: Option<Handle<Image>>,
    /// The picture as an egui texture (`menu_ui` registers it).
    pub(crate) texture: Option<egui::TextureId>,
    camera: Option<Entity>,
    /// The unit drawn (of `entries`) and its root.
    model: Option<(usize, Entity)>,
    /// The patch of ground or water, and the palette colour and the unit it was made for.
    patch: Option<(Entity, u8, usize)>,
    /// The corners the model's meshes reached so far (its root's frame): turning rotors sweep
    /// their discs into it, so the framing settles.
    reach: Option<(Vec3, Vec3)>,
    /// The daylight shader globals, the unit they were last set for, and the scene's
    /// materials' twins reading them.
    globals: Option<Handle<ShaderBuffer>>,
    lit_for: Option<usize>,
    day: Twins<PaletteMaterial>,
    day_rotors: Twins<RotorMaterial>,
    patches: HashMap<u8, Handle<PaletteMaterial>>,
    /// The theaters' day palettes read so far.
    palettes: HashMap<&'static str, VgaPalette>,
}

impl ReferenceWindow {
    /// `--open-reference [name]`: open, on the first unit whose name contains `name`;
    /// `--reference-view yaw,pitch,zoom` (degrees): the view held there (screenshots).
    pub fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args.get(i + 1));
        let entries = catalogue();
        let wanted = after("--open-reference").flatten().map(|n| n.to_lowercase());
        let selected = wanted
            .and_then(|n| entries.iter().position(|e| e.name.text().to_lowercase().contains(&n)))
            .unwrap_or(0);
        let view: Vec<f32> = after("--reference-view")
            .flatten()
            .map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect())
            .unwrap_or_default();
        // A seat's view instead (`--reference-view` then turns the look round the eye).
        let seat = match after("--reference-seat").flatten().map(String::as_str) {
            Some("front") => Some(View::Front),
            Some("back") => Some(View::Back),
            Some("side") => Some(View::Side),
            _ => None,
        };
        let look = seat.map(|_| {
            let angle = |i: usize| view.get(i).map_or(0.0, |d: &f32| d.to_radians());
            (Vec2::new(angle(0), angle(1)), view.get(2).copied().unwrap_or(1.0))
        });
        let view = if seat.is_some() { Vec::new() } else { view };
        Self {
            open: after("--open-reference").is_some(),
            entries,
            category: None,
            side: None,
            era: Era::Native,
            selected,
            livery: Pick::Automatic,
            view: seat.unwrap_or(View::External),
            cockpit_look: look.map_or(Vec2::ZERO, |l| l.0),
            cockpit_zoom: look.map_or(1.0, |l| l.1),
            cockpit: None,
            yaw: view.first().map_or(START.0, |d| d.to_radians()),
            pitch: view.get(1).map_or(START.1, |d| d.to_radians()),
            zoom: view.get(2).copied().unwrap_or(1.0),
            turning: view.is_empty() && seat.is_none(),
            reveal: true,
            image: None,
            texture: None,
            camera: None,
            model: None,
            patch: None,
            reach: None,
            globals: None,
            lit_for: None,
            day: default(),
            day_rotors: default(),
            patches: default(),
            palettes: default(),
        }
    }

    pub(crate) fn image(&self) -> Option<Handle<Image>> {
        self.image.clone()
    }

    fn shown(&self, e: &Entry) -> bool {
        self.category.is_none_or(|c| c == e.category)
            && self.side.is_none_or(|s| s == e.side)
            && self.era.allows(e.years)
    }

    /// Chooses a unit: the view starts over.
    fn select(&mut self, i: usize) {
        if self.selected != i {
            self.selected = i;
            self.livery = Pick::Automatic;
            self.select_view(View::External);
            self.zoom = 1.0;
            self.pitch = START.1;
            self.turning = true;
        }
    }

    fn select_view(&mut self, view: View) {
        if self.view != view {
            self.view = view;
            self.cockpit_look = Vec2::ZERO;
            self.cockpit_zoom = 1.0;
        }
    }

    fn zoom_by(&mut self, factor: f32) {
        let (low, high) = self.view.zoom_range();
        let zoom =
            if self.view == View::External { &mut self.zoom } else { &mut self.cockpit_zoom };
        *zoom = (*zoom * factor).clamp(low, high);
    }

    /// After a filter changed: the chosen unit stays if it is still listed, else the first.
    fn refilter(&mut self) {
        if !self.entries.get(self.selected).is_some_and(|e| self.shown(e))
            && let Some(first) = self.entries.iter().position(|e| self.shown(e))
        {
            self.select(first);
        }
        self.reveal = true;
    }

    /// The view's tilt range for the chosen unit.
    fn tilt(&self) -> (f32, f32) {
        match self.entries.get(self.selected).map(|e| e.category.setting()) {
            Some(Setting::Air) | None => TILT_AIR,
            _ => TILT_SURFACE,
        }
    }
}

/// A filter's button: lit while it is the one set.
fn filter<T: PartialEq + Copy>(ui: &mut egui::Ui, set: &mut T, value: T, text: &str) -> bool {
    ui.selectable_value(set, value, egui::RichText::new(text).size(16.0)).changed()
}

/// The window (while open).
pub fn reference_ui(ctx: &egui::Context, w: &mut ReferenceWindow, liveries: &Liveries) {
    if !w.open {
        return;
    }
    let mut back = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    // The arrow keys step through the listed units.
    let step = ctx.input(|i| {
        i.key_pressed(egui::Key::ArrowDown) as i32 - i.key_pressed(egui::Key::ArrowUp) as i32
    });
    if step != 0 {
        let listed: Vec<usize> = (0..w.entries.len()).filter(|&i| w.shown(&w.entries[i])).collect();
        if let Some(at) = listed.iter().position(|&i| i == w.selected) {
            let next = (at as i32 + step).clamp(0, listed.len() as i32 - 1) as usize;
            w.select(listed[next]);
            w.reveal = true;
        }
    }
    Panel::new(t!("menu-reference")).window(screen_window(ctx, "Reference", SIZE), ctx, |ui| {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            changed |= filter(ui, &mut w.category, None, t!("ops-filter-all"));
            for c in Category::ALL {
                changed |= filter(ui, &mut w.category, Some(c), t!(c.title_id()));
            }
        });
        ui.horizontal_wrapped(|ui| {
            changed |= filter(ui, &mut w.side, None, t!("ops-filter-all"));
            for s in [Side::Blue, Side::Red] {
                changed |= filter(ui, &mut w.side, Some(s), t!(s.title_id()));
            }
        });
        ui.horizontal_wrapped(|ui| {
            changed |= filter(ui, &mut w.era, Era::Native, t!("ops-filter-all"));
            for e in Era::PERIODS {
                changed |= filter(ui, &mut w.era, e, crate::era::name(e));
            }
        });
        if changed {
            w.refilter();
        }
        ui.separator();
        let split = Split::new(ui, "reference");
        split.body_sized(ui, |ui, height| {
            if ui.available_width() < NARROW {
                // A narrow window: the preview above the list.
                let top = ui.cursor().top();
                preview(ui, w, liveries, height * 0.5);
                let used = ui.cursor().top() - top;
                list(ui, w, ui.available_width(), (height - used).max(80.0));
            } else {
                ui.horizontal_top(|ui| {
                    list(ui, w, LIST_WIDTH, height);
                    ui.separator();
                    ui.vertical(|ui| preview(ui, w, liveries, height));
                });
            }
        });
        split.footer(ui, |ui| {
            ui.add_space(4.0);
            footer_rule(ui);
            if facts(ui.add(big_button(t!("back")).icon(icon::BACK)), t_lines!("back.facts"))
                .clicked()
            {
                back = true;
            }
        });
    });
    if back {
        w.open = false;
    }
}

/// The listed units in a box `width` wide and `height` high that scrolls.
fn list(ui: &mut egui::Ui, w: &mut ReferenceWindow, width: f32, height: f32) {
    let reveal = std::mem::take(&mut w.reveal);
    let mut pick = None;
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("reference list")
                .auto_shrink([false, false])
                .max_height(height)
                .show(ui, |ui| {
                    ui.set_width(width - 16.0);
                    let mut category = None;
                    for (i, e) in w.entries.iter().enumerate().filter(|(_, e)| w.shown(e)) {
                        // A heading over each type while all are listed.
                        if w.category.is_none() && category.replace(e.category) != Some(e.category)
                        {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(t!(e.category.title_id())).small().color(AMBER),
                            );
                        }
                        let colour = if e.side == Side::Red { AMBER } else { GREEN };
                        let text = egui::RichText::new(e.name.text()).color(colour);
                        let row = ui.selectable_label(i == w.selected, text);
                        if row.clicked() {
                            pick = Some(i);
                        }
                        if reveal && i == w.selected {
                            row.scroll_to_me(Some(egui::Align::Center));
                        }
                    }
                });
        },
    );
    if let Some(i) = pick {
        w.select(i);
    }
}

/// The chosen unit's name and side over its picture, with the zoom buttons under it, the whole
/// at most `height` high: the picture takes what the name row and the buttons leave. Dragged it
/// turns, scrolled over it zooms.
fn preview(ui: &mut egui::Ui, w: &mut ReferenceWindow, liveries: &Liveries, height: f32) {
    let Some(e) = w.entries.get(w.selected) else { return };
    let aircraft = e.aircraft();
    let top = ui.cursor().top();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(e.name.text()).size(22.0).color(BRIGHT));
        let colour = if e.side == Side::Red { AMBER } else { GREEN };
        ui.label(egui::RichText::new(t!(e.side.title_id())).small().color(colour));
        ui.label(egui::RichText::new(t!(e.category.title_id())).small().color(DIM));
    });
    // What it can be painted with.
    if let Some(of) = liveries.catalogue.type_of(&e.node) {
        let standard = liveries.shown(&e.node).map_or("-", |e| e.name.as_str());
        let automatic = t!("livery-automatic", name = standard);
        let line = egui::vec2(ui.available_width(), ui.spacing().interact_size.y.max(30.0));
        ui.allocate_ui_with_layout(line, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(t!("livery")).color(DIM));
            let width = ui.available_width().min(420.0);
            let pick = &w.livery;
            let (_, chosen) =
                crate::livery::livery_dropdown(ui, liveries, of, pick, &automatic, width);
            if let Some(p) = chosen {
                w.livery = p;
                w.select_view(View::External);
            }
        });
    }
    // What the name row took (the spacing after it included), and what the picture's spacing
    // and the zoom row will take.
    let above = ui.cursor().top() - top;
    let below = ui.spacing().interact_size.y.max(20.0) + ui.spacing().item_spacing.y;
    // What the column overflowed `height` by in the last frames: the estimates above can fall
    // short (the buttons' real height, the scroll area's margins), so the measure corrects them.
    let slack_id = egui::Id::new("reference preview slack");
    let slack = ui.data(|d| d.get_temp::<f32>(slack_id)).unwrap_or(0.0);
    let picture = (height - above - below - slack).max(60.0);
    let width = ui.available_width().min(picture * W as f32 / H as f32);
    let size = egui::vec2(width, width * H as f32 / W as f32);
    let resp = match w.texture {
        Some(tex) => ui.add(egui::Image::new((tex, size)).sense(egui::Sense::click_and_drag())),
        // (Blank until its picture is drawn.)
        None => ui.allocate_exact_size(size, egui::Sense::hover()).1,
    };
    if resp.dragged() {
        let d = resp.drag_delta();
        if w.view == View::External {
            let (low, high) = w.tilt();
            w.yaw = (w.yaw - d.x * DRAG).rem_euclid(std::f32::consts::TAU);
            w.pitch = (w.pitch + d.y * DRAG).clamp(low, high);
            w.turning = false;
        } else {
            w.cockpit_look.x = (w.cockpit_look.x - d.x * DRAG).rem_euclid(std::f32::consts::TAU);
            w.cockpit_look.y =
                (w.cockpit_look.y - d.y * DRAG).clamp(COCKPIT_TILT.0, COCKPIT_TILT.1);
        }
    }
    if resp.hovered() {
        // The wheel (the headset's thumbstick) zooms here instead of scrolling the window.
        let scroll = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta).y);
        let pinch = ui.input(|i| i.zoom_delta());
        w.zoom_by((scroll * ZOOM_STEP).exp() * pinch);
    }
    ui.horizontal_wrapped(|ui| {
        if crate::menu::icon_button(ui, icon::ZOOM_OUT).clicked() {
            w.zoom_by(1.0 / 1.3);
        }
        if crate::menu::icon_button(ui, icon::ZOOM_IN).clicked() {
            w.zoom_by(1.3);
        }
        for view in View::ALL {
            if (view == View::External
                || aircraft.and_then(|k| Entry::cockpit_view(k, view)).is_some())
                && ui.selectable_label(w.view == view, view.title()).clicked()
            {
                w.select_view(view);
            }
        }
        ui.label(egui::RichText::new(t!("ref-hint")).small().color(DIM));
    });
    // Measured, not estimated: the column's real height against what it was given.
    let over = ui.min_rect().bottom() - top - height;
    let corrected = (slack + over).max(0.0);
    if (corrected - slack).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(slack_id, corrected));
        ui.ctx().request_repaint();
    }
}

/// The marker of the model's root, of the preview's camera and of the patch under the model.
#[derive(Component)]
struct ReferenceModel;

#[derive(Component)]
pub(crate) struct ReferenceCamera;

#[derive(Component)]
struct Patch;

fn despawn(commands: &mut Commands, w: &mut ReferenceWindow) {
    despawn_exterior(commands, w);
    for e in [w.camera.take(), w.cockpit.take().map(|(_, _, e)| e)].into_iter().flatten() {
        commands.entity(e).try_despawn();
    }
}

fn despawn_exterior(commands: &mut Commands, w: &mut ReferenceWindow) {
    let model = w.model.take().map(|(_, e)| e);
    let patch = w.patch.take().map(|(e, ..)| e);
    for e in [model, patch].into_iter().flatten() {
        commands.entity(e).try_despawn();
    }
    w.reach = None;
}

fn cleanup(mut commands: Commands, mut w: ResMut<ReferenceWindow>) {
    despawn(&mut commands, &mut w);
    // (The scene's palette, and with it its materials, is made anew with the next menu.)
    w.day.clear();
    w.day_rotors.clear();
    w.patches.clear();
    w.lit_for = None;
}

/// The palette's colour nearest to `rgb` (sRGB, 0..1): by its hue before its brightness, so a
/// grey as bright as the colour wanted does not win over a darker green or blue.
fn nearest(palette: &VgaPalette, rgb: [f32; 3]) -> u8 {
    let mean = |c: [f32; 3]| (c[0] + c[1] + c[2]) / 3.0;
    let far = |c: &[u8; 3]| {
        let c = [c[0] as f32 / 63.0, c[1] as f32 / 63.0, c[2] as f32 / 63.0];
        let (m, wanted) = (mean(c), mean(rgb));
        let hue = (0..3).map(|k| ((c[k] - m) - (rgb[k] - wanted)).powi(2)).sum::<f32>();
        4.0 * hue + (m - wanted).powi(2)
    };
    (0..palette.colors.len().min(256))
        .min_by(|&a, &b| far(&palette.colors[a]).total_cmp(&far(&palette.colors[b])))
        .unwrap_or(0) as u8
}

/// A flat disc of radius 1 about the origin, facing up.
fn disc() -> Mesh {
    const SIDES: usize = 64;
    let rim = |k: usize| {
        let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
        Vec3::new(a.sin(), 0.0, a.cos())
    };
    let positions: Vec<Vec3> = (0..SIDES).flat_map(|k| [Vec3::ZERO, rim(k), rim(k + 1)]).collect();
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh
}

/// Spawns the camera and the chosen unit's model while the window is open (despawns them when
/// it is not), keeps the model framed and the camera where the view is.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    mut window: ResMut<ReferenceWindow>,
    settings: Res<Settings>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut images: ResMut<Assets<Image>>,
    time: Res<Time<Real>>,
    children: Query<&Children>,
    meshes: Query<Option<&RenderLayers>, With<Mesh3d>>,
    // (Not the afterburner plumes trailing behind.)
    bounds: Query<
        (&Aabb, &GlobalTransform, &InheritedVisibility),
        Without<MeshMaterial3d<crate::afterburner_flame::FlameMaterial>>,
    >,
    roots: Query<&GlobalTransform, With<ReferenceModel>>,
    mut cams: Query<(&mut Transform, &mut Projection), With<ReferenceCamera>>,
    mut patches: Query<&mut Transform, (With<Patch>, Without<ReferenceCamera>)>,
    mut wearers: Query<&mut Wearer>,
    (mut buffers, mut materials, mut rotor_materials, lit, rotors): (
        ResMut<Assets<ShaderBuffer>>,
        ResMut<Assets<PaletteMaterial>>,
        ResMut<Assets<RotorMaterial>>,
        Query<&MeshMaterial3d<PaletteMaterial>, (Without<DayLit>, Without<Patch>)>,
        Query<&MeshMaterial3d<RotorMaterial>, Without<DayLit>>,
    ),
) {
    let w = &mut *window;
    if !w.open {
        if w.camera.is_some() || w.model.is_some() {
            despawn(&mut commands, w);
        }
        return;
    }
    let Some(entry) = w.entries.get(w.selected).cloned() else { return };
    let setting = entry.category.setting();
    let image =
        w.image.get_or_insert_with(|| images.add(crate::camera::offscreen_target(W, H))).clone();
    // The daylight globals, of the unit's theater.
    let globals = w
        .globals
        .get_or_insert_with(|| {
            // Bound as the scene's are (`Palette::new`).
            let mut b = ShaderBuffer::from(Globals::default());
            b.buffer_description.usage |= bevy::render::render_resource::BufferUsages::UNIFORM;
            buffers.add(b)
        })
        .clone();
    let day = match entry.theater() {
        Some(theater) => &*w
            .palettes
            .entry(theater)
            .or_insert_with(|| crate::palette::load_theater_palettes(theater).day),
        None => &assets.palette.theater.day,
    };
    if (w.lit_for != Some(w.selected) || settings.is_changed())
        && let Some(mut b) = buffers.get_mut(&globals)
    {
        b.set_data(day_globals(day, &settings));
        w.lit_for = Some(w.selected);
    }
    if w.camera.is_none() {
        let [r, g, b] = SKY;
        w.camera = Some(
            commands
                .spawn((
                    OffscreenCamera,
                    ReferenceCamera,
                    crate::camera::OffscreenGlobals(globals.clone()),
                    Camera3d::default(),
                    Camera {
                        order: -5,
                        clear_color: ClearColorConfig::Custom(Color::srgb_u8(r, g, b)),
                        ..default()
                    },
                    RenderTarget::Image(image.into()),
                    Projection::Perspective(PerspectiveProjection {
                        fov: FOV.to_radians(),
                        aspect_ratio: W as f32 / H as f32,
                        near: 0.5,
                        far: 5000.0,
                        ..default()
                    }),
                    Tonemapping::None,
                    bevy::light::AmbientLight { brightness: 300.0, ..default() },
                    // Until `palette::apply_msaa` gives it the MSAA option.
                    Msaa::Off,
                    // The cockpit's labels and screens as sharp as in flight.
                    bevy::render::camera::MipBias(crate::camera::DESKTOP_MIP_BIAS),
                    Transform::from_translation(AT + Vec3::Z * 30.0),
                    RenderLayers::layer(PREVIEW_LAYER),
                ))
                .id(),
        );
    }
    if w.view != View::External {
        despawn_exterior(&mut commands, w);
        return;
    }
    // The chosen unit (again when another is chosen).
    if w.model.is_some_and(|(i, _)| i != w.selected) {
        let (_, e) = w.model.take().expect("checked above");
        commands.entity(e).try_despawn();
        w.reach = None;
    }
    if w.model.is_none() {
        let file = library.load(&server, entry.file);
        let Some(model) = assets.spawn(&mut commands, &file, &entry.node, LEVEL_AIRCRAFT, true)
        else {
            return;
        };
        // In the air: the gear up, the navigation lights on.
        let mut state = ModelState::default();
        if setting == Setting::Air {
            (state.0[12], state.0[13]) = (1, 1);
        }
        // Its finest detail level, however far the menu's camera is.
        commands.entity(model).insert((
            Transform::from_scale(Vec3::splat(entry.scale())),
            LodBias(1e9),
            state,
            Wearer { pick: w.livery.clone(), ..Wearer::new(&*entry.node, Who::Shown) },
        ));
        let root = commands
            .spawn((ReferenceModel, Transform::from_translation(AT), Visibility::default()))
            .add_child(model)
            .id();
        w.model = Some((w.selected, root));
        return;
    }
    let Some((_, root)) = w.model else { return };
    for e in children.iter_descendants(root) {
        if let Ok(mut worn) = wearers.get_mut(e)
            && worn.pick != w.livery
        {
            worn.pick = w.livery.clone();
        }
    }
    let Ok(global) = roots.get(root) else { return };
    // Its meshes on the preview's layer, kept there (`apply_model_state` moves a detail level's
    // meshes between the main and the tracking camera's layers), lit by day.
    let layer = RenderLayers::layer(PREVIEW_LAYER);
    for e in children.iter_descendants(root) {
        if let Ok(layers) = meshes.get(e)
            && layers != Some(&layer)
        {
            commands.entity(e).remove::<LodMesh>().insert(layer.clone());
        }
        if let Ok(m) = lit.get(e)
            && let Some(t) = twin(&m.0, &mut w.day, &mut materials, |t| t.globals = globals.clone())
        {
            commands.entity(e).insert((MeshMaterial3d(t), DayLit));
        } else if let Ok(m) = rotors.get(e)
            && let Some(t) =
                twin(&m.0, &mut w.day_rotors, &mut rotor_materials, |t| t.globals = globals.clone())
        {
            commands.entity(e).insert((MeshMaterial3d(t), DayLit));
        }
    }
    // Framed by its shown meshes' boxes, in the root's own frame.
    let to_root = global.affine().inverse();
    for e in children.iter_descendants(root) {
        let Ok((aabb, mesh, vis)) = bounds.get(e) else { continue };
        if !vis.get() {
            continue;
        }
        let (c, h) = (Vec3::from(aabb.center), Vec3::from(aabb.half_extents));
        for i in 0..8 {
            let corner =
                Vec3::new([-1.0, 1.0][i & 1], [-1.0, 1.0][i >> 1 & 1], [-1.0, 1.0][i >> 2]);
            let p = to_root.transform_point3(mesh.transform_point(c + h * corner));
            let (low, high) = w.reach.get_or_insert((p, p));
            (*low, *high) = (low.min(p), high.max(p));
        }
    }
    let Some((low, high)) = w.reach else { return };
    let radius = ((high - low).length() / 2.0).max(0.1);
    let mut centre = (low + high) / 2.0;
    if setting != Setting::Air {
        // (What is under the ground or the water is not seen.)
        centre.y = high.y.max(0.0) / 2.0;
    }
    // The patch of ground or water under it.
    if setting == Setting::Air {
        if let Some((e, ..)) = w.patch.take() {
            commands.entity(e).try_despawn();
        }
    } else {
        let colour = nearest(day, if setting == Setting::Water { WATER } else { GROUND });
        if w.patch.is_some_and(|(_, c, i)| c != colour || i != w.selected) {
            let (e, ..) = w.patch.take().expect("checked above");
            commands.entity(e).try_despawn();
        }
        let across = Vec2::new(high.x - low.x, high.z - low.z).length() / 2.0 * PATCH;
        let place = Transform::from_translation(AT + Vec3::new(centre.x, -PATCH_DROP, centre.z))
            .with_scale(Vec3::new(across, 1.0, across));
        match w.patch {
            Some((e, ..)) => {
                if let Ok(mut tf) = patches.get_mut(e) {
                    *tf = place;
                }
            }
            None => {
                let material = w
                    .patches
                    .entry(colour)
                    .or_insert_with(|| {
                        materials.add(PaletteMaterial {
                            params: PaletteParams {
                                word: 0xFF00 | colour as u32,
                                flags: FLAG_LINE,
                                ..default()
                            },
                            globals: globals.clone(),
                            ..default()
                        })
                    })
                    .clone();
                let e = commands
                    .spawn((
                        Patch,
                        DayLit,
                        place,
                        MeshMaterial3d(material),
                        bevy::mesh::MeshTag(mesh_tag(LEVEL_AIRCRAFT, 0, true)),
                        bevy::light::NotShadowCaster,
                        layer.clone(),
                    ))
                    .id();
                // (`ModelAssets` holds the meshes: added once this system is done.)
                commands.queue(move |world: &mut World| {
                    let h = world.resource_mut::<Assets<Mesh>>().add(disc());
                    if let Ok(mut e) = world.get_entity_mut(e) {
                        e.insert(Mesh3d(h));
                    }
                });
                w.patch = Some((e, colour, w.selected));
            }
        }
    }
    // The view: round the model's middle, far enough to see all of it at zoom 1.
    if w.turning {
        w.yaw = (w.yaw + TURN * time.delta_secs()) % std::f32::consts::TAU;
    }
    let (tilt_low, tilt_high) = w.tilt();
    w.pitch = w.pitch.clamp(tilt_low, tilt_high);
    let Some(Ok((mut cam, mut projection))) = w.camera.map(|c| cams.get_mut(c)) else { return };
    let distance = radius / (FOV.to_radians() / 2.0).sin() * FRAMED / w.zoom;
    let back = Vec3::new(w.pitch.cos() * w.yaw.sin(), w.pitch.sin(), w.pitch.cos() * w.yaw.cos());
    *cam =
        Transform::from_translation(AT + centre + back * distance).looking_at(AT + centre, Vec3::Y);
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = FOV.to_radians();
        (p.near, p.far) = ((distance * 0.02).max(0.05), distance + radius * 8.0 + 100.0);
    }
}

fn update_cockpit(
    mut commands: Commands,
    mut window: ResMut<ReferenceWindow>,
    mut cockpits: SceneCockpits,
    mut cams: Query<(&mut Transform, &mut Projection), With<ReferenceCamera>>,
) {
    let w = &mut *window;
    if w.cockpit.is_some_and(|(i, view, _)| (i, view) != (w.selected, w.view))
        && let Some((_, _, e)) = w.cockpit.take()
    {
        commands.entity(e).try_despawn();
    }
    if !w.open || w.view == View::External {
        return;
    }
    let Some(kind) = w.entries.get(w.selected).and_then(Entry::aircraft) else { return };
    let Some(view) = Entry::cockpit_view(kind, w.view) else { return };
    let Some(Ok((mut camera, mut projection))) = w.camera.map(|c| cams.get_mut(c)) else { return };
    if w.cockpit.is_none() && cockpits.ready(view.seat) {
        let root =
            commands.spawn((Transform::from_translation(COCKPIT_AT), Visibility::default())).id();
        if cockpits
            .spawn_on_layer(
                &mut commands,
                root,
                view.seat,
                None,
                RenderLayers::layer(PREVIEW_LAYER),
            )
            .is_some()
        {
            w.cockpit = Some((w.selected, w.view, root));
        } else {
            commands.entity(root).try_despawn();
        }
    }
    let look = w.cockpit_look;
    *camera = Transform::from_translation(COCKPIT_AT + cockpits.eye(view.seat) + view.offset)
        .with_rotation(Quat::from_euler(EulerRot::YXZ, look.x, look.y - 0.2, 0.0));
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = 2.0 * ((COCKPIT_FOV.to_radians() * 0.5).tan() / w.cockpit_zoom).atan();
        // The eye camera's near plane (`camera::spawn_rig`).
        (p.near, p.far) = (0.05, 100.0);
    }
}

/// The preview's cockpit while it shows: its entry, root, aircraft and seat.
fn shown_cockpit(w: &ReferenceWindow) -> Option<(usize, Entity, AircraftKind, Seat)> {
    let (i, view, root) = w.cockpit?;
    if !w.open || (i, view) != (w.selected, w.view) {
        return None;
    }
    let kind = w.entries.get(i).and_then(Entry::aircraft)?;
    Some((i, root, kind, Entry::cockpit_view(kind, view)?.seat))
}

/// The sonar page's colours (`asw::mad::console_colours`).
type SonarColours = std::sync::Arc<[u32; 256]>;

/// The preview cockpit's displays named after MFDs (`Screen::Left` .. `Screen::Aux`) and the
/// MFD side whose look (the F-15E's green MPDs) each takes.
const PAGE_SCREENS: [(Screen, Option<MfdSide>); 7] = [
    (Screen::Left, Some(MfdSide::Left)),
    (Screen::Right, Some(MfdSide::Right)),
    (Screen::Third, Some(MfdSide::Third)),
    (Screen::Fourth, Some(MfdSide::Fourth)),
    (Screen::Lmpd, None),
    (Screen::Rmpd, None),
    (Screen::Aux, None),
];

/// The preview cockpit's screens, drawn as the menu's scenes draw theirs: an aircraft's MFDs
/// with the scenes' made-up pages for the aircraft shown (its pick, the same each time it is
/// shown) and its HUD, in level flight; the AC-130 gunner's console at a moment of its orbit;
/// the MH-60R's sensor operator's sonar page, running. After the flight's displays
/// (`cockpit3d::displays::update_displays`, before the scenes' shots), which draw the player's
/// aircraft's pages on the first screens they find, the preview's at times.
#[allow(clippy::too_many_arguments)]
fn draw_cockpit_screens(
    window: Res<ReferenceWindow>,
    mut screens: SceneScreens,
    hud: crate::menu_scene::HudKit,
    fonts: Res<crate::font::Fonts>,
    palette: Res<crate::palette::Palette>,
    time: Res<Time<Real>>,
    mut sonar: Local<Option<(Entity, crate::asw::scene::SonarScene, SonarColours)>>,
) {
    let Some((i, root, kind, seat)) = shown_cockpit(&window) else { return };
    screens.of_preview();
    let t = time.elapsed_secs();
    match seat {
        Seat::Console(crate::cockpit3d::GUNNER_CONSOLE_MODEL) => {
            crate::menu_scene::draw_still_console(&mut screens, t);
            return;
        }
        Seat::Console(_) => {
            use crate::cockpit3d::ConsoleScreen;
            // (A new sonar for each look at the console; the palette's colours read once.)
            if sonar.as_ref().is_none_or(|(r, ..)| *r != root) {
                let page = crate::asw::scene::SonarScene::new(i as u32);
                *sonar = Some((root, page, crate::asw::mad::console_colours(&palette)));
            }
            let Some((_, page, colours)) = sonar.as_mut() else { return };
            page.step(time.delta_secs().min(0.1));
            if let Some(mut tex) = screens.canvas(Screen::Console(ConsoleScreen::Asw)) {
                page.draw(&mut tex, colours.clone());
            }
            return;
        }
        Seat::Cockpit(_) | Seat::Crew(_) => {}
    }
    let (speed, alt) = level_flight(kind);
    let flight = crate::menu_scene::Flight { heading: 0.0, speed, kind, t };
    // A different page on each display, as many as the pages go.
    let shown: Vec<_> =
        PAGE_SCREENS.into_iter().filter(|(s, _)| screens.find(*s).is_some()).collect();
    let pages = crate::menu_scene::pick_pages(kind, shown.len(), i as u32);
    for (k, (screen, side)) in shown.into_iter().enumerate() {
        let Some(mut tex) = screens.canvas(screen) else { continue };
        // Over what the flight's displays may have left on it; the F-15E's MPDs green as in
        // flight.
        use crate::strike_eagle::mpd;
        tex.mono =
            side.filter(|&s| kind == AircraftKind::F15E && mpd::mono(s)).map(|_| mpd::PHOSPHOR);
        tex.backdrop = None;
        tex.mask = None;
        crate::menu_scene::draw_page(&mut tex.canvas, &fonts, pages[k % pages.len()], &flight);
        tex.transparent = false;
        tex.dirty = true;
    }
    let mode = crate::hud::HudMode::Nav;
    hud.draw(&mut screens, kind, Quat::IDENTITY, Vec3::NEG_Z * speed, alt, mode, None, t);
}

/// The preview cockpit's flight, as its screens show it: level, at this speed (m/s) and
/// height (m).
fn level_flight(kind: AircraftKind) -> (f32, f32) {
    if kind.spec().helicopter { (60.0, 60.0) } else { (220.0, 300.0) }
}

/// The A-6's radars for the preview cockpit's horizontal display and radar indicator (the
/// menu's A-6 scene's): over the menu's theater, 13 km out from its scene's target and 450 m
/// over the ground, heading north. Their first sweep is made in its first frames, a few
/// milliseconds a frame, then they go on sweeping.
#[derive(Default)]
struct IntruderScopes {
    /// The cockpit they were made for (a new sweep for each look at it).
    root: Option<Entity>,
    search: crate::ground_radar::GroundRadar,
    terrain: crate::intruder::terrain::TerrainScan,
    computer: crate::intruder::computer::Computer,
    own: bevy::math::DVec2,
    alt: f32,
    /// Seconds of the search radar's first sweep still to make.
    owed: f32,
}

impl IntruderScopes {
    /// Sweeps on and gives what the scopes draw from, for the cockpit `root`.
    fn scene<'a>(
        &'a mut self,
        root: Entity,
        theater: Option<&crate::world::Theater>,
        scenery: Option<&crate::scenery::Scenery>,
        dt: f32,
    ) -> crate::intruder::scope::Scene<'a> {
        use crate::ground_radar::Ground;
        let ground = &crate::menu_scene::RadarGround::of(theater, scenery);
        const STEP: f32 = 1.0 / 30.0;
        const BUDGET: std::time::Duration = std::time::Duration::from_millis(4);
        if self.root != Some(root) {
            let target = crate::menu_scene::land_for(0, theater, scenery);
            let own = bevy::math::DVec2::new(target.x, -target.z - 13_000.0);
            *self = IntruderScopes {
                root: Some(root),
                own,
                alt: ground.height(own.x, own.y) + 450.0,
                computer: crate::intruder::computer::Computer { on: true, ..default() },
                owed: 2.0,
                ..default()
            };
        }
        let reach = crate::intruder::IntruderPanel::default().search_range.miles() as f64 * 1852.0;
        let began = bevy::platform::time::Instant::now();
        while self.owed > 0.0 && began.elapsed() < BUDGET {
            self.owed -= STEP;
            self.search.scan(STEP, self.own, self.alt, 0.0, reach, ground, &[]);
            self.terrain.scan(self.own, 0.0, ground);
        }
        self.search.scan(dt, self.own, self.alt, 0.0, reach, ground, &[]);
        self.terrain.scan(self.own, 0.0, ground);
        self.terrain.on = true;
        crate::intruder::scope::Scene {
            own: self.own,
            heading: 0.0,
            alt: self.alt,
            climb: 0.0,
            computer: &self.computer,
            radar: &self.search,
            scan: &self.terrain,
            keyed: None,
        }
    }
}

/// Draws on a preview cockpit's screen, over what the flight's displays may have left on it
/// (their colour ramp, phosphor, ground map, see-through mask and pod picture behind).
fn paint(
    screens: &mut SceneScreens,
    screen: Screen,
    draw: impl FnOnce(&mut crate::canvas::Canvas),
) {
    let Some(mut tex) = screens.canvas(screen) else { return };
    tex.set_ramp(None);
    tex.mono = None;
    tex.backdrop = None;
    tex.mask = None;
    draw(&mut tex.canvas);
    tex.transparent = false;
    tex.dirty = true;
}

/// The preview cockpit's other screens, drawn by the flight's own code from the menu's resting
/// state (no aircraft flying): the data entry display (the F-15E's up-front control), the RWR
/// scope with the pages' made-up threats, the attitude display level, the approach indexer on
/// speed, the terrain following radar's, the A-6's and the F-14's displays, the F-35C's
/// panoramic display; the MH-60R sensor operator's status screen.
#[allow(clippy::too_many_arguments)]
fn draw_cockpit_instruments(
    window: Res<ReferenceWindow>,
    mut screens: SceneScreens,
    panel: crate::panel::PanelParams,
    mfd: crate::mfd::MfdParams,
    pcd: Res<crate::f35::pcd::PcdState>,
    art: Res<crate::cockpit::CockpitArt>,
    fonts: Res<crate::font::Fonts>,
    time: Res<Time<Real>>,
    mut touch: Local<crate::f35::pcd::TouchMap>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    mut scopes: Local<IntruderScopes>,
) {
    let Some((_, root, kind, seat)) = shown_cockpit(&window) else { return };
    screens.of_preview();
    let t = time.elapsed_secs();
    let blink = (t * 2.0) as i32 % 2 == 0;
    match seat {
        Seat::Console(crate::cockpit3d::GUNNER_CONSOLE_MODEL) => return,
        Seat::Console(_) => {
            let info = Screen::Console(crate::cockpit3d::ConsoleScreen::Info);
            paint(&mut screens, info, draw_asw_info);
            return;
        }
        Seat::Cockpit(_) | Seat::Crew(_) => {}
    }
    let settings = Settings {
        aircraft: kind,
        gunner_cockpit: matches!(seat, Seat::Crew(_)),
        asw_console: false,
        vr: false,
        ..panel.settings.clone()
    };
    let style = settings.cockpit().0;
    let fonts = &*fonts;
    paint(&mut screens, Screen::Ded, |c| panel.draw_ded_as(c, fonts, &settings));
    let (threats, ..) = crate::mpd::threat_fixture();
    paint(&mut screens, Screen::Rwr, |c| {
        crate::rwr::draw_rwr(c, &threats, *panel.rwr_mode, blink, None);
    });
    paint(&mut screens, Screen::Adi, |c| {
        // (The Rafale's standby display is the F-35C's.)
        if kind == AircraftKind::Rafale {
            crate::f35::isfd::draw(c, &default());
        } else {
            panel.draw_adi(c, style);
        }
    });
    paint(&mut screens, Screen::Approach, |c| {
        crate::panel::approach_indexer(c, (false, true, false))
    });
    paint(&mut screens, Screen::Tfr, |c| crate::tfr::draw(c, fonts, &panel.radar));
    paint(&mut screens, Screen::Vdi, |c| panel.draw_vdi(c, fonts));
    if kind == AircraftKind::A6 {
        let dt = time.delta_secs().min(0.1);
        let scene = scopes.scene(root, theater.as_deref(), scenery.as_deref(), dt);
        let a6 = crate::intruder::IntruderPanel::default();
        use crate::intruder::scope;
        paint(&mut screens, Screen::Phd, |c| scope::draw_phd(c, fonts, &a6, &scene));
        paint(&mut screens, Screen::Dvri, |c| scope::draw_dvri(c, fonts, &a6, &scene));
    }
    paint(&mut screens, Screen::Sensor, |c| panel.draw_sensor(c, fonts));
    if kind == AircraftKind::F14 {
        use crate::tomcat::displays as f14;
        // The VDI repeats the HUD's symbols.
        let (speed, alt) = level_flight(kind);
        let mode = crate::hud::HudMode::Nav;
        let vel = Vec3::NEG_Z * speed;
        let hud =
            crate::menu_scene::hud_frame(&settings, kind, Quat::IDENTITY, vel, alt, mode, None, t);
        let inputs = f14::Inputs {
            hud: Some(&hud),
            fonts,
            panel: &panel.tomcat,
            scene: &panel.tomcat_scene,
            radar: &panel.awg9,
            controls: &panel.awg9_controls,
            emitters: &threats,
            t,
        };
        paint(&mut screens, Screen::F14Vdi, |c| f14::draw_vdi(c, &inputs));
        paint(&mut screens, Screen::F14Hsd, |c| f14::draw_hsd(c, &inputs));
        paint(&mut screens, Screen::Ddd, |c| f14::draw_ddd(c, &inputs));
        paint(&mut screens, Screen::Tid, |c| f14::draw_tid(c, &inputs));
        paint(&mut screens, Screen::Ecmd, |c| f14::draw_ecmd(c, &inputs));
    }
    paint(&mut screens, Screen::Pcd, |c| {
        let bar = crate::f35::pcd::Bar::default();
        crate::f35::pcd::draw(c, &mfd, &pcd, &bar, &art, fonts, &mut touch, t);
    });
}

/// The MH-60R sensor operator's status screen (as `asw::draw_info`'s) on a quiet dip.
fn draw_asw_info(cv: &mut crate::canvas::Canvas) {
    use crate::font::{Align, stroke_text_at};
    use crate::station::scope::{BLACK, CYAN, GREEN, YELLOW};
    cv.reset_clip();
    cv.clear(BLACK);
    let (w, h) = (cv.w as i32, cv.h as i32);
    cv.rect(1, 1, w - 2, h - 2, CYAN);
    let lines = [
        ("MH-60R SENSOR OPERATOR", YELLOW),
        ("PILOT AI (IN DIP HOVER)", GREEN),
        ("DIP    120 M  PASSIVE", GREEN),
        ("BUOYS  4/4 IN THE WATER", GREEN),
        ("MAD    ON", GREEN),
        ("TORPEDOES  2", GREEN),
    ];
    for (row, (s, col)) in lines.into_iter().enumerate() {
        let y = 16.0 + row as f32 * 19.0;
        stroke_text_at(cv, 10.0, y, s, 8.0, 1.2, col, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every type and both sides have units, no unit is listed twice, and the list is in the
    /// filter buttons' order.
    #[test]
    fn the_catalogue_covers_every_type_and_side() {
        let list = catalogue();
        for c in Category::ALL {
            assert!(list.iter().any(|e| e.category == c), "{c:?}");
        }
        for s in [Side::Blue, Side::Red] {
            assert!(list.iter().any(|e| e.side == s), "{s:?}");
        }
        for (i, a) in list.iter().enumerate() {
            let twice =
                list[..i].iter().any(|b| (b.name, b.side, &b.node) == (a.name, a.side, &a.node));
            assert!(!twice, "{a:?}");
        }
        let types: Vec<_> = list.iter().map(|e| e.category).collect();
        let mut sorted = types.clone();
        sorted.sort_by_key(|c| Category::ALL.iter().position(|x| x == c));
        assert_eq!(types, sorted);
        // Every flyable aircraft is in it (the Retro F-117 as the F-117A).
        for kind in crate::aircraft::AircraftKind::ALL
            .into_iter()
            .filter(|&k| k != crate::aircraft::AircraftKind::F117Retro)
        {
            assert!(list.iter().any(|e| e.name == UnitName::Plain(kind.name())), "{kind:?}");
        }
    }

    #[test]
    fn cockpit_views_follow_the_modelled_seats() {
        use AircraftKind::*;

        assert!(matches!(Entry::cockpit_view(F16, View::Front).unwrap().seat, Seat::Cockpit(F16)));
        assert!(Entry::cockpit_view(F16, View::Back).is_none());
        assert!(Entry::cockpit_view(F16, View::Side).is_none());

        for kind in [F14, F15E, AH64] {
            assert_eq!(Entry::cockpit_view(kind, View::Back).unwrap().seat, Seat::Crew(kind));
            assert!(Entry::cockpit_view(kind, View::Side).is_none());
        }
        for kind in [A6, F111, OH58] {
            assert_eq!(Entry::cockpit_view(kind, View::Side).unwrap().seat, Seat::Crew(kind));
            assert!(Entry::cockpit_view(kind, View::Back).is_none());
        }
        let side = Entry::cockpit_view(CH47, View::Side).unwrap();
        assert_eq!(side.seat, Seat::Cockpit(CH47));
        assert_eq!(CH47.spec().eye.x + side.offset.x, -CH47.spec().eye.x);
        assert!(matches!(
            Entry::cockpit_view(MH60R, View::Back).unwrap().seat,
            Seat::Console("cockpit_asw")
        ));

        let list = catalogue();
        assert!(
            list.iter().filter(|e| e.node == F4E.spec().model).all(|e| e.aircraft() == Some(F4E))
        );
        assert!(
            list.iter().filter(|e| e.category == Category::Vehicle).all(|e| e.aircraft().is_none())
        );
    }

    #[test]
    fn switching_views_keeps_the_exterior_zoom_and_changing_units_resets_the_view() {
        let mut w = ReferenceWindow::from_args();
        w.zoom = 2.0;
        w.select_view(View::Front);
        w.zoom_by(1.3);
        assert_eq!(w.cockpit_zoom, 1.3);
        w.select_view(View::External);
        assert_eq!(w.zoom, 2.0);
        w.select_view(View::Front);
        w.select((w.selected + 1) % w.entries.len());
        assert_eq!(w.view, View::External);
        assert_eq!(w.zoom, 1.0);
        assert_eq!(w.cockpit_zoom, 1.0);
    }

    /// The patches take the palette's nearest colour.
    #[test]
    fn nearest_colour() {
        let mut p = VgaPalette { colors: vec![[0, 0, 0]; 256] };
        p.colors[7] = [6, 21, 33];
        p.colors[9] = [23, 25, 14];
        // (A grey as bright is further than either.)
        p.colors[11] = [20, 20, 20];
        assert_eq!(nearest(&p, WATER), 7);
        assert_eq!(nearest(&p, GROUND), 9);
    }

    /// A filter that hides the chosen unit moves the choice to the first one listed.
    #[test]
    fn a_filter_keeps_the_choice_listed() {
        let mut w = ReferenceWindow::from_args();
        w.category = Some(Category::Ship);
        w.refilter();
        assert_eq!(w.entries[w.selected].category, Category::Ship);
        let chosen = w.selected;
        w.side = Some(w.entries[chosen].side);
        w.refilter();
        assert_eq!(w.selected, chosen);
    }
}
