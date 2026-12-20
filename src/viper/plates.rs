//! The F-16's panels as built: plates with their legends engraved white (`Elem::ViperPlate`,
//! drawn once and cached), and where their switches, knobs and lights stand on them
//! (`cockpit3d::layout`, millimetres from the plate's top left).
//!
//! - AVIONICS POWER, 5.75 x 3.75 inches on the right console, its top outboard, its left forward.
//! - SNSR PWR and, aft of it, the HUD control panel, both as wide, on the right console ahead of
//!   the stick, their tops forward.
//! - ELEC and, ahead of it, ENG & JET START on the left console inboard, their tops forward.

use super::start::Light;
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
    SnsrPwr,
    Hud,
    Elec,
    EngStart,
}

impl Plate {
    /// Its size (mm).
    pub fn size(self) -> (f32, f32) {
        match self {
            Plate::AvionicsPower => SIZE,
            Plate::SnsrPwr => SNSR_SIZE,
            Plate::Hud => HUD_SIZE,
            Plate::Elec => ELEC_SIZE,
            Plate::EngStart => ENG_SIZE,
        }
    }
}

/// The AVIONICS POWER plate's size (mm).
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

/// The SNSR PWR panel (5.75 x 1.5 inches): its size, its switches' bushings (LEFT and RIGHT
/// HDPT, FCR, RDR ALT).
pub const SNSR_SIZE: (f32, f32) = (146.0, 38.1);
pub const SNSR_ROW: [f32; 4] = [26.5, 56.0, 85.0, 113.5];
pub const SNSR_Y: f32 = 20.5;

/// The HUD control panel (5.75 x 3 inches): its size, its two rows of switches: the scales, the
/// flight path marker, the DED's data and the depressible reticle; the velocity, the altitude,
/// the brightness and the test.
pub const HUD_SIZE: (f32, f32) = (146.0, 76.2);
pub const HUD_TOP_ROW: [f32; 4] = [26.5, 59.0, 91.0, 121.5];
pub const HUD_TOP_Y: f32 = 20.5;
pub const HUD_LOW_ROW: [f32; 4] = [27.5, 60.0, 93.0, 123.0];
pub const HUD_LOW_Y: f32 = 58.5;

/// The ELEC panel: its size, the MAIN PWR switch's bushing, the CAUTION RESET button, the lights
/// (their squares' middles and width).
pub const ELEC_SIZE: (f32, f32) = (80.0, 103.0);
pub const MAIN_PWR: (f32, f32) = (24.0, 19.6);
pub const CAUTION_RESET: (f32, f32) = (30.4, 59.2);
pub const RESET_SIZE: f32 = 12.0;
pub const ELEC_LIGHTS: [(Light, (f32, f32)); 5] = [
    (Light::MainGen, (56.6, 19.6)),
    (Light::StbyGen, (56.6, 38.9)),
    (Light::Epu, (56.6, 58.2)),
    (Light::Flcs, (36.4, 89.6)),
    (Light::Fail, (57.6, 89.6)),
];
pub const LIGHT_SIZE: f32 = 17.0;

/// The ENG & JET START panel: its size, the JFS switch and its RUN light, the ENG CONT switch
/// and its guard's hinge, the AB RESET and MAX POWER switches.
pub const ENG_SIZE: (f32, f32) = (80.0, 211.0);
pub const JFS: (f32, f32) = (53.6, 28.5);
pub const RUN: (f32, f32) = (20.0, 28.5);
pub const RUN_SIZE: f32 = 12.0;
pub const ENG_CONT: (f32, f32) = (40.0, 73.0);
pub const GUARD: (f32, f32) = (40.0, 90.0);
pub const AB_RESET: (f32, f32) = (40.0, 134.2);
pub const MAX_POWER: (f32, f32) = (40.0, 188.4);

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
            Plate::SnsrPwr => snsr_pwr(&mut p),
            Plate::Hud => hud(&mut p),
            Plate::Elec => elec(&mut p),
            Plate::EngStart => eng_start(&mut p),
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

/// Engraves a plate in millimetres.
struct Engraver<'a> {
    c: &'a mut Canvas,
    /// Texels per millimetre, the line width (texels).
    s: f32,
    pen: f32,
}

