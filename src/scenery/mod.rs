//! Extra scenery. Every theater's airfields get taxiways, aprons, shelters, support buildings
//! and airfield lighting (`airfield`). Every theater also gets towns with street grids and
//! street lamps, roads between them and along the theater's road lines, farms, industry,
//! transmission and pole lines and radio masts; the green ones forests and lone trees, the
//! desert ones palms.
//!
//! The steppe theaters' open land is farmland: fields and shelterbelts (`fields`), streamed in
//! larger blocks further out.
//!
//! The layout is generated once per theater (`network`), clear of water, concrete and the
//! theater's own objects (`ground`). Around the viewpoint, 1 km blocks are built into one mesh
//! per palette colour (`content`), drawn with the palette materials and haze like the theater
//! models; airfields are built whole at the start. City lamps, windows and building beacons
//! stream separately at the selected light distance while the palette's lights are on.

pub(crate) mod airfield;
pub mod budget;

pub use airfield::{GLIDE_PATH_DEG, PapiSite, approach_to};
pub use network::Rng;
pub use obstacles::Obstacle;
mod content;
mod fields;
mod geom;
mod ground;
mod hills_mask;
mod network;
mod obstacles;
pub(crate) mod projection;
mod skin;
pub use skin::FlatGround;
mod style;
mod traffic;
mod variety;
mod vehicle;

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};

use stealth_formats::Era;

use crate::dots::{Glow, dot_batch, dot_batch_coloured, dot_batch_words};
use crate::models::{ModelAssets, ModelLibrary};
use crate::palette::{DetailLevel, Palette, REMAP_DETAIL_HIGH};
use crate::palette_material::{
    ATTRIBUTE_PALETTE_WORD, TAG_DOT, TAG_DOT_NEAR, TAG_VERTEX_HAZE, TAG_WARM, dot_size_tenths,
    mesh_tag,
};
use crate::settings::AppState;
use crate::world::{ShapeHandles, Theater, WU, WorldAnchor, WorldPos, bevy_to_wu};
use content::{BLOCK, COARSE_BLOCK, Tier};
use geom::Geom;

pub struct SceneryPlugin;

impl Plugin for SceneryPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((budget::BudgetPlugin, traffic::TrafficPlugin))
            .init_resource::<Blocks>()
            .init_resource::<SceneryBacklog>()
            .init_resource::<Airfields>()
            .init_resource::<LayoutCache>()
            .init_resource::<PapiSites>()
            .init_resource::<LayoutHold>()
            .init_resource::<skin::Skin>()
            .add_systems(OnExit(AppState::Flight), (cleanup, skin::cleanup))
            // The menu's scenes have the scenery of their theaters (its own when it changes).
            .add_systems(OnExit(AppState::Menu), (cleanup, skin::cleanup))
            .add_systems(
                Update,
                (switch_theater, prefetch_scene_layout)
                    .before(build_scenery)
                    .run_if(in_state(AppState::Menu)),
            )
            .add_systems(
                Update,
                (
                    build_scenery
                        .run_if(resource_exists::<Theater>)
                        .run_if(not(resource_exists::<Scenery>)),
                    (
                        stream_blocks,
                        skin::stream_skin,
                        skin::hide_covered_ground,
                        airfields,
                        lamps_at_night,
                        papi_lights,
                        mark_friendly_runways,
                        approach_sides,
                        clear_approaches,
                        share_parking,
                        clear_units,
                        clear_air_defence,
                        black_out_towns,
                        deployment_pads,
                        remap_vertex_words,
                        skin::remap_words,
                    )
                        .run_if(resource_exists::<Scenery>),
                )
                    .chain()
                    .run_if(scenery_shown),
            );
        // (In the browser the layout is made on the main thread: there it waits for the flight.)
        app.add_systems(
            PostUpdate,
            skin::measure_flat_ground
                .after(bevy::transform::TransformSystems::Propagate)
                .after(bevy::camera::visibility::VisibilitySystems::CalculateBounds)
                .run_if(scenery_shown),
        );
        if !cfg!(target_arch = "wasm32") {
            app.add_systems(Update, prefetch_layout.run_if(in_state(AppState::Menu)));
        }
    }
}

/// Tiers drawing the same things at different detail: the near tiers in `BLOCK` blocks
/// (innermost first, each out to its radius), the coarse tier in `COARSE_BLOCK` blocks beyond
/// them. A coarse block any of whose quarters is near is built as near blocks instead.
struct Group {
    near: &'static [Tier],
    coarse: Tier,
}

const TOWNS: Group = Group { near: &[Tier::Main], coarse: Tier::Town };
const TREES: Group = Group { near: &[Tier::Detail, Tier::Far], coarse: Tier::Distant };

fn group_of(tier: Tier) -> Option<&'static Group> {
    match tier {
        Tier::Main | Tier::Town => Some(&TOWNS),
        Tier::Detail | Tier::Far | Tier::Distant => Some(&TREES),
        Tier::Fields | Tier::Lights => None,
    }
}

/// Streaming radius around the stream sites (the recon photos' targets), metres.
pub(super) const SITE_RADIUS: f64 = 1500.0;

/// Building blocks (nearest first) stops for the frame after this long (at least one a frame):
/// a coarse block is several times the work of a near one.
const BUILD_TIME: std::time::Duration = std::time::Duration::from_millis(3);

/// Blocks of the place ahead (`StreamSites::ahead`) are built after all of the view's: this
/// much further away in the order of building (m).
const LATER: f64 = 1.0e7;
/// With a place ahead, blocks the view left behind that go in a frame.
const AHEAD_BLOCKS: usize = 6;

/// What the ground is at a point (`Scenery::surface`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Water,
    Concrete,
    Land,
}

/// The ground as a ground mapping radar sees it (`Scenery::radar_cover`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover {
    Open,
    Water,
    /// Runways, roads and other smooth surfaces.
    Concrete,
    Forest,
    /// Buildings and raised structures.
    Built,
}

/// The theater's scenery layout (no style and an empty network for the desert theaters).
#[derive(Resource, Clone)]
pub struct Scenery {
    style: Option<style::Style>,
    ground: Arc<ground::Ground>,
    net: Arc<network::Network>,
    airfields: Arc<Vec<airfield::Airfield>>,
    /// Where no trees grow and no generated buildings stand (metres east, north; radius):
    /// round the friendly air defence and the helipads of its new sites.
    clearings: Vec<(DVec2, f64)>,
    /// Where the lights are out (metres east, north; radius): the towns of a campaign's regions
    /// whose power plant is destroyed.
    blackouts: Vec<(DVec2, f64)>,
    /// The rolling hills the scenery stands on.
    hills: stealth_sim::hills::Hills,
    /// The theater's small raised objects the hills are level under (metres east, north,
    /// radius), and besides them the grounds of the strategic facilities (`level_structures`) and
    /// of the mission's special targets.
    pads: Arc<Vec<(f64, f64, f64)>>,
    structures: Vec<(f64, f64, f64)>,
    /// Counts the changes of `hills` (the skin's chunks are built again).
    pub(crate) hills_gen: u32,
}

impl Scenery {
    /// The theater has generated towns (the green theaters).
    pub fn has_towns(&self) -> bool {
        !self.net.towns.is_empty()
    }

    /// The centre of the biggest town or city (metres east, north).
    pub fn biggest_town(&self) -> Option<DVec2> {
        self.net.towns.iter().max_by(|a, b| a.r.total_cmp(&b.r)).map(|t| t.c)
    }

    /// What the ground is at `p` (metres east, north): water, concrete or land.
    pub fn surface(&self, p: DVec2) -> Surface {
        self.ground.surface_at(p)
    }

    /// The sea or a lake at `p` (metres east, north).
    pub fn is_water(&self, p: DVec2) -> bool {
        self.ground.is_water(p)
    }

    /// What a ground mapping radar sees over a resolution cell `r` metres across at `p` (metres
    /// east, north): buildings (generated or the theater's) anywhere in it, else the ground.
    pub fn radar_cover(&self, p: DVec2, r: f64) -> Cover {
        let half = r * 0.5;
        let d = DVec2::splat(half + 20.0);
        let building = self.net.building_index.around(p - d, p + d).any(|i| {
            let b = &self.net.buildings[i as usize];
            b.p.distance(p) < half + b.radius()
        });
        if building { Cover::Built } else { self.ground.radar_cover(p, half) }
    }

    /// What the ground itself is to a radar at `p` (metres east, north), whatever stands on it
    /// (the SAR picture has the buildings' own shapes, `crate::sar_scene`).
    pub fn radar_surface(&self, p: DVec2) -> Cover {
        self.ground.radar_surface(p)
    }

    /// The towns and cities (not the villages): centre (metres east, north), radius and whether
    /// it is a city.
    pub fn towns(&self) -> Vec<(DVec2, f64, bool)> {
        use network::TownKind::*;
        let towns = self.net.towns.iter().filter(|t| matches!(t.kind, Town | City));
        towns.map(|t| (t.c, t.r, matches!(t.kind, City))).collect()
    }

    /// `p` lies where the lights are out.
    fn blacked_out(&self, p: DVec2) -> bool {
        self.blackouts.iter().any(|&(c, r)| c.distance_squared(p) < r * r)
    }

