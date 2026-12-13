//! Ambient birds: now and then a buzzard, sometimes two or a few together, flying low over the
//! land near the viewpoint (below `MAX_AGL_M`, about 300 ft over the ground). Drawn only: the
//! simulation never sees them, and each player sees birds of their own.
//!
//! A bird flies straight while it flaps its wings; gliding, it flies on straight or turns with
//! its wings nearly level (`MAX_BANK`), drifting down in a straight glide and holding or
//! gaining a little height in a turn as if on a thermal. It flaps again when it has sunk too
//! low, and turns away from water ahead.
//!
//! No birds at night, in a storm, in rain or strong wind (`WINDY_KT`), out at sea or with the
//! viewpoint high above the ground (`EYE_AGL_M`): none come then, and those about fly on until
//! they are far enough away to go (`GONE_M`).
//!
//! The poses are separate models in `assets/models/birds.glb` (tools/models/birds.py):
//! `FLAP_POSES` steps of one wingbeat, then the glide pose. A bird's parts swap meshes
//! between them; no skinning.
//!
//! Test aid: `SM89_BIRDS=<seconds>[,<metres>]` makes a sighting that often (mean), lets more
//! birds about at once and, with a distance, places the sightings that far from the viewpoint.

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoAutoAabb;
use bevy::gltf::{Gltf, GltfMesh, GltfNode};
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{MeshTag, PrimitiveTopology};
use bevy::prelude::*;

use crate::camera::EyeCamera;
use crate::models::ModelLibrary;
use crate::palette::Palette;
use crate::palette_material::{LEVEL_AIRCRAFT, TAG_WARM, mesh_tag};
use crate::settings::AppState;
use crate::world::{FloatingOrigin, WU, WorldPos};

pub struct BirdsPlugin;

impl Plugin for BirdsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Flock>().add_systems(OnExit(AppState::Flight), cleanup).add_systems(
            Update,
            (load_poses, sightings, fly)
                .chain()
                .run_if(resource_exists::<Palette>)
                .run_if(in_state(AppState::Flight)),
        );
    }
}

/// The poses' file, its models `birds_000`..: one wingbeat in `FLAP_POSES` steps, the first
/// with the wings level on the upstroke, then the glide pose.
const FILE: &str = "birds";
const FLAP_POSES: usize = 16;
const GLIDE_POSE: usize = FLAP_POSES;

/// Height band over the ground (metres): a bird keeps above the lower and never climbs past the
/// upper (300 ft); its chosen height lies in `CRUISE_AGL_M`.
const MIN_AGL_M: f64 = 12.0;
const MAX_AGL_M: f64 = 88.0;
const CRUISE_AGL_M: (f32, f32) = (22.0, 84.0);
/// A gliding bird that has sunk this far below its chosen height flaps again (metres).
const SUNK_M: f64 = 12.0;
/// Air speed flapping and gliding (m/s, a buzzard's).
const FLAP_SPEED: (f32, f32) = (12.0, 15.0);
const GLIDE_SPEED: (f32, f32) = (10.0, 12.5);
/// Wingbeats a second.
const FLAP_RATE: (f32, f32) = (2.2, 3.0);
/// How long it flaps and glides at a time (s).
const FLAP_TIME: (f32, f32) = (1.5, 5.0);
const GLIDE_TIME: (f32, f32) = (3.0, 12.0);
/// A glide is straight this often, else a flat turn banked between `TURN_BANK` (radians).
const STRAIGHT_GLIDES: f32 = 0.45;
const TURN_BANK: (f32, f32) = (0.04, 0.1);
/// The steepest bank (about 6 degrees), and how fast the bank changes (radians a second).
const MAX_BANK: f32 = 0.105;
const BANK_RATE: f32 = 0.07;
/// Climb flapping, sink in a straight glide, the best a turning glide holds (m/s).
const CLIMB: f32 = 1.5;
const SINK: (f32, f32) = (0.4, 1.5);
const THERMAL: f32 = 0.5;
/// Wingspan scale of a bird (the model's span is 1.2 m): a buzzard or a kite.
const SIZE: (f32, f32) = (0.95, 1.35);
/// Water this far ahead turns a bird away (metres), looked for this often (s).
const SHORE_LOOK_M: f64 = 180.0;
const SHORE_LOOK_S: f32 = 0.5;

