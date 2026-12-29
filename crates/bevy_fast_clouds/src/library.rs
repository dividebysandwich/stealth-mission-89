//! The cloud shapes: a few cumulus and storm cells baked once on the CPU as smooth bodies, each
//! stretched over the clouds that use it, and the sun's light in them, baked again as the sun
//! moves.
//!
//! - shape (RGBA8, one [`SLOT`]³ slot per shape): R the body, 0 at the cloud's edge to 1 deep
//!   inside; G the distance to the body over the slot's width (rays skip empty space by it);
//!   B how much of the sky's light arrives, 0..1; A how much cloud there is around, on average.
//! - light (R8, the same slots once for each of the [`TURNS`]): `exp(-LIGHT_K * depth)`, depth
//!   the cloud towards the sun in cloud radii at full density.
//!
//! The bodies are smooth on purpose: the billows are cut into their edges by tiling noise while
//! drawing (hull_cloud.wgsl), so a coarse body still gives crisp clouds. A shape stands one of four
//! ways round ([`turned`]), each with a light of its own, and is stretched a little differently for
//! every cloud ([`stretch`]): few clouds in sight look alike.
//!
//! On native builds everything is baked on threads; the browser has none and bakes smaller
//! shapes, one slot of light a frame.

use std::sync::{Arc, OnceLock};

use bevy::math::Vec3;

/// Texels along a slot's side.
#[cfg(not(target_arch = "wasm32"))]
pub const SLOT: usize = 64;
#[cfg(target_arch = "wasm32")]
pub const SLOT: usize = 32;
/// Slots along the atlas's x and y (it is one slot deep; the light's one for each of the turns).
pub const COLUMNS: usize = 4;
pub const ROWS: usize = 6;
pub const SLOTS: usize = COLUMNS * ROWS;
/// Ways round a shape is drawn ([`turned`]).
pub const TURNS: usize = 4;
/// Slots of light: all shapes the first way round, then all the second...
pub const LIGHTS: usize = SLOTS * TURNS;
/// Most a cloud is stretched along x, and squeezed along z, or the other way (a share).
const STRETCH: f32 = 0.16;
/// Cumulus shapes: `CUMULUS_EACH` of each height in [`CUMULUS_HEIGHTS`]; storm cells after them.
pub const CUMULUS_EACH: usize = 6;
/// Heights of the cumulus shapes over their radius (the nearest is used).
pub const CUMULUS_HEIGHTS: [f32; 3] = [0.55, 1.05, 1.9];
pub const STORMS: usize = SLOTS - CUMULUS_EACH * CUMULUS_HEIGHTS.len();
/// Height of the storm cells over their radius.
pub const STORM_HEIGHT: f32 = 2.6;
/// Half the slot's width over the cloud's radius (the billows and the anvil stand out past it).
pub const CUMULUS_REACH: f32 = 1.3;
pub const STORM_REACH: f32 = 2.4;
/// Room under the base and over the top, over the cloud's height.
pub const MARGIN_Y: f32 = 0.06;
/// Falloff of the stored light with depth (cloud radii).
pub const LIGHT_K: f32 = 3.0;
/// Falloff of the sky's light with depth (cloud radii).
const SKY_K: f32 = 2.2;
/// Depth (cloud radii) at which the body reaches 1.
const BODY_DEPTH: f32 = 0.30;

