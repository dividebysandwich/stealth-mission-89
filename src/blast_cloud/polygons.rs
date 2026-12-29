//! A blast's cloud as flat polygons (`Effects::polygon_blasts`), in the look of the first 3D
//! flight simulators: every lobe a lump of twenty flat faces turning with it, each face of one
//! palette colour. The fire goes face by face from white through yellow and orange to red and
//! then to smoke, so patches of it burn on between the grey ones. Opaque: the smoke doesn't thin
//! out, its lumps shrink away one after the other.
//!
//! The fire's faces shine by themselves, the smoke's take the sun: a mesh each (explosions.rs
//! `show_facets`).

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{BlastCloud, Site, smooth};

/// Triangles, each of one palette colour word (three vertices with the same).
#[derive(Default)]
pub struct Facets {
    pub positions: Vec<Vec3>,
    pub words: Vec<u32>,
}

/// The fire's and the smoke's faces of all blasts.
#[derive(Default)]
pub struct Polygons {
    pub fire: Facets,
    pub smoke: Facets,
}

impl Facets {
    /// A face seen from the side away from `inside`.
    fn face(&mut self, [a, b, c]: [Vec3; 3], inside: Vec3, word: u32) {
        let out = (b - a).cross(c - a).dot((a + b + c) / 3.0 - inside);
        self.positions.extend(if out < 0.0 { [a, c, b] } else { [a, b, c] });
        self.words.extend([word; 3]);
    }
}

/// The palette's fire, white hot to red; then the reds it goes out in.
const FIRE: (u32, u32) = (80, 95);
const EMBERS: [u32; 3] = [41, 42, 39];
/// The smoke's greys, black to white: a palette colour, or two mixed (`hi << 8 | lo`).
const GREYS: [u32; 9] = [0xFF05, 0x0805, 0xFF08, 0x0E08, 0xFF0E, 0x070E, 0xFF07, 0x0F07, 0xFF0F];
/// The dust's: tan and grey mixed.
const DUST: [u32; 3] = [0x1208, 0x120E, 0x1207];

/// The colour of a face as hot as `heat` (1 white .. 0), None: it is smoke.
fn fire_word(heat: f32) -> Option<u32> {
    if heat <= 0.02 {
        return None;
    }
    let c = if heat < 0.12 {
        EMBERS[2 - ((heat - 0.02) / 0.1 * 2.99) as usize]
    } else {
        let t = ((1.0 - heat) / 0.88).clamp(0.0, 1.0);
        FIRE.0 + (t * (FIRE.1 - FIRE.0) as f32).round() as u32
    };
    Some(0xFF00 | c)
}

fn grey_word(level: f32) -> u32 {
    GREYS[(level.max(0.0) as usize).min(GREYS.len() - 1)]
}

/// A number 0..1 of the blast's `seed`, always the same for the same `k`.
fn hash(seed: f32, k: usize) -> f32 {
    let mut x = seed.to_bits() ^ (k as u32 + 1).wrapping_mul(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x45D9_F3B5);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((x ^ (x >> 16)) >> 8) as f32 / 16_777_216.0
}

const G: f32 = 1.618_034;
/// An icosahedron (its corners at `CORNER` from the middle).
const CORNERS: [Vec3; 12] = [
    Vec3::new(-1.0, G, 0.0),
    Vec3::new(1.0, G, 0.0),
    Vec3::new(-1.0, -G, 0.0),
    Vec3::new(1.0, -G, 0.0),
    Vec3::new(0.0, -1.0, G),
    Vec3::new(0.0, 1.0, G),
    Vec3::new(0.0, -1.0, -G),
    Vec3::new(0.0, 1.0, -G),
    Vec3::new(G, 0.0, -1.0),
    Vec3::new(G, 0.0, 1.0),
    Vec3::new(-G, 0.0, -1.0),
    Vec3::new(-G, 0.0, 1.0),
];
const CORNER: f32 = 1.902_113;
const FACES: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// A lump of fire, smoke or dust: twenty faces, its corners uneven by its `seed` (`jag`: how
/// far the longest stand out), slowly heaving with the time `t`.
struct Lump {
    middle: Vec3,
    r: Vec3,
    turn: Quat,
    seed: f32,
    jag: f32,
    t: f32,
}

