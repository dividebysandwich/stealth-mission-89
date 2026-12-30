//! The cloud shapes: a few of every [`Form`] baked once on the CPU as smooth bodies, each
//! stretched over the clouds that use it, and the sun's light in them, baked again as the sun
//! moves.
//!
//! - shape (RGBA8, one [`SLOT`]³ slot per shape): R the body, 0 at the cloud's edge to 1 deep
//!   inside; G the distance to the body over the slot's width (rays skip empty space by it);
//!   B how much of the sky's light arrives, 0..1; A how much cloud there is around, on average.
//! - light (R8, the same slots once for each of the [`TURNS`]): `exp(-LIGHT_K * depth)`, depth
//!   the cloud towards the sun in cloud radii at full density.
//!
//! The bodies are smooth on purpose: the billows are cut into their edges by tiling noise while
//! drawing (hull_cloud.wgsl), so a coarse body still gives crisp clouds. No shape is laid out by
//! hand: each grows from thermals set down at random ([`grow`]). It stands one of four ways round
//! ([`turned`]), each with a light of its own, and is stretched and leant a little differently for
//! every cloud ([`stretch`]): few clouds in sight look alike.
//!
//! On native builds everything is baked on threads; the browser has none and bakes smaller
//! shapes, one slot of light a frame. Only the slots of light the clouds in sight use are baked
//! ([`Relighter`]).

use std::sync::{Arc, OnceLock};

use bevy::math::{Vec2, Vec3};

/// Texels along a slot's side.
#[cfg(not(target_arch = "wasm32"))]
pub const SLOT: usize = 64;
#[cfg(target_arch = "wasm32")]
pub const SLOT: usize = 32;
/// Slots along the atlas's x and y (it is one slot deep; the light's one for each of the turns).
pub const COLUMNS: usize = 5;
pub const ROWS: usize = 8;
pub const SLOTS: usize = COLUMNS * ROWS;
/// Ways round a shape is drawn ([`turned`]).
pub const TURNS: usize = 4;
/// Slots of light: all shapes the first way round, then all the second...
pub const LIGHTS: usize = SLOTS * TURNS;
/// Most a cloud is stretched along x, and squeezed along z, or the other way (a share).
const STRETCH: f32 = 0.22;

/// How a cloud is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Form {
    /// Heaps flatter than wide, about as tall as wide, taller.
    Humilis,
    Mediocris,
    Congestus,
    /// Turrets in a row on one base.
    Castellanus,
    /// A smooth lens, or a pile of them, standing across the wind.
    Lenticular,
    /// A ragged shred.
    Fractus,
    /// A storm cell without an anvil, one with it, and a giant.
    Calvus,
    Capillatus,
    Supercell,
}

/// What the shapes of a form have in common.
struct Class {
    form: Form,
    /// How many there are.
    shapes: usize,
    /// Their height over their radius. The clouds' own differ, they are stretched: the flat ones
    /// are made taller than they are, for a body deep enough to be solid.
    height: f32,
    /// Half the slot's width over the cloud's radius (the billows and the anvil stand out past
    /// it).
    reach: f32,
}

/// The forms in the order of their slots.
const CLASSES: [Class; 9] = {
    const fn of(form: Form, shapes: usize, height: f32, reach: f32) -> Class {
        Class { form, shapes, height, reach }
    }
    [
        of(Form::Humilis, 5, 0.8, 1.3),
        of(Form::Mediocris, 6, 1.0, 1.3),
        of(Form::Congestus, 8, 1.8, 1.3),
        of(Form::Castellanus, 4, 0.8, 1.3),
        of(Form::Lenticular, 4, 0.8, 1.3),
        of(Form::Fractus, 4, 0.8, 1.3),
        of(Form::Calvus, 3, 1.9, 1.4),
        of(Form::Capillatus, 4, 2.6, 2.4),
        of(Form::Supercell, 2, 2.3, 2.7),
    ]
};

impl Form {
    /// Its class and that one's first slot.
    fn class(self) -> (&'static Class, usize) {
        let mut first = 0;
        for c in &CLASSES {
            if c.form == self {
                return (c, first);
            }
            first += c.shapes;
        }
        unreachable!("every form has a class")
    }

    /// With an anvil (the layered clouds draw those as storm cells).
    pub fn has_anvil(self) -> bool {
        matches!(self, Self::Capillatus | Self::Supercell)
    }

    /// A storm cell.
    pub fn is_storm(self) -> bool {
        self == Self::Calvus || self.has_anvil()
    }

    /// Its shapes are made with the wind blowing along x.
    fn follows_wind(self) -> bool {
        self == Self::Lenticular || self.has_anvil()
    }

    /// How the noise cuts into it (hull_cloud.wgsl `TEXTURE_*`): billows, hardly at all, to
    /// shreds.
    pub fn texture(self) -> u32 {
        match self {
            Self::Lenticular => 1,
            Self::Fractus => 2,
            _ => 0,
        }
    }
}

/// Room under the base and over the top, over the cloud's height.
pub const MARGIN_Y: f32 = 0.06;
/// Falloff of the stored light with depth (cloud radii).
pub const LIGHT_K: f32 = 3.0;
/// Falloff of the sky's light with depth (cloud radii).
const SKY_K: f32 = 2.2;
/// Depth (cloud radii) at which the body reaches 1, at most this share of the shape's deepest: a
/// thin cloud is solid in its middle too.
const BODY_DEPTH: f32 = 0.30;
const BODY_SHARE: f32 = 0.65;

/// Which slot's shape a cloud uses.
pub fn pick(form: Form, seed: u32) -> usize {
    let (class, first) = form.class();
    first + seed as usize % class.shapes
}

/// Which way round a cloud stands, 0..[`TURNS`]: any, or as the wind blows (`wind`, x and z).
pub fn turn(form: Form, seed: u32, wind: Vec2) -> usize {
    if !form.follows_wind() || wind == Vec2::ZERO {
        return (seed >> 16) as usize % TURNS;
    }
    // The shape's x is the world's x, z, -x and -z ([`turned`]).
    match wind.x.abs() >= wind.y.abs() {
        true => 2 * (wind.x < 0.0) as usize,
        false => 1 + 2 * (wind.y < 0.0) as usize,
    }
}

