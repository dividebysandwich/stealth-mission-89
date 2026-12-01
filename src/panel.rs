//! Instrument panel state and faces: indicator lamps, LED digit readouts, EMV/EGR/EAR gauge,
//! attitude ball and the approach indexer. The faces are drawn into canvas slots that the
//! modelled panel (`cockpit3d`) shows on its lamp caps and instrument windows.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::cockpit::sprites::led_digit;
use crate::cockpit3d::layout::{Arrow, Dial, PanelStyle};
use crate::flight::{Aircraft, Player};
use crate::font::{Fonts, upper};
use crate::hud::{HudMode, HudState};
use crate::mfd::{CamDir, LeftMfd, MfdState, MissionClock, RightMfd};

pub struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Emv>()
            .init_resource::<Countermeasures>()
            .init_resource::<Warnings>()
            .init_resource::<crate::mpd::WcaAck>()
            .init_resource::<crate::mpd::ThreatHistory>()
            .add_systems(OnEnter(crate::settings::AppState::Flight), reset_panel)
            .add_systems(
                Update,
                (crate::mpd::acknowledge, crate::mpd::sample_threats)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// Electromagnetic visibility and threat signals for the EMV/EGR/EAR gauge, 0..1
/// (driven by the combat simulation).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Emv {
    /// Own emission level (/100).
    pub emv: f32,
    /// Ground radar signal (EGR).
    pub egr: f32,
    /// Airborne radar signal (EAR).
    pub ear: f32,
}

/// Countermeasure stores and jammer switches (mirrored from the combat simulation, which
/// handles the keys 1..5).
#[derive(Resource, Debug, Clone)]
pub struct Countermeasures {
    pub chaff: u32,
    pub flares: u32,
    pub decoys: u32,
    pub ecm: bool,
    pub ir_jammer: bool,
    /// Seconds the "released" lights stay lit (chaff, flare, decoy).
    pub active: [f32; 3],
}

impl Default for Countermeasures {
    fn default() -> Self {
        Self { chaff: 18, flares: 12, decoys: 3, ecm: false, ir_jammer: false, active: [0.0; 3] }
    }
}

/// Warning and damage lights (set by the combat simulation).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Warnings {
    /// RAD / IR: radar or IR missile in flight; TRAK: tracked by radar; LOCK: weapon lock.
    pub radar_missile: bool,
    pub ir_missile: bool,
    pub tracked: bool,
    pub lock: bool,
    /// Tracked by radar, steady (the TRAK lamp flashes).
    pub radar_track: bool,
    /// MW (missile warning) and damage lights ENG, FC, JAM, FIRE, FUEL, BD, AV.
    pub missile_warning: bool,
    pub engine: bool,
    pub fire_control: bool,
    pub jammer: bool,
    pub fire: bool,
    pub fuel: bool,
    pub bay_doors: bool,
    pub avionics: bool,
    /// EMV warning light (on for 2 s after a detection).
    pub emv_warning: bool,
}

impl Warnings {
    /// A missile warning or damage: what the master caution is for.
    pub fn caution(&self) -> bool {
        self.missile_warning
            || self.engine
            || self.fire_control
            || self.jammer
            || self.fire
            || self.fuel
            || self.bay_doors
            || self.avionics
    }
}

fn reset_panel(
    mut cm: ResMut<Countermeasures>,
    mut emv: ResMut<Emv>,
    mut w: ResMut<Warnings>,
    mut threats: ResMut<crate::mpd::ThreatHistory>,
) {
    *cm = Countermeasures::default();
    *emv = Emv::default();
    *w = Warnings::default();
    *threats = default();
}

/// The approach indexer's canvas (a 5:14 strip: chevron, circle, chevron).
pub const INDEXER_CANVAS: (usize, usize) = (40, 112);

/// Panel lamps (the classic panel's lights). The index is the classic light number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LampId {
    Nav,
    Air,
    Gnd,
    Lock,
    Stall,
    Mw,
    Eng,
    Fc,
    Jam,
    Fire,
    Fuel,
    Bd,
    Av,
    Blank,
    ChaffAct,
    FlareAct,
    DecoyAct,
    Ecm,
    Irj,
    Rad,
    Ir,
    Trak,
    Map,
    Tac,
    EmvWarn,
    Flir,
    Wpn,
    CamDir,
    Way,
    Ord,
    Tc,
    Bay,
    Auto,
    Flaps,
    Gear,
    Brake,
    LowFuel,
    /// Helicopters: auto-hover (beside AUTO; not on the classic panel).
    Hover,
    /// The RWR's priority mode (the five most dangerous radars only) and target separate
    /// (overlapping symbols moved apart): caps beside the RWR scope, lit while on (not on the
    /// classic panel).
    RwrPri,
    RwrSep,
    /// The helmet-mounted display's mode (`hmd::HmdMode`): a cap lit while it is not off (not
    /// on the classic panel).
    Hmd,
}

pub const LAMP_COUNT: usize = 41;

/// Lamp colours, (text and border, fill) unlit and lit, as they recolour the panel art.
#[derive(Debug, Clone, Copy)]
pub struct LampStyle {
    pub off: (u8, u8),
    pub on: (u8, u8),
}

pub const GREEN: LampStyle = LampStyle { off: (45, 44), on: (47, 46) };
/// Legend and border of a lit warning lamp: orange (palette colour 90) on the red fill.
const LIT: u8 = 90;
const EMV: LampStyle = LampStyle { off: (38, 55), on: (LIT, 42) };
const RED: LampStyle = LampStyle { off: (42, 55), on: (LIT, 42) };
const DARK_RED: LampStyle = LampStyle { off: (39, 43), on: (LIT, 42) };
const AMBER: LampStyle = LampStyle { off: (39, 43), on: (LIT, 39) };
/// Button caps of the modern panel: green text on dark green unlit, dark text on bright green
/// lit (like the lit MFD bezel buttons).
pub const BUTTON: LampStyle = LampStyle { off: (47, 44), on: (38, 47) };

/// Label and colours of every lamp, indexed by `LampId`.
pub const LAMPS: [(LampId, &str, LampStyle); LAMP_COUNT] = {
    use LampId::*;
    [
        (Nav, "NAV", GREEN),
        (Air, "AIR", GREEN),
        (Gnd, "GND", GREEN),
        (Lock, "LOCK", RED),
        (Stall, "STALL", DARK_RED),
        (Mw, "MW", AMBER),
        (Eng, "ENG", RED),
        (Fc, "FC", RED),
        (Jam, "JAM", RED),
        (Fire, "FIRE", RED),
        (Fuel, "FUEL", RED),
        (Bd, "BD", RED),
        (Av, "AV", RED),
        (Blank, "", RED),
        (ChaffAct, "", RED),
        (FlareAct, "", RED),
        (DecoyAct, "", RED),
        (Ecm, "ECM", GREEN),
        (Irj, "IRJ", GREEN),
        (Rad, "RAD", RED),
        (Ir, "IR", RED),
        (Trak, "TRAK", RED),
        (Map, "MAP", GREEN),
        (Tac, "TAC", GREEN),
        (EmvWarn, "", EMV),
        (Flir, "FLIR", RED),
        (Wpn, "WPN", GREEN),
        (CamDir, "", GREEN),
        (Way, "WAY", GREEN),
        (Ord, "ORD", GREEN),
        (Tc, "TC", GREEN),
        (Bay, "BAY", DARK_RED),
        (Auto, "AUTO", RED),
        (Flaps, "FLAPS", AMBER),
        (Gear, "GEAR", RED),
        (Brake, "BRAKE", RED),
        (LowFuel, "", RED),
        (Hover, "HOVER", RED),
        (RwrPri, "MODE", BUTTON),
        (RwrSep, "T", BUTTON),
        (Hmd, "HMD", BUTTON),
    ]
};

/// LED digit readouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedId {
    Chaff,
    Flares,
    Decoys,
    /// Fuel / 10.
    Fuel,
    /// Thrust %.
    Thrust,
}

/// Draws a lamp face into the rectangle (x, y, w, h) of a canvas at `k` canvas pixels per
/// panel pixel: fill, a one-pixel border and the centred label in the text colour at up to
/// `text` canvas pixels per font pixel.
pub fn draw_lamp(
    c: &mut Canvas,
    fonts: &Fonts,
    r: [i32; 4],
    label: &str,
    colours: (u8, u8),
    k: i32,
    text: i32,
) {
    let (fg, bg) = colours;
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, bg);
    c.fill_rect(x, y, w, k, fg);
    c.fill_rect(x, y + h - k, w, k, fg);
    c.fill_rect(x, y, k, h, fg);
    c.fill_rect(x + w - k, y, k, h, fg);
    text_in(c, fonts, [x + k, y + k, w - 2 * k, h - 2 * k], label, fg, text);
}

/// The RWR's caps, after the F-16's threat warning prime panel: a dark key with its legend in
/// light grey and its status under it in green (MODE: OPEN or PRI; T, target separate: SEP
/// while on). True while the status shows (it glows).
pub fn draw_rwr_cap(
    c: &mut Canvas,
    fonts: &Fonts,
    r: [i32; 4],
    id: LampId,
    on: bool,
    k: i32,
    text: i32,
) -> bool {
    let (legend, status) = match id {
        LampId::RwrPri => ("MODE", Some(if on { "PRI" } else { "OPEN" })),
        _ => ("T", on.then_some("SEP")),
    };
    draw_lamp(c, fonts, r, "", (35, 38), k, text);
    let [x, y, w, h] = [r[0] + k, r[1] + k, r[2] - 2 * k, r[3] - 2 * k];
    match status {
        Some(s) => {
            text_in(c, fonts, [x, y, w, h / 2], legend, 7, text);
            text_in(c, fonts, [x, y + h / 2, w, h - h / 2], s, 47, text);
            true
        }
        None => {
            text_in(c, fonts, [x, y, w, h], legend, 7, text);
            false
        }
    }
}

/// Draws a label face: fill and centred text (lines separated by '\n').
pub fn draw_label(c: &mut Canvas, fonts: &Fonts, r: [i32; 4], label: &str, fg: u8, bg: u8, k: i32) {
    c.fill_rect(r[0], r[1], r[2], r[3], bg);
    text_in(c, fonts, r, label, fg, k);
}

/// An arrow glyph centred in the rectangle: a triangle pointing up, down, left or right, or the
/// return arrow (a head pointing left on a shaft with a hook up at its tail).
pub fn draw_arrow(c: &mut Canvas, r: [i32; 4], arrow: Arrow, fg: u8, bg: u8) {
    c.fill_rect(r[0], r[1], r[2], r[3], bg);
    let centre = Vec2::new(r[0] as f32 + r[2] as f32 / 2.0, r[1] as f32 + r[3] as f32 / 2.0);
    let half = r[2].min(r[3]) as f32 * 0.32;
    let p = |x: f32, y: f32| centre + Vec2::new(x, y) * half;
    match arrow {
        Arrow::Up => c.triangle([p(0.0, -1.0), p(-1.0, 0.8), p(1.0, 0.8)], fg),
        Arrow::Down => c.triangle([p(0.0, 1.0), p(-1.0, -0.8), p(1.0, -0.8)], fg),
        Arrow::Left => c.triangle([p(-1.0, 0.0), p(0.8, -1.0), p(0.8, 1.0)], fg),
        Arrow::Right => c.triangle([p(1.0, 0.0), p(-0.8, -1.0), p(-0.8, 1.0)], fg),
        Arrow::Return => {
            c.triangle([p(-1.0, 0.1), p(-0.2, -0.5), p(-0.2, 0.7)], fg);
            let w = half * 0.35;
            c.stroke(p(-0.3, 0.1), p(0.8, 0.1), w, fg);
            c.stroke(p(0.8, 0.1), p(0.8, -0.7), w, fg);
        }
    }
}

/// Centred text at up to `k` times the font size, smaller if it does not fit with a margin.
fn text_in(c: &mut Canvas, fonts: &Fonts, r: [i32; 4], label: &str, fg: u8, k: i32) {
    let lines: Vec<Vec<u8>> = label.split('\n').filter(|l| !l.is_empty()).map(upper).collect();
    if lines.is_empty() {
        return;
    }
    let n = lines.len() as i32;
    let widest = lines.iter().map(|l| fonts.width(l) - 1).max().unwrap_or(0).max(1);
    let line_h = fonts.height() + 1;
    // At least one (scaled) pixel of space around the text.
    let mut s = k;
    while s > 1 && (widest * s > r[2] - 2 * s || (n * line_h - 1) * s > r[3] - 2 * s) {
        s -= 1;
    }
    let total = (n * line_h - 1) * s;
    let mut y = r[1] + (r[3] - total + 1) / 2;
    for l in &lines {
        let w = (fonts.width(l) - 1) * s;
        fonts.text_scaled(c, r[0] + (r[2] - w + 1) / 2, y, l, fg, s);
        y += line_h * s;
    }
}