    /// Any of the blackouts touches the square `min` .. `max`.
    fn blackout_near(&self, min: DVec2, max: DVec2) -> bool {
        self.blackouts.iter().any(|&(c, r)| c.clamp(min, max).distance_squared(c) < r * r)
    }

    /// `p` lies in a clearing (no trees, no generated buildings).
    fn cleared(&self, p: DVec2) -> bool {
        self.clearings.iter().any(|&(c, r)| c.distance_squared(p) < r * r)
    }

    /// Open land (not water or concrete) clear of raised objects by `r` metres.
    pub fn is_open(&self, p: DVec2, r: f64) -> bool {
        self.ground.is_free(p, r)
    }

    /// Room for a ground unit `r` metres across: dry, clear of the theater's raised objects, of
    /// buildings and of trees.
    pub fn unit_clear(&self, p: DVec2, r: f64) -> bool {
        let d = DVec2::splat(r + 60.0);
        let building = self.net.building_index.around(p - d, p + d).any(|i| {
            let b = &self.net.buildings[i as usize];
            !self.cleared(b.p) && b.p.distance(p) < b.radius() + r
        });
        self.ground.is_dry_clear(p, r) && !building && !content::tree_near(self, p, r * 0.75)
    }

    /// Where a conventional war burns (fires.rs): in and around the towns and along the roads
    /// and the theater's road lines, on open ground. Positions in metres (east, north) and
    /// whether the fire is a big one.
    pub fn war_sites(&self, seed: u64) -> Vec<(DVec2, bool)> {
        let mut rng = network::Rng::new(seed);
        let mut out = Vec::new();
        let mut place = |p: DVec2, big: bool| {
            if self.ground.is_free(p, 8.0) {
                out.push((p, big));
            }
        };
        for t in &self.net.towns {
            let n = match t.kind {
                network::TownKind::City => 1 + (rng.u64() % 2) as usize,
                network::TownKind::Town => rng.chance(0.2) as usize,
                network::TownKind::Village => rng.chance(0.03) as usize,
            };
            for _ in 0..n {
                let a = rng.range(0.0, std::f64::consts::TAU);
                let p = t.c + DVec2::from_angle(a) * rng.range(0.0, t.r * 1.1);
                let big = t.kind == network::TownKind::City && rng.chance(0.5);
                place(p, big);
            }
        }
        // Burning vehicles along the roads, about one per 150 km.
        let roads = self
            .net
            .roads
            .iter()
            .filter(|r| r.kind != network::RoadKind::Street)
            .map(|r| r.pts.as_slice());
        for pts in roads.chain(self.ground.highways.iter().map(|h| h.as_slice())) {
            for w in pts.windows(2) {
                let len = w[0].distance(w[1]);
                if !rng.chance((len / 150_000.0).min(1.0)) {
                    continue;
                }
                let along = (w[1] - w[0]) / len.max(1e-6);
                let p = w[0] + along * rng.range(0.0, len) + along.perp() * rng.range(-40.0, 40.0);
                let big = rng.chance(0.15);
                place(p, big);
            }
        }
        out
    }
}

#[derive(Resource, Default)]
struct Blocks(HashMap<(Tier, i32, i32), Entity>);

/// Blocks wanted but not built yet (None until the scenery streams).
#[derive(Resource, Default)]
pub struct SceneryBacklog(pub Option<usize>);

/// Where the ILS camera looks on an approach to each runway end (see `trackcam.rs`).
#[derive(Resource, Default)]
pub struct PapiSites(pub Vec<airfield::PapiSite>);

/// An airfield's runway ends are this near its object (metres; as the tower's, `atc::bases`).
const FIELD_REACH_M: f64 = 2500.0;

/// The ILS guides to friendly and neutral fields only: once a second each runway end takes its
/// airfield's side from the simulation (a field taken by the enemy drops out, one won back comes
/// in); an end near no airfield the simulation knows stays friendly.
fn mark_friendly_runways(
    combat: Option<Res<crate::combat::Combat>>,
    mut sites: ResMut<PapiSites>,
    time: Res<Time>,
    mut wait: Local<f32>,
) {
    use stealth_sim::types::oflags;
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 1.0;
    let Some(combat) = combat else { return };
    let fields: Vec<(DVec2, bool)> = combat
        .sim
        .objects()
        .iter()
        .skip(3)
        .filter(|o| o.flags & oflags::AIRFIELD != 0)
        .map(|o| {
            let p = crate::sim_render::map_point(o.x as f64, o.y as f64, 0.0);
            (DVec2::new(p.x, -p.z), o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0)
        })
        .collect();
    let sides: Vec<bool> = sites
        .0
        .iter()
        .map(|s| {
            fields
                .iter()
                .map(|&(p, friendly)| (p.distance(s.aim), friendly))
                .filter(|&(d, _)| d < FIELD_REACH_M)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .is_none_or(|(_, friendly)| friendly)
        })
        .collect();
    if sites.0.iter().zip(&sides).any(|(s, &f)| s.friendly != f) {
        for (s, f) in sites.0.iter_mut().zip(sides) {
            s.friendly = f;
        }
    }
}

/// A cargo crate for a new air defence site (metres: length, width, height), olive with dark
/// straps.
pub const CRATE_SIZE: Vec3 = Vec3::new(2.4, 1.6, 1.4);
const CRATE_PAINT: u8 = 0xA7;
const CRATE_STRAP: u8 = 0xAC;

/// A cargo crate centred on its entity (its length along -z, forward), to be placed with
/// `WorldPos` and turned with its `Transform`.
pub fn spawn_crate(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &Palette,
) -> Entity {
    let (l, w, h) = (CRATE_SIZE.x, CRATE_SIZE.y, CRATE_SIZE.z);
    let mut g = Geom::default();
    let foot = geom::rect(Vec3::ZERO, Vec2::NEG_Y, l, w);
    g.block(CRATE_PAINT, CRATE_PAINT + 1, &foot, -h * 0.5, h * 0.5);
    // Its floor too (a block stands on the ground; a crate is seen from below in the air).
    let floor: Vec<Vec3> = foot.iter().map(|p| *p - Vec3::Y * h * 0.5).collect();
    g.face(CRATE_PAINT + 2, &floor, Vec3::NEG_Y);
    // Two straps round it, a little proud of the faces.
    for t in [-0.3, 0.3] {
        let z = -t * l;
        let (x, y) = (w * 0.5 + 0.02, h * 0.5 + 0.02);
        let ring =
            [Vec3::new(-x, -y, z), Vec3::new(x, -y, z), Vec3::new(x, y, z), Vec3::new(-x, y, z)];
        for k in 0..4 {
            g.line(CRATE_STRAP, ring[k], ring[(k + 1) % 4]);
        }
    }
    let root = commands.spawn((WorldPos::default(), Transform::default(), Visibility::Hidden)).id();
    let children = spawn_geom(commands, meshes, palette, g, Tier::Main, 0);
    commands.entity(root).add_children(&children);
    root
}

/// Root entities of the airfields (built whole, shown with the scenery setting).
#[derive(Resource, Default)]
struct Airfields {
    spawned: bool,
    roots: Vec<Entity>,
    /// The new air defence sites' helipads (campaign map point).
    pads: Vec<((i32, i32), Entity)>,
}

/// A batch of approach flashers lit in its turn of the sequence.
#[derive(Component)]
struct Strobe(usize);

/// The approach lighting of one runway end, shown only from that side of the runway (the far
/// end's would face away): horizontal unit vector from the runway towards the approach.
#[derive(Component)]
struct ApproachSide(Vec3);

/// A theater model's dot light checked against the approach lighting areas.
#[derive(Component)]
struct ApproachChecked;

/// Approach flashers are drawn this many tenths of the size of other lights.
const STROBE_DOT_TENTHS: u32 = 15;

/// A PAPI light unit (a one-dot batch at its transform; data from `geom::PapiLight`).
#[derive(Component)]
struct Papi {
    toward: Vec3,
    angle: f32,
}

/// PAPI lights are seen within this distance (metres) and this cosine of the angle off the
/// approach axis (about ±30°).
const PAPI_RANGE: f32 = 10_000.0;
const PAPI_COS_SPREAD: f32 = 0.87;
/// PAPI lights are drawn this many tenths of the size of other lights, so the colours read on a
/// long final.
const PAPI_DOT_TENTHS: u32 = 15;

/// Root of a streamed block.
#[derive(Component)]
pub(crate) struct SceneryBlock;

/// Batched lamp dots of a block (block-local positions), lit at night.
#[derive(Component)]
pub struct LampBatch {
    /// Positions and palette colours, in drawing order.
    pub points: Vec<Vec3>,
    pub colours: Vec<u8>,
    /// Largest distance of a point from the batch origin.
    pub radius: f32,
}