impl Lump {
    /// Gives `face` each of them, with the lump's middle, a number 0..1 of its own and how far
    /// it looks up (-1 .. 1).
    fn faces(&self, mut face: impl FnMut([Vec3; 3], Vec3, f32, f32)) {
        let corners: [Vec3; 12] = std::array::from_fn(|k| {
            let h = hash(self.seed, k);
            let out = 0.82 + 0.3 * h + if h > 0.62 { self.jag } else { -0.2 * self.jag };
            let heave = 0.07 * (self.t * 0.9 + h * 40.0).sin();
            self.middle + self.turn * CORNERS[k] / CORNER * (out + heave) * self.r
        });
        for (k, f) in FACES.iter().enumerate() {
            let f = f.map(|c| corners[c]);
            let up = ((f[0] + f[1] + f[2]) / 3.0 - self.middle).normalize_or_zero().y;
            face(f, self.middle, hash(self.seed, 20 + k), up);
        }
    }
}

/// The fire's spikes shot out by the burst, the lumps of a land blast's stem and those of dust
/// round its foot, the spray's sectors and jets.
const SPIKES: usize = 9;
const STEM: usize = 6;
const DUST_LUMPS: usize = 15;
const SECTORS: usize = 18;
const JETS: usize = 11;

impl BlastCloud {
    /// Its faces now, about `anchor`; `daylight` 0 (night) .. 1.
    pub fn polygons(&self, anchor: DVec3, daylight: f32, out: &mut Polygons) {
        let at = (self.pos - anchor).as_vec3();
        // (The greys keep their brightness in the night's palette.)
        let dim = 0.4 + 0.6 * daylight.clamp(0.0, 1.0);
        self.lumps(at, dim, out);
        self.spikes(at, out);
        self.dust(at, dim, &mut out.smoke);
        self.spray(at, dim, &mut out.smoke);
    }

    /// The rolling cloud.
    fn lumps(&self, at: Vec3, dim: f32, out: &mut Polygons) {
        let t = self.age;
        // Jagged as it bursts, then rounder.
        let jag = 0.32 + 0.6 * (1.0 - smooth(0.05, 0.9, t));
        let gone = 1.0 - self.fade();
        let old = (t / self.life).min(1.0);
        for (i, l) in self.lobes.iter().enumerate() {
            let go = 0.5 * hash(self.seed, i);
            let left = 1.0 - smooth(go, go + 0.5, gone);
            if left <= 0.01 {
                continue;
            }
            // (A little larger than the marched ones, whose billows stand out of them.)
            let r = Vec3::splat(self.radius(l) * left * 1.15);
            // It burns longer than the marched one, whose fire shows in the cracks.
            let burnt = (t / (1.7 * l.fire)).min(1.0);
            let flash = 0.5 * (1.0 - smooth(0.0, 0.35, t));
            let heat = (1.0 - burnt).powf(0.6) * 0.98 + flash;
            // Darkest when fresh; each lump its own shade, its top lighter.
            let shade = 0.8 + 2.4 * old + 3.4 * l.seed;
            Lump { middle: at + l.at, r, turn: l.turn, seed: l.seed, jag, t }.faces(
                |f, middle, h, up| match fire_word(heat - 0.55 * h * h + 0.06 * up) {
                    Some(word) if burnt < 1.0 => out.fire.face(f, middle, word),
                    _ => {
                        let level = shade + 1.3 * h + 0.8 * up;
                        out.smoke.face(f, middle, grey_word(level * dim));
                    }
                },
            );
        }
    }