/// LED readout (atlas digits `sprites::LED_DIGIT`, 4x7, 5 px advance; non-digits show "0"),
/// centred in the rectangle at up to `k` canvas pixels per panel pixel (smaller if it does not
/// fit), over unlit "8" segments.
pub fn draw_led(c: &mut Canvas, sprites: &Canvas, r: [i32; 4], s: &str, k: i32) {
    c.fill_rect(r[0], r[1], r[2], r[3], 38);
    let n = s.len() as i32;
    let k = (1..=k).rev().find(|&k| (5 * n - 1) * k <= r[2] && 7 * k <= r[3]).unwrap_or(1);
    let x0 = r[0] + (r[2] - (5 * n - 1) * k) / 2;
    let y0 = r[1] + (r[3] - 7 * k) / 2;
    for (i, ch) in s.bytes().enumerate() {
        let d = if ch.is_ascii_digit() { (ch - b'0') as i32 } else { 0 };
        let x = x0 + 5 * k * i as i32;
        for (sp, colour) in [(led_digit(8), Some(44)), (led_digit(d), None)] {
            c.blit_scaled(sprites, sp.x, sp.y, sp.w, sp.h, x, y0, k, Some(0), colour);
        }
    }
}

/// EMV / EGR / EAR gauge (51x11 at (86, 187) on the classic panel) scaled into the
/// rectangle: EMV blue from the left and red from the right, EGR (upper) and EAR (lower) bars.
pub fn draw_gauge(c: &mut Canvas, r: [i32; 4], emv: i32, egr: i32, ear: i32) {
    let (sx, sy) = (r[2] as f32 / 51.0, r[3] as f32 / 11.0);
    // Value > 0 grows from the left edge, < 0 from the right edge, length |value|/2 (value 0
    // still fills the rightmost column).
    let mut bar = |value: i32, colour: u8, y0: i32, y1: i32| {
        let (a, b) = if value > 0 { (0, value / 2 + 1) } else { (50 + value / 2, 51) };
        let (px0, px1) =
            (r[0] + (a as f32 * sx).round() as i32, r[0] + (b as f32 * sx).round() as i32);
        let (py0, py1) =
            (r[1] + (y0 as f32 * sy).round() as i32, r[1] + ((y1 + 1) as f32 * sy).round() as i32);
        c.fill_rect(px0, py0, px1 - px0, py1 - py0, colour);
    };
    bar(100 - emv, 1, 0, 10);
    bar(-emv, 42, 0, 10);
    if egr > 0 {
        let colour = if emv + egr > 100 {
            17
        } else if emv + egr > 50 {
            41
        } else {
            42
        };
        bar(egr, colour, 1, 4);
    }
    if ear > 0 {
        bar(ear, if emv + ear > 100 { 15 } else { 11 }, 6, 9);
    }
}

/// LED bar graph modules per strip of the modern panel's EMV gauge, and segments per module.
const LED_MODULES: i32 = 4;
const LED_SEGMENTS: i32 = 10;

/// The modern panel's EMV gauge: two strips of LED bar graph modules, EGR (upper) and EAR
/// (lower). The radar signal lights segments from the left in yellow, EMV from the right in
/// green, and segments lit by both are red. Each segment is either lit or dark; lit ones are
/// also drawn into `glow`.
pub fn draw_led_bars(c: &mut Canvas, glow: &mut Canvas, r: [i32; 4], emv: i32, egr: i32, ear: i32) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 38);
    let n = LED_MODULES * LED_SEGMENTS;
    // Lit segment counts on the 0..99 scale (any signal lights one; EMV 0 still lights the
    // rightmost segment, as the classic gauge fills its rightmost column).
    let count = |v: i32| if v > 0 { ((v * n + 50) / 99).clamp(1, n) } else { 0 };
    let right = count(emv).max(1);
    let gap = (h / 12).max(1);
    let strip_h = (h - 3 * gap) / 2;
    let module_w = (w - (LED_MODULES + 1) * gap) as f32 / LED_MODULES as f32;
    let pitch = module_w / LED_SEGMENTS as f32;
    let margin = (strip_h / 6).max(1);
    for (row, signal) in [egr, ear].into_iter().enumerate() {
        let left = count(signal);
        let sy = y + gap + row as i32 * (strip_h + gap);
        for m in 0..LED_MODULES {
            let mx = x as f32 + (gap + m * gap) as f32 + m as f32 * module_w;
            c.fill_rect(
                mx.round() as i32,
                sy,
                (mx + module_w).round() as i32 - mx.round() as i32,
                strip_h,
                0,
            );
            for s in 0..LED_SEGMENTS {
                let i = m * LED_SEGMENTS + s;
                let colour = match (i < left, i >= n - right) {
                    (true, true) => Some(13),
                    (true, false) => Some(17),
                    (false, true) => Some(10),
                    (false, false) => None,
                };
                let x0 = (mx + s as f32 * pitch + pitch * 0.15).round() as i32;
                let x1 = (mx + (s + 1) as f32 * pitch - pitch * 0.15).round() as i32;
                let (y0, sh) = (sy + margin, strip_h - 2 * margin);
                c.fill_rect(x0, y0, x1 - x0, sh, colour.unwrap_or(35));
                if let Some(colour) = colour {
                    glow.fill_rect(x0, y0, x1 - x0, sh, colour);
                }
            }
        }
    }
}

/// Attitude ball (sky 9, ground 1) as a disc filling the canvas, index 0 outside;
/// a fixed aircraft symbol (15) in the middle.
pub fn adi(c: &mut Canvas, pitch: f32, roll: f32) {
    let (s, co) = roll.sin_cos();
    let n = c.w.min(c.h) as f32;
    // Ball units: the classic 32 px wide window is 16 units.
    let unit = n / 16.0;
    // Nose up drops the horizon below the centre (canvas y grows downwards).
    let off = -16.0 * pitch.clamp(-1.5, 1.5).tan();
    let r2 = (n / 2.0) * (n / 2.0);
    for py in 0..c.h {
        for px in 0..c.w {
            let (dx, dy) = (px as f32 + 0.5 - c.w as f32 / 2.0, py as f32 + 0.5 - c.h as f32 / 2.0);
            if dx * dx + dy * dy > r2 {
                c.set(px as i32, py as i32, 0);
                continue;
            }
            let (x, y) = (dx / unit, dy / unit);
            // Ground side of the horizon (rotated with the bank, shifted by pitch).
            let ground = x * s + y * co > -off;
            c.set(px as i32, py as i32, if ground { 1 } else { 9 });
        }
    }
    // Aircraft symbol: wings and a centre chevron (the classic bezel's "W").
    let (cx, cy, u) = (c.w as i32 / 2, c.h as i32 / 2, (n / 16.0).max(1.0) as i32);
    c.fill_rect(cx - 6 * u, cy - u / 2, 4 * u, u.max(1), 15);
    c.fill_rect(cx + 2 * u, cy - u / 2, 4 * u, u.max(1), 15);
    for i in 0..2 * u {
        c.fill_rect(cx - 2 * u + i, cy + i / 2, u.max(1), u.max(1), 15);
        c.fill_rect(cx + 2 * u - i - u, cy + i / 2, u.max(1), u.max(1), 15);
    }
}

/// Pitch ladder degrees per ball radius of `adi_ball`.
const BALL_DEG: f32 = 40.0;

/// Attitude ball after the F-16's ADI (the modern cockpits) on a square canvas, index 0 outside: sky blue (9) over
/// brown ground (6) split by a white horizon, a pitch ladder every 5 degrees (black on the sky,
/// white on the ground, numbered every 10), a black case ring with the bank scale and the bank
/// pointer turning with the ball, and a small fixed yellow aircraft symbol.
pub fn adi_ball(c: &mut Canvas, pitch: f32, roll: f32) {
    use crate::font::{Align, stroke_text_at};
    let (s, co) = roll.sin_cos();
    let n = c.w.min(c.h) as f32;
    let centre = Vec2::new(c.w as f32 / 2.0, c.h as f32 / 2.0);
    let r = n / 2.0;
    let ring = r * 0.84;
    let k = ring / BALL_DEG;
    // The ball's axes on the canvas: along the horizon and towards the ground.
    let along = Vec2::new(co, -s);
    let down = Vec2::new(s, co);
    // Same sense as the classic ball (`adi`): the horizon sits at -h along `down`, so nose up
    // moves it towards the ground side.
    let h = -pitch.clamp(-1.5, 1.5).to_degrees() * k;
    // Row by row: clear outside the ball, the rim, then sky and ground inside the ring.
    let pw = c.pw();
    for (py, row) in c.px.chunks_exact_mut(pw).enumerate() {
        let dy = py as f32 + 0.5 - centre.y;
        // The texels whose centres are within q of the ball's centre on this row.
        let span = |q: f32| {
            let h = q * q - dy * dy;
            let h = if h >= 0.0 { h.sqrt() } else { -1.0 };
            let a = (centre.x - h - 0.5).ceil().max(0.0) as usize;
            let b = ((centre.x + h - 0.5).floor() + 1.0).clamp(0.0, pw as f32) as usize;
            a..b.max(a)
        };
        row.fill(0);
        row[span(r)].fill(5);
        let inside = span(ring);
        let start = inside.start;
        for (x, t) in row[inside].iter_mut().enumerate() {
            let dx = (start + x) as f32 + 0.5 - centre.x;
            *t = if dx * down.x + dy * down.y > -h { 6 } else { 9 };
        }
    }
    let w = (n / 110.0).max(1.0);
    // Horizon and ladder, clipped to the ball's square inside the ring (the ring covers the rest).
    let inner = ring * 0.98;
    let mid = |deg: f32| centre + down * (-h - deg * k);
    let clip = |p: Vec2, q: Vec2| {
        // The chord of the ball's circle through p..q, or nothing outside it.
        let dir = (q - p).normalize();
        let f = p - centre;
        let b = f.dot(dir);
        let disc = b * b - (f.length_squared() - inner * inner);
        if disc <= 0.0 {
            return None;
        }
        let (t0, t1) = (-b - disc.sqrt(), -b + disc.sqrt());
        let len = (q - p).length();
        let (a, z) = (t0.max(0.0), t1.min(len));
        (a < z).then(|| (p + dir * a, p + dir * z))
    };
    if let Some((a, b)) = clip(mid(0.0) - along * ring, mid(0.0) + along * ring) {
        c.stroke(a, b, w * 1.6, 15);
    }
    let mut deg = -85.0;
    while deg <= 85.0 {
        let p = mid(deg);
        if deg != 0.0 && (p - centre).length() < inner {
            let half = if (deg as i32) % 10 == 0 { ring * 0.28 } else { ring * 0.12 };
            let colour = if deg > 0.0 { 5 } else { 15 };
            if let Some((a, b)) = clip(p - along * half, p + along * half) {
                c.stroke(a, b, w, colour);
            }
            if (deg as i32) % 10 == 0 && (p - centre).length() < inner * 0.8 {
                let label = format!("{}", (deg as i32).abs());
                for side in [-1.0, 1.0] {
                    let q = p + along * side * (half + ring * 0.16);
                    if (q - centre).length() < inner * 0.9 {
                        stroke_text_at(c, q.x, q.y, &label, ring * 0.1, w, colour, Align::Centre);
                    }
                }
            }
        }
        deg += 5.0;
    }
    // Bank scale on the case: 10, 20, 30, 60 and 90 degrees either side, a triangle at 0 and 45.
    let at = |a: f32, rad: f32| centre + Vec2::new(a.sin(), -a.cos()) * rad;
    for a in [10.0f32, 20.0, 30.0, 60.0, 90.0] {
        for sign in [-1.0, 1.0] {
            let a = (sign * a).to_radians();
            let long = if a.abs() > 0.5 { 0.14 } else { 0.09 };
            c.stroke(at(a, ring * 1.02), at(a, ring * (1.0 + long)), w * 1.2, 15);
        }
    }
    for a in [-45.0f32, 0.0, 45.0] {
        let a = a.to_radians();
        let tip = at(a, ring * 1.02);
        let side = Vec2::new(a.cos(), a.sin()) * r * 0.05;
        c.triangle([tip, at(a, ring * 1.13) - side, at(a, ring * 1.13) + side], 15);
    }
    // Bank pointer on the ball's rim, towards its sky.
    let (tip, base) = (centre - down * ring * 0.99, centre - down * ring * 0.87);
    c.triangle([tip, base - along * r * 0.055, base + along * r * 0.055], 15);
    // Aircraft symbol: two short wings with drooping tips and a centre dot (yellow).
    let wing = ring * 0.34;
    let gap = ring * 0.12;
    for sx in [-1.0, 1.0] {
        let a = centre + Vec2::new(sx * gap, 0.0);
        let b = centre + Vec2::new(sx * (gap + wing), 0.0);
        c.stroke(a, b, w * 2.2, 17);
        c.stroke(a, a + Vec2::new(0.0, ring * 0.08), w * 2.2, 17);
    }
    c.stroke(centre - Vec2::X * w * 0.5, centre + Vec2::X * w * 0.5, w * 3.0, 17);
}

