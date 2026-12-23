//! The F-15E's up-front control (UFC; DCS F-15E guide p42-45), the pilot's over the MPCD and
//! the WSO's low on the right: six lines of liquid crystal (the first white on black, the
//! next three red on dark red, the radios' two in a pale frame), five buttons either side of
//! the upper five, and the keypad under them. Its pages: MENU 1 (the main one: low altitude
//! warning, steering, TACAN, autopilot, IFF, terrain following, the radios), MENU 2, DATA 1
//! and DATA 2 (the steerpoint's bearing, range, times, speeds, fuel), A/P (the autopilot's
//! modes). Each seat's is its own; what they show is the aircraft's.

use crate::canvas::Canvas;
use crate::cockpit3d::{PanelKey, PanelKeys, PanelOut};
use crate::font::{Align, stroke_text_at};
use crate::input::Action;
use crate::mfd::MfdCmd;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// A UFC control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Key {
    /// A function button beside the display's lines: 0..5 down the left, 5..10 down the
    /// right.
    Pb(u8),
    /// The keypad's figures.
    Digit(u8),
    GrecLeft,
    GrecRight,
    Mark,
    Ip,
    Dot,
    Shf,
    Ap,
    Clr,
    Dash,
    Data,
    Menu,
    EmisLmt,
}

/// Presses an F-15E UFC control (scripts: `press=StrikeEagle(Menu)`, `press=StrikeEagle(Pb(5))`).
#[derive(Message, Debug, Clone, Copy)]
pub struct PressKey(pub Key);

impl Key {
    /// A key by its name as written (`Menu`, `Digit(3)`, `Pb(5)`).
    pub fn parse(s: &str) -> Option<Key> {
        let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        Key::ALL.into_iter().chain([Key::Dash, Key::EmisLmt]).find(|k| format!("{k:?}") == s)
    }

    /// Every key (the keypad in its rows, then the function buttons).
    pub const ALL: [Key; 30] = [
        Key::GrecLeft,
        Key::Digit(1),
        Key::Digit(2),
        Key::Digit(3),
        Key::GrecRight,
        Key::Mark,
        Key::Digit(4),
        Key::Digit(5),
        Key::Digit(6),
        Key::Ip,
        Key::Dot,
        Key::Digit(7),
        Key::Digit(8),
        Key::Digit(9),
        Key::Shf,
        Key::Ap,
        Key::Clr,
        Key::Digit(0),
        Key::Data,
        Key::Menu,
        Key::Pb(0),
        Key::Pb(1),
        Key::Pb(2),
        Key::Pb(3),
        Key::Pb(4),
        Key::Pb(5),
        Key::Pb(6),
        Key::Pb(7),
        Key::Pb(8),
        Key::Pb(9),
    ];
}

impl PanelKey for Key {
    fn kind(self) -> &'static str {
        match self {
            Key::EmisLmt => "lamp",
            _ => "cap",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Key::Pb(_) => "",
            Key::Digit(d) => {
                ["-\n0", "A\n1", "N\n2", "B\n3", "W\n4", "M\n5", "E\n6", ":\n7", "S\n8", "C\n9"]
                    [d.min(9) as usize]
            }
            Key::GrecLeft | Key::GrecRight => "GREC\nC/M",
            Key::Mark => "MARK",
            Key::Ip => "I/P",
            Key::Dot => ".",
            Key::Shf => "SHF",
            Key::Ap => "A/P",
            Key::Clr => "CLR",
            Key::Dash => "-",
            Key::Data => "DATA",
            Key::Menu => "MENU",
            Key::EmisLmt => "EMIS\nLMT",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Key::Pb(_) => "tip-f15-ufc-pb",
            Key::Digit(_) | Key::Dot | Key::Dash => "tip-f15-ufc-digit",
            Key::GrecLeft | Key::GrecRight => "tip-f15-ufc-grec",
            Key::Mark => "tip-f15-ufc-mark",
            Key::Ip => "tip-f15-ufc-ip",
            Key::Shf => "tip-f15-ufc-shf",
            Key::Ap => "tip-f15-ufc-ap",
            Key::Clr => "tip-f15-ufc-clr",
            Key::Data => "tip-f15-ufc-data",
            Key::Menu => "tip-f15-ufc-menu",
            Key::EmisLmt => "tip-f15-ufc-emis",
        }
    }
}

