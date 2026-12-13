//! The F-35C's integrated standby flight display: the square screen in the centre column under
//! the panoramic display. The attitude (sky over ground, the pitch ladder, the bank scale and
//! the aircraft symbol, `panel::adi_square`) behind the airspeed tape on the left, the
//! altitude tape on the right, the heading strip along the bottom; Mach and g over the speed
//! tape, the vertical speed under the altitude tape.

use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::flight::Aircraft;
use crate::font::{Align, stroke_text_at};

const BLACK: u8 = 5;
const WHITE: u8 = 15;
const GREEN: u8 = 10;
const CYAN: u8 = 11;

/// What the standby display shows, from the aircraft (None: level, still).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Isfd {
    /// Radians: heading clockwise from north, pitch nose up, roll right wing down.
    pub heading: f32,
    pub pitch: f32,
    pub roll: f32,
    pub knots: f32,
    pub feet: f32,
    /// Feet per minute.
    pub climb: f32,
    pub mach: f32,
    pub g: f32,
}

impl Isfd {
    pub fn of(a: &Aircraft) -> Self {
        let (heading, pitch, roll) = a.euler();
        let feet = a.altitude;
        Self {
            heading,
            pitch,
            roll,
            knots: a.knots(),
            feet,
            climb: a.climb_rate * 60.0,
            mach: a.knots() / sound_knots(feet),
            g: a.gees / 16.0,
        }
    }
}

/// The speed of sound (knots) at an altitude (feet): the standard atmosphere's, constant above
/// the tropopause.
pub fn sound_knots(feet: f32) -> f32 {
    661.5 * (1.0 - 6.875e-6 * feet.clamp(0.0, 36_089.0)).sqrt()
}

/// Draws the standby display on its square canvas.
pub fn draw(c: &mut Canvas, s: &Isfd) {
    crate::panel::adi_square(c, s.pitch, s.roll);
    let (w, h) = (c.w as f32, c.h as f32);
    let n = w.min(h);
    let th = n / 16.0;
    let line = (n / 160.0).max(1.0);
    // The tapes: dark bands with their scales, the readout boxes at their middle.
    let tape_w = n * 0.19;
    let mid = h * 0.47;
    let px_per = n * 0.45 / 50.0;
    for (left, value, step) in [(true, s.knots, 10.0f32), (false, s.feet, 100.0f32)] {
        let x0 = if left { 0.0 } else { w - tape_w };
        let band = (x0.round() as i32, 0, tape_w.round() as i32, (h * 0.86) as i32);
        c.fill_rect(band.0, band.1, band.2, band.3, BLACK);
        let scale = if left { px_per * 5.0 / step } else { px_per * 5.0 / step * 0.5 };
        let first = (value / step).floor() as i32 - 8;
        for k in first..first + 17 {
            let v = k as f32 * step;
            let y = mid - (v - value) * scale;
            if !(th..h * 0.86 - th * 0.6).contains(&y) || v < 0.0 {
                continue;
            }
            let (tx, tick) =
                if left { (x0 + tape_w - 2.0, -n * 0.03) } else { (x0 + 2.0, n * 0.03) };
            c.stroke(Vec2::new(tx, y), Vec2::new(tx + tick, y), line, WHITE);
            let major = if left { k % 2 == 0 } else { k % 5 == 0 };
            if major {
                let label = format!("{}", v.round() as i32);
                let (lx, align) = if left {
                    (x0 + tape_w - n * 0.04, Align::Right)
                } else {
                    (x0 + n * 0.04, Align::Left)
                };
                stroke_text_at(c, lx, y, &label, th * 0.7, line, WHITE, align);
            }
        }
        // The readout box.
        let bh = th * 1.6;
        let (bx, bw) = (x0 + 1.0, tape_w - 2.0);
        c.fill_rect(bx as i32, (mid - bh / 2.0) as i32, bw as i32, bh as i32, BLACK);
        c.frame(Vec2::new(bx, mid - bh / 2.0), Vec2::new(bx + bw, mid + bh / 2.0), line, WHITE);
        let text = format!("{}", value.max(0.0).round() as i32);
        let cx = if left { bx + bw - n * 0.02 } else { bx + n * 0.02 };
        stroke_text_at(
            c,
            cx,
            mid,
            &text,
            th,
            line * 1.3,
            WHITE,
            if left { Align::Right } else { Align::Left },
        );
    }
    // Mach and g over the speed tape, the vertical speed under the altitude tape.
    stroke_text_at(
        c,
        n * 0.02,
        th * 0.8,
        &format!("M{:.2}", s.mach),
        th * 0.75,
        line,
        GREEN,
        Align::Left,
    );
    stroke_text_at(
        c,
        n * 0.02,
        th * 1.9,
        &format!("{:.1}G", s.g),
        th * 0.75,
        line,
        GREEN,
        Align::Left,
    );
    let vvi = (s.climb / 10.0).round() * 10.0;
    stroke_text_at(
        c,
        w - n * 0.02,
        th * 0.8,
        &format!("{vvi:+.0}"),
        th * 0.75,
        line,
        GREEN,
        Align::Right,
    );
    // The heading strip along the bottom: ticks every 5 degrees, numbers every 10 (in tens).
    let y0 = h * 0.86;
    c.fill_rect(0, y0 as i32, w as i32, (h - y0).ceil() as i32, BLACK);
    let hdg = s.heading.to_degrees().rem_euclid(360.0);
    let per = w / 60.0;
    let first = ((hdg - 30.0) / 5.0).floor() as i32;
    for k in first..first + 14 {
        let d = k as f32 * 5.0;
        let x = w / 2.0 + (d - hdg) * per;
        if !(0.0..w).contains(&x) {
            continue;
        }
        let big = k.rem_euclid(2) == 0;
        c.stroke(
            Vec2::new(x, y0),
            Vec2::new(x, y0 + if big { th * 0.5 } else { th * 0.3 }),
            line,
            WHITE,
        );
        if big {
            let label = format!("{:02}", (d.rem_euclid(360.0) / 10.0).round() as i32 % 36);
            stroke_text_at(c, x, y0 + th * 1.05, &label, th * 0.6, line, WHITE, Align::Centre);
        }
    }
    // The lubber line and the heading's box.
    c.stroke(
        Vec2::new(w / 2.0, y0 - th * 0.4),
        Vec2::new(w / 2.0, y0 + th * 0.6),
        line * 1.5,
        CYAN,
    );
}