/// Pitch ladder degrees per half height of `adi_square`.
const SQUARE_DEG: f32 = 30.0;

/// Square attitude display after the F-22A's standby flight display (a screen, filling the
/// canvas): sky blue (9) over brown ground (6) split by a white horizon, a pitch ladder every 5
/// degrees (numbered every 10) in a window round the middle, the bank scale fixed along the top
/// with a pointer turning with the horizon, and the fixed yellow aircraft symbol.
pub fn adi_square(c: &mut Canvas, pitch: f32, roll: f32) {
    use crate::font::{Align, stroke_text_at};
    let (s, co) = roll.sin_cos();
    let n = c.w.min(c.h) as f32;
    let centre = Vec2::new(c.w as f32 / 2.0, c.h as f32 / 2.0);
    let half = n / 2.0;
    let k = half / SQUARE_DEG;
    let along = Vec2::new(co, -s);
    let down = Vec2::new(s, co);
    let h = -pitch.clamp(-1.5, 1.5).to_degrees() * k;
    let pw = c.pw();
    for (py, row) in c.px.chunks_exact_mut(pw).enumerate() {
        let dy = py as f32 + 0.5 - centre.y;
        for (px, t) in row.iter_mut().enumerate() {
            let dx = px as f32 + 0.5 - centre.x;
            *t = if dx * down.x + dy * down.y > -h { 6 } else { 9 };
        }
    }
    let w = (n / 110.0).max(1.0);
    // Lines clipped to a box round the centre (half sizes), or nothing outside it.
    let clip = |p: Vec2, q: Vec2, bx: f32, by: f32| {
        let (mut a, mut z) = (0.0f32, 1.0f32);
        let d = q - p;
        for (dp, lo, hi) in [
            (d.x, -bx - (p.x - centre.x), bx - (p.x - centre.x)),
            (d.y, -by - (p.y - centre.y), by - (p.y - centre.y)),
        ] {
            if dp.abs() < 1e-6 {
                if lo > 0.0 || hi < 0.0 {
                    return None;
                }
                continue;
            }
            let (t0, t1) = if dp > 0.0 { (lo / dp, hi / dp) } else { (hi / dp, lo / dp) };
            a = a.max(t0);
            z = z.min(t1);
        }
        (a < z).then(|| (p + d * a, p + d * z))
    };
    let mid = |deg: f32| centre + down * (-h - deg * k);
    if let Some((a, b)) = clip(mid(0.0) - along * n * 1.5, mid(0.0) + along * n * 1.5, half, half) {
        c.stroke(a, b, w * 1.6, 15);
    }
    // The ladder in a window under the bank scale.
    let (bx, by) = (half * 0.7, half * 0.62);
    let mut deg = -85.0;
    while deg <= 85.0 {
        let p = mid(deg);
        let rung = if (deg as i32) % 10 == 0 { half * 0.24 } else { half * 0.1 };
        if deg != 0.0 {
            if let Some((a, b)) = clip(p - along * rung, p + along * rung, bx, by) {
                c.stroke(a, b, w, 15);
            }
            if (deg as i32) % 10 == 0 {
                let label = format!("{}", (deg as i32).abs());
                for side in [-1.0, 1.0] {
                    let q = p + along * side * (rung + half * 0.13);
                    if (q.x - centre.x).abs() < bx && (q.y - centre.y).abs() < by {
                        stroke_text_at(c, q.x, q.y, &label, half * 0.09, w, 15, Align::Centre);
                    }
                }
            }
        }
        deg += 5.0;
    }
    // Bank scale along the top: 10, 20, 30 and 45 degrees either side, a triangle at 0; the
    // pointer under it turns with the horizon.
    let arc = half * 0.9;
    let at = |a: f32, rad: f32| centre + Vec2::new(a.sin(), -a.cos()) * rad;
    for a in [10.0f32, 20.0, 30.0, 45.0] {
        for sign in [-1.0, 1.0] {
            let a = (sign * a).to_radians();
            let long = if a.abs() > 0.4 { 0.09 } else { 0.06 };
            c.stroke(at(a, arc), at(a, arc + half * long), w * 1.2, 15);
        }
    }
    c.triangle(
        [
            at(0.0, arc),
            at(0.0, arc + half * 0.09) - Vec2::X * half * 0.05,
            at(0.0, arc + half * 0.09) + Vec2::X * half * 0.05,
        ],
        15,
    );
    let (tip, base) = (centre - down * arc * 0.99, centre - down * arc * 0.9);
    c.triangle([tip, base - along * half * 0.05, base + along * half * 0.05], 15);
    // Aircraft symbol: two wings with drooping tips and a centre dot (yellow), black edged.
    let (wing, gap) = (half * 0.3, half * 0.1);
    for (width, colour) in [(w * 3.6, 5), (w * 2.2, 17)] {
        for sx in [-1.0, 1.0] {
            let a = centre + Vec2::new(sx * gap, 0.0);
            let b = centre + Vec2::new(sx * (gap + wing), 0.0);
            c.stroke(a, b, width, colour);
            c.stroke(a, a + Vec2::new(0.0, half * 0.07), width, colour);
        }
        c.stroke(centre - Vec2::X * w * 0.5, centre + Vec2::X * w * 0.5, width * 1.3, colour);
    }
}

/// HSI on a square canvas: the compass card turning with the heading (radians), a lubber line
/// and aircraft symbol, the bearing pointer to the waypoint (radians, true) and its distance
/// (km) and number.
pub fn hsi(
    c: &mut Canvas,
    heading: f32,
    bearing: Option<f32>,
    dist_km: Option<f32>,
    waypoint: usize,
) {
    use crate::font::{Align, stroke_text_at};
    c.px.fill(0);
    let n = c.w.min(c.h) as f32;
    let centre = Vec2::new(c.w as f32 / 2.0, c.h as f32 / 2.0);
    let r = n / 2.0 - 1.0;
    for y in 0..c.h {
        for x in 0..c.w {
            if (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - centre).length() <= r {
                c.set(x as i32, y as i32, 5);
            }
        }
    }
    let w = (n / 150.0).max(1.0);
    // Direction on the card: up = the nose.
    let dir = |a: f32| Vec2::new((a - heading).sin(), -(a - heading).cos());
    let card = r * 0.78;
    for k in 0..72 {
        let a = (k as f32 * 5.0).to_radians();
        let len = if k % 6 == 0 {
            0.12
        } else if k % 2 == 0 {
            0.08
        } else {
            0.05
        };
        c.stroke(centre + dir(a) * card, centre + dir(a) * card * (1.0 - len), w, 15);
        if k % 6 == 0 {
            let deg = k * 5;
            let label = match deg {
                0 => "N".to_string(),
                90 => "E".to_string(),
                180 => "S".to_string(),
                270 => "W".to_string(),
                d => (d / 10).to_string(),
            };
            let p = centre + dir(a) * card * 0.76;
            stroke_text_at(c, p.x, p.y, &label, r * 0.11, w, 15, Align::Centre);
        }
    }
    // Lubber line.
    c.stroke(centre - Vec2::Y * (r * 0.98), centre - Vec2::Y * (card * 1.02), w * 1.5, 15);
    // Bearing pointer to the waypoint (cyan): head at the card, tail opposite.
    if let Some(b) = bearing {
        let d = dir(b);
        let head = centre + d * card * 0.98;
        let tail = centre - d * card * 0.98;
        c.stroke(tail, head, w * 1.5, 11);
        let side = Vec2::new(-d.y, d.x) * r * 0.07;
        c.polyline(&[head - d * r * 0.14 + side, head, head - d * r * 0.14 - side], w * 1.5, 11);
    }
    // Aircraft symbol.
    let s = r * 0.12;
    c.stroke(centre - Vec2::X * s, centre + Vec2::X * s, w * 1.5, 41);
    c.stroke(centre - Vec2::Y * s * 0.8, centre + Vec2::Y * s * 1.2, w * 1.5, 41);
    c.stroke(centre + Vec2::new(-s * 0.45, s), centre + Vec2::new(s * 0.45, s), w * 1.5, 41);
    // Distance (top left) and waypoint (top right).
    let th = r * 0.12;
    if let Some(km) = dist_km {
        let text = if km < 100.0 { format!("{km:.1}") } else { format!("{km:.0}") };
        stroke_text_at(
            c,
            centre.x - r * 0.62,
            centre.y - r * 0.62,
            &text,
            th,
            w,
            15,
            Align::Centre,
        );
    }
    stroke_text_at(
        c,
        centre.x + r * 0.62,
        centre.y - r * 0.62,
        &format!("WP{waypoint}"),
        th,
        w,
        15,
        Align::Centre,
    );
}

#[derive(SystemParam)]
pub struct PanelParams<'w, 's> {
    pub aircraft: Query<'w, 's, &'static Aircraft, With<Player>>,
    pub hud: Res<'w, HudState>,
    pub mfd: Res<'w, MfdState>,
    pub emv: Res<'w, Emv>,
    pub cm: Res<'w, Countermeasures>,
    pub warnings: Res<'w, Warnings>,
    pub time: Res<'w, Time>,
    pub positions: Query<'w, 's, &'static crate::world::WorldPos, With<Player>>,
    pub waypoints: Res<'w, crate::hud::Waypoints>,
    pub emitters: Res<'w, crate::rwr::Emitters>,
    pub rwr_mode: Res<'w, crate::rwr::RwrMode>,
    pub radar: Res<'w, crate::flight::terrain_follow::TerrainRadar>,
    pub clock: Res<'w, MissionClock>,
    pub mission: Option<Res<'w, crate::mission::ActiveMission>>,
    /// The RAH-66's warnings the master caution has acknowledged (`mpd`).
    pub wca: Res<'w, crate::mpd::WcaAck>,
    /// The RAH-66's threat page's strip chart (`mpd`).
    pub threats: Res<'w, crate::mpd::ThreatHistory>,
    pub settings: Res<'w, crate::settings::Settings>,
    /// The A-6's panel (`intruder`).
    pub intruder: Res<'w, crate::intruder::IntruderPanel>,
    pub computer: Res<'w, crate::intruder::computer::Computer>,
    pub scan: Res<'w, crate::intruder::terrain::TerrainScan>,
    pub stream: Res<'w, crate::intruder::vdi::Stream>,
    pub ground_radar: Res<'w, crate::ground_radar::GroundRadar>,
    /// The F-14's panel (`tomcat`) and what lights its lights.
    pub tomcat: Res<'w, crate::tomcat::TomcatPanel>,
    pub tomcat_status: Res<'w, crate::tomcat::TomcatStatus>,
    pub tomcat_scene: Res<'w, crate::tomcat::avionics::TomcatScene>,
    pub awg9: Res<'w, crate::awg9::Awg9>,
    pub awg9_controls: Res<'w, crate::awg9::Awg9Controls>,
    /// The F-4E's panel (`phantom`) and what lights its lights.
    pub phantom: Res<'w, crate::phantom::PhantomPanel>,
    pub phantom_status: Res<'w, crate::phantom::PhantomStatus>,
}

impl PanelParams<'_, '_> {
    /// The flown aircraft's bingo fuel (lbs), below which the low-fuel light blinks.
    pub fn bingo(&self) -> f32 {
        self.settings.aircraft.spec().flight().bingo
    }

    /// Which lamps are lit, indexed by `LampId`.
    pub fn lamp_states(&self) -> [bool; LAMP_COUNT] {
        use LampId::*;
        let blink = crate::hud::blink(&self.time);
        let a = self.aircraft.single().ok();
        let w = &self.warnings;
        let mut lit = [false; LAMP_COUNT];
        lit[match self.hud.mode {
            HudMode::Nav => Nav,
            HudMode::Air => Air,
            HudMode::Gnd => Gnd,
        } as usize] = true;
        // LOCK blinks while the oval is up and is steady in range (the simulation blinks it).
        lit[Lock as usize] = w.lock;
        if let Some(a) = a {
            lit[Stall as usize] = !a.on_ground && a.velocity < a.stall_speed && blink;
            lit[Bay as usize] = a.bay_open;
            lit[Auto as usize] = a.autopilot() && !a.auto_hover();
            lit[Hover as usize] = a.auto_hover();
            lit[Flaps as usize] = a.flaps;
            lit[Gear as usize] = a.gear_down;
            lit[Brake as usize] = a.brakes;
            lit[LowFuel as usize] = a.fuel < self.bingo() && blink;
        }
        lit[RwrPri as usize] = self.rwr_mode.priority;
        lit[RwrSep as usize] = self.rwr_mode.separate;
        lit[Hmd as usize] = self.settings.hmd_mode != crate::hmd::HmdMode::Off;
        lit[Mw as usize] = w.missile_warning;
        lit[Eng as usize] = w.engine;
        lit[Fc as usize] = w.fire_control;
        lit[Jam as usize] = w.jammer;
        lit[Fire as usize] = w.fire;
        lit[Fuel as usize] = w.fuel;
        lit[Bd as usize] = w.bay_doors;
        lit[Av as usize] = w.avionics;
        for (k, id) in [ChaffAct, FlareAct, DecoyAct].into_iter().enumerate() {
            lit[id as usize] = self.cm.active[k] > 0.0;
        }
        lit[Ecm as usize] = self.cm.ecm;
        lit[Irj as usize] = self.cm.ir_jammer;
        lit[Rad as usize] = w.radar_missile;
        lit[Ir as usize] = w.ir_missile;
        lit[Trak as usize] = w.tracked;
        lit[Map as usize] = self.mfd.left == LeftMfd::Map;
        lit[Tac as usize] = self.mfd.left == LeftMfd::Tac;
        lit[EmvWarn as usize] = w.emv_warning;
        lit[Flir as usize] = self.mfd.flir_on();
        lit[Wpn as usize] = self.mfd.right == RightMfd::Wpn;
        lit[CamDir as usize] = self.mfd.right == RightMfd::Camera;
        lit[Way as usize] = self.mfd.right == RightMfd::Way;
        lit[Ord as usize] = self.mfd.right == RightMfd::Ord;
        lit[Tc as usize] = self.mfd.right == RightMfd::Camera;
        lit
    }