/// The scenery once its layout is there: kept from an earlier flight on the theater, else made
/// on another thread (the flight goes on meanwhile, without the generated scenery).
#[allow(clippy::too_many_arguments)]
fn build_scenery(
    mut commands: Commands,
    mut theater: ResMut<Theater>,
    mut lifted: Query<&mut WorldPos, With<crate::world::OnHills>>,
    handles: Res<ShapeHandles>,
    library: Res<ModelLibrary>,
    assets: ModelAssets,
    mut cache: ResMut<LayoutCache>,
    mut exit: MessageWriter<AppExit>,
    hold: Res<LayoutHold>,
) {
    // Wait until the tile streaming has loaded the theater's models.
    let loaded = assets.terrain.ready(&theater.id)
        && handles.followed()
        && library.files.get("special_targets").is_some_and(|h| assets.gltfs.get(h).is_some());
    if !loaded {
        return;
    }
    let key = &layout_key(&theater.id);
    cache.collect();
    let done = cache.get(key);
    let Some(Layout { ground, net, airfields: fields, hills, pads }) = done else {
        if !cache.making(&theater.id) && !hold.0 {
            let source = LayoutSource::gather(
                &theater,
                &handles,
                &assets,
                &library.files,
                &assets.palette.theater.day,
            );
            cache.making.push((key.clone(), make_layout(source)));
        }
        return;
    };
    // `--write-relief`: save the theater's relief for the simulation and quit.
    if std::env::args().any(|a| a == "--write-relief") {
        let path = stealth_host::assets::asset(&format!("theaters/{}.relief", theater.id));
        let relief = stealth_sim::relief::Relief::from_metres_fine(&ground.relief, &|k| {
            ground.surface.get(&k).cloned()
        });
        match std::fs::write(&path, relief.bytes()) {
            Ok(()) => info!("relief written to {}", path.display()),
            Err(e) => error!("{}: {e}", path.display()),
        }
        exit.write(AppExit::Success);
    }
    // `--write-hills`: save the theater's hills mask (`stealth_sim::hills`) and quit.
    if std::env::args().any(|a| a == "--write-hills") {
        let path = stealth_host::assets::asset(&format!("theaters/{}.hills", theater.id));
        let amount = hills_mask::amount(&theater.id);
        let result = if amount > 0.0 {
            std::fs::write(&path, hills_mask::build(&ground, &net, &fields, amount))
        } else {
            // A flat theater has no file.
            std::fs::remove_file(&path).or_else(|e| match e.kind() {
                std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(e),
            })
        };
        match result {
            Ok(()) => info!("hills ({amount}) written to {}", path.display()),
            Err(e) => error!("{}: {e}", path.display()),
        }
        exit.write(AppExit::Success);
    }
    // `--write-helipads`: save the airfields' helipads and runways for the simulation (its
    // resupply helicopters lift off there, and hook their crates beside the runways) and quit.
    if std::env::args().any(|a| a == "--write-helipads") {
        for (ext, ron) in [
            ("helipads", helipads_ron(&fields)),
            ("runways", runways_ron(&fields)),
            ("parking", parking_ron(&fields)),
        ] {
            let path = stealth_host::assets::asset(&format!("theaters/{}.{ext}", theater.id));
            match std::fs::write(&path, ron) {
                Ok(()) => info!("{ext} written to {}", path.display()),
                Err(e) => error!("{}: {e}", path.display()),
            }
        }
        exit.write(AppExit::Success);
    }
    commands.insert_resource(PapiSites(fields.iter().flat_map(airfield::papi_sites).collect()));
    // The hills with the objects' pads from now on; the objects already standing on the old
    // ones move to the new ground.
    for mut p in &mut lifted {
        let (e, n) = (p.0.x, -p.0.z);
        p.0.y += (hills.ground_m(e, n) - theater.hills.ground_m(e, n)) as f64;
    }
    theater.hills = hills.clone();
    let style = style::Style::for_theater(&theater.id, theater.index);
    commands.insert_resource(Scenery {
        style,
        ground,
        net,
        airfields: fields,
        clearings: vec![],
        blackouts: vec![],
        hills,
        pads,
        structures: vec![],
        hills_gen: 0,
    });
}

impl Scenery {
    /// The taxi route from `from` (ground metres) to a take-off from the nearest airfield's
    /// runway, and the take-off's direction (`airfield::taxi_route`); none without a field
    /// within 3 km.
    pub fn taxi_route(&self, from: DVec2) -> Option<(Vec<DVec2>, DVec2)> {
        self.airfields
            .iter()
            .map(|a| (a, a.runway.c.distance(from)))
            .filter(|(_, d)| *d < 3000.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(a, _)| airfield::taxi_route(a, from))
    }

    /// The aircraft at `at` (ground metres) heading `heading` (rad from north) stands on a
    /// runway, lined up with it (within 20 degrees).
    pub fn on_runway_lined_up(&self, at: DVec2, heading: f64) -> bool {
        let fwd = DVec2::new(heading.sin(), heading.cos());
        self.airfields.iter().any(|a| {
            let r = &a.runway;
            let rel = at - r.c;
            rel.dot(r.axis).abs() <= r.half_len
                && rel.dot(r.axis.perp()).abs() <= r.half_width
                && fwd.dot(r.axis).abs() > 0.94
        })
    }
}

/// The airfields' helipads as the simulation reads them (`TheaterTiles::read_helipads`): a RON
/// list of world unit points, x east, y south.
fn helipads_ron(fields: &[airfield::Airfield]) -> String {
    let wu = crate::world::WU;
    let pads: Vec<String> = fields
        .iter()
        .filter_map(|a| a.helipad)
        .map(|(c, _)| {
            let (x, y) = ((c.x / wu).round() as i32, (1_048_576.0 - c.y / wu).round() as i32);
            format!("    ({x}, {y}),\n")
        })
        .collect();
    format!("[\n{}]\n", pads.concat())
}

/// The airfields' runways as the simulation reads them (`TheaterTiles::read_runways`): a RON
/// list of `stealth_sim::Runway`, metres east and north, `out` pointing away from the apron.
fn runways_ron(fields: &[airfield::Airfield]) -> String {
    let p = |v: DVec2| format!("({:.3}, {:.3})", v.x, v.y);
    let runways: Vec<String> = fields
        .iter()
        .map(|a| {
            let rw = &a.runway;
            let side = rw.axis.perp();
            let apron = a.pads.iter().flatten().fold(DVec2::ZERO, |s, p| s + *p - rw.c);
            let out = if apron.dot(side) > 0.0 { -side } else { side };
            format!(
                "    (c: {}, axis: {}, half_len: {:.3}, half_width: {:.3}, out: {}),\n",
                p(rw.c),
                p(rw.axis),
                rw.half_len,
                rw.half_width,
                p(out)
            )
        })
        .collect();
    format!("[\n{}]\n", runways.concat())
}

/// The airfields' apron parking spots as the simulation reads them
/// (`TheaterTiles::read_parking`): a RON list of `stealth_sim::Parking`, metres east and
/// north, `dir` the way a parked aircraft faces.
fn parking_ron(fields: &[airfield::Airfield]) -> String {
    let p = |v: DVec2| format!("({:.3}, {:.3})", v.x, v.y);
    let spots: Vec<String> = fields
        .iter()
        .flat_map(|a| &a.parking)
        .map(|&(at, dir)| format!("    (at: {}, dir: {}),\n", p(at), p(dir)))
        .collect();
    format!("[\n{}]\n", spots.concat())
}

/// The theater's scenery layout: its ground, the town and road network (with a style) and the
/// airfields. Shared: the flights on the same theater use the same one (see `LayoutCache`).
#[derive(Clone)]
pub struct Layout {
    ground: Arc<ground::Ground>,
    net: Arc<network::Network>,
    airfields: Arc<Vec<airfield::Airfield>>,
    /// The theater's hills with level pads under its small raised objects (`pads`).
    hills: stealth_sim::hills::Hills,
    pads: Arc<Vec<(f64, f64, f64)>>,
}

/// What a layout is made from, taken from the theater and its loaded models; making it needs
/// neither (it takes seconds, on another thread).
struct LayoutSource {
    ground: ground::GroundSource,
    /// The theater's size.
    span: stealth_formats::Span,
    index: usize,
    towns: Vec<crate::world::TownSite>,
    style: Option<style::Style>,
    hills: stealth_sim::hills::Hills,
    /// The theater's supply roads on land (metres), drawn as highways.
    roads: Vec<Vec<DVec2>>,
}

impl LayoutSource {
    fn gather(
        theater: &Theater,
        handles: &ShapeHandles,
        assets: &ModelAssets,
        files: &HashMap<String, Handle<Gltf>>,
        day: &crate::palette::VgaPalette,
    ) -> Self {
        let remap = &assets.palette.remaps[REMAP_DETAIL_HIGH].entries;
        Self {
            ground: ground::GroundSource::gather(theater, handles, assets, files, remap, day),
            span: theater.grid.span,
            index: theater.index,
            towns: theater.towns.clone(),
            style: style::Style::for_theater(&theater.id, theater.index),
            hills: theater.hills.clone(),
            roads: theater
                .roads
                .land_lines()
                .map(|l| l.into_iter().map(|(x, y)| DVec2::new(x, y)).collect())
                .collect(),
        }
    }

