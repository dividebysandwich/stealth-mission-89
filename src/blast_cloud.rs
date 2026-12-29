//! The fire and smoke of a big blast (explosions.rs) as a handful of lobes: thrown out by the
//! blast, joined into one fireball, carried up as a vortex ring (up through the middle, out over
//! the top, down the outside), each turning with the ring while it cools from fire to smoke.
//! One simulation, drawn in two ways: marched as a volume (`bevy_fast_clouds::blast`, the detail
//! by the clouds' quality; the Steam Frame's renderer has a march of its own, blast.glsl) or as
//! camera-facing sprites (billboard clouds, classic shading, more blasts than are marched at
//! once, the headset's pod picture), or as flat polygons (`polygons`).
//!
//! Everything follows from the seed: a blast looks the same again.

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy_fast_clouds::blast::{BlastLobe, BlastVolume, LOBES};

pub mod polygons;

/// Where a blast went off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// On land: a stem of dust under the cloud.
    Land,
    /// On the water: a wide disc of spray and a crown of jets, a smaller fireball.
    Water,
    /// On something burning on the water (a ship): the spray and the whole fireball.
    Ship,
    /// In the air: thrown out all round.
    Air,
}

impl Site {
    fn water(self) -> bool {
        matches!(self, Site::Water | Site::Ship)
    }
}

/// How fast the lobes' burst is braked (1/s) and how far it throws them (fireball radii).
const BURST_DRAG: f32 = 6.0;
const BURST_REACH: (f32, f32) = (0.68, 1.22);
/// A lobe's radius when it has burst out (fireball radii), and seconds for most of it.
const LOBE_SIZE: (f32, f32) = (0.40, 0.62);
const LOBE_GROWS: f32 = 0.16;
/// The ring's climb (fireball radii a second), and seconds over which it dies away.
const RISE: f32 = 0.46;
const RISE_SECS: f32 = 4.5;
/// The ring's turning (radians a second) at its fastest, and seconds over which it dies away.
const TURN: f32 = 1.05;
const TURN_SECS: f32 = 4.5;
/// How much more each lobe turns in itself than the ring carries it round.
const SELF_TURN: f32 = 1.35;
/// Seconds a bomb's cloud lasts (`BOMB` fireball radius); smaller ones go sooner.
const LIFE: f32 = 18.0;
const BOMB: f32 = 28.0;
/// The spray disc's radius (fireball radii) and seconds for most of it.
const SURGE_REACH: f32 = 4.6;
const SURGE_SECS: f32 = 0.45;

struct Lobe {
    /// From the blast's place (m).
    at: Vec3,
    vel: Vec3,
    /// Its radius once burst out (m).
    size: f32,
    turn: Quat,
    /// Its own idle turning (rad/s).
    spin: Vec3,
    /// Seconds until its fire is out.
    fire: f32,
    seed: f32,
}

pub struct BlastCloud {
    /// Its place (Bevy world; on the ground for a ground blast).
    pub pos: DVec3,
    pub site: Site,
    /// The fireball's radius (m).
    pub size: f32,
    pub age: f32,
    life: f32,
    lobes: [Lobe; LOBES],
    /// The ring's height over the blast's place and its radius (m), and its drift.
    height: f32,
    ring: f32,
    axis: Vec3,
    /// What the blast's target flew at (m/s).
    carry: Vec3,
    seed: f32,
}

