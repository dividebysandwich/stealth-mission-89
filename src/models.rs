//! Loading converted models (.glb, exported from the Blender master copies) and spawning them
//! with the shared palette materials or explicitly textured surfaces.
//!
//! Each .glb holds one model per root node (`<model>_lod<N>` naming for detail levels).
//! Triangles take their colour from the material name `pal_NNN`; line and dot primitives
//! from their node name (`..._lines_pal_NNN`, `..._dots_pal_NNN`).

use std::collections::HashMap;

use bevy::gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode};
use bevy::prelude::*;

use crate::palette::{Palette, index_from_name};
use crate::palette_material::{
    ATTRIBUTE_LIVERY, LEVEL_AIRCRAFT, PaletteMaterial, PaletteParams, TAG_HOT, TAG_WARM, mesh_tag,
};
use crate::scenery::projection;
use bevy::mesh::MeshTag;

/// Largest tile object counted as warm in the FLIR picture (metres across / high): buildings
/// and structures, not terrain.
const WARM_MAX_SIZE: f32 = 500.0;
const WARM_MAX_HEIGHT: f32 = 250.0;

pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ModelLibrary>()
            .init_resource::<ModelGlobals>()
            .add_systems(
                PostUpdate,
                (update_camera_distance, apply_model_state)
                    .chain()
                    .before(bevy::transform::TransformSystems::Propagate),
            )
            .add_systems(Update, flicker_exhaust);
    }
}

/// Per-instance state table read by conditional geometry and articulated parts
/// (the word array passed to the model renderer). Known slots: 1 = destroyed variant,
/// 10 = night lights on, 12 = aircraft navigation lights on, 16 = radar antenna angle,
/// 17 = rotor angle, 18/19/20 = aircraft anti-collision lights lit (`sim_render::anticollision`),
/// 21/22 = a swing wing's right and left outer wing swept back (`aircraft::WING_SLOTS`).
/// Angles use a 16-bit binary angle (0x10000 = 360 degrees).
#[derive(Component, Debug, Clone, Default)]
pub struct ModelState(pub [i16; 32]);

/// Global state slot values added to every model's own slots: the continuously turning angles
/// of slots 15/16 (radar antennas) and 17 (rotors), driven in flight.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ModelGlobals {
    pub angles: [i16; 3],
}

impl ModelGlobals {
    fn angle(&self, slot: usize) -> i16 {
        if (15..=17).contains(&slot) { self.angles[slot - 15] } else { 0 }
    }
}

/// Model attributes (`attr` byte: low 3 bits = size class, 0x10 = target).
#[derive(Component, Clone, Copy)]
#[allow(dead_code)] // for tools and future size-class haze
pub struct ModelInfo {
    pub attr: u8,
}

/// Distance from the main camera to the model origin, in model units (set every frame), and
/// the zoom-scaled distance from the tracking camera while it is live.
#[derive(Component, Default)]
pub struct CameraDistance {
    pub main: f32,
    pub track: Option<f32>,
}

/// One detail level of a model; shown while the camera distance is within `max_dist` and
/// beyond the previous level's.
#[derive(Component)]
pub struct LodLevel {
    pub root: Entity,
    pub level: u32,
    pub max_dist: f32,
}

/// Which views currently pick this detail level (set every frame). The level's `Visibility`
/// is on while either does; its meshes get render layers so each view draws only its own pick.
#[derive(Component, Default, Clone, Copy)]
pub struct LodShown {
    pub main: bool,
    pub track: bool,
}

/// A mesh inside a detail level (the `LodLevel` entity), whose render layers follow `LodShown`.
#[derive(Component)]
pub struct LodMesh(pub Entity);

/// Convex hull of a detail level from the model's plane list (Q14 normal, 32-bit d, model
/// units): a point is inside when `n·p + d < 0` for every plane.
#[derive(Component)]
pub struct CollisionHull {
    pub planes: Vec<[f32; 4]>,
    pub radius: f32,
    /// Refined mountain surface (terrain.rs), used instead of the planes: inside when below it.
    pub surface: Option<std::sync::Arc<Surface>>,
}

/// A refined mountain surface (model units): its triangles, indexed by a grid over the xz
/// plane.
pub struct Surface {
    pub tris: Vec<[Vec3; 3]>,
    min: Vec2,
    cell: f32,
    dim: usize,
    cells: Vec<Vec<u32>>,
}

impl Surface {
    pub fn new(tris: Vec<[Vec3; 3]>) -> Self {
        let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for v in tris.iter().flatten() {
            (min, max) = (min.min(v.xz()), max.max(v.xz()));
        }
        // About one triangle per cell, at most 64 x 64 cells.
        let dim = ((tris.len() as f32).sqrt().ceil() as usize).clamp(1, 64);
        let cell = ((max - min).max_element() / dim as f32).max(1e-3);
        let mut cells = vec![vec![]; dim * dim];
        let at = |p: Vec2| ((p - min) / cell).as_uvec2().min(UVec2::splat(dim as u32 - 1));
        for (i, t) in tris.iter().enumerate() {
            let lo = at(t[0].xz().min(t[1].xz()).min(t[2].xz()));
            let hi = at(t[0].xz().max(t[1].xz()).max(t[2].xz()));
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    cells[y as usize * dim + x as usize].push(i as u32);
                }
            }
        }
        Self { tris, min, cell, dim, cells }
    }

    /// The triangles that may lie over `q` (xz).
    fn over(&self, q: Vec2) -> impl Iterator<Item = &[Vec3; 3]> {
        let c = ((q - self.min) / self.cell).floor();
        let inside = c.x >= 0.0 && c.y >= 0.0 && c.x < self.dim as f32 && c.y < self.dim as f32;
        let ids =
            if inside { &self.cells[c.y as usize * self.dim + c.x as usize][..] } else { &[] };
        ids.iter().map(|&i| &self.tris[i as usize])
    }
}

impl CollisionHull {
    pub fn contains(&self, p: Vec3) -> bool {
        if p.length() > self.radius + 1.0 {
            return false;
        }
        if let Some(surface) = &self.surface {
            return p.y >= 0.0 && surface.over(p.xz()).any(|t| below(t, p));
        }
        self.planes.iter().all(|n| n[0] * p.x + n[1] * p.y + n[2] * p.z + n[3] < 0.0)
    }

    /// The highest point inside along the line `o + t * up` (model units, `up` the world's up
    /// in model space): the largest such `t`, None if the line misses.
    pub fn top(&self, o: Vec3, up: Vec3) -> Option<f32> {
        if let Some(surface) = &self.surface {
            // The surface is a height field over the model's xz plane.
            if up.y.abs() < 1e-6 {
                return None;
            }
            let q = o.xz();
            return surface
                .over(q)
                .filter_map(|t| height_over(t, q))
                .filter(|&y| y >= 0.0)
                .map(|y| (y - o.y) / up.y)
                .reduce(f32::max);
        }
        let (mut lo, mut hi) = (f32::NEG_INFINITY, f32::INFINITY);
        for n in &self.planes {
            let a = n[0] * up.x + n[1] * up.y + n[2] * up.z;
            let b = n[0] * o.x + n[1] * o.y + n[2] * o.z + n[3];
            if a.abs() < 1e-9 {
                if b >= 0.0 {
                    return None;
                }
            } else if a > 0.0 {
                hi = hi.min(-b / a);
            } else {
                lo = lo.max(-b / a);
            }
        }
        (hi > lo && hi.is_finite()).then_some(hi)
    }
}

