//! The A-10C's own panel faces (`cockpit3d::layout::PanelLayout::a10`): the digital clock with
//! its SEL and CTRL buttons, the countermeasures set control's (CMSC) windows over the
//! attitude indicator and the UHF frequency repeater.
//!
//! The clock shows the time of day (HH:MM, the seconds under them, a C) or, after SEL, the
//! elapsed time (ET): CTRL starts it, stops it and sets it back to zero in turn. The CMSC's
//! jammer window (JMR) shows the jammer off, standing by or operating (blinking while a radar
//! tracks the aircraft), the missile warning window (MWS) ACTIVE or LAUNCH, and the chaff and
//! flare window the program letter, the chaff left, the dispenser's mode (a diamond while it
//! releases) and the flares left.
use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};

/// A face drawn by this module (`Elem::A10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// The digital clock's round display.
    Clock,
    /// The CMSC's jammer window.
    Jmr,
    /// The CMSC's missile warning system window.
    Mws,
    /// The CMSC's chaff and flare window.
    ChaffFlare,
    /// The UHF frequency repeater's window.
    Uhf,
}

impl Face {
    /// Its legend on the panel (the tooltip's title).
    pub fn label(self) -> &'static str {
        match self {
            Face::Clock => "CLOCK",
            Face::Jmr => "JMR",
            Face::Mws => "MWS",
            Face::ChaffFlare => "CHAFF - FLARE",
            Face::Uhf => "UHF",
        }
    }
}

/// The digital clock's buttons (`Effect::A10Clock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockKey {
    /// Switches between the time of day and the elapsed time.
    Sel,
    /// Starts, stops and resets the elapsed time.
    Ctrl,
}

impl ClockKey {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Sel" => Some(ClockKey::Sel),
            "Ctrl" => Some(ClockKey::Ctrl),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ClockKey::Sel => "SEL",
            ClockKey::Ctrl => "CTRL",
        }
    }
}

/// The elapsed time's timer (also the F/A-18E's IFEI's, `ifei`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) enum Timer {
    #[default]
    Reset,
    /// Counting since this time (seconds of the game's clock).
    Running(f64),
    Stopped(f64),
}

/// The digital clock's mode and its elapsed time.
#[derive(Resource, Debug, Default)]
pub struct Clock {
    /// Shows the elapsed time (ET), not the time of day (C).
    pub elapsed: bool,
    timer: Timer,
}

impl Clock {
    /// A press of one of its buttons at `now` (seconds of the game's clock). CTRL does nothing
    /// in the clock mode.
    pub fn press(&mut self, key: ClockKey, now: f64) {
        match key {
            ClockKey::Sel => self.elapsed = !self.elapsed,
            ClockKey::Ctrl if self.elapsed => self.timer = self.timer.next(now),
            ClockKey::Ctrl => {}
        }
    }

    /// The seconds it shows: the time of day `day` (seconds) or the elapsed time at `now`.
    pub fn seconds(&self, day: f32, now: f64) -> f64 {
        if !self.elapsed {
            return day as f64;
        }
        self.timer.seconds(now)
    }
}

impl Timer {
    /// Its button pressed at `now` (seconds of the game's clock): started, stopped and set
    /// back to zero in turn.
    pub(crate) fn next(self, now: f64) -> Self {
        match self {
            Timer::Reset => Timer::Running(now),
            Timer::Running(start) => Timer::Stopped((now - start).max(0.0)),
            Timer::Stopped(_) => Timer::Reset,
        }
    }

    /// The seconds it counted at `now`.
    pub(crate) fn seconds(self, now: f64) -> f64 {
        match self {
            Timer::Reset => 0.0,
            Timer::Running(start) => (now - start).max(0.0),
            Timer::Stopped(s) => s,
        }
    }
}

/// What the CMSC shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cmsc {
    pub chaff: u32,
    pub flares: u32,
    /// The jammer is on; a radar tracks the aircraft.
    pub ecm: bool,
    pub tracked: bool,
    /// A missile launch is detected.
    pub launch: bool,
    /// Chaff or flares are being released.
    pub releasing: bool,
    /// The blink phase (`hud::blink`).
    pub blink: bool,
}

/// The jammer window's text: its status and program.
pub fn jmr_text(s: &Cmsc) -> &'static str {
    match (s.ecm, s.tracked) {
        (false, _) => "OFF",
        (true, false) => "SBY AIR",
        // Operating against the tracking radar: the window flashes.
        (true, true) if s.blink => "OPR AIR",
        (true, true) => "",
    }
}

pub fn mws_text(s: &Cmsc) -> &'static str {
    if s.launch { "LAUNCH" } else { "ACTIVE" }
}

/// A counter of the chaff and flare window: three digits, N/L when empty.
fn count(n: u32) -> String {
    if n == 0 { "N/L".to_string() } else { format!("{:>3}", n.min(999)) }
}

/// Green LED text on the windows' black glass; their unlit dots a dark green.
const GLASS: u8 = 5;
const LED: (u8, u8) = (47, 44);
/// The clock's liquid crystal: pale figures on a dark face.
const LCD: u8 = 6;
const FIGURE: u8 = 15;
const FAINT: u8 = 8;

/// Stroke text centred at (x, y), `h` texels high.
fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, ink: u8) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), ink, Align::Centre);
}