/// One camera-facing puff of a cloud drawn as sprites.
pub struct Sprite {
    pub pos: DVec3,
    pub size: f32,
    pub rgb: Vec3,
    pub alpha: f32,
    pub glow: f32,
    pub rot: f32,
    pub seed: f32,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn range(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

impl BlastCloud {
    pub fn new(pos: DVec3, site: Site, size: f32, carry: Vec3, seed: u32) -> Self {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9) | 1);
        for _ in 0..4 {
            r.unit();
        }
        let size = if site == Site::Water { size * 0.62 } else { size };
        let k = (size / BOMB).sqrt();
        let air = site == Site::Air;
        let around = r.unit() * std::f32::consts::TAU;
        // One side of the blast runs a little ahead of the others.
        let lean = Vec3::new(around.cos(), 0.0, around.sin()) * 0.22;
        let lobes = std::array::from_fn(|i| {
            // Evenly spread (golden angle), then shaken.
            let a = around + i as f32 * 2.399_963 + r.range((-0.35, 0.35));
            let up = if air {
                1.0 - 2.0 * (i as f32 + 0.5) / LOBES as f32
            } else {
                // Mostly low and wide, a few over the top.
                [0.05, 0.6, 0.12, 0.35, 0.05, 0.85, 0.2, 0.1, 0.5, 0.05, 0.25, 0.7][i % 12]
            } + r.range((-0.08, 0.08));
            let up = up.clamp(-1.0, 1.0);
            let out = (1.0 - up * up).sqrt();
            let d = Vec3::new(out * a.cos(), up, out * a.sin()) + lean;
            // (Every third stays in the middle and joins the others.)
            let reach = r.range(BURST_REACH) * if i % 3 == 2 { 0.45 } else { 1.0 };
            // Two lobes burn on after the others.
            let burns = if i == 0 || i == 3 { (1.9, 2.5) } else { (0.75, 1.7) };
            Lobe {
                at: Vec3::Y * if air { 0.0 } else { size * 0.22 },
                vel: d * size * reach * BURST_DRAG,
                size: size * r.range(LOBE_SIZE),
                turn: Quat::from_euler(
                    EulerRot::XYZ,
                    r.range((-3.0, 3.0)),
                    r.range((-1.5, 1.5)),
                    r.range((-3.0, 3.0)),
                ),
                spin: Vec3::new(
                    r.range((-0.25, 0.25)),
                    r.range((-0.35, 0.35)),
                    r.range((-0.25, 0.25)),
                ),
                fire: r.range(burns) * k,
                seed: r.unit(),
            }
        });
        BlastCloud {
            pos,
            site,
            size,
            age: 0.0,
            life: LIFE * k * if air { 0.6 } else { 1.0 },
            lobes,
            height: if air { 0.0 } else { size * 0.45 },
            ring: size * 0.6,
            axis: Vec3::ZERO,
            carry: carry * 0.35,
            seed: r.unit(),
        }
    }

    /// `dt` seconds on; `wind` (m/s) where it stands. Whether it is still there.
    pub fn step(&mut self, dt: f32, wind: Vec3) -> bool {
        // (A long frame in short steps.)
        let n = (dt / 0.04).ceil().clamp(1.0, 50.0);
        for _ in 0..n as usize {
            self.advance(dt / n, wind);
        }
        self.age < self.life
    }

    fn advance(&mut self, dt: f32, wind: Vec3) {
        self.age += dt;
        let t = self.age;
        let air = self.site == Site::Air;
        // Hot air lifts it once the burst is spent.
        let rise = self.size
            * RISE
            * if air { 0.25 } else { 1.0 }
            * smooth(0.1, 0.9, t)
            * (0.1 + 0.9 * (-t / RISE_SECS).exp());
        let turn = TURN * smooth(0.1, 0.8, t) * (-t / TURN_SECS).exp();
        self.height += rise * dt;
        self.ring += self.size * 0.16 * (-t / 3.0).exp() * dt;
        self.carry *= (-1.1 * dt).exp();
        let drift = wind * smooth(0.5, 5.0, t) + self.carry;
        self.axis += drift * dt;
        let brake = (-BURST_DRAG * dt).exp();
        for l in &mut self.lobes {
            l.vel *= brake;
            // Round the ring's core: up inside it, down outside.
            let flat = (l.at - self.axis).with_y(0.0);
            let a = flat.length();
            let out = flat.normalize_or(Vec3::X);
            let (da, db) = (a - self.ring, l.at.y - self.height);
            let near = (-(da * da + db * db) / (2.2 * self.size * self.size)).exp();
            let spin = turn * near;
            // (Through the axis they'd meet: the inflow stops short of it.)
            let inflow = if db < 0.0 { smooth(0.1, 0.5, a / self.size) } else { 1.0 };
            let round = out * db * spin * inflow - Vec3::Y * da * spin;
            l.at += (l.vel + round + Vec3::Y * rise + drift) * dt;
            let axis = Vec3::Y.cross(out);
            let w = axis * turn * SELF_TURN + l.spin * (0.3 + turn);
            l.turn = (Quat::from_scaled_axis(w * dt) * l.turn).normalize();
            if !air {
                l.at.y = l.at.y.max(0.3 * l.size);
            }
        }
    }

