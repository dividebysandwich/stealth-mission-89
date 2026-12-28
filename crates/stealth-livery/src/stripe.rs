//! Straight stripes, laid out as they were seen in the editor: between two planes through the
//! viewer's eye (`Stripe::hull` false), or as wide on the surface everywhere as they are thick,
//! along the line the eye's plane cuts out of the hull.

use glam::Vec3;

use crate::format::Stripe;
use crate::unwrap::{Atlas, Face};

/// The most cells of a depth picture along and across a stripe, and the finest (metres).
const CELLS: (f32, f32) = (2048.0, 256.0);
const FINEST: f32 = 0.01;
/// How far behind the surface seen a point still counts as on it: a face of the finest detail
/// level, and of a coarser one, which lies a little off (metres).
const BEHIND: (f32, f32) = (0.03, 0.35);
/// The least a surface faces the eye to be painted from there (a cosine).
const GRAZING: f32 = 0.05;

/// A stripe made ready to be asked for its paint.
pub struct Band<'a> {
    atlas: &'a Atlas,
    half: f32,
    hull: bool,
    pub mirror: bool,
    eye: Vec3,
    /// Along the stripe, across it, and towards the eye: at right angles. `side` is also across
    /// the plane through the stripe's middle and the eye.
    along: Vec3,
    side: Vec3,
    out: Vec3,
    /// The eye's distance from the stripe's own plane, and its place along the stripe.
    far: f32,
    start: f32,
    /// None: right across the aircraft.
    length: Option<f32>,
    seen: Option<Depth>,
    /// Of the finest detail level and of the coarser ones.
    cuts: Option<[Cut; 2]>,
}

/// What the eye sees within the stripe: the nearest surface's distance in each cell.
struct Depth {
    x: f32,
    y: f32,
    cell: (f32, f32),
    w: usize,
    h: usize,
    near: Vec<f32>,
}

/// The line the stripe's middle plane cuts out of the hull, in pieces, by their place along it.
#[derive(Default)]
struct Cut {
    pieces: Vec<[Vec3; 3]>,
    first: i32,
    size: f32,
    at: Vec<Vec<u32>>,
}

impl<'a> Band<'a> {
    /// None if the stripe has no direction or points at the eye.
    pub fn new(s: &Stripe, atlas: &'a Atlas) -> Option<Self> {
        let [from, to, eye] = [s.from, s.to, s.eye].map(Vec3::from);
        let along = (to - from).try_normalize()?;
        let v = eye - from;
        let start = v.dot(along);
        let off = v - along * start;
        let far = off.length();
        if far < 0.01 {
            return None;
        }
        let out = off / far;
        let mut band = Self {
            atlas,
            half: s.width / 2.0,
            hull: s.hull,
            mirror: s.mirror,
            eye,
            along,
            side: out.cross(along),
            out,
            far,
            start,
            length: (!s.whole).then(|| to.distance(from)),
            seen: None,
            cuts: None,
        };
        // (Right round the hull there is no hidden side.)
        if !s.hull || !s.whole {
            band.seen = band.look();
        }
        if s.hull {
            band.cuts = Some([true, false].map(|fine| band.cut(fine)));
        }
        Some(band)
    }

    /// A point as the eye sees it in the stripe's plane: along it, across it, and its distance
    /// from the eye; None behind the eye.
    fn flat(&self, p: Vec3) -> Option<Vec3> {
        let v = p - self.eye;
        let z = -v.dot(self.out);
        let k = self.far / z;
        (z > 0.02).then(|| Vec3::new(v.dot(self.along) * k + self.start, v.dot(self.side) * k, z))
    }