    /// The modern cockpits' master caution light: an unacknowledged warning or caution.
    pub fn master_caution(&self) -> bool {
        let list =
            crate::mpd::alerts(&self.warnings, self.aircraft.single().ok(), &self.cm, self.bingo());
        crate::mpd::master_caution(&list, &self.wca.0)
    }

    /// Label of a lamp; the camera direction lamp shows the direction on the camera page.
    pub fn lamp_label(&self, id: LampId) -> &'static str {
        if id == LampId::CamDir && self.mfd.right == RightMfd::Camera {
            return match self.mfd.cam_dir {
                CamDir::Ahead => "AHEAD",
                CamDir::Right => "RIGHT",
                CamDir::Rear => "REAR",
                CamDir::Left => "LEFT",
            };
        }
        LAMPS[id as usize].1
    }

    /// LED readout text: CHAFF, FLARE, DECOY (2 digits), FUEL (fuel/10, max 999), THRUST %.
    pub fn led_text(&self, id: LedId) -> String {
        let a = self.aircraft.single().ok();
        match id {
            LedId::Chaff => format!("{:02}", self.cm.chaff.min(99)),
            LedId::Flares => format!("{:02}", self.cm.flares.min(99)),
            LedId::Decoys => format!("{:02}", self.cm.decoys.min(99)),
            LedId::Fuel => {
                format!("{:03}", a.map_or(0, |a| ((a.fuel / 10.0) as i32).clamp(0, 999)))
            }
            LedId::Thrust => {
                format!("{:03}", a.map_or(0, |a| (a.thrust.round() as i32).clamp(0, 999)))
            }
        }
    }

    /// EMV, EGR, EAR on the gauge's 0..99 scale.
    pub fn gauge_values(&self) -> (i32, i32, i32) {
        let v = |x: f32| (x.clamp(0.0, 1.0) * 99.0) as i32;
        (v(self.emv.emv), v(self.emv.egr), v(self.emv.ear))
    }

    /// The attitude indicator into its own canvas: the classic ball (the classic cockpit), the
    /// F-22A's and the C-5M's square standby flight display, the AC-130's attitude display, or
    /// the F-16's ADI (the other modern cockpits).
    pub fn draw_adi(&self, c: &mut Canvas, style: PanelStyle) {
        let (p, r) = self.aircraft.single().map_or((0.0, 0.0), |a| {
            let (_, p, r) = a.euler();
            (p, r)
        });
        match style {
            PanelStyle::Classic => adi(c, p, r),
            PanelStyle::F22 | PanelStyle::C5 | PanelStyle::C130 => adi_square(c, p, r),
            _ => adi_ball(c, p, r),
        }
    }

    /// The horizontal situation indicator: heading and the bearing and distance to the
    /// current waypoint.
    pub fn draw_hsi(&self, c: &mut Canvas) {
        let Some((heading, bearing, dist)) = self.hsi_values() else { return };
        hsi(c, heading, bearing, dist, self.waypoints.current);
    }

    /// What the HSI shows: the heading, the bearing to the current waypoint (radians, true) and
    /// its distance (km).
    pub fn hsi_values(&self) -> Option<(f32, Option<f32>, Option<f32>)> {
        let a = self.aircraft.single().ok()?;
        let heading = a.euler().0;
        let wp = self.waypoints.points.get(self.waypoints.current);
        let dist = wp.zip(self.positions.single().ok()).map(|(w, p)| {
            let (e, n, _) = crate::world::bevy_to_wu(p.0);
            ((w.east - e).hypot(w.north - n) * crate::world::WU / 1000.0) as f32
        });
        let bearing = wp.map(|_| crate::flight::bam(a.waypoint_bearing));
        Some((heading, bearing, dist))
    }

    /// The RWR scope.
    pub fn draw_rwr(&self, c: &mut Canvas) {
        crate::rwr::draw_rwr(c, &self.emitters.list, *self.rwr_mode, crate::hud::blink(&self.time));
    }

    /// Angle of attack (degrees) from the flight path in the body frame.
    fn aoa(a: &Aircraft) -> f32 {
        let body = a.orientation.inverse() * a.path_dir();
        (-body.y).atan2(-body.z).to_degrees()
    }

    /// The approach indexer: the symbols lit for the angle of attack (gear up or down, as in
    /// the F-16): the red top chevron 2 degrees or more above the approach AOA (slow), the
    /// green circle within 2 degrees of it, the amber bottom chevron 2 degrees or more below
    /// (fast); a chevron and the circle together in the outer degree.
    pub fn draw_approach(&self, c: &mut Canvas) {
        let lit = match self.aircraft.single().ok().filter(|a| !a.on_ground) {
            Some(a) => {
                let d = Self::aoa(a) - crate::hud::modern::APPROACH_AOA;
                (d >= 1.0, d.abs() < 2.0, d <= -1.0)
            }
            None => (false, false, false),
        };
        approach_indexer(c, lit);
    }

    /// Distance (km) and ETA (seconds of the day) to the current waypoint at the current speed.
    fn leg(&self, a: &Aircraft, t: f32) -> Option<(f32, f32)> {
        let wp = self.waypoints.target()?;
        let p = self.positions.single().ok()?;
        let (e, n, _) = crate::world::bevy_to_wu(p.0);
        let km = ((wp.east - e).hypot(wp.north - n) * crate::world::WU / 1000.0) as f32;
        let ms = a.knots() * 0.5144;
        Some((km, t + if ms > 1.0 { km * 1000.0 / ms * self.clock.rate } else { 0.0 }))
    }

    /// The F-16's data entry display: a CNI-style page with the radio channels (fixed), the
    /// steerpoint and the target, the clock, the leg to the steerpoint and the time on target
    /// or the fuel, 24 columns of 5 lines in amber (green on the F/A-18E's touchscreen).
    pub fn draw_ded(&self, c: &mut Canvas, fonts: &Fonts) {
        use crate::cockpit3d::layout::{DED_COLS, DED_SCALE};
        const AMBER: u8 = 18;
        // The F/A-18E's scratchpad (and the EA-18G's back seat's) is on the up-front
        // controller's green touchscreen.
        let green = matches!(self.settings.cockpit().0, PanelStyle::Fa18e | PanelStyle::Ea18gEwo);
        let ink = if green { GREEN.on.0 } else { AMBER };
        c.clear(5);
        let a = self.aircraft.single().ok();
        let t = self.clock.start_seconds
            + self.clock.elapsed.unwrap_or_else(|| a.map_or(0.0, |a| a.time));
        let (hh, mm, ss) = crate::mfd::hms(t);
        let mission = self.mission.as_ref().map(|m| &m.0);
        let target = mission.map(|m| {
            (
                crate::mission::clean_text(&m.primary.type_name).to_uppercase(),
                crate::mission::clean_text(&m.primary.place_name).to_uppercase(),
            )
        });
        let (kind, place) = target.unwrap_or_default();
        let leg = a.and_then(|a| self.leg(a, t));
        let bearing = a.filter(|_| leg.is_some()).map_or(0, |a| {
            crate::flight::bam(a.waypoint_bearing).to_degrees().rem_euclid(360.0).round() as i32
                % 360
        });
        let dist = leg.map_or("---".to_string(), |(km, _)| {
            if km < 100.0 { format!("{km:.1}KM") } else { format!("{km:.0}KM") }
        });
        let eta = leg.map_or("--:--".to_string(), |(_, eta)| {
            let (eh, em, _) = crate::mfd::hms(eta);
            format!("{eh:02}:{em:02}")
        });
        let right = match mission.filter(|m| m.time.has_deadline) {
            Some(m) => format!("TOT {}", m.time.deadline),
            None => format!("FUEL {:>5.0}", a.map_or(0.0, |a| a.fuel)),
        };
        let steer = if self.waypoints.points.is_empty() {
            "STPT -".to_string()
        } else {
            format!("STPT {}", self.waypoints.current + 1)
        };
        let cut = |s: &str, n: usize| s.chars().take(n).collect::<String>();
        let clock = format!("{hh:02}:{mm:02}:{ss:02}");
        // The F-117A's modern panel's display is wider and four lines tall.
        if self.settings.cockpit().0 == PanelStyle::Modern {
            use crate::cockpit3d::layout::DED4_COLS;
            let lines = [
                format!("{:<12}{:<12}{:>14}", "UHF 305.00", "VHF 123.45", steer),
                format!("{:<19}{:>19}", cut(&kind, 19), cut(&place, 19)),
                format!("BRG {bearing:03} {dist:>6} ETA {eta}{clock:>14}"),
                format!("{:<19}{:>19}", "M3 1234", right),
            ];
            for (i, line) in lines.iter().enumerate() {
                fonts.text_scaled(
                    c,
                    4,
                    2 + i as i32 * 8 * DED_SCALE,
                    cut(line, DED4_COLS as usize).as_bytes(),
                    ink,
                    DED_SCALE,
                );
            }
            return;
        }
        let lines = [
            format!("{:<12}{:>12}", "UHF 305.00", steer),
            format!("{:<12}{:>12}", cut(&kind, 12), cut(&place, 12)),
            format!("{:<12}{:>12}", "VHF 123.45", clock),
            format!("BRG {bearing:03} {dist:>6} ETA {eta}"),
            format!("{:<12}{:>12}", "M3 1234", right),
        ];
        for (i, line) in lines.iter().enumerate() {
            fonts.text_scaled(
                c,
                4,
                2 + i as i32 * 8 * DED_SCALE,
                cut(line, DED_COLS as usize).as_bytes(),
                ink,
                DED_SCALE,
            );
        }
    }

    /// The RAH-66's left multipurpose display: the threat picture over the warning, caution and
    /// advisory list.
    pub fn draw_lmpd(&self, c: &mut Canvas, fonts: &Fonts) {
        let a = self.aircraft.single().ok();
        let list = crate::mpd::alerts(&self.warnings, a, &self.cm, self.bingo());
        let blink = crate::hud::blink(&self.time);
        let threats = crate::mpd::Threats {
            emitters: &self.emitters.list,
            emv: &self.emv,
            history: &self.threats,
            bay_open: a.is_some_and(|a| a.bay_open),
            gear_down: a.is_some_and(|a| a.gear_down),
            pitch: a.map_or(0.0, |a| a.euler().1),
            roll: a.map_or(0.0, |a| a.euler().2),
        };
        crate::mpd::draw_left(c, fonts, &threats, &list, &self.wca.0, blink, &self.cm);
    }

    /// The RAH-66's right multipurpose display, the CH-47's centre one: the engine page (the
    /// CH-47's its own thin bar graphs, `eng_page`).
    pub fn draw_engines(&self, c: &mut Canvas, fonts: &Fonts) {
        let Ok(a) = self.aircraft.single() else {
            c.clear(5);
            return;
        };
        let kind = self.settings.aircraft;
        if kind == crate::aircraft::AircraftKind::CH47 {
            let k = kind.spec().flight();
            let mut e = crate::eng_page::Eng::of(kind, a, Some(&k));
            e.bingo = self.bingo();
            crate::eng_page::draw_ch47_centre(c, &e);
            return;
        }
        let burn = self.settings.aircraft.spec().flight().heli.map_or(0.3, |r| r.fuel_burn);
        let mut r = crate::mpd::engine_readings(a, burn, self.warnings.engine, self.warnings.fire);
        r.bingo = self.bingo();
        crate::mpd::draw_engines(c, fonts, &r);
    }

    /// What a needle instrument shows (`draw_dial`'s units).
    pub fn dial_value(&self, dial: Dial) -> f32 {
        let Ok(a) = self.aircraft.single() else { return 0.0 };
        let thrust = a.thrust.clamp(0.0, 120.0);
        match dial {
            Dial::Airspeed => a.knots(),
            Dial::Altimeter => a.altitude.max(0.0),
            Dial::Aoa => Self::aoa(a),
            // Feet per second to feet per minute (as the HUD's VVI).
            Dial::Vvi => a.climb_rate * 60.0,
            Dial::Rpm => 60.0 + thrust * 0.4,
            Dial::Ftit => 350.0 + thrust * 6.0,
            Dial::Oil => 25.0 + thrust * 0.4,
            Dial::Nozzle => {
                if thrust > 100.0 {
                    (thrust - 100.0) * 5.0
                } else {
                    100.0 - thrust
                }
            }
            Dial::Fuel => a.fuel,
            // Seconds of the day.
            Dial::Clock => self.clock.start_seconds + self.clock.elapsed.unwrap_or(a.time),
            Dial::NozzleAngle => a.nozzle.to_degrees(),
            Dial::Mach => a.knots(),
            Dial::RadarAlt => {
                (a.altitude - a.radar_ground.unwrap_or(0.0).max(a.ground_altitude)).max(0.0)
            }
            Dial::GMeter => a.gees / 16.0,
            // Degrees a second, right positive: the turn the bank flies at this speed.
            Dial::TurnSlip => {
                let (_, _, roll) = a.euler();
                let v = (a.knots() * 0.5144).max(30.0);
                (9.81 * roll.clamp(-1.4, 1.4).tan() / v).to_degrees()
            }
            Dial::Climb => a.climb_rate * 60.0,
            Dial::AoaUnits | Dial::AoaTape => aoa_units(Self::aoa(a)),
            // The ball: the rudder's skid (no sideslip in the flight models to show).
            Dial::Slip => 0.0,
            Dial::TapeRpm | Dial::TapeEgt | Dial::TapeFlow | Dial::TapeOil => {
                self.engine_tape(a, dial, 0)
            }
            Dial::EngRpm(i) => self.engines().map_or(0.0, |e| e.core[i as usize]),
            Dial::EngTbt(i) => self.engines().map_or(0.0, |e| e.temp[i as usize]),
            Dial::EngNozzle(i) => self.engines().map_or(0.0, |e| e.nozzle[i as usize]),
            Dial::EngEgt(i) => self.engines().map_or(0.0, |e| e.temp[i as usize]),
            // (The engines' readings have the total flow only: each engine burns its share.)
            Dial::EngFlow(_) => self.engines().map_or(0.0, |e| e.flow / e.engines.max(1) as f32),
            Dial::Engines => self.engines().map_or(0.0, |e| e.core[0]),
            Dial::FuelQuantity => a.fuel.max(0.0),
            // The wing's sweep (degrees: 20 fully forward, 68 fully back).
            Dial::Sweep => SWEEP_DEG.0 + (SWEEP_DEG.1 - SWEEP_DEG.0) * a.wing_sweep,
            // The antenna's elevation set (degrees).
            Dial::AntennaEl => self.mfd.av.fcr_el,
            Dial::SpeedTapes => a.knots(),
            Dial::AltTapes => a.altitude.max(0.0),
            Dial::StbyAttitude => a.euler().1.to_degrees(),
        }
    }

    /// A swing wing's sweep commanded (0..1): the schedule's for the Mach number, or the sweep
    /// handle's where it is further back.
    fn sweep_commanded(&self, a: &Aircraft) -> f32 {
        let k = self.settings.aircraft.spec().flight();
        let Some(w) = k.aero.swing_wing else { return a.wing_sweep };
        let (_, sound) = crate::flight::modern::atmosphere(a.altitude);
        let auto = w.scheduled(a.velocity / 16.0 / sound, a.flaps);
        a.sweep_command.map_or(auto, |c| c.max(auto))
    }

    /// The engines' readings (`eng_page::Eng`).
    pub fn engines(&self) -> Option<crate::eng_page::Eng> {
        let a = self.aircraft.single().ok()?;
        let kind = self.settings.aircraft;
        let k = kind.spec().flight();
        Some(crate::eng_page::Eng::of(kind, a, Some(&k)))
    }

    /// The second value of the instruments that show two (`draw_dial`'s `aux`): the Mach number
    /// in the airspeed indicator's window, the right engine's tape, the turn indicator's ball.
    pub fn dial_aux(&self, dial: Dial) -> f32 {
        let Ok(a) = self.aircraft.single() else { return 0.0 };
        match dial {
            Dial::AltTapes => a.climb_rate * 60.0,
            Dial::Mach | Dial::SpeedTapes => {
                let (_, sound) = crate::hud::speed_of_sound(a.altitude);
                a.knots() * 1.6878 / sound
            }
            Dial::TapeRpm | Dial::TapeEgt | Dial::TapeFlow | Dial::TapeOil => {
                self.engine_tape(a, dial, 1)
            }
            Dial::Engines => self.engines().map_or(0.0, |e| e.core[1]),
            Dial::FuelQuantity => self.bingo(),
            Dial::Sweep => SWEEP_DEG.0 + (SWEEP_DEG.1 - SWEEP_DEG.0) * self.sweep_commanded(a),
            // Where the antenna scans (degrees: the bars kept inside the gimbals).
            Dial::AntennaEl => self.mfd.av.fcr_scan().elevation.to_degrees(),
            Dial::StbyAttitude => a.euler().2.to_degrees(),
            _ => 0.0,
        }
    }

    /// An engine tape's value for engine `i` (`eng_page::Eng`): RPM %, EGT in degrees C, fuel
    /// flow in lb/h an engine, oil pressure in psi.
    fn engine_tape(&self, a: &Aircraft, dial: Dial, i: usize) -> f32 {
        let kind = self.settings.aircraft;
        let k = kind.spec().flight();
        let e = crate::eng_page::Eng::of(kind, a, Some(&k));
        match dial {
            Dial::TapeRpm => e.core[i],
            Dial::TapeEgt => e.temp[i],
            Dial::TapeFlow => e.flow / e.engines.max(1) as f32,
            _ => e.oil[i],
        }
    }

    /// The A-6's displays (`intruder`): the pilot's vertical and horizontal ones, the
    /// bombardier/navigator's direct view radar indicator and his sensor scope's overlay.
    pub fn draw_vdi(&self, c: &mut Canvas, fonts: &Fonts) {
        use crate::intruder::vdi;
        let flight = self.aircraft.single().map_or(vdi::Flight::default(), |a| {
            let (heading, pitch, roll) = a.euler();
            let path = a.orientation.inverse() * a.path_dir().normalize_or(Vec3::NEG_Z);
            // Where it goes against the nose, level: the drift aside and the climb.
            let level = Aircraft::from_euler(0.0, pitch, roll) * path;
            vdi::Flight {
                heading,
                pitch,
                roll,
                drift: level.x.atan2(-level.z),
                climb: level.y.clamp(-1.0, 1.0).asin(),
                height: ((a.altitude - a.ground_altitude) as f64 * crate::world::WU) as f32,
                alt: self.positions.single().map_or(0.0, |p| p.0.y as f32),
                stream: self.stream.0,
                blink: crate::hud::blink(&self.time),
            }
        });
        vdi::draw(c, fonts, &self.intruder, &flight, &self.computer, &self.scan);
        crate::intruder::dump_png(c, &vdi::colours(), "vdi");
    }

    /// What the A-6's round scopes show of the flight.
    fn scene(&self) -> crate::intruder::scope::Scene<'_> {
        let a = self.aircraft.single().ok();
        let pos = self.positions.single().map_or(bevy::math::DVec3::ZERO, |p| p.0);
        crate::intruder::scope::Scene {
            own: bevy::math::DVec2::new(pos.x, -pos.z),
            heading: a.map_or(0.0, |a| a.euler().0),
            alt: pos.y as f32,
            climb: a
                .map_or(0.0, |a| a.path_dir().normalize_or(Vec3::NEG_Z).y.clamp(-1.0, 1.0).asin()),
            computer: &self.computer,
            radar: &self.ground_radar,
            scan: &self.scan,
            keyed: self
                .intruder
                .keyed_waypoint()
                .map(|k| bevy::math::DVec2::new(k.east, k.north) * crate::world::WU),
        }
    }

    pub fn draw_phd(&self, c: &mut Canvas, fonts: &Fonts) {
        use crate::intruder::scope;
        scope::draw_phd(c, fonts, &self.intruder, &self.scene());
        crate::intruder::dump_png(c, &scope::phd_colours(), "phd");
    }

    pub fn draw_dvri(&self, c: &mut Canvas, fonts: &Fonts) {
        use crate::intruder::scope;
        scope::draw_dvri(c, fonts, &self.intruder, &self.scene());
        crate::intruder::dump_png(c, &scope::dvri_colours(), "dvri");
    }

    pub fn draw_sensor(&self, c: &mut Canvas, fonts: &Fonts) {
        crate::intruder::scope::draw_sensor(c, fonts, &self.computer);
    }
}