/// The height of triangle `t` over `q` (xz), if `q` lies under it.
pub(crate) fn height_over(t: &[Vec3; 3], q: Vec2) -> Option<f32> {
    let [a, b, c] = t.map(|v| v.xz());
    let area = (b - a).perp_dot(c - a);
    if area.abs() < 1e-6 {
        return None;
    }
    let (u, v) = ((q - a).perp_dot(c - a) / area, (b - a).perp_dot(q - a) / area);
    let w = 1.0 - u - v;
    (u >= 0.0 && v >= 0.0 && w >= 0.0).then(|| t[0].y * w + t[1].y * u + t[2].y * v)
}

/// Whether `p` lies under triangle `t` (seen from above).
fn below(t: &[Vec3; 3], p: Vec3) -> bool {
    height_over(t, p.xz()).is_some_and(|y| p.y < y)
}

/// Geometry drawn only when all `(slot, value)` conditions hold in the root's `ModelState`.
#[derive(Component)]
pub struct CondNode {
    pub root: Entity,
    pub conds: Vec<(usize, i16)>,
}

/// What a model declares about its ground layer, in the `ground` entry of its glTF node extras
/// (tools/models/ground_extras.py, written by tools/models/runway_marks.py):
/// - `{"runway": [238, 239]}` on a tile object's root: it is a runway, and its surfaces of these
///   palette colours (the asphalt and the dark tyre marks) are drawn in the runway layer, the
///   rest of the object keeping its tile's key;
/// - `{"layer": "runway_paint"}` on a node: it and its children are runway markings;
/// - `{"above_runways": true}` on a tile object's root: an apron drawn over the runways it
///   overlaps (under their markings), not under them like the other aprons.
#[derive(Default)]
pub struct GroundDecl {
    pub runway: Vec<u8>,
    pub paint: bool,
    pub above_runways: bool,
}

pub fn ground_decl(node: &GltfNode) -> GroundDecl {
    node.extras.as_ref().map_or_else(GroundDecl::default, |x| parse_ground_decl(&x.value))
}

fn parse_ground_decl(extras: &str) -> GroundDecl {
    if !extras.contains("\"ground\"") {
        return GroundDecl::default();
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(extras) else {
        return GroundDecl::default();
    };
    let ground = &v["ground"];
    GroundDecl {
        runway: ground["runway"]
            .as_array()
            .map(|a| a.iter().filter_map(|c| c.as_u64().map(|c| c as u8)).collect())
            .unwrap_or_default(),
        paint: ground["layer"].as_str() == Some("runway_paint"),
        above_runways: ground["above_runways"].as_bool().unwrap_or(false),
    }
}

/// Which of a tile object's layers a flat primitive belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    /// The object's surfaces.
    Surface,
    /// A runway's markings.
    Paint,
}

/// A tile object's flat primitives, drawn projected over its cell's ground
/// (`scenery::projection`): the object's key from its place in the cell's list, and the
/// painter's rank of each primitive among its kind, which replaces the converter's
/// stacking of a few hundredths of a unit, far below the depth buffer's resolution.
/// A runway's surfaces and markings take the generated runway layers instead, so that
/// the taxiways and aprons beside it cannot cover them.
struct TileLayout {
    key: u32,
    /// The palette colours of a runway's surfaces (`GroundDecl::runway`), none for other objects.
    runway: Vec<u8>,
    /// An apron its model puts over the runways (`GroundDecl::above_runways`).
    above_runways: bool,
    ranks: HashMap<(AssetId<GltfNode>, usize), (Group, u32)>,
}

impl TileLayout {
    /// The drawing key of primitive `prim` of node `node`, drawn in palette colour `colour`.
    fn key(&self, node: AssetId<GltfNode>, prim: usize, colour: u8) -> u32 {
        let (group, rank) = self.ranks.get(&(node, prim)).copied().unwrap_or((Group::Surface, 0));
        match group {
            Group::Paint => projection::ranked(projection::RUNWAY_PAINT, rank),
            Group::Surface if self.runway.contains(&colour) => {
                projection::ranked(projection::RUNWAY, rank)
            }
            Group::Surface if self.above_runways => {
                projection::ranked(projection::APRON_OVER, rank)
            }
            Group::Surface => self.key + rank.min(projection::TILE_SUB - 1),
        }
    }
}

/// The cameras of the main view (not the offscreen ones, nor the 2D ones drawing the menus or
/// showing the scaled view, `render_scale.rs`).
type MainViews = (Without<crate::camera::OffscreenCamera>, Without<Camera2d>);

/// Sub-object rotated by a state slot angle around its pivot (the node origin).
#[derive(Component)]
pub struct ArticulatedPart {
    pub root: Entity,
    pub slot: usize,
    /// Axis code: 0 = yaw (around up), 1 = pitch, 2 = roll.
    pub axis: u8,
    pub rest: Quat,
}

/// Jet exhaust (nozzle exits `..._exhaust`, airborne flames `..._s13v1`, missile motors `..._s14v1`): alternates
/// between red and yellow like flickering afterburners.
#[derive(Component)]
pub struct ExhaustGlow;

/// Exhaust colours (light red, yellow) and flicker rate in colour changes per second.
const EXHAUST_COLOURS: [u8; 2] = [13, 17];
const EXHAUST_RATE: f32 = 12.0;

fn flicker_exhaust(
    time: Res<Time>,
    palette: Option<Res<Palette>>,
    mut glows: Query<&mut MeshMaterial3d<PaletteMaterial>, With<ExhaustGlow>>,
) {
    let Some(palette) = palette else { return };
    let c = EXHAUST_COLOURS[(time.elapsed_secs() * EXHAUST_RATE) as usize % 2];
    let m = palette.material(c);
    for mut mat in &mut glows {
        if mat.0 != m {
            mat.0 = m.clone();
        }
    }
}