/// Seconds between sightings: at least `MIN_WAIT`, then on average `MEAN_WAIT` more (random,
/// so never regular); the first comes `FIRST_WAIT` into the flight.
const MIN_WAIT: f32 = 8.0;
const MEAN_WAIT: f32 = 25.0;
const FIRST_WAIT: (f32, f32) = (5.0, 30.0);
/// Birds about at most.
const MAX_BIRDS: usize = 10;
/// A sighting's birds: alone mostly, a pair or a few together now and then.
const GROUP: [(f32, usize); 4] = [(0.6, 1), (0.25, 2), (0.1, 3), (0.05, 4)];
/// Where a sighting is: this far from the viewpoint (metres, across the ground), within
/// `AHEAD` (radians) either side of where it looks. Further out a bird is a few pixels of
/// brown, lost against the ground.
const NEAR_M: (f32, f32) = (70.0, 380.0);
const AHEAD: f32 = 0.6;
/// A sighting's birds fly across the view, within `ACROSS` (radians) of square to it: seen
/// side-on they show their wings.
const ACROSS: f32 = 0.7;
/// A group's birds keep this far apart (metres).
const SPREAD_M: (f32, f32) = (12.0, 60.0);
/// Land all round a sighting's place (metres): not over a lake or off a coast.
const LAND_ROUND_M: f64 = 300.0;
/// Birds further than this from the viewpoint go (metres, across the ground).
const GONE_M: f64 = 1500.0;

/// No sightings with the viewpoint higher than this over the ground (metres): from higher up
/// they would be specks far below.
const EYE_AGL_M: f64 = 200.0;
/// A sighting's height over the ground: around the viewpoint's (metres either way; within
/// `CRUISE_AGL_M`), and if that is below the viewpoint, far enough out to be at most `MAX_DIP`
/// (radians) below the horizon: a cockpit hides most of what lies further down.
const NEAR_LEVEL_M: (f32, f32) = (-12.0, 15.0);
const MAX_DIP: f32 = 0.12;
/// Daylight (`sky::Sky::day`) the birds need: the sun a little above the horizon.
const DAYLIGHT: f32 = 0.85;
/// Wind (mean or gusts, knots) that keeps the birds down.
const WINDY_KT: f32 = 20.0;
const GUSTY_KT: f32 = 28.0;

/// The loaded poses, the next sighting.
#[derive(Resource, Default)]
struct Flock {
    file: Option<Handle<Gltf>>,
    /// Per pose, its parts' meshes (one per colour, the same colours in every pose).
    poses: Vec<Vec<Handle<Mesh>>>,
    /// The colour of each part.
    colours: Vec<u8>,
    /// A box round every pose (model units), the parts' culling bounds.
    aabb: Option<Aabb>,
    /// Seconds to the next sighting (None until the flight's first is set).
    wait: Option<f32>,
    rng: Rng,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Flap,
    Glide,
}

/// A bird in flight.
#[derive(Component)]
struct Bird {
    /// Bevy world position (metres).
    pos: DVec3,
    /// Heading (radians from north, clockwise), air speed and climb (m/s).
    heading: f32,
    speed: f32,
    climb: f32,
    /// Bank (radians, right wing down positive) and the bank it is rolling to.
    bank: f32,
    want_bank: f32,
    mode: Mode,
    /// Seconds left in this mode (a flap ends at the end of a wingbeat).
    left: f32,
    /// The wingbeat 0..1 and wingbeats a second.
    beat: f32,
    rate: f32,
    flap_speed: f32,
    glide_speed: f32,
    /// The height over the ground it keeps to (metres).
    agl: f32,
    /// Seconds to the next look for water ahead.
    look: f32,
    /// The pose shown and the parts showing it.
    pose: usize,
    parts: Vec<Entity>,
}

#[derive(Default)]
struct Rng(u32);