/// The F-117A's engine and fuel instruments' plates: see-through (index 0), the model's own
/// plate shows (their faces have the cut-out atlas material, `atlas_cut`).
fn instrument_plate(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.fill_rect(x as i32, y as i32, w as i32, h as i32, 0);
}

/// A counter: white digits in a black window centred on (x, y), `h` high.
fn counter(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, text: &str) {
    use crate::font::{Align, stroke_text_at};
    c.fill_rect((x - w / 2.0) as i32, (y - h / 2.0) as i32, w as i32, h as i32, 5);
    stroke_text_at(c, x, y, text, h * 0.62, (h / 14.0).max(1.0), 15, Align::Centre);
}

/// The F-117A's engine instruments into the rectangle r (after the real one's; clear of the
/// corners, which the model's plate's clamps cover): under ENGINE with L and R, both engines' core speed (%), exhaust gas temperature (deg C), fuel flow (lb
/// an hour) and fan speed (%) in counters, the oil pressure (psi) under them.
pub fn draw_engine_counters(c: &mut Canvas, r: [i32; 4], e: &crate::eng_page::Eng) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    instrument_plate(c, x, y, w, h);
    let unit = h / 30.0;
    let pen = (unit / 3.0).max(1.0);
    let grey = |c: &mut Canvas, cx: f32, cy: f32, s: &str, size: f32| {
        stroke_text_at(c, cx, cy, s, size, pen, 7, Align::Centre);
    };
    let flow = e.flow / e.engines.max(1) as f32;
    let rows: [(&str, [f32; 2], usize); 5] = [
        ("CORE RPM", [e.core[0], e.core[1]], 3),
        ("EGT", [e.temp[0], e.temp[1]], 3),
        ("FF", [flow, flow], 4),
        ("FAN RPM", [e.fan[0], e.fan[1]], 3),
        ("OIL", [e.oil[0], e.oil[1]], 2),
    ];
    grey(c, x + w * 0.17, y + unit * 2.6, "L", unit * 1.5);
    grey(c, x + w / 2.0, y + unit * 2.6, "ENGINE", unit * 1.4);
    grey(c, x + w * 0.83, y + unit * 2.6, "R", unit * 1.5);
    for (k, (name, v, digits)) in rows.into_iter().enumerate() {
        let top = y + unit * (4.5 + 5.1 * k as f32);
        grey(c, x + w / 2.0, top + unit, name, unit * 1.4);
        let cw = unit * (1.5 * digits as f32 + 1.0);
        for (i, cx) in [x + w * 0.27, x + w * 0.73].into_iter().enumerate() {
            let n = v[i].round().clamp(0.0, 10f32.powi(digits as i32) - 1.0) as i32;
            counter(c, cx, top + unit * 3.3, cw, unit * 2.6, &format!("{n:0digits$}"));
        }
    }
}

