//! The shapes of the civilian vehicles, driving (`traffic`) and parked (`variety`): saloons,
//! hatchbacks, estates, vans, lorries and buses with their windows, wheels and lamps, at three
//! levels of detail.

use std::f32::consts::TAU;
use std::sync::LazyLock;

use bevy::prelude::*;

/// The vehicles' paints: whites, silvers, blues, reds, a green, a cream and a brown. None comes
/// near a road's or a car park's grey (0xE9..0xEE), in the shade neither.
pub const CAR_PAINT: [u8; 10] = [0xE0, 0xE0, 0xE2, 0xE4, 0xF9, 0xFB, 0xD8, 0xDA, 0xAA, 0xC3];

/// What a face is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Paint,
    Glass,
    /// Tyres, bumpers and chassis.
    Dark,
    Hub,
    /// A lorry's box.
    Load,
    Head,
    Tail,
}

impl Tone {
    /// Its palette colour by day.
    pub fn colour(self, paint: u8) -> u8 {
        match self {
            Tone::Paint => paint,
            Tone::Glass => 0xEE,
            Tone::Dark => 0x05,
            Tone::Hub => 0xE5,
            Tone::Load => 0xE1,
            Tone::Head => 0xE0,
            Tone::Tail => 0xDB,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Saloon,
    Hatchback,
    Estate,
    Van,
    Lorry,
    Bus,
}

pub const KINDS: [Kind; 6] =
    [Kind::Saloon, Kind::Hatchback, Kind::Estate, Kind::Van, Kind::Lorry, Kind::Bus];

impl Kind {
    /// The kind of a driving vehicle by its seed.
    pub fn of(seed: u64) -> Kind {
        match (seed >> 8) % 20 {
            0 | 1 => Kind::Lorry,
            2 => Kind::Bus,
            3..=5 => Kind::Van,
            6..=9 => Kind::Estate,
            10..=13 => Kind::Hatchback,
            _ => Kind::Saloon,
        }
    }

    pub fn shape(self) -> &'static Shape {
        &SHAPES[self as usize]
    }
}

/// How much of a vehicle is drawn: everything, without the small parts, the body alone.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Detail {
    Far = 0,
    Middle = 1,
    Full = 2,
}

/// A convex face, counter-clockwise from outside: forward (x), up (y), to the right (z), from
/// the ground under the vehicle's middle (m).
pub struct Face {
    pub tone: Tone,
    pub pts: Vec<Vec3>,
    pub normal: Vec3,
}

pub struct Shape {
    /// By `Detail`.
    faces: [Vec<Face>; 3],
    /// Just ahead of its right headlight, just behind its right tail light (the left ones
    /// mirror them).
    pub head: Vec3,
    pub tail: Vec3,
}

impl Shape {
    pub fn faces(&self, detail: Detail) -> &[Face] {
        &self.faces[detail as usize]
    }
}

static SHAPES: LazyLock<[Shape; 6]> = LazyLock::new(|| KINDS.map(build));

/// Faces under construction.
#[derive(Default)]
struct Faces(Vec<Face>);

/// A horizontal section of a body: from and to (forward), its height behind and in front, half
/// its width.
struct Section(f32, f32, f32, f32, f32);

impl Section {
    fn flat(x0: f32, x1: f32, y: f32, w: f32) -> Self {
        Self(x0, x1, y, y, w)
    }

    /// Back left, front left, front right, back right.
    fn corners(&self) -> [Vec3; 4] {
        let &Section(x0, x1, y0, y1, w) = self;
        [Vec3::new(x0, y0, -w), Vec3::new(x1, y1, -w), Vec3::new(x1, y1, w), Vec3::new(x0, y0, w)]
    }
}

impl Faces {
    fn face(&mut self, tone: Tone, mut pts: Vec<Vec3>, out: Vec3) {
        let mut normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        if normal.dot(out) < 0.0 {
            pts.reverse();
            normal = -normal;
        }
        self.0.push(Face { tone, pts, normal });
    }

    /// The body between two sections, open below: its sides, front, back and top.
    fn body(&mut self, low: Section, high: Section, tones: [Tone; 4]) {
        let (a, b) = (low.corners(), high.corners());
        let [sides, front, back, top] = tones;
        let around = [
            (0, sides, Vec3::NEG_Z),
            (1, front, Vec3::X),
            (2, sides, Vec3::Z),
            (3, back, Vec3::NEG_X),
        ];
        for (i, tone, out) in around {
            let j = (i + 1) % 4;
            self.face(tone, vec![a[i], a[j], b[j], b[i]], out);
        }
        self.face(top, b.to_vec(), Vec3::Y);
    }

