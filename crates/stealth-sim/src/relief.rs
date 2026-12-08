//! A theater's relief: the highest ground (mountains, hills) in each 2 km cell. The simulation's
//! world is otherwise a flat plane with objects on it; the AI's aircraft keep clear of the
//! mountains with it. Made from the theater models by the game (`--write-relief`) and kept in
//! `assets/theaters/<code>.relief`: `DIM` x `DIM` bytes, row 0 at the north edge, the height
//! in `STEP_M` metre steps (rounded up). After them, for every cell that is not flat (in the
//! same order), the mountains' surface itself: `SUB` x `SUB` heights (little-endian u16,
//! metres) sampled at the centres of its sub-cells, row 0 north; shells and missiles fly into
//! it.

use std::sync::Arc;

use stealth_formats::Span;

/// Cells per side of a classic (512 km) theater; a larger one has as many per 512 km.
pub const DIM: usize = 256;
/// Metres per height step.
pub const STEP_M: f64 = 32.0;
/// Map units (y south) per cell side: the theater is 0x8000 map units across.
const CELL_MAP: i32 = 0x8000 / DIM as i32;
/// Metres per altitude unit.
const WU_M: f64 = 512_000.0 / 1_048_576.0;
/// Fine samples per cell side (125 m apart) of the mountains' surface.
pub const SUB: usize = 16;
/// Map units per fine sample.
const FINE_MAP: f64 = CELL_MAP as f64 / SUB as f64;
/// Metres per map unit.
const MAP_M: f64 = 15.625;

#[derive(Default)]
struct Cells {
    /// The theater's size: `span.cells(DIM)` cells a side.
    span: Span,
    /// The highest ground per cell in `STEP_M` steps.
    coarse: Vec<u8>,
    /// Per cell: 1 + its block in `fine`, 0 for none.
    block: Vec<u32>,
    /// `SUB` x `SUB` heights (metres) per block.
    fine: Vec<u16>,
}

#[derive(Clone, Default)]
pub struct Relief(Arc<Cells>);

impl std::fmt::Debug for Relief {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Relief({} cells, {} fine)", self.0.coarse.len(), self.0.fine.len() / (SUB * SUB))
    }
}

