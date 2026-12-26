//! The air-to-ground radar's ground map (GM, `avionics::Format::Gm`): a beam sweeping left,
//! right and left again across `SCAN_HALF` either side of the nose paints the ground and the
//! ground targets it sees into a ground-stabilised picture, kept until the beam passes again.
//!
//! - Each ray marches out in range bins over the hills and the mountains. Ground hidden behind
//!   nearer ground (the steepest sight line so far) lies in the radar shadow and returns
//!   nothing.
//! - The ground's backscatter goes by the angle the beam meets it at (slopes facing the radar
//!   bright, those turned away dim) and what covers it: water mirrors the beam away, concrete
//!   is dark, woods and above all buildings bright.
//! - Speckle (a few looks of Rayleigh fading, the same until the next pass), a noise floor and
//!   the beam's width (a point smeared across it, wider with the range) make the picture.
//! - Ground targets (sites, ships, vehicles and the theater's buildings) the beam passes and
//!   sees return brightly and are listed (`GroundRadar::returns`) where they were painted: a
//!   moving vehicle's return jumps from one pass to the next.
//!
//! The radar maps while its format is up and not in standby (`AvionicsState::
//! gm_on`); the simulation hears it (`PlayerState::radar`).

use std::collections::VecDeque;

use bevy::math::DVec2;
use bevy::prelude::*;
use stealth_sim::oflags;

use crate::avionics::HsdView;
use crate::canvas::Picture;
use crate::flight::{Aircraft, Player};
use crate::mfd::MfdState;
use crate::world::{WU, WorldPos};

pub struct GroundRadarPlugin;

impl Plugin for GroundRadarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GroundRadar>()
            .add_systems(OnEnter(crate::settings::AppState::Flight), reset)
            .add_systems(
                Update,
                sweep
                    .after(crate::combat::CombatSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// The scan's half width either side of the nose (radians) and its rate (radians per second).
pub const SCAN_HALF: f32 = 60.0 * std::f32::consts::PI / 180.0;
const SCAN_RATE: f32 = 60.0 * std::f32::consts::PI / 180.0;
/// The beam's width (radians): a point return is smeared across it (narrower on the fine
/// radars, their Doppler beam sharpening: `GroundRadar::fine`).
const BEAM: f32 = 2.5 * std::f32::consts::PI / 180.0;
/// Range bins along a ray (times `GroundRadar::fine`).
const BINS: usize = 256;
/// Picture cells along a side, and cells per range (the picture reaches 1.25 ranges round its
/// centre, so the aircraft flies a quarter range before it is moved; both times
/// `GroundRadar::fine`).
const GRID: usize = 320;
const CELLS_PER_RANGE: f64 = 128.0;
/// Rays per cell at the full range: the rays leave no cell out.
const RAY_SPACING: f32 = 0.6;
/// Most rays a frame (a long frame's sweep is cut short; times `GroundRadar::fine`).
const MAX_RAYS: usize = 64;

/// The ground map's resolution factor in an aircraft (`GroundRadar::fine`): cells, range bins
/// and rays this many times as many, the beam this many times narrower. The modern radars (the
/// F-16C's, the F-15E's, the F-22A's and the RAH-66's) 2; the F-35C's 3, its picture a cell a
/// texel in a large portal (the page at scale 4), which a player can enlarge a long way on an
/// MFD5 screen.
pub fn fine_for(kind: crate::aircraft::AircraftKind) -> usize {
    use crate::aircraft::AircraftKind as K;
    match kind {
        K::F35C => 3,
        K::F16 | K::F15E | K::F22 | K::RAH66 | K::Rafale | K::Typhoon => 2,
        _ => 1,
    }
}
/// The display's dynamic range: returns (`backscatter`'s units) from the dimmest
/// shown to the brightest.
const P_MIN: f32 = 0.003;
const P_MAX: f32 = 40.0;
/// The receiver noise (mean, the same units).
const NOISE: f32 = 0.002;
/// How far the gain makes up for the shallower angle the ground is seen at with the range:
/// fully at 1, not at all at 0.
const STC: f32 = 0.6;
/// The flattest the beam is taken to meet the ground (the sine of the grazing angle).
const MIN_GRAZING: f32 = 0.01;

/// A ground target the radar painted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Return {
    /// Where it was painted (metres east, north).
    pub east: f64,
    pub north: f64,
    pub target: RadarTarget,
    /// The pass that painted it.
    sweep: u32,
}

impl Return {
    #[cfg(test)]
    pub fn at(east: f64, north: f64, target: RadarTarget) -> Self {
        Self { east, north, target, sweep: 0 }
    }
}

/// What a return is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RadarTarget {
    /// A world object (site, ship, base or landmark): `Sim::objects` index.
    Object(usize),
    /// A ground unit (air defence gun or vehicle): `Sim::units` index.
    Unit(usize),
    /// A theater tile object at this map point (x east, y south).
    Tile(i32, i32),
}

/// A ground target the beam may paint.
#[derive(Debug, Clone, Copy)]
pub struct Candidate {
    pub east: f64,
    pub north: f64,
    /// Height of its top over the ground (metres).
    pub height: f32,
    /// Its return against open land's square on.
    pub rcs: f32,
    pub target: RadarTarget,
}

/// The ground the radar maps: heights (metres) and cover at points (metres east, north).
pub trait Ground {
    fn height(&self, e: f64, n: f64) -> f32;
    /// What covers the ground at a point, over a resolution cell `r` metres across.
    fn cover(&self, e: f64, n: f64, r: f64) -> crate::scenery::Cover;
    /// What the ground itself is at a point, whatever stands on it.
    fn surface(&self, e: f64, n: f64) -> crate::scenery::Cover {
        self.cover(e, n, 0.0)
    }
}

/// One ray: its bearing and origin, the ground's return per range bin and the targets'.
struct Ray {
    bearing: f32,
    origin: DVec2,
    ground: Vec<f32>,
    targets: Vec<f32>,
}

#[derive(Resource)]
pub struct GroundRadar {
    /// Transmitting.
    pub on: bool,
    /// The beam's azimuth from the nose (radians, right positive) and the way it moves (+1 right).
    pub beam: f32,
    dir: f32,
    /// The next ray's azimuth from the nose.
    next_ray: f32,
    /// Passes so far (a pass is one way across).
    sweeps: u32,
    /// The range (metres) the picture is made for.
    range: f64,
    /// The picture: brightness per cell (0 never painted), north-up, row 0 south, round
    /// `anchor` (metres east, north) in cells `cell` metres across.
    grid: Vec<u8>,
    anchor: DVec2,
    cell: f64,
    /// The last rays (a beam's width of them).
    rays: VecDeque<Ray>,
    pub returns: Vec<Return>,
    /// The theater's tile objects (metres east, north, and their map point), for the theater.
    tiles: Vec<(DVec2, (i32, i32))>,
    tiles_theater: Option<String>,
    /// The synthetic aperture mode's picture, while it is on.
    sar: Option<SarPicture>,
    /// The F-35C's electronically scanned radar: twice as fast a scan, its picture shown a
    /// whole pass at a time (`held`, the last pass done), no beam seen sweeping across it.
    pub whole: bool,
    held: Option<Held>,
    /// The resolution factor (`fine_for`): 1 the older radars' picture.
    fine: usize,
    /// Ground moving target mode: only what moves is painted, the ground's return is dropped.
    gmt: bool,
    /// What the radar's processor last measured of the vehicles and ships.
    motion: std::collections::HashMap<RadarTarget, Motion>,
}

/// A target's last measured place, and the seconds since it last moved (None: it has not).
#[derive(Clone, Copy)]
struct Motion {
    at: DVec2,
    still: Option<f32>,
}

/// A target that has not moved for this long (s) stands still. (A ship's place is known to a
/// map unit, 15.6 m: two seconds of its way.)
const STILL_S: f32 = 4.0;
/// Further than this (m) from one frame to the next is another target in the same slot.
const JUMP_M: f64 = 250.0;

/// The picture as the last whole pass left it: `grid` round `anchor` in cells `cell` across.
struct Held {
    grid: Vec<u8>,
    anchor: DVec2,
    cell: f64,
}

/// The cell of a picture `side` cells across, round `anchor` in cells `cell` metres across, at
/// a point (metres east, north), if it is on the picture.
fn grid_cell(side: usize, anchor: DVec2, cell: f64, e: f64, n: f64) -> Option<usize> {
    let x = ((e - anchor.x) / cell).floor() + (side / 2) as f64;
    let y = ((n - anchor.y) / cell).floor() + (side / 2) as f64;
    let inside = (0.0..side as f64).contains(&x) && (0.0..side as f64).contains(&y);
    inside.then(|| y as usize * side + x as usize)
}

