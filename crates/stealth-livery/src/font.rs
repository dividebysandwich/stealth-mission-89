//! The letters of the markings: block letters, strokes on a grid 4 wide and 6 high, and the
//! outlines of the fonts in `assets/liveries/fonts`.

use std::sync::OnceLock;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use ttf_parser::Face;

/// A text's font.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Font {
    /// The military block letters: capitals only.
    #[default]
    Block,
    Stencil,
    Condensed,
    Wide,
    Slab,
    /// Written with a thick pen.
    Marker,
    Script,
    Blackletter,
}

impl Font {
    pub const ALL: [Font; 8] = [
        Font::Block,
        Font::Stencil,
        Font::Condensed,
        Font::Wide,
        Font::Slab,
        Font::Marker,
        Font::Script,
        Font::Blackletter,
    ];

    /// Its file, and its capitals' height (the file's units); None for the block letters.
    fn face(self) -> Option<&'static (Face<'static>, f32)> {
        static FACES: OnceLock<Vec<(Face<'static>, f32)>> = OnceLock::new();
        let faces = FACES.get_or_init(|| {
            macro_rules! file {
                ($name:literal) => {
                    &include_bytes!(concat!("../../../assets/liveries/fonts/", $name, ".ttf"))[..]
                };
            }
            // As in `ALL`, after the block letters.
            [
                file!("stencil"),
                file!("condensed"),
                file!("wide"),
                file!("slab"),
                file!("marker"),
                file!("script"),
                file!("blackletter"),
            ]
            .map(|data| {
                let face = Face::parse(data, 0).expect("a font of the game's");
                let h = face.glyph_index('H').and_then(|g| face.glyph_bounding_box(g));
                (face, h.expect("an H").y_max as f32)
            })
            .into()
        });
        faces.get((self as usize).checked_sub(1)?)
    }
}

/// Half a block letter's stroke, and from one letter to the next (letter heights).
pub const PEN: f32 = 0.085;
const ADVANCE: f32 = 0.80;
/// The grid's units in a letter's height, its strokes' width taken off.
const UNIT: f32 = (1.0 - 2.0 * PEN) / 6.0;
/// The room a block letter leaves before the next.
const GAP: f32 = ADVANCE - 4.0 * UNIT - 2.0 * PEN;

/// A letter's strokes: lines through grid points, written as x and y digits, apart by spaces.
fn strokes(c: char) -> Option<&'static str> {
    Some(match c {
        '0' => "103041453616050110",
        '1' => "152620 1030",
        '2' => "05163645440040",
        '3' => "0516364544334241301001 1333",
        '4' => "30360242",
        '5' => "460603334241301001",
        '6' => "4536160501103041423303",
        '7' => "064610",
        '8' => "13040516364544331302011030414233",
        '9' => "0110304145361605041343",
        'A' => "000416364440 0242",
        'B' => "00063645443342413000 0333",
        'C' => "4536160501103041",
        'D' => "00062644422000",
        'E' => "46060040 0333",
        'F' => "460600 0333",
        'G' => "45361605011030414323",
        'H' => "0006 4046 0343",
        'I' => "1636 1030 2620",
        'J' => "4641301001",
        'K' => "0006 0246 1340",
        'L' => "060040",
        'M' => "0006234640",
        'N' => "00064046",
        'O' => "103041453616050110",
        'P' => "00063645443303",
        'Q' => "103041453616050110 2240",
        'R' => "00063645443303 2340",
        'S' => "453616050413334241301001",
        'T' => "0646 2620",
        'U' => "060110304146",
        'V' => "062046",
        'W' => "0610233046",
        'X' => "0046 0640",
        'Y' => "062346 2320",
        'Z' => "06460040",
        '-' => "1333",
        '/' => "0046",
        '.' => "2021",
        ' ' => "",
        _ => return None,
    })
}

/// A letter's outline, in short straight pieces.
struct Outline {
    lo: Vec2,
    hi: Vec2,
    edges: Vec<(Vec2, Vec2)>,
}

/// A text's letters (letter heights, its middle at the origin) and how wide it is.
pub struct Lettering {
    /// The block letters' strokes.
    lines: Vec<(Vec2, Vec2)>,
    outlines: Vec<Outline>,
    pub width: f32,
    /// How far it reaches (letters under the line, accents).
    lo: Vec2,
    hi: Vec2,
}