impl Relief {
    /// A relief file's contents (None if it is not one). A file without the fine surface (or
    /// a damaged one) keeps the cells only.
    pub fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        Self::from_bytes_of(bytes, Span::CLASSIC)
    }

    /// As [`Self::from_bytes`], for a theater of this size.
    pub fn from_bytes_of(mut bytes: Vec<u8>, span: Span) -> Option<Self> {
        let cells = span.cells(DIM).pow(2);
        if bytes.len() < cells {
            return None;
        }
        let rest = bytes.split_off(cells);
        let raised = bytes.iter().filter(|&&b| b != 0).count();
        if rest.len() != raised * SUB * SUB * 2 {
            return Some(Self(Arc::new(Cells { span, coarse: bytes, ..Default::default() })));
        }
        let fine = rest.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        Some(Self::with_fine(span, bytes, fine))
    }

    /// The theater's size.
    pub fn span(&self) -> Span {
        self.0.span
    }

    /// Cells per side.
    pub fn dim(&self) -> usize {
        self.0.span.cells(DIM)
    }

    fn with_fine(span: Span, coarse: Vec<u8>, fine: Vec<u16>) -> Self {
        let mut n = 0;
        let block = coarse
            .iter()
            .map(|&b| {
                if b == 0 || fine.is_empty() {
                    return 0;
                }
                n += 1;
                n
            })
            .collect();
        Self(Arc::new(Cells { span, coarse, block, fine }))
    }

    /// Heights in metres per cell (row 0 north), rounded up to the steps.
    pub fn from_metres(heights: &[f32]) -> Self {
        Self::from_metres_fine(heights, &|_| None)
    }

    /// Heights in metres per cell (row 0 north) and the mountains' surface of the cells that
    /// have one (`SUB` x `SUB` metres, row 0 north), kept for the cells that are not flat. The
    /// theater's size is taken from the number of cells.
    pub fn from_metres_fine(heights: &[f32], fine: &dyn Fn(usize) -> Option<Vec<f32>>) -> Self {
        let span = Span((heights.len().isqrt() / DIM).max(1) as u8);
        let step = |h: f32| (h.max(0.0) as f64 / STEP_M).ceil().min(255.0) as u8;
        let mut coarse = Vec::with_capacity(heights.len());
        let mut samples = Vec::new();
        for (i, &h) in heights.iter().enumerate() {
            coarse.push(step(h));
            if step(h) != 0 {
                let f = fine(i).unwrap_or_default();
                samples.extend(
                    (0..SUB * SUB)
                        .map(|k| f.get(k).map_or(0, |&m| m.round().clamp(0.0, 65535.0) as u16)),
                );
            }
        }
        if samples.iter().all(|&m| m == 0) {
            samples.clear();
        }
        Self::with_fine(span, coarse, samples)
    }

    /// The file's contents.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = self.0.coarse.clone();
        out.extend(self.0.fine.iter().flat_map(|m| m.to_le_bytes()));
        out
    }

    /// The highest ground per cell in `STEP_M` steps (row 0 north).
    pub fn cells(&self) -> &[u8] {
        &self.0.coarse
    }

    /// Whether it has the mountains' surface.
    pub fn has_surface(&self) -> bool {
        !self.0.fine.is_empty()
    }

    /// The mountains' surface in metres at map point (`x`, `y` south), between the fine
    /// samples (0 off the mountains, or without the surface).
    pub fn surface_m(&self, x: f64, y: f64) -> f64 {
        let c = &self.0;
        let y = y - c.span.top() as f64;
        let side = c.span.side() as f64;
        if c.fine.is_empty() || !(0.0..side).contains(&x) || !(0.0..side).contains(&y) {
            return 0.0;
        }
        let dim = self.dim();
        let n = (dim * SUB) as i64;
        let sample = |i: i64, j: i64| {
            if !(0..n).contains(&i) || !(0..n).contains(&j) {
                return 0.0;
            }
            let (i, j) = (i as usize, j as usize);
            match c.block[(j / SUB) * dim + i / SUB] {
                0 => 0.0,
                b => c.fine[(b as usize - 1) * SUB * SUB + (j % SUB) * SUB + i % SUB] as f64,
            }
        };
        let (fx, fy) = (x / FINE_MAP - 0.5, y / FINE_MAP - 0.5);
        let (i, j) = (fx.floor() as i64, fy.floor() as i64);
        let (tx, ty) = (fx - i as f64, fy - j as f64);
        let top = sample(i, j) * (1.0 - tx) + sample(i + 1, j) * tx;
        let bottom = sample(i, j + 1) * (1.0 - tx) + sample(i + 1, j + 1) * tx;
        top * (1.0 - ty) + bottom * ty
    }

    /// The highest ground in the cell of map point (`x`, `y` south), in altitude units (0 for
    /// the flat theaters or outside the theater).
    pub fn height(&self, x: i32, y: i32) -> i32 {
        if self.0.coarse.is_empty() {
            return 0;
        }
        let Some(i) = self.0.span.index(x, y, DIM) else { return 0 };
        (self.0.coarse[i] as f64 * STEP_M / WU_M) as i32
    }

    /// The ground's height in metres at map point (`x`, `y` south), blended between the cells'
    /// centres (for the maps; `height` is the cell's highest).
    pub fn smooth_m(&self, x: f64, y: f64) -> f32 {
        if self.0.coarse.is_empty() {
            return 0.0;
        }
        let dim = self.dim();
        let cell = |c: i64, r: i64| {
            let (c, r) = (c.clamp(0, dim as i64 - 1), r.clamp(0, dim as i64 - 1));
            self.0.coarse[r as usize * dim + c as usize] as f32
        };
        let y = y - self.0.span.top() as f64;
        let (fx, fy) = (x / CELL_MAP as f64 - 0.5, y / CELL_MAP as f64 - 0.5);
        let (c, r) = (fx.floor() as i64, fy.floor() as i64);
        let (tx, ty) = ((fx - c as f64) as f32, (fy - r as f64) as f32);
        let top = cell(c, r) * (1.0 - tx) + cell(c + 1, r) * tx;
        let bottom = cell(c, r + 1) * (1.0 - tx) + cell(c + 1, r + 1) * tx;
        (top * (1.0 - ty) + bottom * ty) * STEP_M as f32
    }
}

