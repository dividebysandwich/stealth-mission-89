//! The flown jet's afterburner plumes (shader: assets/shaders/flame.wgsl): translucent nested
//! cones behind each nozzle (`AircraftSpec::nozzles`, sized to their radius), drawn additively
//! while the afterburner burns. A yellow-white core with shock diamonds (fading with altitude),
//! a sheath blue-violet at the nozzle turning orange, and the nozzle's glowing exit; brighter
//! and longer with the afterburner's setting, longer in thinner air. With local lighting on, a
//! flickering point light behind the nozzle lights the aircraft and what is near it (not the
//! cockpit).
//!
//! Every other jet (AI aircraft, wingmen, other players, the menu scenes) draws the same plumes
//! in place of its model's classic flame cones (`_s13v1`, shown while airborne): `model_nozzles`
//! finds each cone's nozzle, `ModelPlumes` holds the plumes' shared mesh and material, burning
//! as at `OTHERS_SETTING`.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::flight::{Aircraft, FlightConstants, Player};

const SHADER: &str = "shaders/flame.wgsl";

/// Sides of the cones and rings along them.
const SIDES: usize = 16;
const RINGS: usize = 12;
/// The core's and the sheath's length (m) and radius at the nozzle, the nozzle exit's radius
/// (the F-16's: tools/models/aircraft.py; other nozzles scale the plume across).
const CORE: (f32, f32) = (2.8, 0.4);
const SHEATH: (f32, f32) = (6.0, 0.46);
const EXIT: f32 = 0.45;
/// The plume's length at the lowest setting (share of the full one), and how much longer it
/// grows by 40000 ft.
const MIN_LENGTH: f32 = 0.65;
const ALTITUDE_LENGTH: f32 = 0.4;
/// The shock diamonds fade out by this altitude (ft).
const DIAMONDS_ALT: f32 = 30000.0;
/// The point light: its distance behind the nozzle (m, at the plume's full length), colour at
/// the full setting and range (m). Well aft with a short range so it fades along the airframe:
/// the tail glows, the nose stays dark.
const LIGHT_AFT: f32 = 4.0;
const LIGHT_COLOUR: Vec3 = Vec3::new(7.0, 4.0, 1.6);
const LIGHT_RANGE: f32 = 12.0;
/// Model units per metre of the aircraft models (tools/models/aircraft.py `K`).
const MODEL_UNITS: f32 = 16.384;
/// A classic flame cone (aircraft.py `flame`) starts this far ahead of its nozzle's exit (m),
/// at this share of the nozzle's radius.
const CLASSIC_AHEAD: f32 = 0.3;
const CLASSIC_RADIUS: f32 = 0.85;
/// The other jets' plumes: as the own one's at this afterburner setting, with these shock
/// diamonds.
const OTHERS_SETTING: f32 = 0.5;
const OTHERS_DIAMONDS: f32 = 0.5;

pub struct AfterburnerFlamePlugin;

impl Plugin for AfterburnerFlamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<FlameMaterial>::default())
            .add_systems(Startup, model_plumes)
            .add_systems(Update, ((attach, update).chain(), flicker_others));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FlameMaterial {
    /// x: intensity 0..1, y: seconds (flicker), z: shock diamonds 0..1.
    #[uniform(0)]
    pub params: Vec4,
}

impl Material for FlameMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(2),
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        // Seen from inside and out: both walls add up like a glowing volume.
        descriptor.primitive.cull_mode = None;
        // Additive, like the lightning.
        if let Some(fragment) = descriptor.fragment.as_mut() {
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::SrcAlpha,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Add,
                    },
                    alpha: BlendComponent::OVER,
                });
            }
        }
        Ok(())
    }
}

/// A plume (a child of the player's aircraft), behind the nozzle of this index; a box (a
/// rectangular nozzle's) or a cone.
#[derive(Component)]
struct Flame(usize, bool);

/// The first plume's point light (a child of the plume, shown with it).
#[derive(Component)]
struct FlameLight;

