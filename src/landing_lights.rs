//! Landing lights: a lamp under the nose shining forwards and a little down. With the local
//! lights on it is a spotlight (`lighting::Spotlight`) lighting the runway ahead; with them off
//! its beam is drawn as a translucent cone (shader: assets/shaders/beam.wgsl), never by day nor
//! the own aircraft's from the cockpit. On while the gear is down and the aircraft moves: the own
//! aircraft, the other players' and the AI aircraft taking off and landing
//! (`stealth_sim::lights::gear_down`); a helicopter's (no gear to go by) near an airfield of its
//! side, with its position lights. Never on a parked aircraft (the own one is lit standing still
//! too); dimmer by day.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::camera::{View, ViewState};
use crate::flight::{Aircraft, FlightConstants, Player};
use crate::lighting::{LightEmitter, LightingState, Spotlight};

const SHADER: &str = "shaders/beam.wgsl";

/// The lamp (where: `aircraft::landing_light`) tilted down (degrees; a helicopter's more, to
/// light where it sets down).
const TILT: f32 = 3.0;
const HELICOPTER_TILT: f32 = 20.0;
/// Colour at night and range (m) of the spotlight.
const COLOUR: Vec3 = Vec3::new(4.0, 3.8, 3.4);
const RANGE: f32 = 450.0;
/// Share of the brightness taken away in full daylight: the light's, the beam's.
const DAY_DIM: f32 = 0.7;
const BEAM_DAY_DIM: f32 = 0.9;
/// Daylight (`LightingState::daylight`) from which the beam is not drawn.
const BEAM_DAY: f32 = 0.5;
/// The beam cone's length (m), half angle (degrees, about the spotlight's), the lamp's radius
/// (m), its sides and rings along it.
const BEAM_LENGTH: f32 = 50.0;
const BEAM_ANGLE: f32 = 12.0;
const LAMP_RADIUS: f32 = 0.15;
const SIDES: usize = 16;
const RINGS: usize = 8;

pub struct LandingLightsPlugin;

impl Plugin for LandingLightsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<BeamMaterial>::default())
            .init_resource::<LandingAssets>()
            .add_systems(Update, (attach_own, update_own, beams, dim, goggles).chain());
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct BeamMaterial {
    /// x: intensity 0..1, y: tangent of the half angle, z: the lamp's radius, w: length (m).
    #[uniform(0)]
    pub params: Vec4,
    /// The beam's colour (linear rgb): warm white, as the night vision goggles show it while
    /// they are on (`goggles`); w: 1 while the water mirrors the picture (water_ssr.rs).
    #[uniform(1)]
    pub colour: Vec4,
}

/// A beam's light, warm white.
const BEAM_COLOUR: Vec3 = Vec3::new(1.0, 0.95, 0.85);
/// Through the goggles: the tube's green (linear), not its white-hot highlight, which the beams'
/// additive light would otherwise reach (gl/effects.glsl and beam.wgsl `NVG_BEAM` must say the
/// same).
const NVG_BEAM: Vec3 = Vec3::new(0.0707, 0.6995, 0.0290);

impl BeamMaterial {
    pub fn new(params: Vec4) -> Self {
        Self { params, colour: BEAM_COLOUR.extend(1.0) }
    }
}

impl Material for BeamMaterial {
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
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        // Seen from inside and out, additive like the afterburner's plume.
        descriptor.primitive.cull_mode = None;
        if let Some(fragment) = descriptor.fragment.as_mut() {
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Add,
                    },
                    // The shader's alpha is its mark for the water's mirror (`colour.w`).
                    alpha: BlendComponent {
                        src_factor: BlendFactor::Zero,
                        dst_factor: BlendFactor::OneMinusSrcAlpha,
                        operation: BlendOperation::Add,
                    },
                });
            }
        }
        Ok(())
    }
}

/// The beam's mesh and material, shared by all landing lights.
#[derive(Resource)]
pub struct LandingAssets {
    mesh: Handle<Mesh>,
    material: Handle<BeamMaterial>,
}

