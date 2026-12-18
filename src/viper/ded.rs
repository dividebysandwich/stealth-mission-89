//! The F-16's data entry display: five lines of 24 characters, each cell normal or in inverse
//! video. The pages (`pages`) write into a `Ded`; the cockpit's DED canvas draws it
//! (`draw`), and a physical ICP's display would mirror the same cells.

use crate::canvas::Canvas;
use crate::font::Fonts;

pub const COLS: usize = 24;
pub const LINES: usize = 5;

/// The DED's own symbols, beyond the flight font's ASCII.
/// An up/down arrow: the value beside it steps with the increment/decrement rocker.
pub const UPDN: u8 = 0x01;
/// A degree sign.
pub const DEG: u8 = 0x02;

/// A character cell: its character and whether it shows in inverse video.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: u8,
    pub inverse: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self { ch: b' ', inverse: false }
    }
}

/// What the display shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ded(pub [[Cell; COLS]; LINES]);

impl Ded {
    /// `s` from column `col` of line `line` (cut at the edge; `'^'` writes the up/down arrow,
    /// `'@'` the degree sign).
    pub fn put(&mut self, line: usize, col: usize, s: &str) {
        self.put_as(line, col, s, false);
    }

    /// `put` in inverse video.
    pub fn put_inverse(&mut self, line: usize, col: usize, s: &str) {
        self.put_as(line, col, s, true);
    }

    pub fn put_as(&mut self, line: usize, col: usize, s: &str, inverse: bool) {
        let Some(row) = self.0.get_mut(line) else { return };
        for (k, b) in s.bytes().enumerate() {
            let Some(cell) = row.get_mut(col + k) else { break };
            let ch = match b {
                b'^' => UPDN,
                b'@' => DEG,
                b if b.is_ascii_graphic() || b == b' ' => b.to_ascii_uppercase(),
                _ => b'?',
            };
            *cell = Cell { ch, inverse };
        }
    }

    /// `s` centred on line `line`.
    pub fn centre(&mut self, line: usize, s: &str) {
        let col = COLS.saturating_sub(s.len()) / 2;
        self.put(line, col, s);
    }

    /// `s` ending at column `end` (exclusive) of line `line`.
    pub fn right(&mut self, line: usize, end: usize, s: &str) {
        self.put(line, end.saturating_sub(s.len()), s);
    }

    /// Line `line` as text (`^` the arrow, `@` the degree sign; tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn line(&self, line: usize) -> String {
        self.0[line]
            .iter()
            .map(|c| match c.ch {
                UPDN => '^',
                DEG => '@',
                b => b as char,
            })
            .collect()
    }

    /// The whole display as text, its lines' trailing blanks dropped (tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn text(&self) -> String {
        (0..LINES).map(|i| self.line(i).trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }
}

/// Pixel art of the DED's own symbols (3 wide, 5 high, `#` lit).
fn symbol(ch: u8) -> Option<[&'static str; 5]> {
    match ch {
        UPDN => Some([".#.", "###", "...", "###", ".#."]),
        DEG => Some([".#.", "#.#", ".#.", "...", "..."]),
        _ => None,
    }
}

/// Draws the display on `c` in `ink` on `dark`: each cell 4 font pixels across and 8 down at
/// `scale`, from `(x0, y0)`; inverse cells as a lit block with the character dark.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    c: &mut Canvas,
    fonts: &Fonts,
    ded: &Ded,
    x0: i32,
    y0: i32,
    scale: i32,
    ink: u8,
    dark: u8,
) {
    draw_pitched(c, fonts, ded, x0, y0, scale, 8 * scale, ink, dark);
}

/// `draw` with the lines `pitch` pixels apart (the ViperAce ICP's display has 13 a line).
#[allow(clippy::too_many_arguments)]
pub fn draw_pitched(
    c: &mut Canvas,
    fonts: &Fonts,
    ded: &Ded,
    x0: i32,
    y0: i32,
    scale: i32,
    pitch: i32,
    ink: u8,
    dark: u8,
) {
    c.clear(dark);
    for (i, row) in ded.0.iter().enumerate() {
        let y = y0 + i as i32 * pitch;
        for (k, cell) in row.iter().enumerate() {
            let x = x0 + k as i32 * 4 * scale;
            let fg = if cell.inverse {
                c.fill_rect(x - scale / 2, y - scale, 4 * scale, (7 * scale).min(pitch), ink);
                dark
            } else {
                ink
            };
            if let Some(art) = symbol(cell.ch) {
                for (r, bits) in art.iter().enumerate() {
                    for (col, b) in bits.bytes().enumerate() {
                        if b == b'#' {
                            c.fill_rect(
                                x + col as i32 * scale,
                                y + r as i32 * scale,
                                scale,
                                scale,
                                fg,
                            );
                        }
                    }
                }
            } else if cell.ch != b' ' {
                fonts.text_scaled(c, x, y, &[cell.ch], fg, scale);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_and_lines() {
        let mut d = Ded::default();
        d.put(0, 2, "uhf 305.00");
        d.right(0, 24, "STPT ^ 1");
        d.put_inverse(1, 0, "1");
        d.centre(2, "LIST");
        assert_eq!(d.line(0), "  UHF 305.00    STPT ^ 1");
        assert!(d.0[1][0].inverse && !d.0[1][1].inverse);
        assert_eq!(d.0[0][21], Cell { ch: UPDN, inverse: false });
        assert_eq!(d.line(2).trim(), "LIST");
        // Cut at the edge.
        d.put(3, 22, "ABCD");
        assert_eq!(&d.line(3)[22..], "AB");
    }
}
