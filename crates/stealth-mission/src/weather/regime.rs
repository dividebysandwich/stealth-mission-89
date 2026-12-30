//! The kinds of sky: under each [`Sky`] preset a few that differ in nature, each with the clouds
//! that belong to it. Which one comes is weighed by the climate, the month, the hour and the
//! wind ([`Conditions`]): waves need mountains and wind, open cells cold air over a sea, trade
//! cumulus a warm one, low stratus a calm and cool night.

use serde::{Deserialize, Serialize};

use super::climate::{Conditions, Zone, heating};
use super::{Layer, Sky, Species, Weather};
use crate::wind::unit;

/// The share of a theater that is mountains from which there may be waves behind them.
pub(super) const MOUNTAINS: f32 = 0.004;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Regime {
    // Clear
    Blue,
    CirrusStreaks,
    Veil,
    // Scattered
    FairWeather,
    CloudStreets,
    TradeCumulus,
    MackerelSky,
    MountainWaves,
    Castellanus,
    // Broken
    ToweringCumulus,
    StratocumulusField,
    AltocumulusBanks,
    OpenCells,
    // Overcast
    LowStratus,
    StratocumulusDeck,
    WarmFront,
    RainBand,
    // Storm
    AirMassStorms,
    SquallLine,
    Supercells,
    EmbeddedStorms,
}

impl Regime {
    pub const ALL: [Regime; 21] = [
        Self::Blue,
        Self::CirrusStreaks,
        Self::Veil,
        Self::FairWeather,
        Self::CloudStreets,
        Self::TradeCumulus,
        Self::MackerelSky,
        Self::MountainWaves,
        Self::Castellanus,
        Self::ToweringCumulus,
        Self::StratocumulusField,
        Self::AltocumulusBanks,
        Self::OpenCells,
        Self::LowStratus,
        Self::StratocumulusDeck,
        Self::WarmFront,
        Self::RainBand,
        Self::AirMassStorms,
        Self::SquallLine,
        Self::Supercells,
        Self::EmbeddedStorms,
    ];

