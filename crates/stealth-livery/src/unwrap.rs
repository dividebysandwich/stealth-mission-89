//! An aircraft's faces laid out flat, side by side, on the square of its livery's texture: each
//! gets a place of its own, so a point of the texture is one point of the aircraft.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

/// A triangle of the aircraft (metres, its frame).
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub p: [Vec3; 3],
    /// It takes paint (not glass, a nozzle, an intake).
    pub paint: bool,
    /// Its share of a texel's density: 1, less for a coarser detail level's.
    pub weight: f32,
    /// There in flight (`ramps::in_flight`), not an open bay's door.
    pub shown: bool,
}

impl Face {
    /// Its outward direction, twice its area long.
    pub fn area(&self) -> Vec3 {
        (self.p[1] - self.p[0]).cross(self.p[2] - self.p[0])
    }

    /// Its outward direction (zero for one without area).
    pub fn normal(&self) -> Vec3 {
        self.area().normalize_or_zero()
    }
}

/// The grid the faces are packed on, and the empty cells round each group of them: a texel at
/// the smallest texture used (512).
const GRID: u32 = 1024;
const PAD: u32 = 1;

/// Faces joined to each other and facing about the same way: one piece on the texture.
#[derive(Debug, Clone)]
pub struct Chart {
    /// Into `Atlas::faces`.
    pub faces: Vec<u32>,
    /// Its rectangle (0..1).
    pub min: Vec2,
    pub max: Vec2,
    /// Metres across the whole texture at its density.
    pub metres: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Atlas {
    /// All the faces given, in their order.
    pub faces: Vec<Face>,
    /// Each one's corners on the texture (0..1); None for one without paint.
    pub uv: Vec<Option<[Vec2; 3]>>,
    pub charts: Vec<Chart>,
    /// The chart of each face with paint.
    pub chart_of: Vec<Option<u32>>,
}

fn flat(p: Vec3, axis: usize) -> Vec2 {
    match axis {
        0 => Vec2::new(p.z, p.y),
        1 => Vec2::new(p.x, p.z),
        _ => Vec2::new(p.x, p.y),
    }
}

fn find(parent: &mut [u32], mut i: u32) -> u32 {
    while parent[i as usize] != i {
        parent[i as usize] = parent[parent[i as usize] as usize];
        i = parent[i as usize];
    }
    i
}

/// Lays out the faces with paint.
pub fn unwrap(faces: Vec<Face>) -> Atlas {
    // The side each faces: the axis its normal is nearest to, and which way.
    let side = |f: &Face| {
        let n = f.normal();
        let a = n.abs();
        let axis = if a.y >= a.x && a.y >= a.z {
            1
        } else if a.x >= a.z {
            0
        } else {
            2
        };
        (f.paint && n != Vec3::ZERO).then_some((axis, n[axis] > 0.0))
    };
    let sides: Vec<_> = faces.iter().map(side).collect();
    // Joined where they share an edge.
    let mut parent: Vec<u32> = (0..faces.len() as u32).collect();
    let key = |p: Vec3| (p * 500.0).round().as_ivec3();
    let mut edges: HashMap<_, u32> = HashMap::new();
    for (i, f) in faces.iter().enumerate() {
        let Some(s) = sides[i] else { continue };
        for k in 0..3 {
            let (a, b) = (key(f.p[k]).to_array(), key(f.p[(k + 1) % 3]).to_array());
            let edge = (a.min(b), a.max(b), s, f.weight.to_bits());
            match edges.get(&edge) {
                Some(&j) => {
                    let (a, b) = (find(&mut parent, i as u32), find(&mut parent, j));
                    parent[a as usize] = b;
                }
                None => {
                    edges.insert(edge, i as u32);
                }
            }
        }
    }
    let mut groups: HashMap<u32, Vec<u32>> = HashMap::new();
    for i in (0..faces.len()).filter(|&i| sides[i].is_some()) {
        groups.entry(find(&mut parent, i as u32)).or_default().push(i as u32);
    }
    let mut groups: Vec<Vec<u32>> = groups.into_values().collect();
    groups.sort();
    /// A group before it has its place: its flat corners, lying down (wider than high).
    struct Piece {
        faces: Vec<u32>,
        uv: Vec<[Vec2; 3]>,
        size: Vec2,
        weight: f32,
    }
    let mut pieces: Vec<Piece> = groups
        .into_iter()
        .map(|g| {
            let (axis, _) = sides[g[0] as usize].expect("only faces with a side");
            let mut uv: Vec<[Vec2; 3]> =
                g.iter().map(|&i| faces[i as usize].p.map(|p| flat(p, axis))).collect();
            let all = || uv.iter().flatten().copied();
            let (lo, hi) = (all().reduce(Vec2::min).unwrap(), all().reduce(Vec2::max).unwrap());
            let up = hi.y - lo.y > hi.x - lo.x;
            for p in uv.iter_mut().flatten() {
                *p -= lo;
                if up {
                    *p = p.yx_swap();
                }
            }
            let size = if up { (hi - lo).yx_swap() } else { hi - lo };
            Piece { weight: faces[g[0] as usize].weight, faces: g, uv, size }
        })
        .collect();
    pieces.sort_by(|a, b| {
        (b.size.y * b.weight).total_cmp(&(a.size.y * a.weight)).then(a.faces.cmp(&b.faces))
    });
    // The largest scale (cells a metre) at which rows of them, highest first, fit the grid.
    let place = |scale: f32| -> Option<Vec<[u32; 2]>> {
        let (mut x, mut y, mut row) = (0, 0, 0);
        let mut at = Vec::with_capacity(pieces.len());
        for p in &pieces {
            let cells = (p.size * p.weight * scale).ceil().max(Vec2::ONE);
            let (w, h) = (cells.x as u32 + 2 * PAD, cells.y as u32 + 2 * PAD);
            if x + w > GRID {
                (x, y, row) = (0, y + row, 0);
            }
            if w > GRID || y + h > GRID {
                return None;
            }
            at.push([x + PAD, y + PAD]);
            x += w;
            row = row.max(h);
        }
        Some(at)
    };
    let (mut lo, mut hi) = (0.0, 200.0);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if place(mid).is_some() { lo = mid } else { hi = mid }
    }
    let placed = place(lo).unwrap_or_default();
    let mut atlas = Atlas {
        uv: vec![None; faces.len()],
        chart_of: vec![None; faces.len()],
        faces,
        charts: Vec::new(),
    };
    for (p, at) in pieces.into_iter().zip(placed) {
        let scale = lo * p.weight / GRID as f32;
        let min = Vec2::new(at[0] as f32, at[1] as f32) / GRID as f32;
        for (&i, uv) in p.faces.iter().zip(&p.uv) {
            atlas.uv[i as usize] = Some(uv.map(|q| min + q * scale));
            atlas.chart_of[i as usize] = Some(atlas.charts.len() as u32);
        }
        atlas.charts.push(Chart {
            faces: p.faces,
            min,
            max: min + p.size * scale,
            metres: 1.0 / scale,
        });
    }
    atlas
}