    fn build(&self) -> Layout {
        let mut ground = ground::Ground::build(&self.ground);
        ground.highways.extend(self.roads.iter().cloned());
        let fields: Vec<airfield::Airfield> = ground
            .runways
            .clone()
            .iter()
            .enumerate()
            .map(|(i, rw)| {
                airfield::plan(
                    rw,
                    &ground,
                    network::hash(0xA1F1E1D, self.index as i64, i as i64, 0),
                )
            })
            .collect();
        for r in fields.iter().flat_map(airfield::footprint) {
            ground.claim(r);
        }
        let net = self
            .style
            .as_ref()
            .map(|s| network::Network::build(&ground, s, &self.towns, &self.hills))
            .unwrap_or_default();
        // The theater's small objects (the bigger ones have flat ground in the hills' mask)
        // stand level on the hills.
        let objects: Vec<(f64, f64, f64)> = ground
            .small_raised()
            .map(|b| {
                let c = b.center().as_dvec2();
                (c.x, c.y, (b.size() * 0.5).length() as f64)
            })
            .collect();
        let hills = self.hills.with_pads(&objects);
        Layout {
            ground: Arc::new(ground),
            net: Arc::new(net),
            airfields: Arc::new(fields),
            hills,
            pads: Arc::new(objects),
        }
    }
}

/// The last layout made (its theater's id), kept between flights, and one being made. (A
/// mission's special targets don't change it: their shapes replace tile objects through
/// `TileOverrides`, which the layout doesn't read.)
#[derive(Resource, Default)]
pub struct LayoutCache {
    /// The layouts kept, the latest last (the menu's scenes visit several theaters, the
    /// mission's is made ahead of the flight).
    done: Vec<(String, Layout)>,
    making: Vec<(String, Task<Layout>)>,
}

/// Layouts kept at most.
const LAYOUTS_KEPT: usize = 3;

/// Makes a layout on another thread.
fn make_layout(source: LayoutSource) -> Task<Layout> {
    AsyncComputeTaskPool::get().spawn(async move {
        let start = bevy::platform::time::Instant::now();
        let span = source.span;
        let layout = crate::world::with_span(span, || source.build());
        debug!(
            "scenery: {} airfields, {} towns, {} roads, {} buildings, {} power lines in {:.2?}",
            layout.airfields.len(),
            layout.net.towns.len(),
            layout.net.roads.len(),
            layout.net.buildings.len(),
            layout.net.lines.len(),
            start.elapsed()
        );
        layout
    })
}

/// In the menu: the layout of the chosen mission's theater (with the campaign window open, the
/// new campaign's) is made ahead of the flight.
fn prefetch_layout(
    state: Res<crate::menu::MenuState>,
    window: Res<crate::campaign::CampaignWindow>,
    mut cache: ResMut<LayoutCache>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut theater: Local<Option<(String, Theater)>>,
) {
    let mission = state.mission.as_ref().and_then(|m| m.as_ref().ok());
    let id: String = match mission {
        Some(m) if !window.open => m.theater_code.to_ascii_lowercase(),
        _ => crate::menu::THEATERS[state.theater.min(crate::menu::THEATERS.len() - 1)].0.into(),
    };
    request(&id, &mut cache, &mut library, &server, &assets, &mut theater);
}

/// The layout of theater `id` made ahead (unless it is kept or on its way), once its models
/// are loaded (`theater`: the theater loaded for it meanwhile).
fn request(
    id: &str,
    cache: &mut LayoutCache,
    library: &mut ModelLibrary,
    server: &AssetServer,
    assets: &ModelAssets,
    theater: &mut Option<(String, Theater)>,
) {
    let key = layout_key(id);
    cache.collect();
    if cache.has(id) {
        return;
    }
    if theater.as_ref().is_none_or(|(k, _)| *k != key) {
        *theater = Some((key.clone(), Theater::read(id)));
    }
    let loaded = assets.gltfs.get(&library.load(server, "special_targets")).is_some()
        && library.load_with_refs(server, &assets.gltfs, &assets.nodes, id);
    let Some((_, t)) = theater.as_ref().filter(|_| loaded) else { return };
    let day = crate::palette::load_theater_palettes(id).day;
    // (Its own size, not the shown theater's: a menu scene of another one is behind.)
    let source = crate::world::with_span(t.grid.span, || {
        let handles = ShapeHandles::for_map(t, assets, &library.files);
        LayoutSource::gather(t, &handles, assets, &library.files, &day)
    });
    cache.making.push((key, make_layout(source)));
    *theater = None;
}

/// No layout is begun while this holds (the browser's loading screen shows what comes before
/// it blocks the page, `web_loading`).
#[derive(Resource, Default)]
pub struct LayoutHold(pub bool);

/// The theater whose scenery a menu scene will want next (`menu_scene`): its layout is made
/// ahead.
#[derive(Resource, Clone, PartialEq, Eq)]
pub struct SceneryPrefetch(pub String);

fn prefetch_scene_layout(
    hold: Res<LayoutHold>,
    want: Option<Res<SceneryPrefetch>>,
    mut cache: ResMut<LayoutCache>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut theater: Local<Option<(String, Theater)>>,
) {
    let Some(want) = want.filter(|_| !hold.0) else { return };
    request(&want.0, &mut cache, &mut library, &server, &assets, &mut theater);
}

/// The scenery is drawn: in flight, and behind the menu (in the browser, where a layout is
/// made on the main thread, the menu's scenes keep to one theater).
fn scenery_shown(
    state: Res<State<AppState>>,
    scene: Option<Res<crate::menu_scene::MenuScene>>,
) -> bool {
    *state.get() == AppState::Flight || scene.is_some()
}

/// The menu's scenes moved to another theater: the last one's scenery goes (`build_scenery`
/// lays out the new one's).
#[allow(clippy::too_many_arguments)]
fn switch_theater(
    mut commands: Commands,
    theater: Option<Res<Theater>>,
    mut last: Local<Option<String>>,
    (blocks, airfields, backlog, skin): (
        ResMut<Blocks>,
        ResMut<Airfields>,
        ResMut<SceneryBacklog>,
        ResMut<skin::Skin>,
    ),
) {
    let id = theater.map(|t| t.id.clone());
    if *last == id {
        return;
    }
    if last.is_some() {
        cleanup(commands.reborrow(), blocks, airfields, backlog);
        skin::cleanup(commands, skin);
    }
    *last = id;
}

/// The layout cache's key of a theater: the classic flat terrain's layout (its towns and roads
/// are laid out without the hills) is another.
fn layout_key(id: &str) -> String {
    if stealth_host::theater::classic_terrain() { format!("{id}/classic") } else { id.into() }
}

impl LayoutCache {
    /// Keeps the layouts being made once they are there.
    fn collect(&mut self) {
        let mut i = 0;
        while i < self.making.len() {
            if let Some(layout) = bevy::tasks::futures::check_ready(&mut self.making[i].1) {
                let (k, _) = self.making.swap_remove(i);
                self.keep(k, layout);
            } else {
                i += 1;
            }
        }
    }

    /// Keeps a layout (the oldest one goes past `LAYOUTS_KEPT`).
    fn keep(&mut self, key: String, layout: Layout) {
        self.done.retain(|(k, _)| *k != key);
        self.done.push((key, layout));
        if self.done.len() > LAYOUTS_KEPT {
            self.done.remove(0);
        }
    }

    /// A kept layout (now the latest).
    fn get(&mut self, key: &str) -> Option<Layout> {
        let i = self.done.iter().position(|(k, _)| k == key)?;
        let entry = self.done.remove(i);
        let l = entry.1.clone();
        self.done.push(entry);
        Some(l)
    }

    /// The layout of this theater is being made.
    pub fn making(&self, id: &str) -> bool {
        let key = layout_key(id);
        self.making.iter().any(|(k, _)| *k == key)
    }

    /// The layout of this theater is kept or being made.
    pub fn has(&self, id: &str) -> bool {
        let key = layout_key(id);
        self.making(id) || self.done.iter().any(|(k, _)| *k == key)
    }

    /// The layout of a theater: the kept one, or made now.
    fn get_or_make(&mut self, key: &str, source: impl FnOnce() -> LayoutSource) -> Layout {
        match self.get(key) {
            Some(l) => l,
            None => {
                let l = source().build();
                self.keep(key.to_string(), l.clone());
                l
            }
        }
    }
}

/// What the map pictures show of the scenery (metres, x east, y north): the towns (centre,
/// radius), their streets and the roads between them.
#[derive(Default)]
pub struct MapScenery {
    pub towns: Vec<(DVec2, f64)>,
    pub roads: Vec<Vec<DVec2>>,
    pub streets: Vec<Vec<DVec2>>,
    /// Wooded or not, per cell of an n x n grid over the theater (row 0 north).
    pub forest: Vec<bool>,
}

/// The scenery layout of a theater for its map picture (the same one the flight builds, kept in
/// `cache`; empty for the theaters without towns).
pub fn map_scenery(
    theater: &Theater,
    assets: &ModelAssets,
    files: &HashMap<String, Handle<Gltf>>,
    day: &crate::palette::VgaPalette,
    n: usize,
    cache: &mut LayoutCache,
) -> MapScenery {
    let Some(style) = style::Style::for_theater(&theater.id, theater.index) else {
        return MapScenery::default();
    };
    let layout = cache.get_or_make(&layout_key(&theater.id), || {
        LayoutSource::gather(
            theater,
            &ShapeHandles::for_map(theater, assets, files),
            assets,
            files,
            day,
        )
    });
    let (ground, net) = (&layout.ground, &layout.net);
    let mut out = MapScenery::default();
    for r in &net.roads {
        match r.kind {
            network::RoadKind::Street => out.streets.push(r.pts.clone()),
            _ => out.roads.push(r.pts.clone()),
        }
    }
    out.towns = net.towns.iter().map(|t| (t.c, t.r)).collect();
    // Woods where the flight's trees grow densely (see content::trees).
    let cell = crate::world::theater_m() / n as f64;
    out.forest = (0..n * n)
        .map(|i| {
            let p =
                DVec2::new(((i % n) as f64 + 0.5) * cell, ((n - 1 - i / n) as f64 + 0.5) * cell);
            match ground.map_cover(p) {
                Some(true) => true,
                Some(false) => network::noise(style.seed, p, 1600.0) > style.forest + 0.05,
                None => false,
            }
        })
        .collect();
    out
}

