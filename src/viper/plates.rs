//! The F-16's AVIONICS POWER panel as built: a 5.75 x 3.75 inch plate on the right console with
//! its legends engraved white (`Elem::ViperPlate`, drawn once and cached), and where its
//! toggle switches and pointer knobs stand on it (`cockpit3d::layout`, millimetres from the
//! plate's top left; the plate's top outboard, its left forward).

use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at, stroke_width};
use bevy::math::Vec2;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Mutex, OnceLock};

/// A panel plate drawn whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Plate {
    AvionicsPower,
}

/// The plate's size (mm).
pub const SIZE: (f32, f32) = (146.0, 95.0);
/// Atlas texels per millimetre of the plate (more than the panel's: its small engraving).
pub const TEXELS: i32 = 3;

/// The top row's toggle switches (MMC, ST STA, MFD, UFC, MAP), an inch apart, and GPS and DL
/// under them: their bushings' middles.
pub const TOP_ROW: [f32; 5] = [22.2, 47.6, 73.0, 98.4, 123.8];
pub const TOP_Y: f32 = 24.0;
pub const LOW_ROW: [f32; 2] = [63.5, 88.9];
pub const LOW_Y: f32 = 55.0;

/// A pointer knob: its middle on the plate, its skirt's diameter (mm), its positions' legends
/// clockwise and their spacing, the middle position's angle (rad clockwise from up).
pub struct Knob {
    pub at: (f32, f32),
    pub size: f32,
    pub legends: &'static [&'static str],
    pub step: f32,
    pub mount: f32,
}

impl Knob {
    /// Its turn from the first position to the last.
    pub fn sweep(&self) -> f32 {
        self.step * (self.legends.len() - 1) as f32
    }

    /// Position `i`'s angle (rad clockwise from up).
    pub fn angle(&self, i: usize) -> f32 {
        self.mount + (i as f32 - (self.legends.len() - 1) as f32 / 2.0) * self.step
    }
}

/// The INS knob (`power::InsKnob`'s order): NAV a little clockwise of up.
pub const INS: Knob = Knob {
    at: (38.0, 74.5),
    size: 24.0,
    legends: &["OFF", "STOR\nHDG", "NORM", "NAV", "CAL", "IN FLT\nALIGN", "ATT"],
    step: 44.0 * PI / 180.0,
    mount: 16.0 * PI / 180.0,
};

/// The MIDS LVT knob: ZERO, OFF, ON.
pub const MIDS: Knob = Knob {
    at: (115.5, 77.0),
    size: 22.0,
    legends: &["ZERO", "OFF", "ON"],
    step: 45.0 * PI / 180.0,
    mount: 0.0,
};

/// The ink and the plate (the palette's white and black).
const INK: u8 = 15;
const BLACK: u8 = 5;
/// The legends' and the vertical title's letters' height (mm).
const LEGEND: f32 = 3.4;
const TITLE: f32 = 4.8;

/// Copies the plate's picture into the atlas rectangle `r` (drawn the first time at that size).
pub fn draw(c: &mut Canvas, r: [i32; 4], plate: Plate) {
    static CACHE: OnceLock<Mutex<HashMap<(Plate, i32, i32), Vec<u8>>>> = OnceLock::new();
    let [x, y, w, h] = r;
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let px = cache.entry((plate, w, h)).or_insert_with(|| {
        let mut p = Canvas::new(w.max(1) as usize, h.max(1) as usize);
        match plate {
            Plate::AvionicsPower => avionics_power(&mut p),
        }
        p.px
    });
    for j in 0..h {
        for i in 0..w {
            c.set(x + i, y + j, px[(j * w + i) as usize]);
        }
    }
}