trait Swap {
    fn yx_swap(self) -> Self;
}

impl Swap for Vec2 {
    fn yx_swap(self) -> Self {
        Vec2::new(self.y, self.x)
    }
}

impl Atlas {
    /// The faces of the finest detail level, only those `shown` (by face; empty: all).
    pub fn finest(&self, shown: &[bool]) -> impl Iterator<Item = usize> {
        let all = self.faces.iter().enumerate();
        all.filter(|(i, f)| f.weight >= 1.0 && shown.get(*i).is_none_or(|s| *s)).map(|(i, _)| i)
    }

    /// Where a ray first meets one of `faces`: the point, the face.
    pub fn hit(
        &self,
        from: Vec3,
        dir: Vec3,
        faces: impl Iterator<Item = usize>,
    ) -> Option<(Vec3, usize)> {
        let mut best: Option<(f32, usize)> = None;
        for i in faces {
            let f = &self.faces[i];
            let (e1, e2) = (f.p[1] - f.p[0], f.p[2] - f.p[0]);
            // From its outside only.
            if e1.cross(e2).dot(dir) >= 0.0 {
                continue;
            }
            let h = dir.cross(e2);
            let a = e1.dot(h);
            if a.abs() < 1e-9 {
                continue;
            }
            let s = from - f.p[0];
            let u = s.dot(h) / a;
            let q = s.cross(e1);
            let v = dir.dot(q) / a;
            let t = e2.dot(q) / a;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0 && best.is_none_or(|b| t < b.0) {
                best = Some((t, i));
            }
        }
        best.map(|(t, i)| (from + dir * t, i))
    }

