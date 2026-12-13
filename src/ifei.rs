//! The F/A-18E's and EA-18G's integrated fuel/engine indicator (IFEI), lower left of the
//! centre display: the engine window (`emd::draw_ifei`), the column of keys (MODE, QTY, the
//! bingo arrows, ZONE, ET) and the fuel and time windows right of them.
//!
//! The fuel window shows the total fuel (T) over the internal fuel (I) and the bingo fuel
//! under them, which the arrows raise and lower by 100 lbs (the BINGO light and the low fuel
//! caution follow it, `Panel::bingo`). The time window shows the time of day over the elapsed
//! time, which ET starts, stops and sets back to zero in turn (blank colons while it is at
//! zero). MODE, QTY and ZONE are not modelled.
use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::emd::digits;
use crate::font::{Align, stroke_text_at};
use crate::settings::AppState;
use crate::warthog::Timer;

const BLACK: u8 = 5;
const WHITE: u8 = 15;

/// The bingo fuel's step (lbs) and the most it is set to.
const BINGO_STEP: f32 = 100.0;
const BINGO_MOST: f32 = 20_000.0;

pub struct IfeiPlugin;

impl Plugin for IfeiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ifei>()
            .add_message::<PressKey>()
            .add_systems(OnEnter(AppState::Flight), reset);
    }
}

/// A window of the IFEI drawn on the cockpit's atlas (`Elem::Ifei`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// Both engines' readings (`emd::draw_ifei`).
    Engine,
    /// The total and internal fuel, the bingo fuel.
    Fuel,
    /// The time of day and the elapsed time.
    Time,
}

impl Face {
    /// Its legend on the panel (the tooltip's title).
    pub fn label(self) -> &'static str {
        match self {
            Face::Engine => "IFEI",
            Face::Fuel => "FUEL",
            Face::Time => "TIME",
        }
    }
}

/// The IFEI's keys the game models (`Effect::Ifei`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// The bingo fuel up and down a step.
    Up,
    Down,
    /// The elapsed time: starts, stops and resets it.
    Et,
}

impl Key {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Up" => Some(Key::Up),
            "Down" => Some(Key::Down),
            "Et" => Some(Key::Et),
            _ => None,
        }
    }

    /// What it does (a tooltip id).
    pub fn tip(self) -> &'static str {
        match self {
            Key::Up => "tip-ifei-bingo-up",
            Key::Down => "tip-ifei-bingo-down",
            Key::Et => "tip-a10-clock-ctrl",
        }
    }

    /// Its legend (the tooltip's title).
    pub fn label(self) -> &'static str {
        match self {
            Key::Up => "IFEI UP",
            Key::Down => "IFEI DOWN",
            Key::Et => "IFEI ET",
        }
    }
}

/// Presses an IFEI key (scripts: `press=Ifei(Up)`).
#[derive(Message, Debug, Clone, Copy)]
pub struct PressKey(pub Key);

/// The IFEI's settings in this flight.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct Ifei {
    /// The bingo fuel set with the arrows (lbs; None: the aircraft's own).
    pub bingo: Option<f32>,
    timer: Timer,
}

impl Ifei {
    /// A press of a key at `now` (seconds of the game's clock); `bingo` the bingo fuel shown
    /// before it.
    pub fn press(&mut self, key: Key, now: f64, bingo: f32) {
        match key {
            Key::Up => self.bingo = Some((bingo + BINGO_STEP).min(BINGO_MOST)),
            Key::Down => self.bingo = Some((bingo - BINGO_STEP).max(0.0)),
            Key::Et => self.timer = self.timer.next(now),
        }
    }

    /// The elapsed time at `now` (seconds; None: at zero).
    pub fn elapsed(&self, now: f64) -> Option<f64> {
        (self.timer != Timer::Reset).then(|| self.timer.seconds(now))
    }
}

/// A new flight: the aircraft's own bingo fuel, the elapsed time at zero.
fn reset(mut ifei: ResMut<Ifei>) {
    *ifei = default();
}

/// Draws the fuel window in the box from `lo` to `hi` of `c`: the total (T) and internal (I)
/// fuel, the bingo fuel (lbs).
pub fn draw_fuel(c: &mut Canvas, lo: Vec2, hi: Vec2, total: f32, internal: f32, bingo: f32) {
    c.fill_rect(lo.x as i32, lo.y as i32, (hi.x - lo.x) as i32, (hi.y - lo.y) as i32, BLACK);
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    let at = |x: f32, y: f32| lo + Vec2::new(x * w, y * h);
    let small = h * 0.075;
    let fig = h * 0.19;
    let q = at(0.5, 0.06);
    stroke_text_at(c, q.x, q.y, "FUEL", small, 1.0, WHITE, Align::Centre);
    for (y, v, unit) in [(0.17, total, "T"), (0.42, internal, "I")] {
        let q = at(0.80, y);
        digits(c, q.x, q.y, fig, &(v.max(0.0).round() as i32).to_string(), WHITE);
        let u = at(0.90, y + 0.06);
        stroke_text_at(c, u.x, u.y, unit, small, 1.0, WHITE, Align::Centre);
    }
    let q = at(0.5, 0.68);
    stroke_text_at(c, q.x, q.y, "BINGO", small, 1.0, WHITE, Align::Centre);
    let q = at(0.80, 0.78);
    digits(c, q.x, q.y, fig * 0.9, &(bingo.max(0.0).round() as i32).to_string(), WHITE);
}