    /// The burst: a white star for a moment, and long thin spikes of fire.
    fn spikes(&self, at: Vec3, out: &mut Polygons) {
        let t = self.age;
        let air = self.site == Site::Air;
        let middle = at + if air { Vec3::ZERO } else { Vec3::Y * 0.3 * self.size };
        if t < 0.13 {
            let r = self.size * (0.7 + 5.0 * t) / CORNER;
            let corners: [Vec3; 12] = std::array::from_fn(|k| {
                let long = if hash(self.seed, 40 + k) > 0.5 { 1.7 } else { 0.55 };
                let p = middle + CORNERS[k] * r * long;
                if air { p } else { p.with_y(p.y.max(at.y)) }
            });
            for f in FACES {
                out.fire.face(f.map(|c| corners[c]), middle, 0xFF0F);
            }
        }
        let long = (1.0 - (-t / 0.09).exp()) * (1.0 - smooth(0.25, 0.95, t));
        if long <= 0.01 {
            return;
        }
        for k in 0..SPIKES {
            let h = |n: usize| hash(self.seed, 60 + 4 * k + n);
            let a = (k as f32 + 0.8 * h(0)) / SPIKES as f32 * std::f32::consts::TAU;
            let up = if air { 1.8 * h(1) - 0.9 } else { 0.12 + 0.8 * h(1) };
            let flat = (1.0 - up * up).sqrt();
            let d = Vec3::new(a.cos() * flat, up, a.sin() * flat);
            let tip = middle + d * self.size * (1.3 + 1.1 * h(2)) * long;
            let (u, v) = d.any_orthonormal_pair();
            let w = self.size * (0.10 + 0.09 * h(3)) * long;
            let foot = [u, v * 0.87 - u * 0.5, -v * 0.87 - u * 0.5].map(|o| middle + o * w);
            for s in 0..3 {
                let heat = 0.95 - 0.55 * t - 0.16 * s as f32;
                let word = fire_word(heat.max(0.13)).unwrap_or(0xFF29);
                out.fire.face([foot[s], foot[(s + 1) % 3], tip], middle + d * 0.1 * w, word);
            }
        }
    }

    /// On land: the stem under the cloud, and lumps of dust driven out along the ground.
    fn dust(&self, at: Vec3, dim: f32, out: &mut Facets) {
        if self.site != Site::Land {
            return;
        }
        let shade = |h: f32| {
            if dim < 0.6 { grey_word(2.0 * h) } else { DUST[((h * 2.99) as usize).min(2)] }
        };
        let lump = |n: usize, middle: Vec3, r: Vec3, out: &mut Facets, dust: bool| {
            let seed = hash(self.seed, 100 + n);
            let turn = Quat::from_rotation_y(seed * 6.0 + self.age * (0.5 - seed) * 0.8);
            Lump { middle, r, turn, seed, jag: 0.45, t: self.age }.faces(|f, middle, h, up| {
                let level = 1.6 + 2.0 * seed + 1.2 * h + 0.8 * up;
                out.face(f, middle, if dust { shade(h) } else { grey_word(level * dim) });
            });
        };
        let (r, top, density) = self.stem();
        if density > 0.01 {
            // Lumps on top of each other, drawn up into the cloud one after the other.
            let r = 1.35 * r * (density / 0.75).sqrt();
            for k in 0..STEM {
                let y = ((k as f32 + 0.4) / STEM as f32 + 0.05 * self.age).fract();
                let h = |n: usize| hash(self.seed, 200 + 2 * k + n) - 0.5;
                let aside = Vec3::new(h(0), 0.0, h(1)) * r * 0.9;
                let middle = at + self.axis * y * y + Vec3::Y * top * y + aside;
                // Wide at the foot and into the cloud; new at the foot, it swells out first.
                let wide = (0.75 + 0.55 * (1.0 - y).powi(4) + 0.45 * y) * smooth(0.0, 0.08, y);
                let tall = (top / STEM as f32 * 0.95).max(r * 0.8);
                lump(k, middle, Vec3::new(r * wide, tall, r * wide), out, false);
            }
        }
        let t = self.age / (self.size / super::BOMB).sqrt();
        let left = 1.0 - smooth(1.5, 6.5, t);
        let grown = (1.0 - (-t / 0.25).exp()) * left;
        if grown <= 0.01 {
            return;
        }
        for k in 0..DUST_LUMPS {
            let h = |n: usize| hash(self.seed, 260 + 4 * k + n);
            let a = (k as f32 + 0.8 * h(0)) / DUST_LUMPS as f32 * std::f32::consts::TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let far = self.size * (0.6 + (0.7 + 1.1 * h(1)) * (1.0 - (-t / 0.45).exp()));
            let s = self.size * (0.2 + 0.24 * h(2)) * grown * (1.0 + 0.12 * t);
            lump(20 + k, at + d * far, Vec3::new(s, s * 0.4, s), out, true);
        }
    }

