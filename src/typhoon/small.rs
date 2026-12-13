//! The Typhoon's small displays: the up-front display under the HUD (the steering, the
//! target, the radios: `draw_ufd`, on the data entry display's canvas) and the engine and fuel
//! panel under it (`draw_engines`: each engine's NL on its arc, the forward, rear and total
//! fuel, the two radios' channels).

use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use crate::mfd::MfdParams;

const BLACK: u8 = 5;
const DARK: u8 = 8;
const GREEN: u8 = 10;
const WHITE: u8 = 15;
const AMBER: u8 = 18;
const LB_KG: f32 = 2.2046;

/// The engine and fuel panel's canvas (units, texels a unit): its face, 103 by 77 mm, at six
/// texels a millimetre (its strokes and digits sharp from the pilot's seat).
pub const ENGINES_CANVAS: (usize, usize, usize) = (104, 77, 6);

/// The up-front display: six lines of green text (`lines`, at most `UFD_COLS` characters).
pub const UFD_COLS: usize = 20;

pub fn draw_ufd(c: &mut Canvas, fonts: &crate::font::Fonts, lines: &[String; 6]) {
    c.clear(BLACK);
    let scale = (c.w as i32 / (UFD_COLS as i32 * 6)).clamp(1, 3);
    let pitch = (c.h as i32 - 8) / lines.len() as i32;
    for (i, line) in lines.iter().enumerate() {
        let text: String = line.chars().take(UFD_COLS).collect();
        fonts.text_scaled(c, 6, 6 + i as i32 * pitch, text.to_uppercase().as_bytes(), GREEN, scale);
    }
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, 1.0, col, align);
}

/// A boxed digital readout centred on (x, y), `w` wide.
fn readout(c: &mut Canvas, x: f32, y: f32, w: f32, s: &str, col: u8) {
    c.frame(Vec2::new(x - w / 2.0, y - 4.5), Vec2::new(x + w / 2.0, y + 4.5), 0.6, DARK);
    text(c, x, y, s, READOUT_H, col, Align::Centre);
}

/// Text heights (units): the labels', the readouts' digits, the channels', the frequencies'.
const LABEL_H: f32 = 3.5;
const READOUT_H: f32 = 4.5;
const CHANNEL_H: f32 = 7.0;
const FREQ_H: f32 = 5.0;
/// The NL dials: their middles' x (from each side) and y, their radius.
const DIAL_X: f32 = 16.0;
const DIAL_Y: f32 = 20.0;
const DIAL_R: f32 = 11.0;
/// The fuel readouts: their rows' y, the labels' left edge, the boxes' middle and width.
const FUEL_ROWS: [f32; 3] = [7.0, 18.0, 29.0];
const FUEL_LABEL_X: f32 = 32.0;
const FUEL_BOX: (f32, f32) = (61.5, 22.0);
/// The radios' band: the line over it, the names' and channels' row, the frequencies' row.
const RADIO_LINE: f32 = 39.0;
const RADIO_NAME_Y: f32 = 46.0;
const RADIO_FREQ_Y: f32 = 62.0;