/// Draws the time window in the box from `lo` to `hi` of `c`: the time of day `day` (seconds
/// since midnight) as H:MM:SS over the elapsed time (blank colons at zero).
pub fn draw_time(c: &mut Canvas, lo: Vec2, hi: Vec2, day: f32, elapsed: Option<f64>) {
    c.fill_rect(lo.x as i32, lo.y as i32, (hi.x - lo.x) as i32, (hi.y - lo.y) as i32, BLACK);
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    let at = |x: f32, y: f32| lo + Vec2::new(x * w, y * h);
    let fig = h * 0.30;
    let q = at(0.90, 0.12);
    digits(c, q.x, q.y, fig, &hms(day.max(0.0) as u64 % 86_400), WHITE);
    let q = at(0.90, 0.58);
    let et = elapsed.map_or_else(|| "  :  :  ".to_string(), |s| hms(s as u64 % 360_000));
    digits(c, q.x, q.y, fig, &et, WHITE);
}

/// Seconds as H:MM:SS.
fn hms(s: u64) -> String {
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arrows step the bingo fuel from the one shown; ET counts, stops and resets.
    #[test]
    fn keys() {
        let mut ifei = Ifei::default();
        ifei.press(Key::Up, 0.0, 3000.0);
        assert_eq!(ifei.bingo, Some(3100.0));
        ifei.press(Key::Down, 0.0, 50.0);
        assert_eq!(ifei.bingo, Some(0.0));
        assert_eq!(ifei.elapsed(5.0), None);
        ifei.press(Key::Et, 10.0, 0.0);
        assert_eq!(ifei.elapsed(70.0), Some(60.0));
        ifei.press(Key::Et, 100.0, 0.0);
        assert_eq!(ifei.elapsed(500.0), Some(90.0));
        ifei.press(Key::Et, 600.0, 0.0);
        assert_eq!(ifei.elapsed(700.0), None);
        assert_eq!(hms(8 * 3600 + 45 * 60 + 3), "8:45:03");
    }

    /// The windows draw inside their boxes.
    #[test]
    fn the_windows_draw() {
        let mut c = Canvas::new(120, 100);
        draw_fuel(&mut c, Vec2::ZERO, Vec2::new(120.0, 60.0), 4660.0, 3440.0, 2000.0);
        draw_time(&mut c, Vec2::new(0.0, 60.0), Vec2::new(120.0, 100.0), 31_503.0, Some(65.0));
        assert!(c.px.iter().any(|&p| p == WHITE));
        assert!(c.px.iter().all(|&p| [0, BLACK, WHITE].contains(&p)));
    }

    /// Preview aid: `SM89_A6_PNG=<dir> cargo test --lib ifei::tests::preview -- --ignored`
    /// (the engine window, the fuel and time windows right of it).
    #[test]
    #[ignore]
    fn preview() {
        let mut c = Canvas::scaled(340, 220, 2);
        let e = crate::eng_page::Eng {
            engines: 2,
            core: [92.0, 93.0, 0.0, 0.0],
            temp: [801.0, 807.0, 0.0, 0.0],
            flow: 11_000.0,
            nozzle: [15.0, 15.0, 0.0, 0.0],
            oil: [120.0, 120.0, 0.0, 0.0],
            ..Default::default()
        };
        crate::emd::draw_ifei(&mut c, Vec2::ZERO, Vec2::new(200.0, 220.0), &e);
        draw_fuel(&mut c, Vec2::new(210.0, 0.0), Vec2::new(340.0, 120.0), 4660.0, 3440.0, 0.0);
        draw_time(&mut c, Vec2::new(210.0, 140.0), Vec2::new(340.0, 220.0), 31_503.0, None);
        let mut lut = [u32::from_le_bytes([60, 60, 60, 255]); 256];
        lut[BLACK as usize] = u32::from_le_bytes([0, 0, 0, 255]);
        lut[WHITE as usize] = u32::from_le_bytes([235, 235, 235, 255]);
        crate::intruder::dump_png(&c, &lut, "ifei");
    }
}