pub fn lettering(text: &str, font: Font) -> Lettering {
    let (mut lines, mut outlines) = (Vec::new(), Vec::new());
    let (mut x, mut gap) = (0.0, 0.0);
    for c in text.chars() {
        // (The block letters have no small ones.)
        let block = font == Font::Block;
        let big: Vec<char> = if block { c.to_uppercase().collect() } else { vec![c] };
        for c in big {
            if block && let Some(runs) = strokes(c) {
                for run in runs.split(' ') {
                    let d: Vec<f32> = run.bytes().map(|b| (b - b'0') as f32).collect();
                    let at: Vec<Vec2> = d
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|p| Vec2::new(x + PEN + p[0] * UNIT, p[1] * UNIT + PEN - 0.5))
                        .collect();
                    lines.extend(at.windows(2).map(|w| (w[0], w[1])));
                }
                (x, gap) = (x + ADVANCE, GAP);
                continue;
            }
            // One the font lacks is another's; one they all lack leaves its space.
            let found = [font, Font::Condensed, Font::Slab].into_iter().find_map(|f| {
                let (face, height) = f.face()?;
                Some((face, 1.0 / height, face.glyph_index(c)?))
            });
            gap = 0.0;
            let Some((face, scale, glyph)) = found else {
                x += 0.5;
                continue;
            };
            let mut pen = Pen { at: Vec2::new(x, -0.5), scale, ..Pen::default() };
            face.outline_glyph(glyph, &mut pen);
            if !pen.edges.is_empty() {
                let points = || pen.edges.iter().flat_map(|e| [e.0, e.1]);
                outlines.push(Outline {
                    lo: points().fold(Vec2::MAX, Vec2::min),
                    hi: points().fold(Vec2::MIN, Vec2::max),
                    edges: pen.edges,
                });
            }
            x += face.glyph_hor_advance(glyph).unwrap_or(0) as f32 * scale;
        }
    }
    let width = (x - gap).max(0.1);
    // Its middle to the origin.
    let shift = |p: &mut Vec2| p.x -= width / 2.0;
    for (a, b) in lines.iter_mut().chain(outlines.iter_mut().flat_map(|o| &mut o.edges)) {
        shift(a);
        shift(b);
    }
    let (mut lo, mut hi) = (Vec2::new(-width / 2.0, -0.5), Vec2::new(width / 2.0, 0.5));
    for o in &mut outlines {
        shift(&mut o.lo);
        shift(&mut o.hi);
        (lo, hi) = (lo.min(o.lo), hi.max(o.hi));
    }
    Lettering { lines, outlines, width, lo, hi }
}

/// Takes down a letter's outline as straight pieces.
#[derive(Default)]
struct Pen {
    at: Vec2,
    scale: f32,
    start: Vec2,
    last: Vec2,
    edges: Vec<(Vec2, Vec2)>,
}

impl Pen {
    fn point(&self, x: f32, y: f32) -> Vec2 {
        self.at + Vec2::new(x, y) * self.scale
    }

    fn to(&mut self, p: Vec2) {
        if p != self.last {
            self.edges.push((self.last, p));
        }
        self.last = p;
    }
}

impl ttf_parser::OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = self.point(x, y);
        self.last = self.start;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.to(self.point(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.last, self.point(x1, y1), self.point(x, y));
        for i in 1..=4 {
            let t = i as f32 / 4.0;
            self.to(a.lerp(b, t).lerp(b.lerp(c, t), t));
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.last, self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        for i in 1..=6 {
            let t = i as f32 / 6.0;
            let (p, q, r) = (a.lerp(b, t), b.lerp(c, t), c.lerp(d, t));
            self.to(p.lerp(q, t).lerp(q.lerp(r, t), t));
        }
    }

    fn close(&mut self) {
        self.to(self.start);
    }
}

fn near(&(a, b): &(Vec2, Vec2), p: Vec2) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance_squared(a + d * t)
}

impl Outline {
    /// Whether `p` is in it: its edges go round it (pieces of a letter may overlap).
    fn has(&self, p: Vec2) -> bool {
        let mut round = 0;
        for &(a, b) in &self.edges {
            if (a.y <= p.y) != (b.y <= p.y) {
                let side = (b - a).perp_dot(p - a);
                if b.y > a.y && side > 0.0 {
                    round += 1;
                } else if b.y <= a.y && side < 0.0 {
                    round -= 1;
                }
            }
        }
        round != 0
    }

    /// How much of a square `size` wide round `p` is in it.
    fn cover(&self, p: Vec2, size: f32) -> f32 {
        let r = Vec2::splat(size);
        if p.cmplt(self.lo - r).any() || p.cmpgt(self.hi + r).any() {
            return 0.0;
        }
        let edge = self.edges.iter().map(|e| near(e, p)).fold(f32::MAX, f32::min);
        if edge > size * size {
            return if self.has(p) { 1.0 } else { 0.0 };
        }
        const N: usize = 4;
        let at = |i: usize| ((i as f32 + 0.5) / N as f32 - 0.5) * size;
        let inside = |i: &usize| self.has(p + Vec2::new(at(i % N), at(i / N)));
        (0..N * N).filter(inside).count() as f32 / (N * N) as f32
    }
}