/// Which shape a cloud `aspect` times as tall as its radius uses.
pub fn pick(storm: bool, aspect: f32, seed: u32) -> usize {
    if storm {
        return CUMULUS_EACH * CUMULUS_HEIGHTS.len() + seed as usize % STORMS;
    }
    let class = (0..CUMULUS_HEIGHTS.len())
        .min_by(|&a, &b| {
            let d = |i: usize| (aspect.max(0.01) / CUMULUS_HEIGHTS[i]).ln().abs();
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(0);
    class * CUMULUS_EACH + seed as usize % CUMULUS_EACH
}

/// Which way round a cloud stands, 0..[`TURNS`].
pub fn turn(seed: u32) -> usize {
    (seed >> 16) as usize % TURNS
}

/// A direction in the world as a shape standing `turn` round has it, and back: the second and
/// fourth way are mirrored (x and z swapped), the third and fourth turned about.
pub fn turned(dir: Vec3, turn: usize) -> Vec3 {
    let v = if turn & 1 != 0 { Vec3::new(dir.z, dir.y, dir.x) } else { dir };
    if turn & 2 != 0 { Vec3::new(-v.x, v.y, -v.z) } else { v }
}

/// How much wider than its radius a cloud is along x and z: about the same area for all.
pub fn stretch(seed: u32) -> (f32, f32) {
    let s = 1.0 + STRETCH * (((seed >> 18) & 0xFF) as f32 / 127.5 - 1.0);
    (s, 1.0 / s)
}

/// Height over radius a slot's shape was made with, and its reach.
fn proportions(slot: usize) -> (f32, f32) {
    match CUMULUS_HEIGHTS.get(slot / CUMULUS_EACH) {
        Some(h) => (*h, CUMULUS_REACH),
        None => (STORM_HEIGHT, STORM_REACH),
    }
}

/// The box a cloud's slot covers, from the middle of its base (metres).
pub fn slot_box(storm: bool, radius: f32, height: f32, seed: u32) -> (Vec3, Vec3) {
    let w = radius * if storm { STORM_REACH } else { CUMULUS_REACH };
    let (x, z) = stretch(seed);
    let m = height * MARGIN_Y;
    (Vec3::new(-w * x, -m, -w * z), Vec3::new(w * x, height + m, w * z))
}

/// World units per unit of the stored distance, for a cloud drawn with `slot`: by the way it is
/// squeezed most, so that rays never step past it.
pub fn distance_scale(slot: usize, radius: f32, height: f32, seed: u32) -> f32 {
    let (own, reach) = proportions(slot);
    let (x, z) = stretch(seed);
    2.0 * reach * (radius * x.min(z)).min(height / own)
}

/// One baked shape.
struct Shape {
    /// Texel size (cloud radii).
    cell: Vec3,
    /// RGBA8 texels, x fastest, then y, then z.
    texels: Vec<u8>,
    /// Mean density at each texel, for the light.
    density: Vec<f32>,
}

/// The baked shapes.
pub struct Library {
    shapes: Vec<Shape>,
}

static LIBRARY: OnceLock<Library> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();

/// The shapes, once baked.
pub fn get() -> Option<&'static Library> {
    LIBRARY.get()
}

/// Starts baking the shapes (once).
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(|| {
        let _ = LIBRARY.set(Library::bake());
    });
    #[cfg(target_arch = "wasm32")]
    {
        let _ = LIBRARY.set(Library::bake());
    }
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth maximum (blends within `k`): lobes run together without a crease.
fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// A lobe of a cloud: a heap with steep sides standing on its own flat base (cloud radii).
struct Lobe {
    x: f32,
    z: f32,
    r: f32,
    base: f32,
    top: f32,
    /// How much narrower it is at the top (a share of its radius).
    taper: f32,
}

impl Lobe {
    /// About how deep inside the lobe a point is (cloud radii, negative outside).
    fn depth(&self, p: Vec3) -> f32 {
        let q = ((p.x - self.x).powi(2) + (p.z - self.z).powi(2)).sqrt() / self.r;
        let q =
            q / (1.0 - self.taper * ((p.y - self.base) / (self.top - self.base)).clamp(0.0, 1.0));
        // The heap: a rounded top over nearly upright sides, drawn in a little at the foot.
        let tall = self.top - self.base;
        let round = (0.8 * self.r).min(0.75 * tall);
        let shoulder = self.top - round;
        let foot = 1.0 - 0.12 * (1.0 - smoothstep(0.0, 0.35 * tall, p.y - self.base));
        let side = (foot - q) * self.r;
        let dome = if p.y > shoulder {
            let v = (p.y - shoulder) / round;
            (1.0 - (q * q + v * v).sqrt()) * round.min(self.r)
        } else {
            f32::MAX
        };
        // The base is flat and firm.
        side.min(dome).min(1.6 * (p.y - self.base))
    }
}

/// The lobes of a cumulus `h` radii tall.
fn cumulus(h: f32, rng: &mut Rng) -> Vec<Lobe> {
    let mut out = Vec::new();
    // Longer than wide, one way or the other.
    let turn = rng.range(0.0, std::f32::consts::PI);
    let narrow = rng.range(0.55, 0.85);
    let place = |along: f32, across: f32| {
        let (s, c) = turn.sin_cos();
        let across = across * narrow;
        (along * c - across * s, along * s + across * c)
    };
    // The towers: the tallest off the middle.
    let main = rng.range(-0.25, 0.25);
    let (x, z) = place(main, rng.range(-0.1, 0.1));
    out.push(Lobe { x, z, r: rng.range(0.62, 0.74), base: 0.0, top: h, taper: 0.45 });
    let n = 7;
    for i in 0..n {
        let a = (i as f32 + rng.range(0.1, 0.9)) / n as f32 * std::f32::consts::TAU;
        let d = rng.range(0.5, 0.86);
        let (x, z) = place(a.cos() * d, a.sin() * d);
        // Lower outwards; each stands on a base of its own.
        let out_ness = ((a.cos() * d - main).abs() / 1.0).min(1.0);
        let top = h * rng.range(0.5, 0.95) * (1.0 - 0.6 * out_ness);
        let base = if rng.next() < 0.45 { h * rng.range(0.04, 0.2) } else { 0.0 };
        out.push(Lobe {
            x,
            z,
            r: rng.range(0.3, 0.52),
            base,
            top: top.max(base + 0.25 * h),
            taper: 0.3,
        });
    }
    // Turrets on the shoulders.
    for _ in 0..4 {
        let (x, z) = place(main + rng.range(-0.5, 0.5), rng.range(-0.4, 0.4));
        let top = h * rng.range(0.7, 0.97);
        out.push(Lobe { x, z, r: rng.range(0.16, 0.28), base: 0.25 * h, top, taper: 0.2 });
    }
    out
}

/// The lobes of a storm cell's tower.
fn storm(h: f32, rng: &mut Rng) -> Vec<Lobe> {
    let mut out = vec![Lobe { x: 0.0, z: 0.0, r: 0.72, base: 0.0, top: 0.97 * h, taper: 0.35 }];
    // Bulging up the column, wider at its foot.
    for i in 0..14 {
        let f = i as f32 / 13.0;
        let a = rng.range(0.0, std::f32::consts::TAU);
        let d = rng.range(0.4, 0.75) * (1.0 - 0.35 * f);
        let top = h * (0.22 + 0.6 * f) * rng.range(0.9, 1.1);
        let r = rng.range(0.32, 0.5);
        let base = if f < 0.5 { h * rng.range(0.0, 0.05) } else { top - 0.4 * h };
        out.push(Lobe { x: a.cos() * d, z: a.sin() * d, r, base, top, taper: 0.1 });
    }
    // The flanking line: lower heaps beside the tower.
    let a0 = rng.range(0.0, std::f32::consts::TAU);
    for i in 0..5 {
        let a = a0 + rng.range(-0.5, 0.5);
        let d = 0.9 + 0.2 * i as f32;
        let top = h * (0.42 - 0.06 * i as f32) * rng.range(0.85, 1.1);
        let r = rng.range(0.3, 0.45);
        out.push(Lobe { x: a.cos() * d, z: a.sin() * d, r, base: 0.02 * h, top, taper: 0.3 });
    }
    out
}

/// The boiling turrets all over a storm cell's tower: centre and radius (cloud radii).
fn turrets(h: f32, rng: &mut Rng) -> Vec<(Vec3, f32)> {
    let n = 80;
    (0..n)
        .map(|i| {
            // Evenly up the column and around it (golden angle), then shaken.
            let f = (i as f32 + rng.range(0.0, 1.0)) / n as f32;
            let a = i as f32 * 2.4 + rng.range(-0.5, 0.5);
            let r = rng.range(0.16, 0.4) * (1.0 - 0.25 * f);
            let d = 0.8 - 0.28 * f + rng.range(-0.1, 0.14);
            (Vec3::new(a.cos() * d, h * (0.08 + 0.74 * f), a.sin() * d), r)
        })
        .collect()
}

/// How deep a point is in a storm cell's anvil `h` radii up, blown towards `lean`: a flat top,
/// its underside rising outwards to a thin edge.
fn anvil(p: Vec3, h: f32, lean: (f32, f32), wave: f32) -> f32 {
    let (x, z) = (p.x - 0.35 * lean.0, p.z - 0.35 * lean.1);
    // Farther downwind than upwind.
    let along = x * lean.0 + z * lean.1;
    let q = (x * x + z * z).sqrt() / (1.65 + 0.3 * (along / 2.0).clamp(-1.0, 1.0));
    // Ragged around, not a disc.
    let a = z.atan2(x);
    let q = q * (1.0 + 0.1 * (3.0 * a + wave).sin() + 0.06 * (7.0 * a + 2.3 * wave).sin());
    let top = h * (0.985 - 0.05 * q.min(1.0));
    let under = h * (0.74 + 0.17 * q.min(1.0).powf(0.7));
    ((1.0 - q) * 0.9).min((top - p.y) * 1.3).min((p.y - under) * 1.1)
}

fn at(x: usize, y: usize, z: usize) -> usize {
    (z * SLOT + y) * SLOT + x
}

/// How much cloud there is on average where the body is `b` (the drawn noise eats its edge).
fn mean_density(b: f32) -> f32 {
    smoothstep(0.15, 0.6, b)
}

impl Shape {
    fn bake(slot: usize) -> Self {
        let (h, reach) = proportions(slot);
        let is_storm = slot >= CUMULUS_EACH * CUMULUS_HEIGHTS.len();
        let mut rng = Rng(0x9E37_79B9 ^ (slot as u32 + 1).wrapping_mul(0x85EB_CA6B));
        for _ in 0..4 {
            rng.next();
        }
        let lobes = if is_storm { storm(h, &mut rng) } else { cumulus(h, &mut rng) };
        let turrets = if is_storm { turrets(h, &mut rng) } else { Vec::new() };
        let wave = rng.range(0.0, std::f32::consts::TAU);
        let lean = rng.range(0.0, std::f32::consts::TAU).sin_cos();
        let low = -MARGIN_Y * h;
        let n = SLOT as f32;
        let cell = Vec3::new(2.0 * reach / n, h * (1.0 + 2.0 * MARGIN_Y) / n, 2.0 * reach / n);
        let mut body = vec![0.0f32; SLOT * SLOT * SLOT];
        for z in 0..SLOT {
            for y in 0..SLOT {
                for x in 0..SLOT {
                    // The outermost texels stay empty: nothing bleeds into the next slot.
                    if [x, y, z].iter().any(|&v| v == 0 || v == SLOT - 1) {
                        continue;
                    }
                    let c = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * cell;
                    let p = c + Vec3::new(-reach, low, -reach);
                    let mut d = f32::MIN;
                    for l in &lobes {
                        d = smax(d, l.depth(p), 0.1);
                    }
                    if is_storm {
                        for &(c, r) in &turrets {
                            d = smax(d, r - p.distance(c), 0.05);
                        }
                        d = smax(d, anvil(p, h, lean, wave), 0.12);
                    }
                    body[at(x, y, z)] = (d / BODY_DEPTH).clamp(0.0, 1.0);
                }
            }
        }
        let density: Vec<f32> = body.iter().map(|&b| mean_density(b)).collect();
        let far = distances(&body, cell);
        // The sky's light: from above and slanting in from around.
        let mut sky = vec![0.0f32; body.len()];
        for (dir, weight) in [
            (Vec3::new(0.0, 1.0, 0.0), 0.28),
            (Vec3::new(1.0, 0.7, 0.3), 0.18),
            (Vec3::new(-0.3, 0.7, 1.0), 0.18),
            (Vec3::new(-1.0, 0.7, -0.3), 0.18),
            (Vec3::new(0.3, 0.7, -1.0), 0.18),
        ] {
            for (s, d) in sky.iter_mut().zip(depths(&density, cell, dir.normalize())) {
                *s += weight * (-SKY_K * d).exp();
            }
        }
        let width = 2.0 * reach;
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut texels = Vec::with_capacity(4 * body.len());
        for i in 0..body.len() {
            // Rounded down: a ray never steps past the cloud.
            let d = ((far[i] / width).clamp(0.0, 1.0) * 255.0).floor() as u8;
            texels.extend([byte(body[i]), d, byte(sky[i]), byte(density[i])]);
        }
        Self { cell, texels, density }
    }
}

/// Distance (cloud radii) from each texel to the nearest one with any body, less a texel's
/// diagonal (the sampled body reaches half a texel out).
fn distances(body: &[f32], cell: Vec3) -> Vec<f32> {
    const FAR: f32 = 1e6;
    let mut d: Vec<f32> = body.iter().map(|&b| if b > 0.0 { 0.0 } else { FAR }).collect();
    // Squared distances, one axis after the other (lower envelope of parabolas).
    let mut line = [0.0f32; SLOT];
    for (axis, step) in [(0, cell.x), (1, cell.y), (2, cell.z)] {
        for a in 0..SLOT {
            for b in 0..SLOT {
                let i = |k: usize| match axis {
                    0 => at(k, a, b),
                    1 => at(a, k, b),
                    _ => at(a, b, k),
                };
                for (k, v) in line.iter_mut().enumerate() {
                    *v = d[i(k)];
                }
                for k in 0..SLOT {
                    d[i(k)] = (0..SLOT)
                        .map(|j| line[j] + ((j as f32 - k as f32) * step).powi(2))
                        .fold(f32::MAX, f32::min);
                }
            }
        }
    }
    let diagonal = cell.length();
    d.iter().map(|v| (v.sqrt() - diagonal).max(0.0)).collect()
}

/// Cloud between each texel and the light from `dir` (cloud radii at full density): swept slice
/// by slice away from the light, each slice reading the one before it where the ray came from.
fn depths(density: &[f32], cell: Vec3, dir: Vec3) -> Vec<f32> {
    let mut out = vec![0.0f32; density.len()];
    // In texels: the axis the light mostly runs along, and how far it slides across per slice.
    let v = (dir / cell).to_array();
    let axis = (0..3).max_by(|&a, &b| v[a].abs().total_cmp(&v[b].abs())).unwrap_or(1);
    let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);
    let (du, dv) = (v[ua] / v[axis].abs(), v[va] / v[axis].abs());
    // Length of the ray between two slices.
    let len = 1.0 / v[axis].abs();
    let i = |s: usize, u: usize, w: usize| {
        let mut c = [0; 3];
        (c[axis], c[ua], c[va]) = (s, u, w);
        at(c[0], c[1], c[2])
    };
    let last = SLOT as isize - 1;
    for k in 1..SLOT {
        let (s, from) = if v[axis] > 0.0 { (SLOT - 1 - k, SLOT - k) } else { (k, k - 1) };
        for w in 0..SLOT {
            for u in 0..SLOT {
                let (pu, pw) = (u as f32 + du, w as f32 + dv);
                let (fu, fw) = (pu.floor(), pw.floor());
                let (tu, tw) = (pu - fu, pw - fw);
                let mut depth = 0.0;
                let mut dense = 0.0;
                for (ou, ow, share) in [
                    (0, 0, (1.0 - tu) * (1.0 - tw)),
                    (1, 0, tu * (1.0 - tw)),
                    (0, 1, (1.0 - tu) * tw),
                    (1, 1, tu * tw),
                ] {
                    let (cu, cw) = (fu as isize + ou, fw as isize + ow);
                    if (0..=last).contains(&cu) && (0..=last).contains(&cw) {
                        let j = i(from, cu as usize, cw as usize);
                        depth += share * out[j];
                        dense += share * density[j];
                    }
                }
                let j = i(s, u, w);
                out[j] = depth + 0.5 * (dense + density[j]) * len;
            }
        }
    }
    out
}