fn cleanup(
    mut commands: Commands,
    mut blocks: ResMut<Blocks>,
    mut airfields: ResMut<Airfields>,
    mut backlog: ResMut<SceneryBacklog>,
) {
    backlog.0 = None;
    airfields.spawned = false;
    let pads: Vec<Entity> = airfields.pads.drain(..).map(|(_, e)| e).collect();
    for e in blocks.0.drain().map(|(_, e)| e).chain(airfields.roots.drain(..)).chain(pads) {
        commands.entity(e).try_despawn();
    }
    commands.remove_resource::<Scenery>();
    commands.insert_resource(PapiSites::default());
}

#[allow(clippy::too_many_arguments)]
fn stream_blocks(
    mut commands: Commands,
    scenery: Res<Scenery>,
    detail: Res<DetailLevel>,
    budget: Res<budget::SceneryBudget>,
    settings: Res<crate::settings::Settings>,
    palette: Res<Palette>,
    anchor: Query<&WorldPos, With<WorldAnchor>>,
    sites: Res<crate::world::StreamSites>,
    mut blocks: ResMut<Blocks>,
    mut backlog: ResMut<SceneryBacklog>,
    mut built_now: ResMut<budget::BlocksBuilt>,
    mut meshes: ResMut<Assets<Mesh>>,
    (theater, mission): (Option<Res<Theater>>, Option<Res<crate::mission::ActiveMission>>),
    mut glowing: Local<Option<(bool, bool)>>,
) {
    built_now.0 = 0;
    let Ok(anchor) = anchor.single() else { return };
    let ranges = budget.scenery_ranges(&settings);
    // The lights tier as glowing lamps (`Effects::city_lights`), the towers' LED accents among
    // them only in the modern era: switching either rebuilds it.
    let glow = crate::palette_material::city_lights(&settings);
    let era = mission.map_or(Era::Native, |m| m.0.settings.era);
    let accents = theater.is_some_and(|t| era.in_theater(&t.id) == Era::Modern);
    if glowing.replace((glow, accents)).is_some_and(|was| was != (glow, accents)) {
        blocks.0.retain(|&(tier, _, _), e| {
            if tier == Tier::Lights {
                commands.entity(*e).try_despawn();
            }
            tier != Tier::Lights
        });
    }
    // Alt-D: detail 2 drops the trees, detail 0 and 1 all extra scenery.
    let fields = detail.0 >= 2 && scenery.style.as_ref().is_some_and(|s| s.farmland.is_some());
    let lights = detail.0 >= 2 && scenery.style.is_some() && palette.lights_on();
    let groups: &[&Group] = match (scenery.style.is_some(), detail.0) {
        (false, _) | (_, 0..=1) => &[],
        (_, 2) => &[&TOWNS],
        _ => &[&TOWNS, &TREES],
    };
    let ground = |p: DVec3| {
        let (east, north, _) = bevy_to_wu(p);
        DVec2::new(east, north) * WU
    };
    let centre = |bx: i32, by: i32, size: f64| (DVec2::new(bx as f64, by as f64) + 0.5) * size;
    // Blocks of `size` within `r` of `eye` (by their centres' distance).
    let around = |eye: DVec2, r: f64, size: f64, visit: &mut dyn FnMut(i32, i32, f64)| {
        let (lo, hi) =
            (((eye - r) / size).floor().as_ivec2(), ((eye + r) / size).floor().as_ivec2());
        for by in lo.y..=hi.y {
            for bx in lo.x..=hi.x {
                let d = centre(bx, by, size).distance(eye);
                if d < r + size * 0.5 {
                    visit(bx, by, d);
                }
            }
        }
    };
    // Near blocks: per group and block, the innermost tier any eye wants and the distance from
    // the nearest eye.
    let mut near: HashMap<(usize, i32, i32), (usize, f64)> = HashMap::new();
    let mut wanted: HashMap<(Tier, i32, i32), f64> = HashMap::new();
    let (anchor, others) = (ground(sites.eye(anchor.0)), sites.others(anchor.0));
    // The place the view will be next (the menu's next scene) is built like the viewpoint's,
    // after it (`LATER` further away, in the order of building).
    let ahead = sites.ahead.map(ground);
    let eyes = std::iter::once((anchor, f64::MAX, 0.0))
        .chain(others.map(|p| (ground(p), SITE_RADIUS, 0.0)))
        .chain(ahead.map(|p| (p, f64::MAX, LATER)));
    for (eye, max_r, later) in eyes {
        for (gi, group) in groups.iter().enumerate() {
            let outer = ranges.radius(*group.near.last().unwrap()).min(max_r);
            around(eye, outer, BLOCK, &mut |bx, by, d| {
                let ti = group
                    .near
                    .iter()
                    .position(|&t| d < ranges.radius(t).min(max_r) + BLOCK * 0.5)
                    .unwrap_or(group.near.len() - 1);
                let e = near.entry((gi, bx, by)).or_insert((ti, d + later));
                *e = (e.0.min(ti), e.1.min(d + later));
            });
        }
        if fields {
            let r = ranges.radius(Tier::Fields).min(max_r);
            around(eye, r, Tier::Fields.block_size(), &mut |bx, by, d| {
                let w = wanted.entry((Tier::Fields, bx, by)).or_insert(d + later);
                *w = w.min(d + later);
            });
        }
        if lights {
            let r = ranges.radius(Tier::Lights).min(max_r);
            around(eye, r, Tier::Lights.block_size(), &mut |bx, by, d| {
                let w = wanted.entry((Tier::Lights, bx, by)).or_insert(d + later);
                *w = w.min(d + later);
            });
        }
    }
    // The coarse tiers around the main eye; a coarse block with a near quarter is filled up
    // with near blocks of the outer tier.
    for (eye, later) in std::iter::once((anchor, 0.0)).chain(ahead.map(|p| (p, LATER))) {
        for (gi, group) in groups.iter().enumerate() {
            let r = ranges.radius(group.coarse);
            let outer = group.near.len() - 1;
            around(eye, r, COARSE_BLOCK, &mut |cx, cy, d| {
                let quarters =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| (cx * 2 + i, cy * 2 + j));
                if !quarters.iter().any(|&(bx, by)| near.contains_key(&(gi, bx, by))) {
                    let w = wanted.entry((group.coarse, cx, cy)).or_insert(d + later);
                    *w = w.min(d + later);
                    return;
                }
                for (bx, by) in quarters {
                    let d = centre(bx, by, BLOCK).distance(eye) + later;
                    near.entry((gi, bx, by)).or_insert((outer, d));
                }
            });
        }
    }
    for ((gi, bx, by), (ti, d)) in near {
        wanted.insert((groups[gi].near[ti], bx, by), d);
    }
    let mut gone = 0;
    let built: std::collections::HashSet<(Tier, i32, i32)> = blocks.0.keys().copied().collect();
    let pending = |k: &(Tier, i32, i32)| wanted.contains_key(k) && !built.contains(k);
    blocks.0.retain(|&(tier, bx, by), e| {
        // A block whose ground another tier of its group takes over stays until that is built,
        // so nothing blinks.
        let waiting = group_of(tier).is_some_and(|g| {
            if tier == g.coarse {
                let quarters =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| (bx * 2 + i, by * 2 + j));
                g.near.iter().any(|&t| quarters.iter().any(|&(x, y)| pending(&(t, x, y))))
            } else {
                g.near.iter().any(|&t| t != tier && pending(&(t, bx, by)))
                    || pending(&(g.coarse, bx.div_euclid(2), by.div_euclid(2)))
            }
        });
        // (With a place ahead, the menu's scenes: what the view left goes a few a frame.)
        let keep = waiting
            || wanted.contains_key(&(tier, bx, by))
            || (ahead.is_some() && gone >= AHEAD_BLOCKS);
        if !keep {
            gone += 1;
            commands.entity(*e).try_despawn();
        }
        keep
    });
    let mut wanted: Vec<_> = wanted
        .into_iter()
        .filter(|(k, _)| !blocks.0.contains_key(k))
        .map(|(k, d)| (d, k))
        .collect();
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let start = bevy::platform::time::Instant::now();
    let mut n = 0;
    for &(d, key @ (tier, bx, by)) in &wanted {
        // The place ahead's: one a frame, in a frame that built none of the view's.
        if n > 0 && (start.elapsed() >= BUILD_TIME || d >= LATER) {
            break;
        }
        n += 1;
        let geom = if tier == Tier::Lights && glow {
            content::build_lights(&scenery, bx, by, ranges.glow * glow_share(), accents)
        } else {
            content::build(&scenery, bx, by, tier, ranges.houses, ranges.trees)
        };
        let c = centre(bx, by, tier.block_size());
        let e = spawn_block(
            &mut commands,
            &mut meshes,
            &palette,
            geom,
            DVec3::new(c.x, 0.0, -c.y),
            tier,
            0,
        );
        blocks.0.insert(key, e);
    }
    backlog.0 = Some(wanted.len() - n);
    built_now.0 = n as u32;
}