impl FromWorld for LandingAssets {
    fn from_world(world: &mut World) -> Self {
        let mesh = world.resource_mut::<Assets<Mesh>>().add(beam_mesh());
        let params = Vec4::new(1.0, BEAM_ANGLE.to_radians().tan(), LAMP_RADIUS, BEAM_LENGTH);
        let material = world.resource_mut::<Assets<BeamMaterial>>().add(BeamMaterial::new(params));
        Self { mesh, material }
    }
}

/// A landing light's lamp (shown while it is on).
#[derive(Component)]
pub struct LandingLight;

/// The lamp's beam cone (shown with the local lights off).
#[derive(Component)]
struct Beam;

/// The own aircraft's lamp.
#[derive(Component)]
struct OwnLandingLight;

/// The beam cone from the lamp along -z, closed at both ends: uv x 0 (lamp) .. 1 (far end).
fn beam_mesh() -> Mesh {
    cone_mesh(BEAM_LENGTH, BEAM_ANGLE, LAMP_RADIUS)
}

/// A beam cone `length` metres long with a half angle of `angle` degrees from a lamp of radius
/// `lamp` (`BeamMaterial::params` must say the same).
pub fn cone_mesh(length: f32, angle: f32, lamp: f32) -> Mesh {
    let end = length * angle.to_radians().tan();
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    for r in 0..=RINGS {
        let t = r as f32 / RINGS as f32;
        let radius = lamp + (end - lamp) * t;
        for s in 0..=SIDES {
            let a = s as f32 / SIDES as f32 * std::f32::consts::TAU;
            pos.push([radius * a.cos(), radius * a.sin(), -length * t]);
            uv.push([t, 0.0]);
        }
    }
    let mut idx = Vec::new();
    let row = SIDES as u32 + 1;
    for r in 0..RINGS as u32 {
        for s in 0..SIDES as u32 {
            let a = r * row + s;
            idx.extend_from_slice(&[a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    // Closed at both ends, all faces wound counterclockwise seen from outside (the shader draws
    // the back faces, where the view leaves it).
    for (ring, z) in [(0, 0.0), (RINGS as u32, -length)] {
        let centre = pos.len() as u32;
        pos.push([0.0, 0.0, z]);
        uv.push([-z / length, 0.0]);
        for s in 0..SIDES as u32 {
            let (a, b) = (ring * row + s, ring * row + s + 1);
            idx.extend_from_slice(&if z == 0.0 { [centre, a, b] } else { [centre, b, a] });
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx))
}

/// A landing light, off, at `at` (metres) on aircraft entity `parent` (scaled by `scale`); its
/// lamp.
pub fn spawn(
    commands: &mut Commands,
    assets: &LandingAssets,
    parent: Entity,
    at: Vec3,
    scale: f32,
    helicopter: bool,
) -> Entity {
    let tilt = if helicopter { HELICOPTER_TILT } else { TILT };
    let lamp = commands
        .spawn((
            LandingLight,
            LightEmitter { color: COLOUR, range: RANGE },
            Spotlight,
            Transform {
                translation: at / scale,
                rotation: Quat::from_rotation_x(-tilt.to_radians()),
                scale: Vec3::splat(1.0 / scale),
            },
            Visibility::Hidden,
        ))
        .with_child((
            Beam,
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ))
        .id();
    commands.entity(parent).add_child(lamp);
    lamp
}

/// The landing lights' visibility (apart from the sim objects they hang on).
pub type Lights<'w, 's> = Query<
    'w,
    's,
    &'static mut Visibility,
    (With<LandingLight>, Without<crate::sim_render::SimObject>),
>;

/// Turns landing light `e` on or off.
pub fn set(lights: &mut Lights, e: Entity, on: bool) {
    if let Ok(mut v) = lights.get_mut(e) {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn attach_own(
    mut commands: Commands,
    assets: Res<LandingAssets>,
    settings: Res<crate::settings::Settings>,
    player: Query<Entity, With<Player>>,
    own: Query<(), With<OwnLandingLight>>,
) {
    let Ok(player) = player.single() else { return };
    if !own.is_empty() {
        return;
    }
    // The player's entity is on the ground under the model's origin.
    let spec = settings.aircraft.spec();
    let at = crate::aircraft::landing_light(spec.model_number()) + Vec3::Y * spec.model_lift;
    let lamp = spawn(&mut commands, &assets, player, at, 1.0, spec.helicopter);
    commands.entity(lamp).insert(OwnLandingLight);
}

fn update_own(
    player: Query<&Aircraft, With<Player>>,
    k: Option<Res<FlightConstants>>,
    combat: Option<Res<crate::combat::Combat>>,
    own: Query<Entity, With<OwnLandingLight>>,
    mut lights: Lights,
) {
    let Ok(a) = player.single() else { return };
    // Standing still on the ground too (the pilot is in it, unlike in a parked one). A
    // helicopter's go with its position lights.
    let wanted = if k.is_some_and(|k| k.heli.is_some()) {
        combat.is_some_and(|c| c.sim.player_lights())
    } else {
        a.gear_down
    };
    for e in &own {
        set(&mut lights, e, wanted && a.ended.is_none());
    }
}

/// The beams show at night with the local lights off, the own one in the external views only.
fn beams(
    settings: Res<crate::settings::Settings>,
    view: Res<ViewState>,
    state: Res<LightingState>,
    mut q: Query<(Entity, &mut Visibility), With<Beam>>,
    own: Query<&Children, With<OwnLandingLight>>,
) {
    let cockpit =
        matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);
    let own = |e: Entity| own.iter().any(|c| c.contains(&e));
    for (e, mut v) in &mut q {
        let shown = !settings.local_lights && state.daylight < BEAM_DAY && !(cockpit && own(e));
        v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Dims them by day.
fn dim(
    state: Res<LightingState>,
    assets: Res<LandingAssets>,
    mut lights: Query<&mut LightEmitter, With<LandingLight>>,
    mut materials: ResMut<Assets<BeamMaterial>>,
) {
    let colour = COLOUR * (1.0 - DAY_DIM * state.daylight);
    for mut l in &mut lights {
        if l.color != colour {
            l.color = colour;
        }
    }
    let beam = 1.0 - BEAM_DAY_DIM * state.daylight;
    if materials.get(&assets.material).is_some_and(|m| m.params.x != beam)
        && let Some(mut m) = materials.get_mut(&assets.material)
    {
        m.params.x = beam;
    }
}

/// Through the night vision goggles the beams (the landing lights' and the searchlights') glow
/// in the goggles' green like everything else.
fn goggles(
    hud: Option<Res<crate::hud::HudState>>,
    tube: Option<Res<crate::goggles::Tube>>,
    settings: Res<crate::settings::Settings>,
    mut materials: ResMut<Assets<BeamMaterial>>,
    mut last: Local<Option<Vec4>>,
) {
    let mirrored = if crate::water_ssr::active(&settings) { 1.0 } else { 0.0 };
    // With the goggles' tube (goggles.rs) only inside it (beam.wgsl `NVG_BEAM`): w + 2.
    let tube = tube.is_some_and(|t| t.0);
    let nvg = hud.is_some_and(|h| h.nvg) && !tube;
    let colour =
        if nvg { NVG_BEAM } else { BEAM_COLOUR }.extend(mirrored + 2.0 * tube as u32 as f32);
    // A new material (a searchlight's) starts warm white: look at them all while it differs.
    if *last == Some(colour) && materials.iter().all(|(_, m)| m.colour == colour) {
        return;
    }
    *last = Some(colour);
    let ids: Vec<_> =
        materials.iter().filter(|(_, m)| m.colour != colour).map(|(id, _)| id).collect();
    for id in ids {
        if let Some(mut m) = materials.get_mut(id) {
            m.colour = colour;
        }
    }
}