/// A row of `n` character cells across r, each with its unlit dots (`unlit`) under the lit
/// character in `lit` (`s` left aligned in the cells; ' ' and '\u{25C6}' (a diamond) drawn as
/// such).
fn cells(c: &mut Canvas, r: [i32; 4], n: usize, s: &str, (lit, unlit): (u8, u8)) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, GLASS);
    let cell = w as f32 / n as f32;
    let size = (h as f32 * 0.66).min(cell * 1.05);
    let cy = y as f32 + h as f32 / 2.0;
    let chars: Vec<char> = s.chars().collect();
    for i in 0..n {
        let cx = x as f32 + cell * (i as f32 + 0.5);
        // The unlit dot matrix: a faint block.
        let (bw, bh) = (cell * 0.70, size * 1.05);
        c.fill_rect(
            (cx - bw / 2.0) as i32,
            (cy - bh / 2.0) as i32,
            bw.max(1.0) as i32,
            bh.max(1.0) as i32,
            unlit,
        );
        match chars.get(i) {
            Some('\u{25C6}') => {
                let d = size * 0.45;
                let p = |dx: f32, dy: f32| Vec2::new(cx + dx, cy + dy);
                c.triangle([p(0.0, -d), p(d, 0.0), p(0.0, d)], lit);
                c.triangle([p(0.0, -d), p(-d, 0.0), p(0.0, d)], lit);
            }
            Some(&ch) if ch != ' ' => {
                let mut buf = [0u8; 4];
                text(c, cx, cy, ch.encode_utf8(&mut buf), size, lit);
            }
            _ => {}
        }
    }
}

/// The chaff and flare window's eight characters: program A, the chaff, the mode (M manual, or
/// the diamond while releasing), the flares.
pub fn chaff_flare_text(s: &Cmsc) -> String {
    let mode = if s.releasing { '\u{25C6}' } else { 'M' };
    format!("A{}{mode}{}", count(s.chaff), count(s.flares))
}

/// Draws one of the faces into r (canvas texels): `day` the time of day (seconds), `now` the
/// game's clock.
pub fn draw(c: &mut Canvas, r: [i32; 4], face: Face, clock: &Clock, day: f32, now: f64, s: &Cmsc) {
    match face {
        Face::Jmr => cells(c, r, 8, jmr_text(s), LED),
        Face::Mws => cells(c, r, 8, mws_text(s), LED),
        Face::ChaffFlare => cells(c, r, 8, &chaff_flare_text(s), LED),
        // The radio's preset frequency, repeated in white figures.
        Face::Uhf => cells(c, r, 7, "251.000", (FIGURE, FAINT)),
        Face::Clock => draw_clock(c, r, clock, day, now),
    }
}

/// The clock's round display: HH:MM across the middle, the seconds under them with C or ET, a
/// digital second hand round the edge (one of 60 segments lit, the others faint).
fn draw_clock(c: &mut Canvas, r: [i32; 4], clock: &Clock, day: f32, now: f64) {
    let [x, y, w, h] = r;
    let centre = Vec2::new(x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
    let rad = w.min(h) as f32 / 2.0;
    c.fill_rect(x, y, w, h, GLASS);
    c.circle(centre.x, centre.y, rad * 0.99, LCD);
    let secs = clock.seconds(day, now).max(0.0);
    let total = secs.floor() as i64;
    let (hh, mm, ss) = ((total / 3600) % 24, (total / 60) % 60, total % 60);
    // The second hand: this second's segment lit, the others faint.
    let (r0, r1) = (rad * 0.80, rad * 0.94);
    for k in 0..60 {
        let a = (k as f32 + 0.5) / 60.0 * std::f32::consts::TAU;
        let d = Vec2::new(a.sin(), -a.cos());
        let (ink, w) = if k as i64 == ss { (FIGURE, 0.10) } else { (FAINT, 0.035) };
        c.stroke(centre + d * r0, centre + d * r1, (rad * w).max(1.0), ink);
    }
    let big = rad * 0.26;
    text(c, centre.x, centre.y - rad * 0.14, &format!("{hh:02}:{mm:02}"), big, FIGURE);
    text(c, centre.x, centre.y + rad * 0.22, &format!("{ss:02}"), big * 0.80, FIGURE);
    let mode = if clock.elapsed { "ET" } else { "C" };
    text(c, centre.x, centre.y + rad * 0.52, mode, big * 0.50, FIGURE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SEL switches to the elapsed time; CTRL starts, stops and resets it there and does
    /// nothing in the clock mode.
    #[test]
    fn elapsed_time() {
        let mut clock = Clock::default();
        assert_eq!(clock.seconds(3600.0, 10.0), 3600.0);
        clock.press(ClockKey::Ctrl, 10.0);
        assert_eq!(clock.seconds(3600.0, 20.0), 3600.0);
        clock.press(ClockKey::Sel, 20.0);
        assert_eq!(clock.seconds(3600.0, 20.0), 0.0);
        clock.press(ClockKey::Ctrl, 20.0);
        assert_eq!(clock.seconds(3600.0, 32.5), 12.5);
        clock.press(ClockKey::Ctrl, 40.0);
        assert_eq!(clock.seconds(3600.0, 90.0), 20.0);
        clock.press(ClockKey::Ctrl, 95.0);
        assert_eq!(clock.seconds(3600.0, 99.0), 0.0);
        clock.press(ClockKey::Sel, 99.0);
        assert_eq!(clock.seconds(3600.0, 99.0), 3600.0);
    }

    #[test]
    fn cmsc_windows() {
        let s = Cmsc { chaff: 240, flares: 12, ..Default::default() };
        assert_eq!(chaff_flare_text(&s), "A240M 12");
        assert_eq!(jmr_text(&s), "OFF");
        assert_eq!(mws_text(&s), "ACTIVE");
        let s = Cmsc { chaff: 0, flares: 120, ecm: true, releasing: true, launch: true, ..s };
        assert_eq!(chaff_flare_text(&s), "AN/L\u{25C6}120");
        assert_eq!(jmr_text(&s), "SBY AIR");
        assert_eq!(mws_text(&s), "LAUNCH");
    }
}
