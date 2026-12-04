//! The engine monitor display (EMD) of the F-15E (and the F/A-18E's and EA-18G's engine
//! screen): a black liquid crystal display, both engines' speed (%), turbine temperature
//! (deg C), fuel flow (pounds an hour) and oil pressure (psi) in white seven-segment
//! figures left and right of their legends, the nozzles' positions (%) on two quarter arcs
//! with their pointers between.

use crate::canvas::Canvas;
use crate::eng_page::Eng;
use crate::font::{Align, stroke_text_at};
use bevy::prelude::*;

const BLACK: u8 = 5;
const GREY: u8 = 7;
const RED: u8 = 13;
const WHITE: u8 = 15;

/// The seven segments lit for each digit (a top, b top right, c bottom right, d bottom, e bottom
/// left, f top left, g middle).
const SEGMENTS: [u8; 10] = [
    0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111,
    0b1111111, 0b1101111,
];

/// A number in seven-segment figures, right-aligned at `x` (its top at `y`, `h` tall).
fn figures(c: &mut Canvas, x: f32, y: f32, h: f32, value: i32, colour: u8) {
    digits(c, x, y, h, &value.max(0).to_string(), colour);
}

/// Seven-segment figures (digits, a blank for a space, a colon's two dots for ':'),
/// right-aligned at `x`, their top at `y`, `h` tall.
pub(crate) fn digits(c: &mut Canvas, x: f32, y: f32, h: f32, text: &str, colour: u8) {
    let w = h * 0.52;
    let gap = h * 0.16;
    let pen = (h * 0.11).max(1.0);
    let colon = h * 0.12;
    let width: f32 = text.bytes().map(|ch| if ch == b':' { colon } else { w }).sum::<f32>()
        + (text.len().max(1) - 1) as f32 * gap;
    let mut left = x - width;
    for ch in text.bytes() {
        if ch == b':' {
            for dy in [0.3, 0.7] {
                let q = Vec2::new(left + colon / 2.0, y + h * dy);
                c.stroke(q - Vec2::Y * pen * 0.5, q + Vec2::Y * pen * 0.5, pen, colour);
            }
            left += colon + gap;
            continue;
        }
        if !ch.is_ascii_digit() {
            left += w + gap;
            continue;
        }
        let bits = SEGMENTS[(ch - b'0') as usize];
        let (l, r, t, m, b) = (left, left + w, y, y + h / 2.0, y + h);
        let inset = pen * 0.6;
        let segs = [
            (Vec2::new(l + inset, t), Vec2::new(r - inset, t)),
            (Vec2::new(r, t + inset), Vec2::new(r, m - inset)),
            (Vec2::new(r, m + inset), Vec2::new(r, b - inset)),
            (Vec2::new(l + inset, b), Vec2::new(r - inset, b)),
            (Vec2::new(l, m + inset), Vec2::new(l, b - inset)),
            (Vec2::new(l, t + inset), Vec2::new(l, m - inset)),
            (Vec2::new(l + inset, m), Vec2::new(r - inset, m)),
        ];
        for (k, (p, q)) in segs.into_iter().enumerate() {
            if bits & (1 << k) != 0 {
                c.stroke(p, q, pen, colour);
            }
        }
        left += w + gap;
    }
}

/// Draws the EMD in the box from `lo` to `hi` of `c` (cleared black).
pub fn draw_in(c: &mut Canvas, lo: Vec2, hi: Vec2, e: &Eng) {
    draw_style(c, lo, hi, e, false);
}

/// Draws the engine window of the F/A-18E's and EA-18G's integrated fuel/engine indicator
/// (`ifei`) in the box from `lo` to `hi` of `c`: the EMD's readings with the IFEI's legends,
/// the fuel flow in hundreds of pounds an hour.
pub fn draw_ifei(c: &mut Canvas, lo: Vec2, hi: Vec2, e: &Eng) {
    draw_style(c, lo, hi, e, true);
}