impl<'a> Engraver<'a> {
    fn new(c: &'a mut Canvas, size: (f32, f32)) -> Self {
        c.fill_rect(0, 0, c.w as i32, c.h as i32, BLACK);
        let s = c.w as f32 / size.0;
        Self { c, s, pen: (LEGEND * s / 7.0).max(1.0) }
    }

    /// A legend `h` high centred at (x, y).
    fn text(&mut self, x: f32, y: f32, t: &str, h: f32) {
        let s = self.s;
        stroke_text_at(self.c, x * s, y * s, t, h * s, self.pen, INK, Align::Centre);
    }

    fn line(&mut self, from: (f32, f32), to: (f32, f32), ink: u8) {
        let p = |(x, y): (f32, f32)| Vec2::new(x, y) * self.s;
        self.c.stroke(p(from), p(to), self.pen, ink);
    }

    /// Letters one under the other from `top`, `pitch` apart (a space leaves its place).
    fn down(&mut self, x: f32, top: f32, pitch: f32, t: &str, h: f32) {
        for (i, ch) in t.chars().enumerate().filter(|(_, ch)| *ch != ' ') {
            self.text(x, top + i as f32 * pitch, &ch.to_string(), h);
        }
    }

    /// The small cross engraved on every panel.
    fn plus(&mut self, x: f32, y: f32) {
        self.line((x - 1.6, y), (x + 1.6, y), INK);
        self.line((x, y - 1.6), (x, y + 1.6), INK);
    }

    /// A heading with a line either side of it, from x `from` to `to`.
    fn headed(&mut self, t: &str, y: f32, from: f32, to: f32) {
        let mid = (from + to) / 2.0;
        let half = stroke_width(t, LEGEND) / 2.0 + 1.5;
        self.text(mid, y, t, LEGEND);
        self.line((from, y), (mid - half, y), INK);
        self.line((mid + half, y), (to, y), INK);
    }
}

/// The SNSR PWR plate.
fn snsr_pwr(c: &mut Canvas) {
    let mut e = Engraver::new(c, SNSR_SIZE);
    e.down(9.5, 4.2, 6.2, "SNSR", TITLE * 0.9);
    e.down(14.8, 7.3, 6.2, "PWR", TITLE * 0.9);
    for (x, name) in
        SNSR_ROW.into_iter().zip([["LEFT", "HDPT"], ["RIGHT", "HDPT"], ["", "FCR"], ["RDR", "ALT"]])
    {
        e.text(x, 3.4, name[0], LEGEND);
        e.text(x, 8.2, name[1], LEGEND);
        e.text(x, SNSR_Y + 11.3, "OFF", LEGEND);
    }
    e.text(SNSR_ROW[3] + 14.5, SNSR_Y - 1.0, "STBY", LEGEND);
    e.plus(130.0, 8.0);
}

/// The HUD control panel's plate: each switch's positions round it, forward over it, the
/// middle one right of it, aft under it.
fn hud(c: &mut Canvas) {
    let mut e = Engraver::new(c, HUD_SIZE);
    e.down(6.0, 34.0, 8.0, "HUD", TITLE * 1.1);
    let top = [("VV/VAH", "VAH"), ("ATT/FPM", "FPM"), ("DED DATA", "PFL")];
    for (x, (forward, mid)) in HUD_TOP_ROW.into_iter().zip(top) {
        // (DED DATA clear of DEPR RET beside it.)
        let left = if forward == "DED DATA" { 1.0 } else { 0.0 };
        e.text(x - left, 6.2, forward, LEGEND);
        e.text(x + 14.0, HUD_TOP_Y, mid, LEGEND);
        e.text(x, HUD_TOP_Y + 11.5, "OFF", LEGEND);
    }
    let x = HUD_TOP_ROW[3];
    e.text(x - 0.8, 4.0, "DEPR RET", LEGEND);
    e.text(x + 11.5, 9.8, "STBY", LEGEND);
    e.text(x + 12.0, HUD_TOP_Y, "PRI", LEGEND);
    e.text(x + 10.5, HUD_TOP_Y + 8.5, "OFF", LEGEND);
    let low: [([&str; 2], [&str; 2], &str); 4] = [
        (["", "CAS"], ["TAS", ""], "GND SPD"),
        (["ALT", "RADAR"], ["BARO", ""], "AUTO"),
        (["", "DAY"], ["AUTO", "BRT"], "NIGHT"),
        (["TEST", "STEP"], ["ON", ""], "OFF"),
    ];
    for (x, (forward, mid, aft)) in HUD_LOW_ROW.into_iter().zip(low) {
        e.text(x, HUD_LOW_Y - 16.6, forward[0], LEGEND);
        e.text(x, HUD_LOW_Y - 11.8, forward[1], LEGEND);
        let right = x + if aft == "OFF" { 11.5 } else { 14.0 };
        if mid[1].is_empty() {
            e.text(right, HUD_LOW_Y, mid[0], LEGEND);
        } else {
            e.text(right, HUD_LOW_Y - 2.4, mid[0], LEGEND);
            e.text(right, HUD_LOW_Y + 2.4, mid[1], LEGEND);
        }
        e.text(x, HUD_LOW_Y + 12.0, aft, LEGEND);
    }
    e.plus(76.5, 38.5);
}