impl Library {
    pub fn bake() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let shapes = std::thread::scope(|s| {
            // Four at a time: the game is loading beside it.
            let mut out = Vec::new();
            for first in (0..SLOTS).step_by(4) {
                let jobs: Vec<_> =
                    (first..first + 4).map(|slot| s.spawn(move || Shape::bake(slot))).collect();
                out.extend(jobs.into_iter().map(|j| j.join().expect("a cloud shape")));
            }
            out
        });
        #[cfg(target_arch = "wasm32")]
        let shapes = (0..SLOTS).map(Shape::bake).collect();
        Self { shapes }
    }

    /// The shape texels of `slot` (RGBA8).
    pub fn shape(&self, slot: usize) -> &[u8] {
        &self.shapes[slot].texels
    }

    /// The texels (R8) of slot `k` of the light, with the light coming from `dir`.
    pub fn light(&self, k: usize, dir: Vec3) -> Vec<u8> {
        let s = &self.shapes[k % SLOTS];
        depths(&s.density, s.cell, turned(dir, k / SLOTS))
            .into_iter()
            .map(|d| ((-LIGHT_K * d).exp() * 255.0).round() as u8)
            .collect()
    }
}

/// The corner of a slot in the atlas (texels).
pub fn corner(slot: usize) -> (u32, u32) {
    (((slot % COLUMNS) * SLOT) as u32, ((slot / COLUMNS) * SLOT) as u32)
}