/// The F-117A's fuel quantity indicator into the rectangle r: under FUEL QUANTITY a needle
/// over thousands of lbs (to a full load), the total in a counter under it and the bingo fuel
/// (`bingo`) in a small one.
fn draw_fuel_quantity(c: &mut Canvas, r: [i32; 4], fuel: f32, bingo: f32) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    instrument_plate(c, x, y, w, h);
    let unit = h / 30.0;
    let pen = (unit / 3.0).max(1.0);
    stroke_text_at(
        c,
        x + w / 2.0,
        y + unit * 2.0,
        "FUEL QUANTITY",
        unit * 1.6,
        pen,
        7,
        Align::Centre,
    );
    // The dial: 0 to a full load in thousands, over 300 degrees.
    let centre = Vec2::new(x + w / 2.0, y + unit * 12.0);
    let rad = unit * 8.2;
    c.ring(centre, rad / 2.0, rad, 5);
    c.ring(centre, rad - pen, pen, 7);
    let full = crate::mfd::FULL_FUEL;
    let dir = |t: f32| {
        let a = (-150.0 + 300.0 * t).to_radians();
        Vec2::new(a.sin(), -a.cos())
    };
    let steps = (full / 2000.0).round().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let d = dir(t);
        c.stroke(centre + d * rad * 0.92, centre + d * rad * 0.78, pen, 15);
        let p = centre + d * rad * 0.6;
        let label = format!("{}", (t * full / 1000.0).round() as i32);
        stroke_text_at(c, p.x, p.y, &label, rad * 0.2, pen, 15, Align::Centre);
    }
    stroke_text_at(c, centre.x, centre.y + rad * 0.25, "X1000", rad * 0.13, pen, 7, Align::Centre);
    let d = dir((fuel / full).clamp(0.0, 1.0));
    c.stroke(centre - d * rad * 0.12, centre + d * rad * 0.85, pen * 1.6, 15);
    // The total and the bingo fuel.
    stroke_text_at(c, x + w / 2.0, y + unit * 21.6, "TOTAL LBS", unit * 1.3, pen, 7, Align::Centre);
    let total = fuel.round().clamp(0.0, 99999.0) as i32;
    counter(c, x + w / 2.0, y + unit * 24.2, unit * 9.5, unit * 2.8, &format!("{total:05}"));
    stroke_text_at(c, x + w * 0.24, y + unit * 28.0, "BINGO", unit * 1.2, pen, 7, Align::Centre);
    let bingo = bingo.round().clamp(0.0, 99999.0) as i32;
    counter(c, x + w * 0.62, y + unit * 28.0, unit * 7.5, unit * 2.0, &format!("{bingo:05}"));
}

/// The A-6's angle of attack indicator's units for an angle of attack (degrees): 20 units on
/// the approach.
pub fn aoa_units(deg: f32) -> f32 {
    (20.0 + (deg - crate::hud::modern::APPROACH_AOA) * 1.5).clamp(0.0, 30.0)
}

/// A round needle instrument into the rectangle r of an instrument atlas: black face, grey
/// ring and name, white scale and needle. The altimeter has a long needle for the hundreds, a
/// short one for the thousands and a digital readout; the clock hour, minute and second hands.
pub fn draw_dial(c: &mut Canvas, r: [i32; 4], dial: Dial, value: f32, aux: f32) {
    use crate::font::{Align, stroke_text_at};
    match dial {
        Dial::Aoa | Dial::Vvi => return draw_tape(c, r, dial, value),
        Dial::TapeRpm | Dial::TapeEgt | Dial::TapeFlow | Dial::TapeOil => {
            return draw_engine_tapes(c, r, dial, [value, aux]);
        }
        Dial::Slip => return draw_slip(c, r, value),
        Dial::TurnSlip => return draw_turn_slip(c, r, value, aux),
        Dial::StbyAttitude => return draw_stby_attitude(c, r, value, aux),
        Dial::FuelQuantity => return draw_fuel_quantity(c, r, value, aux),
        Dial::Sweep | Dial::AntennaEl | Dial::AoaTape => {
            return draw_pointer_scale(c, r, dial, value, aux);
        }
        // Drawn with all the engines' readings (`draw_engine_counters`).
        Dial::Engines => return,
        // Drawn with their three values (`draw_speed_tapes`, `draw_alt_tapes`).
        Dial::SpeedTapes | Dial::AltTapes => return,
        _ => {}
    }
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let centre = Vec2::new(x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
    let rad = w.min(h) as f32 / 2.0 - 1.0;
    let pen = (rad / 40.0).max(1.0);
    c.ring(centre, rad - pen, pen, 7);
    // Name, scale labels (evenly over the sweep), the needle's fraction of the sweep, and the
    // sweep: start angle (degrees clockwise from up) and extent.
    let (name, labels, t, start, sweep): (&str, &[&str], f32, f32, f32) = match dial {
        Dial::Airspeed => {
            ("KNOTS", &["0", "1", "2", "3", "4", "5", "6", "7", "8"], value / 800.0, -150.0, 300.0)
        }
        Dial::Altimeter => (
            "ALT",
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"],
            (value % 1000.0) / 1000.0,
            0.0,
            360.0,
        ),
        Dial::Aoa => (
            "AOA",
            &["-5", "0", "5", "10", "15", "20", "25", "30"],
            (value + 5.0) / 35.0,
            -150.0,
            300.0,
        ),
        Dial::Vvi => {
            ("VVI", &["6", "4", "2", "0", "2", "4", "6"], (value + 6000.0) / 12000.0, -240.0, 300.0)
        }
        Dial::Rpm | Dial::EngRpm(_) => {
            ("RPM", &["0", "2", "4", "6", "8", "10"], value / 100.0, -150.0, 300.0)
        }
        Dial::EngTbt(_) => {
            ("TBT", &["2", "4", "6", "8", "10", "12"], (value - 200.0) / 1000.0, -150.0, 300.0)
        }
        // Hundreds of degrees C, thousands of pounds an hour.
        Dial::EngEgt(_) => {
            ("EGT", &["2", "4", "6", "8", "10", "12"], (value - 200.0) / 1000.0, -150.0, 300.0)
        }
        Dial::EngFlow(_) => {
            ("FLOW", &["0", "2", "4", "6", "8", "10", "12"], value / 12000.0, -150.0, 300.0)
        }
        Dial::Ftit => {
            ("FTIT", &["2", "4", "6", "8", "10", "12"], (value - 200.0) / 1000.0, -150.0, 300.0)
        }
        Dial::Oil => ("OIL", &["0", "25", "50", "75", "100"], value / 100.0, -150.0, 300.0),
        Dial::Nozzle | Dial::EngNozzle(_) => {
            ("NOZ", &["0", "2", "4", "6", "8", "10"], value / 100.0, -150.0, 300.0)
        }
        Dial::Fuel => {
            ("FUEL", &["0", "2", "4", "6", "8", "10"], value / crate::mfd::FULL_FUEL, -150.0, 300.0)
        }
        Dial::Clock => (
            "",
            &["12", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"],
            (value % 3600.0) / 3600.0,
            0.0,
            360.0,
        ),
        // Aft at 9 o'clock, the hover (90) straight up, the braking stop past it.
        Dial::NozzleAngle => ("NOZ", &["0", "30", "60", "90", "120"], value / 120.0, -90.0, 120.0),
        Dial::Mach => {
            ("KNOTS", &["0", "1", "2", "3", "4", "5", "6", "7"], value / 700.0, -150.0, 300.0)
        }
        Dial::RadarAlt => (
            "RADAR",
            &["0", "1", "2", "4", "6", "10", "20", "50"],
            radar_alt_sweep(value),
            -150.0,
            300.0,
        ),
        Dial::GMeter => {
            ("G", &["-4", "-2", "0", "2", "4", "6", "8", "10"], (value + 4.0) / 14.0, -150.0, 300.0)
        }
        // Level at 9 o'clock, the climb over the top.
        Dial::Climb => (
            "CLIMB",
            &["6", "4", "2", "0", "2", "4", "6"],
            (value + 6000.0) / 12000.0,
            -240.0,
            300.0,
        ),
        Dial::AoaUnits => {
            ("AOA", &["0", "5", "10", "15", "20", "25", "30"], value / 30.0, -150.0, 300.0)
        }
        // Drawn by their own functions.
        Dial::TurnSlip
        | Dial::Slip
        | Dial::TapeRpm
        | Dial::TapeEgt
        | Dial::TapeFlow
        | Dial::TapeOil
        | Dial::Engines
        | Dial::FuelQuantity
        | Dial::Sweep
        | Dial::AoaTape
        | Dial::AntennaEl
        | Dial::SpeedTapes
        | Dial::AltTapes
        | Dial::StbyAttitude => return,
    };
    let dir = |deg: f32| {
        let a = deg.to_radians();
        Vec2::new(a.sin(), -a.cos())
    };
    let n = labels.len() as f32 - 1.0;
    // The altimeter's scale goes all the way round: no label at the end.
    let last = if sweep >= 360.0 { labels.len() - 1 } else { labels.len() };
    for (i, label) in labels.iter().enumerate().take(last) {
        let a = start + sweep * i as f32 / if sweep >= 360.0 { labels.len() as f32 } else { n };
        let d = dir(a);
        c.stroke(centre + d * rad * 0.92, centre + d * rad * 0.78, pen, 15);
        let p = centre + d * rad * 0.62;
        stroke_text_at(c, p.x, p.y, label, rad * 0.18, pen, 15, Align::Centre);
        if i + 1 < last || sweep >= 360.0 {
            let d = dir(a + sweep / 2.0 / if sweep >= 360.0 { labels.len() as f32 } else { n });
            c.stroke(centre + d * rad * 0.92, centre + d * rad * 0.85, pen, 15);
        }
    }
    let name_y = if dial == Dial::Altimeter { -0.3 } else { -0.38 };
    if !name.is_empty() {
        stroke_text_at(
            c,
            centre.x,
            centre.y + rad * name_y,
            name,
            rad * 0.15,
            pen,
            7,
            Align::Centre,
        );
    }
    match dial {
        Dial::Altimeter => {
            let d = dir(start + sweep * (value % 10000.0) / 10000.0);
            c.stroke(centre, centre + d * rad * 0.5, pen * 2.2, 15);
            stroke_text_at(
                c,
                centre.x,
                centre.y + rad * 0.38,
                &format!("{:05}", value.round() as i32),
                rad * 0.17,
                pen,
                15,
                Align::Centre,
            );
        }
        Dial::Clock => {
            let d = dir(360.0 * (value % 43200.0) / 43200.0);
            c.stroke(centre, centre + d * rad * 0.5, pen * 2.2, 15);
            let d = dir(360.0 * (value % 60.0) / 60.0);
            c.stroke(centre - d * rad * 0.15, centre + d * rad * 0.85, pen * 0.8, 41);
        }
        // The Mach number in its window.
        Dial::Mach => {
            let (w, h) = (rad * 0.46, rad * 0.26);
            let (wx, wy) = (centre.x - w / 2.0, centre.y + rad * 0.32);
            c.fill_rect(wx as i32, wy as i32, w as i32, h as i32, 38);
            let mach = format!("{:.2}", aux.clamp(0.0, 9.99));
            let ty = wy + h / 2.0;
            stroke_text_at(c, centre.x, ty, &mach, rad * 0.14, pen, 15, Align::Centre);
        }
        _ => {}
    }
    let d = dir(start + sweep * t.clamp(0.0, 1.0));
    c.stroke(centre - d * rad * 0.12, centre + d * rad * 0.8, pen * 1.5, 15);
    c.circle(centre.x, centre.y, pen * 2.0, 7);
}

/// The F-14's wing sweep indicator's scale (degrees of leading edge sweep, the flight model's
/// 21.6..70.5 shown as the real aircraft's 20..68).
pub const SWEEP_DEG: (f32, f32) = (20.0, 68.0);

/// A vertical scale with two pointers (the F-14's wing sweep and antenna elevation
/// indicators; its angle of attack indicator, with one): on black, its name over a scale labelled down its left, a white pointer from
/// the right at `value` and a hollow one at `aux` (the sweep commanded; where the antenna
/// scans).
fn draw_pointer_scale(c: &mut Canvas, r: [i32; 4], dial: Dial, value: f32, aux: f32) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let (x0, y0, w, h) = (x as f32, y as f32, w as f32, h as f32);
    let pen = (w / 30.0).max(1.0);
    // Name, the scale's top and bottom values, the labelled step, the ticks' step.
    let (name, top, bottom, step, tick): (&str, f32, f32, f32, f32) = match dial {
        Dial::Sweep => ("SWEEP", SWEEP_DEG.0, SWEEP_DEG.1, 10.0, 5.0),
        Dial::AoaTape => ("AOA", 30.0, 0.0, 10.0, 5.0),
        _ => ("EL", crate::avionics::FCR_EL_MAX, -crate::avionics::FCR_EL_MAX, 20.0, 10.0),
    };
    stroke_text_at(c, x0 + w / 2.0, y0 + h * 0.05, name, w * 0.2, pen, 7, Align::Centre);
    let (ty, by) = (y0 + h * 0.12, y0 + h * 0.96);
    let to_y = |v: f32| ty + ((v - top) / (bottom - top)).clamp(0.0, 1.0) * (by - ty);
    let sx = x0 + w * 0.5;
    c.stroke(Vec2::new(sx, ty), Vec2::new(sx, by), pen, 15);
    let n = ((bottom - top).abs() / tick).round() as i32;
    for i in 0..=n {
        let v = top + (bottom - top) * i as f32 / n as f32;
        let yy = to_y(v);
        let major = (v / step).fract().abs() < 1e-3;
        let len = if major { w * 0.16 } else { w * 0.08 };
        c.stroke(Vec2::new(sx - len, yy), Vec2::new(sx, yy), pen, 15);
        if major {
            let label = format!("{}", v.abs().round() as i32);
            stroke_text_at(c, x0 + w * 0.2, yy, &label, w * 0.17, pen * 0.8, 15, Align::Centre);
        }
    }
    // The pointers from the right: the value's solid, the other's an outline.
    let pointer = |c: &mut Canvas, v: f32, solid: bool| {
        let py = to_y(v);
        let tip = Vec2::new(sx + pen, py);
        let back = Vec2::new(x0 + w * 0.92, py);
        let pts = [tip, back + Vec2::Y * w * 0.12, back - Vec2::Y * w * 0.12];
        if solid {
            c.triangle(pts, 15);
        } else {
            c.polyline(&[pts[0], pts[1], pts[2], pts[0]], pen, 17);
        }
    };
    // (The angle of attack has no second one.)
    if dial != Dial::AoaTape {
        pointer(c, aux, false);
    }
    pointer(c, value, true);
}

/// The radar altimeter's needle's fraction of its sweep at a height (feet): its scale is spread
/// out low down, the labels (hundreds of feet) evenly round it.
fn radar_alt_sweep(feet: f32) -> f32 {
    const MARKS: [f32; 8] = [0.0, 100.0, 200.0, 400.0, 600.0, 1000.0, 2000.0, 5000.0];
    let v = feet.clamp(0.0, 5000.0);
    let i = MARKS.windows(2).position(|m| v <= m[1]).unwrap_or(MARKS.len() - 2);
    (i as f32 + (v - MARKS[i]) / (MARKS[i + 1] - MARKS[i])) / (MARKS.len() - 1) as f32
}

/// The A-6's engine instruments: on black, the instrument's name, a fixed scale down the
/// middle and a tape rising either side of it, the left engine's and the right one's, with the
/// limit's red line.
fn draw_engine_tapes(c: &mut Canvas, r: [i32; 4], dial: Dial, values: [f32; 2]) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let (x0, y0, w, h) = (x as f32, y as f32, w as f32, h as f32);
    let pen = (w / 40.0).max(1.0);
    // Name, full scale, units a labelled step, the label's divisor and the red line.
    let (name, full, step, div, limit): (&str, f32, f32, f32, f32) = match dial {
        Dial::TapeRpm => ("RPM", 110.0, 20.0, 10.0, 102.0),
        Dial::TapeEgt => ("EGT", 1000.0, 200.0, 100.0, 900.0),
        Dial::TapeFlow => ("FF", 12000.0, 2000.0, 1000.0, 12000.0),
        _ => ("OIL", 100.0, 20.0, 10.0, 90.0),
    };
    stroke_text_at(c, x0 + w / 2.0, y0 + h * 0.06, name, w * 0.2, pen, 7, Align::Centre);
    for (i, side) in ["L", "R"].into_iter().enumerate() {
        let sx = x0 + w * (0.17 + 0.66 * i as f32);
        stroke_text_at(c, sx, y0 + h * 0.955, side, w * 0.16, pen, 7, Align::Centre);
    }
    let (top, bottom) = (y0 + h * 0.13, y0 + h * 0.91);
    let to_y = |v: f32| bottom - (v / full).clamp(0.0, 1.0) * (bottom - top);
    let steps = (full / step * 2.0).round() as i32;
    for i in 0..=steps {
        let v = i as f32 * step / 2.0;
        let ty = to_y(v);
        let half = if i % 2 == 0 { w * 0.1 } else { w * 0.05 };
        for sx in [x0 + w * 0.33, x0 + w * 0.67] {
            c.stroke(Vec2::new(sx - half, ty), Vec2::new(sx + half, ty), pen, 15);
        }
        if i % 2 == 0 {
            let label = format!("{}", (v / div).round() as i32);
            stroke_text_at(c, x0 + w / 2.0, ty, &label, w * 0.15, pen, 15, Align::Centre);
        }
    }
    for (i, v) in values.into_iter().enumerate() {
        let bx = x0 + w * (0.08 + 0.66 * i as f32);
        let bw = w * 0.18;
        let ty = to_y(v);
        c.fill_rect(bx as i32, top as i32, bw as i32, (bottom - top) as i32, 38);
        c.fill_rect(bx as i32, ty as i32, bw as i32, (bottom - ty).max(1.0) as i32, 15);
        let ly = to_y(limit);
        c.stroke(Vec2::new(bx, ly), Vec2::new(bx + bw, ly), pen * 1.4, 41);
    }
}

