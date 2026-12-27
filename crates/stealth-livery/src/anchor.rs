//! The places on an aircraft its markings go, found from its shape: on each side the widest
//! smooth patch of the wing, the fin, the nose and the fuselage.

use std::collections::BTreeMap;

use glam::Vec3;

use crate::format::Facing;
use crate::unwrap::Face;

/// The anchors' names; one an aircraft has no room for is missing (`Anchors::get`).
pub const NAMES: [&str; 10] = [
    "nose_left",
    "nose_right",
    "fuselage_left",
    "fuselage_right",
    "fin_left",
    "fin_right",
    "wing_top_left",
    "wing_top_right",
    "wing_bottom_left",
    "wing_bottom_right",
];

/// A place: its middle on the surface, the side it faces and the radius of the room round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    pub at: Vec3,
    pub facing: Facing,
    pub radius: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Anchors(BTreeMap<&'static str, Anchor>);

impl Facing {
    /// Seen from outside: to the right, up, and towards the viewer.
    pub fn axes(self) -> (Vec3, Vec3, Vec3) {
        match self {
            Facing::Left => (Vec3::Z, Vec3::Y, Vec3::NEG_X),
            Facing::Right => (Vec3::NEG_Z, Vec3::Y, Vec3::X),
            Facing::Up => (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            Facing::Down => (Vec3::NEG_X, Vec3::NEG_Z, Vec3::NEG_Y),
            Facing::Front => (Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z),
            Facing::Back => (Vec3::X, Vec3::Y, Vec3::Z),
        }
    }

    /// The side a surface of this direction faces.
    pub fn of(n: Vec3) -> Self {
        let a = n.abs();
        if a.y >= a.x && a.y >= a.z {
            if n.y > 0.0 { Facing::Up } else { Facing::Down }
        } else if a.x >= a.z {
            if n.x > 0.0 { Facing::Right } else { Facing::Left }
        } else if n.z > 0.0 {
            Facing::Back
        } else {
            Facing::Front
        }
    }

    pub fn mirrored(self) -> Self {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
            f => f,
        }
    }
}

/// Cells across the longest side of the pictures the places are looked for in, and the finest.
const CELLS: f32 = 360.0;
const FINEST: f32 = 0.05;
/// No smaller room than this is a place, and more than this makes one no better (metres).
const LEAST: f32 = 0.12;
const ENOUGH: f32 = 1.3;

/// The aircraft seen from one side: for each cell the nearest surface's depth, where it takes
/// paint and faces the viewer, and how far it is smooth all round.
struct Side {
    facing: Facing,
    lo: (f32, f32),
    w: usize,
    cell: f32,
    depth: Vec<f32>,
    room: Vec<f32>,
}

fn look(faces: &[Face], facing: Facing, lo: Vec3, hi: Vec3) -> Side {
    let (r, u, n) = facing.axes();
    let range = |a: Vec3| {
        let (p, q) = (lo.dot(a), hi.dot(a));
        (p.min(q), p.max(q))
    };
    let ((x0, x1), (y0, y1)) = (range(r), range(u));
    let cell = ((x1 - x0).max(y1 - y0) / CELLS).max(FINEST);
    let (w, h) = (((x1 - x0) / cell) as usize + 3, ((y1 - y0) / cell) as usize + 3);
    let origin = (x0 - cell, y0 - cell);
    let mut depth = vec![f32::MIN; w * h];
    let mut good = vec![false; w * h];
    for f in faces.iter().filter(|f| f.weight >= 1.0) {
        let normal = f.normal();
        let front = normal.dot(n);
        if front <= 0.02 {
            continue;
        }
        let p = f.p.map(|p| ((p.dot(r) - origin.0) / cell, (p.dot(u) - origin.1) / cell));
        let bound = |v: [f32; 3], max: usize| {
            let lo = v.into_iter().fold(f32::MAX, f32::min).max(0.0) as usize;
            let hi = v.into_iter().fold(f32::MIN, f32::max).max(0.0) as usize + 1;
            lo..=hi.min(max - 1)
        };
        for y in bound(p.map(|p| p.1), h) {
            for x in bound(p.map(|p| p.0), w) {
                let q = (x as f32 + 0.5, y as f32 + 0.5);
                let side = |a: (f32, f32), b: (f32, f32)| {
                    (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0)
                };
                let s = [side(p[0], p[1]), side(p[1], p[2]), side(p[2], p[0])];
                if s.iter().any(|&s| s < -1e-4) {
                    continue;
                }
                // The plane's depth there.
                let at = r * (origin.0 + q.0 * cell) + u * (origin.1 + q.1 * cell);
                let d = (f.p[0] - at).dot(normal) / front;
                let i = y * w + x;
                if d > depth[i] {
                    depth[i] = d;
                    good[i] = f.paint && front > 0.6;
                }
            }
        }
    }
    // How far each cell is from the next edge, step or unpainted face: two passes.
    let step = cell * 1.8 + 0.03;
    let smooth = |i: usize, j: usize| good[i] && good[j] && (depth[i] - depth[j]).abs() < step;
    let mut room = vec![0f32; w * h];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            let edge = [i - 1, i + 1, i - w, i + w].iter().any(|&j| !smooth(i, j));
            room[i] = if edge { 0.0 } else { f32::MAX };
        }
    }
    let far = 2f32.sqrt();
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            let near = (room[i - 1].min(room[i - w]) + 1.0)
                .min(room[i - w - 1].min(room[i - w + 1]) + far);
            room[i] = room[i].min(near);
        }
    }
    for y in (1..h - 1).rev() {
        for x in (1..w - 1).rev() {
            let i = y * w + x;
            let near = (room[i + 1].min(room[i + w]) + 1.0)
                .min(room[i + w - 1].min(room[i + w + 1]) + far);
            room[i] = room[i].min(near);
        }
    }
    room.iter_mut().for_each(|r| *r *= cell);
    Side { facing, lo: origin, w, cell, depth, room }
}