/// The corner of a slot of the light in its atlas (texels).
pub fn light_corner(k: usize) -> (u32, u32, u32) {
    let (x, y) = corner(k % SLOTS);
    (x, y, (k / SLOTS * SLOT) as u32)
}

/// Slots of light uploaded a frame while the sun moves (all of them at first).
pub const LIGHT_UPLOADS: usize = 2;

/// The light in each of the [`LIGHTS`] slots (which bake it is, its texels).
#[derive(Clone, Default)]
pub struct Light {
    pub slots: Vec<Option<(u32, Arc<Vec<u8>>)>>,
}

/// How far the sun moves (cosine of the angle) before the light is baked again: about a degree.
const RELIGHT_COS: f32 = 0.99985;

/// Bakes the light again as the sun moves, on a thread (in the browser one slot a frame).
#[derive(Default)]
pub struct Relighter {
    dir: Vec3,
    generation: u32,
    light: Light,
    #[cfg(not(target_arch = "wasm32"))]
    job: Option<std::sync::Mutex<std::sync::mpsc::Receiver<(usize, Vec<u8>)>>>,
    #[cfg(target_arch = "wasm32")]
    next: usize,
}

impl Relighter {
    /// Call each frame with the direction to the light. The light so far, and whether every slot
    /// has some.
    pub fn update(&mut self, dir: Vec3) -> (&Light, bool) {
        self.light.slots.resize(LIGHTS, None);
        let Some(library) = get() else { return (&self.light, false) };
        let dir = dir.normalize_or(Vec3::Y);
        let moved = self.dir.dot(dir) < RELIGHT_COS;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(job) = &self.job {
                let rx = job.lock().unwrap_or_else(|e| e.into_inner());
                let mut done = false;
                loop {
                    match rx.try_recv() {
                        Ok((slot, texels)) => {
                            self.light.slots[slot] = Some((self.generation, Arc::new(texels)));
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            done = true;
                            break;
                        }
                    }
                }
                drop(rx);
                if done {
                    self.job = None;
                }
            }
            if moved && self.job.is_none() {
                self.dir = dir;
                self.generation += 1;
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    for slot in 0..LIGHTS {
                        if tx.send((slot, library.light(slot, dir))).is_err() {
                            return;
                        }
                    }
                });
                self.job = Some(std::sync::Mutex::new(rx));
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if moved && self.next == 0 {
                self.dir = dir;
                self.generation += 1;
                self.next = LIGHTS;
            }
            // More of them a frame while the first clouds wait for it.
            let some = if self.light.slots[0].is_some() { 1 } else { 4 };
            for _ in 0..some.min(self.next) {
                self.next -= 1;
                let texels = library.light(self.next, self.dir);
                self.light.slots[self.next] = Some((self.generation, Arc::new(texels)));
            }
        }
        let ready = self.light.slots.iter().all(Option::is_some);
        (&self.light, ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> &'static Library {
        static L: OnceLock<Library> = OnceLock::new();
        L.get_or_init(Library::bake)
    }

    #[test]
    fn light_falls_off_away_from_the_sun() {
        let l = library();
        let mid = SLOT / 2;
        for slot in 0..SLOTS {
            // From +x: the light only drops on the way through to -x.
            let t = l.light(slot, Vec3::X);
            let row: Vec<u8> = (0..SLOT).map(|x| t[at(x, SLOT / 3, mid)]).collect();
            assert_eq!(row[SLOT - 1], 255, "slot {slot}: lit at the sun's side");
            assert!(row.windows(2).all(|w| w[0] <= w[1]), "slot {slot}: {row:?}");
            assert!(row[0] < 60, "slot {slot}: dark behind, {}", row[0]);
        }
    }

    #[test]
    fn light_follows_the_sun_round() {
        let l = library();
        let (y, z) = (SLOT / 3, SLOT / 2);
        let (east, west) = (l.light(0, Vec3::X), l.light(0, Vec3::NEG_X));
        assert!(east[at(SLOT - 2, y, z)] > west[at(SLOT - 2, y, z)]);
        assert!(east[at(1, y, z)] < west[at(1, y, z)]);
    }

    #[test]
    fn each_way_round_has_the_suns_light_on_its_own_side() {
        let l = library();
        let sun = Vec3::new(1.0, 0.4, 0.1).normalize();
        for turn in 0..TURNS {
            assert_eq!(turned(turned(sun, turn), turn), sun);
            // As seen in the world, the side to the sun is the brighter one.
            let t = l.light(1 + turn * SLOTS, sun);
            let (mut near, mut far) = (0u64, 0u64);
            for i in 0..t.len() {
                let texel = Vec3::new(
                    (i % SLOT) as f32,
                    (i / SLOT % SLOT) as f32,
                    (i / SLOT / SLOT) as f32,
                );
                let world = turned(texel - 0.5 * (SLOT - 1) as f32, turn);
                let sum = if world.dot(sun) > 0.0 { &mut near } else { &mut far };
                *sum += t[i] as u64;
            }
            // (Most of a slot is empty and lit through.)
            assert!(near as f32 > 1.04 * far as f32, "turn {turn}: {near} against {far}");
        }
    }

    #[test]
    fn clouds_vary() {
        // Of a few dozen clouds of one height, hardly two share shape and way round.
        let mut seed = Rng(7);
        let mut seen = std::collections::HashMap::new();
        for _ in 0..240 {
            let s = (seed.next() * 65536.0) as u32 | (((seed.next() * 65536.0) as u32) << 16);
            *seen.entry((pick(false, 1.0, s), turn(s))).or_insert(0) += 1;
            let (x, z) = stretch(s);
            assert!((x * z - 1.0).abs() < 1e-5 && x.max(z) < 1.2);
        }
        assert_eq!(seen.len(), CUMULUS_EACH * TURNS);
        assert!(seen.values().all(|n| *n < 30), "{seen:?}");
    }

    #[test]
    #[ignore = "timing"]
    fn baking_time() {
        let t = std::time::Instant::now();
        let l = Library::bake();
        println!("{SLOTS} shapes: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        for k in 0..LIGHTS {
            std::hint::black_box(l.light(k, Vec3::new(0.5, 0.6, 0.2).normalize()));
        }
        println!("{LIGHTS} slots of light: {:?}", t.elapsed());
    }

    #[test]
    fn distances_never_pass_the_cloud() {
        let l = library();
        for slot in [0, 7, 13, SLOTS - 1] {
            let s = &l.shapes[slot];
            let width = s.cell.x * SLOT as f32;
            let solid: Vec<Vec3> = (0..SLOT * SLOT * SLOT)
                .filter(|i| s.texels[4 * i] > 0)
                .map(|i| {
                    Vec3::new((i % SLOT) as f32, (i / SLOT % SLOT) as f32, (i / SLOT / SLOT) as f32)
                })
                .collect();
            for i in (0..SLOT * SLOT * SLOT).step_by(9973) {
                let p = Vec3::new(
                    (i % SLOT) as f32,
                    (i / SLOT % SLOT) as f32,
                    (i / SLOT / SLOT) as f32,
                );
                let near =
                    solid.iter().map(|q| ((*q - p) * s.cell).length()).fold(f32::MAX, f32::min);
                let stored = s.texels[4 * i + 1] as f32 / 255.0 * width;
                assert!(stored <= near + 1e-4, "slot {slot}: {stored} past {near}");
            }
        }
    }

    #[test]
    fn slots_have_empty_borders_and_a_solid_middle() {
        let l = library();
        for slot in 0..SLOTS {
            let t = l.shape(slot);
            for a in 0..SLOT {
                for b in 0..SLOT {
                    for i in [at(0, a, b), at(SLOT - 1, a, b), at(a, 0, b), at(a, b, SLOT - 1)] {
                        assert_eq!(t[4 * i], 0);
                    }
                }
            }
            // Fully dense somewhere, however flat the cloud.
            let count = |least: u8| t.chunks(4).filter(|c| c[0] >= least).count();
            let (solid, any) = (count(200), count(1));
            assert!(count(255) > 0 && solid > any / 50, "slot {slot}: {solid} solid of {any}");
        }
    }

    #[test]
    fn clouds_pick_the_nearest_proportions() {
        assert!(pick(false, 0.5, 7) < CUMULUS_EACH);
        assert!((2 * CUMULUS_EACH..3 * CUMULUS_EACH).contains(&pick(false, 2.8, 7)));
        assert!(pick(true, 1.0, 7) >= 3 * CUMULUS_EACH);
    }
}