/// Line of sight samples: one every half cell (1 km).
const LOS_STEP: i32 = CELL_MAP / 2;

impl Relief {
    /// Whether the mountains leave the line of sight open between two points (map x, y south,
    /// altitude units), sampled every kilometre between them.
    pub fn sight_open(&self, a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
        if self.0.coarse.is_empty() {
            return true;
        }
        let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let steps = (dx.hypot(dy) / LOS_STEP as f64) as usize;
        (1..steps).all(|i| {
            let t = i as f64 / steps as f64;
            let ground = self.smooth_m(a.0 as f64 + dx * t, a.1 as f64 + dy * t) as f64 / WU_M;
            ground <= a.2 as f64 + (b.2 - a.2) as f64 * t
        })
    }

    /// The ground (smoothed, altitude units) at a map point.
    pub fn ground(&self, x: i32, y: i32) -> i32 {
        (self.smooth_m(x as f64, y as f64) as f64 / WU_M) as i32
    }
}

/// The ground that shells and missiles fly into: the rolling hills and the mountains' surface.
#[derive(Clone, Default)]
pub struct Terrain {
    pub relief: Relief,
    pub hills: crate::hills::Hills,
}

impl Terrain {
    /// The ground in metres at a point (metres east, north).
    pub fn ground_m(&self, e: f64, n: f64) -> f64 {
        let (x, y) = (e / MAP_M, 0x8000 as f64 - n / MAP_M);
        (self.hills.ground_m(e, n) as f64).max(self.relief.surface_m(x, y))
    }

    /// Whether a round moving from `a` to `b` (metres east, north, up) went into the ground:
    /// above it at `a` and below at `b`. One that starts below it (a gun at the foot of a
    /// mountain, where the samples run up the slope) flies on out.
    pub fn struck(&self, a: [f64; 3], b: [f64; 3]) -> bool {
        b[2] < self.ground_m(b[0], b[1]) && a[2] >= self.ground_m(a[0], a[1])
    }

    /// [`Terrain::struck`] for map points (x east, y south) and altitude units, the ground
    /// in whole units as [`crate::Sim::hill_alt`] has it.
    pub fn struck_map(&self, a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
        let ground = |p: (i32, i32, i32)| {
            (self.ground_m(p.0 as f64 * MAP_M, (0x8000 - p.1) as f64 * MAP_M) / WU_M) as i32
        };
        b.2 < ground(b) && a.2 >= ground(a)
    }
}

/// Look-ahead steps over the rolling hills (map units, 0 to 3 km).
const HILLS_AHEAD: [i32; 7] = [0, 16, 32, 64, 96, 128, 192];

/// Look-ahead steps for a low flyer (map units, 0 to 1.5 km).
const NEAR_AHEAD: [i32; 6] = [0, 8, 16, 32, 64, 96];

/// Look-ahead steps along the heading (map units, one cell each).
const AHEAD: [i32; 4] = [0, CELL_MAP, 2 * CELL_MAP, 3 * CELL_MAP];

/// Eye height of a ground unit's crew or sights (altitude units, about 3 m).
pub const GROUND_EYE: i32 = 6;

impl crate::Sim {
    /// The ground shells and missiles fly into.
    pub(crate) fn terrain(&self) -> Terrain {
        self.tiles.as_ref().map_or_else(Terrain::default, |t| Terrain {
            relief: t.relief.clone(),
            hills: t.hills.clone(),
        })
    }