impl Rng {
    fn f(&mut self) -> f32 {
        if self.0 == 0 {
            self.0 = 0x9E37_79B9;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.f()
    }

    fn sign(&mut self) -> f32 {
        if self.f() < 0.5 { -1.0 } else { 1.0 }
    }

    /// Seconds to the next sighting.
    fn wait(&mut self, mean: f32, min: f32) -> f32 {
        min - mean * (1.0 - self.f()).max(1e-6).ln()
    }
}

/// `SM89_BIRDS=<seconds>[,<metres>]`: the mean wait between sightings and their distance (a
/// test aid).
fn test_aid() -> Option<(f32, Option<f32>)> {
    let v = std::env::var("SM89_BIRDS").ok()?;
    let mut it = v.split(',');
    let wait = it.next()?.trim().parse().ok()?;
    Some((wait, it.next().and_then(|m| m.trim().parse().ok())))
}

fn cleanup(mut commands: Commands, birds: Query<Entity, With<Bird>>, mut flock: ResMut<Flock>) {
    for e in &birds {
        commands.entity(e).try_despawn();
    }
    flock.wait = None;
}

/// Builds the poses' meshes once their file is loaded.
fn load_poses(
    mut flock: ResMut<Flock>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    gltf_meshes: Res<Assets<GltfMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !flock.poses.is_empty() {
        return;
    }
    let file = flock.file.get_or_insert_with(|| library.load(&server, FILE)).clone();
    let Some(g) = gltfs.get(&file) else { return };
    let material_names: std::collections::HashMap<_, &str> =
        g.named_materials.iter().map(|(n, h)| (h.id(), n.as_ref())).collect();
    let mut poses = Vec::new();
    let mut colours: Vec<u8> = Vec::new();
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for k in 0..=GLIDE_POSE {
        // The pose's triangles by palette colour (model units).
        let mut parts: Vec<(u8, Vec<[Vec3; 3]>)> = Vec::new();
        let node = g.named_nodes.get(format!("{FILE}_{k:03}_lod0").as_str());
        let mesh_of = node.and_then(|n| nodes.get(n)).and_then(|n| n.mesh.as_ref());
        for prim in mesh_of.and_then(|m| gltf_meshes.get(m)).iter().flat_map(|m| &m.primitives) {
            let colour = prim
                .material
                .as_ref()
                .and_then(|m| material_names.get(&m.id()))
                .and_then(|n| crate::palette::index_from_name(n))
                .unwrap_or(15);
            let Some(m) = meshes.get(&prim.mesh) else { continue };
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                m.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                continue;
            };
            let idx: Vec<usize> = match m.indices() {
                Some(i) => i.iter().collect(),
                None => (0..p.len()).collect(),
            };
            let tris = idx
                .as_chunks::<3>()
                .0
                .iter()
                .filter_map(|t| {
                    Some([p.get(t[0])?, p.get(t[1])?, p.get(t[2])?].map(|v| Vec3::from(*v)))
                })
                .collect();
            parts.push((colour, tris));
        }
        if parts.is_empty() {
            warn!("birds: {FILE}.glb has no pose {k}");
            flock.poses = vec![vec![]];
            return;
        }
        if k == 0 {
            colours = parts.iter().map(|p| p.0).collect();
            colours.dedup();
        }
        let mut pose = Vec::new();
        for &c in &colours {
            let tris: Vec<[Vec3; 3]> =
                parts.iter().filter(|p| p.0 == c).flat_map(|p| p.1.iter().copied()).collect();
            for v in tris.iter().flatten() {
                (lo, hi) = (lo.min(*v), hi.max(*v));
            }
            pose.push(meshes.add(mesh(&tris)));
        }
        poses.push(pose);
    }
    flock.poses = poses;
    flock.colours = colours;
    flock.aabb = Some(Aabb::from_min_max(lo, hi));
}

/// A mesh of separate triangles, kept in the main world too (the VR renderer reads it).
fn mesh(tris: &[[Vec3; 3]]) -> Mesh {
    let pos: Vec<[f32; 3]> = tris.iter().flatten().map(|v| v.to_array()).collect();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m
}