    /// The depth picture.
    fn look(&self) -> Option<Depth> {
        let high = self.half + 0.02;
        let faces: Vec<[Vec3; 3]> = self
            .atlas
            .faces
            .iter()
            .filter(|f| f.shown && f.weight >= 1.0 && f.area().dot(self.eye - f.p[0]) > 0.0)
            .filter_map(|f| {
                let [a, b, c] = f.p.map(|p| self.flat(p));
                let t = [a?, b?, c?];
                let above = t.iter().all(|p| p.y > high);
                (!above && !t.iter().all(|p| p.y < -high)).then_some(t)
            })
            .collect();
        let xs = || faces.iter().flatten().map(|p| p.x);
        let (mut lo, mut hi) = (xs().reduce(f32::min)?, xs().reduce(f32::max)?);
        if let Some(l) = self.length {
            (lo, hi) = (lo.max(-0.05), hi.min(l + 0.05));
        }
        if hi <= lo {
            return None;
        }
        let cell = (((hi - lo) / CELLS.0).max(FINEST), (2.0 * high / CELLS.1).max(FINEST));
        let (w, h) = (((hi - lo) / cell.0).ceil() as usize, (2.0 * high / cell.1).ceil() as usize);
        let mut near = vec![f32::MAX; w * h];
        for t in &faces {
            // (In cells; one over the distance is what goes evenly over a picture.)
            let p = t.map(|p| ((p.x - lo) / cell.0, (p.y + high) / cell.1, 1.0 / p.z));
            let area =
                (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[1].1 - p[0].1) * (p[2].0 - p[0].0);
            if area.abs() < 1e-9 {
                continue;
            }
            let range = |v: [f32; 3], max: usize| {
                let lo = v.into_iter().fold(f32::MAX, f32::min).max(0.0) as usize;
                let hi = v.into_iter().fold(f32::MIN, f32::max).max(0.0) as usize + 1;
                lo..hi.min(max)
            };
            for y in range(p.map(|p| p.1), h) {
                for x in range(p.map(|p| p.0), w) {
                    let q = (x as f32 + 0.5, y as f32 + 0.5);
                    let part = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                        ((b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0)) / area
                    };
                    let (a, b, c) = (part(p[1], p[2]), part(p[2], p[0]), part(p[0], p[1]));
                    if a < 0.0 || b < 0.0 || c < 0.0 {
                        continue;
                    }
                    let z = 1.0 / (a * p[0].2 + b * p[1].2 + c * p[2].2);
                    let cell = &mut near[y * w + x];
                    *cell = cell.min(z);
                }
            }
        }
        Some(Depth { x: lo, y: -high, cell, w, h, near })
    }

    /// Where the stripe's middle plane cuts the finest detail level's faces, or the others'.
    fn cut(&self, fine: bool) -> Cut {
        let mut pieces = Vec::new();
        let level = |f: &&Face| (f.weight >= 1.0) == fine;
        for f in self.atlas.faces.iter().filter(level) {
            let d = f.p.map(|p| (p - self.eye).dot(self.side));
            let mut ends = (0..3).filter_map(|i| {
                let j = (i + 1) % 3;
                ((d[i] < 0.0) != (d[j] < 0.0))
                    .then(|| f.p[i] + (f.p[j] - f.p[i]) * (d[i] / (d[i] - d[j])))
            });
            if let (Some(a), Some(b)) = (ends.next(), ends.next()) {
                pieces.push([a, b, f.normal()]);
            }
        }
        let size = self.half.max(0.2);
        // (With room for a texel's soft edge.)
        let reach = self.half + 0.1;
        let slot = |v: f32| (v / size).floor() as i32;
        let range = |[a, b, _]: &[Vec3; 3]| {
            let (a, b) = (a.dot(self.along), b.dot(self.along));
            (slot(a.min(b) - reach), slot(a.max(b) + reach))
        };
        let first = pieces.iter().map(|p| range(p).0).min().unwrap_or(0);
        let last = pieces.iter().map(|p| range(p).1).max().unwrap_or(-1);
        let mut at = vec![Vec::new(); (last - first + 1) as usize];
        for (i, p) in pieces.iter().enumerate() {
            let (a, b) = range(p);
            (a..=b).for_each(|k| at[(k - first) as usize].push(i as u32));
        }
        Cut { pieces, first, size, at }
    }

    /// Whether it may paint something within `r` of `c`.
    pub fn reaches(&self, c: Vec3, r: f32) -> bool {
        let v = c - self.eye;
        let wide = if self.hull {
            self.half
        } else {
            // (It widens away from the eye.)
            self.half * (r - v.dot(self.out)).max(0.0) / self.far
        };
        v.dot(self.side).abs() <= wide + r
    }

    /// How much of a texel at `p`, facing `n`, `grain` metres across, is in the stripe.
    pub fn much(&self, p: Vec3, n: Vec3, chart: u32, grain: f32) -> f32 {
        let cover = |d: f32, grain: f32| (0.5 - d / grain.max(1e-6)).clamp(0.0, 1.0);
        let off = (p - self.eye).dot(self.side).abs();
        if self.hull && off > self.half + grain {
            return 0.0;
        }
        let fine = || {
            let c = self.atlas.charts.get(chart as usize);
            c.is_none_or(|c| self.atlas.faces[c.faces[0] as usize].weight >= 1.0)
        };
        let mut much = 1.0;
        if self.length.is_some() || !self.hull {
            let Some(q) = self.flat(p) else { return 0.0 };
            // How fast a direction of the picture goes by along the surface.
            let rate = |a: Vec3| (1.0 - n.dot(a).powi(2)).max(0.01).sqrt();
            if !self.hull {
                much = cover(q.y.abs() - self.half, grain * rate(self.side));
            }
            if let Some(l) = self.length {
                much = much.min(cover((-q.x).max(q.x - l), grain * rate(self.along)));
            }
            if much <= 0.0 || !self.seen(p, n, q, &fine) {
                return 0.0;
            }
        }
        if let Some(cuts) = &self.cuts {
            let d = cuts[!fine() as usize].distance(p, n, self.along);
            much = much.min(cover(d - self.half, grain));
        }
        much
    }

    /// Whether the eye sees `p` (at `q` of the picture).
    fn seen(&self, p: Vec3, n: Vec3, q: Vec3, fine: &impl Fn() -> bool) -> bool {
        let facing = n.dot((self.eye - p).normalize_or_zero());
        if facing < GRAZING {
            return false;
        }
        let Some(d) = &self.seen else { return true };
        // The furthest of the four cells round it: a slanting surface is seen all over.
        let (x, y) = ((q.x - d.x) / d.cell.0 - 0.5, (q.y - d.y) / d.cell.1 - 0.5);
        let cell = |x: f32, y: f32| {
            let inside = x >= 0.0 && y >= 0.0 && (x as usize) < d.w && (y as usize) < d.h;
            if inside { d.near[y as usize * d.w + x as usize] } else { f32::MIN }
        };
        let (x, y) = (x.floor(), y.floor());
        let near =
            [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(i, j)| cell(x + i, y + j));
        let near = near.into_iter().fold(f32::MIN, f32::max);
        // (Off the picture.)
        near == f32::MIN || q.z <= near + if fine() { BEHIND.0 } else { BEHIND.1 }
    }
}

