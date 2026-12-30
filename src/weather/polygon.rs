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
use bevy_fast_clouds::library::Form;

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
        for t in body(v) {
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

/// The faces of a cloud (metres, its base's middle at the origin), wound to be seen from outside.
fn body(v: &CloudVolume) -> Vec<[Vec3; 3]> {
    use std::f32::consts::TAU;
    let seed = v.seed;
    let mut k = 0u64;
    let mut roll = |lo: f32, hi: f32| {
        k += 1;
        lo + (hi - lo) * hash((seed as u64) << 20 ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    };
    let mut out = Vec::new();
    // A direction of its own, and the one across it.
    let turn = roll(0.0, TAU);
    let along = Vec3::new(turn.cos(), 0.0, turn.sin());
    let across = Vec3::new(-along.z, 0.0, along.x);
    match v.form {
        Form::Calvus | Form::Capillatus | Form::Supercell => {
            // The tower, spreading into the root of the anvil or ending in a dome; lower heaps
            // at its foot.
            let grown = [(0.0, 0.9), (0.25, 0.92), (0.62, 0.7), (0.86, 1.0), (0.95, 1.25)];
            let growing = [(0.0, 0.9), (0.25, 0.92), (0.5, 0.78), (0.75, 0.68), (0.93, 0.4)];
            let tower: [Ring; 5] = if v.form.has_anvil() { grown } else { growing };
            heap(&mut out, &tower, 9, Vec3::ZERO, Vec2::ONE, 1.0, &mut roll);
            for i in 0..roll(1.0, 3.99) as i32 {
                let a = turn + i as f32 * roll(1.2, 2.6);
                let at = Vec3::new(a.cos(), 0.0, a.sin()) * 0.8;
                let rings: [Ring; 3] = [(0.0, 0.5), (0.12, 0.52), (0.24, 0.3)];
                heap(&mut out, &rings, 6, at, Vec2::ONE, roll(0.25, 0.4), &mut roll);
            }
        }
        Form::Anvil => {
            // One thin slab, wider and thinner downwind.
            let wind = v.lean.normalize_or(Vec2::X);
            let rings: [Ring; 3] = [(0.45, 0.5), (0.8, 0.98), (0.95, 0.9)];
            heap(&mut out, &rings, 11, Vec3::ZERO, Vec2::ONE, 1.0, &mut roll);
            for p in out.iter_mut().flatten() {
                let u = 0.5 * (p.x + 1.0);
                let q = wind.rotate(Vec2::new(p.x, p.z * (0.42 + 0.36 * u.clamp(0.0, 1.0))));
                // Its underside hangs lowest by the tower.
                let y = if p.y < 0.6 { p.y - 0.45 + 0.4 * u.clamp(0.0, 1.0) } else { p.y };
                *p = Vec3::new(q.x, y.clamp(0.0, 1.0), q.y);
            }
        }
        Form::Lenticular => {
            // One flat lens, longer across the wind.
            let wind = v.lean.normalize_or(Vec2::X);
            let rings: [Ring; 4] = [(0.0, 0.4), (0.35, 1.0), (0.6, 0.85), (0.88, 0.45)];
            let wide = Vec2::new(roll(0.6, 0.75), roll(0.95, 1.1));
            heap(&mut out, &rings, 11, Vec3::ZERO, wide, 1.0, &mut roll);
            for p in out.iter_mut().flatten() {
                let q = wind.rotate(Vec2::new(p.x, p.z));
                *p = Vec3::new(q.x, p.y, q.y);
            }
        }
        Form::Castellanus => {
            // Turrets of all sizes in a row.
            let n = roll(4.0, 5.99) as i32;
            for i in 0..n {
                let t = 2.0 * i as f32 / (n - 1) as f32 - 1.0;
                let at = along * 0.8 * t + across * roll(-0.12, 0.12);
                let rings: [Ring; 3] = [(0.0, 0.34), (0.35, 0.3), (0.8, 0.2)];
                heap(&mut out, &rings, 5, at, Vec2::ONE, roll(0.45, 1.0), &mut roll);
            }
        }
        Form::Fractus => {
            // Shreds, each at a height of its own.
            for _ in 0..roll(3.0, 5.99) as i32 {
                let base = Vec3::Y * roll(0.0, 0.4);
                let at = along * roll(-0.8, 0.8) + across * roll(-0.4, 0.4) + base;
                let rings: [Ring; 2] = [(0.0, 0.22), (0.5, 0.3)];
                let wide = Vec2::new(roll(0.7, 1.4), roll(0.7, 1.4));
                heap(&mut out, &rings, 5, at, wide, roll(0.35, 0.55), &mut roll);
            }
        }
        Form::Humilis | Form::Mediocris | Form::Congestus => {
            // One broad heap off the middle and some lower ones run into it, a tall one drawn
            // in towards its head.
            let side = roll(-0.25, 0.25);
            let tall = v.form == Form::Congestus;
            let low: [Ring; 4] = [(0.0, 0.6), (0.22, 0.72), (0.62, 0.62), (0.89, 0.38)];
            let high: [Ring; 5] =
                [(0.0, 0.7), (0.2, 0.78), (0.5, 0.64), (0.74, 0.56), (0.92, 0.32)];
            let wide = Vec2::new(roll(0.8, 1.15), roll(0.8, 1.15));
            let rings: &[Ring] = if tall { &high } else { &low };
            heap(&mut out, rings, 7, along * side, wide, 1.0, &mut roll);
            for i in 0..roll(0.0, 3.99) as i32 {
                let out_way = if i % 2 == 0 { -side.signum() } else { side.signum() };
                let d = along * out_way * roll(0.35, 0.66) + across * roll(-0.45, 0.45);
                let rings: [Ring; 3] = [(0.0, 0.36), (0.3, 0.44), (0.82, 0.27)];
                let wide = Vec2::new(roll(0.7, 1.25), roll(0.7, 1.25));
                heap(&mut out, &rings, 6, d, wide, roll(0.3, 0.82), &mut roll);
            }
        }
    }
    let scale = Vec3::new(v.radius, v.height, v.radius);
    // (An anvil only knows the wind by its lean.)
    let lean = if v.form == Form::Anvil { Vec2::ZERO } else { v.lean };
    let lean = Vec3::new(lean.x, 0.0, lean.y);
    out.into_iter().map(|t| t.map(|p| p * scale + lean * p.y)).collect()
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

    fn cloud(form: Form, h: f32, seed: u32) -> CloudVolume {
        let lean = Vec2::new(0.2, 0.1) * h;
        CloudVolume { radius: 1000.0, height: h, form, seed, lean, fill: 1.0, darken: 0.0 }
    }

    #[test]
    fn bodies_are_closed_and_face_outwards() {
        let forms = [
            (Form::Humilis, 400.0),
            (Form::Mediocris, 900.0),
            (Form::Congestus, 2000.0),
            (Form::Castellanus, 600.0),
            (Form::Lenticular, 180.0),
            (Form::Fractus, 250.0),
            (Form::Calvus, 7000.0),
            (Form::Capillatus, 9000.0),
            (Form::Supercell, 12_000.0),
            (Form::Anvil, 200.0),
        ];
        for seed in 0..200 {
            for (form, h) in forms {
                let faces = body(&cloud(form, h, seed));
                assert!(faces.len() < 200, "{}", faces.len());
                // Each heap is closed and wound outwards: its volume is positive, and the faces'
                // areas cancel out.
                let volume: f32 = faces.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum();
                let area: Vec3 = faces.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a)).sum();
                assert!(volume > 0.0, "seed {seed}: {volume}");
                assert!(area.length() < 1e-2 * 1000.0 * h, "{form:?} {seed}: {area}");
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
        let of = |seed| body(&cloud(Form::Mediocris, 900.0, seed));
        assert_ne!(of(1), of(2));
    }
}
