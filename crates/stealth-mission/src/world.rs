use anyhow::Result;
use serde::{Deserialize, Serialize};
use stealth_formats::Era;

use crate::tables::Role;

/// Size of the shape-indexed tables (shape classes, roles) and of the name table.
pub const TABLE: usize = 128;

/// World object flags.
pub mod flags {
    pub const AIRFIELD: i16 = 0x001;
    pub const SHIP: i16 = 0x008;
    pub const OFF_THE_AIR: i16 = 0x040;
    pub const UNDER_REPAIR: i16 = 0x080;
    pub const NEUTRAL: i16 = 0x100;
    pub const CARRIER: i16 = 0x200;
    pub const FRIENDLY: i16 = 0x400;
    pub const DISABLED: i16 = 0x800;
    /// A forward arming and refuelling point: a base of helicopters only (pads, no runway),
    /// and not an `AIRFIELD`, so everything that looks for an airfield passes it by.
    pub const FARP: i16 = 0x2000;
}

/// World object (base, landmark or ground unit). Values are kept as the raw signed words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WorldObject {
    /// Place name index.
    pub name: i16,
    /// Map units, east.
    pub x: i32,
    /// Map units, south (negative north of the classic edge in a larger theater).
    pub y: i32,
    /// SAM / radar type, 0 = none.
    pub unit_type: i16,
    pub flags: i16,
    /// Fighter type based here.
    pub occupant_type: i16,
    /// Squadrons based here.
    pub patrol_count: i16,
    /// Low 7 bits: shape (= type name index); +0x100: placed by the generator.
    pub object_idx: i16,
}

impl WorldObject {
    pub fn shape(&self) -> usize {
        (self.object_idx & 0x7F) as usize
    }
}

/// Flight unit: an aircraft group with its position, waypoint and state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FlightUnit {
    /// Waypoint object index.
    pub waypoint: i16,
    pub x: i32,
    pub y: i32,
    pub alt: i16,
    pub xp: i32,
    pub yp: i32,
    pub heading: i16,
    pub pitch: i16,
    pub roll: i16,
    pub plane_type: i16,
    /// 0x80 patrol near the route, 0x40 wide range, 0x100 escort of the special aircraft,
    /// 0x4 special aircraft heading to its waypoint.
    pub flags: i16,
    pub speed: i16,
    pub fuel: i16,
    /// Not touched by the generator.
    pub reserved: [i16; 3],
}

/// The theater world that is handed to the flight, after the generator's edits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionWorld {
    /// Shape left by a destroyed object on land.
    pub land_rubble: u8,
    /// Shape left by a destroyed object at sea.
    pub water_rubble: u8,
    pub ground_unit_count: u16,
    /// `worldObjectCount`: objects `[woc, n)` are bases/landmarks.
    pub world_object_count: u16,
    pub objects: Vec<WorldObject>,
    pub flights: Vec<FlightUnit>,
    /// Per shape; low nibble = weapon suitability class, 0 = not a tile target.
    pub shape_class: Vec<u8>,
    /// Target role per shape (none: not a target).
    pub roles: Vec<Option<Role>>,
    /// Territory grid (16x16 for a classic theater, row 0 north), `grid[row*16+col]`; `&3 == 0` enemy, 0x10 hostile concentration.
    pub grid: Vec<u8>,
    /// The theater's size (left out: classic); the territory grid has 16 cells per 512 km.
    #[serde(default, skip_serializing_if = "stealth_formats::Span::is_classic")]
    pub span: stealth_formats::Span,
    /// Place and type names, by name index.
    pub names: Vec<String>,
    /// How many of `objects`, at their end, a custom mission's author placed (its mobile SAMs'
    /// radars, ships...): they stand with a ground unit, not in the scenery.
    #[serde(default, skip_serializing_if = "none_placed")]
    pub placed: u16,
}

fn none_placed(n: &u16) -> bool {
    *n == 0
}

impl MissionWorld {
    /// Name table entry, "" when out of range.
    pub fn name(&self, i: i32) -> &str {
        usize::try_from(i).ok().and_then(|i| self.names.get(i)).map_or("", String::as_str)
    }

    /// Target role of a shape.
    pub fn role(&self, shape: usize) -> Option<Role> {
        self.roles.get(shape).copied().flatten()
    }
}

/// Point (px, py) in or on triangle `t` (`TheaterData::ground`).
fn inside(t: &[f32; 7], px: f64, py: f64) -> bool {
    let v = |i: usize| (t[2 * i] as f64, t[2 * i + 1] as f64);
    let side =
        |(ax, ay): (f64, f64), (bx, by): (f64, f64)| (bx - ax) * (py - ay) - (by - ay) * (px - ax);
    let (d0, d1, d2) = (side(v(0), v(1)), side(v(1), v(2)), side(v(2), v(0)));
    !((d0 < 0.0 || d1 < 0.0 || d2 < 0.0) && (d0 > 0.0 || d1 > 0.0 || d2 > 0.0))
}