/// A direction in the world as a shape standing `turn` round has it, and back: the second and
/// fourth way are mirrored (x and z swapped), the third and fourth turned about.
pub fn turned(dir: Vec3, turn: usize) -> Vec3 {
    let v = if turn & 1 != 0 { Vec3::new(dir.z, dir.y, dir.x) } else { dir };
    if turn & 2 != 0 { Vec3::new(-v.x, v.y, -v.z) } else { v }
}

/// How much wider than its radius a cloud is along x and z: about the same area for all.
pub fn stretch(seed: u32) -> (f32, f32) {
    let s = 1.0 + STRETCH * (((seed >> 18) & 0xFF) as f32 / 127.5 - 1.0);
    (s, 1.0 / s)
}

/// The class of a slot's shape.
fn class_of(slot: usize) -> &'static Class {
    let mut left = slot;
    for c in &CLASSES {
        if left < c.shapes {
            return c;
        }
        left -= c.shapes;
    }
    unreachable!("slot {slot} of {SLOTS}")
}

/// The box a cloud's slot covers, from the middle of its base (metres). `lean`: how far its top
/// stands from over the middle of its base (x and z).
pub fn slot_box(form: Form, radius: f32, height: f32, seed: u32, lean: Vec2) -> (Vec3, Vec3) {
    let w = radius * form.class().0.reach;
    let (x, z) = stretch(seed);
    let m = height * MARGIN_Y;
    let (lo, hi) = (lean.min(Vec2::ZERO), lean.max(Vec2::ZERO));
    (Vec3::new(-w * x + lo.x, -m, -w * z + lo.y), Vec3::new(w * x + hi.x, height + m, w * z + hi.y))
}

/// World units per unit of the stored distance: by the way the cloud is squeezed most and
/// leaning, so that rays never step past it.
pub fn distance_scale(form: Form, radius: f32, height: f32, seed: u32, lean: Vec2) -> f32 {
    let class = form.class().0;
    let (x, z) = stretch(seed);
    let upright = 2.0 * class.reach * (radius * x.min(z)).min(height / class.height);
    upright / (1.0 + lean.length() / height.max(1.0))
}

/// One baked shape.
struct Shape {
    /// Texel size (cloud radii).
    cell: Vec3,
    /// RGBA8 texels, x fastest, then y, then z.
    texels: Vec<u8>,
    /// Mean density at each texel, for the light.
    density: Vec<f32>,
}

/// The baked shapes.
pub struct Library {
    shapes: Vec<Shape>,
}

static LIBRARY: OnceLock<Library> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();

/// The shapes, once baked.
pub fn get() -> Option<&'static Library> {
    LIBRARY.get()
}

