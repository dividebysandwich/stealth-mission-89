//! Weather: rolled from its own RNG stream after the generator has run, so the classic
//! generation (and its RNG state) is untouched.
//!
//! A preset ([`Sky`]) is one of several kinds of sky ([`Regime`]) that fit the theater, the
//! season, the hour and the wind, and each has cloud layers of its own [`Species`]:
//! - cumulus and other heaps (castellanus, lenticular clouds): on a [`CELL`] grid, each square
//!   holding up to [`CUMULUS_SLOTS`] clouds (a main one and smaller ones hugging it), each there
//!   with the layer's coverage as probability. The species says how they stand (in clusters, in
//!   streets along the wind, round open cells, in the lee of mountains: [`Weather::site`]) and
//!   how they are built;
//! - stratus (every sheet from stratus to altocumulus): between two altitudes, present where a
//!   smooth noise field ([`SheetField`]) exceeds a threshold chosen so that the layer's coverage
//!   share of the map is covered (100 % = overcast, 50 % = big gaps of clear sky);
//! - cumulonimbus: storm towers on a coarser [`STORM_CELL`] grid;
//! - high ice clouds, which are only looked at.
//!
//! The simulation (line of sight) and the renderer (palette.wgsl `stratus_field`) evaluate
//! the same fields, so what is drawn is what blocks.

pub mod climate;
pub mod ground;
mod regime;

use serde::{Deserialize, Serialize};

pub use climate::Conditions;
pub use regime::Regime;

use crate::MscRand;
use crate::wind::{Wind, WindLevel};

/// Cumulus grid square in map units (64 per km).
pub const CELL: i32 = 192;
/// Cumulonimbus grid square: storm towers are far wider than cumulus.
pub const STORM_CELL: i32 = 4 * CELL;
/// Cumulus per grid square at most: a main cloud and smaller ones round it.
pub const CUMULUS_SLOTS: u8 = 3;
/// Squares across the cumulus clustering field's lattice.
const CLUSTER_CELLS: f32 = 4.0;
/// Lattice of the field that lets clouds grow better here than there (map units).
const VIGOUR_CELL: f32 = 2200.0;
/// Between two cloud streets, two waves behind a mountain, the middles of two open cells and
/// two squall lines (map units).
const STREET: f32 = 288.0;
const WAVE: f32 = 760.0;
/// Between two lenses on the same crest (map units).
const LENS_ROW: f32 = 900.0;
const OPEN_CELL: f32 = 1500.0;
const SQUALL_LINE: f32 = 13_000.0;
/// Between two supercells: each has the sky for 100 km round to itself.
const SUPERCELL: f32 = 9200.0;
/// How far upwind the waves' mountains are looked for (map units), and what is left of the waves
/// there: they die out after a few crests.
const LEE: [(f32, f32); 4] = [(450.0, 1.0), (1000.0, 0.9), (1750.0, 0.7), (2600.0, 0.5)];
/// Most the clouds' bases rise with the ground under them (feet).
const LIFT_FT: i32 = 6000;
/// Feet per map unit.
const FT: f32 = 51.27;

/// Weather preset: picks a realistic mix of cloud layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Sky {
    #[default]
    Clear,
    Scattered,
    Broken,
    Overcast,
    Storm,
}

impl Sky {
    pub const ALL: [Sky; 5] =
        [Self::Clear, Self::Scattered, Self::Broken, Self::Overcast, Self::Storm];

    pub fn name(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Scattered => "Scattered",
            Self::Broken => "Broken",
            Self::Overcast => "Overcast",
            Self::Storm => "Storm",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(s))
    }
}

/// Odds of [`Sky::ALL`] per theater ([`crate::THEATER_NAMES`] order).
const ODDS: [[u8; 5]; 12] = [
    [60, 25, 10, 4, 1],   // Libya
    [65, 20, 10, 3, 2],   // Persian Gulf
    [15, 20, 25, 30, 10], // North Cape
    [15, 25, 25, 25, 10], // Central Europe
    [15, 20, 20, 15, 30], // Vietnam
    [55, 25, 12, 6, 2],   // Middle East
    [50, 25, 15, 8, 2],   // Desert Storm
    [30, 30, 20, 5, 15],  // Cuba
    [25, 25, 25, 20, 5],  // Korea
    [20, 25, 25, 22, 8],  // Ukraine
    [12, 18, 25, 33, 12], // Gulf of Finland
    [15, 25, 25, 25, 10], // Suwalki Gap
];

/// Odds (percent) of [`Sky::ALL`] in a theater.
pub fn odds(theater: usize) -> [u8; 5] {
    ODDS[theater.min(ODDS.len() - 1)]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CloudKind {
    Cumulus,
    Stratus,
    Cumulonimbus,
}

/// The ten genera of clouds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Genus {
    Cirrus,
    Cirrocumulus,
    Cirrostratus,
    Altocumulus,
    Altostratus,
    Nimbostratus,
    Stratocumulus,
    Stratus,
    Cumulus,
    Cumulonimbus,
}

impl Genus {
    /// Its name's text key.
    fn key(self) -> &'static str {
        match self {
            Self::Cirrus => "wx-cirrus",
            Self::Cirrocumulus => "wx-cirrocumulus",
            Self::Cirrostratus => "wx-cirrostratus",
            Self::Altocumulus => "wx-altocumulus",
            Self::Altostratus => "wx-altostratus",
            Self::Nimbostratus => "wx-nimbostratus",
            Self::Stratocumulus => "wx-stratocumulus",
            Self::Stratus => "wx-stratus",
            Self::Cumulus => "wx-cumulus",
            Self::Cumulonimbus => "wx-cumulonimbus",
        }
    }
}

/// What a layer's clouds are: how they look, and how they stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Species {
    /// Nothing in particular (weather made before there were species): a sheet's genus follows
    /// from its altitude.
    #[default]
    Plain,
    // Heaps: small cumulus over warm land, the same in rows along the wind, trade wind cumulus
    // over a warm sea, tall ones, rings of them in cold air over a sea, shreds under rain,
    // altocumulus with turrets, and lens-shaped ones in the lee of mountains.
    Fair,
    Streets,
    Trade,
    Towering,
    OpenCells,
    Fractus,
    Castellanus,
    Lenticular,
    // Sheets.
    Stratus,
    Stratocumulus,
    Nimbostratus,
    Altostratus,
    Altocumulus,
    // Storm cells: scattered, in lines, and few but huge.
    AirMass,
    Squall,
    Supercell,
    // High ice clouds.
    Cirrus,
    Cirrocumulus,
    Cirrostratus,
}

/// How one heap or storm cell is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Form {
    /// A ragged shred.
    Fractus,
    /// Flatter than wide, about as tall as wide, taller.
    Humilis,
    Mediocris,
    Congestus,
    /// Turrets in a row on one base.
    Castellanus,
    Lenticular,
    /// A storm cell still boiling up, one with its anvil, and a giant with a wide one.
    Calvus,
    Capillatus,
    Supercell,
}

/// The noise a sheet is made of: covered where it exceeds the threshold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetField {
    /// Octaves: lattice size in map units and weight (the weights add up to 1).
    pub octaves: [(f32, f32); 3],
    /// Direction (cosine, sine; map x east, y south) along which the clouds are drawn out, and
    /// how many times.
    pub along: (f32, f32),
    pub stretch: f32,
}

impl SheetField {
    /// The field 0..1 of `seed` at a map position (palette.wgsl `stratus_field`).
    pub fn at(&self, x: f32, y: f32, seed: u32) -> f32 {
        let (c, s) = self.along;
        let (u, v) = ((x * c + y * s) / self.stretch, y * c - x * s);
        self.octaves
            .iter()
            .enumerate()
            .map(|(k, &(cell, weight))| weight * value_noise(u / cell, v / cell, seed + k as u32))
            .sum()
    }

    /// Its smallest billows' size (map units).
    fn finest(&self) -> f32 {
        self.octaves.iter().filter(|o| o.1 >= 0.1).map(|o| o.0).fold(f32::MAX, f32::min)
    }
}