    /// The rolling hills' ground at a map point (x east, y south), altitude units.
    pub(crate) fn hill_alt(&self, x: i32, y: i32) -> i32 {
        self.tiles.as_ref().map_or(0, |t| t.hills.ground_alt(x, y))
    }

    /// Whether the mountains and hills leave the line of sight open from a ground unit's eye
    /// (map x, y south) to a point (map x, y, altitude units).
    pub(crate) fn sight_from_ground(&self, x: i32, y: i32, to: (i32, i32, i32)) -> bool {
        let Some(t) = self.tiles.as_ref() else { return true };
        let ground = t.relief.ground(x, y).max(t.hills.ground_alt(x, y));
        let from = (x, y, ground + GROUND_EYE);
        t.relief.sight_open(from, to) && t.hills.sight_open(from, to)
    }

    /// The highest of the rolling hills under a flight unit and up to `HILLS_AHEAD` ahead of
    /// it, in altitude units.
    pub(crate) fn hills_ahead(&self, u: &crate::types::FlightUnit) -> i32 {
        let Some(t) = self.tiles.as_ref().filter(|t| !t.hills.is_flat()) else { return 0 };
        HILLS_AHEAD
            .iter()
            .map(|&d| {
                let x = u.x + self.trig.sin_mul(u.heading, d);
                let y = u.y - self.trig.cos_mul(u.heading, d);
                t.hills.ground_alt(x, y)
            })
            .max()
            .unwrap_or(0)
    }

    /// The highest ground, the mountains (smoothed) or the rolling hills, under a flight unit
    /// and up to `NEAR_AHEAD` ahead of it: a low flyer's floor.
    pub(crate) fn ground_near(&self, u: &crate::types::FlightUnit) -> i32 {
        let Some(t) = self.tiles.as_ref() else { return 0 };
        NEAR_AHEAD
            .iter()
            .map(|&d| {
                let x = u.x + self.trig.sin_mul(u.heading, d);
                let y = u.y - self.trig.cos_mul(u.heading, d);
                t.relief.ground(x, y).max(t.hills.ground_alt(x, y))
            })
            .max()
            .unwrap_or(0)
    }

    /// The highest ground, the mountains or the rolling hills, under a flight unit and ahead.
    pub(crate) fn ground_ahead(&self, u: &crate::types::FlightUnit) -> i32 {
        self.terrain_ahead(u).max(self.hills_ahead(u))
    }

