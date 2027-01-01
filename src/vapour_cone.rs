//! Vapour cones (`Effects::vapour`; shader: assets/shaders/vapour_cone.wgsl): near the speed
//! of sound the air round a jet expands past the shocks over its canopy and wings, cools and
//! its moisture condenses into a bell-shaped shell from behind the canopy to aft of the wings.
//! It shows in the transonic band (from Mach ~0.95, sooner pulling g), flashes up as the jet
//! goes through Mach 1 either way and is gone a little past it, as the shock slides aft. Dense
//! low in moist air, faint high up and over the deserts.
//!
//! The flown jet's cone is a child of the player's aircraft; the AI's jets and the other
//! pilots' get cones of their own (`WorldPos`), the AI's of one generic fighter's size.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use stealth_sim::fflags;

use crate::aircraft::AircraftKind;
use crate::combat::{Combat, CombatSystems, unit_position};
use crate::flight::{Aircraft, Player};
use crate::settings::AppState;
use crate::sim_render::attitude;
use crate::world::{WU, WorldPos, wu_to_bevy};

const SHADER: &str = "shaders/vapour_cone.wgsl";

/// Sides round the cone and rings along it.
const SIDES: usize = 40;
const RINGS: usize = 16;
/// The cone's profile: radius (share of the rim's) at `t` along it (0 apex .. 1 rim), all but
/// straight, flaring a little towards the rim.
const FLARE: f32 = 0.9;
/// The rim's radius (times the half span) and the cone's length (times the rim's radius): a
/// wide, short cone (some 50 degrees off the axis), as in the photographs.
const WIDTH: f32 = 1.4;
const DEPTH: f32 = 0.8;

/// The transonic band (Mach): the cone forms from `ONSET` (`PULL_ONSET` earlier per g pulled
/// past 1, down to `MIN_ONSET`), steady at `STEADY` of its full density until Mach 1, gone by
/// `GONE`. Going through Mach 1 it flashes to full, fading in `FLASH_FADE` seconds.
const ONSET: f32 = 0.95;
const PULL_ONSET: f32 = 0.012;
const MIN_ONSET: f32 = 0.86;
const STEADY: f32 = 0.6;
const GONE: f32 = 1.06;
const FLASH_FADE: f32 = 0.7;
/// Seconds the cone takes to follow its density (most of the way).
const EASE: f32 = 0.12;
/// How far aft the shock (and the cone with it) slides by `GONE` (share of the cone's length).
const SLIDE: f32 = 0.3;
/// Moist air: full density below the first altitude (ft), `HIGH` of it above the second; the
/// deserts' dry air `DRY` of it.
const MOIST_ALT: (f32, f32) = (10000.0, 30000.0);
const HIGH: f32 = 0.25;
const DRY: f32 = 0.5;

/// The AI's jets: one fighter's cone round the model's middle (aircraft frame, metres).
const AI_SHAPE: Shape = Shape { apex: Vec3::new(0.0, 0.0, -2.0), length: 5.5, radius: 7.0 };

pub struct VapourConePlugin;

impl Plugin for VapourConePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ConeMaterial>::default())
            .init_resource::<Cones>()
            .add_systems(OnExit(AppState::Flight), cleanup)
            .add_systems(
                Update,
                update
                    .run_if(resource_exists::<Combat>)
                    .run_if(resource_exists::<crate::palette::Palette>)
                    .after(CombatSystems)
                    .run_if(in_state(AppState::Flight)),
            );
    }
}

#[derive(Asset, TypePath, Clone, Debug)]
pub struct ConeMaterial {
    /// x: density 0..1, y: seconds (the vapour's boiling), z: a seed per cone.
    pub(crate) params: Vec4,
    globals: Handle<ShaderBuffer>,
}

crate::palette_material::globals_bind_group!(ConeMaterial, params);

impl Material for ConeMaterial {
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
        // Both walls of the shell: the far one shows through the near one.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// A cone's place and size in its aircraft's frame (-Z forward): the apex, the length aft to
/// the rim and the rim's radius (metres).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shape {
    pub apex: Vec3,
    pub length: f32,
    pub radius: f32,
}

