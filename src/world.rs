//! The theater world: coordinate systems, floating origin and tile-object streaming.
//!
//! Sim coordinates:
//! - world units (wu): x east, y north, 0..2^20; altitude in the same unit. 1 wu = 0.488 m
//!   (the 2^20 wu theater is 512 "km" on the HUD).
//! - map units = wu >> 5, map y grows southward: wy = (0x8000 - map_y) << 5.
//!
//! Bevy: metres, X = east, Y = up, Z = -north. Positions are kept in f64 (`WorldPos`) and
//! rendered relative to a floating origin near the camera to avoid f32 jitter.
//!
//! The ground is made of theater models placed per tile (tile grid + per-tile object lists). Each detail
//! level (LOD 1..4) shows the cells around the camera; finer levels draw over coarser ones.

use std::collections::{HashMap, HashSet};

use bevy::gltf::Gltf;
use bevy::math::DVec3;
use bevy::prelude::*;
use serde::Deserialize;
use stealth_formats::terrain::{Grid, LEVEL_UNIT, TileSets};
use stealth_formats::wld::World;

use crate::models::{ModelAssets, ModelLibrary};
use crate::settings::{AppState, MissionSetup, SetupSet};

fn load_theater(
    mut commands: Commands,
    setup: Res<MissionSetup>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut streamed: ResMut<StreamedCells>,
    mut overrides: ResMut<TileOverrides>,
) {
    let mission = mission.as_deref().map(|m| &m.0);
    insert_theater(&mut commands, &setup.theater, mission, &mut streamed, &mut overrides);
}

/// Loads a theater for drawing (a mission's special target models in it).
pub(crate) fn insert_theater(
    commands: &mut Commands,
    id: &str,
    mission: Option<&stealth_mission::Mission>,
    streamed: &mut StreamedCells,
    overrides: &mut TileOverrides,
) {
    let mut theater = Theater::load(id);
    if let Some(m) = mission.filter(|m| m.custom.is_some()) {
        theater.take_bases(m);
    }
    streamed.cells.clear();
    *overrides = TileOverrides::default();
    let handles = ShapeHandles::new(&theater, mission, true);
    commands.insert_resource(handles);
    commands.insert_resource(Ships(theater.ships()));
    commands.insert_resource(theater);
}

impl Theater {
    /// The bases as custom mission `m` has them, for the flight model's runways (it takes off
    /// from and lands on friendly and neutral ones, `flight::landing_corridor`): the sides its
    /// author gave them, and the placed forward arming and refuelling points.
    pub(crate) fn take_bases(&mut self, m: &stealth_mission::Mission) {
        use stealth_mission::world::flags as F;
        const SIDE: i16 = F::FRIENDLY | F::NEUTRAL;
        const BASE: i16 = F::AIRFIELD | F::CARRIER | F::FARP;
        for (o, theirs) in self.world.objects.iter_mut().zip(&m.world.objects) {
            if o.target_flags & BASE != 0 && (o.x, o.y) == (theirs.x, theirs.y) {
                o.target_flags = o.target_flags & !SIDE | theirs.flags & SIDE;
            }
        }
        for o in m.world.objects.iter().skip(m.world.objects.len() - m.world.placed as usize) {
            if o.flags & F::FARP == 0 {
                continue;
            }
            self.world.names.push(m.world.name(o.name as i32).to_string());
            self.world.objects.push(stealth_formats::wld::WorldObject {
                name: (self.world.names.len() - 1) as u16,
                x: o.x,
                y: o.y,
                unit_type: 0,
                target_flags: o.flags,
                occupant_type: 0,
                patrol_count: 0,
                object_idx: o.object_idx,
            });
        }
    }
}

/// Models of special_targets.glb with a twin in the desert theaters' sand paint: the training
/// camp (tools/models/special_targets.py) and the ballistic missile launcher (ss_missile.py).
const SAND_TWINS: [(u8, u16); 2] = [(11, 12), (35, 36)];

/// The special_targets.glb model drawn for a mission target's `special_model` in a theater
/// drawn from `library`.
fn special_model(special: u8, library: &str) -> u16 {
    // Libya's oil rigs stand in the desert: a drilling site, not a platform.
    if special == 8 && library == "libya" {
        return 14;
    }
    let desert = crate::sam_models::desert(library);
    let twin = SAND_TWINS.iter().find(|t| desert && t.0 == special);
    twin.map_or(special as u16, |t| t.1)
}

/// The clearing round a mission target drawn as a special model on land (metres): the yard of
/// the model, level and without the scenery's houses and trees. None for the ships.
fn special_clearing(special: u8) -> Option<f64> {
    match special {
        2 => Some(115.0),
        4 => Some(52.0),
        5 | 6 | 35 => Some(35.0),
        8 => Some(52.0),
        9 => Some(122.0),
        11 => Some(95.0),
        _ => None,
    }
}

/// The clearings round a mission's special targets: map point and radius (metres).
pub fn special_clearings(m: &stealth_mission::Mission) -> impl Iterator<Item = (i32, i32, f64)> {
    [&m.primary, &m.secondary]
        .into_iter()
        .filter_map(|t| Some((t.position.x, t.position.y, special_clearing(t.special_model?)?)))
}

/// Model file and index for each tile shape (the shape handle table): theater models, then the
/// mission's special target models (special_targets.glb) appended after them, plus Desert Storm's two
/// fixed PHOTO substitutions. A theater model that refers to another file's (`models::model_ref`:
/// the carriers) is that model once followed (`follow`).
#[derive(Resource, Clone, Default)]
pub struct ShapeHandles {
    pub models: Vec<(String, u16)>,
    followed: bool,
    /// Tile objects drawn with another model than their shape's (SAM sites drawn as the system
    /// their radar type is: `sam_models`; the mission's special targets): (lod, col, row, index)
    /// -> index into `models`.
    swaps: HashMap<(usize, i32, i32, u16), usize>,
    /// The special targets among them: destroyed, each shows its own model's wreck, not the
    /// theater's rubble.
    specials: Vec<(usize, i32, i32, u16)>,
}

