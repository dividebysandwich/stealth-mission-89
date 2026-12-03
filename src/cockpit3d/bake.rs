//! Night lighting baked into the cockpit's merged meshes (`model::Spawner::merge_still`): per
//! vertex, how much light the flood lamps throw on it (the point lights' stand-in without the
//! local lights option) and how much the backlit instruments next to it spill on it. Stored in
//! `Mesh::ATTRIBUTE_UV_1` (x lamps, y spill); the shaders (cockpit.wgsl, gl/lit.glsl `bake`)
//! scale the night flood light's colour by it.

use bevy::prelude::*;

/// A flood lamp (`lamp` in the model): where it is and how far it reaches (cockpit root frame).
#[derive(Debug, Clone, Copy)]
pub struct Lamp {
    pub at: Vec3,
    pub range: f32,
}

/// A backlit instrument's face: its centre, the way it faces and its radius (cockpit root
/// frame).
#[derive(Debug, Clone, Copy)]
pub struct Spill {
    pub centre: Vec3,
    pub normal: Vec3,
    pub radius: f32,
}

/// Where the lamps' light is about 1 (a share of their range; the 1/u² falloff's u).
const LAMP_NEAR: f32 = 0.5;
/// Keeps the falloff finite right at a lamp.
const LAMP_SOFT: f32 = 0.02;
/// The most of the lamps' light a vertex gets (right by a lamp), against the cockpit's mean
/// (`lamp_sum`).
pub const LAMP_MAX: f32 = 3.0;
/// How far out from a face's centre the spill reaches, in face radii.
const SPILL_REACH: f32 = 1.8;
/// How far behind its face a surface still gets its spill (in face radii: the bezel's sides).
const SPILL_BEHIND: f32 = 1.0;
/// The most spill a vertex gets (between instruments).
const SPILL_MAX: f32 = 1.5;

impl Lamp {
    /// Its light at `p` on a surface facing `n` (Vec3::ZERO: any way): falls off with the
    /// square of the distance, to nothing at its range; half a light's worth wraps round.
    fn light(&self, p: Vec3, n: Vec3) -> f32 {
        let d = self.at - p;
        let u = d.length() / self.range.max(1e-3);
        if u >= 1.0 {
            return 0.0;
        }
        let window = (1.0 - u * u * u * u).powi(2);
        let facing =
            if n == Vec3::ZERO { 1.0 } else { (n.dot(d.normalize_or_zero()) * 0.5 + 0.5).powi(2) };
        facing * window * (LAMP_NEAR * LAMP_NEAR) / (u * u + LAMP_SOFT)
    }
}

impl Spill {
    /// Its glow at `p` on a surface facing `n`: brightest round the face's rim, gone at
    /// `SPILL_REACH` radii; only in front of its panel, on surfaces facing its way.
    fn light(&self, p: Vec3, n: Vec3) -> f32 {
        let d = p - self.centre;
        if d.dot(self.normal) < -SPILL_BEHIND * self.radius {
            return 0.0;
        }
        let r = d.length() / (SPILL_REACH * self.radius);
        if r >= 1.0 {
            return 0.0;
        }
        let facing = if n == Vec3::ZERO { 1.0 } else { n.dot(self.normal).clamp(0.0, 1.0) };
        (1.0 - r).powi(2) * (0.3 + 0.7 * facing)
    }

    /// A face from its mesh's positions and normals, moved by `at`: None if it has none.
    pub fn of(
        positions: &[[f32; 3]],
        normals: Option<&[[f32; 3]]>,
        at: &Transform,
    ) -> Option<Self> {
        if positions.is_empty() {
            return None;
        }
        let affine = at.compute_affine();
        let points: Vec<Vec3> =
            positions.iter().map(|&p| affine.transform_point3(p.into())).collect();
        let (lo, hi) =
            points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let centre = (lo + hi) / 2.0;
        let normal = match normals {
            Some(n) => {
                let m = affine.matrix3.inverse().transpose();
                n.iter().map(|&v| m * Vec3::from(v)).sum::<Vec3>().normalize_or_zero()
            }
            None if points.len() >= 3 => {
                (points[1] - points[0]).cross(points[2] - points[0]).normalize_or_zero()
            }
            None => Vec3::ZERO,
        };
        // A square face's corner is radius x sqrt(2) out.
        let radius = points.iter().map(|p| p.distance(centre)).fold(0.0, f32::max)
            / std::f32::consts::SQRT_2;
        (normal != Vec3::ZERO && radius > 0.0).then_some(Self { centre, normal, radius })
    }
}