/// The SAR picture's cells a side (two a display pixel).
pub const SAR_CELLS: usize = 280;
/// Samples of the ground between the aircraft and the patch's near edge (what stands there
/// shadows the patch).
const SAR_APPROACH: usize = 24;
/// What stands on the patch is looked at again this often (seconds) while its picture is
/// painted: the world round a patch just placed is still streaming in.
const SAR_SCENE_S: f32 = 0.5;
/// Geometry this far (metres) over the ground stands on it (lower, it is the ground's own:
/// roads, markings); and what the line of sight must clear by to shadow the ground behind.
const SAR_RAISED_M: f32 = 0.6;
const SAR_SHADOW_M: f32 = 0.4;
/// A shadow's far end fades out as the ground comes this far (metres) up to the line of sight.
const SAR_PENUMBRA_M: f32 = 2.5;

/// A SAR patch's place on the ground: its middle (metres east, north), the unit vectors across
/// and up its picture and its side (metres).
#[derive(Debug, Clone, Copy)]
pub struct SarPatch {
    pub centre: DVec2,
    pub right: DVec2,
    pub up: DVec2,
    pub side: f64,
}

/// What stands on a SAR patch as a camera straight above it sees it (`sar_scene`): per cell
/// of the picture the top of the world's geometry there (metres above sea level) and whether
/// it is man-made (buildings, vehicles, aircraft) or grown (trees, rock).
pub struct Overhead {
    top: Vec<f32>,
    made: Vec<bool>,
}

impl Default for Overhead {
    fn default() -> Self {
        Self {
            top: vec![f32::NEG_INFINITY; SAR_CELLS * SAR_CELLS],
            made: vec![false; SAR_CELLS * SAR_CELLS],
        }
    }
}

impl Overhead {
    fn put(&mut self, c: i64, r: i64, h: f32, made: bool) {
        let n = SAR_CELLS as i64;
        if (0..n).contains(&c) && (0..n).contains(&r) {
            let i = (r * n + c) as usize;
            if h > self.top[i] {
                (self.top[i], self.made[i]) = (h, made);
            }
        }
    }

    /// Draws a triangle: its corners in cells across and up the picture and metres above sea
    /// level. Each cell whose middle it covers takes its height there if it is the highest so
    /// far, as do its corners' cells (so that nothing is too small or too thin to show).
    pub fn triangle(&mut self, t: [Vec3; 3], made: bool) {
        let n = SAR_CELLS as f32;
        let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
        if hi.x < 0.0 || hi.y < 0.0 || lo.x >= n || lo.y >= n {
            return;
        }
        for v in t {
            self.put(v.x.floor() as i64, v.y.floor() as i64, v.z, made);
        }
        let (a, b, c) = (t[0].xy(), t[1].xy(), t[2].xy());
        let area = (b - a).perp_dot(c - a);
        if area.abs() < 1e-6 {
            return;
        }
        let cells = |lo: f32, hi: f32| {
            ((lo - 0.5).ceil().max(0.0) as i64, ((hi - 0.5).floor() as i64).min(n as i64 - 1))
        };
        let ((c0, c1), (r0, r1)) = (cells(lo.x, hi.x), cells(lo.y, hi.y));
        for r in r0..=r1 {
            for col in c0..=c1 {
                let q = Vec2::new(col as f32 + 0.5, r as f32 + 0.5);
                let u = (q - a).perp_dot(c - a) / area;
                let v = (b - a).perp_dot(q - a) / area;
                let w = 1.0 - u - v;
                if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                    self.put(col, r, t[0].z * w + t[1].z * u + t[2].z * v, made);
                }
            }
        }
    }
}

/// What a SAR cell shows: the bare ground, or something grown or man-made standing on it.
#[derive(Clone, Copy, PartialEq)]
enum Standing {
    Ground,
    Grown,
    Made,
}

/// The synthetic aperture mode's picture (`avionics::Sar`): a square patch of ground mapped
/// in fine cells as the radar saw it from where the aircraft was when the mode was switched on
/// (the radar's line of sight up the picture). It is made as a picture taken from straight
/// above the patch and lit from the radar: the heights of the ground and of the world's
/// geometry standing on it (`Overhead`: buildings, parked aircraft, vehicles, trees), each
/// cell lit by how its surface faces the radar and by what it is, whatever lies behind
/// something that rises into the line of sight in its shadow. Painted a row at a time from
/// the near edge out, over the seconds its zoom level takes; then the next picture is painted
/// over it the same way.
struct SarPicture {
    /// What it is a picture of: the zoom level, the patch's middle and the bearing up it.
    key: (u8, [u64; 3]),
    patch: SarPatch,
    /// Where the radar was (metres east, north, up).
    eye: DVec2,
    alt: f32,
    /// Open level ground's return at the patch's middle: the picture's mid grey.
    reference: f32,
    /// Seconds painted so far of `seconds`, the rows done (from the near edge).
    elapsed: f32,
    seconds: f32,
    rows: usize,
    /// Brightness per cell (0 not painted yet), row 0 the near edge. Past `rows` they are the
    /// picture before's, if this one is painted over one (`over`).
    cells: Vec<u8>,
    over: bool,
    /// The steepest line of sight so far up each column (the tangent of its elevation):
    /// ground under it is in shadow.
    horizon: Vec<f32>,
    /// What stands on the patch, and the seconds since it was looked at.
    scene: Option<Overhead>,
    scene_age: f32,
    /// The next row's surface (`surface`), worked out for the slopes of the row before.
    ahead: Option<(usize, Vec<(f32, Standing)>)>,
    /// How far the cells of the row before are lit (0 in shadow, 1 lit).
    shade: Vec<f32>,
}

impl SarPicture {
    fn new(
        level: u8,
        centre: DVec2,
        heading: f64,
        eye: DVec2,
        alt: f32,
        ground: &impl Ground,
        before: Option<Vec<u8>>,
    ) -> Self {
        let i = (level.clamp(1, 3) - 1) as usize;
        let side = crate::avionics::SAR_SIDES_M[i];
        let (sin, cos) = heading.sin_cos();
        let (up, right) = (DVec2::new(sin, cos), DVec2::new(cos, -sin));
        let tangent = |p: DVec2| {
            let d = p.distance(eye).max(1.0) as f32;
            (ground.height(p.x, p.y) - alt) / d
        };
        // What stands between the aircraft and each column's foot.
        let horizon = (0..SAR_CELLS)
            .map(|c| {
                let x = ((c as f64 + 0.5) / SAR_CELLS as f64 - 0.5) * side;
                let foot = centre + right * x - up * (side / 2.0);
                (1..SAR_APPROACH)
                    .map(|k| tangent(eye.lerp(foot, k as f64 / SAR_APPROACH as f64)))
                    .fold(f32::MIN, f32::max)
            })
            .collect();
        let t = tangent(centre);
        let grazing = (-t / (1.0 + t * t).sqrt()).max(0.03);
        Self {
            key: sar_key(level, centre, heading),
            patch: SarPatch { centre, right, up, side },
            eye,
            alt,
            reference: backscatter(crate::scenery::Cover::Open, grazing),
            elapsed: 0.0,
            seconds: crate::avionics::SAR_SECONDS[i],
            rows: 0,
            over: before.is_some(),
            cells: before.unwrap_or_else(|| vec![0; SAR_CELLS * SAR_CELLS]),
            horizon,
            scene: None,
            scene_age: 0.0,
            ahead: None,
            shade: Vec::new(),
        }
    }

    /// The patch's point at a column and row (cells from its left and near edges).
    fn point(&self, c: f64, r: f64) -> DVec2 {
        let k = |v: f64| (v / SAR_CELLS as f64 - 0.5) * self.patch.side;
        self.patch.centre + self.patch.right * k(c) + self.patch.up * k(r)
    }

    /// The surface the radar meets along row `r`, at the middles of its cells and of one past
    /// its end: the height (metres) and what it is of.
    fn surface(&self, ground: &impl Ground, r: usize) -> Vec<(f32, Standing)> {
        let row = r.min(SAR_CELLS - 1) * SAR_CELLS;
        (0..=SAR_CELLS)
            .map(|c| {
                let p = self.point(c as f64 + 0.5, r as f64 + 0.5);
                let h = ground.height(p.x, p.y);
                let i = row + c.min(SAR_CELLS - 1);
                match &self.scene {
                    Some(s) if s.top[i] > h + SAR_RAISED_M => {
                        (s.top[i], if s.made[i] { Standing::Made } else { Standing::Grown })
                    }
                    _ => (h, Standing::Ground),
                }
            })
            .collect()
    }