    /// A panel on both sides of the body, its corners (forward, up, half width there).
    fn sides(&mut self, tone: Tone, pts: &[Vec3]) {
        for s in [-1.0, 1.0] {
            let pts = pts.iter().map(|p| Vec3::new(p.x, p.y, p.z * s)).collect();
            self.face(tone, pts, Vec3::Z * s);
        }
    }

    /// A panel at `x` across the front or the back: from and to in height and across.
    fn end(&mut self, tone: Tone, x: f32, y: [f32; 2], z: [f32; 2]) {
        let pts = [(0, 0), (0, 1), (1, 1), (1, 0)].map(|(i, j)| Vec3::new(x, y[i], z[j]));
        self.face(tone, pts.to_vec(), Vec3::X * x);
    }

    /// A pair of lamps at `x`: their height, from and to across.
    fn lamps(&mut self, tone: Tone, x: f32, y: [f32; 2], z: [f32; 2]) {
        self.end(tone, x, y, z);
        self.end(tone, x, y, [-z[1], -z[0]]);
    }

    /// Wheels at each `x`, their outer sides `w` from the middle; whole ones with `deep`.
    fn wheels(&mut self, xs: &[f32], r: f32, w: f32, deep: bool) {
        let sides = if deep { 10 } else { 6 };
        for &x in xs {
            let rim = |r: f32, k: i32, z: f32| {
                let (sin, cos) = ((k as f32 + 0.5) * TAU / sides as f32).sin_cos();
                Vec3::new(x + r * cos, WHEEL_LIFT + r + r * sin, z)
            };
            let hub = |k: i32, z: f32| {
                let p = rim(r * 0.55, k, z);
                Vec3::new(p.x, p.y + r * 0.45, p.z)
            };
            self.sides(Tone::Dark, &(0..sides).map(|k| rim(r, k, w)).collect::<Vec<_>>());
            if !deep {
                continue;
            }
            self.sides(Tone::Hub, &(0..sides).map(|k| hub(k, w + PROUD)).collect::<Vec<_>>());
            for s in [-1.0, 1.0] {
                for k in 0..sides {
                    let (z0, z1) = (s * (w - 0.22), s * w);
                    let pts =
                        vec![rim(r, k, z0), rim(r, k + 1, z0), rim(r, k + 1, z1), rim(r, k, z1)];
                    let middle = (pts[0] + pts[2]) * 0.5;
                    self.face(Tone::Dark, pts, Vec3::new(middle.x - x, middle.y - r, 0.0));
                }
            }
        }
    }
}

/// Wheels stand this far off the ground, and panels this far off what they are on (m).
const WHEEL_LIFT: f32 = 0.02;
const PROUD: f32 = 0.025;

fn build(kind: Kind) -> Shape {
    let make = |detail: Detail| {
        let mut f = Faces::default();
        match kind {
            Kind::Saloon | Kind::Hatchback | Kind::Estate => car(&mut f, kind, detail),
            Kind::Van => van(&mut f, detail),
            Kind::Lorry => lorry(&mut f, detail),
            Kind::Bus => bus(&mut f, detail),
        }
        f.0
    };
    let (head, tail) = match kind {
        Kind::Saloon => (Vec3::new(2.33, 0.65, 0.64), Vec3::new(-2.33, 0.74, 0.66)),
        Kind::Hatchback => (Vec3::new(2.08, 0.66, 0.62), Vec3::new(-2.08, 0.79, 0.65)),
        Kind::Estate => (Vec3::new(2.38, 0.74, 0.65), Vec3::new(-2.38, 0.86, 0.68)),
        Kind::Van => (Vec3::new(2.73, 0.81, 0.72), Vec3::new(-2.73, 0.96, 0.82)),
        Kind::Lorry => (Vec3::new(4.3, 0.86, 0.85), Vec3::new(-4.3, 0.82, 0.9)),
        Kind::Bus => (Vec3::new(5.6, 0.76, 0.9), Vec3::new(-5.6, 0.96, 0.95)),
    };
    Shape { faces: [Detail::Far, Detail::Middle, Detail::Full].map(make), head, tail }
}