    /// The chart whose surface is nearest to `p` (within half a metre).
    pub fn chart_at(&self, p: Vec3) -> Option<u32> {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.weight >= 1.0)
            .filter_map(|(i, f)| Some((closest(f.p, p).distance(p), self.chart_of[i]?)))
            .filter(|(d, _)| *d < 0.5)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, c)| c)
    }
}

/// The point of a triangle nearest to `p`.
pub fn closest(t: [Vec3; 3], p: Vec3) -> Vec3 {
    let [a, b, c] = t;
    let n = (b - a).cross(c - a);
    let nn = n.length_squared();
    if nn > 1e-12 {
        let q = p - n * (p - a).dot(n) / nn;
        let inside = |a: Vec3, b: Vec3| (b - a).cross(q - a).dot(n) >= 0.0;
        if inside(a, b) && inside(b, c) && inside(c, a) {
            return q;
        }
    }
    [(a, b), (b, c), (c, a)]
        .map(|(a, b)| {
            let d = b - a;
            a + d * ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0)
        })
        .into_iter()
        .min_by(|x, y| x.distance_squared(p).total_cmp(&y.distance_squared(p)))
        .unwrap()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A box's twelve faces, facing out.
    pub fn block(lo: Vec3, hi: Vec3) -> Vec<Face> {
        let mut out = Vec::new();
        for axis in 0..3 {
            for up in [false, true] {
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let mut n = Vec3::ZERO;
                n[axis] = if up { 1.0 } else { -1.0 };
                let at = |a: bool, b: bool| {
                    let mut p = if up { hi } else { lo };
                    p[u] = if a { hi[u] } else { lo[u] };
                    p[v] = if b { hi[v] } else { lo[v] };
                    p
                };
                let q = [at(false, false), at(true, false), at(true, true), at(false, true)];
                for mut p in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                    if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0 {
                        p.swap(1, 2);
                    }
                    out.push(Face { p, paint: true, weight: 1.0, shown: true });
                }
            }
        }
        out
    }

    #[test]
    fn a_box_is_six_charts_apart() {
        let a = unwrap(block(Vec3::new(-1.0, 0.0, -4.0), Vec3::new(1.0, 1.0, 4.0)));
        assert_eq!(a.charts.len(), 6);
        for (i, c) in a.charts.iter().enumerate() {
            assert!(c.min.cmpge(Vec2::ZERO).all() && c.max.cmple(Vec2::ONE).all());
            for d in &a.charts[..i] {
                let apart = c.min.cmpgt(d.max).any() || d.min.cmpgt(c.max).any();
                assert!(apart, "{c:?} over {d:?}");
            }
        }
        // To scale: 8 m long.
        let long = a.charts.iter().map(|c| (c.max.x - c.min.x) * c.metres).fold(0.0, f32::max);
        assert!((long - 8.0).abs() < 0.01);
        let hit = |shown: &[bool]| a.hit(Vec3::new(0.0, 9.0, 1.0), Vec3::NEG_Y, a.finest(shown));
        let (at, face) = hit(&[]).unwrap();
        assert!(at.distance(Vec3::new(0.0, 1.0, 1.0)) < 1e-4);
        assert!(a.faces[face].normal().y > 0.99);
        assert_eq!(a.chart_at(at), a.chart_of[face]);
        // Not a face that isn't shown.
        let shown: Vec<bool> = (0..a.faces.len()).map(|i| i != face).collect();
        assert!(hit(&shown).is_none_or(|h| h.1 != face));
    }
}
