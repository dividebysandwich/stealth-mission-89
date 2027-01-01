//! The layered clouds' 3D noise textures, generated once on the CPU (deterministic, tileable):
//!
//! - shape (`SHAPE`³ RGBA8): R Perlin-Worley (Perlin fBm carved by Worley fBm), G, B, A Worley
//!   fBm at 2x, 4x and 8x the base frequency, the base cloud shapes;
//! - billows (`SHAPE`³ RGBA8): what the clouds drawn one by one and the deck are cut with, as in "Nubis Cubed"
//!   (A. Schneider, Guerrilla Games, SIGGRAPH 2023): R, G wisps and B, A billows, each broad then
//!   fine. The billows are Alligator noise (round heads with firm creases between them, where
//!   Worley noise is a heap of equal balls), the wisps the same turned inside out and curled up.
//!
//! On native builds the textures are made on a thread started by [`start`]; the browser has none
//! and makes smaller ones at once.

use std::sync::OnceLock;

/// Shape texture size (texels per side).
#[cfg(not(target_arch = "wasm32"))]
pub const SHAPE: usize = 128;
#[cfg(target_arch = "wasm32")]
pub const SHAPE: usize = 64;

/// RGBA8 texels, x fastest, then y, then z.
pub struct NoiseSet {
    pub shape: Vec<u8>,
    pub billows: Vec<u8>,
}

static NOISE: OnceLock<NoiseSet> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();

/// The textures, once made.
pub fn get() -> Option<&'static NoiseSet> {
    NOISE.get()
}

/// Starts making the textures (once); `ready` tells when they are there.
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(|| {
        let _ = NOISE.set(generate());
    });
    #[cfg(target_arch = "wasm32")]
    {
        let _ = NOISE.set(generate());
    }
}

/// The textures are made.
pub fn ready() -> bool {
    NOISE.get().is_some()
}

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x
}

fn hash3(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    hash(
        (x as u32).wrapping_mul(0x8DA6_B343)
            ^ (y as u32).wrapping_mul(0xD816_3841)
            ^ (z as u32).wrapping_mul(0xCB1A_B31F)
            ^ seed.wrapping_mul(0x9E37_79B9),
    )
}

fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

/// The gradients of a tile of `n`³ cells: hashed once, read by every texel.
struct Gradients {
    n: i32,
    at: Vec<[f32; 3]>,
}

fn gradients(n: i32, seed: u32) -> Gradients {
    // One of the 12 cube-edge directions.
    const EDGES: [[f32; 3]; 12] = [
        [1.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
        [1.0, -1.0, 0.0],
        [-1.0, -1.0, 0.0],
        [1.0, 0.0, 1.0],
        [-1.0, 0.0, 1.0],
        [1.0, 0.0, -1.0],
        [-1.0, 0.0, -1.0],
        [0.0, 1.0, 1.0],
        [0.0, -1.0, 1.0],
        [0.0, 1.0, -1.0],
        [0.0, -1.0, -1.0],
    ];
    let mut at = Vec::with_capacity((n * n * n) as usize);
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                at.push(EDGES[(hash3(x, y, z, seed) % 12) as usize]);
            }
        }
    }
    Gradients { n, at }
}

/// Gradient noise at `p` (0..1 per tile) with `period` cells across the tile, about -1..1.
fn perlin(p: [f32; 3], g: &Gradients) -> f32 {
    let n = g.n;
    let q = p.map(|v| v * n as f32);
    let i = q.map(|v| v.floor() as i32);
    let f = [q[0] - i[0] as f32, q[1] - i[1] as f32, q[2] - i[2] as f32];
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let u = f.map(fade);
    let w = i.map(|v| {
        let a = v.rem_euclid(n);
        [a, if a + 1 == n { 0 } else { a + 1 }]
    });
    let mut c = [0.0f32; 8];
    for (k, ck) in c.iter_mut().enumerate() {
        let o = [k & 1, (k >> 1) & 1, (k >> 2) & 1];
        let gr = g.at[((w[2][o[2]] * n + w[1][o[1]]) * n + w[0][o[0]]) as usize];
        let d = [f[0] - o[0] as f32, f[1] - o[1] as f32, f[2] - o[2] as f32];
        *ck = gr[0] * d[0] + gr[1] * d[1] + gr[2] * d[2];
    }
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x0 = lerp(lerp(c[0], c[1], u[0]), lerp(c[2], c[3], u[0]), u[1]);
    let x1 = lerp(lerp(c[4], c[5], u[0]), lerp(c[6], c[7], u[0]), u[1]);
    lerp(x0, x1, u[2])
}