    /// A lobe's radius now.
    fn radius(&self, l: &Lobe) -> f32 {
        let burst = 0.22 + 0.78 * (1.0 - (-self.age / LOBE_GROWS).exp());
        l.size * burst * (1.0 + 0.13 * self.age.powf(0.7))
    }

    /// A lobe's heat, 1.3 (white) .. 0 (smoke).
    fn heat(&self, l: &Lobe) -> f32 {
        let t = self.age / l.fire;
        let flash = 0.45 * (1.0 - smooth(0.0, 0.32, self.age));
        ((1.0 - t).max(0.0).powf(0.7) + flash).min(1.4)
    }

    /// How much of it is left, 1 .. 0 as it thins out.
    pub fn fade(&self) -> f32 {
        1.0 - smooth(0.4, 1.0, self.age / self.life)
    }

    /// The fire's light, about 1.4 at the start .. 0 when the last lobe is out.
    pub fn fire(&self) -> f32 {
        self.lobes.iter().map(|l| self.heat(l)).sum::<f32>() / LOBES as f32
    }

    /// The stem's radius, its top over the ground (m) and its density.
    fn stem(&self) -> (f32, f32, f32) {
        if self.site != Site::Land {
            return (0.0, 0.0, 0.0);
        }
        let there = smooth(0.5, 1.8, self.age) * (1.0 - smooth(0.3, 0.75, self.age / self.life));
        (self.size * 0.27, self.height, 0.75 * there)
    }

    /// The spray's radius, its crown's height (m) and its density.
    fn surge(&self) -> (f32, f32, f32) {
        if !self.site.water() {
            return (0.0, 0.0, 0.0);
        }
        // (By the blast, not by its smaller fireball.)
        let size = if self.site == Site::Water { self.size / 0.62 } else { self.size };
        let t = self.age / (size / BOMB).sqrt();
        let reach = size * SURGE_REACH * (1.0 - 0.96 * (-t / SURGE_SECS).exp());
        // Thrown up and falling back.
        let tall = size * 1.9 * (1.0 - (-t / 0.35).exp()) * (1.0 - smooth(0.9, 4.0, t));
        (reach, tall + 0.05 * size, 1.0 - smooth(2.2, 7.0, t))
    }

    /// As the volume the shader marches, `origin` the render world's, with `lobes` lobes at most.
    pub fn volume(&self, origin: DVec3, lobes: usize) -> BlastVolume {
        let at = (self.pos - origin).as_vec3();
        let n = lobes.clamp(1, LOBES);
        // Fewer lobes, larger ones.
        let larger = (LOBES as f32 / n as f32).powf(0.33);
        let fade = self.fade();
        let mut out = [BlastLobe::default(); LOBES];
        for (o, l) in out.iter_mut().zip(&self.lobes).take(n) {
            *o = BlastLobe {
                centre: at + l.at,
                radius: self.radius(l) * larger,
                turn: l.turn,
                heat: self.heat(l),
                seed: l.seed,
            };
        }
        let (stem, stem_top, stem_density) = self.stem();
        let (surge, crown, surge_density) = self.surge();
        BlastVolume {
            lobes: out,
            count: n as u32,
            centre: at + self.axis,
            foot: at,
            size: self.size,
            ground: if self.site == Site::Air { f32::MIN } else { at.y },
            fade,
            seed: self.seed,
            age: self.age,
            stem,
            stem_top: at.y + stem_top,
            stem_density,
            surge,
            crown,
            surge_density,
        }
    }