    /// Paints the next row: each cell by its slope towards the radar and what it is of, dark in
    /// the shadow of what stands nearer; the targets on the row as a glint.
    fn paint_row(&mut self, ground: &impl Ground, targets: &[Candidate]) {
        let r = self.rows;
        let cell = self.patch.side / SAR_CELLS as f64;
        let here = match self.ahead.take() {
            Some((row, s)) if row == r => s,
            _ => self.surface(ground, r),
        };
        let next = self.surface(ground, r + 1);
        // How far each cell is lit: not at all well under the line of sight over what stands
        // nearer, fully on it (the shadow's far end fades out over `SAR_PENUMBRA_M`).
        let mut lit = [0.0f32; SAR_CELLS];
        let mut sight = [0.0f32; SAR_CELLS];
        for c in 0..SAR_CELLS {
            let p = self.point(c as f64 + 0.5, r as f64 + 0.5);
            let dist = p.distance(self.eye).max(1.0) as f32;
            let t = (here[c].0 - self.alt) / dist;
            let under = (self.horizon[c] - t) * dist - SAR_SHADOW_M;
            lit[c] = 1.0 - (under / SAR_PENUMBRA_M).clamp(0.0, 1.0);
            sight[c] = t;
            self.horizon[c] = self.horizon[c].max(t);
        }
        // The shadows' edges are soft: across the picture and, with the row before's, up it.
        const BLUR: [f32; 5] = [1.0, 2.0, 3.0, 2.0, 1.0];
        let soft: Vec<f32> = (0..SAR_CELLS)
            .map(|c| {
                let around = BLUR
                    .iter()
                    .enumerate()
                    .map(|(k, w)| w * lit[(c + k).saturating_sub(2).min(SAR_CELLS - 1)]);
                let across = around.sum::<f32>() / 9.0;
                match self.shade.get(c) {
                    Some(before) => across * 0.6 + before * 0.4,
                    None => across,
                }
            })
            .collect();
        for c in 0..SAR_CELLS {
            let p = self.point(c as f64 + 0.5, r as f64 + 0.5);
            let (h, standing) = here[c];
            let t = sight[c];
            // The beam comes down the line of sight (the tangent of its elevation `t`); the
            // surface's normal from its slopes across and up the picture.
            let (sx, sy) = ((here[c + 1].0 - h) / cell as f32, (next[c].0 - h) / cell as f32);
            let norm = (1.0 + t * t).sqrt() * (1.0 + sx * sx + sy * sy).sqrt();
            let incidence = ((sy - t) / norm).clamp(0.0, 1.0);
            let grain = 0.7 + 0.6 * unit(hash(c as u32, r as u32, self.key.0 as u32));
            let power = match standing {
                // Metal and masonry: bright whichever way they face, brightest where a wall
                // or a flank faces the radar (with the ground a corner reflector).
                Standing::Made => self.reference * (2.5 + 60.0 * incidence * incidence),
                _ => backscatter(ground.surface(p.x, p.y), incidence),
            };
            let seen =
                (0.42 + 0.15 * ((power * grain).max(1e-9) / self.reference).ln()).clamp(0.02, 1.0);
            // The receiver's noise: all there is in a shadow, and what the smoothest surfaces
            // (a runway's concrete, still water) barely rise over.
            let noise = unit(hash(r as u32, c as u32, 77));
            let dark = 0.02 + 0.05 * noise;
            let seen = seen.max(0.09 + 0.09 * noise);
            let v = dark + (seen - dark) * soft[c];
            self.cells[r * SAR_CELLS + c] = 1 + (v * 254.0) as u8;
        }
        self.shade = soft;
        // A target glints in its own cell (the rest of it is its shape in the picture).
        for t in targets.iter().filter(|t| !matches!(t.target, RadarTarget::Tile(..))) {
            let d = DVec2::new(t.east, t.north) - self.patch.centre;
            let at = |axis: DVec2| (d.dot(axis) / self.patch.side + 0.5) * SAR_CELLS as f64;
            let (x, y) = (at(self.patch.right).floor(), at(self.patch.up).floor());
            if y == r as f64 && (0.0..SAR_CELLS as f64).contains(&x) {
                let i = r * SAR_CELLS + x as usize;
                // (Not in a shadow.)
                if self.cells[i] > 24 {
                    self.cells[i] = 255;
                }
            }
        }
        self.ahead = Some((r + 1, next));
        self.rows += 1;
    }
}

impl Default for GroundRadar {
    fn default() -> Self {
        Self {
            on: false,
            beam: -SCAN_HALF,
            dir: 1.0,
            next_ray: -SCAN_HALF,
            sweeps: 0,
            range: 0.0,
            grid: vec![0; GRID * GRID],
            anchor: DVec2::ZERO,
            cell: 1.0,
            rays: VecDeque::new(),
            returns: Vec::new(),
            tiles: Vec::new(),
            tiles_theater: None,
            sar: None,
            whole: false,
            held: None,
            fine: 1,
            gmt: false,
            motion: default(),
        }
    }
}

fn sar_key(level: u8, centre: DVec2, heading: f64) -> (u8, [u64; 3]) {
    (level, [centre.x.to_bits(), centre.y.to_bits(), heading.to_bits()])
}

fn reset(mut radar: ResMut<GroundRadar>) {
    *radar = default();
}

impl GroundRadar {
    /// Drops the picture and the returns (off, or a new range).
    fn clear(&mut self) {
        self.grid.fill(0);
        self.rays.clear();
        self.returns.clear();
        self.range = 0.0;
        self.held = None;
    }

    /// Sets the resolution factor (`fine_for`): a new one starts the picture afresh.
    pub fn set_fine(&mut self, fine: usize) {
        let fine = fine.max(1);
        if fine != self.fine {
            self.fine = fine;
            self.clear();
            self.grid = vec![0; self.side() * self.side()];
        }
    }

    /// Switches the ground moving target mode on or off: the other one's picture goes.
    pub fn set_gmt(&mut self, gmt: bool) {
        if gmt != self.gmt {
            self.gmt = gmt;
            self.clear();
        }
    }

    /// Measures the candidates' motion over the last `dt` seconds.
    pub fn track(&mut self, dt: f32, candidates: &[Candidate]) {
        for m in self.motion.values_mut() {
            m.still = m.still.map(|s| s + dt);
        }
        for c in candidates {
            if matches!(c.target, RadarTarget::Tile(..)) {
                continue;
            }
            let at = DVec2::new(c.east, c.north);
            let m = self.motion.entry(c.target).or_insert(Motion { at, still: None });
            let d = m.at.distance(at);
            // (A vehicle creeping counts once it has gone a metre.)
            if d > 1.0 {
                m.at = at;
                m.still = (d < JUMP_M).then_some(0.0);
            }
        }
    }

    /// The target is on the move.
    pub fn moves(&self, target: RadarTarget) -> bool {
        self.motion.get(&target).is_some_and(|m| m.still.is_some_and(|s| s < STILL_S))
    }

    /// Picture cells along a side.
    fn side(&self) -> usize {
        GRID * self.fine
    }

    /// Range bins along a ray.
    fn bins(&self) -> usize {
        BINS * self.fine
    }

    /// The angle between rays.
    fn ray_step(&self) -> f32 {
        RAY_SPACING / (CELLS_PER_RANGE as f32 * self.fine as f32)
    }

    /// Rays per beam width.
    fn beam_rays(&self) -> usize {
        ((BEAM / self.fine as f32 / self.ray_step()).round() as usize).max(1)
    }

    /// Readies the picture for `range` metres round the aircraft at `own`: cleared at a new
    /// range, moved along (keeping what it shows) once the aircraft has flown a quarter range.
    fn place(&mut self, own: DVec2, range: f64) {
        if range != self.range {
            self.clear();
            self.range = range;
            self.cell = range / (CELLS_PER_RANGE * self.fine as f64);
            self.anchor = own;
            return;
        }
        if own.distance(self.anchor) < range * 0.25 {
            return;
        }
        let shift = ((own - self.anchor) / self.cell).round();
        let (dx, dy) = (shift.x as i64, shift.y as i64);
        let side = self.side();
        let mut grid = vec![0; side * side];
        for y in 0..side as i64 {
            for x in 0..side as i64 {
                let (sx, sy) = (x + dx, y + dy);
                if (0..side as i64).contains(&sx) && (0..side as i64).contains(&sy) {
                    grid[(y as usize) * side + x as usize] =
                        self.grid[sy as usize * side + sx as usize];
                }
            }
        }
        self.grid = grid;
        self.anchor += shift * self.cell;
    }

    /// The picture's cell at a point (metres east, north), if it is on the picture.
    fn cell_at(&self, e: f64, n: f64) -> Option<usize> {
        grid_cell(self.side(), self.anchor, self.cell, e, n)
    }

    /// The picture's brightness at a point (metres east, north): 0 dark, 1 the brightest.
    #[cfg(test)]
    pub fn brightness(&self, e: f64, n: f64) -> f32 {
        self.level(e, n) as f32 / 255.0
    }

    /// The picture's brightness at a point as stored: 0 dark, 255 the brightest.
    pub fn level(&self, e: f64, n: f64) -> u8 {
        if self.whole {
            // (Dark until the first pass is done.)
            let Some(h) = &self.held else { return 0 };
            return grid_cell(self.side(), h.anchor, h.cell, e, n).map_or(0, |i| h.grid[i]);
        }
        self.cell_at(e, n).map_or(0, |i| self.grid[i])
    }

