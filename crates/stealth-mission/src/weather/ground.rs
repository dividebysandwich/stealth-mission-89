//! What the clouds know of the ground under them: how high it stands and whether it is land or
//! sea, in squares of 8 km. Cumulus grow over warm land and mountains, waves stand in the lee
//! of a ridge.
//!
//! The table is made from the theaters (`tests/ground.rs`) and built in, so that the weather
//! needs nothing but the theater's number, wherever it is rolled.

use std::sync::LazyLock;

use stealth_formats::{ALL_THEATERS, Span, theater_span_at};

/// Squares along a 512 km block.
pub const PER_BLOCK: usize = 64;
/// A square's side in map units.
const SQUARE: i32 = 0x8000 / PER_BLOCK as i32;
/// Metres per step of the height (the high five bits of a square's byte).
pub const STEP_M: f32 = 128.0;
const FT_PER_M: f32 = 3.28084;

/// The theaters' squares, one theater after the other, row 0 north: the height in the high five
/// bits, the share of land in the low three.
static TABLE: &[u8] = include_bytes!("../../data/ground.bin");

/// Where each theater's squares start in [`TABLE`].
static THEATERS: LazyLock<Vec<(Span, usize)>> = LazyLock::new(|| {
    let mut at = 0;
    (0..ALL_THEATERS.len())
        .map(|t| {
            let (span, start) = (theater_span_at(t), at);
            at += span.cells(PER_BLOCK).pow(2);
            (span, start)
        })
        .collect()
});

/// The ground at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub height_ft: f32,
    /// The shares of land and of sea (neither over no theater).
    pub land: f32,
    pub sea: f32,
}

/// Under a sky over no theater.
const NOWHERE: Ground = Ground { height_ft: 0.0, land: 0.0, sea: 0.0 };

/// A square's byte.
pub fn pack(height_m: f32, land: f32) -> u8 {
    let h = (height_m / STEP_M).round().clamp(0.0, 31.0) as u8;
    h << 3 | (land * 7.0).round().clamp(0.0, 7.0) as u8
}

/// The ground of theater `theater` at map point (`x`, `y` south), smooth between the squares'
/// middles; beyond the edge it goes on as it is there.
pub fn at(theater: Option<usize>, x: f32, y: f32) -> Ground {
    let Some(&(span, start)) = theater.and_then(|t| THEATERS.get(t)) else { return NOWHERE };
    let side = span.cells(PER_BLOCK);
    let last = side as f32 - 1.0;
    let u = (x / SQUARE as f32 - 0.5).clamp(0.0, last);
    let v = ((y - span.top() as f32) / SQUARE as f32 - 0.5).clamp(0.0, last);
    let (i, j) = (u as usize, v as usize);
    let (tu, tv) = (u - i as f32, v - j as f32);
    let mut out = NOWHERE;
    for (di, dj, share) in [
        (0, 0, (1.0 - tu) * (1.0 - tv)),
        (1, 0, tu * (1.0 - tv)),
        (0, 1, (1.0 - tu) * tv),
        (1, 1, tu * tv),
    ] {
        let k = (j + dj).min(side - 1) * side + (i + di).min(side - 1);
        let b = TABLE[start + k];
        out.height_ft += share * (b >> 3) as f32 * STEP_M * FT_PER_M;
        out.land += share * (b & 7) as f32 / 7.0;
    }
    out.sea = 1.0 - out.land;
    out
}

/// Of a theater's area, the shares that are land and that are mountains (over 600 m).
pub fn shares(theater: usize) -> (f32, f32) {
    static SHARES: LazyLock<Vec<(f32, f32)>> = LazyLock::new(|| {
        THEATERS
            .iter()
            .map(|&(span, start)| {
                let squares = &TABLE[start..][..span.cells(PER_BLOCK).pow(2)];
                let n = squares.len() as f32;
                let land = squares.iter().map(|b| (b & 7) as f32 / 7.0).sum::<f32>();
                let high = squares.iter().filter(|&&b| (b >> 3) as f32 * STEP_M > 600.0).count();
                (land / n, high as f32 / n)
            })
            .collect()
    });
    SHARES.get(theater).copied().unwrap_or((1.0, 0.0))
}

/// The table's bytes, for the test that makes it.
#[doc(hidden)]
pub fn table() -> &'static [u8] {
    TABLE
}