/// One cloud layer; coverage 0 = absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Layer {
    /// Share of the sky covered, percent.
    pub cover: u8,
    pub base_ft: i32,
    pub top_ft: i32,
    /// Seed of the layer's clouds; 0: the weather's seed.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub seed: u32,
    #[serde(default)]
    pub species: Species,
    /// The wind that shaped it: where it blew from (degrees true) and its speed (knots).
    #[serde(default)]
    pub wind_deg: u16,
    #[serde(default)]
    pub wind_kt: u8,
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

impl Layer {
    pub fn new(cover: i32, base_ft: i32, top_ft: i32) -> Self {
        Self { cover: cover.clamp(0, 100) as u8, base_ft, top_ft, ..Default::default() }
    }

    pub fn present(&self) -> bool {
        self.cover > 0
    }

    /// Its coverage (percent) at an hour of the day: the clouds the warm ground makes shrink away
    /// with the sun.
    pub fn cover_at(&self, hour: f32) -> f32 {
        let night = match self.species {
            Species::Fair => 0.3,
            Species::Streets | Species::Towering => 0.6,
            _ => 1.0,
        };
        self.cover as f32 * (night + (1.0 - night) * climate::heating(hour))
    }

    /// Where its wind blows to, as a map direction (x east, y south).
    pub fn downwind(&self) -> (f32, f32) {
        let to = (self.wind_deg as f32 + 180.0).to_radians();
        (to.sin(), -to.cos())
    }