    /// One frame of the scan: the beam moves on `dt` seconds' worth, painting the rays it
    /// passes, from the aircraft at `own` (metres east, north), `alt` metres up, heading
    /// `heading` (radians clockwise from north).
    #[allow(clippy::too_many_arguments)]
    pub fn scan(
        &mut self,
        dt: f32,
        own: DVec2,
        alt: f32,
        heading: f32,
        range: f64,
        ground: &(impl Ground + Sync),
        candidates: &[Candidate],
    ) {
        self.on = true;
        self.place(own, range);
        let step = self.ray_step();
        let max_rays = MAX_RAYS * self.fine;
        let rate = if self.whole { 2.0 * SCAN_RATE } else { SCAN_RATE };
        let mut to = self.beam + self.dir * rate * dt;
        if !self.whole {
            self.held = None;
        }
        // The beam's way this frame: the rays it passes (their azimuths), and the scan's edges
        // it turns back at (None).
        let mut steps = Vec::new();
        let mut rays = 0;
        loop {
            // Rays up to where the beam is now, or the scan's edge.
            let edge = SCAN_HALF * self.dir;
            let end = if (to - edge) * self.dir > 0.0 { edge } else { to };
            while (end - self.next_ray) * self.dir >= 0.0 && rays < max_rays {
                steps.push(Some(self.next_ray));
                self.next_ray += step * self.dir;
                rays += 1;
            }
            if end == to || rays >= max_rays {
                break;
            }
            steps.push(None);
            self.dir = -self.dir;
            self.next_ray = edge + step * self.dir;
            to = edge + (edge - to);
        }
        self.beam = to.clamp(-SCAN_HALF, SCAN_HALF);
        // The rays' ground, looked at side by side on the compute threads (the costly part);
        // then their targets painted in order.
        let bearings: Vec<f32> = steps.iter().flatten().map(|az| heading + az).collect();
        let this = &*self;
        let pool = bevy::tasks::ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let chunk = bearings.len().div_ceil(pool.thread_num().max(1)).max(1);
        let grounds = pool.scope(|scope| {
            for part in bearings.chunks(chunk) {
                scope.spawn(async move {
                    part.iter()
                        .map(|&bearing| this.ground_ray(own, alt, bearing, range, ground))
                        .collect::<Vec<_>>()
                });
            }
        });
        let mut grounds = grounds.into_iter().flatten();
        for step in steps {
            if step.is_some() {
                let Some((out, before)) = grounds.next() else { break };
                self.ray(out, &before, alt, range, ground, candidates);
                continue;
            }
            // Back the other way from the edge: a new pass (the one done shown whole).
            if self.whole {
                let (anchor, cell) = (self.anchor, self.cell);
                match &mut self.held {
                    Some(h) => {
                        h.grid.copy_from_slice(&self.grid);
                        (h.anchor, h.cell) = (anchor, cell);
                    }
                    None => self.held = Some(Held { grid: self.grid.clone(), anchor, cell }),
                }
            }
            self.sweeps = self.sweeps.wrapping_add(1);
            self.rays.clear();
        }
        // Returns not seen for two passes are gone (the aircraft turned away from them).
        let sweeps = self.sweeps;
        self.returns.retain(|r| sweeps.wrapping_sub(r.sweep) <= 2);
    }

    /// One ray at `bearing` (radians clockwise from north): the ground's return per range bin,
    /// and the steepest sight line down to the ground before each bin.
    fn ground_ray(
        &self,
        own: DVec2,
        alt: f32,
        bearing: f32,
        range: f64,
        ground: &impl Ground,
    ) -> (Ray, Vec<f32>) {
        let dir = DVec2::new(bearing.sin() as f64, bearing.cos() as f64);
        let bins = self.bins();
        let bin = range / bins as f64;
        let res = bin.max(self.cell);
        let mut out =
            Ray { bearing, origin: own, ground: vec![0.0; bins], targets: vec![0.0; bins] };
        // The ground's height at each bin (its slope along the ray from the bins either side).
        let heights: Vec<f32> = (0..bins)
            .map(|b| {
                let p = own + dir * ((b as f64 + 0.5) * bin);
                ground.height(p.x, p.y)
            })
            .collect();
        // Across the ray (right of it): one sample half a resolution cell aside.
        let (across, s) = (DVec2::new(dir.y, -dir.x), res * 0.5);
        // The steepest sight line down to the ground so far, before each bin.
        let mut sight = f32::NEG_INFINITY;
        let mut before = vec![f32::NEG_INFINITY; bins];
        for (b, slot) in out.ground.iter_mut().enumerate() {
            let d = (b as f64 + 0.5) * bin;
            let p = own + dir * d;
            let h = heights[b];
            let angle = (h - alt).atan2(d as f32);
            before[b] = sight;
            let shadow = angle < sight;
            sight = sight.max(angle);
            // (What stands still has no Doppler: the moving target mode drops it.)
            if shadow || self.gmt {
                continue;
            }
            // The local surface's normal against the way to the radar.
            let (b0, b1) = (b.saturating_sub(1), (b + 1).min(bins - 1));
            let along = (heights[b1] - heights[b0]) / ((b1 - b0) as f64 * bin) as f32;
            let q = p + across * s;
            let side = (ground.height(q.x, q.y) - h) / s as f32;
            let slope = dir.as_vec2() * along + across.as_vec2() * side;
            let normal = Vec3::new(-slope.x, -slope.y, 1.0).normalize();
            let to_radar = Vec3::new(-dir.x as f32 * d as f32, -dir.y as f32 * d as f32, alt - h)
                .normalize_or(Vec3::Z);
            let incidence = normal.dot(to_radar).max(0.0);
            let grazing = to_radar.z.max(MIN_GRAZING);
            *slot = backscatter(ground.cover(p.x, p.y, res), incidence) / grazing.powf(STC);
        }
        (out, before)
    }

    /// Paints a ray (`ground_ray`): the targets in its slice that the ground leaves in sight,
    /// then the picture.
    fn ray(
        &mut self,
        mut out: Ray,
        before: &[f32],
        alt: f32,
        range: f64,
        ground: &impl Ground,
        candidates: &[Candidate],
    ) {
        let (bearing, own) = (out.bearing, out.origin);
        let bins = self.bins();
        let bin = range / bins as f64;
        // The targets in the ray's slice that the ground leaves in sight.
        let step = self.ray_step();
        let mut seen = Vec::new();
        for c in candidates {
            if self.gmt && !self.moves(c.target) {
                continue;
            }
            let v = DVec2::new(c.east, c.north) - own;
            let d = v.length();
            if d >= range || d < bin {
                continue;
            }
            let az = angle_diff(v.x.atan2(v.y) as f32, bearing);
            if az.abs() > step * 0.5 {
                continue;
            }
            let b = ((d / bin) as usize).min(bins - 1);
            let h = ground.height(c.east, c.north) + c.height;
            if (h - alt).atan2(d as f32) < before[b] {
                continue;
            }
            // Glint: a target's return flickers from pass to pass.
            let glint = 0.4 + 1.2 * unit(hash(b as u32, seen.len() as u32, self.sweeps));
            out.targets[b] += c.rcs * glint;
            seen.push(c.target);
            let painted =
                Return { east: c.east, north: c.north, target: c.target, sweep: self.sweeps };
            match self.returns.iter_mut().find(|r| r.target == c.target) {
                Some(r) => *r = painted,
                None => self.returns.push(painted),
            }
        }
        // Returns in the slice not painted again are hidden or gone.
        self.returns.retain(|r| {
            let v = DVec2::new(r.east, r.north) - own;
            let az = angle_diff(v.x.atan2(v.y) as f32, bearing);
            az.abs() > step * 0.5 || v.length() >= range || seen.contains(&r.target)
        });
        self.rays.push_back(out);
        if self.rays.len() >= self.beam_rays() {
            self.paint();
            self.rays.pop_front();
        }
    }

