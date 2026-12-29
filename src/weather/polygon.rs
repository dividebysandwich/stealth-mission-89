//! Polygon clouds (`CloudQuality::Polygon`): the clouds as the DOS flight simulators had them, a
//! few flat shaded faces each. The cumulus and storm cells are closed bodies of some dozen
//! triangles, all in one opaque batch shaded face by face in the palette's cloud ramp
//! (`FLAG_CLOUD_FACETS`); the overcast sheet is cut into triangles by the shader (palette.wgsl
//! `deck_facet`), and there is no cirrus (`WeatherState::polygons`).
//!
//! The streamed clouds stay as they are (their shadows, fading and the whiteout use them); the
//! volumetric renderer only skips them, hidden.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use bevy_fast_clouds::CloudVolume;

use super::billboard::hash;
use super::{CloudEntity, CloudShade, WeatherState};
use crate::palette_material::{
    ATTRIBUTE_PALETTE_WORD, FLAG_CLOUD, FLAG_CLOUD_FACETS, PaletteMaterial, PaletteParams,
    WORD_PER_VERTEX, mesh_tag,
};
use crate::world::{FloatingOrigin, WorldPos};

/// Steps of a cloud's fill and darkening: the batch is built again when one is passed.
const STEPS: f32 = 24.0;
/// Ramp steps a fully darkened cloud is darker.
const DARKER: f32 = 8.0;

/// The batch and what it was built from.
#[derive(Resource, Default)]
pub(super) struct Polygons {
    batch: Option<(Entity, Handle<Mesh>)>,
    /// The clouds: entity, fill and darkening in `STEPS`.
    clouds: Vec<(Entity, u32, u32)>,
}

/// The batch's entity.
#[derive(Component)]
pub(super) struct PolygonBatch;

/// Forgets the batch (it goes with the other cloud entities).
pub(super) fn reset(mut p: ResMut<Polygons>) {
    *p = Polygons::default();
}