    /// As sprites: every lobe a few puffs that turn with it.
    pub fn sprites(&self, out: &mut Vec<Sprite>) {
        let fade = self.fade();
        for l in &self.lobes {
            let r = self.radius(l);
            let heat = self.heat(l);
            for (k, d) in [Vec3::ZERO, Vec3::X, Vec3::new(-0.5, 0.8, 0.3)].into_iter().enumerate() {
                let o = l.turn * d;
                // The crust forms on some of them first.
                let hot = heat - [0.12, 0.3, 0.0][k];
                let (rgb, glow) = sprite_colour(hot, 0.5 + 0.5 * o.y);
                let (_, roll, _) = l.turn.to_euler(EulerRot::XZY);
                out.push(Sprite {
                    pos: self.pos + (l.at + o * r * 0.55).as_dvec3(),
                    size: r * if k == 0 { 1.2 } else { 0.85 },
                    rgb,
                    alpha: 0.92 * fade,
                    glow,
                    rot: roll + k as f32 * 2.1,
                    seed: (l.seed + k as f32 * 0.37).fract(),
                });
            }
        }
        let (r, top, density) = self.stem();
        if density > 0.0 {
            for k in 0..4 {
                let y = top * (k as f32 + 0.3) / 4.0;
                out.push(Sprite {
                    pos: self.pos + (self.axis * (y / top.max(1.0)) + Vec3::Y * y).as_dvec3(),
                    size: r * 2.0,
                    rgb: Vec3::new(0.27, 0.22, 0.16),
                    alpha: 0.6 * density,
                    glow: 0.0,
                    rot: k as f32 * 1.7 + self.age * 0.2,
                    seed: (self.seed + k as f32 * 0.23).fract(),
                });
            }
        }
        let (reach, tall, density) = self.surge();
        if density > 0.0 {
            // The disc's rim and middle, then the crown's jets.
            for k in 0..34 {
                let a = k as f32 * 2.399_963 + self.seed * 6.0;
                let jet = k >= 22;
                let d = if jet { 0.17 } else { 0.25 + 0.7 * ((k as f32 * 0.618).fract()).sqrt() };
                let flat = Vec3::new(a.cos(), 0.0, a.sin());
                let y = if jet { tall * 0.55 } else { reach * 0.03 };
                out.push(Sprite {
                    pos: self.pos + (flat * reach * d + Vec3::Y * y).as_dvec3(),
                    size: if jet { tall * 0.42 } else { reach * 0.2 },
                    rgb: Vec3::splat(0.75),
                    alpha: if jet { 0.55 } else { 0.5 } * density,
                    glow: 0.0,
                    rot: a,
                    seed: (self.seed + k as f32 * 0.29).fract(),
                });
            }
        }
    }

    /// How large it looks from `eye`: its radius over its distance (which are marched first).
    pub fn seen(&self, eye: DVec3) -> f32 {
        self.size * (0.3 + 0.7 * self.fade()) / (self.pos.distance(eye) as f32).max(self.size)
    }
}