impl ShapeHandles {
    /// The theater's own shapes, without a mission's substitutions (the map pictures), followed
    /// to the models they refer to (the files loaded: `ModelLibrary::load_with_refs`).
    pub fn for_map(
        theater: &Theater,
        assets: &ModelAssets,
        files: &HashMap<String, Handle<Gltf>>,
    ) -> Self {
        let mut handles = Self::new(theater, None, false);
        handles.follow(&theater.id, assets, files);
        handles
    }

    /// The theater's models that refer to another file's model are drawn by that one: true once
    /// done (the theater's file loaded).
    pub fn follow(
        &mut self,
        id: &str,
        assets: &ModelAssets,
        files: &HashMap<String, Handle<Gltf>>,
    ) -> bool {
        if self.followed {
            return true;
        }
        let Some(g) = files.get(id).and_then(|h| assets.gltfs.get(h)) else { return false };
        for m in self.models.iter_mut().filter(|m| m.0 == id) {
            let name = format!("{id}_{:03}", m.1);
            let node = g.named_nodes.get(name.as_str()).and_then(|n| assets.nodes.get(n));
            if let Some(r) = node.and_then(crate::models::model_ref) {
                *m = r;
            }
        }
        self.followed = true;
        true
    }

    /// Whether the models referred to are followed (`follow`).
    pub fn followed(&self) -> bool {
        self.followed
    }

    fn new(theater: &Theater, mission: Option<&stealth_mission::Mission>, sam_sites: bool) -> Self {
        let count = theater.model_count();
        let mut models: Vec<(String, u16)> =
            (0..count as u16).map(|i| (theater.id.clone(), i)).collect();
        if theater.index == 6 {
            // Desert Storm draws shapes 0x59 and 5 with PHOTO models 13 and 10.
            for (shape, photo) in [(0x59usize, 13u16), (5, 10)] {
                if shape < models.len() {
                    models[shape] = ("special_targets".into(), photo);
                }
            }
        }
        let mut specials = vec![];
        if let Some(m) = mission {
            let library = crate::models::library_of(&theater.id);
            for t in [&m.primary, &m.secondary] {
                let Some(special) = t.special_model.filter(|&s| s > 0) else { continue };
                // A SAM launcher keeps its site's own model (its system's, below).
                if crate::sam_models::is_tile(library, t.shape) {
                    continue;
                }
                let special = special_model(special, library);
                let shape = models.len();
                models.push(("special_targets".into(), special));
                // The target's tile object is replaced by the special model.
                if let Some((lod, col, row, idx)) =
                    theater.find_tile_object(t.position.x, t.position.y)
                {
                    specials.push(((lod, col, row, idx), shape));
                }
            }
        }
        // The SAM sites by the mission's radar types (an era's), else the theater's.
        let mut swaps = HashMap::new();
        if sam_sites {
            let library = crate::models::library_of(&theater.id);
            let objects: Vec<(i32, i32, i16)> = match mission {
                Some(m) => m.world.objects.iter().map(|o| (o.x, o.y, o.unit_type)).collect(),
                None => theater.world.objects.iter().map(|o| (o.x, o.y, o.unit_type)).collect(),
            };
            for (key, n) in crate::sam_models::swaps(theater, library, objects.into_iter()) {
                let model = (crate::sam_models::FILE.to_string(), n);
                let shape = match models.iter().position(|m| *m == model) {
                    Some(k) => k,
                    None => {
                        models.push(model);
                        models.len() - 1
                    }
                };
                swaps.insert(key, shape);
            }
        }
        // A carrier's escorts as Arleigh Burkes in the eras that have them.
        {
            let library = crate::models::library_of(&theater.id);
            let era = mission.map_or(stealth_formats::Era::Native, |m| m.settings.era);
            let objects: Vec<(i32, i32, i16, i16)> = match mission {
                Some(m) => m
                    .world
                    .objects
                    .iter()
                    .map(|o| (o.x as i32, o.y as i32, o.unit_type, o.flags))
                    .collect(),
                None => theater
                    .world
                    .objects
                    .iter()
                    .map(|o| (o.x as i32, o.y as i32, o.unit_type, o.target_flags))
                    .collect(),
            };
            for (key, n) in crate::ship_models::swaps(theater, library, era, &objects) {
                let model = (crate::ship_models::FILE.to_string(), n);
                let shape = match models.iter().position(|m| *m == model) {
                    Some(k) => k,
                    None => {
                        models.push(model);
                        models.len() - 1
                    }
                };
                swaps.insert(key, shape);
            }
        }
        swaps.extend(specials.iter().copied());
        let specials = specials.into_iter().map(|s| s.0).collect();
        Self { models, followed: false, swaps, specials }
    }

    /// The shape drawn for tile object `key` of shape `shape` (its own, or a SAM site's
    /// system's model, or a special target's).
    fn drawn(&self, key: (usize, i32, i32, u16), shape: u8) -> usize {
        self.swaps.get(&key).copied().unwrap_or(shape as usize)
    }

    /// Model files besides the theater's it draws from (the SAM systems' models, the
    /// escorts'): those of the models swapped in.
    fn extra_files(&self) -> impl Iterator<Item = &str> {
        [crate::sam_models::FILE, crate::ship_models::FILE]
            .into_iter()
            .filter(|f| self.swaps.values().any(|&shape| self.models[shape].0 == *f))
    }

