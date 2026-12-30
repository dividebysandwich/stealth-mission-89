//! Billboard clouds (`CloudQuality::Billboard`, the Android app's default): the cumulus and
//! cumulonimbus drawn as camera-facing puffs, two for each of a few spheres filling them, in one
//! particle batch (particle.wgsl / gl/effects.glsl in cloud mode) instead of being ray-marched.
//! The streamed clouds stay as they are (their shadows, fading and the whiteout use them); the
//! volumetric renderer only skips them, hidden.
//!
//! Each puff is shaded once on the CPU from the live cloud ramp (`CloudShading`, which follows
//! the time of day, the night and the goggles): bright on top and towards the sun, grey
//! underneath. The shader fades the puffs into the haze far out and away right in front of
//! the eye. The batch is sorted back to front and rebuilt when the clouds or their light
//! change, or the eye has moved on.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::math::DVec3;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy_fast_clouds::library::Form;
use bevy_fast_clouds::{CloudShading, CloudVolume};

use super::{CloudEntity, CloudShade, Eyes, WeatherState, eye_position};
use crate::explosions::{ATTRIBUTE_COLOUR, ATTRIBUTE_CORNER, ATTRIBUTE_LOOK, ParticleMaterial};
use crate::world::{FloatingOrigin, WorldPos};

/// The eye moves this far (metres) before the puffs are sorted again.
const RESORT: f64 = 400.0;
/// Seconds between checks of the clouds' light (the ramp moves slowly with the time of day).
const RELIGHT: f32 = 0.5;

/// The batch and what it was built from.
#[derive(Resource, Default)]
pub(super) struct Billboards {
    batch: Option<(Entity, Handle<Mesh>)>,
    material: Option<Handle<ParticleMaterial>>,
    /// The eye, the clouds (entity, fill, darkening) and the ramp the batch was built for.
    eye: DVec3,
    clouds: Vec<(Entity, f32, f32)>,
    ramp: [Vec4; 16],
    since: f32,
}

/// The billboard batch's entity.
#[derive(Component)]
pub(super) struct BillboardBatch;

/// Hides the streamed clouds from the volumetric renderer while billboards or polygons draw them (and
/// shows them again when the volumetric clouds are chosen).
pub(super) fn hide_volumes(
    settings: Res<crate::settings::Settings>,
    mut q: Query<&mut Visibility, With<CloudShade>>,
) {
    let want = if settings.cloud_quality.volumetric() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut q {
        v.set_if_neq(want);
    }
}