fn draw_style(c: &mut Canvas, lo: Vec2, hi: Vec2, e: &Eng, ifei: bool) {
    c.fill_rect(lo.x as i32, lo.y as i32, (hi.x - lo.x) as i32, (hi.y - lo.y) as i32, BLACK);
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    let at = |x: f32, y: f32| lo + Vec2::new(x * w, y * h);
    let label = |c: &mut Canvas, y: f32, s: &str| {
        let q = at(0.5, y);
        stroke_text_at(c, q.x, q.y, s, h * 0.040, 1.0, WHITE, Align::Centre);
    };
    let fig_h = h * 0.10;
    let columns = [0.33, 0.97];
    let value = |c: &mut Canvas, col: usize, y: f32, v: f32, fire: bool| {
        let q = at(columns[col], y);
        figures(c, q.x, q.y, fig_h, v.round() as i32, if fire { RED } else { WHITE });
    };
    let small = h * 0.045;
    let lq = at(0.06, 0.04);
    stroke_text_at(c, lq.x, lq.y, "L", small, 1.0, WHITE, Align::Left);
    let rq = at(0.94, 0.04);
    stroke_text_at(c, rq.x, rq.y, "R", small, 1.0, WHITE, Align::Right);
    label(c, 0.05, "ENGINE");
    // (The IFEI's fuel flow in hundreds of pounds an hour.)
    let per = e.flow / e.engines.max(1) as f32 / if ifei { 100.0 } else { 1.0 };
    let names = if ifei { ["RPM", "TEMP", "FF"] } else { ["RPM %", "TEMP C", "FF"] };
    let rows = [(0.08, names[0], e.core), (0.24, names[1], e.temp), (0.40, names[2], [per; 4])];
    for (y, name, v) in rows {
        let fire = |i: usize| e.fire && i == 0;
        value(c, 0, y, v[0], fire(0));
        value(c, 1, y, v[1.min(e.engines.max(1) - 1)], fire(1));
        label(c, y + 0.06, name);
    }
    label(c, 0.52, if ifei { "X100" } else { "PPH" });
    // The nozzles: quarter arcs round a centre high and outboard, from 0 (pointing inboard,
    // level with the centre) down to 100 (straight under it), a pointer out from the centre.
    let r = w.min(h) * 0.21;
    for (i, side) in [(0usize, -1.0f32), (1, 1.0)] {
        let o = at(0.5 + side * 0.10, 0.59) + Vec2::new(side * r, 0.0);
        let dir = |f: f32| {
            let t = f * std::f32::consts::FRAC_PI_2;
            Vec2::new(-side * t.cos(), t.sin())
        };
        let (a0, a1) = if side < 0.0 {
            (0.0, std::f32::consts::FRAC_PI_2)
        } else {
            (std::f32::consts::FRAC_PI_2, std::f32::consts::PI)
        };
        c.arc(o, r, a0, a1, 1.2, WHITE);
        for f in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
            c.stroke(o + dir(f) * r, o + dir(f) * (r - 5.0), 1.2, WHITE);
        }
        // The legends: 0 over the arc's top end (inboard of it on the IFEI), 50 inside its
        // middle, 100 outboard of its foot.
        let small = small * 0.8;
        let zero = if ifei {
            o + dir(0.0) * (r + small * 0.5 + 3.0)
        } else {
            o + dir(0.0) * r - Vec2::new(0.0, small + 3.0)
        };
        for (q, s) in [
            (zero, "0"),
            (o + dir(0.5) * (r - small - 8.0), "50"),
            (o + dir(1.0) * r + Vec2::new(side * (small * 2.0 + 3.0), 0.0), "100"),
        ] {
            stroke_text_at(c, q.x, q.y, s, small, 1.0, GREY, Align::Centre);
        }
        let k = (e.nozzle[i.min(e.engines.max(1) - 1)] / 100.0).clamp(0.0, 1.0);
        c.stroke(o + dir(k) * (r * 0.45), o + dir(k) * (r - 3.0), 1.6, WHITE);
    }
    if ifei {
        label(c, 0.68, "NOZ");
    } else {
        label(c, 0.63, "NOZ");
        label(c, 0.68, "POS");
        label(c, 0.73, "%");
    }
    for i in 0..2 {
        value(c, i, 0.85, e.oil[i.min(e.engines.max(1) - 1)], false);
    }
    label(c, 0.90, if ifei { "OIL" } else { "OIL PSI" });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws the EMD on all of `c`.
    fn draw(c: &mut Canvas, e: &Eng) {
        let (w, h) = (c.w as f32, c.h as f32);
        draw_in(c, Vec2::ZERO, Vec2::new(w, h), e);
    }

    fn sample() -> Eng {
        Eng {
            engines: 2,
            core: [90.0, 90.0, 0.0, 0.0],
            temp: [880.0, 880.0, 0.0, 0.0],
            flow: 16_000.0,
            nozzle: [15.0, 15.0, 0.0, 0.0],
            oil: [40.0, 40.0, 0.0, 0.0],
            ..Default::default()
        }
    }

    /// The EMD draws its figures inside its canvas.
    #[test]
    fn the_emd_draws() {
        let mut c = Canvas::new(200, 220);
        draw(&mut c, &sample());
        assert!(c.px.iter().any(|&p| p == WHITE));
        assert!(c.px.iter().all(|&p| [BLACK, GREY, WHITE, RED].contains(&p)));
    }

    /// Preview aid: `SM89_A6_PNG=<dir> cargo test --lib emd::tests::preview -- --ignored`.
    #[test]
    #[ignore]
    fn preview() {
        let mut c = Canvas::scaled(200, 220, 2);
        draw(&mut c, &sample());
        let mut lut = [u32::from_le_bytes([0, 0, 0, 255]); 256];
        lut[WHITE as usize] = u32::from_le_bytes([235, 235, 235, 255]);
        lut[GREY as usize] = u32::from_le_bytes([150, 150, 150, 255]);
        lut[RED as usize] = u32::from_le_bytes([230, 40, 30, 255]);
        crate::intruder::dump_png(&c, &lut, "emd");
    }
}