/// What the birds need of the world: the ground's height and where the water is.
struct Ground<'a> {
    theater: Option<&'a crate::world::Theater>,
    relief: Option<stealth_sim::relief::Relief>,
    scenery: Option<&'a crate::scenery::Scenery>,
}

impl Ground<'_> {
    /// The ground's height (metres) under a Bevy world point: the hills or a mountain.
    fn height(&self, p: DVec3) -> f64 {
        let hills = self.theater.map_or(0.0, |t| t.hills.ground_m(p.x, -p.z) as f64);
        let mountain = self.relief.as_ref().map_or(0.0, |r| {
            // `sim_render::map_point` backwards.
            r.surface_m(p.x / (32.0 * WU), 0x8000 as f64 + p.z / (32.0 * WU))
        });
        hills.max(mountain)
    }

    fn water(&self, p: DVec3) -> bool {
        self.scenery.is_some_and(|s| s.is_water(DVec2::new(p.x, -p.z)))
    }
}

/// Whether birds are out: daylight, fair weather, not much wind.
fn fair(
    sky: &crate::sky::Sky,
    tod: &crate::palette::TimeOfDay,
    weather: &crate::weather::WeatherState,
) -> bool {
    let day = if sky.on { sky.day >= DAYLIGHT } else { !tod.night_mission };
    let calm = weather.wind.kt < WINDY_KT && weather.wind.gust_kt < GUSTY_KT;
    day && calm && !weather.weather.has_storms() && !weather.raining()
}

/// A forward unit vector (Bevy, level) for a heading.
fn forward(heading: f32) -> DVec3 {
    DVec3::new(heading.sin() as f64, 0.0, -heading.cos() as f64)
}

/// The viewpoint's camera: the flight's eye or the free camera (`--freecam`).
type Eye = Or<(With<EyeCamera>, With<crate::freecam::FreeCam>)>;