/// Starts baking the shapes (once).
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(|| {
        let _ = LIBRARY.set(Library::bake());
    });
    #[cfg(target_arch = "wasm32")]
    {
        let _ = LIBRARY.set(Library::bake());
    }
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }

    /// A whole number, both ends included.
    fn whole(&mut self, (lo, hi): (usize, usize)) -> usize {
        lo + (self.next() * (hi - lo + 1) as f32) as usize
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth maximum (blends within `k`): lobes run together without a crease.
fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// A lobe of a cloud: a heap with steep sides standing on its own flat base (cloud radii).
struct Lobe {
    x: f32,
    z: f32,
    r: f32,
    base: f32,
    top: f32,
    /// How much narrower it is at the top (a share of its radius).
    taper: f32,
}

impl Lobe {
    /// About how deep inside the lobe a point is (cloud radii, negative outside).
    fn depth(&self, p: Vec3) -> f32 {
        let q = ((p.x - self.x).powi(2) + (p.z - self.z).powi(2)).sqrt() / self.r;
        let q =
            q / (1.0 - self.taper * ((p.y - self.base) / (self.top - self.base)).clamp(0.0, 1.0));
        // The heap: a rounded top over nearly upright sides, drawn in a little at the foot.
        let tall = self.top - self.base;
        let round = (0.8 * self.r).min(0.75 * tall);
        let shoulder = self.top - round;
        let foot = 1.0 - 0.12 * (1.0 - smoothstep(0.0, 0.35 * tall, p.y - self.base));
        let side = (foot - q) * self.r;
        let dome = if p.y > shoulder {
            let v = (p.y - shoulder) / round;
            (1.0 - (q * q + v * v).sqrt()) * round.min(self.r)
        } else {
            f32::MAX
        };
        // The base is flat and firm.
        side.min(dome).min(1.6 * (p.y - self.base))
    }
}

/// An anvil `h` radii up, blown towards `wind`: a flat top, its underside rising outwards to a
/// thin edge.
struct Anvil {
    h: f32,
    wind: Vec2,
    radius: f32,
    /// How thick it is at the tower (a share of the height).
    thick: f32,
    /// Its ragged outline's start.
    wave: f32,
}

impl Anvil {
    fn depth(&self, p: Vec3) -> f32 {
        // Farther downwind than upwind.
        let at = Vec2::new(p.x, p.z) - 0.2 * self.radius * self.wind;
        let along = at.dot(self.wind);
        let q = at.length() / (self.radius * (1.0 + 0.18 * (along / self.radius).clamp(-1.0, 1.0)));
        // Ragged around, not a disc.
        let a = at.y.atan2(at.x);
        let q = q
            * (1.0 + 0.1 * (3.0 * a + self.wave).sin() + 0.06 * (7.0 * a + 2.3 * self.wave).sin());
        let edge = q.min(1.0);
        let top = self.h * (0.95 - 0.05 * edge);
        let under = self.h * (0.95 - self.thick * (1.0 - 0.7 * edge.powf(0.7)));
        ((1.0 - q) * 0.9).min((top - p.y) * 1.3).min((p.y - under) * 1.1)
    }
}

/// A smooth lens lying in the wave behind a mountain, longer across the wind (along z).
struct Lens {
    centre: Vec3,
    /// Half its width along the wind, and across it.
    half: Vec2,
    /// How far it reaches up and down from its middle.
    up: f32,
    down: f32,
}

impl Lens {
    fn depth(&self, p: Vec3) -> f32 {
        let at = p - self.centre;
        let q = Vec2::new(at.x / self.half.x, at.z / self.half.y).length();
        if q >= 1.0 {
            return (1.0 - q) * self.half.min_element();
        }
        // Thick in the middle, sharp at the rim.
        let bulge = (1.0 - q * q).powf(0.8);
        (self.up * bulge - at.y).min(at.y + self.down * bulge)
    }
}

/// What a shape is made of (cloud radii).
#[derive(Default)]
struct Body {
    lobes: Vec<Lobe>,
    /// Round heads: centre and radius.
    heads: Vec<(Vec3, f32)>,
    anvil: Option<Anvil>,
    lenses: Vec<Lens>,
}

impl Body {
    /// About how deep inside the cloud a point is (cloud radii, negative outside).
    fn depth(&self, p: Vec3) -> f32 {
        let mut d = f32::MIN;
        for l in &self.lobes {
            d = smax(d, l.depth(p), 0.1);
        }
        for &(c, r) in &self.heads {
            d = smax(d, r - p.distance(c), 0.05);
        }
        if let Some(a) = &self.anvil {
            d = smax(d, a.depth(p), 0.12);
        }
        for l in &self.lenses {
            d = d.max(l.depth(p));
        }
        d
    }

    /// Moved and scaled to stand in the middle of its slot, about one radius wide and `h` tall
    /// (never too narrow: it hides what the simulation's round cloud hides).
    fn fitted(mut self, h: f32) -> Self {
        let across = |x: f32, z: f32, r: f32| (Vec2::new(x - r, z - r), Vec2::new(x + r, z + r));
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        let mut top = 0.0f32;
        for (a, b, t) in self
            .lobes
            .iter()
            .map(|l| (across(l.x, l.z, l.r), l.top))
            .chain(self.heads.iter().map(|(c, r)| (across(c.x, c.z, *r), c.y + r)))
            .map(|((a, b), t)| (a, b, t))
        {
            (lo, hi, top) = (lo.min(a), hi.max(b), top.max(t));
        }
        let middle = 0.5 * (lo + hi);
        let half = 0.5 * (hi - lo);
        let wide = 1.1 / half.max_element();
        // Along each axis, at least 0.7 radii either way.
        let scale = Vec2::new(wide.max(0.7 / half.x), wide.max(0.7 / half.y));
        let tall = 0.98 * h / top;
        for l in &mut self.lobes {
            (l.x, l.z) = ((l.x - middle.x) * scale.x, (l.z - middle.y) * scale.y);
            l.r *= wide;
            (l.base, l.top) = (l.base * tall, l.top * tall);
        }
        for (c, r) in &mut self.heads {
            let at = (Vec2::new(c.x, c.z) - middle) * scale;
            *r *= wide;
            *c = Vec3::new(at.x, (c.y * tall).min(0.99 * h - *r), at.y);
        }
        self
    }
}

/// How the heaps of a form grow.
struct Habit {
    /// Thermals side by side: at least and at most.
    thermals: (usize, usize),
    /// Their radius.
    width: (f32, f32),
    /// How much lower the weaker ones are (a share of the strongest).
    uneven: f32,
    /// Lower heaps around each.
    skirt: (usize, usize),
    /// Heads up the side of each, one over the other.
    heads: (usize, usize),
    /// Smaller heads all round its upper part.
    crown: (usize, usize),
    /// How much narrower they are at the top (a share of their radius).
    taper: (f32, f32),
}

/// A heap grown from thermals set down at random, in a row, a bunch or a bow: under each a
/// column with heads budding out of it, lower heaps leaning on it, one side weaker than the
/// other. Nothing else is given, so no two are laid out alike.
fn grow(h: f32, habit: &Habit, rng: &mut Rng) -> Body {
    use std::f32::consts::TAU;
    let mut out = Body::default();
    let n = rng.whole(habit.thermals);
    let axis = Vec2::from_angle(rng.range(0.0, TAU));
    let layout = rng.next();
    let bow = rng.range(0.9, 1.9);
    let places: Vec<Vec2> = (0..n)
        .map(|i| {
            // Along it -1..1, shaken.
            let t = if n > 1 { 2.0 * i as f32 / (n - 1) as f32 - 1.0 } else { 0.0 };
            let t = t + rng.range(-0.3, 0.3) / n as f32;
            let shake = Vec2::new(rng.range(-0.16, 0.16), rng.range(-0.16, 0.16));
            let spread = 0.24 * n as f32;
            match layout {
                l if l < 0.35 => axis * t * spread + shake,
                l if l < 0.6 => {
                    let r = 1.25 * spread / bow;
                    let a = Vec2::from_angle(t * bow);
                    (axis.rotate(a) - axis) * r + shake
                }
                _ => {
                    // Golden angle outwards: a bunch.
                    let d = 0.42 * (i as f32 + 0.3).sqrt();
                    axis.rotate(Vec2::from_angle(i as f32 * 2.4 + shake.x * 4.0)) * d + shake
                }
            }
        })
        .collect();
    let strongest = (rng.next() * n as f32) as usize % n;
    let weak_side = Vec2::from_angle(rng.range(0.0, TAU));
    let slope = rng.range(0.0, 0.45);
    for (i, &at) in places.iter().enumerate() {
        let strength = if i == strongest {
            1.0
        } else {
            let away = (at - places[strongest]).dot(weak_side).max(0.0);
            ((1.0 - habit.uneven * rng.next()) * (1.0 - slope * away.min(1.0))).max(0.25)
        };
        let r = rng.range(habit.width.0, habit.width.1) * (0.55 + 0.45 * strength);
        let top = h * strength;
        let taper = rng.range(habit.taper.0, habit.taper.1);
        out.lobes.push(Lobe { x: at.x, z: at.y, r, base: 0.0, top, taper });
        // They share the foot of the cloud with the thermal before.
        if i > 0 {
            let p = 0.5 * (at + places[i - 1]);
            let (r, top) = (r * rng.range(0.7, 1.0), h * rng.range(0.15, 0.4));
            out.lobes.push(Lobe { x: p.x, z: p.y, r, base: 0.0, top, taper: 0.2 });
        }
        // Heads one over the other, each a little off the last: a crooked tower.
        let k = rng.whole(habit.heads);
        let mut off = Vec2::ZERO;
        for j in 0..k {
            let f = (j as f32 + 1.0) / k as f32;
            off += Vec2::from_angle(rng.range(0.0, TAU)) * r * rng.range(0.12, 0.4);
            let head = r * rng.range(0.6, 1.0) * (1.0 - 0.65 * taper * f);
            let y = (top * (0.45 + 0.55 * f) - head * rng.range(0.5, 1.0)).max(0.6 * head);
            out.heads.push((Vec3::new(at.x + off.x, y, at.y + off.y), head));
        }
        for j in 0..rng.whole(habit.crown) {
            let f = rng.range(0.4, 0.95);
            let to = Vec2::from_angle(j as f32 * 2.4 + rng.range(-0.5, 0.5));
            let p = at + to * r * (1.0 - taper * f) * rng.range(0.65, 0.95);
            let head = r * rng.range(0.3, 0.55);
            out.heads.push((Vec3::new(p.x, (top * f - 0.5 * head).max(0.6 * head), p.y), head));
        }
        for _ in 0..rng.whole(habit.skirt) {
            let to = Vec2::from_angle(rng.range(0.0, TAU));
            let r2 = r * rng.range(0.35, 0.8);
            let p = at + to * (r * rng.range(0.6, 1.0) + 0.45 * r2);
            // Most on the common base, a few hanging from the side.
            let base = if rng.next() < 0.3 { top * rng.range(0.05, 0.3) } else { 0.0 };
            let low = top * rng.range(0.22, 0.75);
            let top = low.max(base + 0.2 * h);
            out.lobes.push(Lobe { x: p.x, z: p.y, r: r2, base, top, taper: rng.range(0.15, 0.4) });
        }
    }
    out.fitted(h)
}

/// Turrets of all sizes in a row along x, on one low base.
fn castellanus(h: f32, rng: &mut Rng) -> Body {
    let mut out = Body::default();
    let n = rng.whole((4, 6));
    let bend = rng.range(-0.4, 0.4);
    for i in 0..n {
        let t = 2.0 * (i as f32 + rng.range(-0.3, 0.3)) / (n - 1) as f32 - 1.0;
        let (x, z) = (t, bend * (t * t - 0.5) + rng.range(-0.14, 0.14));
        let (r, top) = (rng.range(0.36, 0.52), h * rng.range(0.36, 0.52));
        out.lobes.push(Lobe { x, z, r, base: 0.0, top, taper: 0.3 });
        // Now and then one is missing.
        if rng.next() < 0.2 && i > 0 {
            continue;
        }
        // Few grow high, each a pile of heads getting smaller.
        let mut r = rng.range(0.24, 0.4);
        let top = h * (0.55 + 0.45 * rng.next().powi(2));
        out.lobes.push(Lobe { x, z, r, base: 0.0, top: 0.9 * top, taper: 0.5 });
        let mut y = 0.45 * h;
        let mut at = Vec2::new(x, z);
        while y < top {
            out.heads.push((Vec3::new(at.x, (y - 0.4 * r).max(0.0), at.y), r));
            y += r * rng.range(0.5, 0.8);
            r *= rng.range(0.7, 0.9);
            at += Vec2::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3)) * r;
        }
    }
    out.fitted(h)
}