    pub fn model(&self, shape: usize) -> Option<(&str, String)> {
        let (file, idx) = self.models.get(shape)?;
        Some((file.as_str(), format!("{file}_{idx:03}")))
    }
}

pub(crate) fn unload_theater(mut commands: Commands, mut streamed: ResMut<StreamedCells>) {
    streamed.despawn_all(&mut commands);
    commands.remove_resource::<Theater>();
}

impl StreamedCells {
    /// Every streamed cell's objects go.
    pub(crate) fn despawn_all(&mut self, commands: &mut Commands) {
        for (_, (_, entities)) in self.cells.drain() {
            for e in entities {
                commands.entity(e).try_despawn();
            }
        }
    }
}

/// A ship among the theater's tile objects.
#[derive(Debug, Clone, Copy)]
pub struct ShipSite {
    /// (LOD level, cell column, cell row, index in the cell's list), as `TileOverrides`.
    pub key: (usize, i32, i32, u16),
    pub shape: u8,
    /// World units east, north.
    pub east: f64,
    pub north: f64,
}

impl ShipSite {
    /// Map units (y south).
    pub fn map_xy(&self) -> (i32, i32) {
        ((self.east / 32.0).round() as i32, 0x8000 - (self.north / 32.0).round() as i32)
    }
}

/// The theater's ships (tile objects), for the displays.
#[derive(Resource, Default)]
pub struct Ships(pub Vec<ShipSite>);

/// Tile objects whose shape was changed by the combat simulation (destroyed buildings, rubble),
/// keyed by (LOD level, cell column, cell row, index in the cell's object list). The value is
/// the shape to draw: the tile's own shape | 0x100 = its wreck state, else a rubble shape.
/// Applied when a cell is streamed in; changed cells are re-streamed.
#[derive(Resource, Default)]
pub struct TileOverrides {
    pub shapes: HashMap<(usize, i32, i32, u16), i32>,
    dirty: Vec<(usize, i32, i32)>,
}

impl TileOverrides {
    pub fn set(&mut self, lod: usize, col: i32, row: i32, index: u16, shape: i32) {
        if self.shapes.insert((lod, col, row, index), shape) != Some(shape) {
            self.dirty.push((lod, col, row));
        }
    }

    /// The tile object is drawn as built again (a campaign repair).
    pub fn clear(&mut self, lod: usize, col: i32, row: i32, index: u16) {
        if self.shapes.remove(&(lod, col, row, index)).is_some() {
            self.dirty.push((lod, col, row));
        }
    }
}

/// Metres per world unit.
pub const WU: f64 = 512_000.0 / 1_048_576.0;