/// One entry of the random-object-of-shape candidate list.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Candidate {
    pub ox: i16,
    pub oy: i16,
    /// Tile column / row in the level's units (LOD3: already `col << 4`).
    pub a: i32,
    pub e: i32,
    pub level: u8,
}

/// A training mission's world objects: primary, secondary, takeoff base, landing base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainingRange {
    pub strike: [i16; 4],
    pub air: [i16; 4],
}

/// Everything the generator loads for one theater.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TheaterData {
    /// Briefing date of the first mission (month, day, year).
    pub date: (u8, u8, u16),
    /// Grid references: the chart's two letters, and the squares east and north the map's
    /// corner is off the chart's.
    pub grid: (String, i32, i32),
    /// Squadrons an enemy airbase holds at most.
    pub squadrons: u8,
    /// Training range (theaters with one): the training missions' targets and bases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub training: Option<TrainingRange>,
    /// Friendly airfields the player never flies from (their place names).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_bases: Vec<i16>,
    /// The aircraft of a fighter patrol here (aircraft id), instead of the template's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patrol_fighter: Option<String>,
    /// World objects the enemy launches attack drones from (remake theaters).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub launch_sites: Vec<i16>,
    /// The supply roads (theaters with them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roads: Option<crate::roads::RoadNet>,
    pub world: MissionWorld,
    /// Terrain tile grids: g4 (4x4 for a classic theater), g3 (16x16), g2/g1/g0 (blocks of 4x4
    /// by the parent's tile type).
    pub(crate) g: [Vec<u16>; 5],
    /// `tiles[level][tile type]` = (x, y, shape).
    pub(crate) tiles: Vec<Vec<Vec<(i16, i16, u8)>>>,
    /// Pre-built candidate lists per shape for the LOD1/LOD2 search and the LOD3 search
    /// (in the random object search's scan order). Derived, so not
    /// serialised: rebuilt by [`TheaterData::from_json`].
    #[serde(skip)]
    pub(crate) cand_lod12: Vec<Vec<Candidate>>,
    #[serde(skip)]
    pub(crate) cand_lod3: Vec<Vec<Candidate>>,
    /// Grid size per LOD level.
    pub(crate) grid_size: [i16; 5],
    /// Per shape, its flat triangles as the 3D view draws them, in drawing order:
    /// `[x0, y0, x1, y1, x2, y2, water]` in the level's units (x east, y north), water 1 for
    /// the sea and lakes (`tools/models/water_shapes.py`). Empty for a theater without water.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) ground: Vec<Vec<[f32; 7]>>,
    /// The era the theater is built for (`eras.ron`; [`Era::Native`] without an entry there).
    #[serde(skip)]
    pub native_era: Era,
    /// The theater in its other eras (`eras.ron`).
    #[serde(skip)]
    pub eras: Vec<crate::eras::EraVariant>,
}

impl TheaterData {
    /// It can be flown in `era` ([`Era::Native`] always).
    pub fn offers(&self, era: Era) -> bool {
        era.is_native() || era == self.native_era || self.eras.iter().any(|v| v.era == era)
    }

    /// The periods it can be flown in, in order.
    pub fn periods(&self) -> Vec<Era> {
        Era::PERIODS.into_iter().filter(|&e| self.offers(e)).collect()
    }

    /// The theater as `era` has it, unless that is the native one (or the era is not offered).
    pub fn variant(&self, era: Era) -> Option<&crate::eras::EraVariant> {
        self.eras.iter().find(|v| v.era == era)
    }

    /// Its world in `era`.
    pub fn world_for(&self, era: Era) -> &MissionWorld {
        self.variant(era).map_or(&self.world, |v| &v.world)
    }

    /// The briefing date of its first mission in `era`.
    pub fn date_for(&self, era: Era) -> (u8, u8, u16) {
        self.variant(era).map_or(self.date, |v| v.date)
    }

    /// Decode a theater exported with [`serde_json`] and rebuild the candidate lists.
    pub fn from_json(json: &[u8]) -> Result<Self> {
        let mut td: Self = serde_json::from_slice(json)?;
        // The modern SAM systems' shapes come without names (the builder's name table has no
        // room for them): their kind's, as the orders and the kneeboard call a target.
        for sh in 0..TABLE.min(td.world.names.len()) {
            if td.world.names[sh].is_empty() {
                td.world.names[sh] = match td.world.role(sh) {
                    Some(Role::SamRadar) => "SAM Radar".into(),
                    Some(Role::SamMissile) => "SA Missile".into(),
                    _ => continue,
                };
            }
        }
        td.build_candidates();
        Ok(td)
    }