    /// Paints the ray in the middle of the last beam width of them: the ground's return
    /// averaged across the beam, a target's as strong anywhere in it (the beam's width smears
    /// it), then the speckle, the noise and the display's log scale; the bins falling in one
    /// cell of the picture averaged (the later one no longer hides a target in the earlier).
    fn paint(&mut self) {
        let n = self.rays.len();
        let mid = &self.rays[n / 2];
        let (bearing, origin) = (mid.bearing, mid.origin);
        let dir = DVec2::new(bearing.sin() as f64, bearing.cos() as f64);
        let bins = self.bins();
        let bin = self.range / bins as f64;
        let (lo, hi) = (P_MIN.ln(), P_MAX.ln());
        let level = |power: f32| {
            let v = ((power.max(1e-9).ln() - lo) / (hi - lo)).clamp(0.0, 1.0);
            1 + (v * 254.0) as u8
        };
        // The cell being painted: its power summed over its bins so far, and their count.
        let mut run: Option<(usize, f32, u32)> = None;
        for b in 0..bins {
            let mut ground = 0.0;
            let mut target = 0.0f32;
            for (k, r) in self.rays.iter().enumerate() {
                // The beam's shape: full in the middle, half at its edges.
                let off = (k as f32 - (n - 1) as f32 * 0.5).abs() / (n as f32 * 0.5).max(1.0);
                let w = 1.0 - 0.5 * off * off;
                ground += r.ground[b];
                target = target.max(r.targets[b] * w);
            }
            ground /= n as f32;
            let p = origin + dir * ((b as f64 + 0.5) * bin);
            let Some(i) = self.cell_at(p.x, p.y) else { continue };
            if let Some((j, sum, count)) = run.filter(|r| r.0 != i) {
                self.grid[j] = level(sum / count as f32);
                run = None;
            }
            // Speckle and noise by the ground cell, the same until the next pass.
            let (cx, cy) = ((p.x / self.cell).floor() as i64, (p.y / self.cell).floor() as i64);
            let key =
                |k: u32| hash(cx as u32, cy as u32 ^ k.wrapping_mul(0x9E37_79B9), self.sweeps);
            let speckle = -(1..=4).map(|k| unit(key(k)).ln()).sum::<f32>() / 4.0;
            let noise = -unit(key(5)).ln() * NOISE;
            let power = (ground + target) * speckle + noise;
            let (sum, count) = run.map_or((0.0, 0), |r| (r.1, r.2));
            run = Some((i, sum + power, count + 1));
        }
        if let Some((j, sum, count)) = run {
            self.grid[j] = level(sum / count as f32);
        }
    }

    /// One frame of the SAR mode: `sar` is its zoom level, the patch's middle (metres east,
    /// north) and the bearing up its picture; a new one starts its picture as seen from `own`,
    /// `alt` metres up, and the rows its time has come for are painted. A picture that is done
    /// is started again from where the aircraft is now, over the one there is (as is one of
    /// the same patch, or nearly, from another bearing).
    #[allow(clippy::too_many_arguments)]
    pub fn sar_step(
        &mut self,
        dt: f32,
        sar: Option<(u8, DVec2, f64)>,
        own: DVec2,
        alt: f32,
        ground: &impl Ground,
        targets: &[Candidate],
        mut scene: impl FnMut(&SarPatch) -> Option<Overhead>,
    ) {
        let Some((level, centre, heading)) = sar else {
            self.sar = None;
            return;
        };
        let key = sar_key(level, centre, heading);
        if self.sar.as_ref().is_none_or(|s| s.key != key || s.rows == SAR_CELLS) {
            let before = self
                .sar
                .take()
                .filter(|s| {
                    s.key.0 == level
                        && s.patch.centre.distance(centre) < s.patch.side / 4.0
                        && (s.over || s.rows == SAR_CELLS)
                })
                .map(|s| s.cells);
            self.sar = Some(SarPicture::new(level, centre, heading, own, alt, ground, before));
        }
        let Some(s) = self.sar.as_mut() else { return };
        // What stands on the patch, looked at anew now and then: the rows still to paint see
        // what has streamed in since.
        s.scene_age += dt;
        if s.scene.is_none() || s.scene_age >= SAR_SCENE_S {
            if let Some(found) = scene(&s.patch) {
                s.scene = Some(found);
                s.ahead = None;
            }
            s.scene_age = 0.0;
        }
        s.elapsed += dt;
        let due = ((s.elapsed / s.seconds).min(1.0) * SAR_CELLS as f32) as usize;
        while s.rows < due.min(SAR_CELLS) {
            s.paint_row(ground, targets);
        }
    }

    /// How far the SAR picture is painted (0..1, 1 too while it is painted over the one
    /// before; None: no picture).
    pub fn sar_progress(&self) -> Option<f32> {
        self.sar.as_ref().map(|s| if s.over { 1.0 } else { s.rows as f32 / SAR_CELLS as f32 })
    }

    /// The middle of the patch the SAR picture is of (metres east, north).
    pub fn sar_centre(&self) -> Option<DVec2> {
        self.sar.as_ref().map(|s| s.patch.centre)
    }

    /// The SAR picture is done: the next frame starts it again.
    pub fn sar_done(&self) -> bool {
        self.sar.as_ref().is_some_and(|s| s.rows == SAR_CELLS)
    }

    /// Draws the SAR picture through its `view` (the patch's middle at `view.origin`, half
    /// its side `view.radius` display pixels, `scale` texels each) into `pic`: black round it
    /// and where it is not painted yet.
    pub fn draw_sar(&self, view: &HsdView, scale: f32, pic: &mut Picture) {
        for px in pic.rgba.as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 255];
        }
        let Some(s) = self.sar.as_ref().filter(|_| self.on) else { return };
        let ramp = &*RAMP;
        let (o, half) = (view.origin * scale, view.radius * scale);
        let clamp = |v: f32, most: usize| (v.round().max(0.0) as usize).min(most);
        let (x0, x1) = (clamp(o.x - half, pic.w), clamp(o.x + half, pic.w));
        let (y0, y1) = (clamp(o.y - half, pic.h), clamp(o.y + half, pic.h));
        let cell = |v: f32| ((v / (2.0 * half)) * SAR_CELLS as f32) as usize;
        for y in y0..y1 {
            let r = cell(o.y + half - (y as f32 + 0.5)).min(SAR_CELLS - 1);
            if r >= s.rows && !s.over {
                continue;
            }
            for x in x0..x1 {
                let c = cell(x as f32 + 0.5 - (o.x - half)).min(SAR_CELLS - 1);
                let i = (y * pic.w + x) * 4;
                pic.rgba[i..i + 4].copy_from_slice(&ramp[s.cells[r * SAR_CELLS + c] as usize]);
            }
        }
    }

    /// Draws the picture through `view` (display pixels, `scale` texels each) into `pic`, inside
    /// the scope's wedge (`SCAN_HALF` either side of up from `view.origin`, out to
    /// `view.radius`); black outside it.
    pub fn draw(&self, view: &HsdView, scale: f32, pic: &mut Picture) {
        self.draw_in(view, scale, pic, (0, 0, pic.w, pic.h));
    }

    /// [`Self::draw`] into the texels `x0..x1`, `y0..y1` of `pic` (`rect`) only: the zoomed
    /// window's picture over the ground map's.
    pub fn draw_in(
        &self,
        view: &HsdView,
        scale: f32,
        pic: &mut Picture,
        rect: (usize, usize, usize, usize),
    ) {
        let (w, h) = (pic.w, pic.h);
        let (rx0, ry0) = (rect.0.min(w), rect.1.min(h));
        let (rx1, ry1) = (rect.2.clamp(rx0, w), rect.3.clamp(ry0, h));
        if ry0 == ry1 {
            return;
        }
        // The picture is looked up once a block of `k` texels, about a cell (a display pixel
        // on the older radars at every range, half of one on the fine ones), the wedge's edges
        // cut by the texel.
        let k = ((scale / self.fine as f32).round() as usize).max(1);
        // Bands of rows (whole blocks) drawn side by side on the compute threads.
        let pool = bevy::tasks::ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let rows = (ry1 - ry0).div_ceil(pool.thread_num().max(1)).div_ceil(k).max(1) * k;
        let rgba = &mut pic.rgba[ry0 * w * 4..ry1 * w * 4];
        pool.scope(|scope| {
            for (n, band) in rgba.chunks_mut(rows * w * 4).enumerate() {
                let y0 = ry0 + n * rows;
                let y1 = (y0 + rows).min(ry1);
                scope.spawn(async move {
                    self.draw_band(view, scale, k, band, w, (rx0, y0, rx1, y1));
                });
            }
        });
    }

    /// `draw_in`'s rows `y0..y1` (`band`: their texels, `w` a row), the picture looked up a
    /// block of `k` texels at a time.
    fn draw_band(
        &self,
        view: &HsdView,
        scale: f32,
        k: usize,
        band: &mut [u8],
        w: usize,
        (rx0, y0, rx1, y1): (usize, usize, usize, usize),
    ) {
        for y in y0..y1 {
            let at = ((y - y0) * w + rx0) * 4;
            for px in band[at..at + (rx1 - rx0) * 4].as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
        }
        if !self.on {
            return;
        }
        let ramp = &*RAMP;
        let (r2, tan) = ((view.radius * scale).powi(2), SCAN_HALF.tan());
        let o = view.origin * scale;
        // A block's middle in display pixels.
        let mid = |b: usize| (b * k) as f32 / scale + 0.5 * k as f32 / scale;
        let mut row = vec![[0u8, 0, 0, 255]; w.div_ceil(k)];
        // A texel row's span inside the wedge (and the rectangle).
        let span = |y: usize| {
            let up = o.y - (y as f32 + 0.5);
            let half = if up > 0.0 { (up * tan).min((r2 - up * up).max(0.0).sqrt()) } else { 0.0 };
            let x0 = ((o.x - half).floor().max(0.0)) as usize;
            let x1 = ((o.x + half).ceil().min(w as f32)) as usize;
            (x0.max(rx0), x1.min(rx1))
        };
        for y in y0..y1 {
            let up = o.y - (y as f32 + 0.5);
            let (x0, x1) = span(y);
            if y % k == 0 || y == y0 {
                // The blocks' row, as wide as its widest texel row.
                let (b0, b1) = (y..((y / k + 1) * k).min(y1))
                    .map(span)
                    .filter(|(a, b)| a < b)
                    .fold((usize::MAX, 0), |(a, b), (c, d)| (a.min(c), b.max(d)));
                if b0 < b1 {
                    // The world (metres) along the row, in steps of one block.
                    let py = mid(y / k);
                    let at = |c: usize| view.to_world(Vec2::new(mid(c), py)) * WU;
                    let (c0, c1) = (b0 / k, (b1 - 1) / k + 1);
                    let (start, step) = (at(c0), at(c0 + 1) - at(c0));
                    for (c, slot) in row.iter_mut().enumerate().take(c1).skip(c0) {
                        let g = start + step * (c - c0) as f64;
                        *slot = ramp[self.level(g.x, g.y) as usize];
                    }
                }
            }
            for x in x0..x1 {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - o;
                if d.length_squared() > r2 || d.x.abs() > up * tan {
                    continue;
                }
                let i = ((y - y0) * w + x) * 4;
                band[i..i + 4].copy_from_slice(&row[x / k]);
            }
        }
    }
}