impl Shape {
    /// The cone of a flyable jet with its wings at `sweep` (0 forward .. 1 back): its rim a
    /// little aft of the wingtips and wider than the span, its apex (inside the fuselage) no
    /// further forward than the canopy, round the exhaust's height (none for helicopters and
    /// the transports, never near the speed of sound).
    pub(crate) fn of(kind: AircraftKind, sweep: f32) -> Option<Shape> {
        let spec = kind.spec();
        if spec.helicopter || matches!(kind, AircraftKind::C5 | AircraftKind::AC130) {
            return None;
        }
        let tips = crate::aircraft::wingtips(kind, sweep)?;
        let radius = tips[1].x.abs() * WIDTH;
        let rim_z = (tips[1].z + 1.0).max(spec.eye.z + 4.0);
        let apex_z = (rim_z - radius * DEPTH).max(spec.eye.z + 0.5);
        Some(Shape { apex: Vec3::new(0.0, spec.exhaust.y, apex_z), length: rim_z - apex_z, radius })
    }

    /// Its transform (in its aircraft's frame) with the shock slid aft `slide` (share of the
    /// length).
    fn transform(&self, slide: f32) -> Transform {
        Transform::from_translation(self.apex + Vec3::Z * self.length * slide)
            .with_scale(Vec3::new(self.radius, self.radius, self.length) * (1.0 + 0.3 * slide))
    }
}

/// The cone's mesh along +z (aft) from its apex to its rim at z 1, the rim's radius 1: uv x
/// 0 (apex) .. 1 (rim), y 0..1 round it; normals out of the shell.
fn cone_mesh() -> Mesh {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut normal: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let n = SIDES as u32 + 1;
    for i in 0..=RINGS {
        // Rings closer together towards the apex, where the bell turns fastest.
        let t = ((i as f32 / RINGS as f32).powf(1.5)).max(0.01);
        let r = t.powf(FLARE);
        let dr = FLARE * t.powf(FLARE - 1.0);
        for j in 0..=SIDES {
            let a = j as f32 / SIDES as f32;
            let (s, c) = (a * TAU).sin_cos();
            pos.push([r * c, r * s, t]);
            normal.push(Vec3::new(c, s, -dr).normalize().to_array());
            uv.push([t, a]);
        }
    }
    for i in 0..RINGS as u32 {
        for j in 0..SIDES as u32 {
            let (a, b) = (i * n + j, (i + 1) * n + j);
            idx.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx))
}

/// Whose cone.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Key {
    Player,
    Ai(usize),
    Remote(u8),
}

/// A cone shown: its entity and material, its density now, the Mach of the last frame and
/// the flash of going through Mach 1.
struct Cone {
    entity: Option<Entity>,
    material: Handle<ConeMaterial>,
    level: f32,
    mach: f32,
    flash: f32,
}

#[derive(Resource, Default)]
struct Cones {
    mesh: Option<Handle<Mesh>>,
    cones: HashMap<Key, Cone>,
}

fn cleanup(mut commands: Commands, mut cones: ResMut<Cones>) {
    for e in cones.cones.values().filter_map(|c| c.entity) {
        commands.entity(e).try_despawn();
    }
    cones.cones.clear();
}

/// The cone's steady density at `mach` pulling `g` (0 outside the transonic band).
fn band(mach: f32, g: f32) -> f32 {
    let onset = (ONSET - PULL_ONSET * (g - 1.0).max(0.0)).max(MIN_ONSET);
    let up = smoothstep(onset, onset + 0.03, mach);
    let down = 1.0 - smoothstep(1.0, GONE, mach);
    STEADY * up * down
}