/// One to three smooth lenses one over the other.
fn lenticular(h: f32, rng: &mut Rng) -> Body {
    let n = rng.whole((1, 3));
    let thick = 0.9 * h / (0.55 + 0.45 * n as f32);
    let lenses = (0..n)
        .map(|i| {
            let share = 1.0 - rng.range(0.1, 0.28) * i as f32;
            let half = Vec2::new(rng.range(0.6, 0.78), rng.range(0.98, 1.15)) * share;
            let down = thick * rng.range(0.22, 0.35);
            let y = 0.03 * h + down + 0.45 * thick * i as f32;
            let centre = Vec3::new(rng.range(-0.12, 0.12), y, rng.range(-0.1, 0.1));
            Lens { centre, half, up: 0.62 * thick * share, down }
        })
        .collect();
    Body { lenses, ..Body::default() }
}

/// Shreds strewn about, hardly holding together.
fn fractus(h: f32, rng: &mut Rng) -> Body {
    let mut out = Body::default();
    let axis = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
    for _ in 0..rng.whole((7, 13)) {
        let at = axis * rng.range(-1.0, 1.0) + axis.perp() * rng.range(-0.55, 0.55);
        let base = h * rng.range(0.0, 0.45);
        let (r, top) = (rng.range(0.16, 0.4), base + h * rng.range(0.3, 0.55));
        out.lobes.push(Lobe { x: at.x, z: at.y, r, base, top, taper: rng.range(0.2, 0.6) });
    }
    out.fitted(h)
}

/// A storm cell: a column bulging all over, lower heaps in a line on its side away from the
/// wind (which blows along x), and the anvil of a grown one.
fn storm(form: Form, h: f32, rng: &mut Rng) -> Body {
    use std::f32::consts::TAU;
    let giant = form == Form::Supercell;
    let mut out = Body::default();
    let r0 = if giant { rng.range(0.85, 1.0) } else { rng.range(0.6, 0.78) };
    let top = if form.has_anvil() { 0.94 * h } else { 0.97 * h };
    // One with its anvil goes straight up, one without ends in a dome.
    let taper = if form.has_anvil() { rng.range(0.2, 0.4) } else { rng.range(0.45, 0.6) };
    out.lobes.push(Lobe { x: 0.0, z: 0.0, r: r0, base: 0.0, top, taper });
    // Thermals beside the main one, not as high.
    for _ in 0..rng.whole((1, 3)) {
        let at = Vec2::from_angle(rng.range(0.0, TAU)) * r0 * rng.range(0.4, 0.8);
        let (r, top) = (r0 * rng.range(0.5, 0.8), h * rng.range(0.45, 0.85));
        out.lobes.push(Lobe { x: at.x, z: at.y, r, base: 0.0, top, taper: rng.range(0.25, 0.5) });
    }
    // Bulging up the column, wider at its foot.
    for i in 0..rng.whole((9, 15)) {
        let f = i as f32 / 14.0;
        let at = Vec2::from_angle(rng.range(0.0, TAU)) * r0 * rng.range(0.55, 1.0);
        let at = at * (1.0 - 0.35 * f);
        let top = h * (0.2 + 0.62 * f) * rng.range(0.85, 1.1);
        let base = if f < 0.5 { h * rng.range(0.0, 0.05) } else { top - 0.4 * h };
        let r = r0 * rng.range(0.42, 0.7);
        out.lobes.push(Lobe { x: at.x, z: at.y, r, base, top, taper: 0.1 });
    }
    // The flanking line.
    let line = Vec2::from_angle(std::f32::consts::PI + rng.range(-1.1, 1.1));
    let n = rng.whole(if giant { (4, 7) } else { (1, 5) });
    for i in 0..n {
        let at = line.rotate(Vec2::from_angle(rng.range(-0.3, 0.3)));
        let at = at * (r0 + 0.12 + if giant { 0.2 } else { 0.16 } * i as f32);
        let top = h * (0.46 - 0.05 * i as f32) * rng.range(0.75, 1.15);
        let r = rng.range(0.26, 0.44);
        out.lobes.push(Lobe { x: at.x, z: at.y, r, base: 0.02 * h, top, taper: 0.3 });
    }
    // Boiling heads all over it: evenly up and around it (golden angle), then shaken.
    let n = rng.whole((55, 85));
    for i in 0..n {
        let f = (i as f32 + rng.next()) / n as f32;
        let a = i as f32 * 2.4 + rng.range(-0.5, 0.5);
        let r = rng.range(0.16, 0.4) * (1.0 - 0.25 * f);
        let (to, narrower) = if form.has_anvil() { (0.74, 0.38) } else { (0.84, 0.75 * f) };
        let d = r0 * (1.1 - narrower * f) + rng.range(-0.1, 0.14);
        let y = (h * (0.08 + to * f)).min(0.97 * h - r);
        out.heads.push((Vec3::new(a.cos() * d, y, a.sin() * d), r));
    }
    if form.has_anvil() {
        // The updraught shoots through its top.
        for _ in 0..3 {
            let at = Vec2::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3)) * r0;
            let r = r0 * rng.range(0.3, 0.5);
            out.heads.push((Vec3::new(at.x, 0.985 * h - r, at.y), r));
        }
        out.anvil = Some(Anvil {
            h,
            wind: Vec2::from_angle(rng.range(-0.35, 0.35)),
            radius: if giant { rng.range(1.85, 2.0) } else { rng.range(1.35, 1.75) },
            thick: rng.range(0.22, 0.34),
            wave: rng.range(0.0, TAU),
        });
    }
    out
}