/// The plume's mesh in the aircraft frame from the nozzle exit, along +z (aft): uv x along
/// 0..1, y the layer (0 core, 1 sheath, 2 nozzle exit). Round cones, or with `rect` boxes of a
/// square section (its half side the cones' radius), scaled to the nozzle's rectangle.
fn flame_mesh(rect: bool) -> Mesh {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut normal: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    // A ring's points (unit radius or half side) and their normals: around the circle, or each
    // side of the square from corner to corner (flat walls).
    let ring: Vec<(Vec2, Vec2)> = if rect {
        let per = SIDES / 4;
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .into_iter()
            .flat_map(|n| {
                let along = n.perp();
                (0..=per).map(move |k| (n + along * (k as f32 / per as f32 * 2.0 - 1.0), n))
            })
            .collect()
    } else {
        (0..=SIDES)
            .map(|j| {
                let p = Vec2::from_angle(j as f32 / SIDES as f32 * std::f32::consts::TAU);
                (p, p)
            })
            .collect()
    };
    // Consecutive points of `ring` joined into walls (a square's sides are not joined round
    // their corners).
    let joined = |j: usize| !rect || !(j + 1).is_multiple_of(SIDES / 4 + 1);
    let core = |t: f32| CORE.1 * (1.0 - t).powf(0.8);
    let sheath = |t: f32| SHEATH.1 * (1.0 + 0.25 * t) * (1.0 - t * t * t).max(0.0).sqrt();
    for (layer, length, radius) in
        [(0.0, CORE.0, &core as &dyn Fn(f32) -> f32), (1.0, SHEATH.0, &sheath)]
    {
        let v0 = pos.len() as u32;
        let n = ring.len() as u32;
        for i in 0..=RINGS {
            let t = i as f32 / RINGS as f32;
            let r = radius(t);
            for &(p, nm) in &ring {
                pos.push([r * p.x, r * p.y, t * length]);
                normal.push([nm.x, nm.y, 0.0]);
                uv.push([t, layer]);
            }
        }
        for i in 0..RINGS as u32 {
            for j in (0..n - 1).filter(|&j| joined(j as usize)) {
                let (a, b) = (v0 + i * n, v0 + (i + 1) * n);
                idx.extend([a + j, b + j, b + j + 1, a + j, b + j + 1, a + j + 1]);
            }
        }
    }
    // The nozzle exit: a fan.
    let c = pos.len() as u32;
    pos.push([0.0, 0.0, 0.0]);
    normal.push([0.0, 0.0, 1.0]);
    uv.push([0.0, 2.0]);
    for &(p, _) in &ring {
        pos.push([EXIT * p.x, EXIT * p.y, 0.0]);
        normal.push([0.0, 0.0, 1.0]);
        uv.push([0.0, 2.0]);
    }
    for j in 0..ring.len() as u32 - 1 {
        idx.extend([c, c + 1 + j, c + 2 + j]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx))
}

/// The other jets' plumes: their shared mesh and material (`models.rs` spawns them).
#[derive(Resource)]
pub struct ModelPlumes {
    mesh: Handle<Mesh>,
    material: Handle<FlameMaterial>,
}

impl ModelPlumes {
    /// A plume behind a nozzle of a model (`model_nozzles`), in model units.
    pub fn bundle(&self, (at, radius): (Vec3, Vec2)) -> impl Bundle {
        let length = (MIN_LENGTH + (1.0 - MIN_LENGTH) * OTHERS_SETTING) * MODEL_UNITS;
        (
            Mesh3d(self.mesh.clone()),
            MeshMaterial3d(self.material.clone()),
            Transform::from_translation(at).with_scale((radius / EXIT).extend(length)),
        )
    }
}

fn model_plumes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FlameMaterial>>,
) {
    commands.insert_resource(ModelPlumes {
        mesh: meshes.add(flame_mesh(false)),
        material: materials.add(FlameMaterial { params: Vec4::ZERO }),
    });
}

/// The other jets' plumes flicker.
fn flicker_others(
    time: Res<Time>,
    plumes: Option<Res<ModelPlumes>>,
    mut materials: ResMut<Assets<FlameMaterial>>,
) {
    let Some(plumes) = plumes else { return };
    if let Some(mut m) = materials.get_mut(&plumes.material) {
        m.params = Vec4::new(
            0.4 + 0.6 * OTHERS_SETTING.sqrt(),
            time.elapsed_secs() % 1000.0,
            OTHERS_DIAMONDS,
            0.0,
        );
    }
}

/// The nozzles behind a model's classic flame cones (`_s13v1`, model units, aft along +z): each
/// cone's exit centre and its radii across (x, y). The cones are flat shaded: their faces are
/// joined by their corners' positions.
pub fn model_nozzles(mesh: &Mesh) -> Vec<(Vec3, Vec2)> {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return vec![];
    };
    let mut up: Vec<usize> = (0..pos.len()).collect();
    fn find(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let join = |up: &mut Vec<usize>, a: usize, b: usize| {
        let (a, b) = (find(up, a), find(up, b));
        up[a] = b;
    };
    let key = |p: [f32; 3]| p.map(|c| (c * 64.0).round() as i32);
    let mut at: std::collections::HashMap<[i32; 3], usize> = std::collections::HashMap::new();
    for (i, &p) in pos.iter().enumerate() {
        let first = *at.entry(key(p)).or_insert(i);
        join(&mut up, i, first);
    }
    // Loaded models are drawn without indices: their triangles' corners follow each other.
    let idx: Vec<usize> = match mesh.indices() {
        Some(indices) => indices.iter().collect(),
        None => (0..pos.len()).collect(),
    };
    for &[a, b, c] in idx.as_chunks::<3>().0 {
        join(&mut up, a, b);
        join(&mut up, a, c);
    }
    let mut cones: std::collections::BTreeMap<usize, Vec<Vec3>> = Default::default();
    for (i, &p) in pos.iter().enumerate() {
        let c = find(&mut up, i);
        cones.entry(c).or_default().push(Vec3::from(p));
    }
    let mut out = Vec::new();
    for points in cones.into_values() {
        let (z0, z1) =
            points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.z), b.max(p.z)));
        if z1 - z0 < 1e-3 {
            continue;
        }
        // The wide end's ring (each corner once): its middle and, for a regular polygon,
        // radius² = 2 · mean square offset along each axis.
        let mut ring: Vec<Vec3> = Vec::new();
        for p in points.iter().filter(|p| p.z < z0 + 0.02 * (z1 - z0)) {
            if !ring.iter().any(|q| q.distance_squared(*p) < 1e-4) {
                ring.push(*p);
            }
        }
        if ring.len() < 3 {
            continue;
        }
        let n = ring.len() as f32;
        let mid = ring.iter().copied().sum::<Vec3>() / n;
        let sq = ring.iter().map(|p| (p.truncate() - mid.truncate()).powf(2.0)).sum::<Vec2>() / n;
        let radius = (sq * 2.0).map(f32::sqrt) / CLASSIC_RADIUS;
        let exit = (z0 + CLASSIC_AHEAD * MODEL_UNITS).min((z0 + z1) / 2.0);
        out.push((mid.truncate().extend(exit), radius));
    }
    out
}