    /// Tile type at (col, row) on a LOD level; -1 outside the grid.
    pub(crate) fn lookup(&self, lv: usize, col: i32, row: i32) -> i32 {
        let gs = self.grid_size[lv] as i32;
        if col < 0 || row < 0 || gs <= col || gs <= row {
            return -1;
        }
        let at = |v: &Vec<u16>, i: i32| {
            if i < 0 { -1 } else { v.get(i as usize).map_or(-1, |&b| b as i32) }
        };
        match lv {
            4 | 3 => at(&self.g[lv], col + row * gs),
            _ => {
                let p = self.lookup(lv + 1, col >> 2, row >> 2);
                at(&self.g[lv], (col & 3) + (row & 3) * 4 + p * 16)
            }
        }
    }

    pub(crate) fn tile_objects(&self, lv: usize, cell: i32) -> &[(i16, i16, u8)] {
        self.tiles.get(lv).and_then(|l| l.get(cell as usize)).map_or(&[], Vec::as_slice)
    }

    /// The scenery's own objects (levels 1 and 2) between `near` and `far` map units of a map
    /// point: position (map units) and shape.
    pub fn scenery_near(&self, at: (i32, i32), near: f64, far: f64) -> Vec<(i32, i32, u8)> {
        let (wx, wy) = (at.0 as f64 * 32.0, (0x8000 - at.1) as f64 * 32.0);
        let mut out = Vec::new();
        for (lv, unit) in [(1usize, 1.0f64), (2, 4.0)] {
            let size = 4096.0 * unit;
            let cells = |c: f64| {
                let to = |d: f64| ((c + d * far * 32.0) / size).floor() as i32;
                to(-1.0)..=to(1.0)
            };
            for (r, c) in cells(wy).flat_map(|r| cells(wx).map(move |c| (r, c))) {
                let cell = self.lookup(lv, c, r);
                if cell == -1 {
                    continue;
                }
                for &(ox, oy, sh) in self.tile_objects(lv, cell) {
                    let w = |i: i32, o: i16| (i as i64 * 4096 + 2048 + o as i64) * unit as i64;
                    let p = ((w(c, ox) >> 5) as i32, 0x8000 - (w(r, oy) >> 5) as i32);
                    let d = ((p.0 - at.0) as f64).hypot((p.1 - at.1) as f64);
                    if (near..=far).contains(&d) {
                        out.push((p.0, p.1, sh));
                    }
                }
            }
        }
        out
    }

    /// Water at a map point (x east, y south): the topmost flat triangle there is the sea or a
    /// lake, finer levels drawn over coarser ones and later tile objects over earlier ones (as
    /// `scenery::ground` sees the 3D view). Bare ground is land.
    pub fn is_water(&self, x: i32, y: i32) -> bool {
        if self.ground.is_empty() {
            return false;
        }
        // World units, north up.
        let (wx, wy) = ((x as f64) * 32.0, ((0x8000 - y) as f64) * 32.0);
        let mut top: Option<((usize, usize, usize), bool)> = None;
        for lv in 1..=4usize {
            let unit = [0.0, 1.0, 4.0, 16.0, 64.0][lv];
            let size = 4096.0 * unit;
            let (col, row) = ((wx / size).floor() as i32, (wy / size).floor() as i32);
            // Neighbouring tiles' objects may reach over the edge.
            for (dc, dr) in (-1..=1).flat_map(|dc| (-1..=1).map(move |dr| (dc, dr))) {
                let (c, r) = (col + dc, row + dr);
                let cell = self.lookup(lv, c, r);
                if cell == -1 {
                    continue;
                }
                let (cx, cy) =
                    ((c as f64 * 4096.0 + 2048.0) * unit, (r as f64 * 4096.0 + 2048.0) * unit);
                for (k, &(ox, oy, sh)) in self.tile_objects(lv, cell).iter().enumerate() {
                    let Some(tris) = self.ground.get(sh as usize) else { continue };
                    let (px, py) = ((wx - cx) / unit - ox as f64, (wy - cy) / unit - oy as f64);
                    for (j, t) in tris.iter().enumerate() {
                        let order = (4 - lv, k, j);
                        if top.is_some_and(|(o, _)| o > order) || !inside(t, px, py) {
                            continue;
                        }
                        top = Some((order, t[6] != 0.0));
                    }
                }
            }
        }
        top.is_some_and(|(_, water)| water)
    }