/// Builds or updates the batch.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn draw_polygons(
    mut commands: Commands,
    palette: Option<Res<crate::palette::Palette>>,
    origin: Res<FloatingOrigin>,
    state: Res<WeatherState>,
    clouds: Query<(Entity, &WorldPos, &CloudVolume), With<CloudShade>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    mut p: ResMut<Polygons>,
    mut batches: Query<
        (&mut WorldPos, &mut Transform, &mut GlobalTransform, &mut Visibility),
        (With<PolygonBatch>, Without<CloudShade>),
    >,
) {
    let p = &mut *p;
    let Some(palette) = palette else { return };
    let mut list: Vec<(Entity, u32, u32)> = Vec::new();
    if state.polygons && super::clouds_enabled() {
        let step = |v: f32| (v.clamp(0.0, 1.0) * STEPS).ceil() as u32;
        list.extend(
            clouds
                .iter()
                .filter(|(.., v)| v.fill > 0.0)
                .map(|(e, _, v)| (e, step(v.fill), step(v.darken))),
        );
        list.sort_unstable();
    }
    if list == p.clouds {
        return;
    }
    p.clouds = list;
    // Placed round one of the clouds.
    let Some(at) = p.clouds.first().and_then(|c| clouds.get(c.0).ok()).map(|c| c.1.0) else {
        if let Some((e, _)) = p.batch
            && let Ok((.., mut v)) = batches.get_mut(e)
        {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut words: Vec<u32> = Vec::new();
    for &(e, fill, darken) in &p.clouds {
        let Ok((_, cloud, v)) = clouds.get(e) else { continue };
        let offset = (cloud.0 - at).as_vec3();
        // Building up and thinning out, it grows and shrinks.
        let size = fill as f32 / STEPS;
        let dark = (darken as f32 / STEPS * DARKER).round() as u32;
        for t in body(v.radius, v.height, v.storm, v.seed) {
            pos.extend(t.map(|q| (offset + q * size).to_array()));
            words.extend([0xFFE0 + dark; 3]);
        }
    }
    let fill = |m: &mut Mesh| {
        let n = pos.len() as u32;
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(ATTRIBUTE_PALETTE_WORD, words);
        m.insert_indices(Indices::U32((0..n).collect()));
    };
    let tf = Transform::from_translation((at - origin.origin).as_vec3());
    match &p.batch {
        Some((e, mesh)) => {
            if let Some(mut m) = meshes.get_mut(mesh) {
                fill(&mut m);
            }
            // Moved now: the transforms were already propagated this frame.
            if let Ok((mut world, mut t, mut gtf, mut v)) = batches.get_mut(*e) {
                world.0 = at;
                *t = tf;
                *gtf = GlobalTransform::from(tf);
                v.set_if_neq(Visibility::Inherited);
            }
        }
        None => {
            let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            fill(&mut m);
            let mesh = meshes.add(m);
            let material = materials.add(PaletteMaterial {
                params: PaletteParams {
                    word: WORD_PER_VERTEX,
                    flags: FLAG_CLOUD | FLAG_CLOUD_FACETS,
                    ..default()
                },
                globals: palette.globals.clone(),
                ..default()
            });
            let e = commands
                .spawn((
                    CloudEntity,
                    PolygonBatch,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    MeshTag(mesh_tag(1, 0, true)),
                    WorldPos(at),
                    tf,
                    GlobalTransform::from(tf),
                    Visibility::Inherited,
                    NoFrustumCulling,
                    bevy::light::NotShadowCaster,
                ))
                .id();
            p.batch = Some((e, mesh));
        }
    }
}

/// A ring of a body: height over the cloud's height, radius over the cloud's.
type Ring = (f32, f32);

/// The faces of a cloud (radius `r`, height `h`, metres, its base's middle at the origin), wound
/// to be seen from outside.
fn body(r: f32, h: f32, storm: bool, seed: u32) -> Vec<[Vec3; 3]> {
    let mut k = 0u64;
    let mut roll = |lo: f32, hi: f32| {
        k += 1;
        lo + (hi - lo) * hash((seed as u64) << 20 ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    };
    let mut out = Vec::new();
    if storm {
        // The tower, spreading into the anvil; lower heaps at its foot.
        let tower: [Ring; 5] = [(0.0, 0.85), (0.3, 0.95), (0.7, 0.7), (0.88, 1.6), (0.97, 1.45)];
        heap(&mut out, &tower, 9, Vec3::ZERO, Vec2::ONE, 1.0, &mut roll);
        let turn = roll(0.0, std::f32::consts::TAU);
        for i in 0..2 {
            let a = turn + i as f32 * roll(1.2, 2.6);
            let at = Vec3::new(a.cos(), 0.0, a.sin()) * 0.8;
            let rings: [Ring; 3] = [(0.0, 0.5), (0.12, 0.52), (0.24, 0.3)];
            heap(&mut out, &rings, 6, at, Vec2::ONE, roll(0.25, 0.36), &mut roll);
        }
    } else {
        // One main heap off the middle and up to three lower ones run into it, along the
        // cloud's longer way.
        let turn = roll(0.0, std::f32::consts::TAU);
        let along = Vec3::new(turn.cos(), 0.0, turn.sin());
        let across = Vec3::new(-along.z, 0.0, along.x);
        let side = roll(-0.25, 0.25);
        let rings: [Ring; 4] = [(0.0, 0.6), (0.22, 0.72), (0.62, 0.62), (0.89, 0.38)];
        let wide = Vec2::new(roll(0.85, 1.1), roll(0.85, 1.1));
        heap(&mut out, &rings, 7, along * side, wide, 1.0, &mut roll);
        let n = roll(1.0, 3.99) as i32;
        for i in 0..n {
            let out_way = if i % 2 == 0 { -side.signum() } else { side.signum() };
            let d = along * out_way * roll(0.4, 0.62) + across * roll(-0.4, 0.4);
            let rings: [Ring; 3] = [(0.0, 0.36), (0.3, 0.44), (0.82, 0.27)];
            let wide = Vec2::new(roll(0.8, 1.2), roll(0.8, 1.2));
            heap(&mut out, &rings, 6, d, wide, roll(0.5, 0.78), &mut roll);
        }
    }
    let scale = Vec3::new(r, h, r);
    out.into_iter().map(|t| t.map(|p| p * scale)).collect()
}

/// Adds a closed heap of `n`-sided rings to `out` (in cloud radii across, cloud heights up): a
/// flat base, a point on top at `top`.
fn heap(
    out: &mut Vec<[Vec3; 3]>,
    rings: &[Ring],
    n: usize,
    at: Vec3,
    wide: Vec2,
    top: f32,
    roll: &mut impl FnMut(f32, f32) -> f32,
) {
    let mut turn = roll(0.0, std::f32::consts::TAU);
    let step = std::f32::consts::TAU / n as f32;
    let corners: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(i, &(y, r))| {
            // Each ring a little further round than the one under it.
            turn += roll(0.0, 0.6) * step;
            (0..n)
                .map(|k| {
                    let a = turn + (k as f32 + roll(-0.2, 0.2)) * step;
                    let r = r * roll(0.82, 1.15);
                    let y = if i == 0 { y } else { y * top * roll(0.92, 1.08) };
                    at + Vec3::new(a.cos() * r * wide.x, y.min(1.0), a.sin() * r * wide.y)
                })
                .collect()
        })
        .collect();
    let lean = Vec3::new(roll(-0.08, 0.08), 0.0, roll(-0.08, 0.08));
    let (first, last) = (&corners[0], &corners[rings.len() - 1]);
    for k in 0..n {
        let l = (k + 1) % n;
        out.push([at, first[k], first[l]]);
        out.push([at + lean + Vec3::Y * top, last[l], last[k]]);
        for w in corners.windows(2) {
            let (a, b, c, d) = (w[0][k], w[0][l], w[1][k], w[1][l]);
            out.push([a, c, b]);
            out.push([b, c, d]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_are_closed_and_face_outwards() {
        for seed in 0..200 {
            for (h, storm) in [(700.0, false), (9000.0, true)] {
                let faces = body(1000.0, h, storm, seed);
                assert!(faces.len() < 200, "{}", faces.len());
                // Each heap is closed and wound outwards: its volume is positive, and the faces'
                // areas cancel out.
                let volume: f32 = faces.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum();
                let area: Vec3 = faces.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a)).sum();
                assert!(volume > 0.0, "seed {seed}: {volume}");
                assert!(area.length() < 1e-2 * 1000.0 * h, "seed {seed}: {area}");
                // The bases face down, and nothing stands out of the simulation's height.
                for t in &faces {
                    assert!(t.iter().all(|p| (-1.0..=h * 1.001).contains(&p.y)));
                    if t.iter().all(|p| p.y == 0.0) {
                        assert!((t[1] - t[0]).cross(t[2] - t[0]).y < 0.0);
                    }
                }
            }
        }
    }

    #[test]
    fn clouds_differ() {
        assert_ne!(body(1000.0, 700.0, false, 1), body(1000.0, 700.0, false, 2));
    }
}