/// A plume per nozzle on a jet with an afterburner; none on any other. Each lit nozzle is a
/// light of its own on a twin-engined jet: the first plume's light stands for both.
fn attach(
    mut commands: Commands,
    player: Query<Entity, With<Player>>,
    flames: Query<(Entity, &Flame)>,
    k: Option<Res<FlightConstants>>,
    settings: Res<crate::settings::Settings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FlameMaterial>>,
) {
    let spec = settings.aircraft.spec();
    let nozzles = spec.nozzles;
    let rect = spec.nozzle_rect.is_some();
    let wanted = if k.is_some_and(|k| k.afterburner()) { nozzles.len() } else { 0 };
    // Another aircraft (a campaign sortie): its own plumes.
    if flames.iter().len() != wanted || flames.iter().any(|(_, f)| f.1 != rect) {
        for (e, _) in &flames {
            commands.entity(e).despawn();
        }
    } else {
        return;
    }
    let Ok(player) = player.single() else { return };
    let mesh = meshes.add(flame_mesh(rect));
    let material = materials.add(FlameMaterial { params: Vec4::ZERO });
    for (i, &at) in nozzles.iter().enumerate().take(wanted) {
        let mut flame = commands.spawn((
            Flame(i, rect),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(at),
            Visibility::Hidden,
        ));
        if i == 0 {
            flame.with_child((
                FlameLight,
                crate::lighting::LightEmitter { color: Vec3::ZERO, range: LIGHT_RANGE },
                // Behind the cockpit: it would light the panel from inside.
                crate::lighting::NotInCockpit,
                Transform::from_xyz(0.0, 0.0, LIGHT_AFT),
                Visibility::Inherited,
            ));
        }
        let flame = flame.id();
        commands.entity(player).add_child(flame);
    }
}

/// The plumes' brightness, length and shock diamonds with the afterburner, shown while it
/// burns (not with the own aircraft hidden or after the flight's end).
fn update(
    time: Res<Time>,
    player: Query<&Aircraft, With<Player>>,
    hide: Option<Res<crate::camera::HideOwnAircraft>>,
    settings: Res<crate::settings::Settings>,
    mut flames: Query<(&Flame, &mut Transform, &mut Visibility, &MeshMaterial3d<FlameMaterial>)>,
    mut materials: ResMut<Assets<FlameMaterial>>,
    mut lights: Query<&mut crate::lighting::LightEmitter, With<FlameLight>>,
) {
    let Ok(a) = player.single() else { return };
    let ab = a.afterburner.clamp(0.0, 1.0);
    let on = ab > 0.0 && a.ended.is_none() && !hide.is_some_and(|h| h.0);
    let spec = settings.aircraft.spec();
    // Across: the nozzle's radius, or its rectangle's half width and height.
    let section = spec.nozzle_rect.unwrap_or(Vec2::splat(spec.nozzle_radius)) / EXIT;
    // The plumes share their material.
    let mut set = false;
    for (flame, mut tf, mut vis, material) in &mut flames {
        let at = spec.nozzles.get(flame.0);
        let shown = on && at.is_some();
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        let Some(&at) = at.filter(|_| shown) else { continue };
        let high = (a.altitude / 40000.0).clamp(0.0, 1.0);
        let length = (MIN_LENGTH + (1.0 - MIN_LENGTH) * ab) * (1.0 + ALTITUDE_LENGTH * high);
        tf.translation = at;
        tf.scale = section.extend(length);
        if !set && let Some(mut m) = materials.get_mut(&material.0) {
            set = true;
            let diamonds = (1.0 - a.altitude / DIAMONDS_ALT).clamp(0.0, 1.0);
            m.params =
                Vec4::new(0.4 + 0.6 * ab.sqrt(), time.elapsed_secs() % 1000.0, diamonds, 0.0);
        }
    }
    // The light flickers with the flame.
    let t = time.elapsed_secs();
    let flicker = 0.85 + 0.1 * (t * 47.0).sin() + 0.05 * (t * 83.0).sin();
    for mut light in &mut lights {
        light.color = LIGHT_COLOUR * (0.5 + 0.5 * ab.sqrt()) * flicker;
    }
}
