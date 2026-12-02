//! The cockpit's sky occlusion (`Effects::cockpit_occlusion`), baked when the cockpit is
//! spawned: per vertex of the merged still parts (`model::Spawner::merge_still`), how much of
//! the sky round it the cockpit's own parts leave open. The footwells, the space under the glare
//! shield and the consoles' sides see little of it and get less of the ambient light.
//! Stored as the vertex colour's alpha (cockpit.wgsl `sky_visibility`).

use bevy::prelude::*;

/// Rays cast from each vertex (cosine weighted over its hemisphere).
const RAYS: usize = 24;
/// How far a ray looks for a part in its way (model units: metres in a life-size cockpit).
const REACH: f32 = 3.0;
/// The ray's start off its surface (model units).
const LIFT: f32 = 0.004;
/// The visibility against the cockpit's mean (area weighted) is kept within these: no surface
/// goes black, the open ones not much brighter than the even light was.
pub const VISIBLE_MIN: f32 = 0.2;
pub const VISIBLE_MAX: f32 = 1.3;
/// Triangles in a leaf of the bounding volume tree.
const LEAF: usize = 4;

/// A bounding volume tree of triangles, for rays that only ask whether something is in their
/// way.
pub struct Bvh {
    nodes: Vec<Node>,
    tris: Vec<[Vec3; 3]>,
}

struct Node {
    lo: Vec3,
    hi: Vec3,
    /// A leaf: its triangles `start..start + count`; otherwise (count 0) its children `start`
    /// and `start + 1`.
    start: u32,
    count: u32,
}

impl Bvh {
    pub fn new(mut tris: Vec<[Vec3; 3]>) -> Self {
        let mut nodes = Vec::with_capacity(2 * tris.len() / LEAF + 1);
        nodes.push(Node { lo: Vec3::ZERO, hi: Vec3::ZERO, start: 0, count: 0 });
        if !tris.is_empty() {
            let n = tris.len();
            build(&mut nodes, &mut tris, 0, 0, n);
        }
        Self { nodes, tris }
    }

    /// Whether a triangle lies on the ray from `o` along unit `d` within `reach`.
    pub fn hit(&self, o: Vec3, d: Vec3, reach: f32) -> bool {
        if self.tris.is_empty() {
            return false;
        }
        let inv = d.recip();
        let mut stack = [0u32; 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let node = &self.nodes[stack[top] as usize];
            if !slab(node.lo, node.hi, o, inv, reach) {
                continue;
            }
            if node.count > 0 {
                let tris = &self.tris[node.start as usize..(node.start + node.count) as usize];
                if tris.iter().any(|t| triangle(t, o, d, reach)) {
                    return true;
                }
            } else if top + 2 <= stack.len() {
                stack[top] = node.start;
                stack[top + 1] = node.start + 1;
                top += 2;
            }
        }
        false
    }
}

/// Builds node `at` over `tris[start..end]`, split at the median of the longest axis of their
/// centres.
fn build(nodes: &mut Vec<Node>, tris: &mut [[Vec3; 3]], at: usize, start: usize, end: usize) {
    let (lo, hi) = tris[start..end]
        .iter()
        .flatten()
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    nodes[at].lo = lo;
    nodes[at].hi = hi;
    if end - start <= LEAF {
        nodes[at].start = start as u32;
        nodes[at].count = (end - start) as u32;
        return;
    }
    let centre = |t: &[Vec3; 3]| t[0] + t[1] + t[2];
    let (clo, chi) = tris[start..end]
        .iter()
        .map(centre)
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), c| (lo.min(c), hi.max(c)));
    let extent = chi - clo;
    let axis = if extent.x >= extent.y && extent.x >= extent.z {
        0
    } else if extent.y >= extent.z {
        1
    } else {
        2
    };
    let mid = (start + end) / 2;
    tris[start..end]
        .select_nth_unstable_by(mid - start, |a, b| centre(a)[axis].total_cmp(&centre(b)[axis]));
    let left = nodes.len();
    nodes.push(Node { lo: Vec3::ZERO, hi: Vec3::ZERO, start: 0, count: 0 });
    nodes.push(Node { lo: Vec3::ZERO, hi: Vec3::ZERO, start: 0, count: 0 });
    nodes[at].start = left as u32;
    nodes[at].count = 0;
    build(nodes, tris, left, start, mid);
    build(nodes, tris, left + 1, mid, end);
}

