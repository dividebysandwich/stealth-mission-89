//! The block letters of the markings: strokes on a grid 4 wide and 6 high.

use glam::Vec2;

/// Half a stroke's width, and from one letter to the next (letter heights).
pub const PEN: f32 = 0.085;
const ADVANCE: f32 = 0.80;
/// The grid's units in a letter's height, its strokes' width taken off.
const UNIT: f32 = (1.0 - 2.0 * PEN) / 6.0;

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

/// A text's lines (letter heights, its middle at the origin) and how wide it is.
pub struct Lettering {
    pub lines: Vec<(Vec2, Vec2)>,
    pub width: f32,
}

pub fn lettering(text: &str) -> Lettering {
    // (A letter the font lacks leaves its space.)
    let letters: Vec<char> = text.chars().flat_map(char::to_uppercase).collect();
    let width = letters.len().max(1) as f32 * ADVANCE - (ADVANCE - 4.0 * UNIT - 2.0 * PEN);
    let mut lines = Vec::new();
    for (i, &c) in letters.iter().enumerate() {
        let left = i as f32 * ADVANCE - width / 2.0 + PEN;
        for run in strokes(c).unwrap_or("").split(' ') {
            let d: Vec<f32> = run.bytes().map(|b| (b - b'0') as f32).collect();
            let at: Vec<Vec2> = d
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| Vec2::new(left + p[0] * UNIT, p[1] * UNIT + PEN - 0.5))
                .collect();
            lines.extend(at.windows(2).map(|w| (w[0], w[1])));
        }
    }
    Lettering { lines, width }
}

impl Lettering {
    /// How far `p` is outside its strokes (inside negative), letter heights.
    pub fn distance(&self, p: Vec2) -> f32 {
        let line = |&(a, b): &(Vec2, Vec2)| {
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
            p.distance_squared(a + d * t)
        };
        self.lines.iter().map(line).fold(f32::MAX, f32::min).sqrt() - PEN
    }
}

/// Whether the font has the letter.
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
        let t = lettering("88");
        assert!((t.width - (0.80 + 4.0 * UNIT + 2.0 * PEN)).abs() < 1e-5);
        assert!(t.distance(Vec2::new(0.0, 0.0)) > 0.0, "the gap between them");
        let xs = t.lines.iter().flat_map(|l| [l.0.x, l.1.x]);
        let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
        assert!((lo + hi).abs() < 1e-5);
    }
}