/// Longitude and latitude of a theater's south-west corner, the map laid on the globe at game
/// scale around one real airbase (Tacview, the sun and the moon). The classic maps squeeze the
/// real distances, so places away from that airbase land only roughly where they really are; the
/// larger theaters are at true scale, their corner the region's (`tools/theater/regions`).
pub fn geo_origin(id: &str) -> (f64, f64) {
    match id {
        // Mittenwalde.
        "central_europe" => (10.84, 50.34),
        // Havana.
        "cuba" => (-83.91, 19.15),
        // Pyongyang.
        "korea" => (125.04, 38.26),
        // Baghdad.
        "desert_storm" => (42.85, 30.05),
        // Tripoli.
        "libya" => (12.49, 30.24),
        // Homs.
        "middle_east" => (35.09, 32.62),
        // Monchegorsk.
        "north_cape" => (25.51, 66.10),
        // Bushehr.
        "persian_gulf" => (48.67, 26.48),
        "ukraine" => (31.0, 44.1),
        "gulf_of_finland" => (19.0, 55.1),
        "suwalki" => (15.6, 49.8),
        // Gia Lam (Hanoi).
        "vietnam" => (101.84, 17.04),
        _ => (10.0, 45.0),
    }
}
/// Raised tile objects up to this size (metres) stand on the rolling hills; bigger ones
/// (mountains) on the flat world under them.
const HILLS_RIGID_MAX_M: f32 = 1500.0;
/// Cells streamed around the camera per LOD (index = LOD), as a radius in cells.
const CELL_RADIUS: [i32; 5] = [0, 2, 2, 1, 2];
/// Ships (on the open sea, seen from far away) are streamed out to about this range (metres)
/// from the finer levels' cells, which otherwise end a few kilometres out.
const SHIP_RANGE_M: f64 = 25_000.0;
/// Tile objects made a frame for the place ahead (`StreamSites::ahead`), and unmade of those
/// left behind (the cell that passes it is finished).
const AHEAD_OBJECTS: usize = 6;
/// Ships' detail levels are drawn this many times further than other models'.
const SHIP_LOD_BIAS: f32 = 4.0;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FloatingOrigin>()
            .init_resource::<StreamedCells>()
            .init_resource::<StreamSites>()
            .init_resource::<TileOverrides>()
            .add_systems(First, follow_terrain_rule)
            .add_systems(OnEnter(AppState::Flight), load_theater.in_set(SetupSet::World))
            .add_systems(OnExit(AppState::Flight), unload_theater)
            .add_systems(Update, stream_tiles.run_if(resource_exists::<Theater>))
            .add_systems(
                PostUpdate,
                (recenter_origin, apply_world_positions)
                    .chain()
                    .before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

/// The theaters are loaded with the hills of the terrain rule in force: the campaign's (a coop
/// server's), else the player's (`stealth_host::theater::set_classic_terrain`).
fn follow_terrain_rule(
    settings: Res<crate::settings::Settings>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
) {
    let classic = match campaign {
        Some(c) => c.rules.classic_terrain,
        None => !settings.realistic_terrain,
    };
    if classic != stealth_host::theater::classic_terrain() {
        stealth_host::theater::set_classic_terrain(classic);
    }
}

/// Converts a world position (wu east, wu north, wu altitude) to Bevy metres.
pub fn wu_to_bevy(east: f64, north: f64, alt: f64) -> DVec3 {
    DVec3::new(east * WU, alt * WU, -north * WU)
}

/// Bevy metres -> world units (east, north, alt).
pub fn bevy_to_wu(p: DVec3) -> (f64, f64, f64) {
    (p.x / WU, -p.z / WU, p.y / WU)
}

/// Map units (theater data) -> world units (east, north).
pub fn map_to_wu(x: i32, y: i32) -> (f64, f64) {
    ((x as f64) * 32.0, (0x8000 as f64 - y as f64) * 32.0)
}

/// Absolute position in Bevy metres (f64). Transform.translation is derived from it.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct WorldPos(pub DVec3);

/// Entity whose position decides the floating origin and tile streaming (the viewpoint).
#[derive(Component)]
pub struct WorldAnchor;

#[derive(Resource, Default)]
pub struct FloatingOrigin {
    pub origin: DVec3,
}

// Keep even the cockpit's millimetre details precise in the f32 transform hierarchy. All
// three axes matter: leaving the origin at sea level made the panel jitter during a climb.
const ORIGIN_REACH: f64 = 256.0;

/// Loaded theater data (assets/theaters/<id>.ron).
#[derive(Resource, Deserialize)]
pub struct Theater {
    pub id: String,
    #[allow(dead_code)] // part of the asset format
    pub index: usize,
    pub grid: Grid,
    pub tiles: TileSets,
    pub world: World,
    pub model_count: usize,
    /// Model attribute bytes (`attr`) by shape, for the simulation's wreck test. Only the
    /// remake's theaters carry them (the others' are in the exported sim data).
    #[serde(default)]
    pub model_attr: Vec<u8>,
    /// Remake theaters: the front line, where the fighting goes on: points (metres east,
    /// north) with the intensity of the fighting on the stretch after them (0..1).
    #[serde(default)]
    pub front: Vec<(f64, f64, f64)>,
    /// Remake theaters: the real towns for the scenery layout.
    #[serde(default)]
    pub towns: Vec<TownSite>,
    /// Remake theaters with supply roads: the roads (drawn as highways, trucks on them).
    #[serde(default)]
    pub roads: stealth_mission::roads::RoadNet,
    /// The rolling hills (`assets/theaters/<id>.hills`, read beside the theater).
    #[serde(skip)]
    pub hills: stealth_sim::hills::Hills,
    /// The carriers' decks (`sea::Deck::find`).
    #[serde(skip)]
    pub decks: Vec<crate::sea::Deck>,
}

/// A town of a remake theater: centre (metres east, north), radius (metres), size class
/// (0 village, 1 town, 2 city), and whether it lies in ruins (on or behind the front line).
#[derive(Deserialize, Clone, Debug)]
pub struct TownSite {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub kind: u8,
    #[serde(default)]
    pub ruined: f64,
}

/// The size of the theater last loaded ([`Theater::load`]): the one being flown, planned or
/// shown, for everything that lays things out over the whole theater.
static SPAN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

thread_local! {
    /// The size for the work on this thread ([`with_span`]; 0: the loaded theater's).
    static SPAN_HERE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub fn span() -> stealth_formats::Span {
    let here = SPAN_HERE.get();
    stealth_formats::Span(if here != 0 {
        here
    } else {
        SPAN.load(std::sync::atomic::Ordering::Relaxed)
    })
}

/// Runs `f` with [`span`] as a given theater's on this thread: work made ahead for a theater
/// that is not (or no longer) the loaded one, on another thread.
pub fn with_span<R>(span: stealth_formats::Span, f: impl FnOnce() -> R) -> R {
    let old = SPAN_HERE.replace(span.0.max(1));
    let r = f();
    SPAN_HERE.set(old);
    r
}

/// That theater's side in metres.
pub fn theater_m() -> f64 {
    span().side_m()
}

impl Theater {
    /// The theater flown or shown in 3D from now on: [`span`] is its size.
    pub fn load(id: &str) -> Theater {
        let t = Theater::read(id);
        SPAN.store(t.grid.span.0.max(1), std::sync::atomic::Ordering::Relaxed);
        t
    }

    /// A theater read beside the one flown or shown (a map picture, a layout made ahead):
    /// [`span`] stays the other's, work on this one goes in [`with_span`].
    pub fn read(id: &str) -> Theater {
        let mut t: Theater = crate::asset_path::load_ron(&format!("theaters/{id}.ron"));
        t.hills = stealth_host::theater::hills(id);
        t.decks = crate::sea::Deck::find(&t);
        t
    }

    /// The ground's height (world units) at a waypoint (wu east, north) for an aircraft whose
    /// ground is at `ground_wu` (`over_deck`: a carrier's deck): the hills there, or the deck.
    pub fn ground_wu(&self, east: f64, north: f64, ground_wu: f32, over_deck: bool) -> f64 {
        if over_deck {
            return ground_wu as f64;
        }
        self.hills.ground_m(east * WU, north * WU) as f64 / WU
    }

    /// Tile data for the simulation (`findNearestTile`), for theaters not in the exported sim data.
    pub fn sim_tiles(&self) -> stealth_sim::TheaterTiles {
        let level = |l: usize| -> Vec<Vec<(i16, i16, u8)>> {
            self.tiles
                .tiles
                .get(l)
                .map(|v| {
                    v.iter().map(|t| t.iter().map(|o| (o.x, o.y, o.shape)).collect()).collect()
                })
                .unwrap_or_default()
        };
        stealth_sim::TheaterTiles {
            grid: self.grid.clone(),
            objects: [level(1), level(2)],
            model_attr: self.model_attr.clone(),
            towns: self
                .towns
                .iter()
                .map(|t| stealth_sim::Town::from_metres(t.x, t.y, t.r))
                .collect(),
            roads: self.roads.clone(),
            relief: stealth_host::theater::relief(&self.id),
            hills: self.hills.clone(),
            helipads: stealth_host::theater::helipads(&self.id),
            runways: stealth_host::theater::runways(&self.id),
            parking: stealth_host::theater::parking(&self.id),
        }
    }

    /// The ships among the tile objects of the finer levels (where the theaters place them).
    pub fn ships(&self) -> Vec<ShipSite> {
        let mut out = Vec::new();
        for lod in 1..=2usize {
            let unit = LEVEL_UNIT[lod];
            for row in 0..self.grid.dim(lod) {
                for col in 0..self.grid.dim(lod) {
                    let t = self.grid.tile(lod, col, row) as usize;
                    let Some(objs) = self.tiles.tiles.get(lod).and_then(|l| l.get(t)) else {
                        continue;
                    };
                    for (k, o) in
                        objs.iter().enumerate().filter(|(_, o)| self.is_ship_shape(o.shape))
                    {
                        let centre = |c: i32| (c as f64 * 4096.0 + 2048.0) * unit;
                        out.push(ShipSite {
                            key: (lod, col, row, k as u16),
                            shape: o.shape,
                            east: centre(col) + o.x as f64 * unit,
                            north: centre(row) + o.y as f64 * unit,
                        });
                    }
                }
            }
        }
        out
    }

    /// A ship's model (the world's object category 12 or 13, as the simulation's ship test).
    pub fn is_ship_shape(&self, shape: u8) -> bool {
        self.world
            .shape_class
            .get((shape & 0x7F) as usize)
            .is_some_and(|&b| matches!(b & 0xF, 12 | 13))
    }

    /// Number of theater models (shapes beyond this index are appended specials).
    pub fn model_count(&self) -> usize {
        self.model_count
    }

    /// The tile object (LOD 1..3) exactly at a map position, as the mission generator places
    /// targets on tile objects: (lod, col, row, index in the cell's list).
    pub fn find_tile_object(&self, mx: i32, my: i32) -> Option<(usize, i32, i32, u16)> {
        for lod in 1..=3usize {
            let unit = LEVEL_UNIT[lod] as i64;
            for row in 0..self.grid.dim(lod) {
                for col in 0..self.grid.dim(lod) {
                    let t = self.grid.tile(lod, col, row) as usize;
                    let Some(objs) = self.tiles.tiles.get(lod).and_then(|l| l.get(t)) else {
                        continue;
                    };
                    for (k, o) in objs.iter().enumerate() {
                        let east = (col as i64 * 4096 + 2048 + o.x as i64) * unit;
                        let north = (row as i64 * 4096 + 2048 + o.y as i64) * unit;
                        if (east >> 5) as i32 == mx && 0x8000 - (north >> 5) as i32 == my {
                            return Some((lod, col, row, k as u16));
                        }
                    }
                }
            }
        }
        None
    }

    /// The LOD1 tile object of model `shape` nearest a point (world units east, north): its
    /// position in world units.
    pub fn nearest_tile_object(&self, shape: u8, east: f64, north: f64) -> Option<(f64, f64)> {
        let lod = 1usize;
        let unit = LEVEL_UNIT[lod];
        let mut best: Option<(f64, (f64, f64))> = None;
        for row in 0..self.grid.dim(lod) {
            for col in 0..self.grid.dim(lod) {
                let t = self.grid.tile(lod, col, row) as usize;
                let Some(objs) = self.tiles.tiles.get(lod).and_then(|l| l.get(t)) else {
                    continue;
                };
                for o in objs.iter().filter(|o| o.shape == shape) {
                    let p = (
                        (col as f64 * 4096.0 + 2048.0 + o.x as f64) * unit,
                        (row as f64 * 4096.0 + 2048.0 + o.y as f64) * unit,
                    );
                    let d = (p.0 - east).hypot(p.1 - north);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, p));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Position of a named world object in Bevy metres (ground level).
    pub fn object_position(&self, name: &str) -> Option<DVec3> {
        let o = self
            .world
            .objects
            .iter()
            .find(|o| self.world.name(o.name).eq_ignore_ascii_case(name))?;
        let (e, n) = map_to_wu(o.x, o.y);
        Some(wu_to_bevy(e, n, 0.0))
    }
}

#[derive(Resource, Default)]
pub(crate) struct StreamedCells {
    /// (lod, col, row) -> (only the ships spawned, the entities).
    cells: HashMap<(usize, i32, i32), (bool, Vec<Entity>)>,
    pending: bool,
}

fn recenter_origin(
    mut origin: ResMut<FloatingOrigin>,
    anchor: Query<&WorldPos, With<WorldAnchor>>,
    sites: Res<StreamSites>,
) {
    let Ok(p) = anchor.single() else { return };
    let p = sites.eye(p.0);
    if p.distance_squared(origin.origin) > ORIGIN_REACH * ORIGIN_REACH {
        origin.origin = p.round();
    }
}

pub(crate) fn apply_world_positions(
    origin: Res<FloatingOrigin>,
    mut q: Query<(Ref<WorldPos>, &mut Transform)>,
) {
    let all = origin.is_changed();
    for (p, mut tf) in &mut q {
        if all || p.is_changed() {
            tf.translation = (p.0 - origin.origin).as_vec3();
        }
    }
}

/// Places streamed like the anchor while something looks at them from afar (the recon photos
/// of the targets): their own cells of each level, without the ships' range.
#[derive(Resource, Default)]
pub struct StreamSites {
    pub points: Vec<DVec3>,
    /// A unit watched from close by (the campaign's unit view), streamed while watched.
    pub follow: Option<DVec3>,
    /// The ground point the tracking camera (targeting pod) looks at and the ground round it
    /// its picture shows, streamed while it does (`trackcam::stream_footprint`).
    pub pod: Vec<DVec3>,
    /// The free view's camera (`camera::FreeView`) while it is out: the world streams round it
    /// as round the anchor, and round the anchor as round a site.
    pub view: Option<DVec3>,
    /// The middle of the patch the radar's SAR picture is of (`ground_radar`), while it is.
    pub sar: Option<DVec3>,
    /// Where the view will be next (the menu's next scene, `menu_scene::director`): the world
    /// there is made ahead as round the viewpoint, a little a frame, and what the view left
    /// goes a little a frame too.
    pub ahead: Option<DVec3>,
    /// The tile objects around `points` are spawned.
    pub streamed: bool,
}

impl StreamSites {
    /// The viewpoint the world streams round: the free view's camera, else the anchor.
    pub fn eye(&self, anchor: DVec3) -> DVec3 {
        self.view.unwrap_or(anchor)
    }

    /// The places streamed besides the viewpoint (the anchor among them while the free view
    /// is out).
    pub fn others(&self, anchor: DVec3) -> impl Iterator<Item = DVec3> + '_ {
        let points =
            self.points.iter().chain(&self.follow).chain(&self.pod).chain(&self.sar).copied();
        points.chain(self.view.map(|_| anchor))
    }
}

/// Spawns/despawns tile objects around the anchor and the stream sites, per LOD level.
#[allow(clippy::too_many_arguments)]
fn stream_tiles(
    mut commands: Commands,
    theater: Res<Theater>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    anchor: Query<&WorldPos, With<WorldAnchor>>,
    mut streamed: ResMut<StreamedCells>,
    mut overrides: ResMut<TileOverrides>,
    mut handles: ResMut<ShapeHandles>,
    mut sites: ResMut<StreamSites>,
    mut raised: Local<HashMap<String, Option<f32>>>,
) {
    let Ok(anchor) = anchor.single() else { return };
    let photo = library.load(&server, "special_targets");
    let extra: Vec<String> = handles.extra_files().map(String::from).collect();
    let extra_ready = extra.iter().all(|f| assets.gltfs.get(&library.load(&server, f)).is_some());
    if assets.gltfs.get(&photo).is_none() || !extra_ready || !assets.terrain.ready(&theater.id) {
        return; // models still loading or being refined (terrain.rs)
    }
    // The models the theater's refer to (the carriers').
    if !handles.followed()
        && !(library.load_with_refs(&server, &assets.gltfs, &assets.nodes, &theater.id)
            && handles.follow(&theater.id, &assets, &library.files))
    {
        return;
    }
    // Cells wanted: (lod, col, row) -> ships only (beyond the level's own radius). Those
    // of the place ahead are the viewpoint's to be (the ships' too), wanted `later`.
    let mut wanted: HashMap<(usize, i32, i32), bool> = HashMap::new();
    let mut now: HashSet<(usize, i32, i32)> = HashSet::new();
    let eyes = std::iter::once((sites.eye(anchor.0), true, false))
        .chain(sites.others(anchor.0).map(|p| (p, false, false)))
        .chain(sites.ahead.map(|p| (p, true, true)));
    for (eye, ships, later) in eyes {
        let (east, north, _) = bevy_to_wu(eye);
        for lod in 1..=4usize {
            let cell = 4096.0 * LEVEL_UNIT[lod];
            let (cx, cy) = ((east / cell).floor() as i32, (north / cell).floor() as i32);
            let lo = if lod == 4 { -2 } else { 0 };
            let r = CELL_RADIUS[lod];
            let far = if ships && lod <= 2 {
                ((SHIP_RANGE_M / (cell * WU)).ceil() as i32).max(r)
            } else {
                r
            };
            for row in cy - far..=cy + far {
                for col in cx - far..=cx + far {
                    if col >= lo
                        && row >= lo
                        && col < theater.grid.dim(lod) + lo
                        && row < theater.grid.dim(lod) + lo
                    {
                        let ships_only = (col - cx).abs() > r || (row - cy).abs() > r;
                        *wanted.entry((lod, col, row)).or_insert(ships_only) &= ships_only;
                        if !later {
                            now.insert((lod, col, row));
                        }
                    }
                }
            }
        }
    }
    let dirty = std::mem::take(&mut overrides.dirty);
    // With a place ahead (the menu's scenes) the cells left behind go a few a frame, and its
    // own come a few a frame: hundreds of objects at once are a frame of tens of milliseconds.
    let gentle = sites.ahead.is_some();
    let mut gone = 0;
    streamed.cells.retain(|key, (ships_only, entities)| {
        let stale = wanted.contains_key(key) || dirty.contains(key);
        let keep = wanted.get(key) == Some(ships_only) && !dirty.contains(key);
        // (A cell to be made again goes at once: it is in the way.)
        if keep || (gentle && !stale && gone >= AHEAD_OBJECTS) {
            return true;
        }
        gone += entities.len();
        for &e in entities.iter() {
            commands.entity(e).despawn();
        }
        false
    });
    let mut made = 0;
    for (key @ (lod, col, row), ships_only) in wanted {
        if streamed.cells.contains_key(&key) {
            continue;
        }
        if !now.contains(&key) && made >= AHEAD_OBJECTS {
            continue;
        }
        let tile_type = theater.grid.tile(lod, col, row) as usize;
        let objects = theater
            .tiles
            .tiles
            .get(lod)
            .and_then(|t| t.get(tile_type))
            .cloned()
            .unwrap_or_default();
        let unit = LEVEL_UNIT[lod];
        let centre = |c: i32| (c as f64 * 4096.0 + 2048.0) * unit;
        let mut entities = Vec::new();
        for (k, o) in objects.iter().enumerate() {
            // A carrier's model rides the sea with its deck, whatever its class.
            let carrier =
                theater.decks.iter().position(|d| d.tile == Some((lod, col, row, k as u16)));
            let ship = theater.is_ship_shape(o.shape) || carrier.is_some();
            if ships_only && !ship {
                continue;
            }
            // Destroyed tile objects: the same model in its wreck state, or a rubble model.
            let key = (lod, col, row, k as u16);
            let (shape, wrecked) = match overrides.shapes.get(&key) {
                Some(_) if handles.specials.contains(&key) => (o.shape, true),
                Some(&s) if (s & 0xFF) as u8 == o.shape && s & 0x100 != 0 => (o.shape, true),
                Some(&s) => ((s & 0xFF) as u8, false),
                None => (o.shape, false),
            };
            // (A SAM site's own system's model, intact or wrecked; its rubble is the theater's. A
            // special target's wreck is its own.)
            let drawn = if shape == o.shape { handles.drawn(key, shape) } else { shape as usize };
            let Some((model_file, name)) = handles.model(drawn) else { continue };
            let Some(gltf) = library.files.get(model_file) else { continue };
            let priority = (o.z == 0 && !ship)
                .then(|| crate::scenery::projection::tile(lod as u32, k as u32, 0));
            let Some(e) = assets.spawn_tile(&mut commands, gltf, &name, lod as u32, priority)
            else {
                continue;
            };
            if let Some(w) = crate::livery::Wearer::ground(&name) {
                commands.entity(e).insert(w);
            }
            if wrecked {
                let mut state = crate::models::ModelState::default();
                state.0[1] = 1;
                commands.entity(e).insert(state);
            }
            let mut pos = wu_to_bevy(
                centre(col) + o.x as f64 * unit,
                centre(row) + o.y as f64 * unit,
                o.z as f64 * unit,
            );
            // Objects stand on the rolling hills (their ground overlays are drawn on them by
            // the scenery's `skin`); mountains rise from the flat world.
            // Flat ground overlays stay in the flat world, hidden where the skin covers them.
            if !theater.hills.is_flat() {
                // (By the model's name: the shape numbers are other models in another theater or
                // mission, and this outlives them.)
                let size = match raised.get(&name) {
                    Some(&s) => s,
                    None => {
                        let s = assets.raised_size(gltf, &name);
                        raised.insert(name.clone(), s);
                        s
                    }
                };
                let unit_m = (unit * WU) as f32 * crate::models::tile_model_scale(&name, unit);
                if lod <= 2 && size.is_some_and(|s| s * unit_m < HILLS_RIGID_MAX_M) {
                    let (east, north, _) = bevy_to_wu(pos);
                    pos.y += theater.hills.ground_m(east * WU, north * WU) as f64;
                    commands.entity(e).insert(OnHills);
                }
                if size.is_none() && o.z == 0 && !ship {
                    commands.entity(e).insert(crate::scenery::FlatGround::default());
                }
            }
            commands.entity(e).insert((
                WorldPos(pos),
                Transform::from_scale(Vec3::splat(crate::models::tile_model_scale(&name, unit))),
                TileObject {
                    lod: lod as u8,
                    order: k as u16,
                    destroyed: shape != o.shape || wrecked,
                },
            ));
            // A model drawn smaller than its library's (`REAL_SCALE`) keeps its detail levels'
            // ranges in metres: they are measured in model units, and a tank shrunk to a fifth
            // dropped to a dot past 800 m.
            let bias = if ship { SHIP_LOD_BIAS } else { 1.0 } / crate::models::real_scale(&name);
            if bias != 1.0 {
                commands.entity(e).insert(crate::models::LodBias(bias));
            }
            if ship {
                // It rides the sea: a carrier as its deck moves for the flight model, any
                // other ship by its length.
                let (east, north, _) = bevy_to_wu(pos);
                let motion = match carrier {
                    Some(i) => crate::sea::Ship::new(
                        crate::sea::CARRIER_LEN_M,
                        theater.decks[i].seed,
                        Some(i),
                    ),
                    None => {
                        let unit_m = crate::models::tile_model_scale(&name, unit);
                        let len = assets.raised_size(gltf, &name).map_or(60.0, |s| s * unit_m);
                        crate::sea::Ship::new(len.max(10.0), crate::sea::seed_at(east, north), None)
                    }
                };
                commands.entity(e).insert(motion);
            }
            entities.push(e);
        }
        if !now.contains(&key) {
            made += entities.len();
        }
        streamed.cells.insert(key, (ships_only, entities));
        streamed.pending = true;
    }
    if !sites.streamed {
        sites.streamed = true;
    }
}

/// A tile object lifted onto the rolling hills (it moves with them when the scenery's level
/// pads come: `scenery::build_scenery`).
#[derive(Component)]
pub struct OnHills;

/// A streamed tile object (ground patch, building, ...).
#[derive(Component)]
#[allow(dead_code)] // lod / order: for debugging and tools
pub struct TileObject {
    pub lod: u8,
    /// Position in the tile's object list (draw order for flat ground patches).
    pub order: u16,
    /// Drawn as wreck or rubble (lights off).
    pub destroyed: bool,
}

#[cfg(test)]
mod special_target_tests {
    use super::*;

    /// A mission's special target is drawn for its tile object, which stays whole (a tile
    /// object with an override is a destroyed one: no lights).
    #[test]
    fn special_targets_stand_in_for_their_tile_object() {
        let data = crate::mission::MissionData::load().unwrap().0;
        let theater = Theater::load("libya");
        let settings = stealth_mission::MissionSettings {
            theater: theater.index,
            roe: 1,
            opponents: 1,
            ..Default::default()
        };
        let mut drawn = std::collections::BTreeSet::new();
        for seed in 0..60 {
            let seed = stealth_mission::Seed::Srand(seed * 37);
            let Ok(m) = stealth_mission::generate(&data, &settings, seed) else { continue };
            let handles = ShapeHandles::new(&theater, Some(&m), false);
            for &key in &handles.specials {
                let (file, name) = handles.model(handles.drawn(key, 0)).unwrap();
                assert_eq!(file, "special_targets");
                drawn.insert(name);
            }
            // The rigs in Libya's desert are drilling sites, the camps sand.
            for not in ["special_targets_008", "special_targets_011", "special_targets_035"] {
                assert!(!drawn.contains(not));
            }
        }
        assert!(drawn.len() > 3, "{drawn:?}");
    }
}

#[cfg(test)]
mod origin_tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(TransformPlugin)
            .init_resource::<FloatingOrigin>()
            .init_resource::<StreamSites>()
            .add_systems(
                PostUpdate,
                (recenter_origin, apply_world_positions)
                    .chain()
                    .before(TransformSystems::Propagate),
            );
        app
    }

    #[test]
    fn origin_follows_climbs_and_free_views_without_repeated_recentering() {
        let mut app = app();
        let start = DVec3::new(200_000.25, 9000.4, -300_000.1);
        let anchor =
            app.world_mut().spawn((WorldAnchor, WorldPos(start), Transform::default())).id();
        // A stationary ground object must move with the origin too.
        let ground_pos = DVec3::new(start.x + 10.0, 25.0, start.z);
        let ground = app.world_mut().spawn((WorldPos(ground_pos), Transform::default())).id();
        app.update();
        assert_eq!(app.world().resource::<FloatingOrigin>().origin, start.round());

        // Climbing alone triggers a shift. Small movements at altitude do not move the origin.
        let high = start + DVec3::Y * 300.0;
        app.world_mut().get_mut::<WorldPos>(anchor).unwrap().0 = high;
        app.update();
        assert_eq!(app.world().resource::<FloatingOrigin>().origin, high.round());
        app.world_mut().get_mut::<WorldPos>(anchor).unwrap().0 += DVec3::new(2.0, 1.0, 0.0);
        app.update();
        assert_eq!(app.world().resource::<FloatingOrigin>().origin, high.round());
        assert_eq!(
            app.world().get::<Transform>(ground).unwrap().translation,
            (ground_pos - high.round()).as_vec3(),
        );

        let free = start + DVec3::new(8000.0, 5000.0, -6000.0);
        app.world_mut().resource_mut::<StreamSites>().view = Some(free);
        app.update();
        assert_eq!(app.world().resource::<FloatingOrigin>().origin, free.round());
        app.world_mut().resource_mut::<StreamSites>().view = None;
        app.update();
        let at = app.world().get::<WorldPos>(anchor).unwrap().0;
        assert_eq!(app.world().resource::<FloatingOrigin>().origin, at.round());
    }

    #[test]
    fn f117_panel_stays_precise_during_flight() {
        let mut app = app();
        let spec = crate::aircraft::AircraftKind::F117.spec();
        let aircraft =
            app.world_mut().spawn((WorldAnchor, WorldPos::default(), Transform::default())).id();
        let head = Transform::from_translation(spec.eye).with_rotation(Quat::from_rotation_x(-0.1));
        let camera = app.world_mut().spawn((head, ChildOf(aircraft))).id();
        let panel = Transform::from_translation(spec.eye)
            .with_scale(Vec3::splat(1.0 / spec.cockpit_model_scale()));
        let root = app.world_mut().spawn((panel, ChildOf(aircraft))).id();
        let cap = Transform::from_xyz(0.31, -0.27, -0.8);
        let button = app.world_mut().spawn((cap, ChildOf(root))).id();
        let vertex = Vec3::new(0.004, 0.003, 0.002);
        let expected = head.compute_affine().inverse().transform_point3(
            (panel.compute_affine() * cap.compute_affine()).transform_point3(vertex),
        );
        let mut worst = 0.0f32;
        for i in 0..1200 {
            let t = i as f32;
            let at = DVec3::new(250_000.0 + t as f64 * 3.13, t as f64 * 10.07, -180_000.0);
            app.world_mut().get_mut::<WorldPos>(aircraft).unwrap().0 = at;
            app.world_mut().get_mut::<Transform>(aircraft).unwrap().rotation =
                Quat::from_euler(EulerRot::YXZ, t * 0.003, 0.12, (t * 0.01).sin() * 0.3);
            app.update();
            let world = app.world().get::<GlobalTransform>(button).unwrap().transform_point(vertex);
            let viewed = app
                .world()
                .get::<GlobalTransform>(camera)
                .unwrap()
                .affine()
                .inverse()
                .transform_point3(world);
            worst = worst.max(viewed.distance(expected));
        }
        // Subpixel at panel distance, including between origin shifts and at 12 km altitude.
        assert!(worst < 0.00005, "panel drifted by {worst} metres");
    }
}