/// How much moisture there is to condense at `alt` ft (1 low in moist air).
fn moisture(alt: f32, dry: bool) -> f32 {
    let high = smoothstep(MOIST_ALT.0, MOIST_ALT.1, alt);
    (1.0 - (1.0 - HIGH) * high) * if dry { DRY } else { 1.0 }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mach at `fps` ft/s and `alt` ft.
fn mach_of(fps: f32, alt: f32) -> f32 {
    fps / crate::hud::speed_of_sound(alt).1
}

/// An aircraft that may wear a cone this frame: its Mach, g, altitude (ft), shape and where
/// it is (None: the player's, a child of its aircraft).
struct Candidate {
    key: Key,
    mach: f32,
    g: f32,
    alt: f32,
    shape: Shape,
    pose: Option<(bevy::math::DVec3, Quat)>,
}

#[allow(clippy::too_many_arguments)]
fn update(
    mut commands: Commands,
    combat: Res<Combat>,
    mut cones: ResMut<Cones>,
    time: Res<Time>,
    palette: Res<crate::palette::Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ConeMaterial>>,
    player: Query<(Entity, &Aircraft), With<Player>>,
    settings: Res<crate::settings::Settings>,
    theater: Option<Res<crate::world::Theater>>,
    hide: Option<Res<crate::camera::HideOwnAircraft>>,
    mut placed: Query<(&mut Transform, &mut Visibility, Option<&mut WorldPos>)>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    let dry = theater.as_ref().is_some_and(|t| crate::weather::dry_theater(&t.id));
    let sim = &combat.sim;

    let mut wanted: Vec<Candidate> = Vec::new();
    if settings.effects.vapour {
        if let Ok((_, a)) = player.single()
            && !a.on_ground
            && a.ended.is_none()
            && !hide.is_some_and(|h| h.0)
            && let Some(shape) = Shape::of(settings.aircraft, a.wing_sweep)
        {
            wanted.push(Candidate {
                key: Key::Player,
                mach: mach_of(a.knots() * 1.6878, a.altitude),
                g: a.gees / 16.0,
                alt: a.altitude,
                shape,
                pose: None,
            });
        }
        for (i, u, _) in sim.active_aircraft() {
            if u.flags & fflags::DESTROYED != 0 || (u.wx == 0 && u.wy == 0) || u.speed <= 0 {
                continue;
            }
            let prev = combat.prev_flights.get(i);
            let (east, north, alt) = unit_position(prev, &u, combat.alpha);
            let pos = wu_to_bevy(east, north, alt);
            let alt_ft = (pos.y / 0.3048) as f32;
            let fps = (u.speed as f64 * WU / 0.3048) as f32;
            wanted.push(Candidate {
                key: Key::Ai(i),
                mach: mach_of(fps, alt_ft),
                g: 1.0,
                alt: alt_ft,
                shape: AI_SHAPE,
                pose: Some((pos, attitude(u.heading, u.pitch, u.bank))),
            });
        }
        let me = sim.active_pilot();
        for p in sim.remote_pilots().iter().filter(|p| p.id != me && !p.on_ground) {
            // Their wings swept back near the speed of sound.
            let Some(shape) = Shape::of(AircraftKind::of_remote(p), 1.0) else { continue };
            if p.chute.is_some() {
                continue;
            }
            let alt = p.view.alt as f32;
            wanted.push(Candidate {
                key: Key::Remote(p.id),
                mach: mach_of(p.view.knots as f32 * 1.6878, alt),
                g: 1.0,
                alt,
                shape,
                pose: Some(crate::sim_render::remote_pose(&combat, p)),
            });
        }
    }

    // The cones whose aircraft are gone.
    let live: Vec<Key> = wanted.iter().map(|c| c.key).collect();
    let Cones { mesh, cones } = &mut *cones;
    cones.retain(|k, c| {
        let keep = live.contains(k);
        if !keep && let Some(e) = c.entity {
            commands.entity(e).try_despawn();
        }
        keep
    });

    for c in wanted {
        let s = cones.entry(c.key).or_insert(Cone {
            entity: None,
            material: Handle::default(),
            level: 0.0,
            mach: c.mach,
            flash: 0.0,
        });
        let crossed = (s.mach - 1.0) * (c.mach - 1.0) < 0.0;
        s.flash = if crossed { 1.0 } else { s.flash * (-dt / FLASH_FADE).exp() };
        s.mach = c.mach;
        let target = band(c.mach, c.g).max(s.flash * band_near(c.mach)) * moisture(c.alt, dry);
        s.level += (target - s.level) * (1.0 - (-dt / EASE).exp());
        let shown = s.level > 0.004;
        let slide = SLIDE * ((c.mach - 1.0) / (GONE - 1.0)).clamp(-0.3, 1.0);
        let tf = c.shape.transform(slide);
        let place = |rot: Quat| Transform { rotation: rot, scale: tf.scale, ..default() };

        // Spawned once the cone first shows.
        if s.entity.is_none() && shown {
            let mesh = mesh.get_or_insert_with(|| meshes.add(cone_mesh())).clone();
            let seed = match c.key {
                Key::Player => 0.0,
                Key::Ai(i) => i as f32 * 7.31,
                Key::Remote(id) => id as f32 * 3.17 + 50.0,
            } % 97.0;
            s.material = materials.add(ConeMaterial {
                params: Vec4::new(s.level, now % 1000.0, seed, 0.0),
                globals: palette.globals.clone(),
            });
            let mut e = commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(s.material.clone()),
                // Shown from the next frame, once placed.
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
            ));
            match c.pose {
                Some((pos, rot)) => {
                    e.insert((
                        WorldPos(pos + (rot * tf.translation).as_dvec3()),
                        place(rot),
                        crate::sim_render::SimObject,
                    ));
                }
                None => {
                    e.insert(tf);
                }
            }
            let entity = e.id();
            if c.pose.is_none()
                && let Ok((p, _)) = player.single()
            {
                commands.entity(p).add_child(entity);
            }
            s.entity = Some(entity);
            continue;
        }
        let Some(entity) = s.entity else { continue };
        if let Ok((mut t, mut vis, world)) = placed.get_mut(entity) {
            vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
            match (c.pose, world) {
                (Some((pos, rot)), Some(mut w)) => {
                    w.0 = pos + (rot * tf.translation).as_dvec3();
                    *t = Transform { translation: t.translation, ..place(rot) };
                }
                _ => *t = tf,
            }
        }
        if shown && let Some(mut m) = materials.get_mut(&s.material) {
            m.params.x = s.level;
            m.params.y = now % 1000.0;
        }
    }
}