impl Side {
    /// The place with the most room where `wanted` gives how well it suits (0 not at all).
    fn best(&self, wanted: impl Fn(Vec3) -> f32) -> Option<Anchor> {
        let (r, u, n) = self.facing.axes();
        let mut best: Option<(f32, Anchor)> = None;
        for (i, &room) in self.room.iter().enumerate().filter(|(_, r)| **r >= LEAST) {
            let (x, y) = ((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5);
            let at = r * (self.lo.0 + x * self.cell)
                + u * (self.lo.1 + y * self.cell)
                + n * self.depth[i];
            let score = room.min(ENOUGH) * wanted(at);
            if score > 0.0 && best.is_none_or(|b| score > b.0) {
                best = Some((score, Anchor { at, facing: self.facing, radius: room }));
            }
        }
        best.map(|b| b.1)
    }
}

impl Anchors {
    pub fn of(faces: &[Face]) -> Self {
        let points = || faces.iter().filter(|f| f.weight >= 1.0).flat_map(|f| f.p);
        let (Some(lo), Some(hi)) = (points().reduce(Vec3::min), points().reduce(Vec3::max)) else {
            return Self::default();
        };
        let size = (hi - lo).max(Vec3::splat(0.01));
        // Along it from the nose, and up it (0..1); out along the wing (0..1).
        let along = |p: Vec3| (p.z - lo.z) / size.z;
        let up = |p: Vec3| (p.y - lo.y) / size.y;
        let out = |p: Vec3| p.x.abs() / (size.x / 2.0);
        // 1 at `mid`, falling to 0.6 at the range's ends, 0 outside.
        let near = |v: f32, a: f32, mid: f32, b: f32| {
            if v < a || v > b {
                0.0
            } else {
                let half = if v < mid { mid - a } else { b - mid };
                1.0 - 0.4 * ((v - mid).abs() / half.max(1e-3))
            }
        };
        let mut found = BTreeMap::new();
        let mut put = |name: &'static str, a: Option<Anchor>| {
            if let Some(a) = a {
                found.insert(name, a);
            }
        };
        for (facing, nose, fuselage, fin) in [
            (Facing::Left, "nose_left", "fuselage_left", "fin_left"),
            (Facing::Right, "nose_right", "fuselage_right", "fin_right"),
        ] {
            let side = look(faces, facing, lo, hi);
            put(nose, side.best(|p| near(along(p), 0.06, 0.2, 0.34)));
            let tail = side.best(|p| near(along(p), 0.62, 0.9, 1.0) * near(up(p), 0.6, 0.78, 1.0));
            put(fin, tail);
            // On the body, not the far wing's tank, nor low on a fin standing beside the body
            // (level with the fin's own place; a Flanker's reach far down).
            let on_fin = |p: Vec3| {
                tail.is_some_and(|t| (p.x - t.at.x).abs() < 0.4 && (p.z - t.at.z).abs() < 4.0)
            };
            put(
                fuselage,
                side.best(|p| {
                    if on_fin(p) {
                        return 0.0;
                    }
                    near(along(p), 0.4, 0.58, 0.72) * near(up(p), 0.05, 0.36, 0.52)
                }),
            );
        }
        for (facing, left, right) in [
            (Facing::Up, "wing_top_left", "wing_top_right"),
            (Facing::Down, "wing_bottom_left", "wing_bottom_right"),
        ] {
            let side = look(faces, facing, lo, hi);
            for (name, sign) in [(left, -1.0), (right, 1.0)] {
                put(
                    name,
                    side.best(|p| {
                        if p.x * sign <= 0.0 {
                            return 0.0;
                        }
                        near(out(p), 0.42, 0.68, 0.96) * near(along(p), 0.2, 0.55, 1.0)
                    }),
                );
            }
        }
        Self(found)
    }

    pub fn get(&self, name: &str) -> Option<Anchor> {
        self.0.get(name).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static str, Anchor)> + '_ {
        self.0.iter().map(|(n, a)| (*n, *a))
    }
}

/// The name of the place opposite (`wing_top_left`: `wing_top_right`).
pub fn opposite(name: &str) -> String {
    if let Some(n) = name.strip_suffix("_left") {
        format!("{n}_right")
    } else if let Some(n) = name.strip_suffix("_right") {
        format!("{n}_left")
    } else {
        name.into()
    }
}
