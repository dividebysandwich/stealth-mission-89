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
pub const COLUMNS: usize = 6;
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
    /// The rest of an anvil, a cloud of its own: a thin sheet blown far away from the tower.
    Anvil,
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
    /// How far the slot's middle stands downwind of the cloud's (cloud radii): an anvil reaches
    /// much farther that way.
    ahead: f32,
}

/// The forms in the order of their slots.
const CLASSES: [Class; 10] = {
    const fn of(form: Form, shapes: usize, height: f32, reach: f32, ahead: f32) -> Class {
        Class { form, shapes, height, reach, ahead }
    }
    [
        of(Form::Humilis, 6, 0.8, 1.3, 0.0),
        of(Form::Mediocris, 7, 1.0, 1.3, 0.0),
        of(Form::Congestus, 9, 1.35, 1.3, 0.0),
        of(Form::Castellanus, 4, 0.42, 1.3, 0.0),
        of(Form::Lenticular, 4, 0.36, 1.3, 0.0),
        of(Form::Fractus, 4, 0.5, 1.3, 0.0),
        of(Form::Calvus, 4, 1.45, 1.3, 0.0),
        of(Form::Capillatus, 4, 1.5, 2.2, 0.6),
        of(Form::Supercell, 2, 1.55, 2.4, 0.7),
        of(Form::Anvil, 4, 0.7, 1.25, 0.0),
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

    /// Storm cells under an anvil.
    pub fn has_anvil(self) -> bool {
        matches!(self, Self::Capillatus | Self::Supercell)
    }

    /// A storm cell (not its anvil).
    pub fn is_storm(self) -> bool {
        self == Self::Calvus || self.has_anvil()
    }

    /// Its shapes are made with the wind blowing along x.
    fn follows_wind(self) -> bool {
        matches!(self, Self::Lenticular | Self::Anvil) || self.has_anvil()
    }

    /// How the noise cuts into it (hull_cloud.wgsl `TEXTURE_*`): billows, hardly at all, to
    /// shreds, in streaks along the wind.
    pub fn texture(self) -> u32 {
        match self {
            Self::Lenticular => 1,
            Self::Fractus => 2,
            Self::Anvil => 3,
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

/// What is left to turn an anvil by after [`turn`], to lie as the wind blows (cosine and sine):
/// it is too long to stand any of four ways round.
pub fn veer(seed: u32, wind: Vec2) -> Vec2 {
    let axis = turned(Vec3::X, turn(Form::Anvil, seed, wind));
    let axis = Vec2::new(axis.x, axis.z);
    let wind = wind.normalize_or(axis);
    Vec2::new(axis.dot(wind), axis.perp_dot(wind))
}

/// How much wider than its radius a cloud is along x and z: about the same area for all. (An
/// anvil lies any way round, as the wind blows.)
pub fn stretch(form: Form, seed: u32) -> (f32, f32) {
    if form == Form::Anvil {
        return (1.0, 1.0);
    }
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
/// stands from over the middle of its base (x and z); an anvil only knows the wind by it.
pub fn slot_box(form: Form, radius: f32, height: f32, seed: u32, lean: Vec2) -> (Vec3, Vec3) {
    let w = radius * form.class().0.reach;
    let (x, z) = stretch(form, seed);
    let m = height * MARGIN_Y;
    let tip = if form == Form::Anvil { Vec2::ZERO } else { lean };
    let (lo, hi) = (tip.min(Vec2::ZERO), tip.max(Vec2::ZERO));
    let at = radius * ahead(form, seed, lean) * Vec2::new(x, z);
    let (lo, hi) = (at + lo, at + hi);
    (Vec3::new(-w * x + lo.x, -m, -w * z + lo.y), Vec3::new(w * x + hi.x, height + m, w * z + hi.y))
}

/// Where the middle of a cloud's anvil stands from its tower's, x and z (cloud radii).
pub fn ahead(form: Form, seed: u32, wind: Vec2) -> Vec2 {
    let at = turned(Vec3::X * form.class().0.ahead, turn(form, seed, wind));
    Vec2::new(at.x, at.z)
}

/// World units per unit of the stored distance: by the way the cloud is squeezed most and
/// leaning, so that rays never step past it.
pub fn distance_scale(form: Form, radius: f32, height: f32, seed: u32, lean: Vec2) -> f32 {
    let class = form.class().0;
    let (x, z) = stretch(form, seed);
    let upright = 2.0 * class.reach * (radius * x.min(z)).min(height / class.height);
    let lean = if form == Form::Anvil { Vec2::ZERO } else { lean };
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

/// Where a storm's tower opens into its anvil, like a trumpet: from half way up it spreads all
/// round, a short way against the wind (which blows along x) and farther with it, to a thick and
/// rounded rim under a gently domed top.
struct Anvil {
    top: f32,
    /// How far it reaches against the wind, with it and to either side.
    back: f32,
    ahead: f32,
    side: f32,
    /// How far down the tower it starts to open, and how thick its rim is.
    throat: f32,
    rim: f32,
    /// Its ragged outline's start.
    wave: f32,
}

impl Anvil {
    /// What of it depends only on where across it is.
    fn column(&self, x: f32, z: f32) -> AnvilColumn {
        // 0 over the tower's middle, 1 at the rim.
        let reach = if x < 0.0 { self.back } else { self.ahead };
        let q = Vec2::new(x / reach, z / self.side).length();
        let a = z.atan2(x);
        let q = q
            * (1.0
                + 0.09 * (2.0 * a + self.wave).sin()
                + 0.06 * (5.0 * a + 2.3 * self.wave).sin()
                + 0.03 * (11.0 * a + 4.1 * self.wave).sin());
        if q >= 1.0 {
            return AnvilColumn::Out((1.0 - q) * self.side);
        }
        // Its middle rises outwards from the tower, its thickness falls; round at the rim.
        let round = (1.0 - q.powi(6)).sqrt();
        let top = self.top - 0.6 * self.rim * q * q;
        let thick = self.rim + (self.throat - self.rim) * (1.0 - q).powf(1.1);
        let middle = top - 0.5 * self.rim;
        let up = middle + 0.5 * self.rim * round;
        let down = middle - (thick - 0.5 * self.rim) * round;
        AnvilColumn::In { up, down, side: (1.0 - q) * self.side }
    }
}

#[derive(Clone, Copy)]
enum AnvilColumn {
    Out(f32),
    In { up: f32, down: f32, side: f32 },
}

impl AnvilColumn {
    fn depth(self, y: f32) -> f32 {
        match self {
            Self::Out(d) => d,
            Self::In { up, down, side } => (1.5 * (up - y)).min(1.2 * (y - down)).min(side),
        }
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
    /// Its uneven outline's start.
    wave: f32,
}

impl Lens {
    /// What of it depends only on where across it is.
    fn column(&self, x: f32, z: f32) -> LensColumn {
        let (ax, az) = (x - self.centre.x, z - self.centre.z);
        let a = az.atan2(ax);
        let uneven = 0.10 * (2.0 * a + self.wave).sin()
            + 0.08 * (3.0 * a + 2.3 * self.wave).sin()
            + 0.04 * (5.0 * a + 4.1 * self.wave).sin();
        let q = Vec2::new(ax / self.half.x, az / self.half.y).length() * (1.04 + uneven);
        if q >= 1.0 {
            return LensColumn::Out((1.0 - q) * self.half.min_element());
        }
        // Thick in the middle, thinning out to the rim.
        let bulge = (1.0 - q * q).powf(1.15);
        LensColumn::In { y: self.centre.y, up: self.up * bulge, down: self.down * bulge }
    }
}

#[derive(Clone, Copy)]
enum LensColumn {
    Out(f32),
    In { y: f32, up: f32, down: f32 },
}

impl LensColumn {
    fn depth(self, py: f32) -> f32 {
        match self {
            Self::Out(d) => d,
            Self::In { y, up, down } => {
                let at = py - y;
                (up - at).min(at + down)
            }
        }
    }
}

/// The far part of an anvil, a sheet of ice blown along x from the tower near its one end
/// (cloud radii): a fan with a flat top, its underside hanging lowest by the tower, ragged and
/// thinning out all round and most at its far end.
struct Sheet {
    top: f32,
    /// How far it hangs down by the tower.
    thick: f32,
    /// Half its width near the tower, and at its widest.
    narrow: f32,
    wide: f32,
    /// Its outline's streamers and the swells of its underside: phases.
    wave: Vec3,
}

impl Sheet {
    fn depth(&self, p: Vec3) -> f32 {
        // 0 at the end against the wind, 1 at the far one.
        let u = 0.5 * (p.x + 1.0);
        let half = self.narrow + (self.wide - self.narrow) * smoothstep(0.0, 0.75, u);
        let v = p.z / half;
        // Streamers: the far end reaches farther here than there.
        let [a, b, c] = self.wave.to_array();
        let comb = 0.55 * (4.3 * p.z + a).sin()
            + 0.3 * (9.7 * p.z + b).sin()
            + 0.15 * (21.0 * p.z + c).sin();
        let end = 0.86 + 0.13 * comb;
        // Blunt against the wind, drawn out with it.
        let back = smoothstep(0.0, 0.2 + 0.25 * v * v, u);
        let far = 1.0 - smoothstep(0.35 * end, end, u);
        let side = 1.0 - smoothstep(0.45, 1.0, v.abs() * (1.0 + 0.1 * (7.0 * p.x + b).sin()));
        let there = back * far * side;
        if there <= 0.0 {
            return -0.5 * (u - end).max(v.abs() - 1.0).max(-u).max(0.02);
        }
        let swell = 0.5 + 0.25 * (5.0 * p.x + c).sin() + 0.25 * (6.3 * p.z + a).sin();
        let hang = (1.0 - 0.72 * smoothstep(0.05, 0.6, u)) * (0.8 + 0.2 * swell);
        let top = self.top - 0.1 * self.thick * (1.0 - there);
        let under = self.top - self.thick * hang * there.powf(0.6);
        1.6 * (top - p.y).min(p.y - under)
    }
}

/// The underside of a heap: about level, where the air condenses, but it hangs down in broad
/// bellies with creases between them and rises towards the edge (cloud radii).
#[derive(Default)]
struct Base {
    /// The creases' ways across it (radians per radius) and where they begin.
    creases: [(Vec2, f32); 3],
    bellies: f32,
    rim: f32,
}

impl Base {
    fn rough(share: f32, rng: &mut Rng) -> Self {
        let crease = |rng: &mut Rng| {
            let way = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
            (way * rng.range(2.2, 5.5), rng.range(0.0, 6.0))
        };
        Self {
            creases: std::array::from_fn(|_| crease(rng)),
            bellies: share * rng.range(0.16, 0.26),
            rim: share * rng.range(0.10, 0.22),
        }
    }

    /// How high it is there.
    fn height(&self, p: Vec3) -> f32 {
        let at = Vec2::new(p.x, p.z);
        // The creases are not straight.
        let sway = Vec2::new((3.1 * p.z + self.creases[0].1).sin(), (2.7 * p.x).sin()) * 0.22;
        let crease = |&(way, from): &(Vec2, f32)| 1.0 - ((at + sway).dot(way) + from).sin().abs();
        let up = self.creases.iter().map(crease).sum::<f32>() / self.creases.len() as f32;
        self.bellies * up + self.rim * smoothstep(0.4, 1.1, at.length())
    }
}

/// What a shape is made of (cloud radii).
#[derive(Default)]
struct Body {
    base: Base,
    lobes: Vec<Lobe>,
    /// Round heads: centre and radius.
    heads: Vec<(Vec3, f32)>,
    anvil: Option<Anvil>,
    lenses: Vec<Lens>,
    sheet: Option<Sheet>,
    /// How much it is stretched upwards, less one.
    stretch: f32,
}

impl Body {
    /// What all the heights over (`x`, `z`) share.
    fn column(&self, x: f32, z: f32, out: &mut Column) {
        out.base = self.base.height(Vec3::new(x, 0.0, z));
        out.heads.clear();
        for &(c, r) in &self.heads {
            // (One this far aside never shows.)
            let reach = r + NEAR;
            let aside = (x - c.x) * (x - c.x) + (z - c.z) * (z - c.z);
            if aside < reach * reach {
                out.heads.push((c, r));
            }
        }
        out.anvil = self.anvil.as_ref().map(|a| a.column(x, z));
        out.lenses.clear();
        out.lenses.extend(self.lenses.iter().map(|l| l.column(x, z)));
    }

    /// About how deep inside the cloud a point of `column` is (cloud radii, negative outside:
    /// how far is only roughly right there).
    fn depth(&self, p: Vec3, column: &Column) -> f32 {
        let p = p / Vec3::new(1.0, 1.0 + self.stretch, 1.0);
        if let Some(s) = &self.sheet {
            return s.depth(p);
        }
        let floor = 1.4 * (p.y - column.base);
        // (Under the base, nothing else can fill it.)
        if floor <= 0.0 && column.anvil.is_none() && self.lenses.is_empty() {
            return floor;
        }
        let mut d = f32::MIN;
        for l in &self.lobes {
            d = smax(d, l.depth(p), 0.1);
        }
        for &(c, r) in &column.heads {
            // Too far to change anything: told without the root.
            let reach = (r - d + 0.06001).min(r + NEAR);
            let away = p.distance_squared(c);
            if reach > 0.0 && away < reach * reach {
                d = smax(d, r - away.sqrt(), 0.06);
            }
        }
        d = d.min(floor);
        if let Some(a) = column.anvil {
            d = smax(d, a.depth(p.y), 0.12);
        }
        for l in &column.lenses {
            d = d.max(l.depth(p.y));
        }
        d
    }

    /// Its middle, half its width and its height.
    fn size(&self) -> (Vec2, Vec2, f32) {
        let lobes = self.lobes.iter().map(|l| (Vec2::new(l.x, l.z), l.r, l.top));
        let heads = self.heads.iter().map(|(c, r)| (Vec2::new(c.x, c.z), *r, c.y + r));
        let (mut lo, mut hi, mut top) = (Vec2::MAX, Vec2::MIN, 0.0f32);
        for (c, r, t) in lobes.chain(heads) {
            (lo, hi, top) = (lo.min(c - r), hi.max(c + r), top.max(t));
        }
        (0.5 * (lo + hi), 0.5 * (hi - lo), top)
    }

    /// Moved and scaled to stand in the middle of its slot, about one radius wide and `h` tall
    /// (never too narrow: it hides what the simulation's round cloud hides).
    fn fitted(mut self, h: f32) -> Self {
        let (middle, half, top) = self.size();
        let wide = WIDE / half.max_element();
        // Along each axis, at least 0.7 radii either way.
        let scale = Vec2::new(wide.max(0.7 / half.x), wide.max(0.7 / half.y));
        for l in &mut self.lobes {
            (l.x, l.z) = ((l.x - middle.x) * scale.x, (l.z - middle.y) * scale.y);
            (l.r, l.base, l.top) = (l.r * wide, l.base * wide, l.top * wide);
        }
        for (c, r) in &mut self.heads {
            let at = (Vec2::new(c.x, c.z) - middle) * scale;
            *r *= wide;
            *c = Vec3::new(at.x, c.y * wide, at.y);
        }
        self.stretch = 0.98 * h / (top * wide) - 1.0;
        self
    }
}

/// How far outside a head it still bears on the shape (cloud radii).
const NEAR: f32 = 0.5;

#[derive(Default)]
struct Column {
    base: f32,
    heads: Vec<(Vec3, f32)>,
    anvil: Option<AnvilColumn>,
    lenses: Vec<LensColumn>,
}

/// Half a body's width (cloud radii): the noise takes some of it.
const WIDE: f32 = 1.1;

/// A body `h` tall once it is as wide as its slot wants it, its heads left round: grown once to
/// see how wide it comes out, and again as tall as that takes.
fn to_scale(h: f32, rng: &mut Rng, grow: impl Fn(f32, &mut Rng) -> Body) -> Body {
    let start = rng.0;
    let mut tall = h;
    for _ in 0..2 {
        rng.0 = start;
        tall = h * grow(tall, rng).size().1.max_element() / WIDE;
    }
    rng.0 = start;
    grow(tall, rng).fitted(h)
}

/// Cloud heaped up by one updraught (cloud radii): round heads piled on each other, broad at the
/// foot, fewer and smaller towards the top, buds all over them.
struct Pile {
    at: Vec2,
    /// Its radius at the foot and at the top.
    foot: f32,
    head: f32,
    top: f32,
    /// How far its top stands from over its foot.
    lean: Vec2,
}

impl Pile {
    fn heap(&self, out: &mut Body, rng: &mut Rng) {
        use std::f32::consts::TAU;
        let mut wander = Vec2::ZERO;
        // Fullest a little over its base.
        let mut y = self.foot.min(self.top) * rng.range(0.15, 0.4);
        loop {
            let f = (y / self.top).min(1.0);
            let r = self.foot + (self.head - self.foot) * f;
            let r = r.min(0.8 * self.top);
            let last = y + r >= 0.97 * self.top;
            let y_here = if last { self.top - r } else { y };
            let at = self.at + self.lean * f + wander;
            out.heads.push((Vec3::new(at.x, y_here, at.y), r));
            // Buds round it: no two alike, the lower ones broader than high.
            let n = rng.whole((5, 8));
            let turn = rng.range(0.0, TAU);
            for i in 0..n {
                let a = turn + (i as f32 + rng.range(-0.35, 0.35)) * TAU / n as f32;
                let bud = r * rng.range(0.32, 0.6);
                let out_to = Vec2::from_angle(a) * (r * rng.range(0.92, 1.12) - 0.35 * bud);
                let up = y_here + r * rng.range(-0.25, 0.5);
                let up = up.min(self.top - 0.9 * bud);
                out.heads.push((Vec3::new(at.x + out_to.x, up, at.y + out_to.y), bud));
            }
            if last {
                // The crown: small heads over the top one.
                for i in 0..rng.whole((4, 7)) {
                    let a = Vec2::from_angle(turn + i as f32 * 2.4) * r * rng.range(0.2, 0.75);
                    let bud = r * rng.range(0.26, 0.46);
                    let up = y_here + (r * r - a.length_squared()).max(0.0).sqrt() - 0.45 * bud;
                    let up = up.min(self.top - 0.8 * bud);
                    out.heads.push((Vec3::new(at.x + a.x, up, at.y + a.y), bud));
                }
                return;
            }
            y += r * rng.range(0.55, 0.8);
            wander += Vec2::from_angle(rng.range(0.0, TAU)) * r * rng.range(0.0, 0.22);
        }
    }
}

/// How the heaps of a form grow.
struct Habit {
    /// Updraughts side by side: at least and at most.
    piles: (usize, usize),
    /// The radius of the strongest one's foot, and its head's over it.
    foot: (f32, f32),
    head: (f32, f32),
    /// How high the others grow next to it (shares of its height).
    others: (f32, f32),
    /// Low heaps along the edge of the base.
    skirt: (usize, usize),
}

/// A cumulus grown from updraughts set down at random: the strongest near the middle, the others
/// against its sides and lower the farther off, low heaps round the edge. Nothing else is given,
/// so no two are laid out alike.
fn grow(h: f32, habit: &Habit, rng: &mut Rng) -> Body {
    use std::f32::consts::TAU;
    let mut out = Body::default();
    let axis = rng.range(0.0, TAU);
    // Between a bunch and a row; most slope down to one side.
    let row = rng.next();
    let one_side = rng.next() < 0.65;
    let foot = rng.range(habit.foot.0, habit.foot.1);
    let lean = Vec2::from_angle(rng.range(0.0, TAU)) * rng.range(0.0, 0.12) * h;
    let main = Pile {
        at: Vec2::ZERO,
        foot,
        head: foot * rng.range(habit.head.0, habit.head.1),
        top: h,
        lean,
    };
    main.heap(&mut out, rng);
    let n = rng.whole(habit.piles) - 1;
    let mut feet = vec![(main.at, main.foot)];
    for i in 0..n {
        // Against one there already.
        let (from, wide) = feet[(rng.next() * feet.len() as f32) as usize % feet.len()];
        let along = axis + if i % 2 == 0 || one_side { 0.0 } else { std::f32::consts::PI };
        let round = rng.range(-1.0, 1.0) * TAU * 0.5 * (1.0 - 0.75 * row);
        let foot = foot * rng.range(0.55, 0.9);
        let at = from + Vec2::from_angle(along + round) * (0.55 * wide + 0.5 * foot);
        let away = (at.length() / 1.2).min(1.0);
        let top = h * rng.range(habit.others.0, habit.others.1) * (1.0 - 0.4 * away);
        let top = top.max(0.8 * foot).min(0.96 * h);
        let head = foot * rng.range(habit.head.0, habit.head.1);
        Pile { at, foot, head, top, lean: lean * top / h }.heap(&mut out, rng);
        feet.push((at, foot));
    }
    for _ in 0..rng.whole(habit.skirt) {
        let (from, wide) = feet[(rng.next() * feet.len() as f32) as usize % feet.len()];
        let r = foot * rng.range(0.28, 0.5);
        let at = from + Vec2::from_angle(rng.range(0.0, TAU)) * (wide + 0.25 * r);
        let top = r * rng.range(0.8, 1.2);
        Pile { at, foot: r, head: 0.7 * r, top, lean: Vec2::ZERO }.heap(&mut out, rng);
    }
    out
}

/// A long low bank along x with turrets on it, as wide as they stand out of it: one or two high
/// ones, the others lower, most of them on one part of the bank.
fn castellanus(h: f32, rng: &mut Rng) -> Body {
    let mut out = Body::default();
    let bend = rng.range(-0.3, 0.3);
    let row = |t: f32| Vec2::new(t, bend * (t * t - 0.4));
    let n = 9;
    for i in 0..n {
        let t = 2.0 * (i as f32 + rng.range(-0.25, 0.25)) / (n - 1) as f32 - 1.0;
        // Tapering off at both ends.
        let foot = rng.range(0.2, 0.3) * (1.0 - 0.45 * t * t);
        let top = h * rng.range(0.36, 0.52) * (1.0 - 0.3 * t * t);
        let at = row(t) + Vec2::new(0.0, rng.range(-0.08, 0.08));
        Pile { at, foot, head: 0.8 * foot, top, lean: Vec2::ZERO }.heap(&mut out, rng);
    }
    let lean = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * 0.12 * h;
    let mut t = rng.range(-0.95, -0.3);
    for i in 0..rng.whole((5, 9)) {
        let rise = h * if i % 4 == 1 { rng.range(0.46, 0.55) } else { rng.range(0.15, 0.36) };
        let foot = 0.5 * rise * rng.range(1.0, 1.5);
        t += foot * rng.range(1.2, 2.4);
        if t > 0.95 {
            break;
        }
        let at = row(t) + Vec2::new(0.0, rng.range(-0.06, 0.06));
        let top = 0.45 * h + rise;
        Pile { at, foot, head: foot * rng.range(0.8, 1.0), top, lean }.heap(&mut out, rng);
        t += foot;
    }
    out.fitted(h)
}

/// One to four smooth lenses in a pile, the widest on top.
fn lenticular(h: f32, rng: &mut Rng) -> Body {
    let n = rng.whole((1, 4));
    let thick = 0.94 * h / (0.4 + 0.6 * n as f32);
    let half = Vec2::new(rng.range(0.46, 0.62), rng.range(0.98, 1.15));
    let mut share = 1.0;
    let lenses = (0..n)
        .map(|i| {
            let y = 0.97 * h - thick * (0.66 + 0.6 * i as f32);
            let centre = Vec3::new(rng.range(-0.1, 0.1), y, rng.range(-0.08, 0.08));
            let (up, down) = (0.66 * thick, 0.34 * thick);
            let wave = rng.range(0.0, std::f32::consts::TAU);
            let lens = Lens { centre, half: half * share, up, down, wave };
            share *= rng.range(0.66, 0.82);
            lens
        })
        .collect();
    Body { lenses, ..Body::default() }
}

/// Shreds drawn out one way, ragged and hardly holding together.
fn fractus(h: f32, rng: &mut Rng) -> Body {
    let mut out = Body::default();
    let axis = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
    for _ in 0..rng.whole((3, 5)) {
        let middle = axis * rng.range(-0.55, 0.55) + axis.perp() * rng.range(-0.4, 0.4);
        let way = Vec2::from_angle(rng.range(-0.5, 0.5)).rotate(axis) * rng.range(0.3, 0.6);
        let (y, tilt) = (h * rng.range(0.3, 0.6), h * rng.range(-0.25, 0.25));
        let r = rng.range(0.13, 0.22);
        // Thinning out towards both ends.
        for i in 0..7 {
            let t = i as f32 / 3.0 - 1.0 + rng.range(-0.1, 0.1);
            let at = middle + way * t + axis.perp() * rng.range(-0.08, 0.08);
            let r = r * (1.0 - 0.6 * t * t) * rng.range(0.6, 1.0);
            out.heads.push((Vec3::new(at.x, (y + tilt * t).max(0.8 * r), at.y), r));
        }
    }
    out.fitted(h)
}

/// A storm: several updraughts grown together into a mass wider than tall, a giant's one mighty
/// one with a few beside it, a line of lower ones on the side away from the wind (which blows
/// along x), and the anvil of a grown one.
fn storm(form: Form, h: f32, rng: &mut Rng) -> Body {
    use std::f32::consts::{PI, TAU};
    let giant = form == Form::Supercell;
    let mut out = Body::default();
    let foot = match form {
        Form::Supercell => rng.range(0.7, 0.8),
        Form::Capillatus => rng.range(0.58, 0.7),
        _ => rng.range(0.5, 0.6),
    };
    // One with its anvil keeps its breadth up to it, one without ends in a dome.
    let (top, head) = match form.has_anvil() {
        true => (0.95 * h, foot * rng.range(0.95, 1.1)),
        false => (0.98 * h, foot * rng.range(0.68, 0.85)),
    };
    // Blown over a little, the more the higher.
    let lean = Vec2::from_angle(rng.range(-0.5, 0.5)) * rng.range(0.03, 0.08) * h;
    Pile { at: Vec2::ZERO, foot, head, top, lean }.heap(&mut out, rng);
    // Others beside it, not as high.
    let turn = rng.range(0.0, TAU);
    let n = rng.whole(if giant { (3, 4) } else { (4, 6) });
    for i in 0..n {
        let a = turn + (i as f32 + rng.range(-0.25, 0.25)) * TAU / n as f32;
        let r = foot * rng.range(0.5, 0.75);
        let at = Vec2::from_angle(a) * (0.85 * foot + 0.4 * r);
        // (Without an anvil over them they rise unevenly, some about as high as the first.)
        let top = h * if form.has_anvil() { rng.range(0.4, 0.85) } else { rng.range(0.5, 0.95) };
        let pile = Pile { at, foot: r, head: r * rng.range(0.45, 0.7), top, lean: lean * top / h };
        pile.heap(&mut out, rng);
    }
    // The flanking line, lower and lower.
    let line = PI + rng.range(-1.1, 1.1);
    let n = rng.whole(if giant { (4, 6) } else { (2, 4) });
    let mut away = foot;
    for i in 0..n {
        let share = (i + 1) as f32 / (n + 1) as f32;
        let r = rng.range(0.24, 0.36) * (1.0 - 0.35 * share);
        let at = Vec2::from_angle(line + rng.range(-0.25, 0.25)) * away;
        let top = h * (0.55 - 0.42 * share) * rng.range(0.8, 1.15);
        let top = top.max(r);
        Pile { at, foot: r, head: 0.6 * r, top, lean: lean * top / h }.heap(&mut out, rng);
        away += 0.75 * r;
    }
    if form.has_anvil() {
        // The updraught shoots through its top.
        for _ in 0..rng.whole((2, 4)) {
            let at = lean + Vec2::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3)) * foot;
            let r = foot * rng.range(0.28, 0.45);
            out.heads.push((Vec3::new(at.x, 0.99 * h - r, at.y), r));
        }
        // (The far part of the anvil is a cloud of its own: [`Form::Anvil`].)
        let wider = if giant { 1.1 } else { 1.0 };
        let anvil = Anvil {
            top: 0.965 * h,
            // (Hardly past the tower against the wind and little to the sides: one that stands
            // out as far all round is a mushroom, which few storms look like.)
            back: wider * rng.range(0.9, 1.12),
            ahead: wider * rng.range(1.8, 2.3),
            side: wider * rng.range(1.12, 1.4),
            throat: h * rng.range(0.62, 0.76),
            rim: h * rng.range(0.13, 0.2),
            wave: rng.range(0.0, TAU),
        };
        // Bulging all along its rim, most against the wind, and hanging down in places.
        let n = rng.whole((26, 36));
        for i in 0..n {
            let a = i as f32 * 2.4 + rng.range(-0.4, 0.4);
            let reach = if a.cos() < 0.0 { anvil.back } else { anvil.ahead };
            let q = rng.range(0.55, 1.0);
            let r = anvil.rim * rng.range(0.35, 0.75) * if a.cos() < 0.0 { 1.0 } else { 0.8 };
            let y = anvil.top - anvil.rim * (0.6 * q * q + rng.range(0.4, 0.9));
            let at = Vec3::new(a.cos() * reach * q, y.min(0.99 * h - r), a.sin() * anvil.side * q);
            out.heads.push((at, r));
        }
        out.anvil = Some(anvil);
    }
    out
}

/// The sheet of an anvil.
fn sheet(h: f32, rng: &mut Rng) -> Body {
    use std::f32::consts::TAU;
    let sheet = Sheet {
        top: 0.97 * h,
        thick: 0.95 * h,
        narrow: rng.range(0.3, 0.4),
        wide: rng.range(0.5, 0.7),
        wave: Vec3::new(rng.range(0.0, TAU), rng.range(0.0, TAU), rng.range(0.0, TAU)),
    };
    Body { sheet: Some(sheet), ..Body::default() }
}

/// What the shape of a slot is made of.
fn body_of(form: Form, h: f32, rng: &mut Rng) -> Body {
    let heap = |piles, foot, head, others, skirt, rng: &mut Rng| {
        let habit = Habit { piles, foot, head, others, skirt };
        to_scale(h, rng, |h, rng| grow(h, &habit, rng))
    };
    let body = match form {
        Form::Humilis => heap((3, 7), (0.4, 0.6), (0.8, 1.0), (0.6, 1.1), (1, 4), rng),
        Form::Mediocris => heap((3, 6), (0.5, 0.7), (0.72, 0.95), (0.5, 1.05), (1, 4), rng),
        Form::Congestus => heap((3, 6), (0.62, 0.8), (0.72, 0.98), (0.5, 1.05), (2, 4), rng),
        Form::Castellanus => castellanus(h, rng),
        Form::Lenticular => lenticular(h, rng),
        Form::Fractus => fractus(h, rng),
        Form::Calvus | Form::Capillatus | Form::Supercell => storm(form, h, rng),
        Form::Anvil => sheet(h, rng),
    };
    let rough = match form {
        Form::Humilis => 0.45,
        Form::Mediocris => 0.75,
        Form::Congestus => 1.0,
        Form::Castellanus => 0.3,
        Form::Calvus | Form::Capillatus | Form::Supercell => 0.6,
        Form::Lenticular | Form::Fractus | Form::Anvil => return body,
    };
    Body { base: Base::rough(rough, rng), ..body }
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
        let &Class { form, height: h, reach, ahead, .. } = class_of(slot);
        let mut rng = Rng(0x9E37_79B9 ^ (slot as u32 + 1).wrapping_mul(0x85EB_CA6B));
        for _ in 0..4 {
            rng.next();
        }
        let shape = body_of(form, h, &mut rng);
        let low = -MARGIN_Y * h;
        let n = SLOT as f32;
        let cell = Vec3::new(2.0 * reach / n, h * (1.0 + 2.0 * MARGIN_Y) / n, 2.0 * reach / n);
        let mut body = vec![f32::MIN; SLOT * SLOT * SLOT];
        let mut column = Column::default();
        // The outermost texels stay empty: nothing bleeds into the next slot.
        for z in 1..SLOT - 1 {
            for x in 1..SLOT - 1 {
                let point = |y: usize| {
                    let c = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * cell;
                    c + Vec3::new(ahead - reach, low, -reach)
                };
                let p = point(0);
                shape.column(p.x, p.z, &mut column);
                for y in 1..SLOT - 1 {
                    body[at(x, y, z)] = shape.depth(point(y), &column);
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
                // (Most see the open sky.)
                *s += if d == 0.0 { weight } else { weight * (-SKY_K * d).exp() };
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
        // The squared distance so many texels along this axis.
        let apart: [f32; SLOT] = std::array::from_fn(|n| (n as f32 * step).powi(2));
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
                if line.iter().all(|&v| v >= FAR) {
                    continue;
                }
                for k in 0..SLOT {
                    // Outwards from the texel, until no farther one can be nearer.
                    let mut best = line[k];
                    for n in 1..SLOT {
                        if apart[n] >= best {
                            break;
                        }
                        if n <= k {
                            best = best.min(line[k - n] + apart[n]);
                        }
                        if k + n < SLOT {
                            best = best.min(line[k + n] + apart[n]);
                        }
                    }
                    d[i(k)] = best;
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
    // Steps through the texels along the three axes.
    let stride = [1, SLOT, SLOT * SLOT];
    let (ss, su, sw) = (stride[axis], stride[ua], stride[va]);
    // Where across the slice before each ray came from: the texel there and how far past it.
    let came = |by: f32| -> [(isize, f32); SLOT] {
        std::array::from_fn(|u| {
            let p = u as f32 + by;
            (p.floor() as isize, p - p.floor())
        })
    };
    let (along_u, along_w) = (came(du), came(dv));
    let last = SLOT as isize - 1;
    for k in 1..SLOT {
        let (s, from) = if v[axis] > 0.0 { (SLOT - 1 - k, SLOT - k) } else { (k, k - 1) };
        for (w, &(fw, tw)) in along_w.iter().enumerate() {
            for (u, &(fu, tu)) in along_u.iter().enumerate() {
                let mut depth = 0.0;
                let mut dense = 0.0;
                for (ou, ow, share) in [
                    (0, 0, (1.0 - tu) * (1.0 - tw)),
                    (1, 0, tu * (1.0 - tw)),
                    (0, 1, (1.0 - tu) * tw),
                    (1, 1, tu * tw),
                ] {
                    let (cu, cw) = (fu + ou, fw + ow);
                    if (0..=last).contains(&cu) && (0..=last).contains(&cw) {
                        let j = from * ss + cu as usize * su + cw as usize * sw;
                        depth += share * out[j];
                        dense += share * density[j];
                    }
                }
                let j = s * ss + u * su + w * sw;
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
            // (An anvil hangs in the upper part of its box.)
            let y = if class_of(slot).form == Form::Anvil { 3 * SLOT / 4 } else { SLOT / 3 };
            let row: Vec<u8> = (0..SLOT).map(|x| t[at(x, y, mid)]).collect();
            assert_eq!(row[SLOT - 1], 255, "slot {slot}: lit at the sun's side");
            assert!(row.windows(2).all(|w| w[0] <= w[1]), "slot {slot}: {row:?}");
            // Some have a gap in the middle.
            let behind = (0..SLOT).map(|z| t[at(0, y, z)]).min().unwrap();
            // (A lens is thin along the wind.)
            let most = if class_of(slot).form == Form::Lenticular { 110 } else { 90 };
            assert!(behind < most, "slot {slot}: dark behind, {behind}");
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
            let (x, z) = stretch(Form::Mediocris, s);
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
                            Form::Lenticular | Form::Anvil => 0.05,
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
        // More of every anvil lies downwind of its tower, along the shape's x.
        for form in [Form::Capillatus, Form::Supercell] {
            let (class, first) = form.class();
            let tower = SLOT as f32 * (0.5 - 0.5 * class.ahead / class.reach);
            for slot in first..first + class.shapes {
                let t = l.shape(slot);
                let mean: f32 = (SLOT * 25 / 32..SLOT * 28 / 32)
                    .flat_map(|y| (0..SLOT * SLOT).map(move |i| (i % SLOT, y, i / SLOT)))
                    .filter(|&(x, y, z)| t[4 * at(x, y, z)] > 0)
                    .map(|(x, ..)| x as f32 - tower)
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