/// The edge of a raised plate: a dark grey line.
const EDGE: u8 = 38;

/// The ELEC plate: the switch and the button on a raised L-shaped plate, the lights beside and
/// under it.
fn elec(c: &mut Canvas) {
    let mut e = Engraver::new(c, ELEC_SIZE);
    let (x, y) = MAIN_PWR;
    e.text(x - 1.0, 7.0, "MAIN PWR", LEGEND);
    e.text(x + 12.5, y, "BATT", LEGEND);
    e.text(x - 1.0, 30.8, "OFF", LEGEND);
    e.plus(13.5, 38.5);
    e.text(CAUTION_RESET.0, 43.6, "CAUTION", LEGEND);
    e.text(CAUTION_RESET.0, 48.6, "RESET", LEGEND);
    e.down(5.2, 41.0, 6.5, "ELEC", TITLE);
    e.headed("ACFT BATT", 75.0, 25.0, 64.0);
    // The raised plate's edge.
    let edge = [(44.6, 1.5), (44.6, 69.2), (66.6, 69.2), (66.6, 79.2), (1.5, 79.2)];
    for w in edge.windows(2) {
        e.line(w[0], w[1], EDGE);
    }
}

/// The ENG & JET START plate.
fn eng_start(c: &mut Canvas) {
    let mut e = Engraver::new(c, ENG_SIZE);
    let full = (12.0, 67.2);
    e.headed("JET FUEL", 9.1, full.0, full.1);
    e.text(RUN.0 + 1.0, 16.8, "RUN", LEGEND);
    e.text(JFS.0 - 1.0, 17.3, "START 1", LEGEND);
    e.text(JFS.0 + 13.0, JFS.1, "OFF", LEGEND);
    e.text(JFS.0 - 1.0, 39.8, "START 2", LEGEND);
    e.line((full.0, 52.3), (full.1, 52.3), INK);
    e.text(ENG_CONT.0, 57.0, "ENG CONT", LEGEND);
    e.text(ENG_CONT.0, 62.6, "PRI", LEGEND);
    e.text(ENG_CONT.0, 102.0, "SEC", LEGEND);
    e.text(AB_RESET.0, 122.8, "AB RESET", LEGEND);
    e.text(AB_RESET.0 + 14.0, AB_RESET.1, "NORM", LEGEND);
    e.text(AB_RESET.0, 145.6, "ENG DATA", LEGEND);
    e.plus(59.2, 161.6);
    e.text(MAX_POWER.0, 176.8, "MAX POWER", LEGEND);
    e.text(MAX_POWER.0, 201.7, "OFF", LEGEND);
    // The title down the left edge, the throttle's friction wheel beside it under that.
    e.down(3.6, 34.0, 6.6, "ENG & JET START", 4.4);
    e.down(3.6, 144.6, 5.6, "FRICTION", 3.0);
    e.line((1.8, 138.4), (5.4, 138.4), INK);
    e.line((6.6, 140.5), (6.6, 187.5), INK);
    for (tip, back) in [(140.0, 141.8), (188.4, 186.6)] {
        e.line((3.6, tip), (2.4, back), INK);
        e.line((3.6, tip), (4.8, back), INK);
    }
}

/// The light stands on one of the two panels (not among the warning and caution lights).
pub fn panel_light(light: Light) -> bool {
    !matches!(light, Light::HydOil | Light::ElecSys | Light::Sec)
}

