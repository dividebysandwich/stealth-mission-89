//! A theater's size. The classic theaters are 512 km squares: 0x8000 map units a side, map x
//! growing east and map y growing south from the north edge. A larger theater is a square of
//! several such blocks a side. Its south-west corner stays the origin of everything counted
//! east and north (world units, metres), so it grows east and north: map x runs `0..side()`
//! and map y runs `top()..0x8000`, negative north of the classic edge. That keeps
//! `north = 0x8000 - y` true for every size.

use serde::{Deserialize, Serialize};

/// Map units along a 512 km block.
pub const BLOCK_MAP: i32 = 0x8000;
/// Metres along a 512 km block.
pub const BLOCK_M: f64 = 512_000.0;

/// A theater's side in 512 km blocks (1: the classic size).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Span(pub u8);

impl Default for Span {
    fn default() -> Self {
        Self::CLASSIC
    }
}

impl Span {
    pub const CLASSIC: Span = Span(1);

    pub fn is_classic(&self) -> bool {
        self.0 == 1
    }

    /// Blocks a side.
    pub fn blocks(self) -> i32 {
        self.0.max(1) as i32
    }

    /// The side in map units.
    pub fn side(self) -> i32 {
        BLOCK_MAP * self.blocks()
    }

    /// The side in metres.
    pub fn side_m(self) -> f64 {
        BLOCK_M * self.blocks() as f64
    }

    /// The side in world units.
    pub fn side_wu(self) -> i32 {
        self.side() << 5
    }

    /// Map y (south) of the north edge.
    pub fn top(self) -> i32 {
        BLOCK_MAP - self.side()
    }

    /// Cells a side of a grid with `per_block` cells along a block.
    pub fn cells(self, per_block: usize) -> usize {
        per_block * self.blocks() as usize
    }

    /// Whether map point (`x`, `y` south) is in the theater.
    pub fn contains(self, x: i32, y: i32) -> bool {
        (0..self.side()).contains(&x) && (self.top()..BLOCK_MAP).contains(&y)
    }

    /// Whether map point (`x`, `y` south) is at least `margin` map units inside the theater's
    /// edges.
    pub fn inside(self, x: i32, y: i32, margin: i32) -> bool {
        (margin..self.side() - margin).contains(&x)
            && (self.top() + margin..BLOCK_MAP - margin).contains(&y)
    }

    /// Map point (`x`, `y` south) kept `margin` map units inside the theater's edges.
    pub fn clamp(self, x: i32, y: i32, margin: i32) -> (i32, i32) {
        (self.clamp_x(x, margin), self.clamp_y(y, margin))
    }

    /// Map x kept `margin` map units inside the west and east edges.
    pub fn clamp_x(self, x: i32, margin: i32) -> i32 {
        x.clamp(margin, self.side() - margin)
    }

    /// Map y (south) kept `margin` map units inside the north and south edges.
    pub fn clamp_y(self, y: i32, margin: i32) -> i32 {
        y.clamp(self.top() + margin, BLOCK_MAP - margin)
    }

    /// Column and row (row 0 at the north edge) of map point (`x`, `y` south) in a grid with
    /// `per_block` cells along a block; none outside the theater.
    pub fn cell(self, x: i32, y: i32, per_block: usize) -> Option<(usize, usize)> {
        if !self.contains(x, y) {
            return None;
        }
        let size = BLOCK_MAP / per_block as i32;
        Some(((x / size) as usize, ((y - self.top()) / size) as usize))
    }

    /// Index of that cell in a row-major grid (row 0 north).
    pub fn index(self, x: i32, y: i32, per_block: usize) -> Option<usize> {
        self.cell(x, y, per_block).map(|(c, r)| r * self.cells(per_block) + c)
    }

    /// As [`Self::index`], for a point outside the theater the nearest cell's.
    pub fn index_clamped(self, x: i32, y: i32, per_block: usize) -> usize {
        let (x, y) = (x.clamp(0, self.side() - 1), y.clamp(self.top(), BLOCK_MAP - 1));
        self.index(x, y, per_block).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_cells_are_the_old_shifts() {
        let s = Span::CLASSIC;
        assert_eq!((s.side(), s.top()), (0x8000, 0));
        for (x, y) in [(0, 0), (0x7FFF, 0x7FFF), (0x1234, 0x6789)] {
            assert_eq!(s.index(x, y, 16), Some(((y >> 11) * 16 + (x >> 11)) as usize));
        }
        assert_eq!(s.index(-1, 5, 16), None);
        assert_eq!(s.index(5, 0x8000, 16), None);
    }

    #[test]
    fn a_larger_theater_grows_east_and_north() {
        let s = Span(2);
        assert_eq!((s.side(), s.top()), (0x10000, -0x8000));
        // The classic block is the south-west quarter: rows 16.. of 32, columns 0..16.
        assert_eq!(s.cell(0, 0, 16), Some((0, 16)));
        assert_eq!(s.cell(0xFFFF, -0x8000, 16), Some((31, 0)));
        assert_eq!(s.cell(0, 0x7FFF, 16), Some((0, 31)));
        assert_eq!(s.cell(0, -0x8001, 16), None);
    }
}