/// The slip ball: a black ball in its curved glass tube between two index wires (`slip`: -1
/// full left .. 1 full right).
fn draw_slip(c: &mut Canvas, r: [i32; 4], slip: f32) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    slip_tube(c, Vec2::new(x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0), w as f32, slip);
}

/// A slip ball's tube `w` wide round `mid`: pale glass sagging in the middle, the black ball in
/// it between the two index wires.
fn slip_tube(c: &mut Canvas, mid: Vec2, w: f32, slip: f32) {
    let half = w * 0.42;
    let tube = w * 0.085;
    let at = |u: f32| Vec2::new(mid.x + u * half, mid.y - w * 0.02 + w * 0.05 * (1.0 - u * u));
    let line: Vec<Vec2> = (0..=16).map(|i| at(i as f32 / 8.0 - 1.0)).collect();
    c.polyline(&line, 2.0 * tube, 7);
    crate::intruder::disc(c, at(slip.clamp(-1.0, 1.0) * 0.8), tube * 0.85, 5);
    for s in [-1.0, 1.0] {
        let p = at(0.0) + Vec2::X * s * tube * 1.3;
        c.stroke(p - Vec2::Y * tube, p + Vec2::Y * tube, (w / 80.0).max(1.0), 5);
    }
}

/// The turn and slip indicator: the turn needle from the bottom against its three index marks
/// (one needle's width: a standard rate turn, 3 degrees a second), the slip ball under it.
fn draw_turn_slip(c: &mut Canvas, r: [i32; 4], rate: f32, slip: f32) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let centre = Vec2::new(x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
    let rad = w.min(h) as f32 / 2.0 - 1.0;
    let pen = (rad / 40.0).max(1.0);
    c.ring(centre, rad - pen, pen, 7);
    let top = centre.y - rad * 0.62;
    let mark = rad * 0.13;
    for s in [-1.0, 0.0, 1.0f32] {
        let mx = centre.x + s * rad * 0.3;
        c.fill_rect((mx - mark / 2.0) as i32, top as i32, mark as i32, (rad * 0.2) as i32, 15);
    }
    for (s, text) in [(-1.0, "L"), (1.0, "R")] {
        let tx = centre.x + s * rad * 0.62;
        stroke_text_at(c, tx, top + rad * 0.1, text, rad * 0.18, pen, 15, Align::Centre);
    }
    let foot = Vec2::new(centre.x, centre.y + rad * 0.12);
    let tip = Vec2::new(centre.x + (rate / 3.0).clamp(-2.0, 2.0) * rad * 0.3, top + rad * 0.02);
    c.stroke(foot, tip, mark * 0.8, 15);
    slip_tube(c, Vec2::new(centre.x, centre.y + rad * 0.45), rad * 1.3, slip);
}

/// A standby attitude indicator into the rectangle r (the F-4E's): the ball's sky grey and its
/// ground black under the fixed orange aircraft, pitched (`pitch` degrees, 10 degrees a tenth
/// of its radius) and banked (`roll` degrees, right positive), the bank scale over it.
fn draw_stby_attitude(c: &mut Canvas, r: [i32; 4], pitch: f32, roll: f32) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let centre = Vec2::new(x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
    let rad = w.min(h) as f32 / 2.0 - 1.0;
    let pen = (rad / 30.0).max(1.0);
    let ball = rad * 0.86;
    let (s, co) = (-roll.to_radians()).sin_cos();
    // Down the ball (screen y) from the horizon's middle, turned with the bank.
    let mid = Vec2::new(0.0, pitch.clamp(-80.0, 80.0) / 10.0 * ball * 0.1);
    for yy in (centre.y - ball) as i32..=(centre.y + ball) as i32 {
        for xx in (centre.x - ball) as i32..=(centre.x + ball) as i32 {
            let d = Vec2::new(xx as f32, yy as f32) - centre;
            if d.length() > ball {
                continue;
            }
            // In the ball's frame: unbanked.
            let q = Vec2::new(d.x * co + d.y * s, -d.x * s + d.y * co) - mid;
            c.set(xx, yy, if q.y < 0.0 { 14 } else { 6 });
        }
    }
    // The pitch lines every 10 degrees.
    for k in [-2.0f32, -1.0, 1.0, 2.0] {
        let yy = k * ball * 0.1 * 1.0 + mid.y;
        let half = ball * if k.abs() == 1.0 { 0.2 } else { 0.3 };
        let rot = |v: Vec2| centre + Vec2::new(v.x * co - v.y * s, v.x * s + v.y * co);
        c.stroke(rot(Vec2::new(-half, yy)), rot(Vec2::new(half, yy)), pen * 0.7, 15);
    }
    let rot = |v: Vec2| centre + Vec2::new(v.x * co - v.y * s, v.x * s + v.y * co);
    c.stroke(rot(Vec2::new(-ball, mid.y)), rot(Vec2::new(ball, mid.y)), pen, 15);
    c.ring(centre, ball, pen, 8);
    for deg in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
        let a = deg.to_radians();
        let d = Vec2::new(a.sin(), -a.cos());
        c.stroke(centre + d * ball, centre + d * (ball + rad * 0.12), pen, 15);
    }
    // The aircraft: orange wings and a dot.
    c.stroke(centre - Vec2::X * ball * 0.55, centre - Vec2::X * ball * 0.18, pen * 1.6, 90);
    c.stroke(centre + Vec2::X * ball * 0.18, centre + Vec2::X * ball * 0.55, pen * 1.6, 90);
    c.stroke(centre, centre + Vec2::X * 0.01, pen * 2.5, 90);
}

/// A vertical tape instrument into the rectangle r of an instrument atlas (the F-16's AOA and
/// vertical velocity indicators): the scale moving behind a fixed yellow index across the
/// middle, on black. AOA in degrees, the approach band green and from 25 degrees red; vertical
/// velocity in feet per minute, labelled in thousands, "UP" over and "DN" under the index.
fn draw_tape(c: &mut Canvas, r: [i32; 4], dial: Dial, value: f32) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let (x0, y0, w, h) = (x as f32, y as f32, w as f32, h as f32);
    let mid = y0 + h / 2.0;
    let pen = (w / 24.0).max(1.0);
    // Scale step (units per tick), units per tape height, labelled every `every` ticks, the
    // label for a value and the scale's limits.
    let (step, span, every, lo, hi): (f32, f32, i32, f32, f32) = match dial {
        Dial::Aoa => (1.0, 16.0, 5, -5.0, 35.0),
        _ => (500.0, 4000.0, 2, -6000.0, 6000.0),
    };
    let v = value.clamp(lo, hi);
    let to_y = |u: f32| mid - (u - v) / span * h;
    c.set_clip(x, y, x + r[2] - 1, y + r[3] - 1);
    if dial == Dial::Aoa {
        let mut band = |a: f32, b: f32, colour: u8| {
            let (ya, yb) = (to_y(b), to_y(a));
            c.fill_rect(
                x + r[2] - (w * 0.3) as i32,
                ya as i32,
                (w * 0.3) as i32,
                (yb - ya) as i32,
                colour,
            );
        };
        let ap = crate::hud::modern::APPROACH_AOA;
        band(ap - 2.0, ap + 2.0, 47);
        band(25.0, hi, 41);
    }
    let first = ((v - span / 2.0) / step).floor() as i32;
    let last = ((v + span / 2.0) / step).ceil() as i32;
    for i in first..=last {
        let u = i as f32 * step;
        if u < lo || u > hi {
            continue;
        }
        let ty = to_y(u);
        let major = i % every == 0;
        let len = if major { w * 0.3 } else { w * 0.18 };
        c.stroke(Vec2::new(x0, ty), Vec2::new(x0 + len, ty), pen, 15);
        if major {
            let label = match dial {
                Dial::Aoa => format!("{}", u as i32),
                _ => format!("{}", (u / 1000.0).abs() as i32),
            };
            stroke_text_at(c, x0 + w * 0.55, ty, &label, w * 0.28, pen, 15, Align::Centre);
        }
    }
    if dial == Dial::Vvi {
        stroke_text_at(c, x0 + w / 2.0, y0 + h * 0.07, "UP", w * 0.22, pen, 7, Align::Centre);
        stroke_text_at(c, x0 + w / 2.0, y0 + h * 0.93, "DN", w * 0.22, pen, 7, Align::Centre);
    }
    // The index: a yellow line across with a pointer from the left.
    c.stroke(Vec2::new(x0, mid), Vec2::new(x0 + w, mid), pen * 1.4, 17);
    c.triangle(
        [
            Vec2::new(x0 + w * 0.3, mid),
            Vec2::new(x0, mid - w * 0.18),
            Vec2::new(x0, mid + w * 0.18),
        ],
        17,
    );
    c.reset_clip();
}