/// The feature points of a tile of `n`³ cells (where in their cell) and their heights: hashed
/// once, read by every texel.
struct Cells {
    n: i32,
    at: Vec<[f32; 4]>,
}

fn cells(n: i32, seed: u32) -> Cells {
    let mut at = Vec::with_capacity((n * n * n) as usize);
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let h = hash3(x, y, z, seed);
                at.push([
                    unit(h),
                    unit(hash(h ^ 0x68E3_1DA4)),
                    unit(hash(h ^ 0xB529_7A4D)),
                    unit(hash(h ^ 0x1B87_3593)),
                ]);
            }
        }
    }
    Cells { n, at }
}

/// A coordinate's cell, how far into it, and the three cells about it wrapped in the tile.
fn about(q: f32, n: i32) -> (i32, f32, [i32; 3]) {
    let i = q.floor() as i32;
    let w = i.rem_euclid(n);
    let below = if w == 0 { n - 1 } else { w - 1 };
    let above = if w + 1 == n { 0 } else { w + 1 };
    (i, q - i as f32, [below, w, above])
}

/// Inverted cellular noise (1 at the feature points, 0 a cell away).
fn worley(p: [f32; 3], t: &Cells) -> f32 {
    let n = t.n;
    let q = p.map(|v| v * n as f32);
    let [x, y, z] = q.map(|v| about(v, n));
    // (The own cell first, then those that can still hold a nearer point.)
    let mut best = f32::MAX;
    let mut look = |dx: usize, dy: usize, dz: usize| {
        let o = t.at[((z.2[dz] * n + y.2[dy]) * n + x.2[dx]) as usize];
        let d = [
            (x.0 + dx as i32 - 1) as f32 + o[0] - q[0],
            (y.0 + dy as i32 - 1) as f32 + o[1] - q[1],
            (z.0 + dz as i32 - 1) as f32 + o[2] - q[2],
        ];
        best = best.min(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
        best
    };
    let mut nearest = look(1, 1, 1);
    // The least distance, squared, to each of the three cells along an axis.
    let gaps = |f: f32| [f * f, 0.0, (1.0 - f) * (1.0 - f)];
    let (gx, gy, gz) = (gaps(x.1), gaps(y.1), gaps(z.1));
    for (dz, &az) in gz.iter().enumerate() {
        for (dy, &ay) in gy.iter().enumerate() {
            for (dx, &ax) in gx.iter().enumerate() {
                if ax + ay + az < nearest && (dx, dy, dz) != (1, 1, 1) {
                    nearest = look(dx, dy, dz);
                }
            }
        }
    }
    1.0 - nearest.sqrt().min(1.0)
}

/// Three octaves of [`worley`].
struct Worley([Cells; 3]);

fn worley_tables(n: i32, seed: u32) -> Worley {
    Worley([cells(n, seed), cells(n * 2, seed + 1), cells(n * 4, seed + 2)])
}

fn worley_fbm(p: [f32; 3], t: &Worley) -> f32 {
    worley(p, &t.0[0]) * 0.625 + worley(p, &t.0[1]) * 0.25 + worley(p, &t.0[2]) * 0.125
}

fn remap(v: f32, lo: f32, hi: f32, a: f32, b: f32) -> f32 {
    a + (v - lo) / (hi - lo) * (b - a)
}

/// What the shape is made of.
struct ShapeTables {
    perlin: [Gradients; 4],
    worley: [Worley; 4],
}

fn shape_tables() -> ShapeTables {
    ShapeTables {
        perlin: std::array::from_fn(|o| gradients(4 << o, 11 + o as u32)),
        worley: [(4, 101), (4, 201), (8, 301), (16, 401)].map(|(n, s)| worley_tables(n, s)),
    }
}

/// The shape texel at `p` (0..1 per tile): Perlin-Worley and three Worley fBms.
fn shape(p: [f32; 3], t: &ShapeTables) -> [f32; 4] {
    let mut perlin_fbm = 0.0;
    let mut amp = 1.0;
    for g in &t.perlin {
        perlin_fbm += amp * perlin(p, g);
        amp *= 0.5;
    }
    let perlin01 = (perlin_fbm * 0.5 + 0.5).clamp(0.0, 1.0);
    let w = worley_fbm(p, &t.worley[0]);
    let pw = remap(perlin01, 0.0, 1.0, w, 1.0).clamp(0.0, 1.0);
    [pw, worley_fbm(p, &t.worley[1]), worley_fbm(p, &t.worley[2]), worley_fbm(p, &t.worley[3])]
}

/// Alligator noise: how much the strongest feature stands out over the next one, 0 where two
/// meet. Heads of all sizes and heights.
fn alligator(p: [f32; 3], t: &Cells) -> f32 {
    let n = t.n;
    let q = p.map(|v| v * n as f32);
    let [x, y, z] = q.map(|v| about(v, n));
    let (mut first, mut second) = (0.0f32, 0.0f32);
    // The least distance, squared, to each of the three cells along an axis.
    let gaps = |f: f32| [f * f, 0.0, (1.0 - f) * (1.0 - f)];
    let (gx, gy, gz) = (gaps(x.1), gaps(y.1), gaps(z.1));
    for (dz, &az) in gz.iter().enumerate() {
        for (dy, &ay) in gy.iter().enumerate() {
            for (dx, &ax) in gx.iter().enumerate() {
                // (A feature reaches a cell's width: none from farther counts.)
                if ax + ay + az >= 1.0 {
                    continue;
                }
                let o = t.at[((z.2[dz] * n + y.2[dy]) * n + x.2[dx]) as usize];
                let d = [
                    (x.0 + dx as i32 - 1) as f32 + o[0] - q[0],
                    (y.0 + dy as i32 - 1) as f32 + o[1] - q[1],
                    (z.0 + dz as i32 - 1) as f32 + o[2] - q[2],
                ];
                let d = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                if d >= 1.0 {
                    continue;
                }
                let s = 1.0 - d.sqrt();
                let v = s * s * (3.0 - 2.0 * s) * o[3];
                if v > first {
                    (first, second) = (v, first);
                } else if v > second {
                    second = v;
                }
            }
        }
    }
    first - second
}

/// Three octaves of [`alligator`].
struct Alligator([Cells; 3]);

fn alligator_tables(n: i32, seed: u32) -> Alligator {
    Alligator([cells(n, seed), cells(n * 2, seed + 1), cells(n * 4, seed + 2)])
}

fn alligator_fbm(p: [f32; 3], t: &Alligator) -> f32 {
    alligator(p, &t.0[0]) + alligator(p, &t.0[1]) * 0.5 + alligator(p, &t.0[2]) * 0.25
}

/// A turning flow: the curl of three gradient noises, `p` carried along `by` of it.
struct Curl {
    noise: [Gradients; 3],
    by: f32,
}

fn curled(p: [f32; 3], t: &Curl) -> [f32; 3] {
    const E: f32 = 0.01;
    let period = t.noise[0].n;
    // How fast noise `k` changes along `axis`.
    let slope = |k: usize, axis: usize| {
        let (mut a, mut b) = (p, p);
        a[axis] += E;
        b[axis] -= E;
        (perlin(a, &t.noise[k]) - perlin(b, &t.noise[k])) / (2.0 * E * period as f32)
    };
    let curl = [slope(2, 1) - slope(1, 2), slope(0, 2) - slope(2, 0), slope(1, 0) - slope(0, 1)];
    [0, 1, 2].map(|a| p[a] + t.by * curl[a])
}

/// What the billows are made of: the wisps' flows and cells, the billows' cells.
struct BillowTables {
    wisps: [(Curl, Alligator); 2],
    billows: [Alligator; 2],
}

fn billow_tables() -> BillowTables {
    let wisp = |n: i32, by: f32, seed: u32| {
        let noise = std::array::from_fn(|k| gradients(n, seed + 50 + k as u32));
        (Curl { noise, by }, alligator_tables(n, seed))
    };
    BillowTables {
        wisps: [wisp(3, 0.10, 801), wisp(8, 0.05, 821)],
        billows: [alligator_tables(3, 841), alligator_tables(8, 861)],
    }
}

/// The billows' texel at `p`, each channel about 0..1: see the module.
fn billows(p: [f32; 3], t: &BillowTables) -> [f32; 4] {
    let wisp = |k: usize| 1.0 - 1.15 * alligator_fbm(curled(p, &t.wisps[k].0), &t.wisps[k].1);
    let billow = |k: usize| 1.35 * alligator_fbm(p, &t.billows[k]).powf(0.75);
    [wisp(0), wisp(1), billow(0), billow(1)]
}

fn bake(n: usize, texel: impl Fn([f32; 3]) -> [f32; 4] + Sync) -> Vec<u8> {
    let mut out = vec![0u8; n * n * n * 4];
    let slice = n * n * 4;
    let fill = |z: usize, chunk: &mut [u8]| {
        for y in 0..n {
            for x in 0..n {
                let p = [x, y, z].map(|v| (v as f32 + 0.5) / n as f32);
                let t = texel(p);
                let o = (y * n + x) * 4;
                for (c, v) in t.iter().enumerate() {
                    chunk[o + c] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).max(1);
        let per = n.div_ceil(threads);
        std::thread::scope(|s| {
            for (t, block) in out.chunks_mut(slice * per).enumerate() {
                let fill = &fill;
                s.spawn(move || {
                    for (k, chunk) in block.chunks_mut(slice).enumerate() {
                        fill(t * per + k, chunk);
                    }
                });
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    for (z, chunk) in out.chunks_mut(slice).enumerate() {
        fill(z, chunk);
    }
    out
}

/// The smaller levels of an RGBA8 texture `n` texels a side, each half the one before.
pub fn mips(data: &[u8], n: usize) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut n = n;
    while n > 4 {
        let from = out.last().map_or(data, |v| v.as_slice());
        let half = n / 2;
        let mut next = Vec::with_capacity(half * half * half * 4);
        for z in 0..half {
            for y in 0..half {
                for x in 0..half {
                    for c in 0..4 {
                        let sum: u32 = (0..8)
                            .map(|k| {
                                let (i, j, l) =
                                    (2 * x + (k & 1), 2 * y + (k >> 1 & 1), 2 * z + (k >> 2));
                                from[((l * n + j) * n + i) * 4 + c] as u32
                            })
                            .sum();
                        next.push((sum / 8) as u8);
                    }
                }
            }
        }
        out.push(next);
        n = half;
    }
    out
}

/// Makes the textures.
pub fn generate() -> NoiseSet {
    let (s, b) = (shape_tables(), billow_tables());
    NoiseSet { shape: bake(SHAPE, |p| shape(p, &s)), billows: bake(SHAPE, |p| billows(p, &b)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_tiles() {
        let (s, b) = (shape_tables(), billow_tables());
        for p in [[0.013, 0.42, 0.77], [0.5, 0.001, 0.25], [0.9, 0.9, 0.1]] {
            for axis in 0..3 {
                let mut q = p;
                q[axis] += 1.0;
                let (a, c) = (shape(p, &s), shape(q, &s));
                let (e, f) = (billows(p, &b), billows(q, &b));
                for k in 0..4 {
                    assert!((a[k] - c[k]).abs() < 1e-4, "shape {k} along {axis}");
                    assert!((e[k] - f[k]).abs() < 1e-3, "billows {k} along {axis}");
                }
            }
        }
    }

    #[test]
    fn noise_has_range() {
        let n = 16;
        let (st, bt) = (shape_tables(), billow_tables());
        let shape = |p| shape(p, &st);
        let billows = |p| billows(p, &bt);
        for (name, texel) in
            [("shape", &shape as &dyn Fn([f32; 3]) -> [f32; 4]), ("billows", &billows)]
        {
            let mut lo = [1.0f32; 4];
            let mut hi = [0.0f32; 4];
            for i in 0..n * n * n {
                let p = [i % n, (i / n) % n, i / (n * n)].map(|v| (v as f32 + 0.5) / n as f32);
                let s = texel(p);
                for k in 0..4 {
                    lo[k] = lo[k].min(s[k]);
                    hi[k] = hi[k].max(s[k]);
                }
            }
            for k in 0..4 {
                assert!(hi[k] - lo[k] > 0.4, "{name} {k}: {} .. {}", lo[k], hi[k]);
            }
        }
    }
}