    /// Its name on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::CirrusStreaks => "cirrus",
            Self::Veil => "veil",
            Self::FairWeather => "fair",
            Self::CloudStreets => "streets",
            Self::TradeCumulus => "trade",
            Self::MackerelSky => "mackerel",
            Self::MountainWaves => "waves",
            Self::Castellanus => "castellanus",
            Self::ToweringCumulus => "towering",
            Self::StratocumulusField => "stratocumulus",
            Self::AltocumulusBanks => "altocumulus",
            Self::OpenCells => "open-cells",
            Self::LowStratus => "low-stratus",
            Self::StratocumulusDeck => "deck",
            Self::WarmFront => "warm-front",
            Self::RainBand => "rain",
            Self::AirMassStorms => "air-mass",
            Self::SquallLine => "squall-line",
            Self::Supercells => "supercells",
            Self::EmbeddedStorms => "embedded",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.name().eq_ignore_ascii_case(s))
    }

    /// The preset it belongs to.
    pub fn sky(self) -> Sky {
        match self {
            Self::Blue | Self::CirrusStreaks | Self::Veil => Sky::Clear,
            Self::FairWeather
            | Self::CloudStreets
            | Self::TradeCumulus
            | Self::MackerelSky
            | Self::MountainWaves
            | Self::Castellanus => Sky::Scattered,
            Self::ToweringCumulus
            | Self::StratocumulusField
            | Self::AltocumulusBanks
            | Self::OpenCells => Sky::Broken,
            Self::LowStratus | Self::StratocumulusDeck | Self::WarmFront | Self::RainBand => {
                Sky::Overcast
            }
            Self::AirMassStorms | Self::SquallLine | Self::Supercells | Self::EmbeddedStorms => {
                Sky::Storm
            }
        }
    }

    /// Its main layer (the one a chosen coverage is for) is the sheet, not the cumulus.
    pub fn mainly_sheet(self) -> bool {
        self.sky() == Sky::Overcast
            || matches!(
                self,
                Self::MackerelSky
                    | Self::StratocumulusField
                    | Self::AltocumulusBanks
                    | Self::SquallLine
                    | Self::EmbeddedStorms
            )
    }

    /// How likely it is against the others of its preset; 0: it can't be.
    pub fn weight(self, c: &Conditions) -> f32 {
        let zone = c.zone();
        let warmth = c.warmth();
        let kt = c.wind.kt;
        let sun = heating(c.hour);
        let (land, mountains) = c.shares();
        let sea = 1.0 - land;
        let when = |b: bool, w: f32| if b { w } else { 0.0 };
        match self {
            Self::Blue => {
                if zone == Zone::Desert {
                    6.0
                } else {
                    3.0
                }
            }
            Self::CirrusStreaks => 3.0,
            // Ahead of a front.
            Self::Veil => {
                if matches!(zone, Zone::Temperate | Zone::Subarctic) {
                    2.0
                } else {
                    0.8
                }
            }
            // The sun's work: they are gone by night.
            Self::FairWeather => 0.4 + 4.0 * sun * if warmth > 2.0 { 1.0 } else { 0.4 },
            Self::CloudStreets => when(kt >= 11.0, 1.0 + 3.0 * sun),
            Self::TradeCumulus => when(zone == Zone::Tropical && sea > 0.25, 7.0),
            Self::MackerelSky => 1.6,
            Self::MountainWaves => when(kt >= 14.0 && mountains > MOUNTAINS, 4.0),
            // Moist, unstable air aloft on a warm night, storms later in the day.
            Self::Castellanus => when(warmth > 13.0, 0.4 + 1.8 * (1.0 - sun)),
            Self::ToweringCumulus => when(warmth > 4.0, 1.0 + 3.5 * sun),
            Self::StratocumulusField => {
                if zone == Zone::Desert {
                    0.8
                } else {
                    2.6 + when(kt >= 8.0, 0.8)
                }
            }
            Self::AltocumulusBanks => 2.0,
            // Polar air heated from below by the open sea.
            Self::OpenCells => when(warmth < 7.0 && sea > 0.15 && kt >= 5.0, 5.0),
            // Air cooled from below in calm nights.
            Self::LowStratus => {
                when(kt < 11.0 && warmth < 21.0 && zone != Zone::Desert, 1.0 + 2.5 * (1.0 - sun))
            }
            Self::StratocumulusDeck => {
                if zone == Zone::Desert {
                    1.0
                } else {
                    2.6
                }
            }
            Self::WarmFront => 2.0,
            Self::RainBand => {
                let rain = if zone == Zone::Desert { 0.7 } else { 2.2 };
                rain * if kt >= 8.0 { 1.4 } else { 1.0 }
            }
            Self::AirMassStorms => when(warmth > 13.0 && kt < 19.0, 1.0 + 3.0 * sun),
            Self::SquallLine => when(warmth > 7.0 && kt >= 11.0, 3.0),
            // They need much warm, moist air and a wind that grows with the height, both at once:
            // the summer of mild climates; in the tropics the spring, before the westerlies
            // aloft are gone. Of a hundred storms two to five.
            Self::Supercells => {
                let season = match zone {
                    Zone::Temperate => warmth > 14.0,
                    Zone::Tropical => (3..=5).contains(&c.month),
                    Zone::Desert | Zone::Subarctic => false,
                };
                when(season && kt >= 14.0, 0.02 + 0.2 * sun)
            }
            Self::EmbeddedStorms => {
                if warmth < 10.0 {
                    4.0
                } else {
                    1.5
                }
            }
        }
    }

    /// The kind of sky a preset takes under these conditions, picked by `seed`.
    pub fn pick(sky: Sky, c: &Conditions, seed: u32) -> Self {
        let of_sky = || Self::ALL.into_iter().filter(|r| r.sky() == sky);
        let total: f32 = of_sky().map(|r| r.weight(c)).sum();
        let mut left = unit(seed as u64, 0x5245_4749_4D45) * total;
        let mut last = Self::Blue;
        for r in of_sky() {
            let w = r.weight(c);
            if w <= 0.0 {
                continue;
            }
            last = r;
            left -= w;
            if left < 0.0 {
                break;
            }
        }
        last
    }
}

/// Numbers drawn from a weather's seed, one after the other.
struct Draws(u64, u64);

impl Draws {
    fn unit(&mut self) -> f32 {
        self.1 += 1;
        unit(self.0, 0x4C41_5945_5253_0000 ^ self.1)
    }

    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + ((hi - lo + 1) as f32 * self.unit()) as i32
    }

    /// Feet, in hundreds.
    fn feet(&mut self, lo: f32, hi: f32) -> i32 {
        ((lo + (hi - lo) * self.unit()) / 100.0).round() as i32 * 100
    }

    fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
}

