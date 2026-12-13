//! There is no height field: the ground is a flat plane plus models placed per tile. Each LOD
//! level L (1..=4) tiles the world with tiles of `TILE_WORLD[L]` world units; an object in a
//! level-L tile is positioned and modelled in level-L units (4^(L-1) world units). The
//! classic world is 2^20 world units a side; a larger theater ([`Span`]) has the same tiles,
//! more of them.

use serde::{Deserialize, Serialize};

use crate::span::Span;

/// World units per level unit for LOD 0..=4.
pub const LEVEL_UNIT: [f64; 5] = [0.5, 1.0, 4.0, 16.0, 64.0];
/// Tiles per side for LOD 0..=4 of a classic theater (LOD4 includes a 2-cell border on each
/// side). Use [`Grid::dim`] for a theater's own.
pub const GRID_DIM: [i32; 5] = [0x400, 0x100, 0x40, 0x10, 8];

/// Tiles per side of a LOD level for a theater of this size (LOD4 with its border).
pub fn grid_dim(span: Span, lod: usize) -> i32 {
    if lod == 4 { 4 * span.blocks() + 4 } else { GRID_DIM[lod] * span.blocks() }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grid {
    /// The theater's size (left out: classic).
    #[serde(default, skip_serializing_if = "Span::is_classic")]
    pub span: Span,
    /// LOD4 grid (row-major, 8x8 for a classic theater), indexed with (col+2, row+2).
    pub lod4: Vec<u16>,
    /// LOD3 grid (16x16 for a classic theater).
    pub lod3: Vec<u16>,
    /// Blocks of 4x4, indexed by the parent LOD3 tile type.
    pub lod2: Vec<u16>,
    /// Blocks of 4x4, indexed by the parent LOD2 tile type.
    pub lod1: Vec<u16>,
}

impl Grid {
    /// Tiles per side of a LOD level (LOD4 with its border).
    pub fn dim(&self, lod: usize) -> i32 {
        grid_dim(self.span, lod)
    }

    /// Tile type at (col, row) on a LOD level ; 0 outside the grid.
    pub fn tile(&self, lod: usize, col: i32, row: i32) -> u16 {
        let (mut col, mut row) = (col, row);
        if lod == 4 {
            col += 2;
            row += 2;
        }
        let dim = self.dim(lod);
        if col < 0 || row < 0 || col >= dim || row >= dim {
            return 0;
        }
        let block = |tab: &Vec<u16>, parent: u16| {
            tab[(col & 3) as usize + ((row & 3) as usize) * 4 + parent as usize * 16]
        };
        match lod {
            4 => self.lod4[(col + row * dim) as usize],
            3 => self.lod3[(col + row * dim) as usize],
            2 => block(&self.lod2, self.tile(3, col >> 2, row >> 2)),
            1 => block(&self.lod1, self.tile(2, col >> 2, row >> 2)),
            _ => 0,
        }
    }
}

/// An object placed relative to a tile centre, in level units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileObject {
    pub x: i16,
    /// Horizontal, the second map axis (map y grows southward).
    pub y: i16,
    /// Altitude above ground.
    pub z: i16,
    /// Index into the shape -> model handle table (low byte only).
    pub shape: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileSets {
    /// `tiles[lod][tile_type]` = objects of that tile type.
    pub tiles: Vec<Vec<Vec<TileObject>>>,
}