    /// How a sheet of its species is made.
    pub fn sheet_field(&self) -> SheetField {
        // Rolls across a fresh wind at height, along it lower down.
        let (dx, dy) = self.downwind();
        let across = (-dy, dx);
        let (octaves, along, stretch) = match self.species {
            Species::Altocumulus => {
                let rolls = if self.wind_kt >= 12 { 2.6 } else { 1.2 };
                ([(620.0, 0.52), (44.0, 0.34), (19.0, 0.14)], across, rolls)
            }
            Species::Stratocumulus => {
                let rolls = if self.wind_kt >= 10 { 2.2 } else { 1.0 };
                ([(560.0, 0.42), (112.0, 0.42), (40.0, 0.16)], (dx, dy), rolls)
            }
            Species::Stratus => ([(900.0, 0.62), (260.0, 0.28), (60.0, 0.10)], (dx, dy), 1.3),
            Species::Altostratus => ([(1500.0, 0.66), (420.0, 0.26), (90.0, 0.08)], (dx, dy), 2.0),
            Species::Nimbostratus => ([(1100.0, 0.62), (300.0, 0.28), (70.0, 0.10)], (dx, dy), 1.4),
            _ => ([(512.0, 0.6), (160.0, 0.3), (48.0, 0.1)], (1.0, 0.0), 1.0),
        };
        SheetField { octaves, along, stretch }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Weather {
    /// The preset the layers were rolled from.
    pub sky: Sky,
    pub cumulus: Layer,
    pub stratus: Layer,
    pub cumulonimbus: Layer,
    /// Ice clouds high over the others: they hide nothing.
    #[serde(default)]
    pub high: Layer,
    /// Visibility under the clouds.
    pub vis_km: i32,
    /// Seed of the cloud fields.
    pub seed: u32,
    /// Stratus noise threshold (0..65535 for 0..1): covered where the field reaches it.
    pub stratus_threshold: u16,
    /// The theater whose ground the clouds know ([`ground`]); none: flat land.
    #[serde(default)]
    pub theater: Option<u8>,
}

/// One cloud of the cumulus or cumulonimbus field (map units, feet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cloud {
    pub kind: CloudKind,
    pub form: Form,
    /// Grid square (of the kind's grid) and the cloud's slot in it (0: the main one).
    pub gx: i32,
    pub gy: i32,
    pub slot: u8,
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub base_ft: i32,
    pub top_ft: i32,
    /// The cloud exists while the layer's coverage exceeds this (0..99).
    pub rank: u8,
}

/// What a grid square's clouds have in common.
struct Site {
    seed: u64,
    /// The main cloud's place.
    x: i32,
    y: i32,
    /// Added to each cloud's rank, and how much its own number counts (1: all of it).
    rank: f32,
    own: f32,
    /// 0..1: how big (Plain and Towering) and how tall the clouds grow here.
    cluster: f32,
    vigour: f32,
    /// How much higher than elsewhere the bases are, over high ground.
    lift_ft: i32,
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Lattice value 0..1 of the stratus noise (same integer hash as palette.wgsl `value_hash`).
fn value_hash(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = (ix as u32).wrapping_mul(0x8DA6_B343)
        ^ (iy as u32).wrapping_mul(0xD816_3841)
        ^ seed.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

/// Smooth value noise 0..1.
fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (x - fx, y - fy);
    let (ux, uy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let a = value_hash(ix, iy, seed);
    let b = value_hash(ix + 1, iy, seed);
    let c = value_hash(ix, iy + 1, seed);
    let d = value_hash(ix + 1, iy + 1, seed);
    let top = a + (b - a) * ux;
    let bottom = c + (d - c) * ux;
    top + (bottom - top) * uy
}

/// Value noise keeps near the middle: stretched over 0..1, so that its highs and lows stand out.
fn spread(v: f32) -> f32 {
    let t = ((v - 0.25) / 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far from the walls between the cells of `size` map units a place is, 0 at a wall .. 1 in
/// a cell's middle: the share of the area nearer to one, about.
fn open_cell(x: f32, y: f32, size: f32, seed: u32) -> f32 {
    let (u, v) = (x / size, y / size);
    let (iu, iv) = (u.floor() as i32, v.floor() as i32);
    let (mut first, mut second) = (f32::MAX, f32::MAX);
    for j in iv - 1..=iv + 1 {
        // Every other row half a cell along: six neighbours, not four.
        let row = 0.5 * (j & 1) as f32;
        for i in iu - 2..=iu + 1 {
            let cx = i as f32 + row + 0.15 + 0.7 * value_hash(i, j, seed);
            let cy = j as f32 + 0.15 + 0.7 * value_hash(i, j, seed ^ 0x5A5A);
            let d = ((u - cx).powi(2) + (v - cy).powi(2)).sqrt();
            if d < first {
                (first, second) = (d, first);
            } else if d < second {
                second = d;
            }
        }
    }
    let d = second - first;
    1.0 - (-2.4 * d - 1.6 * d * d).exp()
}

impl Weather {
    /// Rolls the weather for a mission from the generator's entry `holdrand` (own stream; the
    /// generator RNG is not touched), and its wind. `pick` forces the preset, `regime` the kind
    /// of sky (and with it the preset), `cover` the coverage of its main layer
    /// ([`Regime::mainly_sheet`]), `wind` the wind's strength; `month` and `hour` (local time)
    /// are the mission's.
    pub fn roll(holdrand: u32, roll: &Roll) -> (Self, Wind) {
        let mut r = MscRand::new(holdrand ^ 0x5745_4154);
        let odds = odds(roll.theater);
        let mut n = r.r(100);
        let rolled = Sky::ALL
            .into_iter()
            .zip(odds)
            .find(|&(_, p)| {
                n -= p as i32;
                n < 0
            })
            .map_or(Sky::Clear, |(s, _)| s);
        let sky = roll.regime.map(Regime::sky).or(roll.sky).unwrap_or(rolled);
        let seed = (r.rand() as u32) << 15 | r.rand() as u32;
        let wind = Wind::roll(roll.wind, sky, seed, roll.theater);
        let c = Conditions { theater: roll.theater, month: roll.month, hour: roll.hour, wind };
        let regime = roll.regime.unwrap_or_else(|| Regime::pick(sky, &c, seed));
        let mut w = Self::of_regime(regime, &c, seed);
        w.cumulus.cover = w.cumulus.cover_at(roll.hour).round() as u8;
        if let Some(c) = roll.cover {
            let main = if regime.mainly_sheet() { &mut w.stratus } else { &mut w.cumulus };
            if main.top_ft > 0 {
                main.cover = c.min(100);
            }
        }
        w.stratus_threshold = w.threshold_for(w.stratus.cover);
        (w, wind)
    }

    /// Stratus field threshold covering `cover` percent of the map.
    fn threshold_for(&self, cover: u8) -> u16 {
        self.stratus_thresholds()[cover.min(100) as usize]
    }

    /// Stratus field thresholds covering 0..=100 percent of the map (from a sample grid).
    pub fn stratus_thresholds(&self) -> [u16; 101] {
        let field = self.stratus.sheet_field();
        let seed = self.layer_seed(CloudKind::Stratus) & 0xFFFF;
        let mut v: Vec<f32> = (0..128)
            .flat_map(|j| (0..128).map(move |i| (i * 512 + 97, j * 512 + 211)))
            .map(|(x, y)| field.at(x as f32, y as f32, seed))
            .collect();
        v.sort_by(f32::total_cmp);
        std::array::from_fn(|cover| match cover {
            // Just above the field's highest sample (nothing covered).
            0 => ((v[v.len() - 1] * 65535.0) as u16).saturating_add(64),
            100 => 0,
            _ => (v[((100 - cover) * v.len() / 100).min(v.len() - 1)] * 65535.0) as u16,
        })
    }

    fn layer(&self, kind: CloudKind) -> &Layer {
        match kind {
            CloudKind::Cumulus => &self.cumulus,
            CloudKind::Stratus => &self.stratus,
            CloudKind::Cumulonimbus => &self.cumulonimbus,
        }
    }

    /// Seed of a layer's clouds.
    pub fn layer_seed(&self, kind: CloudKind) -> u32 {
        let l = self.layer(kind);
        if l.seed != 0 { l.seed } else { self.seed }
    }

    /// Stratus noise field 0..1 at a map position (palette.wgsl `stratus_field`).
    pub fn stratus_field(&self, x: f32, y: f32) -> f32 {
        let seed = self.layer_seed(CloudKind::Stratus) & 0xFFFF;
        self.stratus.sheet_field().at(x, y, seed)
    }

    /// Stratus covers this map position (whatever the altitude).
    pub fn stratus_at(&self, x: f32, y: f32) -> bool {
        self.stratus.present()
            && self.stratus_field(x, y) * 65535.0 >= self.stratus_threshold as f32
    }

    /// Any clouds at all but the high ones (a clear sky is classic).
    pub fn any(&self) -> bool {
        self.cumulus.present() || self.stratus.present() || self.cumulonimbus.present()
    }

    pub fn has_storms(&self) -> bool {
        self.cumulonimbus.present()
    }

    /// Rain falls from the sheet.
    pub fn sheet_rains(&self) -> bool {
        match self.stratus.species {
            Species::Nimbostratus => true,
            Species::Plain => self.sky == Sky::Storm,
            _ => false,
        }
    }

    /// What a layer's clouds are called.
    pub fn genus(&self, kind: CloudKind) -> Genus {
        let l = self.layer(kind);
        match (kind, l.species) {
            (CloudKind::Cumulonimbus, _) => Genus::Cumulonimbus,
            (CloudKind::Cumulus, Species::Castellanus | Species::Lenticular) => Genus::Altocumulus,
            (CloudKind::Cumulus, _) => Genus::Cumulus,
            (_, Species::Altocumulus) => Genus::Altocumulus,
            (_, Species::Altostratus) => Genus::Altostratus,
            (_, Species::Nimbostratus) => Genus::Nimbostratus,
            (_, Species::Stratocumulus) => Genus::Stratocumulus,
            (_, Species::Stratus) => Genus::Stratus,
            _ if l.base_ft >= 6500 => Genus::Altostratus,
            _ if l.cover >= 90 => Genus::Stratus,
            _ => Genus::Stratocumulus,
        }
    }

    fn high_genus(&self) -> Genus {
        match self.high.species {
            Species::Cirrocumulus => Genus::Cirrocumulus,
            Species::Cirrostratus => Genus::Cirrostratus,
            _ => Genus::Cirrus,
        }
    }

    /// The briefing line, e.g. "Weather: broken - cumulus 55% from 3500 ft, stratocumulus
    /// 40% 9000-11000 ft, visibility 25 km." (in the player's language).
    pub fn describe(&self) -> String {
        use stealth_i18n::t;
        if !self.any() && !self.high.present() {
            return t!("wx-clear", vis = self.vis_km);
        }
        let mut parts = Vec::new();
        for (genus, l, top) in [
            (Genus::Cumulonimbus, self.cumulonimbus, false),
            (self.genus(CloudKind::Cumulus), self.cumulus, false),
            (self.genus(CloudKind::Stratus), self.stratus, true),
            (self.high_genus(), self.high, false),
        ] {
            if !l.present() {
                continue;
            }
            let name = t!(genus.key());
            parts.push(if top {
                t!("wx-layer-top", name = name, cover = l.cover, base = l.base_ft, top = l.top_ft)
            } else {
                t!("wx-layer", name = name, cover = l.cover, base = l.base_ft)
            });
        }
        let preset = t!(&format!("wx-sky-{}", self.sky.name().to_ascii_lowercase()));
        t!("wx-line", sky = preset, layers = parts.join(", "), vis = self.vis_km)
    }

    fn grid(kind: CloudKind) -> i32 {
        if kind == CloudKind::Cumulonimbus { STORM_CELL } else { CELL }
    }

    /// How far a cloud may reach from the middle of its square (map units).
    fn reach(&self, kind: CloudKind) -> i32 {
        Self::grid(kind) * if self.layer(kind).species == Species::Plain { 1 } else { 2 }
    }

    /// The main cumulus or cumulonimbus cloud in grid square (gx, gy) of that kind's grid, if
    /// any (a storm cell is the only one in its square).
    pub fn cloud(&self, kind: CloudKind, gx: i32, gy: i32) -> Option<Cloud> {
        self.cloud_slot(kind, gx, gy, 0)
    }

    /// The cloud `slot` of grid square (gx, gy), if there is one.
    pub fn cloud_slot(&self, kind: CloudKind, gx: i32, gy: i32, slot: u8) -> Option<Cloud> {
        self.clouds_in(kind, gx, gy).find(|c| c.slot == slot)
    }

    /// The clouds of grid square (gx, gy).
    pub fn clouds_in(&self, kind: CloudKind, gx: i32, gy: i32) -> impl Iterator<Item = Cloud> + '_ {
        let slots = match kind {
            CloudKind::Cumulus => CUMULUS_SLOTS,
            CloudKind::Cumulonimbus => 1,
            CloudKind::Stratus => 0,
        };
        let site =
            (slots > 0 && self.layer(kind).present()).then(|| self.site(kind, gx, gy)).flatten();
        (0..slots).filter_map(move |slot| {
            let site = site.as_ref()?;
            if kind == CloudKind::Cumulus {
                self.heap(site, gx, gy, slot)
            } else {
                self.storm_cell(site, gx, gy)
            }
        })
    }

    /// Where the clouds of a square stand and how well they grow there. Each cloud has a rank,
    /// the coverage from which it is there: its own number 0..99, moved by the species' pattern
    /// about evenly either way, so that the share of clouds follows the coverage, and by the
    /// ground (over land that has them, more of them stand on the mountains). `None` where a
    /// species that keeps its distance has no place for one.
    fn site(&self, kind: CloudKind, gx: i32, gy: i32) -> Option<Site> {
        let layer = self.layer(kind);
        let cell = Self::grid(kind);
        let salt = if kind == CloudKind::Cumulonimbus { 0x5354_4F52_4D00_0000 } else { 0 };
        let seed = ((self.layer_seed(kind) as u64) << 32)
            ^ ((gx as u16 as u64) << 16)
            ^ gy as u16 as u64
            ^ salt;
        let main = mix(seed);
        // Anywhere in the square, so that the grid doesn't show.
        let room = if layer.species == Species::Plain { cell / 2 } else { cell };
        let off = |shift: u32| ((main >> shift) % room as u64) as i32 - room / 2;
        let (mut x, mut y) =
            ((gx * cell + cell / 2 + off(16)) as f32, (gy * cell + cell / 2 + off(24)) as f32);
        // Those that stand far apart have places of their own.
        match layer.species {
            Species::Lenticular => (x, y) = self.lone_place(kind, gx, gy, (WAVE, LENS_ROW))?,
            Species::Supercell => {
                (x, y) = self.lone_place(kind, gx, gy, (SUPERCELL, SUPERCELL))?;
            }
            _ => {}
        }
        let noise = |cell: f32, x: f32, y: f32, salt: u32| {
            spread(value_noise(x / cell, y / cell, self.layer_seed(kind) ^ salt))
        };
        let cluster = value_noise(
            gx as f32 / CLUSTER_CELLS,
            gy as f32 / CLUSTER_CELLS,
            self.layer_seed(kind) ^ 0xC1C1,
        );
        let cluster = spread(cluster);
        let here = ground::at(self.theater.map(usize::from), x, y);
        // 0 over low ground .. 1 over high mountains.
        let height = (here.height_ft / 4000.0).min(1.0);
        let mut vigour = noise(VIGOUR_CELL, x, y, 0x7160);
        // Along and across the wind.
        let (dx, dy) = layer.downwind();
        let turned = |x: f32, y: f32| (x * dx + y * dy, y * dx - x * dy);
        let (own, rank);
        match layer.species {
            Species::Fair => {
                own = 1.0;
                rank = (0.5 - cluster) * 60.0 + 45.0 * here.sea - 25.0 * height;
                vigour += 0.4 * height - 0.2 * here.sea;
            }
            Species::Streets => {
                // Onto the nearest street, which wanders a little and has gaps.
                let (u, v) = turned(x, y);
                let wander = |u: f32| 0.5 * STREET * (noise(2400.0, u, 0.0, 0x57E1) - 0.5);
                let line = ((v - wander(u)) / STREET).round();
                let to = line * STREET + wander(u) + 0.2 * (v - wander(u) - line * STREET);
                (x, y) = (x - (to - v) * dy, y + (to - v) * dx);
                let along = noise(1100.0, u, line * 1100.0, 0x57E2);
                own = 0.8;
                rank = 10.0 + (0.5 - along) * 70.0 + 20.0 * here.sea - 15.0 * height;
                vigour += 0.3 * height;
            }
            Species::Trade => {
                own = 1.0;
                rank = (0.5 - cluster) * 60.0 + 5.0 * (here.land - here.sea);
            }
            Species::Towering => {
                own = 1.0;
                rank = (0.5 - cluster) * 75.0 + 12.0 * here.sea - 30.0 * height;
                vigour = 0.5 * vigour + 0.5 * cluster + 0.4 * height - 0.15 * here.sea;
            }
            Species::OpenCells => {
                let seed = self.layer_seed(kind) ^ 0x0CE1;
                own = 0.25;
                // They die out inland.
                rank = 75.0 * open_cell(x, y, OPEN_CELL, seed) + 45.0 * here.land;
                vigour -= 0.4 * here.land;
            }
            Species::Castellanus => {
                own = 0.8;
                rank = 10.0 + (0.5 - noise(1300.0, x, y, 0xCA57)) * 75.0;
            }
            Species::Lenticular => {
                // On the crests of the waves behind the mountains, the biggest on the first ones.
                let waves = LEE.iter().map(|&(d, left)| {
                    let up = ground::at(self.theater.map(usize::from), x - dx * d, y - dy * d);
                    let over = (up.height_ft - 0.5 * here.height_ft - 700.0) / 1500.0;
                    left * over.clamp(0.0, 1.0)
                });
                let waves = if self.theater.is_some() { waves.fold(0.0, f32::max) } else { vigour };
                own = 0.35;
                rank = if waves > 0.0 { 20.0 * (1.0 - waves) } else { 100.0 };
                vigour = waves;
            }
            Species::AirMass => {
                own = 1.0;
                rank = (0.5 - cluster) * 30.0 + 12.0 * here.sea - 10.0 * height;
            }
            // Nearly every place has its own.
            Species::Supercell => {
                own = 0.04;
                rank = 0.0;
            }
            Species::Squall => {
                let (u, v) = turned(x, y);
                let line = u / SQUALL_LINE + 0.12 * noise(6000.0, v, 0.0, 0x541A) + cluster * 0.01;
                own = 0.12;
                rank = 88.0 * (2.0 * (line - line.floor()) - 1.0).abs();
            }
            Species::Fractus => {
                own = 1.0;
                rank = (0.5 - cluster) * 40.0;
            }
            _ => {
                own = 1.0;
                rank = if kind == CloudKind::Cumulus { (0.5 - cluster) * 70.0 } else { 0.0 };
            }
        }
        // The bases rise with the ground.
        let lift_ft = match layer.species {
            Species::Castellanus | Species::Lenticular | Species::Plain => 0,
            _ => ((0.55 * here.height_ft / 100.0) as i32 * 100).min(LIFT_FT),
        };
        Some(Site {
            seed,
            x: x as i32,
            y: y as i32,
            rank,
            own,
            cluster,
            vigour: vigour.clamp(0.0, 1.0),
            lift_ft,
        })
    }

    /// The one place for a cloud in a field of `apart` map units along and across the wind, never
    /// near the field's edge, if it lies in square (gx, gy).
    fn lone_place(
        &self,
        kind: CloudKind,
        gx: i32,
        gy: i32,
        apart: (f32, f32),
    ) -> Option<(f32, f32)> {
        let (dx, dy) = self.layer(kind).downwind();
        let cell = Self::grid(kind);
        let (cx, cy) = ((gx * cell + cell / 2) as f32, (gy * cell + cell / 2) as f32);
        // (The place is farther from the field's edge than the square's middle from its corners:
        // no need to look into the fields beside it.)
        let i = ((cx * dx + cy * dy) / apart.0).floor();
        let j = ((cy * dx - cx * dy) / apart.1).floor();
        let h = mix(((self.layer_seed(kind) as u64) << 32)
            ^ ((i as i32 as u16 as u64) << 16)
            ^ j as i32 as u16 as u64
            ^ 0x1E45_0000_0000);
        let own = |shift: u32| 0.33 + 0.34 * ((h >> shift) & 0xFFFF) as f32 / 65535.0;
        let (u, v) = ((i + own(8)) * apart.0, (j + own(32)) * apart.1);
        let (x, y) = (u * dx - v * dy, u * dy + v * dx);
        let inside = |p: f32, g: i32| (p as i32).div_euclid(cell) == g;
        (inside(x, gx) && inside(y, gy)).then_some((x, y))
    }

    /// Storm cell of a square of their grid, if there is one.
    fn storm_cell(&self, site: &Site, gx: i32, gy: i32) -> Option<Cloud> {
        let layer = &self.cumulonimbus;
        let h = mix(site.seed);
        let f = |shift: u32, n: u64| ((h >> shift) % n) as i32;
        let rank = ((h % 100) as f32 * site.own + site.rank).clamp(0.0, 99.0) as u8;
        if rank >= layer.cover {
            return None;
        }
        let young = (h >> 48) % 100;
        let form = match layer.species {
            Species::Supercell => Form::Supercell,
            Species::Squall => Form::Capillatus,
            Species::AirMass if young < 40 => Form::Calvus,
            _ if young < 35 => Form::Calvus,
            _ => Form::Capillatus,
        };
        // Those still growing are lower.
        let height = (layer.top_ft - layer.base_ft) as f32;
        let height = if form == Form::Calvus { 0.72 * height } else { height };
        let height = (height as i32 - f(40, 8) * 800).max(12_000);
        // Several cells grown together: wider than tall, even without the anvil.
        let r = (height as f32 / FT * (0.58 + 0.0022 * f(8, 100) as f32)).min(700.0) as i32;
        Some(Cloud {
            kind: CloudKind::Cumulonimbus,
            form,
            gx,
            gy,
            slot: 0,
            x: site.x,
            y: site.y,
            r,
            base_ft: layer.base_ft + site.lift_ft + f(50, 6) * 150,
            top_ft: layer.base_ft + height,
            rank,
        })
    }

    /// Cumulus (or altocumulus heap) `slot` of a square, if there is one.
    fn heap(&self, site: &Site, gx: i32, gy: i32, slot: u8) -> Option<Cloud> {
        let layer = &self.cumulus;
        let hash = |s: u64| mix(site.seed ^ (s << 56));
        let h = hash(slot as u64);
        let unit = |h: u64, shift: u32| ((h >> shift) & 0xFFFF) as f32 / 65535.0;
        let stack = layer.species == Species::Lenticular;
        let rank = (h % 100) as f32 * site.own + site.rank;
        // A plate only lies over the one under it, and most lie alone.
        let under = if stack && slot > 0 {
            let main = (hash(0) % 100) as f32 * site.own + site.rank;
            main.max(rank) + 11.0 * slot as f32
        } else {
            rank
        };
        let rank = under.clamp(0.0, 99.0) as u8;
        if rank >= layer.cover {
            return None;
        }
        // The main cloud's radius and the others' (shares of a square, and how rare the big
        // ones are), and the clouds' height over their width.
        let (main, others, aspect) = match layer.species {
            Species::Fair => ((0.12, 0.18, 1.4), (0.05, 0.10), (0.18, 0.42)),
            Species::Streets => ((0.15, 0.17, 1.2), (0.08, 0.12), (0.18, 0.42)),
            Species::Trade => ((0.10, 0.20, 1.7), (0.05, 0.09), (0.20, 0.44)),
            Species::Towering => ((0.24, 0.66, 2.0), (0.12, 0.22), (0.30, 0.52)),
            Species::OpenCells => ((0.20, 0.30, 1.5), (0.10, 0.17), (0.24, 0.46)),
            Species::Fractus => ((0.07, 0.14, 1.3), (0.04, 0.08), (0.12, 0.16)),
            Species::Castellanus => ((0.22, 0.30, 1.2), (0.12, 0.14), (0.17, 0.10)),
            Species::Lenticular => ((0.85, 0.95, 1.3), (0.50, 0.60), (0.08, 0.06)),
            _ => ((0.18, 0.36, 1.8), (0.06, 0.16), (0.28, 0.66)),
        };
        let plain = layer.species == Species::Plain;
        let grown = match layer.species {
            Species::Plain => 0.8 + 0.5 * site.cluster,
            Species::Lenticular => 0.7 + 0.4 * site.vigour,
            _ => 0.75 + 0.5 * site.vigour,
        };
        // The main cloud near the square's middle, bigger where they grow well; the others
        // smaller, hugging it (they run together into one irregular cloud).
        let cell = CELL as f32;
        let main_r = cell * (main.0 + main.1 * unit(hash(0), 8).powf(main.2)) * grown;
        // No wider than the layer has room to grow them.
        let span = (layer.top_ft - layer.base_ft) as f32;
        let main_r = if stack { main_r } else { main_r.min(0.75 * span / FT) };
        let (x, y, r, tall) = if slot == 0 {
            (site.x, site.y, main_r, 1.0)
        } else if stack {
            // Over the main one, like plates.
            let r = main_r * (0.95 - 0.18 * slot as f32 - 0.1 * unit(h, 8));
            let shift = |k: u32| ((unit(h, k) - 0.5) * 0.3 * main_r) as i32;
            (site.x + shift(16), site.y + shift(32), r, 1.0)
        } else {
            let r = cell * (others.0 + others.1 * unit(h, 8).powf(1.3)) * grown;
            let a = unit(h, 16) * std::f32::consts::TAU;
            let d = main_r * (0.7 + 0.7 * unit(h, 32)) + 0.4 * r;
            let (mut ox, mut oy) = (a.cos() * d, a.sin() * d);
            if layer.species == Species::Streets {
                // Up or down the street.
                let (dx, dy) = layer.downwind();
                let d = if ox < 0.0 { -1.5 * d } else { 1.5 * d };
                (ox, oy) = (dx * d + 0.25 * ox, dy * d + 0.25 * oy);
            }
            (site.x + ox as i32, site.y + oy as i32, r, 0.35 + 0.45 * unit(h, 48))
        };
        let width = 2.0 * r * FT;
        // How tall for its width: anything the species allows, more where they grow well.
        let own = unit(mix(h), 0).powf(1.5);
        let share = if plain { own } else { 0.55 * own + 0.45 * site.vigour };
        let tallest = width * (aspect.0 + aspect.1 * share);
        let (base, height) = if stack {
            (layer.base_ft + slot as i32 * 2800 + (unit(h, 40) * 500.0) as i32, tallest)
        } else {
            // The widest reach the top of the layer.
            let wide = r / (0.75 * span / FT);
            let height = (span * (0.4 + 0.6 * unit(h, 24).max(wide)) * tall).min(tallest);
            // One level, the condensation level (the shreds hang anywhere).
            let ragged = match layer.species {
                Species::Fractus | Species::Towering | Species::Plain => 7,
                _ => 4,
            };
            (layer.base_ft + ((h >> 40) % (ragged + 1)) as i32 * 100, height)
        };
        let base = base + site.lift_ft;
        let form = match layer.species {
            Species::Fractus => Form::Fractus,
            Species::Castellanus => Form::Castellanus,
            Species::Lenticular => Form::Lenticular,
            // Some of the small ones are shreds, forming or drying up.
            _ if slot > 0 && !plain && unit(h, 36) < 0.22 => Form::Fractus,
            _ => match height / width {
                a if a < 0.40 => Form::Humilis,
                a if a < 0.56 => Form::Mediocris,
                _ => Form::Congestus,
            },
        };
        // Shreds lie flat.
        let height = if form == Form::Fractus { height.min(0.28 * width) } else { height };
        let height = (height as i32).max(300);
        Some(Cloud {
            kind: CloudKind::Cumulus,
            form,
            gx,
            gy,
            slot,
            x,
            y,
            r: (r as i32).max(8),
            base_ft: base,
            top_ft: base + height,
            rank,
        })
    }

    /// Cumulus and cumulonimbus whose centre is within `radius` map units of (x, y).
    pub fn clouds_near(&self, x: i32, y: i32, radius: i32) -> impl Iterator<Item = Cloud> + '_ {
        let r2 = radius as i64 * radius as i64;
        [CloudKind::Cumulus, CloudKind::Cumulonimbus]
            .into_iter()
            .flat_map(move |kind| {
                let cell = Self::grid(kind);
                // (Some stand outside their square.)
                let far = radius + self.reach(kind) - cell;
                let (gx0, gx1) = ((x - far).div_euclid(cell), (x + far).div_euclid(cell));
                let (gy0, gy1) = ((y - far).div_euclid(cell), (y + far).div_euclid(cell));
                (gy0..=gy1).flat_map(move |gy| {
                    (gx0..=gx1).flat_map(move |gx| self.clouds_in(kind, gx, gy))
                })
            })
            .filter(move |c| {
                let (dx, dy) = ((c.x - x) as i64, (c.y - y) as i64);
                dx * dx + dy * dy <= r2
            })
    }

    /// Whether (x, y, alt_ft) is inside a cloud.
    pub fn in_cloud(&self, x: i32, y: i32, alt_ft: i32) -> bool {
        if (self.stratus.base_ft..=self.stratus.top_ft).contains(&alt_ft)
            && self.stratus_at(x as f32, y as f32)
        {
            return true;
        }
        self.clouds_near(x, y, STORM_CELL).any(|c| {
            let (dx, dy) = ((c.x - x) as i64, (c.y - y) as i64);
            dx * dx + dy * dy <= (c.r as i64).pow(2) && (c.base_ft..=c.top_ft).contains(&alt_ft)
        })
    }

    /// Under the stratus layer where it is covered, or under a storm cell (shade, rain).
    pub fn under_cloud(&self, x: i32, y: i32, alt_ft: i32) -> bool {
        if self.stratus.present()
            && alt_ft < self.stratus.base_ft
            && self.stratus_at(x as f32, y as f32)
        {
            return true;
        }
        self.clouds_near(x, y, STORM_CELL).any(|c| {
            let (dx, dy) = ((c.x - x) as i64, (c.y - y) as i64);
            c.kind == CloudKind::Cumulonimbus
                && dx * dx + dy * dy <= (c.r as i64).pow(2)
                && alt_ft < c.base_ft
        })
    }

    /// Under a storm cell (rain, turbulence).
    pub fn under_storm(&self, x: i32, y: i32, alt_ft: i32) -> bool {
        self.clouds_near(x, y, STORM_CELL).any(|c| {
            let (dx, dy) = ((c.x - x) as i64, (c.y - y) as i64);
            c.kind == CloudKind::Cumulonimbus
                && dx * dx + dy * dy <= (c.r as i64).pow(2)
                && alt_ft < c.top_ft
        })
    }

    /// Whether the straight line between two points (map units, feet) misses every cloud.
    pub fn los_clear(&self, a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
        if !self.any() {
            return true;
        }
        !self.stratus_blocks(a, b)
            && !self.cells_block(CloudKind::Cumulus, a, b)
            && !self.cells_block(CloudKind::Cumulonimbus, a, b)
    }

    /// Samples the stratus field along the part of the line inside the layer (every km, or as
    /// fine as its billows).
    fn stratus_blocks(&self, a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
        let l = self.stratus;
        if !l.present() {
            return false;
        }
        let (lo, hi) = (a.2.min(b.2), a.2.max(b.2));
        if hi < l.base_ft || lo > l.top_ft {
            return false;
        }
        let dz = (b.2 - a.2) as f32;
        let (t0, t1) = if dz.abs() < 1.0 {
            (0.0, 1.0)
        } else {
            let (ta, tb) = ((l.base_ft - a.2) as f32 / dz, (l.top_ft - a.2) as f32 / dz);
            (ta.min(tb).max(0.0), ta.max(tb).min(1.0))
        };
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let len = (dx * dx + dy * dy).sqrt() * (t1 - t0);
        let field = l.sheet_field();
        let seed = self.layer_seed(CloudKind::Stratus) & 0xFFFF;
        let n = ((len / field.finest().min(64.0)) as usize).clamp(1, 64);
        (0..=n).any(|i| {
            let t = t0 + (t1 - t0) * i as f32 / n as f32;
            let v = field.at(a.0 as f32 + dx * t, a.1 as f32 + dy * t, seed);
            v * 65535.0 >= self.stratus_threshold as f32
        })
    }

    fn cells_block(&self, kind: CloudKind, a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
        let layer = self.layer(kind);
        if !layer.present() {
            return false;
        }
        let (lo, hi) = (a.2.min(b.2), a.2.max(b.2));
        // Under all of them or over all of them (they stand higher over high ground).
        if hi < layer.base_ft || lo > layer.top_ft.max(layer.base_ft + 8000) + LIFT_FT {
            return false;
        }
        let (ax, ay) = (a.0 as f64, a.1 as f64);
        let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let len2 = dx * dx + dy * dy;
        let cell = Self::grid(kind);
        let reach = self.reach(kind);
        let (gx0, gx1) =
            ((a.0.min(b.0) - reach).div_euclid(cell), (a.0.max(b.0) + reach).div_euclid(cell));
        let (gy0, gy1) =
            ((a.1.min(b.1) - reach).div_euclid(cell), (a.1.max(b.1) + reach).div_euclid(cell));
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                // Skip squares far from the line before hashing.
                let (cx, cy) = ((gx * cell + cell / 2) as f64, (gy * cell + cell / 2) as f64);
                let t = if len2 > 0.0 {
                    (((cx - ax) * dx + (cy - ay) * dy) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (px, py) = (ax + dx * t - cx, ay + dy * t - cy);
                if px * px + py * py > (reach as f64).powi(2) {
                    continue;
                }
                for c in self.clouds_in(kind, gx, gy) {
                    if hi < c.base_ft || lo > c.top_ft {
                        continue;
                    }
                    // Part of the segment inside the cloud's circle: |a + d t - c| < r.
                    let (fx, fy) = (ax - c.x as f64, ay - c.y as f64);
                    let rr = (c.r as f64).powi(2);
                    let (t0, t1) = if len2 > 0.0 {
                        let bq = fx * dx + fy * dy;
                        let disc = bq * bq - len2 * (fx * fx + fy * fy - rr);
                        if disc < 0.0 {
                            continue;
                        }
                        let s = disc.sqrt();
                        (((-bq - s) / len2).max(0.0), ((-bq + s) / len2).min(1.0))
                    } else if fx * fx + fy * fy <= rr {
                        (0.0, 1.0)
                    } else {
                        continue;
                    };
                    if t0 > t1 {
                        continue;
                    }
                    let alt = |t: f64| a.2 as f64 + (b.2 - a.2) as f64 * t;
                    let (z0, z1) = (alt(t0).min(alt(t1)), alt(t0).max(alt(t1)));
                    if z0 <= c.top_ft as f64 && z1 >= c.base_ft as f64 {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// A single stratus layer (tests and tools).
    pub fn stratus_layer(base_ft: i32, top_ft: i32, cover: u8, seed: u32) -> Self {
        let mut w = Self { sky: Sky::Overcast, vis_km: 20, seed, ..Default::default() };
        w.stratus = Layer::new(cover as i32, base_ft, top_ft);
        w.stratus_threshold = w.threshold_for(w.stratus.cover);
        w
    }
}

/// What a mission's weather is rolled for ([`Weather::roll`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct Roll {
    /// Index into [`crate::THEATER_NAMES`].
    pub theater: usize,
    /// 1-12, and the local time, 0..24.
    pub month: u8,
    pub hour: f32,
    /// What was chosen; `None` rolls it.
    pub sky: Option<Sky>,
    pub regime: Option<Regime>,
    pub cover: Option<u8>,
    pub wind: Option<WindLevel>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cumulus(cover: i32) -> Weather {
        Weather {
            sky: Sky::Broken,
            cumulus: Layer::new(cover, 3000, 8000),
            vis_km: 20,
            seed: 1234,
            ..Default::default()
        }
    }

    /// The same with clouds of a species, over no theater, the wind from the west.
    fn heaps(species: Species, cover: i32) -> Weather {
        let mut w = cumulus(cover);
        w.cumulus = Layer { species, wind_deg: 270, wind_kt: 20, ..w.cumulus };
        w
    }

    fn day(theater: usize) -> Roll {
        let month = climate::month(theater, Default::default());
        Roll { theater, month, hour: 13.0, ..Default::default() }
    }

    fn roll(seed: u32, r: &Roll) -> Weather {
        Weather::roll(seed, r).0
    }

    fn all(w: &Weather, kind: CloudKind, n: i32) -> Vec<Cloud> {
        (0..n)
            .flat_map(|y| (0..n).map(move |x| (x, y)))
            .flat_map(|(x, y)| w.clouds_in(kind, x, y).collect::<Vec<_>>())
            .collect()
    }

    #[test]
    fn roll_is_deterministic_and_respects_pick() {
        for t in 0..12 {
            assert_eq!(roll(0xABCD, &day(t)), roll(0xABCD, &day(t)));
            for s in Sky::ALL {
                assert_eq!(roll(0xABCD, &Roll { sky: Some(s), ..day(t) }).sky, s);
            }
        }
        let skies: std::collections::HashSet<_> =
            (0..500).map(|h| roll(h * 7919, &day(4)).sky).collect();
        assert_eq!(skies.len(), 5);
        // Picking the preset that would have been rolled gives the same weather.
        let w = roll(77, &day(3));
        assert_eq!(roll(77, &Roll { sky: Some(w.sky), ..day(3) }), w);
    }

    #[test]
    fn coverage_is_the_main_layers() {
        let with = |sky, cover| roll(5, &Roll { sky: Some(sky), cover: Some(cover), ..day(3) });
        assert_eq!(with(Sky::Overcast, 60).stratus.cover, 60);
        assert!(with(Sky::Storm, 60).cumulonimbus.present());
        assert!(!with(Sky::Clear, 60).any());
        for r in Regime::ALL.into_iter().filter(|r| r.sky() != Sky::Clear) {
            let w = roll(9, &Roll { regime: Some(r), cover: Some(33), ..day(1) });
            assert_eq!(w.sky, r.sky());
            assert!(w.any(), "{r:?}");
            let main = if r.mainly_sheet() { w.stratus } else { w.cumulus };
            assert_eq!(main.cover, 33, "{r:?}");
        }
    }

    /// Every kind of sky comes somewhere, and only where nature allows it.
    #[test]
    fn skies_fit_the_place_and_the_time() {
        let mut seen = std::collections::HashSet::new();
        let mut each = |c: &Conditions| {
            for sky in Sky::ALL {
                for seed in 0..60u32 {
                    let r = Regime::pick(sky, c, seed.wrapping_mul(0x9E37_79B9));
                    assert_eq!(r.sky(), sky);
                    assert!(r.weight(c) > 0.0, "{r:?} under {c:?}");
                    seen.insert(r);
                    let zone = c.zone();
                    match r {
                        Regime::MountainWaves => {
                            assert!(c.shares().1 > regime::MOUNTAINS && c.wind.kt >= 14.0)
                        }
                        Regime::TradeCumulus => assert_eq!(zone, climate::Zone::Tropical),
                        Regime::OpenCells => assert!(c.warmth() < 7.0 && c.shares().0 < 0.85),
                        Regime::LowStratus => assert!(c.wind.kt < 11.0),
                        Regime::SquallLine => assert!(c.wind.kt >= 11.0),
                        Regime::Supercells => {
                            assert!(c.wind.kt >= 14.0);
                            assert!(match zone {
                                climate::Zone::Temperate => c.warmth() > 14.0,
                                climate::Zone::Tropical => (3..=5).contains(&c.month),
                                _ => false,
                            });
                        }
                        Regime::AirMassStorms => assert!(c.warmth() > 13.0),
                        _ => {}
                    }
                }
            }
        };
        for theater in 0..12 {
            for month in [1, 4, 7, 10] {
                for hour in [3.0, 8.0, 14.0] {
                    for kt in [2.0, 9.0, 16.0, 28.0] {
                        let wind = Wind { kt, ..Default::default() };
                        each(&Conditions { theater, month, hour, wind });
                    }
                }
            }
        }
        assert_eq!(seen.len(), Regime::ALL.len(), "{seen:?}");
    }

    #[test]
    fn all_ten_genera_come() {
        let mut seen = std::collections::HashSet::new();
        for r in Regime::ALL {
            for seed in 0..40 {
                let w = roll(seed, &Roll { regime: Some(r), ..day(3) });
                if w.high.present() {
                    seen.insert(w.high_genus());
                    assert!(w.high.base_ft > 15_000);
                    // Over every other layer but the storms.
                    assert!(w.high.base_ft > w.stratus.top_ft, "{r:?}: {w:?}");
                }
                for kind in [CloudKind::Cumulus, CloudKind::Stratus, CloudKind::Cumulonimbus] {
                    let l = w.layer(kind);
                    if l.present() {
                        assert!(l.top_ft > l.base_ft && l.base_ft >= 400, "{r:?}: {l:?}");
                        seen.insert(w.genus(kind));
                    }
                }
            }
        }
        assert_eq!(seen.len(), 10, "{seen:?}");
    }

    #[test]
    fn old_weather_keeps_its_names() {
        let old = r#"{"sky":"Broken","cumulus":{"cover":50,"base_ft":3000,"top_ft":8000},
            "stratus":{"cover":40,"base_ft":9000,"top_ft":11000},
            "cumulonimbus":{"cover":0,"base_ft":0,"top_ft":0},
            "vis_km":25,"seed":7,"stratus_threshold":30000}"#;
        let w: Weather = serde_json::from_str(old).unwrap();
        assert_eq!(w.genus(CloudKind::Stratus), Genus::Altostratus);
        assert_eq!(w.genus(CloudKind::Cumulus), Genus::Cumulus);
        assert!(!w.high.present() && !w.sheet_rains());
    }

    #[test]
    fn clear_never_blocks() {
        let w = Weather::default();
        assert!(w.los_clear((0, 0, 0), (5000, 5000, 20000)));
        assert!(!w.in_cloud(100, 100, 5000));
    }

    #[test]
    fn stratus_coverage_matches_percentage() {
        for species in [
            Species::Plain,
            Species::Stratus,
            Species::Stratocumulus,
            Species::Nimbostratus,
            Species::Altostratus,
            Species::Altocumulus,
        ] {
            for cover in [20u8, 50, 80, 100] {
                let mut w = Weather::stratus_layer(3000, 5000, cover, 4242);
                w.stratus = Layer { species, wind_deg: 200, wind_kt: 20, ..w.stratus };
                w.stratus_threshold = w.threshold_for(cover);
                let n = 200;
                let hits = (0..n * n)
                    .filter(|i| w.stratus_at((i % n * 300 + 50) as f32, (i / n * 300 + 70) as f32))
                    .count();
                let pct = hits * 100 / (n * n);
                assert!((pct as i32 - cover as i32).abs() <= 6, "{species:?} {cover}: {pct}%");
            }
        }
    }

    #[test]
    fn stratus_blocks_only_where_covered() {
        let w = Weather::stratus_layer(3000, 5000, 50, 4242);
        let points = || (0..5000).map(|i| (i * 61 % 60000, i * 97 % 60000));
        let (x, y) = points().find(|&(x, y)| w.stratus_at(x as f32, y as f32)).unwrap();
        assert!(!w.los_clear((x, y, 0), (x, y, 10000)));
        assert!(w.in_cloud(x, y, 4000));
        assert!(w.under_cloud(x, y, 1000));
        let (x, y) = points().find(|&(x, y)| !w.stratus_at(x as f32, y as f32)).expect("a gap");
        assert!(w.los_clear((x, y, 0), (x, y, 10000)));
        assert!(!w.under_cloud(x, y, 1000));
        // Below or above the layer never blocks.
        assert!(w.los_clear((0, 0, 0), (5000, 0, 2500)));
        assert!(w.los_clear((0, 0, 6000), (5000, 0, 20000)));
        // Full cover blocks every crossing.
        let o = Weather::stratus_layer(3000, 5000, 100, 1);
        assert!(!o.los_clear((123, 456, 0), (130, 460, 9000)));
    }

    const HEAPS: [Species; 9] = [
        Species::Plain,
        Species::Fair,
        Species::Streets,
        Species::Trade,
        Species::Towering,
        Species::OpenCells,
        Species::Fractus,
        Species::Castellanus,
        Species::Lenticular,
    ];

    #[test]
    fn every_heap_blocks_through_its_middle() {
        for species in HEAPS {
            let s = heaps(species, 55);
            for c in all(&s, CloudKind::Cumulus, 12) {
                let mid = (c.base_ft + c.top_ft) / 2;
                assert!(s.in_cloud(c.x, c.y, mid), "{c:?}");
                assert!(!s.los_clear((c.x - 2 * c.r, c.y, mid), (c.x + 2 * c.r, c.y, mid)));
                assert!(!s.los_clear((c.x, c.y, 0), (c.x, c.y, 60_000)));
            }
        }
        let s = cumulus(55);
        let c = (0..100).find_map(|g| s.cloud(CloudKind::Cumulus, g, g)).expect("a cloud");
        assert!(!s.in_cloud(c.x, c.y, c.base_ft - 100));
    }

    #[test]
    fn storm_towers_are_wide() {
        for regime in Regime::ALL.into_iter().filter(|r| r.sky() == Sky::Storm) {
            let s = roll(99, &Roll { regime: Some(regime), ..day(4) });
            let towers = all(&s, CloudKind::Cumulonimbus, 42);
            assert!(!towers.is_empty(), "{regime:?}");
            for c in towers {
                assert!(c.r >= 3 * 64 && c.r < STORM_CELL);
                // Wider than tall, but for the giants, about as wide.
                let tall = (c.top_ft - c.base_ft) as f32 / FT;
                let least = if c.form == Form::Supercell { 1.0 } else { 1.1 };
                assert!(2.0 * c.r as f32 > least * tall, "{c:?}");
                assert!(c.top_ft > 20000);
                assert!(!s.los_clear((c.x - 900, c.y, 15_000), (c.x + 900, c.y, 15_000)));
            }
        }
    }

    #[test]
    fn heaps_follow_the_coverage() {
        // The share of the squares' cloud slots that hold a cloud follows the coverage (a strong
        // pattern's falls a little short of a small one).
        // (The lenses keep their distance, however many there are.)
        for species in HEAPS.into_iter().filter(|&s| s != Species::Lenticular) {
            let share = |cover| {
                let w = heaps(species, cover);
                all(&w, CloudKind::Cumulus, 100).len() * 100 / (100 * 100 * CUMULUS_SLOTS as usize)
            };
            let (s, b) = (share(25), share(55));
            assert!((13..=33).contains(&s), "{species:?} 25: {s}");
            assert!((44..=64).contains(&b), "{species:?} 55: {b}");
        }
    }

    /// The nearest two of these clouds (map units).
    fn closest(clouds: &[Cloud]) -> f64 {
        let apart = |a: &Cloud, b: &Cloud| ((a.x - b.x) as f64).hypot((a.y - b.y) as f64);
        clouds
            .iter()
            .enumerate()
            .flat_map(|(i, a)| clouds[..i].iter().map(move |b| apart(a, b)))
            .fold(f64::MAX, f64::min)
    }

    #[test]
    fn lenses_lie_over_each_other_not_side_by_side() {
        for wind_deg in [270, 305, 20] {
            let mut w = heaps(Species::Lenticular, 32);
            w.cumulus.wind_deg = wind_deg;
            let clouds = all(&w, CloudKind::Cumulus, 60);
            let (mains, plates): (Vec<_>, Vec<_>) = clouds.into_iter().partition(|c| c.slot == 0);
            assert!((40..200).contains(&mains.len()) && !plates.is_empty(), "{}", mains.len());
            assert!(closest(&mains) > 0.3 * WAVE as f64, "{}", closest(&mains));
            for p in plates {
                let under = mains.iter().find(|m| (m.gx, m.gy) == (p.gx, p.gy)).expect("a lens");
                assert!(closest(&[p, *under]) < 0.3 * under.r as f64 && p.base_ft > under.base_ft);
            }
        }
    }

    #[test]
    fn supercells_are_rare_and_alone() {
        // Every one has the sky for 80 km round to itself.
        let w = roll(99, &Roll { regime: Some(Regime::Supercells), ..day(3) });
        let giants = all(&w, CloudKind::Cumulonimbus, 100);
        assert!((20..=70).contains(&giants.len()), "{}", giants.len());
        assert!(closest(&giants) > 45.0 * 64.0, "{}", closest(&giants) / 64.0);
        // Of the storm skies of a summer afternoon in a fresh wind, a few in a hundred.
        let wind = Wind { kt: 18.0, ..Default::default() };
        let share = |theater, month| {
            let c = Conditions { theater, month, hour: 15.0, wind };
            let picked = (0..4000u32)
                .filter(|s| {
                    let seed = s.wrapping_mul(0x9E37_79B9);
                    Regime::pick(Sky::Storm, &c, seed) == Regime::Supercells
                })
                .count();
            picked as f32 / 4000.0
        };
        assert!((0.01..0.06).contains(&share(3, 7)), "{}", share(3, 7));
        // Cuba: with the last westerlies of the spring, not in the summer.
        assert!(share(7, 5) > 0.01 && share(7, 6) == 0.0);
        assert!(share(2, 7) == 0.0 && share(6, 4) == 0.0);
    }

    #[test]
    fn squall_lines_stand_across_the_wind() {
        let mut w = roll(3, &Roll { regime: Some(Regime::SquallLine), ..day(3) });
        w.theater = None;
        w.cumulonimbus.wind_deg = 270;
        w.cumulonimbus.cover = 12;
        let towers = all(&w, CloudKind::Cumulonimbus, 60);
        // Along the wind (west to east) they stand together in few columns.
        let mut columns = [0; 60];
        for c in &towers {
            columns[(c.x / STORM_CELL).clamp(0, 59) as usize] += 1;
        }
        let used = columns.iter().filter(|n| **n > 0).count();
        assert!((200..=700).contains(&towers.len()), "{}", towers.len());
        assert!(used < 45, "{used} columns: {columns:?}");
    }

    #[test]
    fn streets_run_along_the_wind() {
        // From the west: the rows' distance across it is one of a few, STREET apart.
        let w = heaps(Species::Streets, 45);
        let near =
            all(&w, CloudKind::Cumulus, 40).into_iter().filter(|c| c.x < 1500 && c.slot == 0);
        let mut ys: Vec<i32> = near.map(|c| c.y).collect();
        ys.sort_unstable();
        // Sorted, they come in rows with gaps between.
        let gaps = ys.windows(2).filter(|p| p[1] - p[0] > 60).count();
        assert!(gaps * 2 > 40 * CELL as usize / STREET as usize, "{gaps} gaps in {ys:?}");
    }

    #[test]
    fn waves_stand_behind_mountains_only() {
        // Desert Storm has the Zagros; behind its flat west there is nothing.
        for theater in [2u8, 5, 6, 8] {
            let mut w = heaps(Species::Lenticular, 45);
            w.theater = Some(theater);
            let clouds = all(&w, CloudKind::Cumulus, 170);
            assert!(!clouds.is_empty(), "{theater}");
            for c in clouds.iter().filter(|c| c.slot == 0) {
                let (x, y) = (c.x as f32, c.y as f32);
                let ridge = LEE
                    .iter()
                    .map(|(d, _)| ground::at(Some(theater as usize), x - d, y).height_ft)
                    .fold(0.0, f32::max);
                assert!(ridge > 700.0, "{theater}: {c:?} behind {ridge} ft");
            }
        }
    }

    #[test]
    fn fair_weather_cumulus_like_the_land_and_the_mountains() {
        // Cuba: land in a warm sea.
        let mut w = heaps(Species::Fair, 40);
        w.theater = Some(7);
        let (mut land, mut sea) = ((0, 0), (0, 0));
        for gy in 0..170 {
            for gx in 0..170 {
                let at = |g: i32| (g * CELL + CELL / 2) as f32;
                let g = ground::at(Some(7), at(gx), at(gy));
                let n = w.clouds_in(CloudKind::Cumulus, gx, gy).count();
                let of = if g.land > 0.8 {
                    &mut land
                } else if g.land < 0.2 {
                    &mut sea
                } else {
                    continue;
                };
                *of = (of.0 + n, of.1 + 1);
            }
        }
        let share = |(n, of): (usize, usize)| n as f32 / of as f32;
        assert!(land.1 > 500 && sea.1 > 500);
        assert!(share(land) > 3.0 * share(sea), "{} {}", share(land), share(sea));
    }

    #[test]
    fn cumulus_vary_and_cluster() {
        let w = cumulus(45);
        let clouds = all(&w, CloudKind::Cumulus, 60);
        // Small fragments and big clouds, short and tall.
        let r = |f: fn(i32, i32) -> i32| clouds.iter().map(|c| c.r).reduce(f).unwrap();
        assert!(r(i32::max) > 4 * r(i32::min), "{} {}", r(i32::min), r(i32::max));
        let h = |c: &Cloud| c.top_ft - c.base_ft;
        let (lo, hi) = (clouds.iter().map(h).min().unwrap(), clouds.iter().map(h).max().unwrap());
        assert!(hi > 3 * lo, "{lo} {hi}");
        // Clustered: blocks of squares differ far more than independent squares would.
        let blocks: Vec<f32> = (0..15)
            .flat_map(|by| (0..15).map(move |bx| (bx, by)))
            .map(|(bx, by)| {
                (0..16)
                    .map(|i| {
                        w.clouds_in(CloudKind::Cumulus, bx * 4 + i % 4, by * 4 + i / 4).count()
                    })
                    .sum::<usize>() as f32
            })
            .collect();
        let mean = blocks.iter().sum::<f32>() / blocks.len() as f32;
        let var = blocks.iter().map(|b| (b - mean).powi(2)).sum::<f32>() / blocks.len() as f32;
        // Independent slots: 48 trials at p = 0.45, variance about 12.
        assert!(var > 30.0, "variance {var} (mean {mean})");
    }

    /// One sky has clouds of several builds, and different skies are built differently.
    #[test]
    fn forms_mix_and_differ_by_species() {
        let forms = |species| {
            let mut n = std::collections::HashMap::new();
            for c in all(&heaps(species, 50), CloudKind::Cumulus, 60) {
                *n.entry(c.form).or_insert(0) += 1;
            }
            n
        };
        let share = |species, form| {
            let n = forms(species);
            n.get(&form).copied().unwrap_or(0) as f32 / n.values().sum::<i32>() as f32
        };
        assert!(share(Species::Fair, Form::Humilis) > 0.4);
        assert!(share(Species::Fair, Form::Congestus) < 0.05);
        assert!(share(Species::Towering, Form::Congestus) > 0.25);
        assert!(forms(Species::Towering).len() >= 4);
        assert_eq!(forms(Species::Lenticular).len(), 1);
    }
}