/// The AVIONICS POWER plate on a canvas its size.
fn avionics_power(c: &mut Canvas) {
    c.fill_rect(0, 0, c.w as i32, c.h as i32, BLACK);
    let s = c.w as f32 / SIZE.0;
    let p = |x: f32, y: f32| Vec2::new(x, y) * s;
    let pen = (LEGEND * s / 7.0).max(1.0);
    let text = |c: &mut Canvas, x: f32, y: f32, t: &str, h: f32| {
        let lines: Vec<&str> = t.lines().collect();
        let pitch = h * 1.3;
        let top = y - pitch * (lines.len() as f32 - 1.0) / 2.0;
        for (i, l) in lines.iter().enumerate() {
            stroke_text_at(
                c,
                x * s,
                (top + pitch * i as f32) * s,
                l,
                h * s,
                pen,
                INK,
                Align::Centre,
            );
        }
    };
    // The title down the left edge, a letter under the other.
    for (column, x, top) in [("AVIONICS", 3.8, 22.0), ("POWER", 8.8, 33.0)] {
        for (i, ch) in column.chars().enumerate() {
            let y = top + i as f32 * 6.7;
            stroke_text_at(
                c,
                x * s,
                y * s,
                &ch.to_string(),
                TITLE * s,
                pen * 1.15,
                INK,
                Align::Centre,
            );
        }
    }
    // The toggles' names over them, OFF under them; the plus between GPS and DL.
    for (x, name) in TOP_ROW.iter().zip(["MMC", "ST STA", "MFD", "UFC", "MAP"]) {
        text(c, *x, 8.0, name, LEGEND);
        text(c, *x, 38.0, "OFF", LEGEND);
    }
    for (x, name) in LOW_ROW.iter().zip(["GPS", "DL"]) {
        text(c, *x, LOW_Y - 12.0, name, LEGEND);
        text(c, *x, LOW_Y + 13.0, "OFF", LEGEND);
    }
    let plus = p((LOW_ROW[0] + LOW_ROW[1]) / 2.0, LOW_Y - 8.0);
    let arm = 1.6 * s;
    c.stroke(plus - Vec2::X * arm, plus + Vec2::X * arm, pen, INK);
    c.stroke(plus - Vec2::Y * arm, plus + Vec2::Y * arm, pen, INK);
    // The knobs' positions round them.
    for knob in [&INS, &MIDS] {
        let centre = Vec2::new(knob.at.0, knob.at.1);
        let r = knob.size / 2.0;
        for (i, legend) in knob.legends.iter().enumerate() {
            let a = knob.angle(i);
            let d = Vec2::new(a.sin(), -a.cos());
            c.stroke((centre + d * (r + 0.4)) * s, (centre + d * (r + 1.9)) * s, pen, INK);
            // The legend clear of the mark: its box's middle as far out as its half-size along
            // the mark's direction.
            let lines = legend.lines().count() as f32;
            let width = legend.lines().map(|l| stroke_width(l, LEGEND)).fold(0.0, f32::max);
            let height = LEGEND * (1.0 + 1.3 * (lines - 1.0));
            let out = r + 2.4 + (d.x.abs() * width + d.y.abs() * height) / 2.0;
            let q = centre + d * out;
            text(c, q.x, q.y, legend, LEGEND);
        }
    }
    // INS: its bracket over the knob, ALIGN's along the arc from STOR HDG to NORM (its ends
    // turned in towards them).
    let (ix, iy) = (INS.at.0, INS.at.1);
    bracket(c, s, pen, "INS", ix - 3.0, 45.5, 31.0);
    let arc_r = INS.size / 2.0 + 12.5;
    let (a0, a1) = (INS.angle(1) + 0.08, INS.angle(2));
    let at = |a: f32, r: f32| p(ix + a.sin() * r, iy - a.cos() * r);
    let mid = (a0 + a1) / 2.0 - 0.02;
    let small = LEGEND * 0.88;
    let gap = stroke_width("ALIGN", small) / 2.0 / arc_r + 0.02;
    for (from, to) in [(a0, mid - gap), (mid + gap, a1)] {
        let n = 4;
        let pts: Vec<Vec2> =
            (0..=n).map(|k| at(from + (to - from) * k as f32 / n as f32, arc_r)).collect();
        c.polyline(&pts, pen, INK);
    }
    for a in [a0, a1] {
        c.stroke(at(a, arc_r), at(a, arc_r - 1.4), pen, INK);
    }
    // (Level text turned to the arc's tangent there: its top outwards.)
    rotated_text(c, at(mid, arc_r), "ALIGN", small * s, pen, mid);
    // MIDS LVT: its bracket over the knob.
    bracket(c, s, pen, "MIDS LVT", MIDS.at.0, 50.5, 40.0);
}