fn car(f: &mut Faces, kind: Kind, detail: Detail) {
    use Tone::*;
    // Half its length, the sill, the bumpers' top, the bonnet's front, the boot; the cabin's
    // foot and roof from and to, the roof's height.
    let (l, sill, belt, nose, tail, foot, roof, top) = match kind {
        Kind::Saloon => (2.25, 0.26, 0.56, 0.78, 0.96, (-1.65, 1.05), (-0.95, 0.2), 1.42),
        Kind::Hatchback => (2.0, 0.26, 0.57, 0.8, 1.0, (-1.93, 0.98), (-1.45, 0.15), 1.48),
        _ => (2.3, 0.34, 0.64, 0.9, 1.08, (-2.22, 1.05), (-2.0, 0.2), 1.68),
    };
    let w = 0.88;
    f.body(
        Section::flat(-l + 0.06, l - 0.08, sill, w - 0.05),
        Section::flat(-l, l, belt, w),
        [Paint; 4],
    );
    f.body(
        Section::flat(-l, l, belt, w),
        Section(-l + 0.07, l - 0.16, tail, nose, w - 0.04),
        [Paint; 4],
    );
    f.body(
        Section::flat(foot.0, foot.1, nose, w - 0.08),
        Section::flat(roof.0, roof.1, top, w - 0.24),
        [Glass, Glass, Glass, Paint],
    );
    if detail == Detail::Far {
        return;
    }
    let wheel = 0.31;
    f.wheels(&[-l * 0.6, l * 0.62], wheel, w + 0.02, detail == Detail::Full);
    f.lamps(Head, l + PROUD, [belt + 0.02, belt + 0.16], [0.46, 0.8]);
    f.lamps(Tail, -l - PROUD, [belt + 0.1, belt + 0.26], [0.5, 0.82]);
    if detail == Detail::Full {
        // The pillars between the doors and at the roof's ends, the bumpers.
        let at =
            |x: f32, k: f32| Vec3::new(x, nose + (top - nose) * k, w - 0.08 - 0.16 * k + PROUD);
        let middle = (roof.0 + roof.1) * 0.5;
        f.sides(
            Paint,
            &[
                at(middle - 0.05, 0.0),
                at(middle + 0.05, 0.0),
                at(middle + 0.05, 1.0),
                at(middle - 0.05, 1.0),
            ],
        );
        f.sides(
            Paint,
            &[at(foot.1 - 0.1, 0.0), at(foot.1, 0.0), at(roof.1, 1.0), at(roof.1 - 0.1, 1.0)],
        );
        f.sides(
            Paint,
            &[at(foot.0, 0.0), at(foot.0 + 0.16, 0.0), at(roof.0 + 0.14, 1.0), at(roof.0, 1.0)],
        );
        for x in [l + PROUD, -l - PROUD] {
            f.end(Dark, x, [belt - 0.16, belt - 0.03], [-0.7, 0.7]);
        }
    }
}

fn van(f: &mut Faces, detail: Detail) {
    use Tone::*;
    let w = 0.96;
    f.body(Section::flat(-2.65, 2.6, 0.36, w), Section(-2.65, 2.65, 1.0, 0.95, w), [Paint; 4]);
    f.body(Section(-2.65, 2.65, 1.0, 0.95, w), Section(-2.65, 1.85, 1.2, 1.2, w), [Paint; 4]);
    f.body(
        Section::flat(-2.65, 1.85, 1.2, w),
        Section::flat(-2.6, 1.05, 2.15, w - 0.1),
        [Paint, Glass, Paint, Paint],
    );
    if detail == Detail::Far {
        return;
    }
    f.wheels(&[-1.65, 1.75], 0.35, w + 0.02, detail == Detail::Full);
    f.lamps(Head, 2.65 + PROUD, [0.72, 0.9], [0.55, 0.9]);
    f.lamps(Tail, -2.65 - PROUD, [0.8, 1.12], [0.74, 0.92]);
    // The doors' windows, the back's.
    let at = |x: f32, y: f32| Vec3::new(x, y, w - 0.1 * (y - 1.2) / 0.95 + PROUD);
    f.sides(Glass, &[at(0.45, 1.27), at(1.68, 1.27), at(1.08, 1.95), at(0.45, 1.95)]);
    f.end(Glass, -2.65 - PROUD, [1.35, 1.9], [-0.7, 0.7]);
}