/// Draws a light, its top and bottom legends lit or not: an amber push-light on the ELEC panel
/// (dark until lit), the JFS's round green one, or as the other warning and caution lights
/// (`panel::draw_lamp`).
pub fn draw_light(
    c: &mut Canvas,
    fonts: &crate::font::Fonts,
    r: [i32; 4],
    light: Light,
    on: [bool; 2],
    k: i32,
    t: i32,
) {
    let [x, y, w, h] = r;
    let legends = light.legends();
    if !panel_light(light) {
        let label = if legends[1].is_empty() {
            legends[0].to_string()
        } else {
            format!("{}\n{}", legends[0], legends[1])
        };
        let colours = match (light, on[0]) {
            (Light::HydOil, false) => (54, 55),
            (Light::HydOil, true) => (90, 42),
            (_, false) => (16, 43),
            (_, true) => (90, 39),
        };
        crate::panel::draw_lamp(c, fonts, r, &label, colours, k, t);
        return;
    }
    if light == Light::JfsRun {
        c.fill_rect(x, y, w, h, if on[0] { 47 } else { 44 });
        return;
    }
    let s = w as f32 / LIGHT_SIZE;
    c.fill_rect(x, y, w, h, BLACK);
    // As high as the widest of the panel's legends allows, all alike.
    let size = 2.7f32.min(2.7 * 0.84 * LIGHT_SIZE / stroke_width("FLCS PMG", 2.7));
    // (FAIL stands alone in the middle.)
    let rows = if light == Light::Fail { [0.5, 0.5] } else { [0.27, 0.73] };
    for ((legend, lit), at) in legends.into_iter().zip(on).zip(rows) {
        stroke_text_at(
            c,
            x as f32 + w as f32 / 2.0,
            y as f32 + h as f32 * at,
            legend,
            size * s,
            (0.15 * size * s).max(1.0),
            if lit { 18 } else { EDGE },
            Align::Centre,
        );
    }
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

    /// The SNSR PWR and HUD panels' switches clear of each other and of the plates' edges.
    #[test]
    fn switches_fit() {
        let rows = [
            (SNSR_SIZE, SNSR_ROW, SNSR_Y),
            (HUD_SIZE, HUD_TOP_ROW, HUD_TOP_Y),
            (HUD_SIZE, HUD_LOW_ROW, HUD_LOW_Y),
        ];
        for (size, row, y) in rows {
            assert!(y > 14.0 && y + 14.0 < size.1 + 0.01 && row[3] + 20.0 < size.0);
            assert!(row.windows(2).all(|w| w[1] - w[0] > 28.0));
        }
    }

    /// The plates drawn (`SM89_A6_PNG=<dir>`: and written there to look at).
    #[test]
    fn plates_draw() {
        for plate in
            [Plate::AvionicsPower, Plate::SnsrPwr, Plate::Hud, Plate::Elec, Plate::EngStart]
        {
            let size = plate.size();
            let (w, h) = ((size.0 * TEXELS as f32) as i32, (size.1 * TEXELS as f32) as i32);
            let mut c = Canvas::new(w as usize + 4, h as usize + 4);
            draw(&mut c, [2, 2, w, h], plate);
            let ink = c.px.iter().filter(|&&p| p == INK).count();
            assert!(ink * 50 > (w * h) as usize, "{plate:?}: {ink} ink texels");
            let Ok(dir) = std::env::var("SM89_A6_PNG") else { continue };
            if plate == Plate::Elec {
                let fonts = crate::font::Fonts::builtin();
                for (light, (x, y)) in ELEC_LIGHTS {
                    let at = |v: f32| ((v - LIGHT_SIZE / 2.0) * TEXELS as f32) as i32 + 2;
                    let side = LIGHT_SIZE as i32 * TEXELS;
                    let r = [at(x), at(y), side, side];
                    draw_light(&mut c, &fonts, r, light, [true, false], 1, 1);
                }
            }
            let path = std::path::Path::new(&dir).join(format!("{plate:?}.png"));
            let rgb: Vec<u8> =
                c.px.iter()
                    .flat_map(|&p| match p {
                        INK => [255; 3],
                        18 => [255, 180, 0],
                        EDGE => [70; 3],
                        _ => [0; 3],
                    })
                    .collect();
            image::save_buffer(path, &rgb, c.w as u32, c.h as u32, image::ColorType::Rgb8).unwrap();
        }
    }
}