/// A legend in a bracket: its arms out to `width` mm across, their ends turned down.
fn bracket(c: &mut Canvas, s: f32, pen: f32, name: &str, x: f32, y: f32, width: f32) {
    stroke_text_at(c, x * s, y * s, name, LEGEND * s, pen, INK, Align::Centre);
    let half = stroke_width(name, LEGEND) / 2.0 + 1.5;
    let p = |x: f32, y: f32| Vec2::new(x, y) * s;
    for side in [-1.0f32, 1.0] {
        let inner = p(x + side * half, y);
        let outer = p(x + side * (width / 2.0 - 1.2), y);
        let end = p(x + side * width / 2.0, y + 2.4);
        c.polyline(&[inner, outer, end], pen, INK);
    }
}

/// Text centred at `at` turned `angle` (rad clockwise): drawn level on a canvas of its own,
/// then each texel taken from it.
fn rotated_text(c: &mut Canvas, at: Vec2, t: &str, h: f32, pen: f32, angle: f32) {
    let w = stroke_width(t, h) + 2.0 * h;
    let size = (w.max(h) + 4.0).ceil() as usize;
    let mut level = Canvas::new(size, size);
    let mid = size as f32 / 2.0;
    stroke_text_at(&mut level, mid, mid, t, h, pen, INK, Align::Centre);
    let (sin, cos) = angle.sin_cos();
    let half = mid as i32;
    for j in -half..=half {
        for i in -half..=half {
            // Back from the plate's texel to the level text's.
            let (dx, dy) = (i as f32, j as f32);
            let u = mid + dx * cos + dy * sin;
            let v = mid - dx * sin + dy * cos;
            if level.get(u as i32, v as i32) == INK {
                c.set(at.x as i32 + i, at.y as i32 + j, INK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The INS knob's positions are the knob's (`power::InsKnob`), the MIDS knob's three; the
    /// knobs and the toggles keep clear of each other and inside the plate.
    #[test]
    fn plate_fits() {
        assert_eq!(INS.legends.len(), super::super::power::InsKnob::ALL.len());
        assert_eq!(MIDS.legends.len(), 3);
        for k in [&INS, &MIDS] {
            let r = k.size / 2.0;
            assert!(k.at.0 - r > 0.0 && k.at.0 + r < SIZE.0 && k.at.1 + r < SIZE.1);
            for x in LOW_ROW {
                assert!((Vec2::new(x, LOW_Y) - Vec2::new(k.at.0, k.at.1)).length() > r + 8.0);
            }
        }
    }

    /// The plate drawn (`SM89_A6_PNG=<dir>`: and written there to look at).
    #[test]
    fn plate_draws() {
        let (w, h) = ((SIZE.0 * TEXELS as f32) as i32, (SIZE.1 * TEXELS as f32) as i32);
        let mut c = Canvas::new(w as usize + 4, h as usize + 4);
        draw(&mut c, [2, 2, w, h], Plate::AvionicsPower);
        let ink = c.px.iter().filter(|&&p| p == INK).count();
        assert!(ink > 2000, "{ink} ink texels");
        if let Ok(dir) = std::env::var("SM89_A6_PNG") {
            let path = std::path::Path::new(&dir).join("avionics_power.png");
            let rgb: Vec<u8> =
                c.px.iter().flat_map(|&p| if p == INK { [255; 3] } else { [0; 3] }).collect();
            image::save_buffer(path, &rgb, c.w as u32, c.h as u32, image::ColorType::Rgb8).unwrap();
        }
    }
}
