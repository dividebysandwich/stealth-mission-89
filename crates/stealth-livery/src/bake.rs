//! Painting a livery's texture: every texel knows its point of the aircraft, and each layer is
//! asked for its colour there.

use glam::{IVec3, Vec2, Vec3};

use crate::anchor::{Anchor, Anchors, opposite};
use crate::font::{Lettering, lettering};
use crate::format::{Camo, Colour, Facing, Fill, Layer, Livery, Pattern, Place, Stroke};
use crate::insignia::{Images, Insignia};
use crate::marks::{Marks, Shape};
use crate::stripe::Band;
use crate::unwrap::{Atlas, closest};

/// Texels painted together (skipped where a layer doesn't reach them).
const BLOCK: usize = 256;
const NONE: u32 = u32::MAX;
/// To the other side of the aircraft.
const FLIP: Vec3 = Vec3::new(-1.0, 1.0, 1.0);

struct Block {
    start: usize,
    end: usize,
    lo: Vec3,
    hi: Vec3,
}

/// The texels of a texture `size` across that show a face of the aircraft.
pub struct Texels {
    pub size: u32,
    /// Where each is in the picture, its point of the aircraft and its face.
    at: Vec<u32>,
    pos: Vec<Vec3>,
    face: Vec<u32>,
    normals: Vec<Vec3>,
    /// The chart of each face, a texel's size there (metres).
    chart: Vec<u32>,
    grain: Vec<f32>,
    blocks: Vec<Block>,
}

impl Texels {
    pub fn new(atlas: &Atlas, size: u32) -> Self {
        let n = size as usize;
        // The nearest face to each texel's middle (texels): 0 inside one.
        let mut owner = vec![NONE; n * n];
        let mut off = vec![0.75f32; n * n];
        let (mut at, mut pos, mut face) = (Vec::new(), Vec::new(), Vec::new());
        for c in &atlas.charts {
            for &i in &c.faces {
                let Some(uv) = atlas.uv[i as usize] else { continue };
                let t = uv.map(|p| (p * size as f32).extend(0.0));
                let lo = t[0].min(t[1]).min(t[2]) - 1.0;
                let hi = t[0].max(t[1]).max(t[2]) + 1.0;
                let range = |a: f32, b: f32| a.max(0.0) as usize..(b.max(0.0) as usize + 1).min(n);
                for y in range(lo.y, hi.y) {
                    for x in range(lo.x, hi.x) {
                        let q = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0);
                        let d = closest(t, q).distance(q);
                        let k = y * n + x;
                        if d < off[k] {
                            (off[k], owner[k]) = (d, i);
                        }
                    }
                }
            }
            // Its texels in small squares, so that neighbours are painted together.
            let cell = |v: f32| (v.max(0.0) * size as f32) as usize;
            let (x0, y0) = (cell(c.min.x).saturating_sub(1), cell(c.min.y).saturating_sub(1));
            let (x1, y1) = ((cell(c.max.x) + 2).min(n), (cell(c.max.y) + 2).min(n));
            for by in (y0..y1).step_by(16) {
                for bx in (x0..x1).step_by(16) {
                    for y in by..(by + 16).min(y1) {
                        for x in bx..(bx + 16).min(x1) {
                            let k = y * n + x;
                            let i = owner[k];
                            if i == NONE || !c.faces.binary_search(&i).is_ok() {
                                continue;
                            }
                            let uv = atlas.uv[i as usize].expect("a chart's face");
                            let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / size as f32;
                            at.push(k as u32);
                            pos.push(point_of(uv, atlas.faces[i as usize].p, q));
                            face.push(i);
                        }
                    }
                }
            }
        }
        let blocks = (0..at.len())
            .step_by(BLOCK)
            .map(|start| {
                let end = (start + BLOCK).min(at.len());
                let p = &pos[start..end];
                Block {
                    start,
                    end,
                    lo: p.iter().copied().fold(Vec3::MAX, Vec3::min),
                    hi: p.iter().copied().fold(Vec3::MIN, Vec3::max),
                }
            })
            .collect();
        let chart: Vec<u32> = atlas.chart_of.iter().map(|c| c.unwrap_or(NONE)).collect();
        let grain = chart
            .iter()
            .map(|&c| atlas.charts.get(c as usize).map_or(0.0, |c| c.metres / size as f32))
            .collect();
        let normals = atlas.faces.iter().map(|f| f.normal()).collect();
        Self { size, at, pos, face, normals, chart, grain, blocks }
    }

    pub fn len(&self) -> usize {
        self.at.len()
    }

    pub fn is_empty(&self) -> bool {
        self.at.is_empty()
    }
}