    /// The highest ground under a flight unit and up to three cells (6 km) ahead of it, in
    /// altitude units.
    pub(crate) fn terrain_ahead(&self, u: &crate::types::FlightUnit) -> i32 {
        let Some(relief) = self.tiles.as_ref().map(|t| &t.relief) else { return 0 };
        AHEAD
            .iter()
            .map(|&d| {
                let x = u.x + self.trig.sin_mul(u.heading, d);
                let y = u.y - self.trig.cos_mul(u.heading, d);
                relief.height(x, y)
            })
            .max()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ridge between a radar and a low aircraft hides it; above the ridge it is seen.
    #[test]
    fn ridge_blocks_the_sight() {
        let mut m = vec![0.0; DIM * DIM];
        for row in 0..DIM {
            m[row * DIM + 100] = 1500.0;
        }
        let r = Relief::from_metres(&m);
        let x = |col: i32| col * CELL_MAP + CELL_MAP / 2;
        let y = 128 * CELL_MAP;
        let site = (x(90), y, 20);
        assert!(!r.sight_open(site, (x(110), y, 1000)));
        assert!(r.sight_open(site, (x(110), y, 8000)));
        assert!(r.sight_open(site, (x(98), y, 300)), "this side of the ridge");
        assert!(Relief::default().sight_open(site, (x(110), y, 0)));
    }

    /// A cell's fine surface survives the file, reads between its samples, and stops what
    /// flies into it (not what starts inside it).
    #[test]
    fn rounds_strike_the_fine_surface() {
        let mut m = vec![0.0; DIM * DIM];
        let k = 128 * DIM + 100;
        m[k] = 1000.0;
        // A slope rising east across the cell: 0 m at its west edge, 1000 m at the east.
        let slope: Vec<f32> = (0..SUB * SUB).map(|i| (i % SUB) as f32 * 1000.0 / 15.0).collect();
        let r = Relief::from_metres_fine(&m, &|i| (i == k).then(|| slope.clone()));
        let r = Relief::from_bytes(r.bytes()).unwrap();
        assert!(r.has_surface());
        let x0 = 100.0 * CELL_MAP as f64;
        let y = 128.0 * CELL_MAP as f64 + 64.0;
        let at = |s: f64| r.surface_m(x0 + FINE_MAP * (s + 0.5), y);
        assert!((at(3.0) - 200.0).abs() < 0.5, "{}", at(3.0));
        assert!((at(7.5) - 500.0).abs() < 1.0, "{}", at(7.5));
        assert_eq!(r.surface_m(x0 - 200.0, y), 0.0);
        // The old 64 KiB files still read, without the surface.
        let plain = Relief::from_bytes(r.cells().to_vec()).unwrap();
        assert!(!plain.has_surface());
        assert_eq!(
            plain.height(100 * CELL_MAP + 5, 128 * CELL_MAP + 5),
            r.height(100 * CELL_MAP + 5, 128 * CELL_MAP + 5)
        );

        let t = Terrain { relief: r, hills: Default::default() };
        let p = |s: f64, alt_m: f64| {
            [(x0 + FINE_MAP * (s + 0.5)) * MAP_M, (0x8000 as f64 - y) * MAP_M, alt_m]
        };
        // Flying east at 400 m into the slope (400 m at sample 6).
        assert!(!t.struck(p(4.0, 400.0), p(5.0, 400.0)));
        assert!(t.struck(p(5.5, 400.0), p(6.5, 400.0)));
        // Starting inside, it flies on out.
        assert!(!t.struck(p(8.0, 400.0), p(9.0, 400.0)));
    }

    #[test]
    fn heights_by_map_point() {
        let mut m = vec![0.0; DIM * DIM];
        // A 1000 m peak in the cell second from the north edge, third from the west.
        m[DIM + 2] = 1000.0;
        let r = Relief::from_metres(&m);
        // 32 steps of 32 m (1024 m) in 0.488 m altitude units.
        assert_eq!(r.height(2 * 128 + 5, 128 + 5), 2097);
        assert_eq!(r.height(5, 5), 0);
        assert_eq!(r.height(-1, 5), 0);
        assert_eq!(Relief::default().height(300, 200), 0);
    }

    /// Central Europe's relief comes with the sim data; a unit flying at its highest cell sees
    /// it ahead from 6 km out, and not once past it.
    #[test]
    fn mountains_ahead() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let data = crate::SimData::load_json(&assets.join("sim")).expect("assets/sim");
        let relief = &data.theaters[3].relief;
        let top = (0..DIM * DIM).max_by_key(|&i| relief.cells()[i]).unwrap();
        let (x, y) = ((top % DIM) as i32 * CELL_MAP + 64, (top / DIM) as i32 * CELL_MAP + 64);
        let peak = relief.height(x, y);
        assert!(peak > 4000, "{peak}");
        let g = stealth_mission::GameData::load_json(&assets.join("mission")).unwrap();
        let s = stealth_mission::MissionSettings { theater: 3, ..Default::default() };
        let m = stealth_mission::generate(&g, &s, stealth_mission::Seed::Srand(0x1234)).unwrap();
        let sim = crate::Sim::with_options(&data, &m, Default::default());
        // Heading north (0), 5 km south of the peak, then 3 cells north of it.
        let mut u = crate::types::FlightUnit { x, y: y + 320, heading: 0, ..Default::default() };
        assert_eq!(sim.terrain_ahead(&u), peak);
        u.y = y - 3 * CELL_MAP;
        assert!(sim.terrain_ahead(&u) < peak);
    }
}