/// The UFC's page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Menu1,
    Menu2,
    Data1,
    Data2,
    Autopilot,
}

/// A seat's UFC: its page, the scratchpad (keyed in, entered by a function button), the low
/// altitude warning's height, EMIS LMT.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Ufc {
    pub page: Page,
    pub scratch: String,
    pub law_ft: u32,
    pub emis: bool,
    pub shift: bool,
}

impl Default for Ufc {
    fn default() -> Self {
        Self { page: Page::Menu1, scratch: String::new(), law_ft: 250, emis: false, shift: false }
    }
}

/// The scratchpad's length at most.
const SCRATCH: usize = 8;

impl Ufc {
    fn type_char(&mut self, ch: char) {
        if self.scratch.len() < SCRATCH {
            self.scratch.push(ch);
        }
    }

    /// A function button on the page shown: what it does (the line's own setting, else a game
    /// action).
    fn pb(&mut self, n: u8) -> Option<PanelOut> {
        use Page::*;
        match (self.page, n) {
            // MENU 1: LAW takes the scratchpad's height; STR steps the steerpoint; A/P and TF
            // the autopilot (it follows the terrain on the F-15E).
            (Menu1, 0) => {
                if let Ok(ft) = self.scratch.parse::<u32>() {
                    self.law_ft = ft.min(9_990);
                }
                self.scratch.clear();
                None
            }
            (Menu1 | Data1 | Autopilot, 5) => Some(PanelOut::Action(Action::NextWaypoint)),
            (Menu1, 6) | (Menu1, 3) | (Autopilot, 0) => Some(PanelOut::Action(Action::Autopilot)),
            (Menu2, 2) => Some(PanelOut::Action(Action::Ils)),
            _ => None,
        }
    }
}

impl PanelKeys for Ufc {
    type Key = Key;

    fn press(&mut self, key: Key) -> Option<PanelOut> {
        match key {
            Key::Pb(n) => return self.pb(n),
            Key::Digit(d) => self.type_char((b'0' + d.min(9)) as char),
            Key::Dot => self.type_char('.'),
            Key::Dash => self.type_char('-'),
            Key::Clr => {
                if self.scratch.is_empty() {
                    self.page = Page::Menu1;
                } else {
                    self.scratch.clear();
                }
            }
            Key::Menu => {
                self.page = if self.page == Page::Menu1 { Page::Menu2 } else { Page::Menu1 }
            }
            Key::Data => {
                self.page = if self.page == Page::Data1 { Page::Data2 } else { Page::Data1 }
            }
            Key::Ap => self.page = Page::Autopilot,
            Key::Shf => self.shift = !self.shift,
            Key::EmisLmt => {
                self.emis = !self.emis;
                return Some(PanelOut::Mfd(MfdCmd::RadarStandby));
            }
            Key::GrecLeft | Key::GrecRight | Key::Mark | Key::Ip => {}
        }
        None
    }

    fn latched(&self, key: Key) -> bool {
        match key {
            Key::EmisLmt => self.emis,
            Key::Shf => self.shift,
            _ => false,
        }
    }

    fn position(&self, _key: Key) -> Option<(u8, u8)> {
        None
    }
}

/// What the UFC shows of the aircraft.
#[derive(Debug, Clone, Default)]
pub struct UfcData {
    /// The steerpoint (0-based), its bearing (deg), range (nm), and the time to it (s) and the
    /// time of day there.
    pub steer: Option<usize>,
    pub bearing: Option<f32>,
    pub range_nm: Option<f32>,
    pub ete: Option<f32>,
    pub eta: Option<f32>,
    /// Seconds into the day.
    pub time: f32,
    pub autopilot: bool,
    pub terrain_following: bool,
    pub hold_ft: f32,
    pub ils: bool,
    /// True airspeed and ground speed (knots), the radar altitude (ft), the fuel (lbs).
    pub tas: f32,
    pub gs: f32,
    pub radar_alt_ft: f32,
    pub fuel: f32,
}

fn hms(t: f32) -> String {
    let (h, m, s) = crate::mfd::hms(t);
    format!("{h:02}:{m:02}:{s:02}")
}