/// Now and then birds come into view near the viewpoint; far ones go.
#[allow(clippy::too_many_arguments)]
fn sightings(
    mut commands: Commands,
    mut flock: ResMut<Flock>,
    birds: Query<(Entity, &Bird)>,
    eye: Query<&GlobalTransform, Eye>,
    origin: Res<FloatingOrigin>,
    time: Res<Time<Virtual>>,
    real: Res<Time<Real>>,
    palette: Res<Palette>,
    sky: Option<Res<crate::sky::Sky>>,
    tod: Option<Res<crate::palette::TimeOfDay>>,
    weather: Option<Res<crate::weather::WeatherState>>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    combat: Option<Res<crate::combat::Combat>>,
) {
    let Some(eye) = eye.iter().next() else { return };
    let at = origin.origin + eye.translation().as_dvec3();
    // The far ones go.
    for (e, b) in &birds {
        if (b.pos - at).xz().length() > GONE_M {
            commands.entity(e).try_despawn();
        }
    }
    if flock.poses.first().is_none_or(|p| p.is_empty()) {
        return;
    }
    let f = &mut *flock;
    if f.rng.0 == 0 {
        f.rng.0 = (real.elapsed().as_nanos() as u32) | 1;
    }
    let aid = test_aid();
    let (mean, min, most) = match aid {
        Some((s, _)) => (s.max(0.1), 0.0, MAX_BIRDS * 3),
        None => (MEAN_WAIT, MIN_WAIT, MAX_BIRDS),
    };
    let wait =
        f.wait.get_or_insert_with(|| if aid.is_some() { 0.0 } else { f.rng.range(FIRST_WAIT) });
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    f.wait = Some(f.rng.wait(mean, min));
    // Until the scenery is up nothing is known to be water.
    if scenery.is_none() {
        return;
    }
    let ground = Ground {
        theater: theater.as_deref(),
        relief: combat.as_ref().map(|c| c.sim.relief()),
        scenery: scenery.as_deref(),
    };
    let (Some(sky), Some(tod), Some(weather)) = (sky, tod, weather) else { return };
    let eye_agl = at.y - ground.height(at);
    if !fair(&sky, &tod, &weather)
        || eye_agl > EYE_AGL_M
        || ground.water(at)
        || birds.iter().count() >= most
    {
        return;
    }
    // How high: about the viewpoint's height, and from below it far enough out to be seen.
    let agl = (eye_agl as f32 + f.rng.range(NEAR_LEVEL_M)).clamp(CRUISE_AGL_M.0, CRUISE_AGL_M.1);
    let reach = (eye_agl as f32 - agl).max(0.0) / MAX_DIP.tan();
    let near = match aid.and_then(|a| a.1) {
        Some(m) => (m * 0.8, m * 1.2),
        None => (NEAR_M.0.max(reach), NEAR_M.1.max(reach * 1.3)),
    };
    // Where: ahead of the view, over land with land all round.
    let look = eye.forward().as_vec3();
    let view = if look.xz().length() > 0.1 { look.x.atan2(-look.z) } else { 0.0 };
    let bearing = view + AHEAD * (2.0 * f.rng.f() - 1.0);
    let place = at + forward(bearing) * f.rng.range(near) as f64;
    let wet = |p: DVec3| ground.water(p);
    if wet(place)
        || (0..6)
            .any(|k| wet(place + forward(k as f32 * std::f32::consts::TAU / 6.0) * LAND_ROUND_M))
    {
        return;
    }
    let mut n = 1;
    let mut roll = f.rng.f();
    for (p, k) in GROUP {
        if roll < p {
            n = k;
            break;
        }
        roll -= p;
    }
    let n = n.min(most - birds.iter().count());
    let heading =
        bearing + f.rng.sign() * std::f32::consts::FRAC_PI_2 + f.rng.range((-ACROSS, ACROSS));
    let tag = MeshTag(mesh_tag(LEVEL_AIRCRAFT, 0, false) | TAG_WARM);
    let aabb = f.aabb.unwrap_or_default();
    for k in 0..n {
        let r = &mut f.rng;
        // The others behind and beside the first.
        let off = if k == 0 {
            DVec3::ZERO
        } else {
            let side = forward(heading + std::f32::consts::FRAC_PI_2)
                * (r.sign() * r.range(SPREAD_M)) as f64;
            side - forward(heading) * r.range(SPREAD_M) as f64
        };
        let pos = place + off;
        let agl = (agl + r.range((-8.0, 8.0))).clamp(CRUISE_AGL_M.0, CRUISE_AGL_M.1);
        let size = r.range(SIZE);
        let mode = if r.f() < 0.5 { Mode::Flap } else { Mode::Glide };
        let mut bird = Bird {
            pos: DVec3::new(pos.x, ground.height(pos) + agl as f64, pos.z),
            heading: heading + r.range((-0.3, 0.3)),
            speed: 0.0,
            climb: 0.0,
            bank: 0.0,
            want_bank: 0.0,
            mode,
            left: 0.0,
            beat: r.f(),
            rate: r.range(FLAP_RATE),
            flap_speed: r.range(FLAP_SPEED),
            glide_speed: r.range(GLIDE_SPEED),
            agl,
            look: r.range((0.0, SHORE_LOOK_S)),
            pose: usize::MAX,
            parts: Vec::new(),
        };
        if mode == Mode::Flap {
            start_flap(&mut bird, r);
        } else {
            start_glide(&mut bird, r);
            bird.bank = bird.want_bank;
        }
        bird.speed = if mode == Mode::Flap { bird.flap_speed } else { bird.glide_speed };
        let parts: Vec<Entity> = f
            .colours
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                commands
                    .spawn((
                        Mesh3d(f.poses[GLIDE_POSE][i].clone()),
                        MeshMaterial3d(palette.material(c)),
                        tag.clone(),
                        aabb,
                        NoAutoAabb,
                        bevy::light::NotShadowCaster,
                    ))
                    .id()
            })
            .collect();
        bird.parts = parts.clone();
        let scale = crate::player::AIRCRAFT_MODEL_SCALE as f32 * size;
        commands
            .spawn((
                WorldPos(bird.pos),
                Transform::from_scale(Vec3::splat(scale)),
                Visibility::default(),
                bird,
            ))
            .add_children(&parts);
    }
}