fn lorry(f: &mut Faces, detail: Detail) {
    use Tone::*;
    let w = 1.12;
    f.body(Section::flat(2.2, 4.2, 0.48, w), Section::flat(2.2, 4.22, 1.5, w), [Paint; 4]);
    f.body(
        Section::flat(2.2, 4.22, 1.5, w),
        Section::flat(2.2, 3.95, 2.65, w - 0.05),
        [Paint, Glass, Paint, Paint],
    );
    f.body(Section::flat(-4.2, 1.95, 1.0, 1.2), Section::flat(-4.2, 1.95, 3.35, 1.2), [Load; 4]);
    f.body(Section::flat(-4.15, 2.2, 0.62, 0.8), Section::flat(-4.15, 2.2, 1.0, 0.8), [Dark; 4]);
    if detail == Detail::Far {
        return;
    }
    f.wheels(&[-2.9, 3.15], 0.48, w + 0.02, detail == Detail::Full);
    f.lamps(Head, 4.22 + PROUD, [0.76, 0.96], [0.68, 1.02]);
    f.lamps(Tail, -4.2 - PROUD, [0.72, 0.92], [0.74, 1.05]);
    let at = |x: f32, y: f32| Vec3::new(x, y, w + PROUD);
    f.sides(Glass, &[at(2.75, 1.6), at(4.02, 1.6), at(3.86, 2.35), at(2.75, 2.35)]);
}

fn bus(f: &mut Faces, detail: Detail) {
    use Tone::*;
    let w = 1.22;
    f.body(Section::flat(-5.5, 5.48, 0.35, w), Section::flat(-5.5, 5.5, 1.35, w), [Paint; 4]);
    f.body(
        Section::flat(-5.5, 5.5, 1.35, w),
        Section::flat(-5.48, 5.42, 2.4, w - 0.03),
        [Glass; 4],
    );
    f.body(
        Section::flat(-5.48, 5.42, 2.4, w - 0.03),
        Section::flat(-5.42, 5.3, 2.95, w - 0.12),
        [Paint; 4],
    );
    if detail == Detail::Far {
        return;
    }
    f.wheels(&[-3.1, 3.2], 0.48, w + 0.02, detail == Detail::Full);
    f.lamps(Head, 5.5 + PROUD, [0.66, 0.86], [0.7, 1.08]);
    f.lamps(Tail, -5.5 - PROUD, [0.8, 1.12], [0.84, 1.08]);
    if detail == Detail::Full {
        // The posts between its windows.
        for i in 0..7 {
            let x = -4.6 + i as f32 * 1.5;
            let at = |x: f32, y: f32| Vec3::new(x, y, w + PROUD);
            f.sides(Paint, &[at(x, 1.35), at(x + 0.12, 1.35), at(x + 0.12, 2.4), at(x, 2.4)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The faces of the vehicles look outwards and stand on the ground, the bodies within a lane.
    #[test]
    fn vehicles_face_outwards_and_fit_the_lane() {
        for kind in KINDS {
            let shape = kind.shape();
            for detail in [Detail::Far, Detail::Middle, Detail::Full] {
                let faces = shape.faces(detail);
                assert!(faces.len() >= 12);
                for face in faces {
                    let [a, b, c] = [face.pts[0], face.pts[1], face.pts[2]];
                    assert!((b - a).cross(c - a).dot(face.normal) > 0.0, "{kind:?}");
                    for p in &face.pts {
                        assert!(p.y > 0.0 && p.y < 3.5 && p.z.abs() < 1.3, "{kind:?} {p}");
                        assert!(p.x < shape.head.x && p.x > shape.tail.x, "{kind:?} {p}");
                    }
                }
            }
            // A closed outline: something faces each way.
            for out in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::Z, Vec3::NEG_Z] {
                assert!(shape.faces(Detail::Far).iter().any(|f| f.normal.dot(out) > 0.7));
            }
        }
    }

    /// A vehicle has two headlights and two tail lights.
    #[test]
    fn every_vehicle_has_four_lamps() {
        for kind in KINDS {
            for detail in [Detail::Middle, Detail::Full] {
                for tone in [Tone::Head, Tone::Tail] {
                    let n = kind.shape().faces(detail).iter().filter(|f| f.tone == tone).count();
                    assert_eq!(n, 2, "{kind:?} {tone:?}");
                }
            }
        }
    }

    /// No paint matches the greys of the roads and car parks, however a face is shaded.
    #[test]
    fn no_paint_looks_like_the_road() {
        for paint in CAR_PAINT {
            for step in 0..=3 {
                let shade = (paint + step).min(paint | 0x0F);
                assert!(!(0xE8..=0xEF).contains(&shade), "{paint:#x} {shade:#x}");
            }
        }
    }
}