/// Backscatter of the ground by its cover and the cosine of the angle the beam meets it at: open
/// land as a Lambert surface (with the square of the cosine, 4 met square on), so slopes facing
/// the radar stand out bright and those turned away dark.
fn backscatter(cover: crate::scenery::Cover, incidence: f32) -> f32 {
    use crate::scenery::Cover::*;
    match cover {
        // Mirrors the beam away but straight down; a little sea clutter.
        Water => 0.0005 + 0.3 * incidence.powi(8),
        Concrete => 0.05 * incidence,
        Open => incidence * incidence * 4.0,
        Forest => 7.0 * incidence * incidence,
        // Walls and roofs make corner reflectors whichever way the beam meets them.
        Built => 4.0 * (0.4 + 0.6 * incidence),
    }
}

static RAMP: std::sync::LazyLock<[[u8; 4]; 256]> = std::sync::LazyLock::new(ramp);

/// The display's colours: a green phosphor from black to near white.
fn ramp() -> [[u8; 4]; 256] {
    let mut out = [[0, 0, 0, 255]; 256];
    for (i, c) in out.iter_mut().enumerate() {
        // Black below a threshold (the noise floor's dimmest speckles), a gamma lifting the
        // mid tones.
        let v = ((i as f32 / 255.0 - 0.06) / 0.94).max(0.0);
        let g = v.powf(1.1);
        *c = [
            (255.0 * 0.55 * v.powf(2.2)) as u8,
            (255.0 * g) as u8,
            (255.0 * 0.45 * v.powf(1.8)) as u8,
            255,
        ];
    }
    out
}