/// The longest triangle edge that shows the lamps' light smoothly (model units: metres in a
/// life-size cockpit).
pub const LAMP_EDGE: f32 = 0.15;
/// The longest edge within an instrument's spill, in its radii: shows the glow round it.
const SPILL_EDGE: f32 = 0.6;
/// The most pieces a triangle edge is cut into.
/// Defaults to 1 so no subdivision
pub const MAX_CUTS: usize = 1;

/// The longest edge a triangle (a, b, c) may keep for its baked light to show: shorter within
/// an instrument's spill.
pub fn edge_for(spills: &[Spill], a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
    spills
        .iter()
        .filter(|s| s.centre.clamp(lo, hi).distance(s.centre) < SPILL_REACH * s.radius)
        .map(|s| SPILL_EDGE * s.radius)
        .fold(LAMP_EDGE, f32::min)
}

/// The baked light of every vertex: x the lamps', y the instruments' spill.
pub fn bake(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    lamps: &[Lamp],
    spills: &[Spill],
) -> Vec<[f32; 2]> {
    positions
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let p = Vec3::from(p);
            let n = normals.get(i).map_or(Vec3::ZERO, |&n| Vec3::from(n));
            let lamp: f32 = lamps.iter().map(|l| l.light(p, n)).sum();
            let spill: f32 = spills.iter().map(|s| s.light(p, n)).sum();
            [lamp, spill.min(SPILL_MAX)]
        })
        .collect()
}

/// The lamps' baked light summed over a mesh's triangles by their area, and their area: the
/// cockpit's mean light, to scale it by.
pub fn lamp_sum(positions: &[[f32; 3]], indices: &[u32], baked: &[[f32; 2]]) -> (f32, f32) {
    indices.chunks_exact(3).fold((0.0, 0.0), |(lit, area), t| {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(positions[i as usize]));
        let s = (b - a).cross(c - a).length() / 2.0;
        let mean = t.iter().map(|&i| baked[i as usize][0]).sum::<f32>() / 3.0;
        (lit + s * mean, area + s)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Lamp = Lamp { at: Vec3::new(0.0, 0.0, 1.0), range: 1.6 };

    /// A surface facing a lamp gets more of its light than one facing away; none beyond its
    /// range; more nearer.
    #[test]
    fn lamp_light() {
        let lit = bake(&[[0.0; 3], [0.0; 3]], &[[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]], &[LAMP], &[]);
        assert!(lit[0][0] > 0.3, "{lit:?}");
        assert!(lit[0][0] > 4.0 * lit[1][0], "{lit:?}");
        let far = bake(&[[0.0, 0.0, -1.0]], &[[0.0, 0.0, 1.0]], &[LAMP], &[]);
        assert_eq!(far[0][0], 0.0);
        let near = bake(&[[0.0, 0.0, 0.5]], &[[0.0, 0.0, 1.0]], &[LAMP], &[]);
        assert!(near[0][0] > lit[0][0]);
    }

    /// An instrument's glow lights the panel round it, not the panel further off or behind it.
    #[test]
    fn instrument_spill() {
        let quad = [[-0.05, -0.05, 0.0], [0.05, -0.05, 0.0], [0.05, 0.05, 0.0], [-0.05, 0.05, 0.0]];
        let s = Spill::of(&quad, None, &Transform::IDENTITY).unwrap();
        assert!((s.radius - 0.05).abs() < 1e-4 && s.normal.z.abs() > 0.99, "{s:?}");
        let s = Spill { normal: Vec3::Z, ..s };
        let n = [[0.0, 0.0, 1.0]; 3];
        let lit = bake(&[[0.06, 0.0, 0.0], [0.2, 0.0, 0.0], [0.0, 0.0, -0.06]], &n, &[], &[s]);
        assert!(lit[0][1] > 0.1, "{lit:?}");
        assert_eq!(lit[1][1], 0.0);
        assert_eq!(lit[2][1], 0.0);
        assert!(lit.iter().all(|v| v[0] == 0.0));
    }
}