/// The engine and fuel panel: each engine's NL on a dial (its arc open at the bottom, the
/// value inside it, NL in the gap), the forward, rear and total fuel (kg) in boxes between
/// them, the two radios' channels and frequencies under a line. Laid out so nothing touches.
pub fn draw_engines(c: &mut Canvas, p: &MfdParams) {
    c.clear(BLACK);
    let Ok((a, _)) = p.aircraft.single() else { return };
    let k = p.constants.as_deref();
    let bingo = k.map_or(2000.0, |k| k.bingo);
    let e = crate::eng_page::Eng::of(crate::aircraft::AircraftKind::Typhoon, a, k);
    let w = ENGINES_CANVAS.0 as f32;
    let a0 = 135f32.to_radians();
    let span = 270f32.to_radians();
    for (i, x) in [DIAL_X, w - DIAL_X].into_iter().enumerate() {
        let o = Vec2::new(x, DIAL_Y);
        let v = e.fan[i.min(e.engines.saturating_sub(1))];
        let share = (v / 110.0).clamp(0.0, 1.0);
        c.arc(o, DIAL_R, a0, a0 + span, 0.8, DARK);
        if share > 0.0 {
            c.arc(o, DIAL_R, a0, a0 + span * share, 2.0, GREEN);
        }
        text(c, x, DIAL_Y, &format!("{v:.0}"), READOUT_H + 0.5, GREEN, Align::Centre);
        text(c, x, DIAL_Y + DIAL_R - 1.0, "NL", LABEL_H, WHITE, Align::Centre);
    }
    let total = a.fuel / LB_KG;
    let col = if a.fuel < bingo { AMBER } else { GREEN };
    for (row, (name, kg)) in
        [("FWD", total * 0.55), ("REAR", total * 0.45), ("TOTAL", total)].into_iter().enumerate()
    {
        let y = FUEL_ROWS[row];
        text(c, FUEL_LABEL_X, y, name, LABEL_H, WHITE, Align::Left);
        readout(c, FUEL_BOX.0, y, FUEL_BOX.1, &format!("{kg:.0}"), col);
    }
    c.stroke(Vec2::new(4.0, RADIO_LINE), Vec2::new(w - 4.0, RADIO_LINE), 0.6, DARK);
    c.stroke(Vec2::new(w / 2.0, RADIO_LINE + 3.0), Vec2::new(w / 2.0, 73.0), 0.6, DARK);
    for (i, (name, ch, freq)) in
        [("RAD 1", "16", "377.550"), ("RAD 2", "1", "279.075")].into_iter().enumerate()
    {
        let x = if i == 0 { 4.0 } else { w / 2.0 + 2.0 };
        text(c, x, RADIO_NAME_Y, name, LABEL_H, WHITE, Align::Left);
        text(c, x + w / 2.0 - 6.0, RADIO_NAME_Y + 1.0, ch, CHANNEL_H, GREEN, Align::Right);
        text(c, x, RADIO_FREQ_Y, freq, FREQ_H, GREEN, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::stroke_width;

    /// The panel's texts keep clear of each other and of the dials and boxes (their widths as
    /// the stroke font draws them, with the widest values).
    #[test]
    fn engine_panel_nothing_touches() {
        let w = ENGINES_CANVAS.0 as f32;
        // The widest NL inside its dial's ring.
        assert!(stroke_width("110", READOUT_H + 0.5) / 2.0 < DIAL_R - 1.5);
        // NL in the arc's gap: the arc's ends at 45 degrees under the middle.
        let gap = DIAL_R * std::f32::consts::FRAC_1_SQRT_2;
        assert!(stroke_width("NL", LABEL_H) / 2.0 < gap - 1.0);
        // The labels left of the boxes, the boxes clear of the right dial.
        let label = stroke_width("TOTAL", LABEL_H);
        assert!(
            FUEL_DIAL_CLEAR < FUEL_LABEL_X
                && FUEL_LABEL_X + label < FUEL_BOX.0 - FUEL_BOX.1 / 2.0 - 1.0
        );
        assert!(FUEL_BOX.0 + FUEL_BOX.1 / 2.0 < w - DIAL_X - DIAL_R - 1.0);
        // (At most some 7,500 kg with three tanks: four digits.)
        assert!(stroke_width("9999", READOUT_H) < FUEL_BOX.1 - 1.0);
        // The rows' boxes apart, the last over the radios' line.
        assert!(FUEL_ROWS[1] - FUEL_ROWS[0] > 9.0 && FUEL_ROWS[2] - FUEL_ROWS[1] > 9.0);
        assert!(FUEL_ROWS[2] + 4.5 < RADIO_LINE - 1.0);
        // A radio's name left of its channel, its frequency inside its half.
        let half = w / 2.0;
        assert!(
            4.0 + stroke_width("RAD 1", LABEL_H)
                < 4.0 + half - 6.0 - stroke_width("16", CHANNEL_H) - 2.0
        );
        assert!(4.0 + stroke_width("377.550", FREQ_H) < half - 2.0);
        assert!(RADIO_NAME_Y + 1.0 + CHANNEL_H / 2.0 < RADIO_FREQ_Y - FREQ_H / 2.0 - 2.0);
    }

    /// The left dial's right edge, which the fuel labels keep right of.
    const FUEL_DIAL_CLEAR: f32 = DIAL_X + DIAL_R + 1.0;
}