/// Builds or updates the billboard batch.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_billboards(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    palette: Option<Res<crate::palette::Palette>>,
    origin: Res<FloatingOrigin>,
    state: Res<WeatherState>,
    shading: Res<CloudShading>,
    clouds: Query<(Entity, &WorldPos, &CloudVolume), With<CloudShade>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ParticleMaterial>>,
    mut b: ResMut<Billboards>,
    mut sets: ParamSet<(
        Eyes,
        Query<
            (&mut WorldPos, &mut Transform, &mut GlobalTransform, &mut Visibility),
            (With<BillboardBatch>, Without<CloudShade>),
        >,
    )>,
) {
    let b = &mut *b;
    let on = settings.cloud_quality.billboard() && super::clouds_enabled();
    let Some(palette) = palette else { return };
    let Some(eye) = eye_position(&sets.p0(), &origin) else { return };
    let mut batches = sets.p1();
    // The material: 1, or 2 with hard edges and flat shades (Pixelize), the haze distance, the
    // lightning's flash; with the goggles' tube, 1 + the light the puffs keep outside it
    // (`CloudShading::goggles`).
    let goggles = if shading.goggles.x > 0.0 { 1.0 + shading.goggles.w } else { 0.0 };
    let look = if shading.blocks > 0.0 { 2.0 } else { 1.0 };
    let params = Vec4::new(look, shading.haze_distance * 1.6, state.flash.min(1.5), goggles);
    // Pixelize tells the clouds it leaves as they are from the rest by it.
    let sky_mark = crate::palette::pixel_sharp(&settings, crate::effects::ViewPart::Sky);
    match &b.material {
        Some(m) => {
            if let Some(mat) = materials.get(m)
                && (mat.params != params || mat.sky_mark != sky_mark)
                && let Some(mut mat) = materials.get_mut(m)
            {
                mat.params = params;
                mat.sky_mark = sky_mark;
            }
        }
        None => {
            let mut mat = ParticleMaterial::new(params, &palette.globals);
            mat.sky_mark = sky_mark;
            b.material = Some(materials.add(mat));
        }
    }
    let mut list: Vec<(Entity, f32, f32)> = clouds
        .iter()
        .filter(|(.., v)| v.fill > 0.0)
        .map(|(e, _, v)| (e, v.fill, v.darken))
        .collect();
    list.sort_by_key(|c| c.0);
    if !on || list.is_empty() {
        if let Some((e, _)) = b.batch
            && let Ok((.., mut v)) = batches.get_mut(e)
        {
            v.set_if_neq(Visibility::Hidden);
        }
        b.clouds.clear();
        return;
    }
    b.since += time.delta_secs();
    let relight = b.since >= RELIGHT && ramp_moved(&b.ramp, &shading.ramp);
    if b.batch.is_some() && list == b.clouds && eye.distance(b.eye) < RESORT && !relight {
        if let Some((e, _)) = b.batch
            && let Ok((.., mut v)) = batches.get_mut(e)
        {
            v.set_if_neq(Visibility::Inherited);
        }
        return;
    }
    if b.since >= RELIGHT {
        b.since = 0.0;
    }
    b.ramp = shading.ramp;
    b.eye = eye;
    b.clouds = list;

    // The puffs: centre (world metres), radius, colour, alpha, seed.
    let sun = shading.sun_dir.normalize_or(Vec3::Y);
    let mut puffs: Vec<(DVec3, f32, Vec3, f32, f32)> = Vec::new();
    for &(e, fill, darken) in &b.clouds {
        let Ok((_, pos, v)) = clouds.get(e) else { continue };
        let spheres = cloud_spheres(v);
        let fill = fill.min(1.0);
        let top = spheres.iter().map(|s| s.center.y + s.radius).fold(1.0, f32::max);
        let mid = Vec3::Y * 0.5 * top;
        for (i, s) in spheres.iter().enumerate() {
            // Lit from above and from the sun's side, grey underneath.
            let up = ((s.center.y + 0.5 * s.radius) / top).clamp(0.0, 1.0);
            let side = (s.center - mid).normalize_or_zero().dot(sun);
            for (k, (offset, size, alpha)) in
                [(Vec3::ZERO, 1.15, 0.8), (Vec3::new(0.3, 0.35, -0.25), 0.8, 0.7)]
                    .into_iter()
                    .enumerate()
            {
                let seed = hash(e.to_bits() * 31 + i as u64 * 2 + k as u64);
                // Turn the offset round the axis by the seed.
                let a = seed * std::f32::consts::TAU;
                let o = Vec3::new(
                    offset.x * a.cos() - offset.z * a.sin(),
                    offset.y,
                    offset.x * a.sin() + offset.z * a.cos(),
                ) * s.radius;
                let lift = 0.15 * o.y.signum() * k as f32;
                let lit = (0.3 + 0.6 * up + 0.2 * side + lift).clamp(0.0, 1.0);
                let shade = 7.0 * (1.0 - lit).powf(1.5);
                let c = ramp(&shading.ramp, shade) * (1.0 - 0.65 * darken);
                let centre = pos.0 + (s.center + o).as_dvec3();
                let r = s.radius * size * (0.6 + 0.4 * fill);
                puffs.push((centre, r, c, alpha * fill, seed));
            }
        }
    }
    // Back to front from the eye.
    puffs.sort_by(|a, b| b.0.distance_squared(eye).total_cmp(&a.0.distance_squared(eye)));
    let n = puffs.len();
    let mut pos = Vec::with_capacity(4 * n);
    let mut corner = Vec::with_capacity(4 * n);
    let mut colour = Vec::with_capacity(4 * n);
    let mut look = Vec::with_capacity(4 * n);
    let mut idx = Vec::with_capacity(6 * n);
    for (p, r, c, a, seed) in puffs {
        let local = (p - eye).as_vec3();
        let k = pos.len() as u32;
        for (cx, cy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            pos.push(local);
            corner.push([cx, cy, r, seed * 6.3]);
            colour.push([c.x, c.y, c.z, a]);
            look.push([0.0, seed]);
        }
        idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    let fill = |m: &mut Mesh| {
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(ATTRIBUTE_CORNER, corner);
        m.insert_attribute(ATTRIBUTE_COLOUR, colour);
        m.insert_attribute(ATTRIBUTE_LOOK, look);
        m.insert_indices(Indices::U32(idx));
    };
    match &b.batch {
        Some((e, mesh)) => {
            if let Some(mut m) = meshes.get_mut(mesh) {
                fill(&mut m);
            }
            // Moved now: the transforms were already propagated this frame.
            if let Ok((mut p, mut tf, mut gtf, mut v)) = batches.get_mut(*e) {
                p.0 = eye;
                tf.translation = (eye - origin.origin).as_vec3();
                *gtf = GlobalTransform::from(*tf);
                v.set_if_neq(Visibility::Inherited);
            }
        }
        None => {
            let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            fill(&mut m);
            let mesh = meshes.add(m);
            let tf = Transform::from_translation((eye - origin.origin).as_vec3());
            let e = commands
                .spawn((
                    CloudEntity,
                    BillboardBatch,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(b.material.clone().unwrap()),
                    WorldPos(eye),
                    tf,
                    GlobalTransform::from(tf),
                    Visibility::Inherited,
                    NoFrustumCulling,
                    bevy::light::NotShadowCaster,
                ))
                .id();
            b.batch = Some((e, mesh));
        }
    }
}

/// A round part of a cloud: its centre from the middle of the cloud's base, metres.
struct Sphere {
    center: Vec3,
    radius: f32,
}

fn cloud_spheres(v: &CloudVolume) -> Vec<Sphere> {
    let (r, h, seed) = (v.radius, v.height, v.seed as u64);
    let mut out = match v.form {
        Form::Humilis | Form::Mediocris => cumulus_spheres(r, h, seed),
        Form::Congestus | Form::Calvus => column_spheres(r, h, seed),
        Form::Capillatus | Form::Supercell => tower_spheres(r, h, seed),
        Form::Anvil => return anvil_spheres(r, h, v.lean, seed),
        Form::Castellanus => turret_spheres(r, h, seed),
        Form::Lenticular => lens_spheres(r, h, v.lean.normalize_or(Vec2::X)),
        Form::Fractus => shred_spheres(r, h, seed),
    };
    let lean = Vec3::new(v.lean.x, 0.0, v.lean.y) / h.max(1.0);
    for s in &mut out {
        s.center += lean * s.center.y;
    }
    out
}

/// The spheres of a tall cumulus or a storm cell without its anvil: a broad heap, narrower
/// towards its head, leaning on lower ones all round its foot.
fn column_spheres(r: f32, h: f32, seed: u64) -> Vec<Sphere> {
    use std::f32::consts::TAU;
    let jitter = |i: u64| hash(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut out = Vec::new();
    let n = ((h / (0.5 * r)).ceil() as usize).clamp(2, 5);
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let rad = ((0.72 - 0.26 * f) * r * (0.9 + 0.2 * jitter(i as u64))).min(0.6 * h);
        let a = jitter(20 + i as u64) * TAU;
        let off = 0.12 * r * jitter(40 + i as u64);
        let y = 0.55 * rad + f * (h - 1.45 * rad).max(0.0);
        out.push(Sphere { center: Vec3::new(a.cos() * off, y, a.sin() * off), radius: rad });
    }
    let turn = jitter(60) * TAU;
    for i in 0..6 {
        let a = turn + (i as f32 + 0.5 * jitter(70 + i)) * TAU / 6.0;
        let rad = (r * (0.3 + 0.2 * jitter(90 + i))).min(0.5 * h);
        let d = r * (0.62 + 0.15 * jitter(80 + i));
        // Every other one stands a good way up the side.
        let up = if i % 2 == 0 { 0.5 * rad } else { h * (0.2 + 0.25 * jitter(100 + i)) };
        out.push(Sphere { center: Vec3::new(a.cos() * d, up, a.sin() * d), radius: rad });
    }
    out
}

/// The spheres of an anvil (half `r` long, `h` thick): a fan of puffs spreading downwind, one
/// layer, smaller towards its far end.
fn anvil_spheres(r: f32, h: f32, wind: Vec2, seed: u64) -> Vec<Sphere> {
    let jitter = |i: u64| hash(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let wind = wind.normalize_or(Vec2::X);
    let mut out = Vec::new();
    for (row, n) in [2u64, 3, 4, 4].into_iter().enumerate() {
        let u = row as f32 / 3.0;
        for i in 0..n {
            let k = 10 * row as u64 + i;
            let v = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0 + 0.2 * (jitter(k) - 0.5);
            let along = r * (1.5 * u - 0.75 + 0.2 * (jitter(40 + k) - 0.5));
            let at = wind * along + wind.perp() * v * r * (0.35 + 0.3 * u);
            let radius = r * (0.27 - 0.07 * u) * (0.85 + 0.3 * jitter(80 + k));
            out.push(Sphere { center: Vec3::new(at.x, 0.7 * h, at.y), radius });
        }
    }
    out
}

/// The spheres of a castellanus: turrets of all sizes in a row.
fn turret_spheres(r: f32, h: f32, seed: u64) -> Vec<Sphere> {
    let jitter = |i: u64| hash(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let a = jitter(1) * std::f32::consts::TAU;
    let along = Vec3::new(a.cos(), 0.0, a.sin());
    let across = Vec3::new(-along.z, 0.0, along.x);
    (0..6u64)
        .flat_map(|i| {
            let at = along * r * 0.85 * (i as f32 / 2.5 - 1.0)
                + across * r * 0.2 * (jitter(10 + i) - 0.5);
            let low = r * (0.24 + 0.06 * jitter(20 + i));
            let head = low * (0.6 + 0.3 * jitter(30 + i));
            let top = h * (0.5 + 0.5 * jitter(40 + i)) - head;
            [(low, 0.7 * low), (head, top.max(0.8 * low))]
                .map(|(radius, y)| Sphere { center: at + Vec3::Y * y, radius })
        })
        .collect()
}

/// The spheres of a lenticular cloud: a row across the wind (`wind`, x and z), thick in the middle.
fn lens_spheres(r: f32, h: f32, wind: Vec2) -> Vec<Sphere> {
    let across = Vec3::new(-wind.y, 0.0, wind.x);
    (-5..=5)
        .map(|i| {
            let t = i as f32 / 5.0;
            let radius = r * (0.12 + 0.2 * (1.0 - t * t));
            Sphere { center: across * r * 0.95 * t + Vec3::Y * 0.5 * h, radius }
        })
        .collect()
}

/// The spheres of a shred.
fn shred_spheres(r: f32, h: f32, seed: u64) -> Vec<Sphere> {
    let jitter = |i: u64| hash(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let a = jitter(1) * std::f32::consts::TAU;
    (0..6u64)
        .map(|i| {
            let at = Vec2::new(1.6 * jitter(10 + i) - 0.8, 0.8 * jitter(20 + i) - 0.4) * r;
            let at = at.rotate(Vec2::from_angle(a));
            let y = h * (0.2 + 0.6 * jitter(30 + i));
            let radius = r * (0.16 + 0.16 * jitter(40 + i));
            Sphere { center: Vec3::new(at.x, y, at.y), radius }
        })
        .collect()
}

/// The spheres of a cumulus filling the simulation's cylinder (radius `r`, height `h`,
/// metres, base centre at the origin): a ring of puffs around a few inner ones and a crown.
fn cumulus_spheres(r: f32, h: f32, seed: u64) -> Vec<Sphere> {
    let s = (0.6 * h).clamp(0.3 * r, 0.55 * r);
    let mut out = Vec::new();
    let mut k = 0u64;
    let mut jitter = || {
        k += 1;
        hash(seed ^ k.wrapping_mul(0x9E37_79B9))
    };
    // (count, distance from the axis, height of the centre, radius), all over s or r.
    for (n, dist, y, rad) in [(6, 0.68, 0.5, 0.85), (4, 0.3, 0.75, 1.0), (2, 0.12, 1.0, 1.05)] {
        let turn = jitter() * std::f32::consts::TAU;
        for i in 0..n {
            let a = turn + (i as f32 + 0.35 * (jitter() - 0.5)) / n as f32 * std::f32::consts::TAU;
            let d = dist * r * (0.85 + 0.3 * jitter());
            let top = (h - s * rad).max(0.0);
            let cy = if y >= 1.0 { top.max(0.6 * s) } else { y * s + 0.25 * s * jitter() };
            out.push(Sphere {
                center: Vec3::new(a.cos() * d, cy, a.sin() * d),
                radius: s * rad * (0.85 + 0.3 * jitter()),
            });
        }
    }
    out
}

/// The spheres of a cumulonimbus (radius `r`, height `h`): a massive tower of big overlapping
/// puffs, staggered around the axis, spreading at its top into the root of the anvil.
fn tower_spheres(r: f32, h: f32, seed: u64) -> Vec<Sphere> {
    let jitter = |i: u64| hash(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let col = 0.8 * r;
    let anvil = 0.45 * r;
    let anvil_y = (h - 0.7 * anvil).max(col);
    // Puffs every half radius up the column (up to 5), narrowing a little with height.
    let stack = (((anvil_y - 0.4 * col) / (0.5 * col)).ceil() as usize).clamp(1, 5);
    let mut out = Vec::new();
    let turn = jitter(1) * std::f32::consts::TAU;
    for i in 0..stack {
        let f = i as f32 / (stack - 1).max(1) as f32;
        let rad = col * (1.0 - 0.2 * f) * (0.9 + 0.2 * jitter(10 + i as u64));
        let a = turn + i as f32 * 2.4;
        let off = 0.3 * r * (0.5 + 0.5 * jitter(20 + i as u64));
        let y = 0.6 * col + f * (anvil_y - 0.6 * col - 0.3 * anvil);
        out.push(Sphere { center: Vec3::new(a.cos() * off, y, a.sin() * off), radius: rad });
    }
    // The anvil's root: one over the column and a ring round it.
    out.push(Sphere { center: Vec3::new(0.0, anvil_y, 0.0), radius: anvil * 1.25 });
    let ring = 12 - out.len();
    for i in 0..ring {
        let a = turn
            + (i as f32 + 0.3 * (jitter(30 + i as u64) - 0.5)) / ring as f32
                * std::f32::consts::TAU;
        let d = 0.85 * r * (0.85 + 0.3 * jitter(40 + i as u64));
        out.push(Sphere {
            center: Vec3::new(a.cos() * d, anvil_y + 0.15 * anvil, a.sin() * d),
            radius: anvil * (0.85 + 0.3 * jitter(50 + i as u64)),
        });
    }
    out
}

/// Forgets the batch (the flight's end despawns it with the other cloud entities).
pub(super) fn reset(mut b: ResMut<Billboards>) {
    *b = Billboards::default();
}

/// The cloud ramp at a fractional step (0 brightest .. 15 darkest).
fn ramp(r: &[Vec4; 16], shade: f32) -> Vec3 {
    let i = shade.clamp(0.0, 15.0);
    let (a, f) = (i.floor() as usize, i.fract());
    r[a].truncate().lerp(r[(a + 1).min(15)].truncate(), f)
}

/// The ramp changed enough to show (about a step of 8-bit colour).
fn ramp_moved(a: &[Vec4; 16], b: &[Vec4; 16]) -> bool {
    a.iter().zip(b).any(|(x, y)| (*x - *y).abs().max_element() > 0.004)
}

/// 0..1 from a number.
pub(super) fn hash(mut z: u64) -> f32 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) & 0xFFFF) as f32 / 65535.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_interpolates_and_clamps() {
        let r: [Vec4; 16] = std::array::from_fn(|i| Vec4::splat(i as f32));
        assert_eq!(ramp(&r, 2.5), Vec3::splat(2.5));
        assert_eq!(ramp(&r, 40.0), Vec3::splat(15.0));
        assert_eq!(ramp(&r, -1.0), Vec3::ZERO);
        assert!(!ramp_moved(&r, &r));
    }
}