    /// On the water: the low disc of spray running out, and the crown of jets.
    fn spray(&self, at: Vec3, dim: f32, out: &mut Facets) {
        let (reach, tall, density) = self.surge();
        if density <= 0.01 {
            return;
        }
        let white = |h: f32| grey_word((6.3 + 2.4 * h) * dim);
        // (Off the water so far that the swell and the depth's steps don't cut it.)
        let high = reach * 0.032 * density.sqrt() + 0.6;
        let ring = |s: usize, k: usize| {
            let h = hash(self.seed, 300 + k * SECTORS + s % SECTORS);
            let a = (s as f32 + 0.35 * h) / SECTORS as f32 * std::f32::consts::TAU;
            let (r, y) = match k {
                0 => (0.34 + 0.1 * h, 1.0 + 0.9 * h),
                // Long points and short ones in turn.
                _ if s % 2 == 0 => (0.72 + 0.34 * h, 0.12),
                _ => (0.42 + 0.14 * h, 0.12),
            };
            at + Vec3::new(a.cos(), 0.0, a.sin()) * reach * r + Vec3::Y * high * y
        };
        let below = at - Vec3::Y * reach;
        let mut sheet = |f: [Vec3; 3], h: f32| {
            // It breaks up: its faces shrink away one after the other.
            let k = smooth(0.0, 0.4, density * 1.15 - 0.75 * h);
            if k > 0.01 {
                let c = (f[0] + f[1] + f[2]) / 3.0;
                out.face(f.map(|p| c + (p - c) * k), below, white(h));
            }
        };
        let centre = at + Vec3::Y * high * 0.8;
        for s in 0..SECTORS {
            let h = |n: usize| hash(self.seed, 400 + 3 * s + n);
            let (a, b) = (ring(s, 0), ring(s + 1, 0));
            let (c, d) = (ring(s, 1), ring(s + 1, 1));
            sheet([centre, a, b], h(0));
            sheet([a, c, b], h(1));
            sheet([b, c, d], h(2));
        }
        if tall <= 0.08 * self.size {
            return;
        }
        for k in 0..JETS {
            let h = |n: usize| hash(self.seed, 500 + 4 * k + n);
            let a = (k as f32 + 0.7 * h(0)) / JETS as f32 * std::f32::consts::TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-a.sin(), 0.0, a.cos());
            let foot = at + d * reach * (0.10 + 0.07 * h(1));
            let height = tall * (0.6 + 0.8 * h(2));
            let tip = foot + Vec3::Y * height + d * height * (0.25 + 0.3 * h(3));
            let w = self.size * 0.3;
            let base = [foot + d * w, foot + side * w, foot - d * w, foot - side * w];
            for i in 0..4 {
                let word = white(hash(self.seed, 560 + 4 * k + i));
                out.face([base[i], base[(i + 1) % 4], tip], foot + Vec3::Y * 0.1, word);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind of blast is fire first and smoke after, of finite faces that point outwards,
    /// and nothing is left of it in the end.
    #[test]
    fn it_burns_then_smokes_then_is_gone() {
        for site in [Site::Land, Site::Water, Site::Ship, Site::Air] {
            let pos = DVec3::new(500.0, 30.0, -900.0);
            let mut c = BlastCloud::new(pos, site, 28.0, Vec3::ZERO, 11);
            let faces = |c: &BlastCloud| {
                let mut p = Polygons::default();
                c.polygons(pos, 1.0, &mut p);
                for f in [&p.fire, &p.smoke] {
                    assert_eq!(f.positions.len(), f.words.len());
                    assert_eq!(f.words.len() % 3, 0);
                    assert!(f.positions.iter().all(|p| p.is_finite()));
                }
                (p.fire.words.len() / 3, p.smoke.words.len() / 3)
            };
            c.step(0.2, Vec3::ZERO);
            assert!(faces(&c).0 > 200, "{site:?}");
            while c.age < 6.0 {
                c.step(0.05, Vec3::ZERO);
            }
            let (fire, smoke) = faces(&c);
            assert!(fire == 0 && smoke > 100, "{site:?} {fire} {smoke}");
            while c.step(0.05, Vec3::ZERO) {}
            assert_eq!(faces(&c), (0, 0), "{site:?}");
        }
    }

    #[test]
    fn fire_cools_from_white_through_yellow_to_red() {
        let c = |h: f32| fire_word(h).map(|w| w & 0xFF);
        assert_eq!(c(1.4), Some(80));
        assert_eq!(c(0.12), Some(95));
        assert_eq!((c(0.11), c(0.03), c(0.0)), (Some(41), Some(39), None));
        assert!((85..=87).contains(&c(0.65).unwrap()));
        assert!(grey_word(-1.0) == GREYS[0] && grey_word(99.0) == GREYS[8]);
    }
}
