//! The theaters' climates, as far as the clouds need them: how warm and how dry the air is in a
//! month, at an hour.

use stealth_formats::Era;

use super::ground;
use crate::wind::Wind;

/// The month (1-12) of a theater's first mission in its own era, and in the eras with another.
/// The generator knows the dates; a campaign's weather is rolled from its setup alone
/// (`tests/ground.rs` compares them).
const MONTHS: [(u8, &[(Era, u8)]); 12] = [
    (4, &[(Era::Modern, 3)]),                      // Libya
    (4, &[(Era::Modern, 4)]),                      // Persian Gulf
    (3, &[(Era::Modern, 3)]),                      // North Cape
    (9, &[(Era::Vietnam, 8), (Era::Modern, 9)]),   // Central Europe
    (5, &[(Era::Vietnam, 5)]),                     // Vietnam
    (10, &[(Era::Vietnam, 10), (Era::Modern, 4)]), // Middle East
    (1, &[(Era::Modern, 3)]),                      // Desert Storm
    (11, &[(Era::Vietnam, 10)]),                   // Cuba
    (6, &[(Era::Vietnam, 1), (Era::Modern, 6)]),   // Korea
    (10, &[]),                                     // Ukraine
    (4, &[]),                                      // Gulf of Finland
    (6, &[]),                                      // Suwalki Gap
];

/// The month a theater's war is fought in.
pub fn month(theater: usize, era: Era) -> u8 {
    let (own, eras) = MONTHS[theater.min(MONTHS.len() - 1)];
    eras.iter().find(|e| e.0 == era).map_or(own, |e| e.1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// Dry air: high bases, few sheets.
    Desert,
    /// Warm, moist air off a warm sea.
    Tropical,
    Temperate,
    /// Cold seas, polar air.
    Subarctic,
}

/// Zone, and mean temperature (°C) near sea level in January and in July.
const CLIMATES: [(Zone, f32, f32); 12] = [
    (Zone::Desert, 13.0, 29.0),    // Libya
    (Zone::Desert, 17.0, 35.0),    // Persian Gulf
    (Zone::Subarctic, -8.0, 12.0), // North Cape
    (Zone::Temperate, 0.0, 19.0),  // Central Europe
    (Zone::Tropical, 17.0, 29.0),  // Vietnam
    (Zone::Desert, 10.0, 28.0),    // Middle East
    (Zone::Desert, 11.0, 36.0),    // Desert Storm
    (Zone::Tropical, 22.0, 28.0),  // Cuba
    (Zone::Temperate, -3.0, 25.0), // Korea
    (Zone::Temperate, -4.0, 22.0), // Ukraine
    (Zone::Subarctic, -6.0, 17.0), // Gulf of Finland
    (Zone::Temperate, -3.0, 18.0), // Suwalki Gap
];

/// Where, when and in what wind the weather is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conditions {
    /// Index into [`crate::THEATER_NAMES`].
    pub theater: usize,
    /// 1-12.
    pub month: u8,
    /// Local time, 0..24.
    pub hour: f32,
    pub wind: Wind,
}

impl Conditions {
    fn climate(&self) -> (Zone, f32, f32) {
        CLIMATES[self.theater.min(CLIMATES.len() - 1)]
    }

    pub fn zone(&self) -> Zone {
        self.climate().0
    }

    /// The month's mean temperature near sea level (°C).
    pub fn warmth(&self) -> f32 {
        let (_, january, july) = self.climate();
        let year = (self.month as f32 - 7.0) / 12.0 * std::f32::consts::TAU;
        0.5 * (january + july) + 0.5 * (july - january) * year.cos()
    }

    /// The shares of the theater that are land and mountains.
    pub fn shares(&self) -> (f32, f32) {
        ground::shares(self.theater)
    }

    /// Where the storms' tops and the cirrus are (feet): some 8 km up in the cold, 11 in mild
    /// air, 16 over the tropics.
    pub fn tropopause_ft(&self) -> f32 {
        let warmth = self.warmth().clamp(-10.0, 28.0);
        29_000.0 + 560.0 * warmth + 45.0 * (warmth - 12.0).max(0.0).powi(2)
    }
}

/// How much the sun has warmed the ground, 0 at night .. 1 in the afternoon.
pub fn heating(hour: f32) -> f32 {
    let step = |a: f32, b: f32| {
        let t = ((hour - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    step(7.0, 11.0) * (1.0 - step(17.0, 21.0))
}