impl Cut {
    /// The distance from `p` to the line, where the surface faces about the same way.
    fn distance(&self, p: Vec3, n: Vec3, along: Vec3) -> f32 {
        let k = (p.dot(along) / self.size).floor() as i32 - self.first;
        let near = usize::try_from(k).ok().and_then(|k| self.at.get(k));
        near.into_iter()
            .flatten()
            .map(|&i| self.pieces[i as usize])
            .filter(|[_, _, m]| m.dot(n) > 0.25)
            .map(|[a, b, _]| {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
                p.distance_squared(a + d * t)
            })
            .fold(f32::MAX, f32::min)
            .sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Colour;
    use crate::unwrap::{tests::block, unwrap};

    /// Seen from the left, 20 m away: a band up the side at the middle.
    fn stripe() -> Stripe {
        Stripe {
            color: Colour([255, 0, 0]),
            width: 0.4,
            from: [-1.0, 0.2, 0.0],
            to: [-1.0, 0.8, 0.0],
            eye: [-20.0, 0.5, 0.0],
            whole: true,
            hull: false,
            mirror: false,
        }
    }

    /// The box, with a small plate a metre in front of its left side.
    fn body(plate: bool) -> Atlas {
        let mut faces = block(Vec3::new(-1.0, 0.0, -4.0), Vec3::new(1.0, 1.0, 4.0));
        if plate {
            faces.extend(block(Vec3::new(-2.1, 0.4, -1.0), Vec3::new(-2.0, 0.6, 1.0)));
        }
        unwrap(faces)
    }

    fn much(b: &Band, p: [f32; 3], n: Vec3) -> f32 {
        b.much(Vec3::from(p), n, u32::MAX, 0.01)
    }

    #[test]
    fn a_projected_stripe_is_on_the_side_seen() {
        let atlas = body(true);
        let b = Band::new(&stripe(), &atlas).unwrap();
        assert_eq!(much(&b, [-1.0, 0.1, 0.15], Vec3::NEG_X), 1.0);
        assert_eq!(much(&b, [-1.0, 0.1, 0.25], Vec3::NEG_X), 0.0);
        // Not on the far side, nor in the plate's shadow; the plate has it.
        assert_eq!(much(&b, [1.0, 0.1, 0.0], Vec3::X), 0.0);
        assert_eq!(much(&b, [-1.0, 0.5, 0.0], Vec3::NEG_X), 0.0);
        assert_eq!(much(&b, [-2.1, 0.5, 0.0], Vec3::NEG_X), 1.0);
        // It ends where it was drawn to.
        let b = Band::new(&Stripe { whole: false, ..stripe() }, &atlas).unwrap();
        assert_eq!(much(&b, [-1.0, 0.3, 0.0], Vec3::NEG_X), 1.0);
        assert_eq!(much(&b, [-1.0, 0.1, 0.0], Vec3::NEG_X), 0.0);
    }

    #[test]
    fn a_stripe_on_the_hull_goes_round_it() {
        let atlas = body(false);
        let b = Band::new(&Stripe { hull: true, ..stripe() }, &atlas).unwrap();
        for (p, n) in [
            ([-1.0, 0.5, 0.15], Vec3::NEG_X),
            ([1.0, 0.5, 0.15], Vec3::X),
            ([0.3, 1.0, 0.15], Vec3::Y),
            ([0.3, 0.0, -0.15], Vec3::NEG_Y),
        ] {
            assert_eq!(much(&b, p, n), 1.0, "{p:?}");
            assert_eq!(much(&b, [p[0], p[1], 0.25], n), 0.0, "{p:?}");
        }
        // Drawn from one place to another it keeps to the side seen.
        let b = Band::new(&Stripe { hull: true, whole: false, ..stripe() }, &atlas).unwrap();
        assert_eq!(much(&b, [-1.0, 0.5, 0.0], Vec3::NEG_X), 1.0);
        assert_eq!(much(&b, [1.0, 0.5, 0.0], Vec3::X), 0.0);
        assert_eq!(much(&b, [-1.0, 0.1, 0.0], Vec3::NEG_X), 0.0);
    }

    /// On a surface seen at a slant the projection stretches the stripe, the hull's does not.
    #[test]
    fn only_a_projected_stripe_stretches() {
        let atlas = body(false);
        let s = Stripe {
            // The top, seen from the left 30 degrees over the wing: a stripe along it.
            from: [0.0, 1.0, -1.0],
            to: [0.0, 1.0, 1.0],
            eye: [-17.32, 11.0, 0.0],
            ..stripe()
        };
        let wide = |hull| {
            let b = Band::new(&Stripe { hull, ..s.clone() }, &atlas).unwrap();
            let on = |x: &i32| much(&b, [*x as f32 / 100.0, 1.0, 0.5], Vec3::Y) > 0.5;
            (-99..100).filter(on).count() as f32 / 100.0
        };
        assert!((wide(true) - 0.4).abs() < 0.03, "{}", wide(true));
        assert!((wide(false) - 0.8).abs() < 0.03, "{}", wide(false));
    }

    #[test]
    fn a_stripe_at_the_eye_is_none() {
        let atlas = body(false);
        assert!(Band::new(&Stripe { eye: [-1.0, 0.5, 0.0], ..stripe() }, &atlas).is_none());
        assert!(Band::new(&Stripe { to: stripe().from, ..stripe() }, &atlas).is_none());
    }
}