/// The angle from `b` to `a` (radians), in -pi..pi.
pub(crate) fn angle_diff(a: f32, b: f32) -> f32 {
    (a - b + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

pub(crate) fn hash(a: u32, b: u32, c: u32) -> u32 {
    let mut h =
        a.wrapping_mul(0x85EB_CA6B) ^ b.wrapping_mul(0xC2B2_AE35) ^ c.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// A hash as a number in (0, 1].
pub(crate) fn unit(h: u32) -> f32 {
    ((h >> 8) as f32 + 1.0) / (1 << 24) as f32
}

/// The theater's ground for the radar: the hills, the mountains and the scenery's cover.
pub(crate) struct TheaterGround<'a> {
    pub hills: &'a stealth_sim::hills::Hills,
    pub relief: &'a stealth_sim::relief::Relief,
    pub scenery: Option<&'a crate::scenery::Scenery>,
}

/// Metres per map unit, and the theater's side (metres).
const MAP_M: f64 = 15.625;
const THEATER_M: f64 = 0x8000 as f64 * MAP_M;

impl Ground for TheaterGround<'_> {
    fn height(&self, e: f64, n: f64) -> f32 {
        let hill = self.hills.ground_m(e, n);
        let mountain = self.relief.smooth_m(e / MAP_M, (THEATER_M - n) / MAP_M);
        hill.max(mountain)
    }

    fn cover(&self, e: f64, n: f64, r: f64) -> crate::scenery::Cover {
        self.scenery.map_or(crate::scenery::Cover::Open, |s| s.radar_cover(DVec2::new(e, n), r))
    }

    fn surface(&self, e: f64, n: f64) -> crate::scenery::Cover {
        self.scenery.map_or(crate::scenery::Cover::Open, |s| s.radar_surface(DVec2::new(e, n)))
    }
}

/// What a ground unit returns, by its kind.
fn unit_rcs(u: &stealth_sim::aaa::GroundUnit) -> (f32, f32) {
    let rcs = if u.kind.tank() {
        14.0
    } else if u.kind.armour() {
        11.0
    } else if u.kind.battery().is_some() {
        18.0
    } else {
        8.0
    };
    // A wreck returns less.
    if u.destroyed { (rcs * 0.4, 2.0) } else { (rcs, 3.0) }
}

/// The ground targets within `range` metres of `own` (metres east, north).
pub fn candidates(
    sim: &stealth_sim::Sim,
    tiles: &[(DVec2, (i32, i32))],
    own: DVec2,
    range: f64,
) -> Vec<Candidate> {
    let near = |e: f64, n: f64| DVec2::new(e, n).distance_squared(own) < range * range;
    let mut out = Vec::new();
    // Not scratch object 0 (the designated ground point); objects 1 and 2 are the mission's
    // own targets where it places them (a tank column, say), else at 0, 0.
    for (i, o) in sim.objects().iter().enumerate().skip(1) {
        // (A SAM vehicle's radar site is the vehicle, below; a ship is its object.)
        if o.x == 0 && o.y == 0 || sim.object_carried(i) && !sim.object_is_ship(i) {
            continue;
        }
        let (e, n) = (o.x as f64 * MAP_M, (0x8000 - o.y) as f64 * MAP_M);
        if !near(e, n) {
            continue;
        }
        let destroyed = o.flags & oflags::DESTROYED != 0;
        let (rcs, height) = if o.flags & oflags::SHIP != 0 {
            (120.0, 15.0)
        } else if o.flags & oflags::AIRFIELD != 0 {
            (30.0, 10.0)
        } else {
            (24.0, 8.0)
        };
        let rcs = if destroyed { rcs * 0.3 } else { rcs };
        out.push(Candidate { east: e, north: n, height, rcs, target: RadarTarget::Object(i) });
    }
    for (k, u) in sim.units().iter().enumerate() {
        if u.gone || u.kind.ship() {
            continue;
        }
        let [e, n, _] = u.metres();
        if !near(e, n) {
            continue;
        }
        let (rcs, height) = unit_rcs(u);
        out.push(Candidate { east: e, north: n, height, rcs, target: RadarTarget::Unit(k) });
    }
    for &(p, (x, y)) in tiles {
        if near(p.x, p.y) {
            out.push(Candidate {
                east: p.x,
                north: p.y,
                height: 8.0,
                rcs: 16.0,
                target: RadarTarget::Tile(x, y),
            });
        }
    }
    out
}

/// The theater's tile objects (all levels): metres east, north and the map point.
fn tile_objects(theater: &crate::world::Theater) -> Vec<(DVec2, (i32, i32))> {
    use stealth_formats::terrain::LEVEL_UNIT;
    let mut out = Vec::new();
    for lod in 1..=3usize {
        let unit = LEVEL_UNIT[lod] as i64;
        for row in 0..theater.grid.dim(lod) {
            for col in 0..theater.grid.dim(lod) {
                let t = theater.grid.tile(lod, col, row) as usize;
                let Some(objs) = theater.tiles.tiles.get(lod).and_then(|l| l.get(t)) else {
                    continue;
                };
                for o in objs {
                    let east = (col as i64 * 4096 + 2048 + o.x as i64) * unit;
                    let north = (row as i64 * 4096 + 2048 + o.y as i64) * unit;
                    let map = ((east >> 5) as i32, 0x8000 - (north >> 5) as i32);
                    out.push((DVec2::new(east as f64 * WU, north as f64 * WU), map));
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn sweep(
    time: Res<Time>,
    mut state: ResMut<MfdState>,
    settings: Res<crate::settings::Settings>,
    panel: Res<crate::intruder::IntruderPanel>,
    mut radar: ResMut<GroundRadar>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    combat: Option<Res<crate::combat::Combat>>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    contacts: Option<Res<crate::mfd::Contacts>>,
    scene: crate::sar_scene::SarScene,
    mut sites: ResMut<crate::world::StreamSites>,
) {
    let flying = aircraft.single().ok().filter(|(a, _)| !a.on_ground && a.ended.is_none());
    // The A-6's search radar has its own power switch and range knob (`intruder`).
    let intruder = (settings.aircraft == crate::aircraft::AircraftKind::A6
        && panel.search_power == crate::intruder::Power::On)
        .then(|| panel.search_range.miles() as f64 * 1852.0);
    let on = intruder.is_some() || (state.modern && state.av.gm_on());
    let (Some((a, pos)), Some(combat), true) = (flying, combat, on) else {
        if radar.on {
            radar.on = false;
            radar.clear();
        }
        if sites.sar.is_some() {
            sites.sar = None;
        }
        return;
    };
    if let Some(t) = &theater
        && radar.tiles_theater.as_deref() != Some(t.id.as_str())
    {
        radar.tiles = tile_objects(t);
        radar.tiles_theater = Some(t.id.clone());
    }
    let own = DVec2::new(pos.0.x, -pos.0.z);
    let range = intruder.unwrap_or(state.av.gm_range_km() as f64 * 1000.0);
    let hills = theater.as_ref().map(|t| t.hills.clone()).unwrap_or_default();
    let relief = combat.sim.relief();
    let ground = TheaterGround { hills: &hills, relief: &relief, scenery: scenery.as_deref() };
    let found = candidates(&combat.sim, &radar.tiles, own, range);
    let heading = a.euler().0;
    radar.whole = state.av.f35();
    radar.set_fine(fine_for(settings.aircraft));
    // (The A-6 has its own AMTI switch, the F-4E none.)
    radar.set_gmt(state.av.gmt && !state.av.bare && intruder.is_none());
    radar.track(time.delta_secs(), &found);
    radar.scan(time.delta_secs(), own, pos.0.y as f32, heading, range, &ground, &found);
    // The SAR mode: a patch just switched on is placed under the cursor, its picture painted;
    // then it follows the ground lock and the aircraft.
    let lock = contacts.and_then(|c| c.ground_lock).map(|(e, n)| DVec2::new(e, n));
    if state.av.sar.is_some_and(|s| s.at.is_none()) {
        if let Some(wedge) = crate::avionics::gm_view(&state.av, Some((a, pos))) {
            state.av.place_sar(wedge.own, wedge, lock);
        }
    } else if state.av.sar.is_some() {
        let done = radar.sar_done();
        // (Only a new picture is a change to the displays' state.)
        if state.bypass_change_detection().av.follow_sar(own / WU, lock, done) {
            state.set_changed();
        }
    }
    let sar = state.av.sar.and_then(|s| s.at.map(|(c, heading)| (s.level, c * WU, heading)));
    let overhead = |patch: &SarPatch| Some(scene.overhead(patch, &ground));
    radar.sar_step(time.delta_secs(), sar, own, pos.0.y as f32, &ground, &found, overhead);
    // The world streams in round the patch (`sar_scene` rasterises what stands there).
    let site = radar.sar_centre().map(|c| bevy::math::DVec3::new(c.x, 0.0, -c.y));
    if sites.sar != site {
        sites.sar = site;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::Cover;

    /// Flat open land, with an optional ridge running east-west at `ridge` metres north
    /// (`ridge_h` high, 500 m wide), and water north of `water`.
    struct TestGround {
        ridge: Option<(f64, f32)>,
        water: Option<f64>,
    }

    impl Ground for TestGround {
        fn height(&self, _e: f64, n: f64) -> f32 {
            match self.ridge {
                Some((at, h)) if (n - at).abs() < 250.0 => h,
                _ => 0.0,
            }
        }
        fn cover(&self, _e: f64, n: f64, _r: f64) -> Cover {
            match self.water {
                Some(w) if n > w => Cover::Water,
                _ => Cover::Open,
            }
        }
    }

    const RANGE: f64 = 20_000.0;

    /// A full pass (left to right) north from the origin, 1000 m up.
    fn pass(radar: &mut GroundRadar, ground: &TestGround, targets: &[Candidate]) {
        for _ in 0..240 {
            radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, ground, targets);
        }
    }

    fn mean(radar: &GroundRadar, n0: f64, n1: f64) -> f32 {
        let samples: Vec<f32> = (0..40)
            .flat_map(|i| (0..10).map(move |j| (i, j)))
            .map(|(i, j)| {
                let e = -2000.0 + i as f64 * 100.0;
                let n = n0 + (n1 - n0) * j as f64 / 10.0;
                radar.brightness(e, n)
            })
            .collect();
        samples.iter().sum::<f32>() / samples.len() as f32
    }

    #[test]
    fn sweep_turns_at_the_edges() {
        let mut radar = GroundRadar::default();
        let ground = TestGround { ridge: None, water: None };
        let mut dirs = vec![];
        for _ in 0..400 {
            radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, &ground, &[]);
            assert!(radar.beam.abs() <= SCAN_HALF + 1e-4);
            if dirs.last() != Some(&radar.dir) {
                dirs.push(radar.dir);
            }
        }
        // Right, left, right, left over 6.7 s at 60 degrees a second across 120.
        assert!(dirs.len() >= 3, "{dirs:?}");
    }

    /// The moving target mode paints a driving vehicle and nothing of the ground, a parked one
    /// or a town; one that halts drops off the picture.
    #[test]
    fn gmt_shows_only_what_moves() {
        let mut radar = GroundRadar::default();
        radar.set_gmt(true);
        let ground = TestGround { ridge: None, water: None };
        let at = |east: f64, north: f64, target| Candidate {
            east,
            north,
            height: 3.0,
            rcs: 14.0,
            target,
        };
        let mut north = 8000.0;
        let mut run = |radar: &mut GroundRadar, speed: f64| {
            for _ in 0..600 {
                north += speed / 60.0;
                let all = [
                    at(0.0, north, RadarTarget::Unit(1)),
                    at(1500.0, 8000.0, RadarTarget::Unit(2)),
                    at(-1500.0, 8000.0, RadarTarget::Tile(3, 4)),
                ];
                radar.track(1.0 / 60.0, &all);
                radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, &ground, &all);
            }
        };
        run(&mut radar, 10.0);
        let seen: Vec<_> = radar.returns.iter().map(|r| r.target).collect();
        assert_eq!(seen, [RadarTarget::Unit(1)]);
        assert!(mean(&radar, 3000.0, 6000.0) < 0.1);
        run(&mut radar, 0.0);
        assert!(radar.returns.is_empty());
    }

    #[test]
    fn ridge_shadows_the_ground_behind() {
        let mut radar = GroundRadar::default();
        let ground = TestGround { ridge: Some((6000.0, 400.0)), water: None };
        pass(&mut radar, &ground, &[]);
        pass(&mut radar, &ground, &[]);
        let front = mean(&radar, 3000.0, 5500.0);
        let behind = mean(&radar, 7000.0, 9000.0);
        assert!(front > 0.3, "front {front}");
        assert!(behind < front * 0.5, "front {front} behind {behind}");
    }

    /// What stands on the patch shows by its shape: a hangar's wall facing the radar bright,
    /// its roof brighter than the ground, the ground behind it in a shadow as long as the
    /// line of sight is flat; a low heap of the same outline that is not man-made stays dim.
    #[test]
    fn sar_shows_what_stands_on_the_patch() {
        let ground = TestGround { ridge: None, water: None };
        let centre = DVec2::new(0.0, 6000.0);
        // A box 40 m wide, 20 m deep and 10 m high in the patch's middle (400 m a side), in
        // the picture's cells.
        let cell = |m: f32| (m / 400.0 + 0.5) * SAR_CELLS as f32;
        let scene = |made: bool, top: f32| {
            let mut o = Overhead::default();
            let (x0, x1, y0, y1) = (cell(-20.0), cell(20.0), cell(-10.0), cell(10.0));
            let c = |x: f32, y: f32| Vec3::new(x, y, top);
            o.triangle([c(x0, y0), c(x1, y0), c(x1, y1)], made);
            o.triangle([c(x0, y0), c(x1, y1), c(x0, y1)], made);
            o
        };
        let picture = |made: bool, top: f32| {
            let mut radar = GroundRadar::default();
            let sar = Some((3, centre, 0.0));
            radar.sar_step(4.1, sar, DVec2::ZERO, 1000.0, &ground, &[], |_| Some(scene(made, top)));
            radar.sar.unwrap().cells
        };
        let cells = picture(true, 10.0);
        // The middle column by metres north of the patch's middle.
        let at = |cells: &[u8], north: f32| cells[cell(north) as usize * SAR_CELLS + SAR_CELLS / 2];
        let (plain, roof) = (at(&cells, -100.0), at(&cells, 0.0));
        let wall = (-13..-7).map(|n| at(&cells, n as f32)).max().unwrap();
        assert!(wall > 240 && roof > plain + 20 && roof < wall, "{plain} {wall} {roof}");
        // The radar 1000 m up 6 km away: a 10 m wall's shadow is 60 m long.
        let (near, far) = (at(&cells, 40.0), at(&cells, 85.0));
        assert!(near < 25 && far.abs_diff(plain) < 60, "shadow {near}, past it {far}");
        // Beside the box the ground is as anywhere.
        let beside = cells[cell(0.0) as usize * SAR_CELLS + cell(60.0) as usize];
        assert!(beside.abs_diff(plain) < 60, "beside {beside} plain {plain}");
        // Markings on the ground are the ground's; a grown heap is no brighter on top.
        let flat = picture(true, 0.2);
        assert!(at(&flat, 0.0).abs_diff(plain) < 60 && at(&flat, 40.0) > 25);
        let heap = picture(false, 10.0);
        assert!(at(&heap, 0.0).abs_diff(plain) < 60, "heap {}", at(&heap, 0.0));
        assert!(at(&heap, 40.0) < 25);
    }

    /// The SAR picture: painted over its zoom level's seconds from the near edge out, the
    /// ridge's near slope bright and the ground behind it in its shadow, water dark.
    #[test]
    fn sar_paints_the_relief_in_its_time() {
        let ground = TestGround { ridge: Some((6000.0, 400.0)), water: Some(6700.0) };
        let centre = DVec2::new(0.0, 6000.0);
        for (level, seconds) in [(1u8, 1.0f32), (2, 2.0), (3, 4.0)] {
            let mut radar = GroundRadar::default();
            let step = |radar: &mut GroundRadar, dt: f32| {
                radar.sar_step(
                    dt,
                    Some((level, centre, 0.0)),
                    DVec2::ZERO,
                    1000.0,
                    &ground,
                    &[],
                    |_| None,
                );
            };
            step(&mut radar, seconds * 0.5);
            let half = radar.sar_progress().unwrap();
            assert!((half - 0.5).abs() < 0.02, "level {level}: {half}");
            step(&mut radar, seconds * 0.5 + 0.01);
            assert_eq!(radar.sar_progress(), Some(1.0));
        }
        let mut radar = GroundRadar::default();
        radar.sar_step(1.1, Some((1, centre, 0.0)), DVec2::ZERO, 1000.0, &ground, &[], |_| None);
        let s = radar.sar.as_ref().unwrap();
        // Rows by their distance north of the patch's middle (metres), the middle column.
        let at = |north: f64| {
            let r = ((north / s.patch.side + 0.5) * SAR_CELLS as f64) as usize;
            s.cells[r * SAR_CELLS + SAR_CELLS / 2]
        };
        let slope = (-290..-240).map(|n| at(n as f64)).max().unwrap();
        let (plain, shadow, water) = (at(-600.0), at(500.0), at(750.0));
        assert!(slope > plain, "slope {slope} plain {plain}");
        assert!(shadow < plain / 2, "shadow {shadow} plain {plain}");
        assert!(water < plain / 2, "water {water} plain {plain}");
        // Done, it is painted again over itself from where the aircraft is now; a target that
        // has come onto the patch glints in its cell.
        let tank = Candidate {
            east: 100.0,
            north: 5900.0,
            height: 3.0,
            rcs: 8.0,
            target: RadarTarget::Unit(0),
        };
        let mut radar = GroundRadar::default();
        let own = DVec2::new(0.0, 3000.0);
        radar.sar_step(4.1, Some((3, centre, 0.0)), DVec2::ZERO, 1000.0, &ground, &[], |_| None);
        assert!(radar.sar_done());
        assert!(!radar.sar.as_ref().unwrap().cells.contains(&255));
        radar.sar_step(2.0, Some((3, centre, 0.0)), own, 1000.0, &ground, &[tank], |_| None);
        let s = radar.sar.as_ref().unwrap();
        assert_eq!((s.eye, s.rows, radar.sar_progress()), (own, SAR_CELLS / 2, Some(1.0)));
        assert!(s.cells[SAR_CELLS * SAR_CELLS - 1] > 0);
        assert_eq!(s.cells.iter().filter(|&&v| v == 255).count(), 1);
        // Another patch starts another picture; the mode off drops it.
        let mut radar = GroundRadar::default();
        radar.sar_step(1.1, Some((1, centre, 0.0)), DVec2::ZERO, 1000.0, &ground, &[], |_| None);
        radar.sar_step(0.1, Some((2, centre, 0.0)), DVec2::ZERO, 1000.0, &ground, &[], |_| None);
        assert!(radar.sar_progress().unwrap() < 0.1);
        radar.sar_step(0.1, None, DVec2::ZERO, 1000.0, &ground, &[], |_| None);
        assert_eq!(radar.sar_progress(), None);
    }

    #[test]
    fn water_is_darker_than_land() {
        let mut radar = GroundRadar::default();
        let ground = TestGround { ridge: None, water: Some(8000.0) };
        pass(&mut radar, &ground, &[]);
        pass(&mut radar, &ground, &[]);
        let land = mean(&radar, 4000.0, 7000.0);
        let water = mean(&radar, 9000.0, 12000.0);
        assert!(water < land * 0.5, "land {land} water {water}");
    }

    fn vehicle(e: f64, n: f64) -> Candidate {
        Candidate { east: e, north: n, height: 3.0, rcs: 14.0, target: RadarTarget::Unit(7) }
    }

    /// A fine radar (`fine_for`) smears a point target over a narrower arc, in smaller cells.
    #[test]
    fn a_fine_radar_paints_a_point_narrower() {
        // (Over water, only the target shows.)
        let ground = TestGround { ridge: None, water: Some(-1e9) };
        let width = |fine: usize| {
            let mut radar = GroundRadar::default();
            radar.set_fine(fine);
            pass(&mut radar, &ground, &[vehicle(0.0, 4000.0)]);
            assert_eq!(radar.returns.len(), 1);
            (-400..=400).filter(|e| radar.brightness(*e as f64, 4000.0) > 0.5).count()
        };
        let (coarse, fine) = (width(1), width(2));
        assert!(
            fine > 0 && (fine as f32) < coarse as f32 * 0.7,
            "coarse {coarse} m, fine {fine} m"
        );
        assert_eq!(fine_for(crate::aircraft::AircraftKind::F35C), 3);
        assert_eq!(fine_for(crate::aircraft::AircraftKind::F16), 2);
        assert_eq!(fine_for(crate::aircraft::AircraftKind::Tornado), 1);
    }

    #[test]
    fn target_behind_a_hill_is_not_painted() {
        let ground = TestGround { ridge: Some((6000.0, 400.0)), water: None };
        let mut radar = GroundRadar::default();
        pass(&mut radar, &ground, &[vehicle(0.0, 8000.0)]);
        assert!(radar.returns.is_empty());
        let mut radar = GroundRadar::default();
        pass(&mut radar, &ground, &[vehicle(0.0, 4000.0)]);
        assert_eq!(radar.returns.len(), 1);
        assert!(radar.brightness(0.0, 4000.0) > 0.8);
    }

    #[test]
    fn moving_target_jumps_when_the_beam_passes() {
        let ground = TestGround { ridge: None, water: None };
        let mut radar = GroundRadar::default();
        // Due north: the beam (from the left edge) reaches it a second into the pass.
        let at = |n: f64| [vehicle(0.0, n)];
        for _ in 0..30 {
            radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, &ground, &at(5000.0));
        }
        assert!(radar.returns.is_empty(), "the beam is still left of it");
        for _ in 0..40 {
            radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, &ground, &at(5000.0));
        }
        assert_eq!(radar.returns[0].north, 5000.0);
        // It drives on; the return stays where it was painted until the beam comes back.
        for _ in 0..20 {
            radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, &ground, &at(5200.0));
        }
        assert_eq!(radar.returns[0].north, 5000.0);
        for _ in 0..120 {
            radar.scan(1.0 / 60.0, DVec2::ZERO, 1000.0, 0.0, RANGE, &ground, &at(5200.0));
        }
        assert_eq!(radar.returns[0].north, 5200.0);
    }

    /// The zoomed window's picture changes its rectangle only.
    #[test]
    fn draw_in_paints_its_rectangle_only() {
        let mut radar = GroundRadar::default();
        let ground = TestGround { ridge: Some((6000.0, 400.0)), water: None };
        pass(&mut radar, &ground, &[]);
        radar.on = true;
        let size = Vec2::new(160.0, 120.0);
        let view = HsdView::wedge(DVec2::ZERO, 0.0, (RANGE / 1000.0) as f32, size);
        let mut pic = Picture { w: 320, h: 240, rgba: vec![0; 320 * 240 * 4] };
        radar.draw(&view, 2.0, &mut pic);
        let before = pic.rgba.clone();
        let rect = (100, 60, 220, 140);
        let zoomed = view.zoomed(Vec2::new(80.0, 70.0), Vec2::new(80.0, 50.0), 4.0);
        radar.draw_in(&zoomed, 2.0, &mut pic, rect);
        let inside = |i: usize| {
            let (x, y) = ((i / 4) % 320, (i / 4) / 320);
            (rect.0..rect.2).contains(&x) && (rect.1..rect.3).contains(&y)
        };
        let changed: Vec<usize> =
            (0..pic.rgba.len()).filter(|&i| pic.rgba[i] != before[i]).collect();
        assert!(!changed.is_empty());
        assert!(changed.iter().all(|&i| inside(i)));
    }
}