/// The point of a triangle at `q` of its flat picture.
fn point_of(uv: [Vec2; 3], p: [Vec3; 3], q: Vec2) -> Vec3 {
    let (a, b) = (uv[1] - uv[0], uv[2] - uv[0]);
    let area = a.perp_dot(b);
    if area.abs() < 1e-14 {
        return p[0];
    }
    let d = q - uv[0];
    let (s, t) = (d.perp_dot(b) / area, a.perp_dot(d) / area);
    // (A texel just outside takes a point just outside.)
    let at = p[0] + (p[1] - p[0]) * s + (p[2] - p[0]) * t;
    if s.abs() + t.abs() > 3.0 { closest(p, at) } else { at }
}

/// The paint on the texels so far: colour and how much of it (0 the model's own).
#[derive(Clone)]
pub struct Canvas {
    paint: Vec<[f32; 4]>,
}

/// What the layers are painted with.
#[derive(Clone, Copy)]
pub struct Tools<'a> {
    pub atlas: &'a Atlas,
    pub anchors: &'a Anchors,
    pub marks: &'a Marks,
    /// The livery's own.
    pub images: &'a Images,
}

/// A layer made ready to ask for its colour at a point. (`coats`: those before the eraser, which
/// leaves them; a brush has none, it covers them.)
enum Ready<'a> {
    Fill { fill: &'a Fill, charts: Option<[u32; 2]> },
    Camo(&'a Camo),
    Decal { places: Vec<Decal>, what: What<'a> },
    Stroke { s: &'a Stroke, lo: Vec3, hi: Vec3, coats: Vec<Ready<'a>> },
    Stripe { band: Band<'a>, color: Colour },
}

enum What<'a> {
    Shapes(&'a [Shape]),
    Image(&'a Insignia),
    Letters(Lettering, Colour),
}

/// Where a mark or text is painted: its middle, half its height (a mark's unit; a text's whole
/// height is one), its axes, and how deep into the aircraft it reaches.
struct Decal {
    at: Vec3,
    unit: f32,
    right: Vec3,
    up: Vec3,
    out: Vec3,
    reach: f32,
}

/// Half as wide and high as `half` (of its unit) at `place`: in the middle of the room an anchor
/// has, no larger than fits there.
#[allow(clippy::too_many_arguments)]
fn decals(
    tools: Tools,
    place: &Place,
    facing: Option<Facing>,
    unit: f32,
    half: Vec2,
    turn: f32,
    shift: [f32; 2],
    mirror: bool,
) -> Vec<Decal> {
    let find = |place: &Place| -> Option<Anchor> {
        match place {
            Place::Anchor(name) => tools.anchors.get(name),
            Place::Point(p) => Some(Anchor {
                at: Vec3::from(*p),
                facing: facing.unwrap_or(Facing::Left),
                radius: f32::MAX,
            }),
        }
    };
    let mut places = Vec::new();
    if let Some(a) = find(place) {
        places.push((a, turn));
    }
    if mirror {
        let other = match place {
            Place::Anchor(name) => tools.anchors.get(&opposite(name)),
            Place::Point(_) => {
                find(place).map(|a| Anchor { at: a.at * FLIP, facing: a.facing.mirrored(), ..a })
            }
        };
        // (On the other side, not once more in the middle of the back.)
        places.extend(
            other
                .filter(|o| places.first().is_none_or(|(a, _)| a.at.distance(o.at) > 0.05))
                .map(|a| (a, -turn)),
        );
    }
    places
        .into_iter()
        .map(|(a, turn)| {
            let unit = unit.min(a.radius * 1.05 / half.length().max(1e-3));
            let (r, u, out) = a.facing.axes();
            let (s, c) = turn.to_radians().sin_cos();
            // Turned to the right as the viewer sees it.
            let (right, up) = (r * c - u * s, u * c + r * s);
            let at = a.at + (right * shift[0] + up * shift[1]) * unit;
            let reach = (half.length() * unit).clamp(0.25, 1.2);
            Decal { at, unit, right, up, out, reach }
        })
        .collect()
}

impl<'a> Ready<'a> {
    /// `before`: the layers it goes over.
    fn new(layer: &'a Layer, before: &'a [Layer], tools: Tools<'a>) -> Option<Self> {
        Some(match layer {
            Layer::Fill(fill) => {
                let charts = match fill.panel {
                    Some(p) => {
                        let p = Vec3::from(p);
                        let a = tools.atlas.chart_at(p)?;
                        let q = p * FLIP;
                        let b = fill.mirror.then(|| tools.atlas.chart_at(q)).flatten();
                        Some([a, b.unwrap_or(a)])
                    }
                    None => None,
                };
                Ready::Fill { fill, charts }
            }
            Layer::Camo(c) => Ready::Camo(c),
            Layer::Mark(m) => {
                let (what, wide) = match tools.images.get(&m.id) {
                    Some(i) => (What::Image(i), i.half_width()),
                    None => {
                        let shapes = tools.marks.0.get(&m.id)?;
                        (What::Shapes(shapes), tools.marks.half_width(&m.id)?)
                    }
                };
                let half = Vec2::new(wide, 1.0);
                let unit = m.size / 2.0;
                let places = decals(tools, &m.at, m.facing, unit, half, m.turn, [0.0; 2], m.mirror);
                Ready::Decal { places, what }
            }
            Layer::Text(t) => {
                let letters = lettering(&t.text, t.font);
                let half = Vec2::new(letters.width / 2.0, 0.5);
                let places =
                    decals(tools, &t.at, t.facing, t.height, half, t.turn, t.shift, t.mirror);
                Ready::Decal { places, what: What::Letters(letters, t.color) }
            }
            Layer::Brush(s) | Layer::Erase(s) => {
                let points = || s.points.iter().map(|&p| Vec3::from(p));
                let r = Vec3::splat(s.radius);
                let coats = before.iter().filter(|l| s.color.is_none() && l.is_coat());
                Ready::Stroke {
                    s,
                    lo: points().reduce(Vec3::min)? - r,
                    hi: points().reduce(Vec3::max)? + r,
                    coats: coats.filter_map(|l| Ready::new(l, &[], tools)).collect(),
                }
            }
            Layer::Stripe(s) => Ready::Stripe { band: Band::new(s, tools.atlas)?, color: s.color },
        })
    }

    /// Whether it may paint something between `lo` and `hi`.
    fn reaches(&self, lo: Vec3, hi: Vec3) -> bool {
        let meets = |a: Vec3, b: Vec3| a.cmple(hi).all() && b.cmpge(lo).all();
        match self {
            Ready::Fill { .. } | Ready::Camo(_) => true,
            Ready::Decal { places, what } => places.iter().any(|d| {
                let half = match what {
                    What::Shapes(s) => {
                        s.iter().map(|s| s.form.distance(Vec2::ZERO)).fold(2.0, f32::max)
                    }
                    What::Image(i) => i.half_width() + 1.0,
                    What::Letters(l, _) => l.reach(),
                };
                let r = Vec3::splat(d.unit * (half + 1.0) + d.reach);
                meets(d.at - r, d.at + r)
            }),
            Ready::Stroke { s, lo: a, hi: b, .. } => {
                meets(*a, *b)
                    || s.mirror && {
                        let (c, d) = (*a * FLIP, *b * FLIP);
                        meets(c.min(d), c.max(d))
                    }
            }
            Ready::Stripe { band, .. } => {
                let (c, r) = ((lo + hi) / 2.0, lo.distance(hi) / 2.0);
                band.reaches(c, r) || band.mirror && band.reaches(c * FLIP, r)
            }
        }
    }

    /// Its paint at a point facing `n`, a texel `grain` metres across (as `Canvas` has it), and how
    /// much of the texel it covers. Handed to `put` (several one over the other).
    fn paint(&self, p: Vec3, n: Vec3, chart: u32, grain: f32, put: &mut impl FnMut([f32; 4], f32)) {
        match self {
            Ready::Fill { fill, charts } => {
                if faces(fill.facing, n) && charts.is_none_or(|c| c.contains(&chart)) {
                    put(full(fill.color), 1.0);
                }
            }
            Ready::Camo(c) => {
                if faces(c.facing, n) {
                    let p = if c.mirror { Vec3::new(p.x.abs(), p.y, p.z) } else { p };
                    camo(c, p, put);
                }
            }
            Ready::Decal { places, what } => {
                for d in places {
                    let v = p - d.at;
                    if v.dot(d.out).abs() > d.reach || n.dot(d.out) < 0.25 {
                        continue;
                    }
                    let q = Vec2::new(v.dot(d.right), v.dot(d.up)) / d.unit;
                    let edge = grain / d.unit;
                    match what {
                        What::Shapes(shapes) => {
                            for s in *shapes {
                                put(full(s.color), cover(s.form.distance(q), edge));
                            }
                        }
                        What::Image(i) => {
                            let (colour, much) = i.sample(q, edge);
                            put(full(colour), much);
                        }
                        What::Letters(l, colour) => {
                            put(full(*colour), l.cover(q, edge));
                        }
                    }
                }
            }
            Ready::Stroke { s, coats, .. } => {
                let mut near = stroke(s, p, n);
                if s.mirror {
                    near = near.min(stroke(s, p * FLIP, n * FLIP));
                }
                let much = cover(near - s.radius, grain);
                if much > 0.0 {
                    put(s.color.map_or_else(|| bare(coats, p, n, chart, grain), full), much);
                }
            }
            Ready::Stripe { band, color } => {
                let mut much = band.much(p, n, chart, grain);
                if band.mirror {
                    much = much.max(band.much(p * FLIP, n * FLIP, chart, grain));
                }
                put(full(*color), much);
            }
        }
    }
}

/// The paint there of `coats` alone.
fn bare(coats: &[Ready], p: Vec3, n: Vec3, chart: u32, grain: f32) -> [f32; 4] {
    let mut paint = [0.0; 4];
    for c in coats {
        c.paint(p, n, chart, grain, &mut |c, much| over(&mut paint, c, much));
    }
    paint
}

/// A colour's paint.
fn full(c: Colour) -> [f32; 4] {
    let [r, g, b] = c.0.map(f32::from);
    [r, g, b, 1.0]
}

/// How much of a texel is inside an edge `d` away (inside negative), a texel `grain` across.
fn cover(d: f32, grain: f32) -> f32 {
    (0.5 - d / grain.max(1e-6)).clamp(0.0, 1.0)
}

/// Whether a surface facing `n` is on a side: below it only what clearly faces down, above
/// everything else.
fn faces(side: Option<Facing>, n: Vec3) -> bool {
    match side {
        None => true,
        Some(Facing::Up) => n.y >= -0.6,
        Some(Facing::Down) => n.y < -0.6,
        Some(f) => n.dot(f.axes().2) > 0.35,
    }
}

/// The distance of `p` from a stroke's line, where the surface faces about the same way.
fn stroke(s: &Stroke, p: Vec3, n: Vec3) -> f32 {
    let turned =
        |i: usize| s.normals.get(i).is_some_and(|m| Vec3::from(m.map(f32::from)).dot(n) < 20.0);
    let at = |i: usize| Vec3::from(s.points[i]);
    let mut best = f32::MAX;
    if s.points.len() == 1 && !turned(0) {
        best = p.distance_squared(at(0));
    }
    for i in 1..s.points.len() {
        let (a, b) = (at(i - 1), at(i));
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let q = p.distance_squared(a + d * t);
        if q < best && !turned(if t < 0.5 { i - 1 } else { i }) {
            best = q;
        }
    }
    best.sqrt()
}

fn hash(p: IVec3, seed: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9)
        ^ (p.x as u32).wrapping_mul(0x8DA6_B343)
        ^ (p.y as u32).wrapping_mul(0xD816_3841)
        ^ (p.z as u32).wrapping_mul(0xCB1A_B31F);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / (1 << 24) as f32
}

/// Smooth noise, about evenly spread over 0..1.
fn noise(p: Vec3, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (3.0 - 2.0 * f);
    let i = i.as_ivec3();
    let at = |x, y, z| unit(hash(i + IVec3::new(x, y, z), seed));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let layer =
        |z| mix(mix(at(0, 0, z), at(1, 0, z), f.x), mix(at(0, 1, z), at(1, 1, z), f.x), f.y);
    let v = mix(layer(0), layer(1), f.z);
    // The mean of eight values crowds round the middle: spread again.
    (0.5 + (v - 0.5) * 1.9).clamp(0.0, 1.0)
}

/// The camouflage's colours at `p`.
fn camo(c: &Camo, p: Vec3, put: &mut impl FnMut([f32; 4], f32)) {
    // Patches are longer up the sides than they are apart, so the pattern reads on them too.
    let q = p * Vec3::new(1.0, 0.7, 1.0) / c.scale;
    for (k, &colour) in c.colors.iter().enumerate() {
        let seed = c.seed.wrapping_add(k as u32 * 101).wrapping_add(1);
        let soft = |v: f32| ((c.cover - v) / 0.02 + 0.5).clamp(0.0, 1.0);
        let shift = Vec3::new(
            unit(hash(IVec3::ZERO, seed)),
            unit(hash(IVec3::X, seed)),
            unit(hash(IVec3::Y, seed)),
        );
        let much = match c.pattern {
            Pattern::Blotch => {
                let q = q * 1.6 + shift * 8.0;
                soft(noise(q, seed) * 0.8 + noise(q * 2.7, seed ^ 77) * 0.2)
            }
            Pattern::Digital => {
                // Squares a twelfth of a patch, frayed by a finer noise.
                let s = 12.0;
                let q = ((q + shift * 8.0) * s).floor() / s;
                let v = noise(q * 1.6, seed) * 0.72
                    + unit(hash((q * s).round().as_ivec3(), seed)) * 0.28;
                if v < c.cover { 1.0 } else { 0.0 }
            }
            Pattern::Splinter => {
                // The nearest of scattered points: straight-edged cells, some painted.
                let q = q * 1.3 + shift * 8.0;
                let base = q.floor().as_ivec3();
                let mut best = (f32::MAX, IVec3::ZERO);
                for i in 0..27 {
                    let cell = base + IVec3::new(i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1);
                    let r = |n: u32| unit(hash(cell, seed ^ n));
                    let d = (cell.as_vec3() + Vec3::new(r(1), r(2), r(3))).distance_squared(q);
                    if d < best.0 {
                        best = (d, cell);
                    }
                }
                if unit(hash(best.1, seed ^ 9)) < c.cover { 1.0 } else { 0.0 }
            }
            Pattern::Stripes => {
                let bend = noise(q * 1.5 + shift * 8.0, seed) - 0.5;
                let v = ((q.z + q.x * 0.35 + bend * 0.9 + shift.x) * std::f32::consts::TAU).sin();
                soft(v * 0.5 + 0.5)
            }
            Pattern::Bands => {
                let v = (q.z + shift.x + k as f32 / c.colors.len() as f32).rem_euclid(1.0);
                if v < c.cover { 1.0 } else { 0.0 }
            }
        };
        if much > 0.0 {
            put(full(colour), much);
        }
    }
}

/// Lays `paint` over `much` of what is `under` it.
fn over(under: &mut [f32; 4], paint: [f32; 4], much: f32) {
    if much <= 0.0 {
        return;
    }
    let (a, b) = (under[3] * (1.0 - much), paint[3] * much);
    under[3] = a + b;
    if under[3] > 0.0 {
        for k in 0..3 {
            under[k] = (under[k] * a + paint[k] * b) / (a + b);
        }
    }
}

impl Canvas {
    pub fn new(texels: &Texels) -> Self {
        Self { paint: vec![[0.0; 4]; texels.len()] }
    }

    /// Paints `layers` from number `from` on over what is there: the ones before it.
    pub fn paint(&mut self, texels: &Texels, tools: Tools, layers: &[Layer], from: usize) {
        let ready: Vec<Ready> = (from..layers.len())
            .filter_map(|i| Ready::new(&layers[i], &layers[..i], tools))
            .collect();
        if ready.is_empty() {
            return;
        }
        let work = |blocks: &[Block], paint: &mut [[f32; 4]]| {
            let first = blocks.first().map_or(0, |b| b.start);
            for b in blocks {
                for r in ready.iter().filter(|r| r.reaches(b.lo, b.hi)) {
                    for i in b.start..b.end {
                        let f = texels.face[i] as usize;
                        let under = &mut paint[i - first];
                        r.paint(
                            texels.pos[i],
                            texels.normals[f],
                            texels.chart[f],
                            texels.grain[f],
                            &mut |c, much| over(under, c, much),
                        );
                    }
                }
            }
        };
        let threads = if cfg!(target_arch = "wasm32") {
            1
        } else {
            std::thread::available_parallelism().map_or(1, |n| n.get().min(4))
        };
        if threads == 1 || texels.len() < 1 << 16 {
            return work(&texels.blocks, &mut self.paint);
        }
        let share = texels.blocks.len().div_ceil(threads);
        std::thread::scope(|s| {
            let mut rest = &mut self.paint[..];
            for blocks in texels.blocks.chunks(share) {
                let n: usize = blocks.iter().map(|b| b.end - b.start).sum();
                let (mine, more) = rest.split_at_mut(n);
                rest = more;
                let work = &work;
                s.spawn(move || work(blocks, mine));
            }
        });
    }

    /// The texture: the paint in its texels, those between the pieces filled from round them.
    pub fn picture(&self, texels: &Texels) -> Picture {
        let n = texels.size as usize;
        let mut first = vec![[0u8; 4]; n * n];
        let mut known = vec![false; n * n];
        for (&k, p) in texels.at.iter().zip(&self.paint) {
            let [r, g, b, a] = *p;
            first[k as usize] =
                [r.round() as u8, g.round() as u8, b.round() as u8, (a * 255.0).round() as u8];
            known[k as usize] = true;
        }
        // Each smaller level is the mean of the texels known in the larger one.
        let mut levels = vec![(first, known)];
        let mut w = n;
        while w > 1 {
            let (last, known) = levels.last().expect("the first level");
            let half = w / 2;
            let mut next = vec![[0u8; 4]; half * half];
            let mut next_known = vec![false; half * half];
            for y in 0..half {
                for x in 0..half {
                    let k = y * 2 * w + x * 2;
                    let (mut sum, mut paint, mut count) = ([0u32; 3], 0u32, 0u32);
                    for i in [k, k + 1, k + w, k + w + 1] {
                        if known[i] {
                            let c = last[i];
                            // (Bare texels have no colour to mix in.)
                            let a = c[3] as u32;
                            (0..3).for_each(|j| sum[j] += c[j] as u32 * a);
                            paint += a;
                            count += 1;
                        }
                    }
                    if let Some(share) = paint.checked_div(count) {
                        let to = &mut next[y * half + x];
                        (0..3).for_each(|j| to[j] = (sum[j] / paint.max(1)) as u8);
                        to[3] = share as u8;
                        next_known[y * half + x] = true;
                    }
                }
            }
            levels.push((next, next_known));
            w = half;
        }
        // And what is not known in a level is the smaller one's.
        for l in (0..levels.len() - 1).rev() {
            let w = n >> l;
            let (fine, coarse) = levels.split_at_mut(l + 1);
            let ((to, known), from) = (&mut fine[l], &coarse[0].0);
            for (i, known) in known.iter().enumerate().filter(|(_, k)| !**k) {
                debug_assert!(!known);
                to[i] = from[(i / w / 2) * (w / 2) + (i % w) / 2];
            }
        }
        Picture {
            size: texels.size,
            levels: levels.len() as u32,
            data: levels.into_iter().flat_map(|(l, _)| l.into_flattened()).collect(),
        }
    }
}

/// A texture with all its smaller levels one after the other: sRGB, alpha 0 where the model
/// keeps its own colour.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub size: u32,
    pub levels: u32,
    pub data: Vec<u8>,
}

/// The texture of a livery.
pub fn bake(livery: &Livery, texels: &Texels, tools: Tools) -> Picture {
    let mut c = Canvas::new(texels);
    c.paint(texels, tools, &livery.layers, 0);
    c.picture(texels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Mark, Text};
    use crate::unwrap::{tests::block, unwrap};

    fn body() -> Atlas {
        unwrap(block(Vec3::new(-1.0, 0.0, -4.0), Vec3::new(1.0, 1.0, 4.0)))
    }

    fn painted(atlas: &Atlas, layers: &[Layer]) -> (Texels, Canvas) {
        let texels = Texels::new(atlas, 512);
        let marks =
            Marks::from_json(r##"{"spot": [{"color": "#ff0000", "disc": [0, 0, 1]}]}"##).unwrap();
        let anchors = Anchors::default();
        let flag = crate::insignia::tests::flag(40, 20);
        let images = [("own_flag".to_string(), flag)].into();
        let tools = Tools { atlas, anchors: &anchors, marks: &marks, images: &images };
        let mut c = Canvas::new(&texels);
        c.paint(&texels, tools, layers, 0);
        // The same one after the other, as in the editor.
        let mut one_by_one = Canvas::new(&texels);
        for i in 0..layers.len() {
            one_by_one.paint(&texels, tools, &layers[..=i], i);
        }
        assert!(c.paint == one_by_one.paint);
        (texels, c)
    }

    /// The paint at the texel nearest to `p`, facing `n`.
    fn at(t: &Texels, c: &Canvas, p: Vec3, n: Vec3) -> [f32; 4] {
        let i = (0..t.len())
            .filter(|&i| t.normals[t.face[i] as usize].dot(n) > 0.9)
            .min_by(|&a, &b| t.pos[a].distance_squared(p).total_cmp(&t.pos[b].distance_squared(p)))
            .unwrap();
        c.paint[i]
    }

    const RED: Colour = Colour([255, 0, 0]);

    #[test]
    fn texels_know_their_place() {
        let t = Texels::new(&body(), 512);
        for (p, &f) in t.pos.iter().zip(&t.face) {
            let n = t.normals[f as usize];
            // On the box's surface, give or take a texel.
            let on = if n.y != 0.0 {
                p.y
            } else if n.x != 0.0 {
                p.x
            } else {
                p.z
            };
            assert!([0.0, 1.0, -1.0, 4.0, -4.0].iter().any(|v| (v - on).abs() < 1e-3), "{p}");
            assert!(p.x.abs() < 1.1 && p.z.abs() < 4.1);
        }
    }

    #[test]
    fn a_stroke_keeps_to_its_side_and_mirrors() {
        let atlas = body();
        let stroke = |mirror| {
            Layer::Brush(Stroke {
                color: Some(RED),
                radius: 1.2,
                points: vec![[0.6, 1.0, -2.0], [0.6, 1.0, 0.0]],
                normals: vec![[0, 100, 0]; 2],
                mirror,
            })
        };
        let (up, down) = (Vec3::Y, Vec3::NEG_Y);
        let (t, c) = painted(&atlas, &[stroke(false)]);
        assert_eq!(at(&t, &c, Vec3::new(0.6, 1.0, -1.0), up)[3], 1.0);
        // In reach, but facing the other way.
        assert_eq!(at(&t, &c, Vec3::new(0.6, 0.0, -1.0), down)[3], 0.0);
        assert_eq!(at(&t, &c, Vec3::new(-0.9, 1.0, -1.0), up)[3], 0.0);
        let (t, c) = painted(&atlas, &[stroke(true)]);
        for x in [0.1, 0.5, 0.9] {
            for z in [-3.5, -2.6, -1.0, 0.9, 1.5] {
                let side = |x| at(&t, &c, Vec3::new(x, 1.0, z), up)[3];
                assert!((side(x) - side(-x)).abs() < 0.2, "{x} {z}");
            }
        }
        assert_eq!(at(&t, &c, Vec3::new(-0.9, 1.0, -1.0), up)[3], 1.0);
        // The eraser takes it off again.
        let erase = Stroke {
            color: None,
            radius: 5.0,
            points: vec![[0.0, 1.0, 0.0]],
            normals: vec![],
            mirror: false,
        };
        let (_, c) = painted(&atlas, &[stroke(true), Layer::Erase(erase)]);
        assert!(c.paint.iter().all(|p| p[3] < 0.01));
    }

    /// The eraser gives back the camouflage it was painted on, not what else was under a stroke.
    #[test]
    fn the_eraser_leaves_the_coats() {
        let atlas = body();
        let fill =
            |c, facing, panel| Layer::Fill(Fill { color: Colour(c), facing, panel, mirror: false });
        let stroke = |color, radius| Stroke {
            color,
            radius,
            points: vec![[0.0, 1.0, 0.0]],
            normals: vec![],
            mirror: false,
        };
        let coats = [
            fill([120, 126, 132], None, None),
            Layer::Camo(Camo {
                pattern: Pattern::Blotch,
                colors: vec![Colour([70, 80, 60]), Colour([20, 40, 90])],
                scale: 1.0,
                cover: 0.4,
                seed: 3,
                facing: None,
                mirror: false,
            }),
            fill([200, 200, 210], Some(Facing::Down), None),
        ];
        let on_them = [
            Layer::Mark(Mark {
                id: "spot".into(),
                at: Place::Point([0.0, 1.0, 2.0]),
                facing: Some(Facing::Up),
                size: 1.0,
                turn: 0.0,
                mirror: false,
            }),
            fill([255, 0, 0], None, Some([1.0, 0.5, 0.0])),
            Layer::Brush(stroke(Some(RED), 1.5)),
        ];
        let picture = |layers: &[&[Layer]]| {
            let (t, c) = painted(&atlas, &layers.concat());
            c.picture(&t)
        };
        let erase = |radius| [Layer::Erase(stroke(None, radius))];
        let plain = picture(&[&coats]);
        assert!(picture(&[&coats, &on_them]) != plain);
        assert!(picture(&[&coats, &on_them, &erase(20.0)]) == plain, "nothing else is left");
        // Only where it was.
        let (t, c) = painted(&atlas, &[&coats[..], &on_them, &erase(0.5)].concat());
        let up = |z| at(&t, &c, Vec3::new(0.0, 1.0, z), Vec3::Y);
        assert_ne!(up(0.0)[..3], [255.0, 0.0, 0.0]);
        assert_eq!(up(1.0), [255.0, 0.0, 0.0, 1.0]);
        // A coat put on later covers what was erased, and is what the eraser then leaves.
        let new = [fill([90, 90, 90], None, None)];
        let grey = picture(&[&new]);
        assert!(picture(&[&coats, &on_them, &erase(1.0), &new]) == grey);
        assert!(picture(&[&coats, &on_them, &new, &on_them, &erase(20.0)]) == grey);
    }

    /// Text on either side reads from left to right seen from there.
    #[test]
    fn mirrored_text_stays_readable() {
        let atlas = body();
        // An L: its upright on the left, its foot along the bottom.
        let text = Text {
            text: "L".into(),
            font: Default::default(),
            at: Place::Point([-1.0, 0.5, 0.0]),
            facing: Some(Facing::Left),
            height: 0.8,
            color: RED,
            turn: 0.0,
            mirror: true,
            shift: [0.0; 2],
        };
        let (t, c) = painted(&atlas, &[Layer::Text(text)]);
        for (x, right) in [(-1.0, 1.0), (1.0, -1.0)] {
            let n = Vec3::X * x;
            let ink = |r: f32, up: f32| at(&t, &c, Vec3::new(x, 0.5 + up, r * right), n)[3];
            assert!(ink(-0.19, 0.2) > 0.9, "the upright at {x}");
            assert!(ink(0.19, 0.2) < 0.1, "nothing opposite at {x}");
            assert!(ink(0.15, -0.33) > 0.9, "the foot at {x}");
        }
    }

    /// The player's own insignia: red at the left as it is seen, on either side.
    #[test]
    fn an_own_insignia_is_painted() {
        let atlas = body();
        let mark = Mark {
            id: "own_flag".into(),
            at: Place::Point([-1.0, 0.5, 0.0]),
            facing: Some(Facing::Left),
            size: 0.6,
            turn: 0.0,
            mirror: true,
        };
        let (t, c) = painted(&atlas, &[Layer::Mark(mark)]);
        for (x, right) in [(-1.0, 1.0), (1.0, -1.0)] {
            let look = |r: f32| at(&t, &c, Vec3::new(x, 0.5, r * right), Vec3::X * x);
            assert_eq!(look(-0.4), [255.0, 0.0, 0.0, 1.0]);
            assert_eq!(look(0.4), [0.0, 0.0, 255.0, 1.0]);
            assert_eq!((look(-0.7)[3], look(0.7)[3]), (0.0, 0.0));
        }
    }

    #[test]
    fn a_panel_is_filled_alone() {
        let atlas = body();
        let fill = Fill { color: RED, facing: None, panel: Some([1.0, 0.5, 0.0]), mirror: false };
        let (t, c) = painted(&atlas, &[Layer::Fill(fill.clone())]);
        assert_eq!(at(&t, &c, Vec3::new(1.0, 0.5, 0.0), Vec3::X)[3], 1.0);
        assert_eq!(at(&t, &c, Vec3::new(-1.0, 0.5, 0.0), Vec3::NEG_X)[3], 0.0);
        assert_eq!(at(&t, &c, Vec3::new(0.0, 1.0, 0.0), Vec3::Y)[3], 0.0);
        let (t, c) = painted(&atlas, &[Layer::Fill(Fill { mirror: true, ..fill })]);
        assert_eq!(at(&t, &c, Vec3::new(-1.0, 0.5, 0.0), Vec3::NEG_X)[3], 1.0);
    }

    /// Nothing of the gaps between the pieces shows at any size.
    #[test]
    fn a_picture_has_no_gaps() {
        let all = Fill { color: RED, facing: None, panel: None, mirror: false };
        let (t, c) = painted(&body(), &[Layer::Fill(all)]);
        let p = c.picture(&t);
        assert_eq!(p.levels, 10);
        assert_eq!(p.data.len(), (0..10).map(|l| (512usize >> l).pow(2) * 4).sum::<usize>());
        assert!(p.data.as_chunks::<4>().0.iter().all(|c| *c == [255, 0, 0, 255]));
    }
}