/// A sprite's colour and glow by its heat; `up`: 0 its underside .. 1 its top.
fn sprite_colour(heat: f32, up: f32) -> (Vec3, f32) {
    let stops = [
        (0.0, Vec3::new(0.045, 0.040, 0.036) * (1.0 + 1.6 * up)),
        (0.22, Vec3::new(0.30, 0.06, 0.012)),
        (0.45, Vec3::new(1.0, 0.27, 0.025)),
        (0.75, Vec3::new(1.05, 0.55, 0.10)),
        (1.0, Vec3::new(1.2, 1.05, 0.70)),
    ];
    let mut rgb = stops[stops.len() - 1].1;
    for w in stops.windows(2) {
        if heat < w[1].0 {
            let t = ((heat - w[0].0) / (w[1].0 - w[0].0)).max(0.0);
            rgb = w[0].1.lerp(w[1].1, t);
            break;
        }
    }
    (rgb, smooth(0.03, 0.3, heat))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloud(site: Site) -> BlastCloud {
        BlastCloud::new(DVec3::new(1000.0, 20.0, -500.0), site, 28.0, Vec3::ZERO, 7)
    }

    #[test]
    fn it_bursts_rises_cools_and_ends() {
        for site in [Site::Land, Site::Water, Site::Ship, Site::Air] {
            let mut c = cloud(site);
            let mean = |c: &BlastCloud| c.lobes.iter().map(|l| l.at.y).sum::<f32>() / LOBES as f32;
            let start = mean(&c);
            assert!(c.fire() >= 1.0);
            while c.age < 6.0 {
                c.step(0.016, Vec3::new(3.0, 0.0, 0.0));
                for l in &c.lobes {
                    assert!(l.at.is_finite() && l.turn.is_normalized() && c.radius(l) > 0.0);
                    assert!(site == Site::Air || l.at.y > 0.0, "{site:?} {}", l.at.y);
                }
            }
            assert!(mean(&c) > start + 0.3 * c.size, "{site:?} rose {}", mean(&c) - start);
            assert_eq!(c.fire(), 0.0, "{site:?}");
            assert_eq!(c.fade(), 1.0 - smooth(0.4, 1.0, c.age / c.life));
            let mut left = 2000;
            while c.step(0.05, Vec3::ZERO) {
                left -= 1;
                assert!(left > 0);
            }
            assert!(c.fade() < 0.01);
        }
    }

    /// The fireball is as large as asked in half a second, its smoke over three times that
    /// across later.
    #[test]
    fn it_grows_to_its_size() {
        let mut c = cloud(Site::Land);
        let wide = |c: &BlastCloud| {
            c.lobes.iter().map(|l| l.at.with_y(0.0).length() + c.radius(l)).fold(0.0, f32::max)
        };
        c.step(0.5, Vec3::ZERO);
        assert!((0.9..1.7).contains(&(wide(&c) / c.size)), "{}", wide(&c) / c.size);
        c.step(4.0, Vec3::ZERO);
        assert!((1.4..2.4).contains(&(wide(&c) / c.size)), "{}", wide(&c) / c.size);
    }

    /// Up inside the ring, down outside, and the lobes turn the same way.
    #[test]
    fn it_rolls_as_a_vortex_ring() {
        let mut c = cloud(Site::Land);
        c.step(1.0, Vec3::ZERO);
        let (ring, height) = (c.ring, c.height);
        c.lobes[0].at = Vec3::new(ring * 0.4, height, 0.0);
        c.lobes[1].at = Vec3::new(ring * 1.6, height, 0.0);
        for l in &mut c.lobes[..2] {
            l.vel = Vec3::ZERO;
            l.spin = Vec3::ZERO;
            l.turn = Quat::IDENTITY;
        }
        c.advance(0.02, Vec3::ZERO);
        assert!(c.lobes[0].at.y - c.lobes[1].at.y > 0.0);
        // What faces outwards goes down.
        assert!((c.lobes[1].turn * Vec3::X).y < 0.0);
    }

    #[test]
    fn the_same_seed_is_the_same_blast() {
        let (mut a, mut b) = (cloud(Site::Land), cloud(Site::Land));
        a.step(1.3, Vec3::X);
        b.step(1.3, Vec3::X);
        for (a, b) in a.lobes.iter().zip(&b.lobes) {
            assert_eq!(a.at, b.at);
        }
    }

    #[test]
    fn only_water_throws_spray_and_only_land_a_stem() {
        for site in [Site::Land, Site::Water, Site::Ship, Site::Air] {
            let mut c = cloud(site);
            c.step(1.5, Vec3::ZERO);
            assert_eq!(c.surge().2 > 0.0, site.water(), "{site:?}");
            assert_eq!(c.stem().2 > 0.0, site == Site::Land, "{site:?}");
        }
    }
}