/// Parses a trailing number after `tag` (e.g. "x_lod2" with "_lod" -> 2).
fn suffix_number(name: &str, tag: &str) -> Option<u32> {
    let i = name.rfind(tag)?;
    let rest = &name[i + tag.len()..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() || rest.len() != digits.len() && !rest[digits.len()..].starts_with('.') {
        return None;
    }
    digits.parse().ok()
}

/// Parses `_s<slot>v<value>` condition suffixes from a node name.
fn parse_conds(name: &str) -> Vec<(usize, i16)> {
    let mut out = Vec::new();
    for part in name.split("_s").skip(1) {
        let Some((slot, rest)) = part.split_once('v') else { continue };
        let value: String = rest.chars().take_while(|c| *c == '-' || c.is_ascii_digit()).collect();
        if let (Ok(s), Ok(v)) = (slot.parse::<usize>(), value.parse::<i16>()) {
            out.push((s, v));
        }
    }
    out
}

/// Distances used for the LOD choice. While the tracking camera is live, its own distance is
/// divided by the zoom magnification (focal 256 times it vs. 256 for the main view), so zoomed-in
/// targets get the detail of their on-screen size instead of disappearing past the last level.
/// The recon cameras and the campaign's unit view share the tracking camera's levels: the
/// nearest of them counts.
#[allow(clippy::type_complexity)]
fn update_camera_distance(
    cameras: Query<(&Camera, &GlobalTransform), MainViews>,
    track: Query<(&Camera, &GlobalTransform), With<crate::trackcam::TrackCamera>>,
    recon: Query<
        (&Camera, &GlobalTransform),
        Or<(With<crate::recon::ReconCamera>, With<crate::campaign::UnitCamera>)>,
    >,
    track_info: Option<Res<crate::mfd::TrackCam>>,
    console: Option<Res<crate::station::ConsoleEo>>,
    mut models: Query<(&GlobalTransform, &mut CameraDistance)>,
) {
    let Some((_, cam)) = cameras.iter().find(|(c, _)| c.is_active) else { return };
    let cam = cam.translation();
    // A console's camera (a mast's, a drone's) has its own zoom step.
    let zoom = console.map(|c| c.zoom).or(track_info.map(|i| i.zoom.saturating_sub(1)));
    let zoomed = track
        .iter()
        .find(|(c, _)| c.is_active)
        .zip(zoom)
        .map(|((_, t), z)| (t.translation(), crate::mfd::cam_magnification(z)));
    let views: Vec<(Vec3, f32)> = zoomed
        .into_iter()
        .chain(recon.iter().filter(|(c, _)| c.is_active).map(|(_, t)| (t.translation(), 1.0)))
        .collect();
    for (tf, mut d) in &mut models {
        let scale = tf.scale().x.max(1e-6);
        let p = tf.translation();
        d.main = p.distance(cam) / scale;
        d.track = views.iter().map(|&(t, mag)| p.distance(t) / mag / scale).reduce(f32::min);
    }
}

/// Helicopters placed as theater tile objects: modelled in aircraft units (not the tile
/// level's), with the rotor on the antenna slot 16 instead of the rotor slot 17.
pub const TILE_HELICOPTERS: [&str; 2] = ["vietnam_066", "vietnam_077"];

/// Model scale (metres per model unit) of a tile object at a level of `unit` world units. The
/// missions' special targets are in world units whatever level the tile they stand in for is on
/// (tools/models/special_targets.py).
pub fn tile_model_scale(name: &str, unit: f64) -> f32 {
    if TILE_HELICOPTERS.contains(&name) {
        crate::player::AIRCRAFT_MODEL_SCALE as f32
    } else if name.starts_with("special_targets_") {
        crate::world::WU as f32
    } else {
        (unit * crate::world::WU) as f32 * real_scale(name)
    }
}

/// The classic library's vehicles, tall buildings and ships are drawn several times their real
/// size (a 50 m tank, a 470 m destroyer); next to the trees, aircraft and the remake's own models
/// (all true to scale, the SAM sites among them: tools/models/sam_sites.py) these factors shrink
/// them to about real size.
/// Render only: the sim's hit tests go by map distances. Per library (shape ids differ between
/// libraries): (shape, factor).
const REAL_SCALE: &[(&str, &[(u16, f32)])] = &[
    // houses, houses2, patrol boat, windmill, tank
    ("central_europe", &[(26, 0.5), (27, 0.5), (53, 0.32), (65, 0.45), (77, 0.2)]),
    // destroyer, town, tanker, missile boat, trawler
    ("cuba", &[(18, 0.32), (26, 0.5), (49, 0.66), (53, 0.32), (76, 0.25)]),
    // mobile Scud, destroyer, missile boat, Rep. Guards (tank)
    ("desert_storm", &[(20, 0.2), (76, 0.32), (92, 0.32), (96, 0.2)]),
    // destroyer, town, missile boat, armed fishing boat, T-72s
    ("korea", &[(18, 0.32), (26, 0.5), (53, 0.32), (76, 0.25), (98, 0.2)]),
    // oil tanker, village, missile boat, destroyer, missile, tank
    ("libya", &[(23, 0.66), (39, 0.5), (54, 0.32), (69, 0.32), (75, 0.35), (77, 0.2)]),
    // destroyer
    ("middle_east", &[(76, 0.32)]),
    // destroyer, submarine pen (placed on the LOD3 grid, 16 times its LOD1 size: a wall 7.7 km
    // long and 1 km high), Typhoon; the Krivak is ships.glb's, at its true size
    ("north_cape", &[(64, 0.32), (70, 1.0 / 32.0), (75, 0.7)]),
    // oil tanker, village, missile boat, destroyer, Aegis cruiser
    ("persian_gulf", &[(25, 0.66), (40, 0.5), (69, 0.32), (76, 0.32), (89, 0.37)]),
    // destroyer, town, missile boat
    ("vietnam", &[(18, 0.32), (26, 0.5), (53, 0.32)]),
];

/// Whether a tile model's mesh node (`<theater>_<shape>_lod<k>_s1v0...`) is a SAM site's or a
/// ballistic missile launcher's intact vehicle (hot in the FLIR picture).
fn hot_tile_mesh(name: &str) -> bool {
    let Some((model, rest)) = name.split_once("_lod") else { return false };
    if !rest.contains("_s1v0") {
        return false;
    }
    stealth_livery::ramps::sam_site(model)
        || matches!(model, "special_targets_035" | "special_targets_036")
}

/// The classic model library a theater's tile models come from (tools/theater/regions).
pub(crate) fn library_of(theater: &str) -> &str {
    match theater {
        "ukraine" | "suwalki" | "gulf_of_finland" => "central_europe",
        t => t,
    }
}

/// Real-size factor of a tile model named `<theater>_<shape>` (1 for the rest).
pub(crate) fn real_scale(name: &str) -> f32 {
    let Some((theater, shape)) = name.rsplit_once('_') else { return 1.0 };
    let Ok(shape) = shape.parse::<u16>() else { return 1.0 };
    let library = library_of(theater);
    REAL_SCALE
        .iter()
        .find(|(l, _)| *l == library)
        .and_then(|(_, f)| f.iter().find(|(s, _)| *s == shape))
        .map_or(1.0, |&(_, f)| f)
}

/// Range multiplier for a model's last (coarsest) detail level.
const LAST_LOD_RANGE: f32 = 4.0;
/// Range multiplier for the other detail levels: the coarse levels (often just a box or a dot)
/// are meant for a few hundred pixels' worth of distance.
const NEAR_LOD_RANGE: f32 = 4.0;

/// On a model root: its own range multiplier for the last detail level (instead of
/// `LAST_LOD_RANGE`).
#[derive(Component, Clone, Copy)]
pub struct LodRange(pub f32);

/// On a model root: all its detail levels are drawn this many times further (ships, which
/// stand out on the open sea).
#[derive(Component, Clone, Copy)]
pub struct LodBias(pub f32);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn apply_model_state(
    roots: Query<(
        &ModelState,
        &CameraDistance,
        Option<&LodRange>,
        Option<&LodBias>,
        Has<crate::sim_render::SimObject>,
    )>,
    mut lods: Query<
        (&LodLevel, &mut LodShown, &mut Visibility),
        (Without<CondNode>, Without<ArticulatedPart>),
    >,
    mut conds: Query<(&CondNode, &mut Visibility), Without<LodLevel>>,
    mut parts: Query<(&ArticulatedPart, &mut Transform)>,
    all_lods: Query<&LodLevel>,
    mut lod_meshes: Query<(&LodMesh, &mut bevy::camera::visibility::RenderLayers)>,
    globals: Res<ModelGlobals>,
    detail: Option<Res<crate::palette::DetailLevel>>,
    budget: Option<Res<crate::scenery::budget::SceneryBudget>>,
) {
    // The Alt-D setting and the automatic scenery detail (VR), which leaves the simulation's
    // aircraft and vehicles alone: they are few, and what the player is looking for.
    let chosen = detail.map_or(1.0, |d| d.lod_range());
    let scenery = chosen * budget.map_or(1.0, |b| b.ranges().lod);
    // Each model's levels (level, max_dist), gathered once: looking them up among all the
    // levels for each level took the Steam Frame 2.7 ms a frame.
    let mut levels: HashMap<Entity, Vec<(u32, f32)>> = HashMap::new();
    for l in &all_lods {
        levels.entry(l.root).or_default().push((l.level, l.max_dist));
    }
    for (lod, mut shown, mut vis) in &mut lods {
        let Ok((_, dist, range, bias, unit)) = roots.get(lod.root) else { continue };
        let reduce = if unit { chosen } else { scenery } * bias.map_or(1.0, |b| b.0);
        let siblings = levels.get(&lod.root).map_or(&[][..], |v| &v[..]);
        // The chosen level is the first whose max_dist covers the distance.
        let prev = siblings
            .iter()
            .filter(|(level, _)| *level < lod.level)
            .map(|(_, d)| d * NEAR_LOD_RANGE * reduce)
            .fold(0.0, f32::max);
        // Every level is drawn NEAR_LOD_RANGE times further than its model says, the last one
        // LAST_LOD_RANGE (or the root's LodRange) times, all reduced by the Alt-D detail setting.
        let last = !siblings.iter().any(|(level, _)| *level > lod.level);
        let factor = if last { range.map_or(LAST_LOD_RANGE, |r| r.0) } else { NEAR_LOD_RANGE };
        let max_dist = lod.max_dist * factor * reduce;
        let picks = |d: f32| d <= max_dist && (lod.level == 0 || d > prev);
        let main = picks(dist.main);
        let track = dist.track.map_or(main, picks);
        *shown = LodShown { main, track };
        vis.set_if_neq(if main || track { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (m, mut layers) in &mut lod_meshes {
        let Ok((_, shown, _)) = lods.get(m.0) else { continue };
        use crate::camera::{MAIN_LOD_LAYER, TRACKCAM_LOD_LAYER};
        let layer = match (shown.main, shown.track) {
            (true, false) => MAIN_LOD_LAYER,
            (false, true) => TRACKCAM_LOD_LAYER,
            _ => 0,
        };
        if !layers.intersects(&bevy::camera::visibility::RenderLayers::layer(layer)) {
            *layers = bevy::camera::visibility::RenderLayers::layer(layer);
        }
    }
    for (c, mut vis) in &mut conds {
        let Ok((state, ..)) = roots.get(c.root) else { continue };
        let show = c.conds.iter().all(|&(s, v)| state.0.get(s) == Some(&v));
        vis.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (p, mut tf) in &mut parts {
        let Ok((state, ..)) = roots.get(p.root) else { continue };
        let value = state.0[p.slot].wrapping_add(globals.angle(p.slot));
        let angle = -(value as u16 as f32) / 65536.0 * std::f32::consts::TAU;
        let r = match p.axis {
            0 => Quat::from_rotation_y(angle),
            1 => Quat::from_rotation_x(angle),
            _ => Quat::from_rotation_z(angle),
        };
        tf.rotation = p.rest * r;
    }
}

/// Loaded model files, keyed by file stem (e.g. "aircraft", "central_europe").
#[derive(Resource, Default)]
pub struct ModelLibrary {
    pub files: HashMap<String, Handle<Gltf>>,
}

impl ModelLibrary {
    pub fn load(&mut self, server: &AssetServer, stem: &str) -> Handle<Gltf> {
        self.files
            .entry(stem.to_string())
            .or_insert_with(|| server.load(format!("models/{stem}.glb")))
            .clone()
    }

    /// Loads a file and the files its models refer to (`model_ref`): true once all are loaded.
    pub fn load_with_refs(
        &mut self,
        server: &AssetServer,
        gltfs: &Assets<Gltf>,
        nodes: &Assets<GltfNode>,
        stem: &str,
    ) -> bool {
        let Some(g) = gltfs.get(&self.load(server, stem)) else { return false };
        let files: std::collections::BTreeSet<String> =
            g.named_nodes.values().filter_map(|n| model_ref(nodes.get(n)?)).map(|r| r.0).collect();
        files.iter().all(|f| gltfs.get(&self.load(server, f)).is_some())
    }
}

/// The model drawn for a model of a file that refers to another file's, by its root node's
/// `ref` extra (a model name `<file>_<NNN>`: every theater's carriers are carrier.glb's ship,
/// tools/models/carrier.py, the North Cape's Krivaks ships.glb's): (file, number).
pub fn model_ref(node: &GltfNode) -> Option<(String, u16)> {
    let extras = node.extras.as_ref().filter(|x| x.value.contains("\"ref\""))?;
    let v: serde_json::Value = serde_json::from_str(&extras.value).ok()?;
    let (file, number) = v["ref"].as_str()?.rsplit_once('_')?;
    Some((file.to_string(), number.parse().ok()?))
}

/// Everything needed to instantiate glTF nodes.
#[derive(bevy::ecs::system::SystemParam)]
pub struct ModelAssets<'w> {
    pub gltfs: Res<'w, Assets<Gltf>>,
    pub nodes: Res<'w, Assets<GltfNode>>,
    pub meshes: Res<'w, Assets<GltfMesh>>,
    pub mesh_data: Res<'w, Assets<Mesh>>,
    pub gltf_materials: Res<'w, Assets<GltfMaterial>>,
    pub server: Res<'w, AssetServer>,
    pub palette: Res<'w, Palette>,
    pub dots: Res<'w, crate::dots::DotAssets>,
    pub terrain: Res<'w, crate::terrain::RefinedTerrain>,
    /// The other jets' afterburner plumes, drawn for the classic flame cones.
    pub plumes: Option<Res<'w, crate::afterburner_flame::ModelPlumes>>,
}

impl ModelAssets<'_> {
    /// Names of the root nodes (models) in a file, in file order.
    pub fn model_names(&self, file: &Handle<Gltf>) -> Vec<String> {
        let Some(g) = self.gltfs.get(file) else { return vec![] };
        let child: std::collections::HashSet<AssetId<GltfNode>> = g
            .nodes
            .iter()
            .filter_map(|n| self.nodes.get(n))
            .flat_map(|n| n.children.iter().map(|c| c.id()))
            .collect();
        g.nodes
            .iter()
            .filter(|n| !child.contains(&n.id()))
            .filter_map(|n| self.nodes.get(n).map(|n| n.name.clone()))
            .collect()
    }

    /// Spawns a model (a root node with its LODs, parts and conditional geometry) from a loaded
    /// file. `level` is the unit level for distance haze (`palette_material::mesh_tag`).
    /// Returns `None` if the file is not loaded yet or the model does not exist.
    pub fn spawn(
        &self,
        commands: &mut Commands,
        file: &Handle<Gltf>,
        name: &str,
        level: u32,
        no_fog: bool,
    ) -> Option<Entity> {
        self.spawn_parts(commands, file, name, level, no_fog, false, None)
    }

    /// Spawns only a model's dot lights (with their conditions and detail levels), for an
    /// aircraft whose exterior is drawn another way (the own aircraft from its cockpit).
    pub fn spawn_lights(
        &self,
        commands: &mut Commands,
        file: &Handle<Gltf>,
        name: &str,
        level: u32,
        no_fog: bool,
    ) -> Option<Entity> {
        self.spawn_parts(commands, file, name, level, no_fog, true, None)
    }

    /// Only ground-level static tiles can project their flat primitives.
    pub fn spawn_tile(
        &self,
        commands: &mut Commands,
        file: &Handle<Gltf>,
        name: &str,
        level: u32,
        priority: Option<u32>,
    ) -> Option<Entity> {
        self.spawn_parts(commands, file, name, level, false, false, priority)
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_parts(
        &self,
        commands: &mut Commands,
        file: &Handle<Gltf>,
        name: &str,
        level: u32,
        no_fog: bool,
        lights_only: bool,
        priority: Option<u32>,
    ) -> Option<Entity> {
        let g = self.gltfs.get(file)?;
        let node = g.named_nodes.get(name)?;
        let material_names: HashMap<AssetId<GltfMaterial>, &str> =
            g.named_materials.iter().map(|(n, h)| (h.id(), n.as_ref())).collect();
        let textured_materials: HashMap<_, _> = material_names
            .iter()
            .filter(|(_, name)| name.starts_with("humvee_texture_"))
            .filter_map(|(&id, name)| {
                // Lit, hazed and seen in the FLIR as its palette colour is, like a livery.
                let texture = self.gltf_materials.get(id)?.base_color_texture.clone()?;
                let word = self.palette.word(index_from_name(name).unwrap_or(15)) as u32;
                let material = self.server.add(PaletteMaterial {
                    params: PaletteParams { word, ..default() },
                    globals: self.palette.globals.clone(),
                    livery: Some(texture),
                });
                Some((id, material))
            })
            .collect();
        let attr = self
            .nodes
            .get(node)
            .and_then(|n| n.extras.as_ref())
            .and_then(|x| serde_json::from_str::<serde_json::Value>(&x.value).ok())
            .and_then(|v| v["attr"].as_u64())
            .unwrap_or(0) as u32;
        let tag = MeshTag(mesh_tag(level, attr & 7, no_fog));
        let root = commands
            .spawn((
                ModelState::default(),
                CameraDistance::default(),
                ModelInfo { attr: attr as u8 },
            ))
            .id();
        let layout = priority.map(|key| self.tile_layout(node, key));
        self.spawn_node(
            commands,
            node,
            &material_names,
            &textured_materials,
            root,
            Some(root),
            None,
            tag,
            lights_only,
            layout.as_ref(),
        );
        Some(root)
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_node(
        &self,
        commands: &mut Commands,
        handle: &Handle<GltfNode>,
        material_names: &HashMap<AssetId<GltfMaterial>, &str>,
        textured_materials: &HashMap<AssetId<GltfMaterial>, Handle<PaletteMaterial>>,
        root: Entity,
        reuse: Option<Entity>,
        mut lod: Option<Entity>,
        tag: MeshTag,
        lights_only: bool,
        layout: Option<&TileLayout>,
    ) -> Entity {
        let node = self.nodes.get(handle).expect("glTF node loaded with its file");
        let entity = match reuse {
            Some(e) => e,
            None => commands.spawn_empty().id(),
        };
        let mut e = commands.entity(entity);
        e.insert((Name::new(node.name.clone()), node.transform, Visibility::default()));
        let extras: serde_json::Value = node
            .extras
            .as_ref()
            .and_then(|x| serde_json::from_str(&x.value).ok())
            .unwrap_or_default();
        let name = node.name.as_str();
        if let Some(k) = suffix_number(name, "_lod") {
            let max_dist = extras["max_dist"].as_u64().unwrap_or(0x8001) as f32;
            e.insert((LodLevel { root, level: k, max_dist }, LodShown::default()));
            lod = Some(entity);
            let planes: Vec<[f32; 4]> = extras["planes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|p| {
                            let v: Vec<f32> = p
                                .as_array()?
                                .iter()
                                .filter_map(|x| x.as_f64().map(|f| f as f32))
                                .collect();
                            (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
                        })
                        .collect()
                })
                .unwrap_or_default();
            if !planes.is_empty() {
                let mut radius = extras["radius"].as_f64().unwrap_or(0.0) as f32;
                let surface = self.terrain.surfaces.get(name).cloned();
                if let Some(s) = &surface {
                    radius = s.tris.iter().flatten().map(|v| v.length()).fold(radius, f32::max);
                }
                e.insert(CollisionHull { planes, radius, surface });
            }
        }
        let mut rotor = None;
        if suffix_number(name, "_part").is_some() {
            let mut slot = extras["state_slot"].as_u64().unwrap_or(0) as usize;
            if slot == 16 && TILE_HELICOPTERS.iter().any(|h| name.starts_with(h)) {
                slot = 17;
            }
            let axis = extras["axis"].as_u64().unwrap_or(0) as u8;
            e.insert(ArticulatedPart { root, slot, axis, rest: node.transform.rotation });
            if slot == 17 && !lights_only {
                rotor = self.rotor_shape(node, material_names, axis).map(|r| (axis, r));
            }
        }
        let conds = parse_conds(name);
        if !conds.is_empty() && !name.contains("_pal_") {
            e.insert(CondNode { root, conds });
        }
        if let Some(mesh) = node.mesh.as_ref().and_then(|m| self.meshes.get(m)) {
            let node_color = index_from_name(name);
            if name.contains("_dots_pal_") {
                // Single-pixel lights -> fullbright billboards.
                let color = node_color.unwrap_or(15);
                for prim in &mesh.primitives {
                    for p in self.positions(&prim.mesh) {
                        let child = commands
                            .spawn((
                                crate::dots::DotLight::bundle(p, &self.dots, tag.0),
                                MeshMaterial3d(self.palette.line_material(color)),
                            ))
                            .id();
                        if let Some(l) = lod {
                            commands.entity(child).insert((
                                LodMesh(l),
                                bevy::camera::visibility::RenderLayers::layer(0),
                            ));
                        }
                        commands.entity(entity).add_child(child);
                    }
                }
            } else if !lights_only
                && name.contains("_s13v1")
                && let Some(plumes) = self.plumes.as_deref()
                && let nozzles = mesh
                    .primitives
                    .iter()
                    .filter_map(|p| self.mesh_data.get(&p.mesh))
                    .flat_map(crate::afterburner_flame::model_nozzles)
                    .collect::<Vec<_>>()
                && !nozzles.is_empty()
            {
                // The classic afterburner flame cones: translucent plumes instead.
                for nozzle in nozzles {
                    let child = commands.spawn(plumes.bundle(nozzle)).id();
                    if let Some(l) = lod {
                        commands
                            .entity(child)
                            .insert((LodMesh(l), bevy::camera::visibility::RenderLayers::layer(0)));
                    }
                    commands.entity(entity).add_child(child);
                }
            } else if !lights_only {
                for (i, prim) in mesh.primitives.iter().enumerate() {
                    let prim_color = prim
                        .material
                        .as_ref()
                        .and_then(|m| material_names.get(&m.id()))
                        .and_then(|n| index_from_name(n));
                    let color = node_color.or(prim_color).unwrap_or(15);
                    let (flat, warm) = self.shape_class(&prim.mesh, tag.0 & 7);
                    // Units (and the SAM sites' vehicles) are hot in the FLIR picture, but not
                    // their `_cold` parts (the sandbag wall round a defensive position).
                    let hot = tag.0 & 7 == LEVEL_AIRCRAFT || hot_tile_mesh(name);
                    let layer = layout.filter(|_| flat).map(|l| l.key(handle.id(), i, color));
                    let child_tag = match (layer, warm, hot) {
                        (Some(p), _, _) => {
                            MeshTag(tag.0 | projection::PROJECT_TILE | projection::tag(p))
                        }
                        _ if name.ends_with("_cold") => tag.clone(),
                        (None, true, true) => MeshTag(tag.0 | TAG_WARM | TAG_HOT),
                        (None, true, false) => MeshTag(tag.0 | TAG_WARM),
                        (None, false, _) => tag.clone(),
                    };
                    let mut part = commands.spawn((Mesh3d(prim.mesh.clone()), child_tag));
                    let textured = prim
                        .material
                        .as_ref()
                        .and_then(|m| textured_materials.get(&m.id()))
                        .and_then(|m| Some((m.clone(), self.textured_mesh(&prim.mesh)?)));
                    if let Some((material, mesh)) = textured {
                        part.insert((Mesh3d(self.server.add(mesh)), MeshMaterial3d(material)));
                    } else {
                        let material = if name.contains("_lines_pal_") {
                            self.palette.line_material(color)
                        } else if flat {
                            self.palette.material(color)
                        } else {
                            self.palette.dry_material(color)
                        };
                        part.insert(MeshMaterial3d(material));
                    }
                    let child = part.id();
                    // `_s14v1` is the missile motor flame (aircraft models 1/10/15). The F-117 keeps
                    // its faceted shape, so its nozzle faces stay in the body mesh.
                    if name.ends_with("_exhaust")
                        || name.ends_with("_s13v1")
                        || name.ends_with("_s14v1")
                        || name == "aircraft_024_lod0" && prim_color == Some(EXHAUST_COLOURS[0])
                    {
                        commands.entity(child).insert(ExhaustGlow);
                    }
                    // Projected overlays must not cast shadows on their receiver.
                    if flat {
                        commands.entity(child).insert((
                            bevy::light::NotShadowCaster,
                            crate::flight::ground::DrivingSurface { projected: layer.is_some() },
                        ));
                    }
                    if let Some(l) = lod {
                        commands
                            .entity(child)
                            .insert((LodMesh(l), bevy::camera::visibility::RenderLayers::layer(0)));
                    }
                    if rotor.as_ref().is_some_and(|(_, r)| r.blade_prims[i]) {
                        commands.entity(child).insert(crate::rotor_blur::RotorBlade { root });
                    }
                    commands.entity(entity).add_child(child);
                }
            }
        }
        if let Some((axis, shape)) = &rotor {
            let disc = crate::rotor_blur::spawn_disc(
                commands,
                entity,
                root,
                *axis,
                shape,
                self.palette.globals.clone(),
            );
            if let Some(l) = lod {
                commands
                    .entity(disc)
                    .insert((LodMesh(l), bevy::camera::visibility::RenderLayers::layer(0)));
            }
        }
        for c in &node.children {
            let child = self.spawn_node(
                commands,
                c,
                material_names,
                textured_materials,
                root,
                None,
                lod,
                tag.clone(),
                lights_only,
                layout,
            );
            commands.entity(entity).add_child(child);
        }
        entity
    }

    /// A rotor part's blades and hub (`rotor_blur::rotor_shape`), by its primitives.
    fn rotor_shape(
        &self,
        node: &GltfNode,
        material_names: &HashMap<AssetId<GltfMaterial>, &str>,
        axis: u8,
    ) -> Option<crate::rotor_blur::RotorShape> {
        let mesh = self.meshes.get(node.mesh.as_ref()?)?;
        let node_color = index_from_name(&node.name);
        let prims: Vec<(u8, Vec<[Vec3; 3]>)> = mesh
            .primitives
            .iter()
            .map(|prim| {
                let colour = node_color
                    .or(prim
                        .material
                        .as_ref()
                        .and_then(|m| material_names.get(&m.id()))
                        .and_then(|n| index_from_name(n)))
                    .unwrap_or(15);
                (colour, self.triangles(&prim.mesh))
            })
            .collect();
        crate::rotor_blur::rotor_shape(axis, &prims)
    }

    /// The triangles of a model node's own meshes (not its children's), by palette colour
    /// (model units).
    pub fn node_triangles(&self, file: &Handle<Gltf>, name: &str) -> Vec<(u8, Vec<[Vec3; 3]>)> {
        self.node_parts(file, name).into_iter().map(|(c, m)| (c, self.triangles(&m))).collect()
    }

    /// The meshes of a model node (not its children's) by palette colour.
    pub fn node_parts(&self, file: &Handle<Gltf>, name: &str) -> Vec<(u8, Handle<Mesh>)> {
        let Some(g) = self.gltfs.get(file) else { return vec![] };
        let Some(node) = g.named_nodes.get(name).and_then(|n| self.nodes.get(n)) else {
            return vec![];
        };
        let Some(mesh) = node.mesh.as_ref().and_then(|m| self.meshes.get(m)) else { return vec![] };
        let names: HashMap<AssetId<GltfMaterial>, &str> =
            g.named_materials.iter().map(|(n, h)| (h.id(), n.as_ref())).collect();
        let mut out = Vec::new();
        for prim in &mesh.primitives {
            if self.mesh_data.get(&prim.mesh).is_none() {
                continue;
            }
            let colour = prim
                .material
                .as_ref()
                .and_then(|m| names.get(&m.id()))
                .and_then(|n| index_from_name(n))
                .unwrap_or(15);
            out.push((colour, prim.mesh.clone()));
        }
        out
    }

    /// A mesh's triangles, in their order.
    pub(crate) fn triangles(&self, mesh: &Handle<Mesh>) -> Vec<[Vec3; 3]> {
        let Some(m) = self.mesh_data.get(mesh) else { return vec![] };
        let p = self.positions(mesh);
        let idx: Vec<usize> = match m.indices() {
            Some(i) => i.iter().collect(),
            None => (0..p.len()).collect(),
        };
        idx.as_chunks::<3>()
            .0
            .iter()
            .filter_map(|t| Some([*p.get(t[0])?, *p.get(t[1])?, *p.get(t[2])?]))
            .collect()
    }

    /// A model node's triangles flattened onto its ground plane (y = 0), as one mesh.
    pub fn flattened(&self, file: &Handle<Gltf>, name: &str) -> Option<Mesh> {
        let tris: Vec<[Vec3; 3]> = self
            .node_triangles(file, name)
            .into_iter()
            .flat_map(|(_, t)| t)
            .map(|t| t.map(|v| Vec3::new(v.x, 0.0, v.z)))
            .collect();
        (!tris.is_empty()).then(|| triangle_mesh(&tris))
    }

    /// The horizontal size (model units) of a model's raised geometry in its finest detail
    /// level: None for a flat ground overlay.
    pub fn raised_size(&self, file: &Handle<Gltf>, name: &str) -> Option<f32> {
        let node = self.gltfs.get(file)?.named_nodes.get(name)?;
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        let mut todo = vec![(node.clone(), Transform::IDENTITY, false)];
        while let Some((h, parent, in_lod0)) = todo.pop() {
            let Some(n) = self.nodes.get(&h) else { continue };
            let lod0 = in_lod0 || n.name.contains("_lod0");
            if n.name.contains("_lod") && !lod0 {
                continue;
            }
            let tf = parent.mul_transform(n.transform);
            for prim in
                n.mesh.as_ref().and_then(|m| self.meshes.get(m)).iter().flat_map(|m| &m.primitives)
            {
                let p = self.positions(&prim.mesh);
                if p.iter().all(|v| v.y.abs() < 1.0) {
                    continue;
                }
                for v in p {
                    let w = tf.transform_point(v).xz();
                    (lo, hi) = (lo.min(w), hi.max(w));
                }
            }
            todo.extend(n.children.iter().map(|c| (c.clone(), tf, lod0)));
        }
        (lo.x <= hi.x).then(|| (hi - lo).max_element())
    }

    /// How a tile object's flat primitives are drawn over its cell's ground: see `TileLayout`.
    /// Ranks are counted among one detail level's nodes (`ground::extract` counts the same
    /// ones for the hills), wrecks and light dots apart.
    fn tile_layout(&self, root: &Handle<GltfNode>, key: u32) -> TileLayout {
        /// A flat primitive: where it is, its detail level and group, its height in the model.
        struct Flat {
            at: (AssetId<GltfNode>, usize),
            lod: Option<u32>,
            group: Group,
            y: f32,
        }
        let mut flat: Vec<Flat> = Vec::new();
        let mut runway = Vec::new();
        let mut above_runways = false;
        let mut todo = vec![(root.clone(), None, false)];
        while let Some((h, lod, in_paint)) = todo.pop() {
            let Some(node) = self.nodes.get(&h) else { continue };
            let name = node.name.as_str();
            let lod = suffix_number(name, "_lod").or(lod);
            let decl = ground_decl(node);
            if !decl.runway.is_empty() {
                runway = decl.runway;
            }
            above_runways |= decl.above_runways;
            let paint = in_paint || decl.paint;
            if !name.contains("_dots_pal_")
                && !name.contains("_s1v1")
                && let Some(mesh) = node.mesh.as_ref().and_then(|m| self.meshes.get(m))
            {
                let group = if paint { Group::Paint } else { Group::Surface };
                for (i, prim) in mesh.primitives.iter().enumerate() {
                    if let Some((lo, hi)) = self.height_range(&prim.mesh)
                        && lo > -1.0
                        && hi < 1.0
                    {
                        flat.push(Flat { at: (h.id(), i), lod, group, y: (lo + hi) * 0.5 });
                    }
                }
            }
            todo.extend(node.children.iter().map(|c| (c.clone(), lod, paint)));
        }
        // Painter's order inside each detail level and group, from the converter's stacking.
        let mut ranks = HashMap::new();
        let mut sets: Vec<(Option<u32>, Group)> = flat.iter().map(|f| (f.lod, f.group)).collect();
        sets.sort_by_key(|&(lod, g)| (lod, g as u8));
        sets.dedup();
        for (lod, group) in sets {
            let of: Vec<_> = flat.iter().filter(|f| f.lod == lod && f.group == group).collect();
            let r = projection::ranks(&of.iter().map(|f| f.y).collect::<Vec<_>>());
            ranks.extend(of.iter().zip(r).map(|(f, r)| (f.at, (group, r))));
        }
        TileLayout { key, runway, above_runways, ranks }
    }

    /// The lowest and highest vertex height of a mesh.
    fn height_range(&self, mesh: &Handle<Mesh>) -> Option<(f32, f32)> {
        match self.mesh_data.get(mesh)?.attribute(Mesh::ATTRIBUTE_POSITION)? {
            bevy::mesh::VertexAttributeValues::Float32x3(v) if !v.is_empty() => Some(
                v.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1]))),
            ),
            _ => None,
        }
    }

    /// A mesh with its texture coordinates as a livery's (`ATTRIBUTE_LIVERY`), in full light.
    fn textured_mesh(&self, mesh: &Handle<Mesh>) -> Option<Mesh> {
        let m = self.mesh_data.get(mesh)?;
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            m.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            return None;
        };
        let idx: Vec<usize> = match m.indices() {
            Some(i) => i.iter().collect(),
            None => (0..uv.len()).collect(),
        };
        let livery: Option<Vec<[f32; 3]>> =
            idx.iter().map(|&i| uv.get(i).map(|&[x, y]| [x, y, 1.0])).collect();
        let mut out = triangle_mesh(&self.triangles(mesh));
        let livery = livery.filter(|l| l.len() == out.count_vertices())?;
        out.insert_attribute(ATTRIBUTE_LIVERY, livery);
        Some(out)
    }

    fn positions(&self, mesh: &Handle<Mesh>) -> Vec<Vec3> {
        let Some(m) = self.mesh_data.get(mesh) else { return vec![] };
        match m.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => {
                v.iter().map(|&p| Vec3::from(p)).collect()
            }
            _ => vec![],
        }
    }

    /// Whether all of a mesh's vertices lie in the model's ground plane (model coordinates
    /// are integers; the converter lifts coplanar polygons by fractions of a unit).
    /// (flat ground overlay, warm in the FLIR picture) for a mesh of a model at a haze level:
    /// aircraft, vehicles and missiles are warm; of the tile objects the raised ones of
    /// building size (not hills and mountains).
    fn shape_class(&self, mesh: &Handle<Mesh>, level: u32) -> (bool, bool) {
        if level == LEVEL_AIRCRAFT {
            return (false, true);
        }
        let p = self.positions(mesh);
        if p.is_empty() {
            return (false, false);
        }
        if p.iter().all(|v| v.y.abs() < 1.0) {
            return (true, false);
        }
        let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let metres = (hi - lo)
            * (stealth_formats::terrain::LEVEL_UNIT[(level as usize).min(4)] * crate::world::WU)
                as f32;
        (false, metres.x.max(metres.z) < WARM_MAX_SIZE && metres.y < WARM_MAX_HEIGHT)
    }
}