/// The page's five lines (left and right halves) and the bottom line's channels.
fn lines(u: &Ufc, d: &UfcData) -> [(String, String); 4] {
    let s = |x: &str| x.to_string();
    let steer = d.steer.map_or(s("STR -"), |i| format!("STR {}A", i + 1));
    let opt = |v: Option<f32>, f: fn(f32) -> String| v.map_or(s("---"), f);
    match u.page {
        Page::Menu1 => [
            (format!("LAW {}'", u.law_ft), steer),
            (
                s("TCN OFF"),
                if d.terrain_following {
                    s("A/P TF")
                } else if d.autopilot {
                    s("A/P ALT")
                } else {
                    s("A/P OFF")
                },
            ),
            (s("IFF OFF"), s("AAI/EID")),
            (if d.terrain_following { s("TF 200'") } else { s("TF OFF") }, s("N-F NORM")),
        ],
        Page::Menu2 => [
            (s("JTIDS"), String::new()),
            (s("GCWS ON"), s("UPDT MENU")),
            (if d.ils { s("ILS ON") } else { s("ILS OFF") }, s("BE 0")),
            (s("PP-EGI"), s("4EGI* 27'")),
        ],
        Page::Data1 => [
            (
                format!(
                    "{}/{}",
                    opt(d.bearing, |b| format!("{:03}", b.round() as i32 % 360)),
                    opt(d.range_nm, |r| format!("{r:.1}"))
                ),
                steer,
            ),
            (format!("ETA {}", opt(d.eta, hms)), format!("R {}'", d.radar_alt_ft.round() as i32)),
            (format!("T {}", d.tas.round() as i32), format!("TIME {}", hms(d.time))),
            (format!("G {}", d.gs.round() as i32), s("WIND ---")),
        ],
        Page::Data2 => [
            (d.steer.map_or(s("SP -"), |i| format!("SP {}A", i + 1)), format!("{:.0} LBS", d.fuel)),
            (format!("G {}", d.gs.round() as i32), format!("ETE {}", opt(d.ete, hms))),
            (s("CG OFF"), format!("{:.0} LBS", d.fuel)),
            (s("GC OFF"), s("TOA 00:00:00")),
        ],
        Page::Autopilot => [
            (if d.autopilot { s("*ALT HOLD") } else { s("ALT HOLD") }, steer),
            (s("ATT HOLD"), s("HDG SEL")),
            (if d.terrain_following { s("*TF CPL") } else { s("TF CPL") }, s("STEER")),
            (format!("ALT {}", d.hold_ft.round() as i32), String::new()),
        ],
    }
}

/// The page as text for a ViperAce ICP's display (`viper::mirror`): its four lines over the
/// scratchpad while something is keyed in, else the radios.
pub fn page(u: &Ufc, d: &UfcData) -> crate::viper::ded::Ded {
    use crate::viper::ded::COLS;
    let mut ded = crate::viper::ded::Ded::default();
    for (i, (left, right)) in lines(u, d).iter().enumerate() {
        ded.put(i, 0, left);
        ded.right(i, COLS, right);
    }
    if u.scratch.is_empty() {
        ded.put(4, 0, RADIOS.0);
        ded.right(4, COLS, RADIOS.1);
    } else {
        ded.put(4, 0, CHANNELS.0);
        ded.centre(4, &u.scratch);
        ded.right(4, COLS, CHANNELS.1);
    }
    ded
}

/// The radios' lines: the frequencies, the channels.
const RADIOS: (&str, &str) = ("*U26 1000", "U 133000*");
const CHANNELS: (&str, &str) = ("20", "GV");

// The display's colours (the palette's: the same at every time of day).
const BLACK: u8 = 5;
const RED: u8 = 13;
const WHITE: u8 = 15;
const DEEP_RED: u8 = 16;
const AMBER: u8 = 18;