fn start_flap(b: &mut Bird, r: &mut Rng) {
    b.mode = Mode::Flap;
    b.left = r.range(FLAP_TIME);
    b.want_bank = 0.0;
}

fn start_glide(b: &mut Bird, r: &mut Rng) {
    b.mode = Mode::Glide;
    b.left = r.range(GLIDE_TIME);
    b.want_bank = if r.f() < STRAIGHT_GLIDES { 0.0 } else { r.sign() * r.range(TURN_BANK) };
}

/// Flies the birds and shows each its pose.
fn fly(
    mut flock: ResMut<Flock>,
    mut birds: Query<(&mut Bird, &mut WorldPos, &mut Transform)>,
    mut parts: Query<&mut Mesh3d>,
    time: Res<Time<Virtual>>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    combat: Option<Res<crate::combat::Combat>>,
) {
    let dt = time.delta_secs().min(0.1);
    if dt <= 0.0 || birds.is_empty() {
        return;
    }
    let ground = Ground {
        theater: theater.as_deref(),
        relief: combat.as_ref().map(|c| c.sim.relief()),
        scenery: scenery.as_deref(),
    };
    let f = &mut *flock;
    for (mut b, mut wp, mut tf) in &mut birds {
        let b = &mut *b;
        step(b, dt, &ground, &mut f.rng);
        wp.0 = b.pos;
        let pitch = (b.climb / b.speed.max(1.0)).atan();
        tf.rotation = Quat::from_rotation_y(-b.heading)
            * Quat::from_rotation_x(pitch)
            * Quat::from_rotation_z(-b.bank);
        let pose = match b.mode {
            Mode::Flap => ((b.beat * FLAP_POSES as f32) as usize).min(FLAP_POSES - 1),
            Mode::Glide => GLIDE_POSE,
        };
        if pose != b.pose {
            b.pose = pose;
            for (i, &e) in b.parts.iter().enumerate() {
                if let (Ok(mut m), Some(h)) = (parts.get_mut(e), f.poses[pose].get(i)) {
                    m.0 = h.clone();
                }
            }
        }
    }
}