/// A mesh of separate triangles (positions only, like the model files).
pub fn triangle_mesh(tris: &[[Vec3; 3]]) -> Mesh {
    let pos: Vec<[f32; 3]> = tris.iter().flatten().map(|v| v.to_array()).collect();
    let mut m = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m
}

#[cfg(test)]
mod tests {
    use super::CollisionHull;

    #[test]
    fn a_models_ground_declaration_is_read() {
        use super::parse_ground_decl;
        let runway = parse_ground_decl(r#"{"max_dist":256,"ground":{"runway":[238,239]}}"#);
        assert_eq!(runway.runway, [238, 239]);
        assert!(!runway.paint && !runway.above_runways);
        let paint = parse_ground_decl(r#"{"conds":[[11,0]],"ground":{"layer":"runway_paint"}}"#);
        assert!(paint.paint && paint.runway.is_empty());
        assert!(parse_ground_decl(r#"{"ground":{"above_runways":true}}"#).above_runways);
        // Nothing declared, or something else: an ordinary tile object.
        for extras in [r#"{"conds":[[1,0]]}"#, r#"{"ground":{"layer":"other"}}"#, "not json"] {
            let none = parse_ground_decl(extras);
            assert!(!none.paint && none.runway.is_empty(), "{extras}");
        }
    }

    /// The theaters' runways must declare their layers (tools/models/ground_extras.py): a model
    /// re-exported without them would silently lose its runway layers. The nodes tested are the
    /// ones runway_marks.py names: the finest level's `_s11v0` marking, under the object's root.
    #[test]
    fn every_runway_model_declares_its_ground_layers() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/models");
        let mut runways = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "glb") {
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
            let nodes = json["nodes"].as_array().unwrap();
            let name = |i: usize| nodes[i]["name"].as_str().unwrap_or("");
            let ground = |i: usize| nodes[i]["extras"]["ground"].clone();
            for i in (0..nodes.len())
                .filter(|&i| name(i).ends_with("_s11v0") && name(i).contains("_lod0_"))
            {
                let file = path.file_name().unwrap().to_string_lossy();
                assert_eq!(ground(i)["layer"], "runway_paint", "{file}: {}", name(i));
                // Its object's root: the ancestor with no `_lodN` in its name.
                let mut at = i;
                while name(at).contains("_lod") {
                    at = (0..nodes.len())
                        .find(|&p| {
                            nodes[p]["children"]
                                .as_array()
                                .is_some_and(|c| c.iter().any(|c| c.as_u64() == Some(at as u64)))
                        })
                        .unwrap_or_else(|| panic!("{file}: {} has no parent", name(at)));
                }
                assert!(
                    ground(at)["runway"].is_array(),
                    "{file}: {} is not declared a runway",
                    name(at)
                );
                runways += 1;
            }
        }
        assert!(runways >= 14, "{runways} runway models found");
    }

    #[test]
    fn a_runways_surfaces_and_paint_take_the_runway_layers() {
        use super::{Group, TileLayout};
        use crate::scenery::projection::*;
        let node = bevy::asset::AssetId::<bevy::gltf::GltfNode>::invalid();
        let ranks = [((node, 0), (Group::Paint, 2)), ((node, 1), (Group::Surface, 1))].into();
        let tile_key = tile(1, 3, 0);
        let runway =
            TileLayout { key: tile_key, runway: vec![238, 239], above_runways: false, ranks };
        assert_eq!(runway.key(node, 0, 224), ranked(RUNWAY_PAINT, 2));
        assert_eq!(runway.key(node, 1, 238), ranked(RUNWAY, 1));
        assert_eq!(runway.key(node, 1, 239), ranked(RUNWAY, 1));
        // Any other colour of a runway object, and any primitive of another object, keep the
        // tile's key plus their rank.
        assert_eq!(runway.key(node, 1, 57), tile_key + 1);
        let other = TileLayout { runway: vec![], ..runway };
        assert_eq!(other.key(node, 1, 238), tile_key + 1);
        assert_eq!(other.key(node, 5, 238), tile_key);
        // An apron its model puts over the runways: its surfaces over the runway's, under its
        // markings; and the same through the runway's own colours, which stay the runway's.
        let apron = TileLayout { above_runways: true, ..other };
        assert_eq!(apron.key(node, 1, 57), ranked(APRON_OVER, 1));
        assert!(RUNWAY + 3 < apron.key(node, 1, 57) && apron.key(node, 1, 57) < PAINT);
        assert_eq!(apron.key(node, 0, 224), ranked(RUNWAY_PAINT, 2));
    }

    #[test]
    fn real_scale_goes_by_library() {
        use super::real_scale;
        // The tank of Central Europe's library, also in the theaters built from it.
        assert_eq!(real_scale("central_europe_077"), 0.2);
        assert_eq!(real_scale("ukraine_077"), 0.2);
        // Shape 76 is a mobile SAM there, a trawler in Cuba's library.
        assert_eq!(real_scale("cuba_076"), 0.25);
        // Hangars, control towers, the region's own models and special targets keep their size.
        assert_eq!(real_scale("central_europe_040"), 1.0);
        assert_eq!(real_scale("central_europe_039"), 1.0);
        assert_eq!(real_scale("ukraine_110"), 1.0);
        assert_eq!(real_scale("special_targets_013"), 1.0);
        // A special target is as big in place of a level 2 tile object as of a level 1 one.
        let special = |unit| super::tile_model_scale("special_targets_009", unit);
        assert_eq!(special(4.0), special(1.0));
    }

    #[test]
    fn sam_site_vehicles_are_hot() {
        use super::hot_tile_mesh;
        assert!(hot_tile_mesh("ukraine_033_lod0_s1v0"));
        assert!(hot_tile_mesh("central_europe_038_lod1_s1v0_part1"));
        assert!(hot_tile_mesh("persian_gulf_052_lod0_s1v0_lines_pal_239"));
        assert!(hot_tile_mesh("special_targets_036_lod0_s1v0"));
        assert!(!hot_tile_mesh("special_targets_035_lod0_s1v1"));
        // The revetment, the wreck, other libraries' shapes and other models stay warm.
        assert!(!hot_tile_mesh("cuba_033_lod0"));
        assert!(!hot_tile_mesh("cuba_033_lod0_s1v1"));
        assert!(!hot_tile_mesh("north_cape_033_lod0_s1v0"));
        assert!(!hot_tile_mesh("central_europe_040_lod0_s1v0"));
    }

    /// Plane hulls from the CE models: inside a mountain range collides, above it doesn't, and
    /// flat airbase surfaces never contain points above the ground.
    #[test]
    fn hulls_from_model_planes() {
        let Ok(data) = std::fs::read(crate::asset_path::asset("models/central_europe.glb")) else {
            return;
        };
        let n = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + n]).unwrap();
        let hull = |name: &str| {
            let node = j["nodes"].as_array().unwrap().iter().find(|x| x["name"] == name).unwrap();
            let planes = node["extras"]["planes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let v: Vec<f32> =
                        p.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
                    [v[0], v[1], v[2], v[3]]
                })
                .collect();
            CollisionHull {
                planes,
                radius: node["extras"]["radius"].as_f64().unwrap() as f32,
                surface: None,
            }
        };
        // The first mountain range model (attribute 149) in the file.
        let nodes = j["nodes"].as_array().unwrap();
        let range =
            nodes.iter().find(|n| n["extras"]["attr"] == 149).unwrap()["name"].as_str().unwrap();
        let mountain = hull(&format!("{range}_lod0"));
        assert!(mountain.contains(bevy::math::Vec3::new(0.0, 10.0, 0.0)));
        assert!(!mountain.contains(bevy::math::Vec3::new(0.0, 400.0, 0.0)));
        let airbase = hull("central_europe_021_lod0");
        assert!(!airbase.contains(bevy::math::Vec3::new(0.0, 2.0, 0.0)));
        // The top over the mountain's centre is inside it, just above it is not.
        let up = bevy::math::Vec3::Y;
        let top = mountain.top(bevy::math::Vec3::ZERO, up).expect("over the mountain");
        assert!(top > 10.0 && top < 400.0, "{top}");
        assert!(mountain.contains(up * (top - 1.0)) && !mountain.contains(up * (top + 1.0)));
        assert_eq!(mountain.top(bevy::math::Vec3::new(1e5, 0.0, 0.0), up), None);
    }

    /// The JSON part of a model file (None without the assets).
    fn glb_json(stem: &str) -> Option<serde_json::Value> {
        let data = std::fs::read(crate::asset_path::asset(&format!("models/{stem}.glb"))).ok()?;
        let n = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&data[20..20 + n]).ok()
    }

    /// Every model that refers to another file's (the carriers, the Krivak) has nothing of its own
    /// and names a model there.
    #[test]
    fn model_refs_name_models() {
        let mut refs = 0;
        for id in stealth_host::theater::THEATERS.iter().map(|t| t.0) {
            let Some(j) = glb_json(id) else { return };
            for node in j["nodes"].as_array().unwrap() {
                let Some(r) = node["extras"]["ref"].as_str() else { continue };
                let name = node["name"].as_str().unwrap();
                assert!(node.get("children").is_none() && node.get("mesh").is_none(), "{name}");
                let (file, _) = r.rsplit_once('_').unwrap();
                let target = glb_json(file).unwrap_or_else(|| panic!("{name}: no {file}.glb"));
                let model = target["nodes"].as_array().unwrap().iter().find(|n| n["name"] == r);
                let model = model.unwrap_or_else(|| panic!("{name}: no {r}"));
                assert!(model["children"].as_array().is_some_and(|c| !c.is_empty()), "{r}");
                assert_eq!(node["extras"]["attr"], model["extras"]["attr"], "{name}");
                refs += 1;
            }
        }
        // The carriers: two each in six theaters, one in Cuba's and Korea's; the North Cape's
        // Krivak.
        assert_eq!(refs, 15);
    }
}