/// Whether the ray meets the box within `reach`.
fn slab(lo: Vec3, hi: Vec3, o: Vec3, inv: Vec3, reach: f32) -> bool {
    let a = (lo - o) * inv;
    let b = (hi - o) * inv;
    let near = a.min(b).max_element().max(0.0);
    let far = a.max(b).min_element().min(reach);
    near <= far
}

/// Möller–Trumbore: whether the ray meets the triangle (either side) within `reach`.
fn triangle(t: &[Vec3; 3], o: Vec3, d: Vec3, reach: f32) -> bool {
    let e1 = t[1] - t[0];
    let e2 = t[2] - t[0];
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return false;
    }
    let inv = 1.0 / det;
    let s = o - t[0];
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let dist = e2.dot(q) * inv;
    dist > 0.0 && dist < reach
}

/// `RAYS` directions over the hemisphere round +Z, cosine weighted (a Fibonacci spiral).
fn directions() -> [Vec3; RAYS] {
    let golden = std::f32::consts::PI * (3.0 - 5.0f32.sqrt());
    std::array::from_fn(|i| {
        let r = ((i as f32 + 0.5) / RAYS as f32).sqrt();
        let a = i as f32 * golden;
        Vec3::new(r * a.cos(), r * a.sin(), (1.0 - r * r).max(0.0).sqrt())
    })
}

/// The share of the sky seen from a vertex at `p` facing `n` past the cockpit's parts (1 where
/// it has no normal).
fn vertex(bvh: &Bvh, dirs: &[Vec3; RAYS], p: [f32; 3], n: Option<[f32; 3]>) -> f32 {
    let Some(n) = n.map(Vec3::from).filter(|n| *n != Vec3::ZERO) else { return 1.0 };
    let (tx, ty) = n.any_orthonormal_pair();
    let o = Vec3::from(p) + n * LIFT;
    let open = dirs.iter().filter(|d| !bvh.hit(o, tx * d.x + ty * d.y + n * d.z, REACH));
    open.count() as f32 / RAYS as f32
}