/// Share of the towns' optional glowing lamps at full detail: fewer on the low-power builds
/// (`HEAVY_EFFECTS_OFF`); `SM89_CITY_LIGHTS=<share>` sets it (0..1).
fn glow_share() -> f64 {
    static SHARE: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *SHARE.get_or_init(|| {
        std::env::var("SM89_CITY_LIGHTS")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .map(|v| v.clamp(0.0, 1.0))
            .unwrap_or(if crate::effects::HEAVY_EFFECTS_OFF { GLOW_SHARE_LOW_POWER } else { 1.0 })
    })
}

/// `glow_share` on the Steam Frame and Android.
const GLOW_SHARE_LOW_POWER: f64 = 0.6;

fn mesh(topology: PrimitiveTopology, pos: Vec<Vec3>) -> Mesh {
    Mesh::new(topology, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
}

/// Model colour of each vertex of a mesh of several colours (with its detail bits,
/// `geom::FURROW_X`), for its colour words to follow the palette's remap (the detail level).
#[derive(Component)]
struct VertexColours(Vec<u32>);

/// A vertex's colour word: its colour byte's, and its detail bits.
fn vertex_word(palette: &Palette, c: u32) -> u32 {
    palette.word(c as u8) as u32 | geom::detail_word(c)
}

/// Triangles of several colours as one mesh, drawn with `Palette::per_vertex`, in colour order.
fn multicolour_mesh<K: Copy + Into<u32>>(
    palette: &Palette,
    tris: std::collections::BTreeMap<K, Vec<Vec3>>,
) -> Option<(Mesh, VertexColours)> {
    let n = tris.values().map(Vec::len).sum();
    if n == 0 {
        return None;
    }
    let (mut pos, mut colours) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for (c, t) in tris {
        colours.resize(colours.len() + t.len(), c.into());
        pos.extend(t);
    }
    let words: Vec<u32> = colours.iter().map(|&c| vertex_word(palette, c)).collect();
    let m = mesh(PrimitiveTopology::TriangleList, pos)
        .with_inserted_attribute(ATTRIBUTE_PALETTE_WORD, words);
    Some((m, VertexColours(colours)))
}

/// The colour words of the meshes of several colours after the palette's remap changed.
fn remap_vertex_words(
    palette: Res<Palette>,
    mut remap: Local<Option<usize>>,
    blocks: Query<(&Mesh3d, &VertexColours)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if remap.replace(palette.remap).is_none_or(|r| r == palette.remap) {
        return;
    }
    for (m, colours) in &blocks {
        if let Some(mut mesh) = meshes.get_mut(&m.0) {
            let words: Vec<u32> = colours.0.iter().map(|&c| vertex_word(&palette, c)).collect();
            mesh.insert_attribute(ATTRIBUTE_PALETTE_WORD, words);
        }
    }
}

fn spawn_block(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &Palette,
    geom: Geom,
    origin: DVec3,
    tier: Tier,
    lamp_tag: u32,
) -> Entity {
    let root = commands
        .spawn((SceneryBlock, WorldPos(origin), Transform::default(), Visibility::default()))
        .id();
    let children = spawn_geom(commands, meshes, palette, geom, tier, lamp_tag);
    commands.entity(root).add_children(&children);
    root
}

/// The tree tiers' haze (`mesh_tag`): none within 2 km, two steps of the ramp where the
/// distant tier ends in clear air (6 km), more in poor visibility.
const TREE_HAZE: u32 = mesh_tag(2, 2, false);

/// The meshes of a block's geometry (block-local positions); `lamp_tag` adds mesh tag bits to
/// its lamps (`TAG_DOT_NEAR`).
fn spawn_geom(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &Palette,
    geom: Geom,
    tier: Tier,
    lamp_tag: u32,
) -> Vec<Entity> {
    // Haze like the theater's LOD1 objects, starting a little further out (whole blocks share
    // their centre's haze level); farmland is ground and hazes like the coarse terrain levels.
    // The coarse tiers' blocks are too big to share one haze level: theirs is per vertex.
    // Trees haze a quarter as fast (`TREE_HAZE`): the haze pales a colour towards its ramp's
    // light grey, and at the buildings' rate the far woods stood nearly white (white where the
    // sun lit them) on ground that had not paled at all.
    let tag = MeshTag(match tier {
        Tier::Fields => mesh_tag(3, 4, false),
        Tier::Main | Tier::Lights => mesh_tag(1, 6, false),
        Tier::Town => mesh_tag(1, 6, false) | TAG_VERTEX_HAZE,
        Tier::Distant => TREE_HAZE | TAG_VERTEX_HAZE,
        Tier::Detail | Tier::Far => TREE_HAZE,
    });
    let mut children = Vec::new();
    // Buildings and structures (main tier) are warm in the FLIR picture, trees are not.
    let solid_tag = if matches!(tier, Tier::Main | Tier::Town) {
        MeshTag(tag.0 | TAG_WARM)
    } else {
        tag.clone()
    };
    // All colours of the solid and of the flat geometry in one mesh each, the colour words per
    // vertex: a block of a dozen colours was a dozen draws of a few triangles each, and the
    // draws, not the triangles, were the Steam Frame's cost. (Colour after colour as before:
    // where flat surfaces overlap, the later colour still wins.)
    if let Some(m) = multicolour_mesh(palette, geom.solid) {
        let e = commands
            .spawn((
                Mesh3d(meshes.add(m.0)),
                MeshMaterial3d(palette.per_vertex.clone()),
                m.1,
                solid_tag.clone(),
            ))
            .id();
        // Distant trees and towns stay out of the shadow maps.
        if matches!(tier, Tier::Far | Tier::Distant | Tier::Town) {
            commands.entity(e).insert(bevy::light::NotShadowCaster);
        }
        children.push(e);
    }
    if let Some(m) = multicolour_mesh(palette, geom.flat) {
        let e = commands
            .spawn((
                Mesh3d(meshes.add(m.0)),
                MeshMaterial3d(palette.per_vertex.clone()),
                m.1,
                tag.clone(),
                crate::flight::ground::DrivingSurface::default(),
                bevy::light::NotShadowCaster,
            ))
            .id();
        // The farmland's fields are drawn on the hills by the skin.
        if tier == Tier::Fields {
            commands.entity(e).insert(skin::FlatGround::default());
        }
        children.push(e);
    }
    for ((priority, c), lines) in geom.lines {
        children.push(
            commands
                .spawn((
                    Mesh3d(meshes.add(mesh(PrimitiveTopology::LineList, lines))),
                    MeshMaterial3d(palette.line_material(c)),
                    MeshTag(tag.0 | projection::tag(priority)),
                    bevy::light::NotShadowCaster,
                ))
                .id(),
        );
    }
    // Not with TAG_VERTEX_HAZE: its bit is in the dot size field (dots haze per dot anyway).
    let dot_tag = (tag.0 & !TAG_VERTEX_HAZE) | TAG_DOT;
    let dots = (bevy::light::NotShadowCaster, Visibility::Hidden);
    // All lamps of the block in one mesh with per-vertex colours, so they keep their drawing
    // order (dots don't write depth: the later of two overlapping lamps is on top, e.g. a mast's
    // red beacon over its flood lamp).
    if let Some(&(first, _)) = geom.lamps.first() {
        let (colours, points): (Vec<u8>, Vec<Vec3>) = geom.lamps.into_iter().unzip();
        let m = meshes.add(dot_batch_coloured(&points, &colours));
        let radius = points.iter().map(|p| p.length()).fold(0.0, f32::max);
        children.push(
            commands
                .spawn((
                    Mesh3d(m),
                    MeshMaterial3d(palette.line_material(first)),
                    dots.clone(),
                    MeshTag(dot_tag | lamp_tag),
                    LampBatch { points, colours, radius },
                ))
                .id(),
        );
    }
    // The towns' glowing lamps: added to what is behind them, in any order.
    if !geom.glow.is_empty() {
        let (words, points): (Vec<u32>, Vec<Vec3>) = geom.glow.into_iter().unzip();
        let m = meshes.add(dot_batch_words(&points, &words));
        let radius = points.iter().map(|p| p.length()).fold(0.0, f32::max);
        let colours = words.iter().map(|w| *w as u8).collect();
        children.push(
            commands
                .spawn((
                    Mesh3d(m),
                    MeshMaterial3d(palette.line_material(content::LAMP)),
                    dots.clone(),
                    MeshTag(dot_tag | lamp_tag),
                    LampBatch { points, colours, radius },
                    Glow,
                ))
                .id(),
        );
    }
    for (phase, points) in geom.strobes {
        let m = meshes.add(dot_batch(&points));
        children.push(
            commands
                .spawn((
                    Mesh3d(m),
                    MeshMaterial3d(palette.line_material(airfield::STROBE)),
                    dots.clone(),
                    MeshTag(dot_tag | dot_size_tenths(STROBE_DOT_TENTHS)),
                    Strobe(phase),
                ))
                .id(),
        );
    }
    children
}

/// Lamps come on with the palette's lights (sky dark enough); the approach flashers run
/// their sequence twice a second.
fn lamps_at_night(
    time: Res<Time>,
    palette: Res<Palette>,
    mut lamps: Query<&mut Visibility, (With<LampBatch>, Without<Strobe>)>,
    mut strobes: Query<(&Strobe, &mut Visibility), Without<LampBatch>>,
) {
    let on = palette.lights_on();
    let v = if on { Visibility::Inherited } else { Visibility::Hidden };
    for mut vis in &mut lamps {
        vis.set_if_neq(v);
    }
    let step = (time.elapsed_secs() * 2.0 * airfield::STROBE_PHASES as f32) as usize
        % airfield::STROBE_PHASES;
    for (s, mut vis) in &mut strobes {
        vis.set_if_neq(if on && s.0 == step { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Hands the apron parking spots to the combat simulation, which parks its base traffic there.
fn share_parking(scenery: Res<Scenery>, combat: Option<ResMut<crate::combat::Combat>>) {
    let Some(mut combat) = combat else { return };
    if combat.sim.has_parking() {
        return;
    }
    let wu = crate::world::WU;
    let spots: Vec<(i32, i32, i32)> = scenery
        .airfields
        .iter()
        .flat_map(|a| &a.parking)
        .map(|&(p, d)| {
            let heading =
                (d.x.atan2(d.y) / std::f64::consts::TAU * 65536.0).round() as i32 & 0xFFFF;
            ((p.x / wu).round() as i32, 0x100000 - (p.y / wu).round() as i32, heading)
        })
        .collect();
    if !spots.is_empty() {
        combat.sim.set_parking(spots);
    }
}

/// Room a ground unit needs (metres from its centre).
const UNIT_ROOM: f64 = 6.0;
/// How far a unit moves to find room (map units).
const UNIT_SEARCH: i32 = 16;

/// Keeps the air defence units out of the scenery: one placed (or moved by the campaign) in a
/// building, a tree or the water moves to the nearest free map point with room. Not on a client,
/// which gets the host's positions.
fn clear_units(
    scenery: Res<Scenery>,
    combat: Option<ResMut<crate::combat::Combat>>,
    link: Option<Res<crate::net::NetLink>>,
    mut seen: Local<Vec<(i32, i32)>>,
) {
    let Some(mut combat) = combat else { return };
    if link.as_deref().is_some_and(|l| l.is_client()) {
        return;
    }
    let units = combat.sim.units();
    if units.len() == seen.len() && units.iter().zip(seen.iter()).all(|(u, &s)| (u.x, u.y) == s) {
        return;
    }
    // A convoy's vehicles drive where the route takes them.
    let moving: Vec<bool> = (0..units.len()).map(|k| combat.sim.unit_moving(k)).collect();
    let units = combat.sim.units_mut();
    let mut taken: std::collections::HashSet<(i32, i32)> =
        units.iter().filter(|u| !u.destroyed).map(|u| (u.x, u.y)).collect();
    for (i, u) in units.iter_mut().enumerate() {
        if u.destroyed || moving[i] || seen.get(i) == Some(&(u.x, u.y)) {
            continue;
        }
        let m = stealth_sim::aaa::M_PER_MAP;
        let room = |x: i32, y: i32| {
            let p = DVec2::new((x as f64 + 0.5) * m, (0x8000 as f64 - y as f64 - 0.5) * m);
            scenery.unit_clear(p, UNIT_ROOM)
        };
        if room(u.x, u.y) {
            continue;
        }
        // The nearest free point with room, ring by ring.
        let spot = (1..=UNIT_SEARCH).find_map(|d| {
            let mut ring: Vec<(i32, i32)> = (-d..=d)
                .flat_map(|dy| (-d..=d).map(move |dx| (dx, dy)))
                .filter(|&(dx, dy)| dx.abs().max(dy.abs()) == d)
                .collect();
            ring.sort_by_key(|&(dx, dy)| dx * dx + dy * dy);
            ring.into_iter()
                .map(|(dx, dy)| ((u.x + dx).clamp(0x40, 0x7FC0), (u.y + dy).clamp(0x40, 0x7FC0)))
                .find(|&(x, y)| !taken.contains(&(x, y)) && room(x, y))
        });
        if let Some(at) = spot {
            taken.remove(&(u.x, u.y));
            taken.insert(at);
            // A vehicle standing still moves with its fine position.
            if let Some(f) = u.fine.as_mut() {
                f.e += (at.0 - u.x) as f64 * m;
                f.n -= (at.1 - u.y) as f64 * m;
            }
            (u.x, u.y) = at;
        }
    }
    *seen = units.iter().map(|u| (u.x, u.y)).collect();
}

/// No trees round a friendly Patriot battery (its radar, launchers and the console's shelter
/// behind the radar, `station`) or a Gepard (metres).
const AIR_DEFENCE_CLEARING: f64 = 45.0;

/// No trees or buildings round a placed SAM battery's radar and its ring of launchers, 125 m
/// out (metres).
const SAM_SITE_CLEARING: f64 = 165.0;

/// No trees or buildings round a new air defence site's helipad and the unit beside it
/// (metres).
const DEPLOYMENT_CLEARING: f64 = 90.0;

/// A campaign map point (x east, y south) in metres east, north.
pub fn map_metres(x: i32, y: i32) -> DVec2 {
    let m = stealth_sim::aaa::M_PER_MAP;
    DVec2::new((x as f64 + 0.5) * m, (0x8000 as f64 - y as f64 - 0.5) * m)
}

/// The friendly air defence, the helipads of its new sites and the mission's special targets
/// (`world::special_clearings`) stand in clearings: the trees and
/// buildings there go (the tree blocks are built again when the clearings change, at the start
/// and when units or sites come or move; the town blocks a changed clearing touches too). The
/// strategic facilities' grounds are level, as the simulation's (`Sim::level_structures`), and
/// the special targets' yards, in the drawn ground only.
#[allow(clippy::too_many_arguments)]
fn clear_air_defence(
    mut commands: Commands,
    mut scenery: ResMut<Scenery>,
    theater: Option<ResMut<Theater>>,
    mut lifted: Query<&mut WorldPos, With<crate::world::OnHills>>,
    combat: Option<Res<crate::combat::Combat>>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut blocks: ResMut<Blocks>,
) {
    let (Some(combat), Some(mut theater)) = (combat, theater) else { return };
    let sim = &combat.sim;
    let targets: Vec<(DVec2, f64)> = mission
        .iter()
        .flat_map(|m| crate::world::special_clearings(&m.0))
        .map(|(x, y, r)| (map_metres(x, y), r))
        .collect();
    let mut grounds = sim.structure_grounds();
    grounds.extend(targets.iter().map(|&(p, r)| (p.x, p.y, r)));
    if grounds != scenery.structures {
        let pads: Vec<(f64, f64, f64)> =
            scenery.pads.iter().chain(&grounds).chain(&scenery.structures).copied().collect();
        let all: Vec<(f64, f64, f64)> = scenery.pads.iter().chain(&grounds).copied().collect();
        let hills = scenery.hills.with_pads(&all);
        // The objects standing on the old ground move to the new.
        for mut p in &mut lifted {
            let (e, n) = (p.0.x, -p.0.z);
            p.0.y += (hills.ground_m(e, n) - theater.hills.ground_m(e, n)) as f64;
        }
        theater.hills = hills.clone();
        scenery.hills = hills;
        scenery.hills_gen += 1;
        // The trees and buildings round the grounds come and went stand on the new ground.
        let reach = stealth_sim::hills::PAD_MARGIN + stealth_sim::hills::PAD_BLEND;
        let moved: Vec<(DVec2, f64)> = pads[scenery.pads.len()..]
            .iter()
            .map(|&(e, n, r)| (DVec2::new(e, n), r + reach))
            .collect();
        scenery.structures = grounds;
        rebuild_towns(&mut commands, &mut blocks, &moved, true);
    }
    let m = stealth_sim::aaa::M_PER_MAP;
    let pads = campaign.iter().flat_map(|c| &c.state().deployments).map(|d| {
        let at = map_metres(d.x, d.y - stealth_campaign::tuning::DEPLOY_UNIT_OFFSET / 2);
        (at, DEPLOYMENT_CLEARING)
    });
    let want: Vec<(DVec2, f64)> = (0..sim.units().len())
        .filter(|&k| {
            let u = &sim.units()[k];
            // (Either side's strategic facilities stand on their own ground too.)
            u.kind.structure()
                || u.kind.sam_site().is_some()
                || sim.aaa_blue(k)
                    && !sim.unit_moving(k)
                    && (u.kind.battery().is_some() || stealth_sim::station::mannable(u.kind))
        })
        .map(|k| {
            let u = &sim.units()[k];
            let p = DVec2::new((u.x as f64 + 0.5) * m, (0x8000 as f64 - u.y as f64 - 0.5) * m);
            let site = u.kind.sam_site().map(|_| SAM_SITE_CLEARING);
            (p, u.kind.grounds_m().or(site).unwrap_or(AIR_DEFENCE_CLEARING))
        })
        .chain(pads)
        .chain(targets)
        .collect();
    if want == scenery.clearings {
        return;
    }
    let changed: Vec<(DVec2, f64)> = want
        .iter()
        .filter(|c| !scenery.clearings.contains(c))
        .chain(scenery.clearings.iter().filter(|c| !want.contains(c)))
        .copied()
        .collect();
    scenery.clearings = want;
    rebuild_towns(&mut commands, &mut blocks, &changed, true);
}

/// The town blocks and their lights a changed circle (metres east, north; radius) touches go,
/// to be built again (and every tree block with `trees`).
fn rebuild_towns(
    commands: &mut Commands,
    blocks: &mut Blocks,
    changed: &[(DVec2, f64)],
    trees: bool,
) {
    blocks.0.retain(|&(tier, bx, by), e| {
        let gone = match group_of(tier) {
            Some(g) if std::ptr::eq(g, &TREES) => trees,
            // The buildings and their independently streamed lights where a circle changed.
            g if tier == Tier::Lights || g.is_some_and(|g| std::ptr::eq(g, &TOWNS)) => {
                let size = tier.block_size();
                let min = DVec2::new(bx as f64, by as f64) * size;
                changed.iter().any(|&(c, r)| {
                    let near = c.clamp(min, min + DVec2::splat(size));
                    near.distance_squared(c) < r * r
                })
            }
            _ => false,
        };
        if gone {
            commands.entity(*e).try_despawn();
        }
        !gone
    });
}

/// A campaign's towns whose region's power plant is destroyed are dark: their street lamps and
/// windows go out (their blocks are built again when that changes).
fn black_out_towns(
    mut commands: Commands,
    mut scenery: ResMut<Scenery>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mut blocks: ResMut<Blocks>,
    mut every: Local<u32>,
) {
    // (A look every half second or so is soon enough.)
    *every = (*every + 1) % 30;
    if *every != 0 {
        return;
    }
    let towns = scenery.towns();
    let want: Vec<(DVec2, f64)> = campaign
        .iter()
        .flat_map(|c| c.state().dark_cities())
        .map(|(x, y)| {
            let at = map_metres(x, y);
            // The town there, a little beyond its edge (else a few kilometres about the city).
            let town = towns.iter().filter(|t| t.0.distance(at) < t.1 + 2000.0);
            let town = town.min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)));
            town.map_or((at, BLACKOUT_RADIUS), |t| (t.0, t.1 * 1.25))
        })
        .collect();
    if want == scenery.blackouts {
        return;
    }
    let changed: Vec<(DVec2, f64)> = want
        .iter()
        .filter(|c| !scenery.blackouts.contains(c))
        .chain(scenery.blackouts.iter().filter(|c| !want.contains(c)))
        .copied()
        .collect();
    scenery.blackouts = want;
    rebuild_towns(&mut commands, &mut blocks, &changed, false);
}

/// The blackout (m) about a dark city with no generated town to go by.
const BLACKOUT_RADIUS: f64 = 3000.0;

/// The helipads of the new air defence sites (the campaign's: a client's copy has them too),
/// built when a site is designated and gone with it.
fn deployment_pads(
    mut commands: Commands,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut airfields: ResMut<Airfields>,
    scenery: Res<Scenery>,
) {
    // Built, the site's unit stands there and its helipad is gone.
    let want: Vec<(i32, i32)> = campaign
        .iter()
        .flat_map(|c| &c.state().deployments)
        .filter(|d| !d.built)
        .map(|d| (d.x, d.y))
        .collect();
    airfields.pads.retain(|(at, e)| {
        let keep = want.contains(at);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    for at in want {
        if airfields.pads.iter().any(|(p, _)| *p == at) {
            continue;
        }
        let c = map_metres(at.0, at.1);
        let mut geom = geom::Geom::default();
        let frame = content::Frame::around(c);
        airfield::helipad(&mut geom, &frame, c, DVec2::Y);
        // On the rolling hills there.
        content::drape(&scenery.hills, &frame, &mut geom);
        let e = spawn_block(
            &mut commands,
            &mut meshes,
            &palette,
            geom,
            DVec3::new(c.x, 0.0, -c.y),
            Tier::Main,
            TAG_DOT_NEAR,
        );
        airfields.pads.push((at, e));
    }
}

/// Builds the airfields once, then makes them follow the scenery setting (and Alt-D detail 0
/// hides them).
#[allow(clippy::too_many_arguments)]
fn airfields(
    mut commands: Commands,
    scenery: Res<Scenery>,
    detail: Res<DetailLevel>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut airfields: ResMut<Airfields>,
    mut vis: Query<&mut Visibility, With<SceneryBlock>>,
) {
    if !airfields.spawned {
        airfields.spawned = true;
        for a in scenery.airfields.iter() {
            let c = a.runway.c;
            let mut geom = airfield::build(a);
            let papi = std::mem::take(&mut geom.papi);
            // The airfield's own lamps reach less far than the approach lighting.
            let e = spawn_block(
                &mut commands,
                &mut meshes,
                &palette,
                geom,
                DVec3::new(c.x, 0.0, -c.y),
                Tier::Main,
                TAG_DOT_NEAR,
            );
            for end in [-1.0, 1.0] {
                let (geom, toward) = airfield::approach_lights(a, end);
                let children =
                    spawn_geom(&mut commands, &mut meshes, &palette, geom, Tier::Main, 0);
                let side = commands
                    .spawn((ApproachSide(toward), Transform::default(), Visibility::Hidden))
                    .add_children(&children)
                    .id();
                commands.entity(e).add_child(side);
            }
            for l in papi {
                let light = commands
                    .spawn((
                        Mesh3d(meshes.add(dot_batch(&[Vec3::ZERO]))),
                        MeshMaterial3d(palette.line_material(airfield::PAPI_LOW)),
                        MeshTag(mesh_tag(1, 6, false) | TAG_DOT | dot_size_tenths(PAPI_DOT_TENTHS)),
                        Transform::from_translation(l.pos),
                        bevy::light::NotShadowCaster,
                        Papi { toward: l.toward, angle: l.angle },
                    ))
                    .id();
                commands.entity(e).add_child(light);
            }
            airfields.roots.push(e);
        }
    }
    let v = if detail.0 > 0 { Visibility::Inherited } else { Visibility::Hidden };
    for &e in &airfields.roots {
        if let Ok(mut vis) = vis.get_mut(e) {
            vis.set_if_neq(v);
        }
    }
}

/// Shows the approach lighting of the runway end on the main view's side of each runway.
#[allow(clippy::type_complexity)]
fn approach_sides(
    cameras: Query<
        (&Camera, &GlobalTransform),
        (With<Camera3d>, Without<crate::camera::OffscreenCamera>),
    >,
    mut sides: Query<(&ApproachSide, &GlobalTransform, &mut Visibility)>,
) {
    let Some((_, eye)) = cameras.iter().find(|(c, _)| c.is_active) else { return };
    let eye = eye.translation();
    for (side, tf, mut vis) in &mut sides {
        let seen = (eye - tf.translation()).dot(side.0) > 0.0;
        vis.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Hides the theater models' runway lights in the approach lighting areas (their centreline
/// lights would drown out the approach lights).
#[allow(clippy::type_complexity)]
fn clear_approaches(
    mut commands: Commands,
    scenery: Res<Scenery>,
    origin: Res<crate::world::FloatingOrigin>,
    dots: Query<
        (Entity, &GlobalTransform, &MeshTag),
        (With<crate::dots::DotLight>, Without<ApproachChecked>),
    >,
) {
    for (e, tf, tag) in &dots {
        // Not placed yet (transforms propagate after Update); aircraft lights move.
        if *tf == GlobalTransform::IDENTITY {
            continue;
        }
        let mut entity = commands.entity(e);
        entity.try_insert(ApproachChecked);
        if tag.0 & 7 == crate::palette_material::LEVEL_AIRCRAFT {
            continue;
        }
        let p = tf.translation().as_dvec3() + origin.origin;
        let ground = DVec2::new(p.x, -p.z);
        if scenery.airfields.iter().any(|a| airfield::in_approach(a, ground)) {
            entity.try_insert(Visibility::Hidden);
        }
    }
}

/// PAPI: each unit shows white when the main view is above its angle, red below; seen only
/// from the approach side. Day and night, like the real lights.
#[allow(clippy::type_complexity)]
fn papi_lights(
    palette: Res<Palette>,
    cameras: Query<
        (&Camera, &GlobalTransform),
        (With<Camera3d>, Without<crate::camera::OffscreenCamera>),
    >,
    mut lights: Query<(
        &Papi,
        &GlobalTransform,
        &mut MeshMaterial3d<crate::palette_material::PaletteMaterial>,
        &mut Visibility,
    )>,
) {
    // The main view (cockpit, external or free camera).
    let Some((_, eye)) = cameras.iter().find(|(c, _)| c.is_active) else { return };
    let eye = eye.translation();
    let (low, high) =
        (palette.line_material(airfield::PAPI_LOW), palette.line_material(airfield::PAPI_HIGH));
    for (papi, tf, mut material, mut vis) in &mut lights {
        let d = eye - tf.translation();
        let flat = Vec3::new(d.x, 0.0, d.z);
        let dist = flat.length();
        let seen =
            dist > 1.0 && dist < PAPI_RANGE && flat.dot(papi.toward) > dist * PAPI_COS_SPREAD;
        vis.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
        if seen {
            let want = if d.y.atan2(dist) > papi.angle { &high } else { &low };
            if material.0 != *want {
                material.0 = want.clone();
            }
        }
    }
}