/// One step of a bird's flight.
fn step(b: &mut Bird, dt: f32, ground: &Ground, r: &mut Rng) {
    let floor = ground.height(b.pos);
    let agl = b.pos.y - floor;
    // Water ahead: turn away from it, towards the side with land.
    b.look -= dt;
    if b.look <= 0.0 {
        b.look = SHORE_LOOK_S;
        if ground.water(b.pos + forward(b.heading) * SHORE_LOOK_M) {
            let right = !ground.water(b.pos + forward(b.heading + 0.8) * SHORE_LOOK_M);
            let left = !ground.water(b.pos + forward(b.heading - 0.8) * SHORE_LOOK_M);
            let side = match (left, right) {
                (true, false) => -1.0,
                (false, true) => 1.0,
                _ if b.bank != 0.0 => b.bank.signum(),
                _ => r.sign(),
            };
            match b.mode {
                // It glides into the turn when this wingbeat ends.
                Mode::Flap => b.left = 0.0,
                Mode::Glide => {
                    b.want_bank = side * MAX_BANK;
                    b.left = b.left.max(6.0);
                }
            }
        }
    }
    b.left -= dt;
    match b.mode {
        Mode::Flap => {
            b.beat += b.rate * dt;
            if b.beat >= 1.0 {
                b.beat -= 1.0;
                // A flap ends with a wingbeat, the wings level.
                if b.left <= 0.0 && agl > b.agl as f64 - SUNK_M {
                    start_glide(b, r);
                    b.beat = 0.0;
                }
            }
        }
        Mode::Glide => {
            let low = agl < b.agl as f64 - SUNK_M;
            if b.left <= 0.0 || low {
                // Level the wings first, then flap.
                b.want_bank = 0.0;
                if b.bank == 0.0 {
                    start_flap(b, r);
                    b.beat = 0.0;
                    if low {
                        b.left = b.left.max(3.0);
                    }
                }
            }
        }
    }
    // Roll towards the wanted bank, turning by it (a coordinated turn).
    let want = b.want_bank.clamp(-MAX_BANK, MAX_BANK);
    b.bank += (want - b.bank).clamp(-BANK_RATE * dt, BANK_RATE * dt);
    let speed = if b.mode == Mode::Flap { b.flap_speed } else { b.glide_speed };
    b.speed += (speed - b.speed) * (dt * 0.5).min(1.0);
    b.heading += 9.81 * b.bank.tan() / b.speed.max(1.0) * dt;
    // Climb or sink towards its height over the ground.
    let err = (b.agl as f64 + floor - b.pos.y) as f32 * 0.2;
    let climb = match b.mode {
        Mode::Flap => err.clamp(-SINK.1, CLIMB),
        Mode::Glide if b.bank.abs() > 0.02 => err.clamp(-SINK.1, THERMAL),
        Mode::Glide => err.clamp(-SINK.1, -SINK.0),
    };
    b.climb += (climb - b.climb) * dt.min(1.0);
    let v = forward(b.heading) * b.speed as f64 + DVec3::Y * b.climb as f64;
    b.pos += v * dt as f64;
    let floor = ground.height(b.pos);
    b.pos.y = b.pos.y.clamp(floor + MIN_AGL_M, floor + MAX_AGL_M);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bird(mode: Mode) -> Bird {
        Bird {
            pos: DVec3::new(0.0, 50.0, 0.0),
            heading: 0.3,
            speed: 13.0,
            climb: 0.0,
            bank: 0.0,
            want_bank: 0.0,
            mode,
            left: 4.0,
            beat: 0.0,
            rate: 2.5,
            flap_speed: 13.0,
            glide_speed: 11.0,
            agl: 50.0,
            look: 10.0,
            pose: 0,
            parts: vec![],
        }
    }

    fn flat() -> Ground<'static> {
        Ground { theater: None, relief: None, scenery: None }
    }

    #[test]
    fn flapping_flies_straight_and_glides_turn_flat() {
        let ground = flat();
        let mut rng = Rng(7);
        let mut b = bird(Mode::Flap);
        let mut flapped = 0.0;
        let mut turned = false;
        for _ in 0..60 * 600 {
            let (mode, heading) = (b.mode, b.heading);
            step(&mut b, 1.0 / 60.0, &ground, &mut rng);
            assert!(b.bank.abs() <= MAX_BANK + 1e-6, "bank {}", b.bank);
            if mode == Mode::Flap && b.mode == Mode::Flap {
                assert_eq!(b.heading, heading, "a flapping bird flies straight");
                assert_eq!(b.bank, 0.0);
                flapped += 1.0 / 60.0;
            }
            turned |= b.heading != heading;
            let agl = b.pos.y;
            assert!((MIN_AGL_M..=MAX_AGL_M).contains(&agl), "height {agl}");
        }
        assert!(flapped > 30.0 && turned, "flapped {flapped} s, turned {turned}");
    }

    #[test]
    fn a_sunk_glider_flaps_back_up() {
        let ground = flat();
        let mut rng = Rng(3);
        let mut b = bird(Mode::Glide);
        b.left = 1000.0;
        b.pos.y = 20.0;
        for _ in 0..60 * 20 {
            step(&mut b, 1.0 / 60.0, &ground, &mut rng);
        }
        assert!(b.pos.y > 30.0, "height {}", b.pos.y);
    }

    #[test]
    fn waits_are_random_but_never_short() {
        let mut rng = Rng(11);
        let w: Vec<f32> = (0..2000).map(|_| rng.wait(MEAN_WAIT, MIN_WAIT)).collect();
        let mean = w.iter().sum::<f32>() / w.len() as f32;
        assert!(w.iter().all(|&x| x >= MIN_WAIT));
        assert!((mean - MIN_WAIT - MEAN_WAIT).abs() < 4.0, "mean {mean}");
    }
}