/// The flash going through Mach 1 shows only near it (a jet jumping far past it in one frame,
/// a remote's update, does not flash).
fn band_near(mach: f32) -> f32 {
    1.0 - smoothstep(0.03, 0.08, (mach - 1.0).abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No cone well below the speed of sound or well past it; a steady one just below it,
    /// sooner pulling g.
    #[test]
    fn the_cone_shows_in_the_transonic_band() {
        assert_eq!(band(0.85, 1.0), 0.0);
        assert_eq!(band(0.92, 1.0), 0.0);
        assert!((band(0.99, 1.0) - STEADY).abs() < 1e-3);
        assert!(band(1.03, 1.0) > 0.1);
        assert_eq!(band(1.1, 1.0), 0.0);
        assert!(band(0.92, 6.0) > 0.5);
        assert!(moisture(5000.0, false) > moisture(35000.0, false));
        assert!(moisture(5000.0, true) < moisture(5000.0, false));
    }

    /// The flyable jets' cones start behind the eye, end aft of it and are about as wide as
    /// the span; helicopters have none.
    #[test]
    fn jets_have_cones_round_their_wings() {
        for kind in AircraftKind::ALL {
            let spec = kind.spec();
            let Some(s) = Shape::of(kind, 1.0) else {
                assert!(
                    spec.helicopter || spec.vehicle() || kind.spectre() || kind == AircraftKind::C5,
                    "{kind:?}"
                );
                continue;
            };
            assert!(s.apex.z > spec.eye.z && s.length >= 2.5, "{kind:?} {s:?}");
            assert!((5.0..13.0).contains(&s.radius), "{kind:?} {s:?}");
        }
    }
}