/// Draws the UFC's display on all of `c`: six strips, the upper five beside the buttons.
pub fn draw(c: &mut Canvas, u: &Ufc, d: &UfcData) {
    c.clear(BLACK);
    let (w, h) = (c.w as f32, c.h as f32);
    let row = h / 6.0;
    let glyph = row * 0.50;
    let pad = w * 0.035;
    let body = lines(u, d);
    for i in 0..6 {
        let y0 = i as f32 * row;
        let (bg, ink) = match i {
            1..=3 => (DEEP_RED, RED),
            _ => (BLACK, WHITE),
        };
        c.fill_rect(
            (pad * 0.5) as i32,
            (y0 + row * 0.08) as i32,
            (w - pad) as i32,
            (row * 0.84) as i32,
            bg,
        );
        // The radios' lines framed.
        if i >= 4 {
            c.frame(
                Vec2::new(pad * 0.35, y0 + row * 0.04),
                Vec2::new(w - pad * 0.35, y0 + row * 0.96),
                1.2,
                AMBER,
            );
        }
        let mid = y0 + row / 2.0;
        let (left, right) = match i {
            0..=3 => body[i].clone(),
            4 => (RADIOS.0.to_string(), RADIOS.1.to_string()),
            _ => (CHANNELS.0.to_string(), CHANNELS.1.to_string()),
        };
        // (The radios' frequencies are long: smaller.)
        let g = if i == 4 { glyph * 0.84 } else { glyph };
        stroke_text_at(c, pad, mid, &left, g, (g * 0.13).max(1.0), ink, Align::Left);
        stroke_text_at(c, w - pad, mid, &right, g, (g * 0.13).max(1.0), ink, Align::Right);
        // The scratchpad in the bottom line's middle.
        if i == 5 && !u.scratch.is_empty() {
            stroke_text_at(
                c,
                w / 2.0,
                mid,
                &u.scratch,
                glyph,
                (glyph * 0.13).max(1.0),
                WHITE,
                Align::Centre,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keyed-in figures go to LAW by its button; CLR clears, MENU and DATA flip the pages,
    /// EMIS LMT stands the radar by.
    #[test]
    fn the_keypad_and_the_pages() {
        let mut u = Ufc::default();
        for d in [3, 0, 0] {
            u.press(Key::Digit(d));
        }
        assert_eq!(u.scratch, "300");
        assert_eq!(u.press(Key::Pb(0)), None);
        assert_eq!((u.law_ft, u.scratch.as_str()), (300, ""));
        assert_eq!(u.press(Key::Pb(5)), Some(PanelOut::Action(Action::NextWaypoint)));
        u.press(Key::Menu);
        assert_eq!(u.page, Page::Menu2);
        u.press(Key::Data);
        assert_eq!(u.page, Page::Data1);
        u.press(Key::Data);
        assert_eq!(u.page, Page::Data2);
        u.press(Key::Clr);
        assert_eq!(u.page, Page::Menu1);
        assert_eq!(u.press(Key::EmisLmt), Some(PanelOut::Mfd(MfdCmd::RadarStandby)));
        assert!(u.latched(Key::EmisLmt));
        for k in Key::ALL.into_iter().chain([Key::Dot, Key::Dash, Key::EmisLmt]) {
            assert!(!k.tip().is_empty());
        }
    }

    /// The page as text: the scratchpad takes the radios' line while keyed in.
    #[test]
    fn text_page() {
        let mut u = Ufc::default();
        let d = UfcData { steer: Some(1), autopilot: true, ..Default::default() };
        let p = page(&u, &d);
        assert_eq!(p.line(0), "LAW 250'          STR 2A");
        assert_eq!(p.line(1), "TCN OFF          A/P ALT");
        assert_eq!(p.line(4), "*U26 1000      U 133000*");
        u.scratch = "1500".into();
        assert_eq!(page(&u, &d).line(4), "20        1500        GV");
    }

    /// Preview aid: `SM89_A6_PNG=<dir> cargo test --lib strike_eagle::ufc::tests::preview --
    /// --ignored`.
    #[test]
    #[ignore]
    fn preview() {
        let mut c = Canvas::scaled(240, 150, 2);
        let mut u = Ufc::default();
        u.scratch = "1500".into();
        let d = UfcData { steer: Some(0), autopilot: true, ..Default::default() };
        draw(&mut c, &u, &d);
        let mut lut = [u32::from_le_bytes([0, 0, 0, 255]); 256];
        lut[BLACK as usize] = u32::from_le_bytes([12, 8, 8, 255]);
        lut[WHITE as usize] = u32::from_le_bytes([235, 225, 220, 255]);
        lut[RED as usize] = u32::from_le_bytes([240, 70, 50, 255]);
        lut[DEEP_RED as usize] = u32::from_le_bytes([70, 12, 10, 255]);
        lut[AMBER as usize] = u32::from_le_bytes([200, 150, 140, 255]);
        crate::intruder::dump_png(&c, &lut, "ufc");
    }
}