/// What the shape of a slot is made of.
fn body_of(form: Form, h: f32, rng: &mut Rng) -> Body {
    let heap = |thermals, width, uneven, skirt, heads, rng: &mut Rng| {
        let (crown, taper) = ((0, 0), (0.4, 0.7));
        grow(h, &Habit { thermals, width, uneven, skirt, heads, crown, taper }, rng)
    };
    match form {
        Form::Humilis => heap((2, 6), (0.38, 0.6), 0.6, (1, 3), (0, 1), rng),
        Form::Mediocris => heap((1, 5), (0.34, 0.6), 0.65, (2, 4), (1, 2), rng),
        Form::Congestus => {
            // Broad all the way up, with a head like a cauliflower's.
            let habit = Habit {
                thermals: (2, 4),
                width: (0.5, 0.78),
                uneven: 0.6,
                skirt: (2, 4),
                heads: (3, 5),
                crown: (6, 11),
                taper: (0.1, 0.35),
            };
            grow(h, &habit, rng)
        }
        Form::Castellanus => castellanus(h, rng),
        Form::Lenticular => lenticular(h, rng),
        Form::Fractus => fractus(h, rng),
        Form::Calvus | Form::Capillatus | Form::Supercell => storm(form, h, rng),
    }
}

fn at(x: usize, y: usize, z: usize) -> usize {
    (z * SLOT + y) * SLOT + x
}

/// How much cloud there is on average where the body is `b` (the drawn noise eats its edge).
fn mean_density(b: f32) -> f32 {
    smoothstep(0.15, 0.6, b)
}

impl Shape {
    fn bake(slot: usize) -> Self {
        let &Class { form, height: h, reach, .. } = class_of(slot);
        let mut rng = Rng(0x9E37_79B9 ^ (slot as u32 + 1).wrapping_mul(0x85EB_CA6B));
        for _ in 0..4 {
            rng.next();
        }
        let shape = body_of(form, h, &mut rng);
        let low = -MARGIN_Y * h;
        let n = SLOT as f32;
        let cell = Vec3::new(2.0 * reach / n, h * (1.0 + 2.0 * MARGIN_Y) / n, 2.0 * reach / n);
        let mut body = vec![f32::MIN; SLOT * SLOT * SLOT];
        for z in 0..SLOT {
            for y in 0..SLOT {
                for x in 0..SLOT {
                    // The outermost texels stay empty: nothing bleeds into the next slot.
                    if [x, y, z].iter().any(|&v| v == 0 || v == SLOT - 1) {
                        continue;
                    }
                    let c = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * cell;
                    let p = c + Vec3::new(-reach, low, -reach);
                    body[at(x, y, z)] = shape.depth(p);
                }
            }
        }
        let firm = BODY_DEPTH.min(BODY_SHARE * body.iter().copied().fold(0.0, f32::max));
        for b in &mut body {
            *b = (*b / firm).clamp(0.0, 1.0);
        }
        let density: Vec<f32> = body.iter().map(|&b| mean_density(b)).collect();
        let far = distances(&body, cell);
        // The sky's light: from above and slanting in from around.
        let mut sky = vec![0.0f32; body.len()];
        for (dir, weight) in [
            (Vec3::new(0.0, 1.0, 0.0), 0.28),
            (Vec3::new(1.0, 0.7, 0.3), 0.18),
            (Vec3::new(-0.3, 0.7, 1.0), 0.18),
            (Vec3::new(-1.0, 0.7, -0.3), 0.18),
            (Vec3::new(0.3, 0.7, -1.0), 0.18),
        ] {
            for (s, d) in sky.iter_mut().zip(depths(&density, cell, dir.normalize())) {
                *s += weight * (-SKY_K * d).exp();
            }
        }
        let width = 2.0 * reach;
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut texels = Vec::with_capacity(4 * body.len());
        for i in 0..body.len() {
            // Rounded down: a ray never steps past the cloud.
            let d = ((far[i] / width).clamp(0.0, 1.0) * 255.0).floor() as u8;
            texels.extend([byte(body[i]), d, byte(sky[i]), byte(density[i])]);
        }
        Self { cell, texels, density }
    }
}

/// Distance (cloud radii) from each texel to the nearest one with any body, less a texel's
/// diagonal (the sampled body reaches half a texel out).
fn distances(body: &[f32], cell: Vec3) -> Vec<f32> {
    const FAR: f32 = 1e6;
    let mut d: Vec<f32> = body.iter().map(|&b| if b > 0.0 { 0.0 } else { FAR }).collect();
    // Squared distances, one axis after the other (lower envelope of parabolas).
    let mut line = [0.0f32; SLOT];
    for (axis, step) in [(0, cell.x), (1, cell.y), (2, cell.z)] {
        for a in 0..SLOT {
            for b in 0..SLOT {
                let i = |k: usize| match axis {
                    0 => at(k, a, b),
                    1 => at(a, k, b),
                    _ => at(a, b, k),
                };
                for (k, v) in line.iter_mut().enumerate() {
                    *v = d[i(k)];
                }
                for k in 0..SLOT {
                    d[i(k)] = (0..SLOT)
                        .map(|j| line[j] + ((j as f32 - k as f32) * step).powi(2))
                        .fold(f32::MAX, f32::min);
                }
            }
        }
    }
    let diagonal = cell.length();
    d.iter().map(|v| (v.sqrt() - diagonal).max(0.0)).collect()
}

