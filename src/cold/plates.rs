//! The cold start panels' plates (`Elem::ColdPlate`): black, their legends engraved white, drawn
//! once and cached, from each plate's engraving (`Engraving`) in millimetres from its top
//! left. Where the switches stand on them is the types' own (`super::a10`).

use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use bevy::math::Vec2;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// A panel plate drawn whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Plate {
    /// The A-10C's ELECTRICAL POWER panel (right console), ENGINE START panel (left
    /// console), auxiliary avionics panel (right console) and armament HUD control panel (front).
    A10Elec,
    A10EngStart,
    A10Aap,
    A10Ahcp,
    /// The AV-8B's ENGINE panel (left console), ELECTRICAL panel and INS mode knob (right
    /// console).
    Av8bEngine,
    Av8bElec,
    Av8bIns,
    /// The F/A-18's ELEC, APU and INS panels (right console).
    Fa18Elec,
    Fa18Apu,
    Fa18Ins,
    /// The F-15E's engine panel (left console), generators and INS knob (right console).
    F15eEngine,
    F15eElec,
    F15eIns,
    /// The F-4E's ENGINE START (left console) and GENERATORS (right console).
    F4eEngine,
    F4eElec,
    /// The F-14B's ENGINE START (the pilot's right console).
    F14Engine,
    /// The AH-64D's engine panel (the pilot's left console).
    Ah64Engine,
}

/// Atlas texels per millimetre of a plate (finer than the panel's: its small engraving; the
/// widest plate still within the atlas' width).
pub const TEXELS: f32 = 2.6;

/// The legends' height (mm).
pub const LEGEND: f32 = 3.4;

/// What is engraved on a plate: its size (mm), its legends (their middle, the text, its
/// height; `\n` breaks a line), its lines (from, to).
pub struct Engraving {
    pub size: (f32, f32),
    pub texts: &'static [((f32, f32), &'static str, f32)],
    pub lines: &'static [((f32, f32), (f32, f32))],
}

impl Plate {
    pub fn engraving(self) -> &'static Engraving {
        match self {
            Plate::A10Elec => &super::a10::ELEC,
            Plate::A10EngStart => &super::a10::ENG_START,
            Plate::A10Aap => &super::a10::AAP,
            Plate::A10Ahcp => &super::a10::AHCP,
            Plate::Av8bEngine => &super::av8b::ENGINE,
            Plate::Av8bElec => &super::av8b::ELEC,
            Plate::Av8bIns => &super::av8b::INS_PLATE,
            Plate::Fa18Elec => &super::hornet::ELEC,
            Plate::Fa18Apu => &super::hornet::APU_PLATE,
            Plate::Fa18Ins => &super::hornet::INS_PLATE,
            Plate::F15eEngine => &super::strike_eagle::ENGINE,
            Plate::F15eElec => &super::strike_eagle::ELEC,
            Plate::F15eIns => &super::strike_eagle::INS_PLATE,
            Plate::F4eEngine => &super::phantom::ENGINE,
            Plate::F4eElec => &super::phantom::ELEC,
            Plate::F14Engine => &super::tomcat::ENGINE,
            Plate::Ah64Engine => &super::apache::ENGINE,
        }
    }

    /// Its size (mm).
    pub fn size(self) -> (f32, f32) {
        self.engraving().size
    }
}

/// The ink and the plate (the palette's white and black).
const INK: u8 = 15;
const BLACK: u8 = 5;

/// Copies the plate's picture into the atlas rectangle `r` (drawn the first time at that size).
pub fn draw(c: &mut Canvas, r: [i32; 4], plate: Plate) {
    static CACHE: OnceLock<Mutex<HashMap<(Plate, i32, i32), Vec<u8>>>> = OnceLock::new();
    let [x, y, w, h] = r;
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let px = cache.entry((plate, w, h)).or_insert_with(|| {
        let mut p = Canvas::new(w.max(1) as usize, h.max(1) as usize);
        engrave(&mut p, plate.engraving());
        p.px
    });
    for j in 0..h {
        for i in 0..w {
            c.set(x + i, y + j, px[(j * w + i) as usize]);
        }
    }
}

/// A plate on a canvas its size.
fn engrave(c: &mut Canvas, e: &Engraving) {
    c.fill_rect(0, 0, c.w as i32, c.h as i32, BLACK);
    let s = c.w as f32 / e.size.0;
    let pen = (LEGEND * s / 7.0).max(1.0);
    for &((x, y), text, h) in e.texts {
        let lines: Vec<&str> = text.lines().collect();
        let pitch = h * 1.3;
        let top = y - pitch * (lines.len() as f32 - 1.0) / 2.0;
        for (i, l) in lines.iter().enumerate() {
            let at = Vec2::new(x, top + pitch * i as f32) * s;
            stroke_text_at(c, at.x, at.y, l, h * s, pen, INK, Align::Centre);
        }
    }
    for &(from, to) in e.lines {
        c.stroke(Vec2::from(from) * s, Vec2::from(to) * s, pen, INK);
    }
}

/// The width of a legend `h` high (mm), for laying out plates.
#[cfg(test)]
fn width(text: &str, h: f32) -> f32 {
    text.lines().map(|l| crate::font::stroke_width(l, h)).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every legend lies on its plate.
    #[test]
    fn legends_on_their_plates() {
        for plate in [
            Plate::A10Elec,
            Plate::A10EngStart,
            Plate::A10Aap,
            Plate::A10Ahcp,
            Plate::Av8bEngine,
            Plate::Av8bElec,
            Plate::Av8bIns,
            Plate::Fa18Elec,
            Plate::Fa18Apu,
            Plate::Fa18Ins,
            Plate::F15eEngine,
            Plate::F15eElec,
            Plate::F15eIns,
            Plate::F4eEngine,
            Plate::F4eElec,
            Plate::F14Engine,
            Plate::Ah64Engine,
        ] {
            let e = plate.engraving();
            for &((x, y), text, h) in e.texts {
                let half = width(text, h) / 2.0;
                let rows = text.lines().count() as f32;
                let tall = h * (1.0 + 1.3 * (rows - 1.0)) / 2.0;
                assert!(
                    x - half >= 0.5 && x + half <= e.size.0 - 0.5,
                    "{plate:?} {text:?}: {} .. {} of {}",
                    x - half,
                    x + half,
                    e.size.0
                );
                assert!(y - tall >= 0.5 && y + tall <= e.size.1 - 0.5, "{plate:?} {text:?}");
            }
        }
    }
}