    /// [`TheaterData::is_water`] at the centre of each cell of a `dim` x `dim` grid over the
    /// theater (row 0 at the north edge, map y south), drawn triangle by triangle: much faster
    /// than asking cell by cell.
    pub fn water_grid(&self, dim: usize) -> Vec<bool> {
        #[allow(clippy::type_complexity)]
        let mut top: Vec<Option<((usize, usize, usize), bool)>> = vec![None; dim * dim];
        if self.ground.is_empty() {
            return vec![false; dim * dim];
        }
        // World units per cell (north up).
        let cell_wu = self.world.span.side_wu() as f64 / dim as f64;
        for lv in 1..=4usize {
            let unit = [0.0, 1.0, 4.0, 16.0, 64.0][lv];
            let gs = self.grid_size[lv] as i32;
            for r in 0..gs {
                for c in 0..gs {
                    let cell = self.lookup(lv, c, r);
                    if cell == -1 {
                        continue;
                    }
                    let (cx, cy) =
                        ((c as f64 * 4096.0 + 2048.0) * unit, (r as f64 * 4096.0 + 2048.0) * unit);
                    for (k, &(ox, oy, sh)) in self.tile_objects(lv, cell).iter().enumerate() {
                        let Some(tris) = self.ground.get(sh as usize) else { continue };
                        let world = |x: f32, y: f32| {
                            ((x as f64 + ox as f64) * unit + cx, (y as f64 + oy as f64) * unit + cy)
                        };
                        for (j, t) in tris.iter().enumerate() {
                            let order = (4 - lv, k, j);
                            let pts = [world(t[0], t[1]), world(t[2], t[3]), world(t[4], t[5])];
                            let lo = |i: usize| {
                                pts.iter()
                                    .map(|p| if i == 0 { p.0 } else { p.1 })
                                    .fold(f64::MAX, f64::min)
                            };
                            let hi = |i: usize| {
                                pts.iter()
                                    .map(|p| if i == 0 { p.0 } else { p.1 })
                                    .fold(f64::MIN, f64::max)
                            };
                            // Columns east, world rows north (grid rows count from the north).
                            let span = |a: f64, b: f64| {
                                let first = ((a / cell_wu) - 0.5).ceil().max(0.0) as usize;
                                let last = ((b / cell_wu) - 0.5).floor().min(dim as f64 - 1.0);
                                (first, last)
                            };
                            let (c0, c1) = span(lo(0), hi(0));
                            let (n0, n1) = span(lo(1), hi(1));
                            if c1 < 0.0 || n1 < 0.0 {
                                continue;
                            }
                            for n in n0..=n1 as usize {
                                for e in c0..=c1 as usize {
                                    let (wx, wy) =
                                        ((e as f64 + 0.5) * cell_wu, (n as f64 + 0.5) * cell_wu);
                                    let (px, py) = (
                                        (wx - cx) / unit - ox as f64,
                                        (wy - cy) / unit - oy as f64,
                                    );
                                    let slot = &mut top[(dim - 1 - n) * dim + e];
                                    if slot.is_some_and(|(o, _)| o > order) || !inside(t, px, py) {
                                        continue;
                                    }
                                    *slot = Some((order, t[6] != 0.0));
                                }
                            }
                        }
                    }
                }
            }
        }
        top.into_iter().map(|t| t.is_some_and(|(_, w)| w)).collect()
    }

    /// Scan the enemy tiles once and bucket the objects by shape, keeping the scan order of
    /// the random object search. The territory bits of the grid are never changed
    /// by the generator, so the lists are valid for every mission of the theater.
    fn build_candidates(&mut self) {
        let grid = &self.world.grid;
        // Territory cells a side (16 for a classic theater), LOD1 tiles a side.
        let n = self.world.span.cells(16) as i32;
        let n1 = n * 16;
        let enemy = |col: i32, row_north_up: i32| {
            grid[((n - 1 - row_north_up) * n + col) as usize] & 3 == 0
        };
        let mut l3 = vec![Vec::new(); 256];
        for a in 0..n {
            for e in 0..n {
                if !enemy(a, e) {
                    continue;
                }
                let c = self.lookup(3, a, e);
                if c == -1 {
                    continue;
                }
                for &(ox, oy, sh) in self.tile_objects(3, c) {
                    l3[sh as usize].push(Candidate { ox, oy, a: a << 4, e: e << 4, level: 3 });
                }
            }
        }
        let mut l12 = vec![Vec::new(); 256];
        for (lv, step) in [(1usize, 1usize), (2, 4)] {
            for a in (0..n1).step_by(step) {
                for e in (0..n1).step_by(step) {
                    if !enemy(a >> 4, e >> 4) {
                        continue;
                    }
                    let c =
                        if lv == 1 { self.lookup(1, a, e) } else { self.lookup(2, a >> 2, e >> 2) };
                    if c == -1 {
                        continue;
                    }
                    for &(ox, oy, sh) in self.tile_objects(lv, c) {
                        l12[sh as usize].push(Candidate { ox, oy, a, e, level: lv as u8 });
                    }
                }
            }
        }
        self.cand_lod3 = l3;
        self.cand_lod12 = l12;
    }
}