/// Cloud between each texel and the light from `dir` (cloud radii at full density): swept slice
/// by slice away from the light, each slice reading the one before it where the ray came from.
fn depths(density: &[f32], cell: Vec3, dir: Vec3) -> Vec<f32> {
    let mut out = vec![0.0f32; density.len()];
    // In texels: the axis the light mostly runs along, and how far it slides across per slice.
    let v = (dir / cell).to_array();
    let axis = (0..3).max_by(|&a, &b| v[a].abs().total_cmp(&v[b].abs())).unwrap_or(1);
    let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);
    let (du, dv) = (v[ua] / v[axis].abs(), v[va] / v[axis].abs());
    // Length of the ray between two slices.
    let len = 1.0 / v[axis].abs();
    let i = |s: usize, u: usize, w: usize| {
        let mut c = [0; 3];
        (c[axis], c[ua], c[va]) = (s, u, w);
        at(c[0], c[1], c[2])
    };
    let last = SLOT as isize - 1;
    for k in 1..SLOT {
        let (s, from) = if v[axis] > 0.0 { (SLOT - 1 - k, SLOT - k) } else { (k, k - 1) };
        for w in 0..SLOT {
            for u in 0..SLOT {
                let (pu, pw) = (u as f32 + du, w as f32 + dv);
                let (fu, fw) = (pu.floor(), pw.floor());
                let (tu, tw) = (pu - fu, pw - fw);
                let mut depth = 0.0;
                let mut dense = 0.0;
                for (ou, ow, share) in [
                    (0, 0, (1.0 - tu) * (1.0 - tw)),
                    (1, 0, tu * (1.0 - tw)),
                    (0, 1, (1.0 - tu) * tw),
                    (1, 1, tu * tw),
                ] {
                    let (cu, cw) = (fu as isize + ou, fw as isize + ow);
                    if (0..=last).contains(&cu) && (0..=last).contains(&cw) {
                        let j = i(from, cu as usize, cw as usize);
                        depth += share * out[j];
                        dense += share * density[j];
                    }
                }
                let j = i(s, u, w);
                out[j] = depth + 0.5 * (dense + density[j]) * len;
            }
        }
    }
    out
}

impl Library {
    pub fn bake() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let shapes = std::thread::scope(|s| {
            // Four at a time: the game is loading beside it.
            let mut out = Vec::new();
            for first in (0..SLOTS).step_by(4) {
                let jobs: Vec<_> =
                    (first..first + 4).map(|slot| s.spawn(move || Shape::bake(slot))).collect();
                out.extend(jobs.into_iter().map(|j| j.join().expect("a cloud shape")));
            }
            out
        });
        #[cfg(target_arch = "wasm32")]
        let shapes = (0..SLOTS).map(Shape::bake).collect();
        Self { shapes }
    }

    /// The shape texels of `slot` (RGBA8).
    pub fn shape(&self, slot: usize) -> &[u8] {
        &self.shapes[slot].texels
    }

    /// The texels (R8) of slot `k` of the light, with the light coming from `dir`.
    pub fn light(&self, k: usize, dir: Vec3) -> Vec<u8> {
        let s = &self.shapes[k % SLOTS];
        depths(&s.density, s.cell, turned(dir, k / SLOTS))
            .into_iter()
            .map(|d| ((-LIGHT_K * d).exp() * 255.0).round() as u8)
            .collect()
    }
}

/// The corner of a slot in the atlas (texels).
pub fn corner(slot: usize) -> (u32, u32) {
    (((slot % COLUMNS) * SLOT) as u32, ((slot / COLUMNS) * SLOT) as u32)
}

/// The corner of a slot of the light in its atlas (texels).
pub fn light_corner(k: usize) -> (u32, u32, u32) {
    let (x, y) = corner(k % SLOTS);
    (x, y, (k / SLOTS * SLOT) as u32)
}

/// Slots of light uploaded a frame while the sun moves ([`light_uploads`]).
const LIGHT_UPLOADS: usize = 2;

/// The light in each of the [`LIGHTS`] slots (which bake it is, its texels).
#[derive(Clone, Default)]
pub struct Light {
    pub slots: Vec<Option<(u32, Arc<Vec<u8>>)>>,
}

/// How far the sun moves (cosine of the angle) before the light is baked again: about a degree.
const RELIGHT_COS: f32 = 0.99985;

/// Bakes the light the clouds need, and again as the sun moves, on a thread (in the browser one
/// slot a frame).
#[derive(Default)]
pub struct Relighter {
    dir: Vec3,
    generation: u32,
    light: Light,
    #[cfg(not(target_arch = "wasm32"))]
    job: Option<std::sync::Mutex<std::sync::mpsc::Receiver<(usize, Vec<u8>)>>>,
}

impl Relighter {
    /// Call each frame with the direction to the light and the slots of light the clouds in sight
    /// use: those only are baked, the ones without any first. The light so far (a slot stays
    /// empty until its turn comes).
    pub fn update(&mut self, dir: Vec3, used: &[bool; LIGHTS]) -> &Light {
        self.light.slots.resize(LIGHTS, None);
        let Some(library) = get() else { return &self.light };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(job) = &self.job {
            let rx = job.lock().unwrap_or_else(|e| e.into_inner());
            let done = loop {
                match rx.try_recv() {
                    Ok((slot, texels)) => {
                        self.light.slots[slot] = Some((self.generation, Arc::new(texels)));
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break false,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break true,
                }
            };
            drop(rx);
            if !done {
                return &self.light;
            }
            self.job = None;
        }
        let dir = dir.normalize_or(Vec3::Y);
        let moved = self.dir.dot(dir) < RELIGHT_COS;
        let mut stale = self.stale(used);
        // (In the browser the sun's last move is caught up with first.)
        if moved && (cfg!(not(target_arch = "wasm32")) || stale.is_empty()) {
            self.dir = dir;
            self.generation += 1;
            stale = self.stale(used);
        }
        if stale.is_empty() {
            return &self.light;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx) = std::sync::mpsc::channel();
            let dir = self.dir;
            std::thread::spawn(move || {
                for slot in stale {
                    if tx.send((slot, library.light(slot, dir))).is_err() {
                        return;
                    }
                }
            });
            self.job = Some(std::sync::Mutex::new(rx));
        }
        #[cfg(target_arch = "wasm32")]
        {
            // More of them a frame while clouds wait for it.
            let some = if self.light.slots[stale[0]].is_some() { 1 } else { 4 };
            for slot in stale.into_iter().take(some) {
                let texels = library.light(slot, self.dir);
                self.light.slots[slot] = Some((self.generation, Arc::new(texels)));
            }
        }
        &self.light
    }