impl Weather {
    /// The clouds of a kind of sky, picked by `seed` (the stratus threshold is left unset).
    pub fn of_regime(regime: Regime, c: &Conditions, seed: u32) -> Self {
        let mut d = Draws(seed as u64, 0);
        let mut w = Self {
            sky: regime.sky(),
            seed,
            vis_km: 40,
            theater: Some(c.theater as u8),
            ..Default::default()
        };
        let zone = c.zone();
        // Where rising air condenses: low over the sea and in cold air, high over a hot desert,
        // rising through the day.
        let (lo, hi) = match zone {
            Zone::Desert => (7500.0, 10_500.0),
            Zone::Tropical => (1900.0, 2900.0),
            Zone::Temperate => (2500.0, 4800.0),
            Zone::Subarctic => (1800.0, 3400.0),
        };
        let lcl = d.feet(lo, hi) + (heating(c.hour) * 8.0) as i32 * 100;
        let tropopause = c.tropopause_ft();
        let layer = |species, cover, base_ft, thick| Layer {
            species,
            wind_deg: c.wind.from_deg.round() as u16 % 360,
            wind_kt: c.wind.kt.round() as u8,
            ..Layer::new(cover, base_ft, base_ft + thick)
        };
        // The ice clouds, in the upper part of the troposphere.
        let high = |d: &mut Draws, species, cover| {
            let base = d.feet(0.72 * tropopause, 0.92 * tropopause);
            layer(species, cover, base, 1000)
        };
        match regime {
            Regime::Blue => {}
            Regime::CirrusStreaks => {
                let cover = d.range(25, 65);
                w.high = high(&mut d, Species::Cirrus, cover);
            }
            Regime::Veil => {
                let cover = d.range(70, 100);
                w.high = high(&mut d, Species::Cirrostratus, cover);
                w.vis_km = 30;
            }
            Regime::FairWeather => {
                w.cumulus = layer(Species::Fair, d.range(20, 45), lcl, d.feet(2500.0, 4500.0));
                if d.chance(0.4) {
                    let cover = d.range(10, 40);
                    w.high = high(&mut d, Species::Cirrus, cover);
                }
                w.vis_km = 35;
            }
            Regime::CloudStreets => {
                w.cumulus = layer(Species::Streets, d.range(28, 45), lcl, d.feet(2500.0, 4500.0));
                w.vis_km = 35;
            }
            Regime::TradeCumulus => {
                w.cumulus = layer(Species::Trade, d.range(25, 45), lcl, d.feet(4500.0, 7500.0));
                if d.chance(0.25) {
                    let cover = d.range(10, 30);
                    w.high = high(&mut d, Species::Cirrus, cover);
                }
                w.vis_km = 30;
            }
            Regime::MackerelSky => {
                let base = d.feet(0.33 * tropopause, 0.45 * tropopause);
                w.stratus =
                    layer(Species::Altocumulus, d.range(22, 45), base, d.feet(700.0, 1300.0));
                let cover = d.range(35, 70);
                w.high = high(&mut d, Species::Cirrocumulus, cover);
                if d.chance(heating(c.hour)) {
                    w.cumulus = layer(Species::Fair, d.range(8, 16), lcl, 2500);
                }
                w.vis_km = 35;
            }
            Regime::MountainWaves => {
                let base = d.feet(0.28 * tropopause, 0.42 * tropopause);
                w.cumulus = layer(Species::Lenticular, d.range(18, 32), base, 5000);
                // Rolls across the wind where there are no mountains to make waves.
                w.stratus = layer(Species::Altocumulus, d.range(10, 20), base + 7000, 900);
                if d.chance(0.6) {
                    let cover = d.range(20, 50);
                    w.high = high(&mut d, Species::Cirrus, cover);
                }
            }
            Regime::Castellanus => {
                let base = d.feet(0.24 * tropopause, 0.34 * tropopause);
                w.cumulus =
                    layer(Species::Castellanus, d.range(22, 40), base, d.feet(4000.0, 6000.0));
                if d.chance(0.5) {
                    let cover = d.range(15, 45);
                    w.high = high(&mut d, Species::Cirrus, cover);
                }
                w.vis_km = 30;
            }
            Regime::ToweringCumulus => {
                w.cumulus = layer(Species::Towering, d.range(42, 62), lcl, d.feet(9000.0, 16000.0));
                // Tops spreading out under a stable layer.
                if d.chance(0.35) {
                    let base = d.feet(0.36 * tropopause, 0.45 * tropopause);
                    w.stratus = layer(Species::Altocumulus, d.range(12, 28), base, 1200);
                }
                if d.chance(0.35) {
                    let cover = d.range(15, 50);
                    w.high = high(&mut d, Species::Cirrus, cover);
                }
                w.vis_km = 25;
            }
            Regime::StratocumulusField => {
                let base = (lcl + d.feet(300.0, 1500.0)).min(6500);
                w.stratus =
                    layer(Species::Stratocumulus, d.range(45, 75), base, d.feet(1200.0, 2400.0));
                if d.chance(0.6) {
                    let under = (base - lcl + 600).max(900);
                    w.cumulus = layer(Species::Fair, d.range(10, 22), lcl - 200, under);
                }
                w.vis_km = 25;
            }
            Regime::AltocumulusBanks => {
                let base = d.feet(0.28 * tropopause, 0.42 * tropopause);
                w.stratus =
                    layer(Species::Altocumulus, d.range(45, 75), base, d.feet(900.0, 1900.0));
                if d.chance(0.3 + 0.5 * heating(c.hour)) {
                    w.cumulus = layer(Species::Fair, d.range(12, 28), lcl, 3000);
                }
                if d.chance(0.5) {
                    let cover = d.range(30, 80);
                    w.high = high(&mut d, Species::Cirrostratus, cover);
                }
                w.vis_km = 25;
            }
            Regime::OpenCells => {
                let base = d.feet(1700.0, 2800.0);
                w.cumulus =
                    layer(Species::OpenCells, d.range(42, 56), base, d.feet(6500.0, 11000.0));
                w.vis_km = 35;
            }
            Regime::LowStratus => {
                let base = d.feet(600.0, 1400.0);
                w.stratus = layer(Species::Stratus, d.range(88, 100), base, d.feet(800.0, 1700.0));
                w.vis_km = d.range(7, 12);
            }
            Regime::StratocumulusDeck => {
                let base = d.feet(1800.0, 4500.0);
                w.stratus =
                    layer(Species::Stratocumulus, d.range(82, 98), base, d.feet(1500.0, 3200.0));
                w.vis_km = 20;
            }
            Regime::WarmFront => {
                let base = d.feet(0.24 * tropopause, 0.36 * tropopause);
                w.stratus =
                    layer(Species::Altostratus, d.range(88, 100), base, d.feet(4500.0, 10000.0));
                if d.chance(0.4) {
                    w.cumulus = layer(Species::Fractus, d.range(10, 20), lcl, 1500);
                }
                w.high = high(&mut d, Species::Cirrostratus, 100);
                w.vis_km = 18;
            }
            Regime::RainBand => {
                let base = d.feet(1900.0, 3600.0);
                w.stratus =
                    layer(Species::Nimbostratus, d.range(92, 100), base, d.feet(9000.0, 15000.0));
                w.cumulus = layer(Species::Fractus, d.range(20, 38), base - 1100, 1000);
                w.vis_km = d.range(7, 10);
            }
            Regime::AirMassStorms => {
                let base = lcl - 300;
                let top = d.feet(0.86 * tropopause, 1.02 * tropopause);
                w.cumulonimbus = layer(Species::AirMass, d.range(7, 12), base, top - base);
                w.cumulus =
                    layer(Species::Towering, d.range(25, 40), base, d.feet(7000.0, 13000.0));
                if d.chance(0.6) {
                    let mid = d.feet(0.33 * tropopause, 0.42 * tropopause);
                    w.stratus = layer(Species::Altocumulus, d.range(12, 30), mid, 1200);
                }
                let cover = d.range(20, 60);
                w.high = high(&mut d, Species::Cirrus, cover);
                w.vis_km = 20;
            }
            Regime::SquallLine => {
                let base = d.feet(1600.0, 2800.0);
                let top = d.feet(0.92 * tropopause, 1.06 * tropopause);
                w.cumulonimbus = layer(Species::Squall, d.range(10, 14), base, top - base);
                w.cumulus =
                    layer(Species::Towering, d.range(20, 34), base, d.feet(6000.0, 11000.0));
                let mid = d.feet(0.35 * tropopause, 0.45 * tropopause);
                w.stratus = layer(Species::Altostratus, d.range(30, 55), mid, 3500);
                w.vis_km = 14;
            }
            Regime::Supercells => {
                let base = d.feet(2200.0, 3600.0);
                let top = d.feet(1.02 * tropopause, 1.18 * tropopause);
                w.cumulonimbus = layer(Species::Supercell, d.range(2, 4), base, top - base);
                w.cumulus =
                    layer(Species::Towering, d.range(16, 28), base, d.feet(6000.0, 11000.0));
                let cover = d.range(20, 50);
                w.high = high(&mut d, Species::Cirrus, cover);
                w.vis_km = 25;
            }
            Regime::EmbeddedStorms => {
                let base = d.feet(1000.0, 3000.0);
                let top = d.feet(0.8 * tropopause, 1.0 * tropopause);
                w.cumulonimbus = layer(Species::Plain, d.range(12, 28), base, top - base);
                let sheet = d.feet(2500.0, 6500.0);
                w.stratus = layer(Species::Nimbostratus, d.range(45, 90), base + 500, sheet);
                w.cumulus = layer(Species::Fractus, d.range(20, 36), base - 200, 1800);
                w.vis_km = 8;
            }
        }
        w
    }
}