/// The share of the sky each vertex sees past the cockpit's parts (1 where it has no normal).
pub fn sky_visibility(bvh: &Bvh, positions: &[[f32; 3]], normals: &[[f32; 3]]) -> Vec<f32> {
    let dirs = directions();
    let one = |i: usize| vertex(bvh, &dirs, positions[i], normals.get(i).copied());
    let mut out = vec![1.0; positions.len()];
    #[cfg(not(target_arch = "wasm32"))]
    {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(16);
        let chunk = positions.len().div_ceil(threads).max(256);
        std::thread::scope(|s| {
            for (k, part) in out.chunks_mut(chunk).enumerate() {
                let one = &one;
                s.spawn(move || {
                    for (j, v) in part.iter_mut().enumerate() {
                        *v = one(k * chunk + j);
                    }
                });
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    for (i, v) in out.iter_mut().enumerate() {
        *v = one(i);
    }
    out
}

/// A merged mesh of the cockpit's still parts.
pub struct Group {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    /// It is opaque: it gets the occlusion (the others only shade).
    pub opaque: bool,
}

/// The visibility of each group's vertices against the cockpit's mean (None: not opaque).
pub type Visible = Vec<Option<Vec<f32>>>;

/// The sky occlusion of a cockpit's merged parts, all at once (`run`) or a few milliseconds a
/// frame (`step`: in the browser, where it runs on the page's one thread and takes about a
/// second). Results are kept (`cached`): the same cockpit again costs nothing.
#[derive(Default)]
pub struct Job {
    groups: Vec<Group>,
    key: u64,
    /// Made at the first step.
    bvh: Option<Bvh>,
    out: Vec<Option<Vec<f32>>>,
    /// The group and vertex next.
    at: (usize, usize),
}

/// Cockpits' occlusion kept, by `Job::key`.
static KEPT: std::sync::Mutex<Vec<(u64, Visible)>> = std::sync::Mutex::new(Vec::new());
/// Kept at most (a cockpit's is some 100 kB).
const KEPT_MAX: usize = 24;

impl Job {
    pub fn new(groups: Vec<Group>) -> Self {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        for g in &groups {
            g.opaque.hash(&mut h);
            g.indices.hash(&mut h);
            for p in g.positions.iter().chain(&g.normals) {
                p.map(f32::to_bits).hash(&mut h);
            }
        }
        let out = groups.iter().map(|g| g.opaque.then(|| vec![1.0; g.positions.len()])).collect();
        Self { key: h.finish(), groups, bvh: None, out, at: (0, 0) }
    }

    /// This cockpit's occlusion, if it was made before.
    pub fn cached(&self) -> Option<Visible> {
        let kept = KEPT.lock().ok()?;
        kept.iter().find(|(k, _)| *k == self.key).map(|(_, v)| v.clone())
    }

    /// Every vertex lit by the sky alike (where the occlusion is still being made).
    pub fn even(&self) -> Visible {
        self.out.clone()
    }

    fn bvh(&mut self) -> &Bvh {
        self.bvh.get_or_insert_with(|| {
            let tris = self.groups.iter().flat_map(|g| {
                let tris = g.indices.as_chunks::<3>().0.iter();
                tris.map(|t| t.map(|i| Vec3::from(g.positions[i as usize])))
            });
            Bvh::new(tris.collect())
        })
    }

    /// The whole occlusion now.
    pub fn run(mut self) -> Visible {
        self.bvh();
        let bvh = self.bvh.as_ref().expect("made");
        for (g, out) in self.groups.iter().zip(&mut self.out) {
            if let Some(out) = out {
                *out = sky_visibility(bvh, &g.positions, &g.normals);
            }
        }
        self.finish()
    }

    /// Works on it for about `budget`: the occlusion once it is done.
    pub fn step(&mut self, budget: std::time::Duration) -> Option<Visible> {
        let start = web_time::Instant::now();
        let dirs = directions();
        self.bvh();
        let bvh = self.bvh.as_ref().expect("made");
        while let Some(g) = self.groups.get(self.at.0) {
            let Some(out) = self.out[self.at.0].as_mut() else {
                self.at = (self.at.0 + 1, 0);
                continue;
            };
            let end = (self.at.1 + 64).min(g.positions.len());
            for i in self.at.1..end {
                out[i] = vertex(bvh, &dirs, g.positions[i], g.normals.get(i).copied());
            }
            self.at.1 = end;
            if end == g.positions.len() {
                self.at = (self.at.0 + 1, 0);
            }
            if start.elapsed() >= budget {
                break;
            }
        }
        (self.at.0 >= self.groups.len()).then(|| std::mem::take(self).finish())
    }

    /// The visibility against the cockpit's mean (area weighted, on the opaque parts), kept.
    fn finish(self) -> Visible {
        let (sum, area) = self.groups.iter().zip(&self.out).fold((0.0, 0.0), |acc, (g, v)| {
            let Some(v) = v else { return acc };
            let (s, a) = visible_sum(&g.positions, &g.indices, v);
            (acc.0 + s, acc.1 + a)
        });
        let mean = if area > 0.0 { sum / area } else { 1.0 };
        debug!("cockpit: sky occlusion mean {mean:.2}");
        let visible: Visible = self
            .out
            .into_iter()
            .map(|v| {
                let scale = |x: f32| (x / mean.max(0.05)).clamp(VISIBLE_MIN, VISIBLE_MAX);
                v.map(|v| v.into_iter().map(scale).collect())
            })
            .collect();
        if let Ok(mut kept) = KEPT.lock() {
            kept.retain(|(k, _)| *k != self.key);
            if kept.len() >= KEPT_MAX {
                kept.remove(0);
            }
            kept.push((self.key, visible.clone()));
        }
        visible
    }
}

/// A scene cockpit's occlusion being made a little each frame (`advance`): its merged meshes
/// show the sky evenly until then.
#[derive(Component)]
pub struct Pending {
    pub job: Job,
    /// The groups' meshes.
    pub meshes: Vec<Handle<Mesh>>,
}

/// Time a frame spends on pending occlusion.
const STEP_BUDGET: std::time::Duration = std::time::Duration::from_millis(6);

/// Works on the pending occlusion; done, it goes into the meshes' vertex colours' alpha.
pub fn advance(
    mut commands: Commands,
    mut pending: Query<(Entity, &mut Pending)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some((e, mut p)) = pending.iter_mut().next() else { return };
    let Some(visible) = p.job.step(STEP_BUDGET) else { return };
    for (v, h) in visible.into_iter().zip(&p.meshes) {
        if let (Some(v), Some(mut mesh)) = (v, meshes.get_mut(h)) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours(v));
        }
    }
    commands.entity(e).remove::<Pending>();
}

/// The visibility as white vertex colours' alpha (Bevy multiplies the base colour by the
/// vertex colour, white leaves it; cockpit.wgsl reads the alpha).
pub fn colours(visible: Vec<f32>) -> Vec<[f32; 4]> {
    visible.into_iter().map(|a| [1.0, 1.0, 1.0, a]).collect()
}

/// The visibility summed over a mesh's triangles by their area, and their area.
pub fn visible_sum(positions: &[[f32; 3]], indices: &[u32], visible: &[f32]) -> (f32, f32) {
    indices.as_chunks::<3>().0.iter().fold((0.0, 0.0), |(sum, area), t| {
        let [a, b, c] = t.map(|i| Vec3::from(positions[i as usize]));
        let s = (b - a).cross(c - a).length() / 2.0;
        let mean = t.iter().map(|&i| visible[i as usize]).sum::<f32>() / 3.0;
        (sum + s * mean, area + s)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor under a roof sees less sky than one in the open; the roof's top sees it all.
    #[test]
    fn roof_shades_the_floor() {
        let quad = |y: f32, s: f32| {
            let [a, b, c, d] = [
                Vec3::new(-s, y, -s),
                Vec3::new(s, y, -s),
                Vec3::new(s, y, s),
                Vec3::new(-s, y, s),
            ];
            [[a, b, c], [a, c, d]]
        };
        let bvh = Bvh::new(quad(0.5, 1.0).to_vec());
        let up = [[0.0, 1.0, 0.0]; 3];
        let v = sky_visibility(&bvh, &[[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [0.0, 0.5, 0.0]], &up);
        assert!(v[0] < 0.3, "{v:?}");
        assert_eq!(v[1], 1.0);
        assert_eq!(v[2], 1.0);
    }

    /// Made a little at a time it is the same as made at once, and kept for the same parts.
    #[test]
    fn steps_match_run() {
        let group = |opaque| {
            let mut g =
                Group { positions: Vec::new(), normals: Vec::new(), indices: Vec::new(), opaque };
            for i in 0..300u32 {
                let f = i as f32;
                let c = [(f * 0.37).sin(), (f * 0.73).cos(), (f * 0.11).sin()];
                g.positions.extend([c, [c[0] + 0.2, c[1], c[2]], [c[0], c[1] + 0.2, c[2]]]);
                g.normals.extend([[0.0, 0.0, 1.0]; 3]);
                g.indices.extend([3 * i, 3 * i + 1, 3 * i + 2]);
            }
            g
        };
        let all = Job::new(vec![group(true), group(false)]).run();
        let mut job = Job::new(vec![group(true), group(false)]);
        assert_eq!(job.cached().as_ref(), Some(&all));
        let stepped = loop {
            if let Some(v) = job.step(std::time::Duration::ZERO) {
                break v;
            }
        };
        assert_eq!(stepped, all);
        assert!(all[1].is_none());
    }

    /// The tree finds the same hits as testing every triangle.
    #[test]
    fn tree_matches_brute_force() {
        let mut tris = Vec::new();
        for i in 0..200 {
            let f = i as f32;
            let c = Vec3::new((f * 0.37).sin() * 2.0, (f * 0.73).cos() * 2.0, (f * 0.11).sin());
            tris.push([c, c + Vec3::new(0.3, 0.0, 0.1), c + Vec3::new(0.0, 0.3, -0.1)]);
        }
        let bvh = Bvh::new(tris.clone());
        for (k, d) in directions().iter().enumerate() {
            let o = Vec3::new(k as f32 * 0.1 - 1.0, 0.2, -2.0);
            let brute = tris.iter().any(|t| triangle(t, o, *d, REACH));
            assert_eq!(bvh.hit(o, *d, REACH), brute, "ray {k}");
        }
    }
}