/// A moving tape of the F-111's vertical tape instruments: the scale between x0 and x1 slides
/// behind the index at `mid` (`span` units over the window from `top` to `bottom`), a tick every
/// `step` from the left edge, every `every`th one longer and labelled.
#[allow(clippy::too_many_arguments)]
fn tape_column(
    c: &mut Canvas,
    (x0, x1): (f32, f32),
    (top, bottom, mid): (f32, f32, f32),
    value: f32,
    (lo, hi): (f32, f32),
    (step, span, every): (f32, f32, i32),
    text: f32,
    label: impl Fn(f32) -> String,
) {
    use crate::font::{Align, stroke_text_at};
    let w = x1 - x0;
    let pen = (w / 22.0).max(1.0);
    let v = value.clamp(lo, hi);
    let to_y = |u: f32| mid - (u - v) / span * (bottom - top);
    c.set_clip(x0 as i32, top as i32, x1 as i32 - 1, bottom as i32 - 1);
    // The tape's ends: hatched past the scale's limits.
    for (limit, beyond) in [(lo, -1.0), (hi, 1.0f32)] {
        let (a, b) = (to_y(limit), to_y(limit + beyond * span));
        let (ya, yb) = (a.min(b), a.max(b));
        c.fill_rect(x0 as i32, ya as i32, w as i32, (yb - ya) as i32, 38);
    }
    let first = ((v - span) / step).floor() as i32;
    let last = ((v + span) / step).ceil() as i32;
    for i in first..=last {
        let u = i as f32 * step;
        if u < lo - step * 0.01 || u > hi + step * 0.01 {
            continue;
        }
        let y = to_y(u);
        let major = i.rem_euclid(every) == 0;
        let len = if major { w * 0.26 } else { w * 0.14 };
        c.stroke(Vec2::new(x0, y), Vec2::new(x0 + len, y), pen, 15);
        if major {
            stroke_text_at(c, x0 + w * 0.64, y, &label(u), text, pen, 15, Align::Centre);
        }
    }
    c.reset_clip();
}

/// The frame of an F-111 tape instrument in the rectangle r: black, the tapes' window between
/// the names over the columns (`columns`: name, left and right edge as shares of the width)
/// and the counters' row; returns the window's top, bottom and the index line's height.
fn tape_frame(c: &mut Canvas, r: [i32; 4], columns: &[(&str, f32, f32)]) -> (f32, f32, f32) {
    use crate::font::{Align, stroke_text_at};
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 5);
    let (x0, y0, w, h) = (x as f32, y as f32, w as f32, h as f32);
    let pen = (w / 46.0).max(1.0);
    let (top, bottom) = (y0 + h * 0.085, y0 + h * 0.80);
    for (name, a, b) in columns {
        let (xa, xb) = (x0 + w * a, x0 + w * b);
        stroke_text_at(c, (xa + xb) / 2.0, y0 + h * 0.042, name, w * 0.105, pen, 7, Align::Centre);
        c.rect(xa as i32 - 1, top as i32 - 1, (xb - xa) as i32 + 2, (bottom - top) as i32 + 2, 7);
    }
    (top, bottom, (top + bottom) / 2.0)
}

/// The fixed index of an F-111 tape instrument: a yellow line across the tapes at `mid`.
fn tape_index(c: &mut Canvas, r: [i32; 4], mid: f32) {
    let (x0, w) = (r[0] as f32, r[2] as f32);
    let pen = (w / 46.0).max(1.0);
    c.stroke(Vec2::new(x0 + w * 0.02, mid), Vec2::new(x0 + w * 0.98, mid), pen * 1.3, 17);
}

/// A counter of an F-111 tape instrument: its name over a framed window with the digits.
fn tape_counter(c: &mut Canvas, r: [i32; 4], (a, b): (f32, f32), name: &str, text: &str) {
    use crate::font::{Align, stroke_text_at};
    let (x0, y0, w, h) = (r[0] as f32, r[1] as f32, r[2] as f32, r[3] as f32);
    let pen = (w / 46.0).max(1.0);
    let (xa, xb) = (x0 + w * a, x0 + w * b);
    let mid = (xa + xb) / 2.0;
    stroke_text_at(c, mid, y0 + h * 0.835, name, w * 0.09, pen, 7, Align::Centre);
    let (top, high) = (y0 + h * 0.875, h * 0.095);
    c.rect(xa as i32, top as i32, (xb - xa) as i32, high as i32, 7);
    stroke_text_at(c, mid, top + high / 2.0, text, high * 0.56, pen, 15, Align::Centre);
}

/// The F-111's airspeed / Mach indicator (`Dial::SpeedTapes`) into the rectangle r of an
/// instrument atlas, after the real one's: three vertical tapes moving behind a fixed index
/// line (the angle of attack in degrees with the approach's band green, the Mach number, the
/// airspeed in knots), the Mach number and the knots in counters under them.
pub fn draw_speed_tapes(c: &mut Canvas, r: [i32; 4], knots: f32, mach: f32, aoa: f32) {
    const COLUMNS: [(&str, f32, f32); 3] =
        [("AOA", 0.04, 0.27), ("M", 0.31, 0.61), ("KT", 0.65, 0.97)];
    let (x0, w) = (r[0] as f32, r[2] as f32);
    let (top, bottom, mid) = tape_frame(c, r, &COLUMNS);
    let window = (top, bottom, mid);
    let col = |k: usize| (x0 + w * COLUMNS[k].1, x0 + w * COLUMNS[k].2);
    // The approach's angle of attack: a green band down the tape's right edge.
    let (a0, a1) = col(0);
    let ap = crate::hud::modern::APPROACH_AOA;
    let to_y = |u: f32| mid - (u - aoa.clamp(-5.0, 35.0)) / 24.0 * (bottom - top);
    let (ya, yb) = (to_y(ap + 2.0).max(top), to_y(ap - 2.0).min(bottom));
    if yb > ya {
        c.fill_rect(
            (a1 - (a1 - a0) * 0.2) as i32,
            ya as i32,
            ((a1 - a0) * 0.2) as i32,
            (yb - ya) as i32,
            47,
        );
    }
    tape_column(c, (a0, a1), window, aoa, (-5.0, 35.0), (1.0, 24.0, 5), w * 0.1, |u| {
        format!("{}", u.round() as i32)
    });
    tape_column(c, col(1), window, mach, (0.0, 3.0), (0.05, 0.7, 2), w * 0.1, |u| {
        // (No leading zero: ".8", "1.2".)
        format!("{u:.1}").trim_start_matches('0').to_string()
    });
    tape_column(c, col(2), window, knots, (0.0, 1000.0), (10.0, 240.0, 5), w * 0.095, |u| {
        format!("{}", u.round() as i32)
    });
    tape_index(c, r, mid);
    tape_counter(c, r, (0.06, 0.48), "MACH", &format!("{:.2}", mach.clamp(0.0, 9.99)));
    tape_counter(
        c,
        r,
        (0.54, 0.96),
        "KNOTS",
        &format!("{:03}", knots.round().clamp(0.0, 999.0) as i32),
    );
}

/// The F-111's altitude / vertical velocity indicator (`Dial::AltTapes`) into the rectangle r
/// of an instrument atlas: the vertical velocity's tape (thousands of feet a minute), the
/// altitude's fine tape (hundreds of feet) and its coarse one (thousands) moving behind the
/// fixed index line, the altitude in a counter under them.
pub fn draw_alt_tapes(c: &mut Canvas, r: [i32; 4], feet: f32, climb: f32) {
    const COLUMNS: [(&str, f32, f32); 3] =
        [("VV", 0.04, 0.27), ("ALT", 0.31, 0.65), ("K", 0.69, 0.97)];
    let (x0, w) = (r[0] as f32, r[2] as f32);
    let (top, bottom, mid) = tape_frame(c, r, &COLUMNS);
    let window = (top, bottom, mid);
    let col = |k: usize| (x0 + w * COLUMNS[k].1, x0 + w * COLUMNS[k].2);
    tape_column(c, col(0), window, climb, (-6000.0, 6000.0), (500.0, 6000.0, 2), w * 0.1, |u| {
        format!("{}", (u / 1000.0).abs().round() as i32)
    });
    tape_column(c, col(1), window, feet, (0.0, 99900.0), (100.0, 1200.0, 5), w * 0.095, |u| {
        format!("{}", (u / 100.0).round() as i32)
    });
    tape_column(c, col(2), window, feet, (0.0, 99000.0), (1000.0, 12000.0, 5), w * 0.1, |u| {
        format!("{}", (u / 1000.0).round() as i32)
    });
    tape_index(c, r, mid);
    tape_counter(
        c,
        r,
        (0.2, 0.8),
        "ALTITUDE",
        &format!("{:05}", feet.round().clamp(0.0, 99999.0) as i32),
    );
}

/// The approach indexer into its canvas (`INDEXER_CANVAS`): on black, the top chevron
/// pointing down (red when lit), the circle (green) and the bottom chevron pointing up (amber);
/// unlit symbols dim grey.
pub fn approach_indexer(c: &mut Canvas, lit: (bool, bool, bool)) {
    c.clear(5);
    let (w, h) = (c.w as f32, c.h as f32);
    let cx = w / 2.0;
    let pen = w / 12.0;
    let half = w * 0.3;
    let colour = |on: bool, lit_colour: u8| if on { lit_colour } else { 30 };
    // Top chevron: a V with its apex down.
    let y = h * 0.18;
    c.polyline(
        &[
            Vec2::new(cx - half, y - half * 0.6),
            Vec2::new(cx, y + half * 0.6),
            Vec2::new(cx + half, y - half * 0.6),
        ],
        pen,
        colour(lit.0, 41),
    );
    c.ring(Vec2::new(cx, h / 2.0), half * 0.9, pen, colour(lit.1, 47));
    // Bottom chevron: apex up.
    let y = h * 0.82;
    c.polyline(
        &[
            Vec2::new(cx - half, y + half * 0.6),
            Vec2::new(cx, y - half * 0.6),
            Vec2::new(cx + half, y + half * 0.6),
        ],
        pen,
        colour(lit.2, 18),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many texels of colour `colour` the rectangle r has.
    fn count(c: &Canvas, r: [i32; 4], colour: u8) -> usize {
        let [x, y, w, h] = r;
        (y..y + h)
            .flat_map(|v| (x..x + w).map(move |u| (u, v)))
            .filter(|&(u, v)| c.get(u, v) == colour)
            .count()
    }

    /// The F-111's tape instruments (at their atlas size): they stay inside their rectangle,
    /// the index line stays where it is while the tapes move behind it, the counters change.
    #[test]
    fn f111_tapes() {
        let r = [20, 10, 92, 220];
        let draw = |f: &dyn Fn(&mut Canvas)| {
            let mut c = Canvas::new(140, 240);
            c.clear(1);
            f(&mut c);
            c
        };
        let slow = draw(&|c| draw_speed_tapes(c, r, 180.0, 0.28, 9.0));
        let fast = draw(&|c| draw_speed_tapes(c, r, 520.0, 0.92, 2.0));
        let low = draw(&|c| draw_alt_tapes(c, r, 400.0, -1500.0));
        let high = draw(&|c| draw_alt_tapes(c, r, 24_300.0, 2500.0));
        for c in [&slow, &fast, &low, &high] {
            // Nothing outside the face, the face black with white scales on it.
            for v in 0..240 {
                for u in 0..140 {
                    let inside = u >= r[0] && u < r[0] + r[2] && v >= r[1] && v < r[1] + r[3];
                    assert!(inside || c.get(u, v) == 1, "drawn outside at {u}, {v}");
                }
            }
            assert_eq!(count(c, r, 1), 0);
            assert!(count(c, r, 15) > 300);
            // The index: a yellow line across the middle of the tapes' window.
            let line = (0..240).max_by_key(|&v| count(c, [r[0], v, r[2], 1], 17)).unwrap();
            assert!(count(c, [r[0], line, r[2], 1], 17) > 80);
            assert!((line - (r[1] + (0.4425 * r[3] as f32) as i32)).abs() <= 2, "index at {line}");
        }
        // The tapes moved, the counters changed.
        let differ = |a: &Canvas, b: &Canvas, part: [i32; 4]| {
            let [x, y, w, h] = part;
            (y..y + h)
                .flat_map(|v| (x..x + w).map(move |u| (u, v)))
                .filter(|&(u, v)| a.get(u, v) != b.get(u, v))
                .count()
        };
        let (window, counters) = ([r[0], r[1] + 20, r[2], 150], [r[0], r[1] + 190, r[2], 28]);
        for (a, b) in [(&slow, &fast), (&low, &high)] {
            assert!(differ(a, b, window) > 200);
            assert!(differ(a, b, counters) > 20);
        }
        // The approach's angle of attack shows its green band at the index.
        assert!(count(&slow, r, 47) > 20);
    }
}