impl Lettering {
    /// How much of a square `size` wide (letter heights) round `p` the letters cover.
    pub fn cover(&self, p: Vec2, size: f32) -> f32 {
        let r = Vec2::splat(size);
        if p.cmplt(self.lo - r).any() || p.cmpgt(self.hi + r).any() {
            return 0.0;
        }
        let mut much = 0.0f32;
        if !self.lines.is_empty() {
            let d = self.lines.iter().map(|l| near(l, p)).fold(f32::MAX, f32::min).sqrt() - PEN;
            much = (0.5 - d / size.max(1e-6)).clamp(0.0, 1.0);
        }
        self.outlines.iter().map(|o| o.cover(p, size)).fold(much, f32::max)
    }

    /// How far it reaches from its middle, at most.
    pub fn reach(&self) -> f32 {
        self.lo.length().max(self.hi.length())
    }

    /// Half its height with what is under the line and the accents, from its middle.
    pub fn half_height(&self) -> f32 {
        self.hi.y.max(-self.lo.y)
    }
}

/// Whether the block letters have the letter.
pub fn has(c: char) -> bool {
    c.to_uppercase().all(|c| strokes(c).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_whole_strokes_on_the_grid() {
        for c in (' '..='~').filter(|&c| has(c) && c != ' ') {
            for run in strokes(c.to_ascii_uppercase()).unwrap().split(' ') {
                assert!(run.len() >= 4 && run.len() % 2 == 0, "{c}: {run}");
                assert!(run.bytes().step_by(2).all(|b| (b'0'..=b'4').contains(&b)), "{c}: {run}");
                assert!(
                    run.bytes().skip(1).step_by(2).all(|b| (b'0'..=b'6').contains(&b)),
                    "{c}: {run}"
                );
            }
        }
        assert!(('A'..='Z').chain('0'..='9').all(has));
    }

    #[test]
    fn letters_are_centred() {
        let t = lettering("88", Font::Block);
        assert!((t.width - (0.80 + 4.0 * UNIT + 2.0 * PEN)).abs() < 1e-5);
        assert_eq!(t.cover(Vec2::ZERO, 0.01), 0.0, "the gap between them");
        let xs = t.lines.iter().flat_map(|l| [l.0.x, l.1.x]);
        let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
        assert!((lo + hi).abs() < 1e-5);
    }

    /// An H in every font: its uprights reach from top to bottom, its middle is filled, and
    /// over its bar is a gap.
    #[test]
    fn every_font_draws() {
        for f in Font::ALL {
            let t = lettering("H", f);
            let ink = |y: f32| {
                let on = |i: &i32| t.cover(Vec2::new(*i as f32 / 100.0, y), 0.01) > 0.5;
                (-60..60).filter(on).count()
            };
            assert!(ink(0.45) > 5 && ink(-0.45) > 5, "{f:?}");
            assert_eq!((ink(0.8), ink(-0.8)), (0, 0), "{f:?}");
            for c in ('0'..='9').chain('A'..='Z').chain('a'..='z').chain("ÄÉЯҐЇŁñß".chars())
            {
                let t = lettering(&c.to_string(), f);
                assert!(!t.lines.is_empty() || !t.outlines.is_empty(), "{f:?} {c}");
                assert!(t.width > 0.1 && t.width < 2.0, "{f:?} {c}: {}", t.width);
            }
        }
        // Small letters stay small, except in block letters.
        let high = |f| lettering("x", f).outlines.first().map(|o| o.hi.y);
        assert!(high(Font::Slab).unwrap() < 0.4 && high(Font::Block).is_none());
        // Nothing to draw for what nobody has.
        assert!(lettering("\u{4e2d}", Font::Slab).outlines.is_empty());
    }

    /// The hole of an O is empty, also where a letter is made of overlapping pieces.
    #[test]
    fn a_letters_hole_is_empty() {
        for f in [Font::Condensed, Font::Slab, Font::Wide] {
            let t = lettering("O", f);
            assert_eq!(t.cover(Vec2::ZERO, 0.02), 0.0, "{f:?}");
            assert_eq!(t.cover(Vec2::new(t.outlines[0].lo.x + 0.1, 0.0), 0.02), 1.0, "{f:?}");
        }
    }
}