    /// The slots used whose light is not the sun's now, those with none first.
    fn stale(&self, used: &[bool; LIGHTS]) -> Vec<usize> {
        let generation = |k: &usize| self.light.slots[*k].as_ref().map_or(0, |s| s.0);
        let mut stale: Vec<usize> =
            (0..LIGHTS).filter(|k| used[*k] && generation(k) != self.generation).collect();
        stale.sort_by_key(|k| self.light.slots[*k].is_some());
        stale
    }
}

/// Which slots of the light to upload now: all that hold none yet (`lit`: which bake each holds,
/// 0 none), and [`LIGHT_UPLOADS`] of those baked again.
pub fn light_uploads<'a>(
    light: &'a Light,
    lit: &mut [u32; LIGHTS],
) -> Vec<(usize, &'a Arc<Vec<u8>>)> {
    let mut left = LIGHT_UPLOADS;
    let mut out = Vec::new();
    for (k, (slot, lit)) in light.slots.iter().zip(lit).enumerate() {
        let Some((generation, texels)) = slot else { continue };
        if *lit == *generation || (*lit != 0 && left == 0) {
            continue;
        }
        if *lit != 0 {
            left -= 1;
        }
        *lit = *generation;
        out.push((k, texels));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> &'static Library {
        static L: OnceLock<Library> = OnceLock::new();
        L.get_or_init(Library::bake)
    }

    #[test]
    fn light_falls_off_away_from_the_sun() {
        let l = library();
        let mid = SLOT / 2;
        for slot in 0..SLOTS {
            // From +x: the light only drops on the way through to -x.
            let t = l.light(slot, Vec3::X);
            let row: Vec<u8> = (0..SLOT).map(|x| t[at(x, SLOT / 3, mid)]).collect();
            assert_eq!(row[SLOT - 1], 255, "slot {slot}: lit at the sun's side");
            assert!(row.windows(2).all(|w| w[0] <= w[1]), "slot {slot}: {row:?}");
            // Some have a gap in the middle.
            let behind = (0..SLOT).map(|z| t[at(0, SLOT / 3, z)]).min().unwrap();
            assert!(behind < 90, "slot {slot}: dark behind, {behind}");
        }
    }

    #[test]
    fn light_follows_the_sun_round() {
        let l = library();
        let (y, z) = (SLOT / 3, SLOT / 2);
        let (east, west) = (l.light(0, Vec3::X), l.light(0, Vec3::NEG_X));
        assert!(east[at(SLOT - 2, y, z)] > west[at(SLOT - 2, y, z)]);
        assert!(east[at(1, y, z)] < west[at(1, y, z)]);
    }

    #[test]
    fn each_way_round_has_the_suns_light_on_its_own_side() {
        let l = library();
        let sun = Vec3::new(1.0, 0.4, 0.1).normalize();
        for turn in 0..TURNS {
            assert_eq!(turned(turned(sun, turn), turn), sun);
            // As seen in the world, the side to the sun is the brighter one.
            let t = l.light(1 + turn * SLOTS, sun);
            let (mut near, mut far) = (0u64, 0u64);
            for i in 0..t.len() {
                let texel = Vec3::new(
                    (i % SLOT) as f32,
                    (i / SLOT % SLOT) as f32,
                    (i / SLOT / SLOT) as f32,
                );
                let world = turned(texel - 0.5 * (SLOT - 1) as f32, turn);
                let sum = if world.dot(sun) > 0.0 { &mut near } else { &mut far };
                *sum += t[i] as u64;
            }
            // (Most of a slot is empty and lit through.)
            assert!(near as f32 > 1.04 * far as f32, "turn {turn}: {near} against {far}");
        }
    }

    #[test]
    fn clouds_vary() {
        // Of a few dozen clouds of one form, hardly two share shape and way round.
        let mut seed = Rng(7);
        let mut seen = std::collections::HashMap::new();
        for _ in 0..240 {
            let s = (seed.next() * 65536.0) as u32 | (((seed.next() * 65536.0) as u32) << 16);
            let way = turn(Form::Mediocris, s, Vec2::X);
            *seen.entry((pick(Form::Mediocris, s), way)).or_insert(0) += 1;
            let (x, z) = stretch(s);
            assert!((x * z - 1.0).abs() < 1e-5 && x.max(z) < 1.3);
        }
        assert_eq!(seen.len(), Form::Mediocris.class().0.shapes * TURNS);
        assert!(seen.values().all(|n| *n < 30), "{seen:?}");
    }

    /// The shapes of a form are not one cloud drawn again: where two stand on each other, a good
    /// part of either is outside the other, whichever way round.
    #[test]
    fn shapes_of_a_form_differ() {
        let l = library();
        // Each column of a slot: how high the body reaches.
        let tops = |slot: usize, turn: usize| -> Vec<f32> {
            let t = l.shape(slot);
            (0..SLOT * SLOT)
                .map(|i| {
                    let c = 0.5 * (SLOT - 1) as f32;
                    let at_ = Vec3::new((i % SLOT) as f32 - c, 0.0, (i / SLOT) as f32 - c);
                    let q = turned(at_, turn) + c;
                    let column = (0..SLOT)
                        .rev()
                        .find(|&y| t[4 * at(q.x.round() as usize, y, q.z.round() as usize)] > 60);
                    column.map_or(0.0, |y| y as f32)
                })
                .collect()
        };
        for class in &CLASSES {
            let first = class.form.class().1;
            for a in first..first + class.shapes {
                for b in a + 1..first + class.shapes {
                    let one = tops(a, 0);
                    for turn in 0..TURNS {
                        let two = tops(b, turn);
                        let both: f32 = one.iter().zip(&two).map(|(x, y)| x.max(*y)).sum();
                        let off: f32 = one.iter().zip(&two).map(|(x, y)| (x - y).abs()).sum();
                        let share = off / both;
                        // (All lenses are smooth ovals, all anvils wide and flat.)
                        let least = match class.form {
                            Form::Lenticular => 0.05,
                            f if f.has_anvil() => 0.12,
                            _ => 0.2,
                        };
                        assert!(share > least, "{:?} {a} and {b}: {share}", class.form);
                    }
                }
            }
        }
    }

    #[test]
    fn anvils_follow_the_wind() {
        let l = library();
        for (wind, turn_) in [(Vec2::X, 0), (Vec2::Y, 1), (Vec2::NEG_X, 2), (Vec2::NEG_Y, 3)] {
            for seed in [0u32, 0x1_0001, 0x2_0002, 0x3_0003] {
                assert_eq!(turn(Form::Capillatus, seed, wind), turn_);
            }
        }
        // More of every anvil lies downwind, along the shape's x.
        for form in [Form::Capillatus, Form::Supercell] {
            let (class, first) = form.class();
            for slot in first..first + class.shapes {
                let t = l.shape(slot);
                let mean: f32 = (SLOT * 25 / 32..SLOT * 28 / 32)
                    .flat_map(|y| (0..SLOT * SLOT).map(move |i| (i % SLOT, y, i / SLOT)))
                    .filter(|&(x, y, z)| t[4 * at(x, y, z)] > 0)
                    .map(|(x, ..)| x as f32 - 0.5 * SLOT as f32)
                    .sum();
                assert!(mean > 0.0, "slot {slot}");
            }
        }
    }

    /// Only the light in use is baked, and all of that.
    #[test]
    fn the_light_in_use_is_baked() {
        start();
        let mut r = Relighter::default();
        let mut used = [false; LIGHTS];
        for k in [3, 50, LIGHTS - 1] {
            used[k] = true;
        }
        let mut lit = [0; LIGHTS];
        let have = |r: &mut Relighter, dir, used: &[bool; LIGHTS]| {
            let t = std::time::Instant::now();
            loop {
                let light = r.update(dir, used).clone();
                let there = |k: usize| light.slots[k].is_some();
                if (0..LIGHTS).filter(|k| used[*k]).all(there) {
                    return light;
                }
                assert!(t.elapsed().as_secs() < 60, "no light");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        let light = have(&mut r, Vec3::Y, &used);
        assert_eq!(light.slots.iter().flatten().count(), 3);
        assert_eq!(light_uploads(&light, &mut lit).len(), 3);
        assert!(light_uploads(&light, &mut lit).is_empty());
        used[7] = true;
        let light = have(&mut r, Vec3::Y, &used);
        let now: Vec<usize> = light_uploads(&light, &mut lit).iter().map(|u| u.0).collect();
        assert_eq!(now, [7]);
    }

    #[test]
    #[ignore = "timing"]
    fn baking_time() {
        let t = std::time::Instant::now();
        let l = Library::bake();
        println!("{SLOTS} shapes: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        for k in 0..LIGHTS {
            std::hint::black_box(l.light(k, Vec3::new(0.5, 0.6, 0.2).normalize()));
        }
        println!("{LIGHTS} slots of light: {:?}", t.elapsed());
    }

    #[test]
    fn distances_never_pass_the_cloud() {
        let l = library();
        for slot in [0, 7, 13, 24, SLOTS - 1] {
            let s = &l.shapes[slot];
            let width = s.cell.x * SLOT as f32;
            let solid: Vec<Vec3> = (0..SLOT * SLOT * SLOT)
                .filter(|i| s.texels[4 * i] > 0)
                .map(|i| {
                    Vec3::new((i % SLOT) as f32, (i / SLOT % SLOT) as f32, (i / SLOT / SLOT) as f32)
                })
                .collect();
            for i in (0..SLOT * SLOT * SLOT).step_by(9973) {
                let p = Vec3::new(
                    (i % SLOT) as f32,
                    (i / SLOT % SLOT) as f32,
                    (i / SLOT / SLOT) as f32,
                );
                let near =
                    solid.iter().map(|q| ((*q - p) * s.cell).length()).fold(f32::MAX, f32::min);
                let stored = s.texels[4 * i + 1] as f32 / 255.0 * width;
                assert!(stored <= near + 1e-4, "slot {slot}: {stored} past {near}");
            }
        }
    }

    #[test]
    fn slots_have_empty_borders_and_a_solid_middle() {
        let l = library();
        for slot in 0..SLOTS {
            let t = l.shape(slot);
            for a in 0..SLOT {
                for b in 0..SLOT {
                    for i in [at(0, a, b), at(SLOT - 1, a, b), at(a, 0, b), at(a, b, SLOT - 1)] {
                        assert_eq!(t[4 * i], 0);
                    }
                }
            }
            // Fully dense somewhere, however flat the cloud.
            let count = |least: u8| t.chunks(4).filter(|c| c[0] >= least).count();
            let (solid, any) = (count(200), count(1));
            assert!(count(255) > 0 && solid > any / 60, "slot {slot}: {solid} solid of {any}");
        }
    }

    #[test]
    fn every_form_has_slots_of_its_own() {
        let mut next = 0;
        for class in &CLASSES {
            assert_eq!(class.form.class().1, next);
            for seed in 0..class.shapes {
                let slot = pick(class.form, seed as u32);
                assert_eq!(slot, next + seed);
                assert_eq!(class_of(slot).form, class.form);
            }
            next += class.shapes;
        }
        assert_eq!(next, SLOTS);
    }

    #[test]
    fn a_leaning_cloud_stays_in_its_box() {
        let lean = Vec2::new(300.0, -200.0);
        let (lo, hi) = slot_box(Form::Congestus, 1000.0, 1800.0, 9, lean);
        let (lo0, hi0) = slot_box(Form::Congestus, 1000.0, 1800.0, 9, Vec2::ZERO);
        assert!((hi - hi0).distance(Vec3::new(300.0, 0.0, 0.0)) < 0.01);
        assert!((lo - lo0).distance(Vec3::new(0.0, 0.0, -200.0)) < 0.01);
        let steps = |lean| distance_scale(Form::Congestus, 1000.0, 1800.0, 9, lean);
        assert!(steps(lean) < steps(Vec2::ZERO));
    }
}
