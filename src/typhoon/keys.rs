//! The Typhoon's keys: square (or oblong) keys, each with a two-line dot-matrix legend of up
//! to eight characters a line and a row of dots above the first line, between the lines and
//! under the second one for its bars (`Legend`). They are the MHDDs' bezel keys, whose legends
//! the page puts there instead of on the screen (`mhdd_keys`), and the keys round the panel:
//! the HUD's control panel, the up-front display's, the keypad, the autopilot's and the
//! glare shield's, the master modes' and the helmet's and flaps' by the standby attitude
//! display (`Key`). The small dot-matrix displays are drawn the same way (the radios', the
//! altimeter setting's, the countermeasures' counts, the TACAN channel's), and the dedicated
//! warning panel's captions with the same dots in red (`draw_dwp`).
//!
//! An MHDD has seventeen keys where the game's displays have twenty bezel buttons: five along
//! the bottom (the formats' row, slots 5..10) and six down each side. The page's buttons go on
//! the side keys in their order down the screen's edge: the left column takes the top row's
//! first three and the left edge's, the right column the top row's last two and the right
//! edge's; a readout (the range between RNG- and RNG+) goes on the second line of the key
//! before it, under its function. The stores page's selective jettison has the stations down
//! both sides, WPN and JETT along the bottom.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::input::Action;
use crate::mfd::{MfdSide, MfdState, OsbFn, osb};
use crate::panel::{LAMP_COUNT, LampId};

/// Keys on an MHDD: six down each side, five along the bottom.
pub const MHDD_KEYS: u8 = 17;
const SIDE_KEYS: usize = 6;
/// Characters on a line of a key.
pub const CHARS: usize = 8;

/// Dot colours (palette): the key's black face, its dots unlit (barely there) and lit, the
/// warning panel's lit captions (orange red).
const FACE: u8 = 5;
const DOT_OFF: u8 = 38;
const DOT_ON: u8 = 10;
const DOT_WARN: u8 = 90;
/// Printed legends' white.
const WHITE: u8 = 15;
/// The fewest characters a key's grid is laid out for: a short legend's dots as big as a
/// four-character one's.
const MIN_CHARS: usize = 4;

/// A key of the Typhoon's cockpit (`Effect::Typhoon`, `Elem::Typhoon`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// An MHDD's key: the display (left, centre (`Third`), right) and the key: 0..6 down its
    /// left side, 6..12 down its right side, 12..17 along the bottom, left to right.
    Mhdd(MfdSide, u8),
    /// The HUD's control panel under the combiner, left to right: LOCK/VV, GS/M, DCLT,
    /// BARO/RAD, FLIR.
    Hud(u8),
    /// The up-front display's: 0..3 down its left side (TWS/VS, MKR/LOC, AGE/AUTO), 3..6 down
    /// its right (DCLT/NOR+, SCAN/AUTO, PPI/B-SP).
    Ufd(u8),
    /// The keypad on the left: four to a row (A B C D, E 1 2 3, up 4 5 6, down 7 8 9,
    /// CLR - 0 ENT).
    Pad(u8),
    /// The glare shield's grid, four to a row: the radar warning receiver's (PRI, MAN, H OFF,
    /// SYS, LINK, TST, SRCH, ALT) and the countermeasures' (CHFF, FLRE, PROG, MODE).
    Rwr(u8),
    /// The autopilot's keys on their slant: AP/AT (the autopilot), HDG, TRK, ALT, DTR.
    ApAt,
    Hdg,
    Trk,
    Alt,
    Dtr,
    /// The autopilot's modes over the grid, and the night vision goggles' key beside them.
    Clm,
    Atk,
    App,
    Nvg,
    /// The rest of the glare shield's: the data link, navigation, the identification and
    /// transponder, the radios, the defensive aids and MISC.
    Mids,
    Nav,
    Aids,
    Nis,
    Int,
    Xpdr,
    As,
    Xmit,
    Rad1,
    Rad2,
    Das,
    Misc,
    /// Right of the standby attitude display: the master modes air-to-air and air-to-ground
    /// (NAV is on the glare shield), the helmet-mounted display's mode and the flaps.
    Aa,
    Ag,
    Hmd,
    Flap,
    /// Displays, not keys: the radios' over the keypad, the altimeter setting's and the
    /// countermeasures' counts beside it; on the panel right of the right MHDD the TACAN
    /// channel's, the data link's nets (MIDS NET) and the identification's three tall columns
    /// (`Ident`: NIS, IFF, XPDR); the dedicated warning panel on the right console.
    Radio,
    Baro,
    Cmc,
    Tacan,
    MidsNet,
    Ident(u8),
    Dwp,
}

/// Characters to a line of the identification panel's columns: their legends' (XPDR); the
/// windows' first character in the second place, wider codes running on to the right.
const IDENT_CHARS: usize = 4;
const IDENT_FIRST: usize = 1;
/// The identification panel's columns: the legend printed over each, the codes and modes down
/// its window (one character wide but where a code needs more), the state in its foot.
const IDENT: [(&str, [&str; 5], &str); 3] = [
    ("NIS", ["3", "9", "+", "0", "9"], "MAN"),
    ("IFF", ["2", "6", "A3", "B6", "X"], "SBY"),
    ("XPDR", ["1", "2", "D A", "0SC", ""], "ALT"),
];

const PAD: [&str; 20] = [
    "A", "B", "C", "D", "E", "1", "2", "3", "↑", "4", "5", "6", "↓", "7", "8", "9", "CLR", "", "0",
    "ENT",
];
const HUD: [[&str; 2]; 5] =
    [["LOCK", "VV"], ["GS", "M"], ["DCLT", ""], ["BARO", "RAD"], ["FLIR", ""]];
const UFD: [[&str; 2]; 6] = [
    ["TWS", "VS"],
    ["MKR", "LOC"],
    ["AGE", "AUTO"],
    ["DCLT", "NOR+"],
    ["SCAN", "AUTO"],
    ["PPI", "B-SP"],
];
/// The dedicated warning panel's captions, down its left column then its right, and the
/// warnings that light them (None: never lit in the game).
pub const DWP: [(&str, Option<LampId>); 16] = [
    ("ENG", Some(LampId::Eng)),
    ("FIRE", Some(LampId::Fire)),
    ("FUEL", Some(LampId::Fuel)),
    ("FUEL LOW", Some(LampId::LowFuel)),
    ("HYD", None),
    ("OXY", None),
    ("CANOPY", None),
    ("GPWS", None),
    ("AVS", Some(LampId::Av)),
    ("WPN SYS", Some(LampId::Fc)),
    ("DASS", Some(LampId::Jam)),
    ("A BRAKE", Some(LampId::Brake)),
    ("LOW SPD", Some(LampId::Stall)),
    ("NWS", None),
    ("BRK FAIL", None),
    ("CSG", None),
];
const RWR: [[&str; 2]; 12] = [
    ["RWR", "PRI"],
    ["RWR", "MAN"],
    ["RWR", "H OFF"],
    ["RWR", "SYS"],
    ["RWR", "LINK"],
    ["RWR", "TST"],
    ["RWR", "SRCH"],
    ["RWR", "ALT"],
    ["CM", "CHFF"],
    ["CM", "FLRE"],
    ["CM", "PROG"],
    ["CM", "MODE"],
];

impl Key {
    /// Every key but the MHDDs'.
    pub fn panel() -> Vec<Key> {
        use Key::*;
        let mut v: Vec<Key> = (0..5).map(Hud).chain((0..6).map(Ufd)).collect();
        v.extend((0..20).map(Pad));
        v.extend((0..12).map(Rwr));
        v.extend([
            ApAt, Hdg, Trk, Alt, Dtr, Clm, Atk, App, Nvg, Mids, Nav, Aids, Nis, Int, Xpdr, As,
            Xmit, Rad1, Rad2, Das, Misc, Aa, Ag, Hmd, Flap,
        ]);
        v.extend([Radio, Baro, Cmc, Tacan, MidsNet]);
        v.extend((0..IDENT.len() as u8).map(Ident));
        v.push(Dwp);
        v
    }

    /// Parses its `Debug` text (`Mhdd(Left, 3)`, `Hud(2)`, `ApAt`; `Mhdd(Left:3)` too).
    pub fn parse(s: &str) -> Option<Key> {
        use Key::*;
        let s = s.trim();
        if let Some(args) = s.strip_prefix("Mhdd(").and_then(|r| r.strip_suffix(')')) {
            // (`Mhdd(Left, 3)`, or `Mhdd(Left:3)` in a script, whose steps a comma ends.)
            let (side, n) = args.split_once([',', ':'])?;
            let side = match side.trim() {
                "Left" => MfdSide::Left,
                "Right" => MfdSide::Right,
                "Third" => MfdSide::Third,
                _ => return None,
            };
            let n: u8 = n.trim().parse().ok()?;
            return (n < MHDD_KEYS).then_some(Mhdd(side, n));
        }
        if let Some((name, n)) = s.split_once('(') {
            let n: u8 = n.strip_suffix(')')?.trim().parse().ok()?;
            let (key, count) = match name {
                "Hud" => (Hud(n), HUD.len()),
                "Ufd" => (Ufd(n), UFD.len()),
                "Pad" => (Pad(n), PAD.len()),
                "Rwr" => (Rwr(n), RWR.len()),
                "Ident" => (Ident(n), IDENT.len()),
                _ => return None,
            };
            return ((n as usize) < count).then_some(key);
        }
        Key::panel().into_iter().find(|k| format!("{k:?}") == s)
    }

    /// Its name in the cockpit's survey (`tools/models/typhoon_source.py`: `key_<name>`).
    pub fn survey(self) -> String {
        use Key::*;
        match self {
            Mhdd(side, k) => {
                let d = match side {
                    MfdSide::Left => "l",
                    MfdSide::Third => "c",
                    _ => "r",
                };
                format!("mhdd_{d}_{k}")
            }
            Hud(k) => format!("hud_{k}"),
            // (The survey's are numbered down the right side first.)
            Ufd(k) => format!("ufd_{}", if k < 3 { k + 3 } else { k - 3 }),
            // (The picture has the keypad on its side: numbered down its columns.)
            Pad(k) => format!("pad_{}", (k % 4) * 5 + k / 4),
            Rwr(k) => format!("rwr_{k}"),
            Tacan => "tac_disp".to_string(),
            MidsNet => "tac_win".to_string(),
            Ident(k) => format!("tac_s{}", k + 1),
            k => format!("{k:?}").to_lowercase(),
        }
    }

    /// A panel key's legend (its two lines; the MHDDs' are the page's, `mhdd_keys`).
    pub fn lines(self) -> [&'static str; 2] {
        use Key::*;
        match self {
            Mhdd(..) => ["", ""],
            Hud(k) => HUD[k as usize % HUD.len()],
            Ufd(k) => UFD[k as usize % UFD.len()],
            Pad(k) => [PAD[k as usize % PAD.len()], ""],
            Rwr(k) => RWR[k as usize % RWR.len()],
            ApAt => ["AP", "AT"],
            Hdg => ["HDG", ""],
            Trk => ["TRK", ""],
            Alt => ["ALT", ""],
            Dtr => ["DTR", ""],
            Clm => ["CLM", ""],
            Atk => ["ATK", ""],
            App => ["APP", ""],
            Nvg => ["NVG", ""],
            Mids => ["MIDS", ""],
            Nav => ["NAV", ""],
            Aids => ["AIDS", ""],
            Nis => ["NIS", ""],
            Int => ["INT", ""],
            Xpdr => ["XPDR", ""],
            As => ["A/S", ""],
            Xmit => ["XMIT", ""],
            Rad1 => ["RAD1", ""],
            Rad2 => ["RAD2", ""],
            Das => ["DAS", ""],
            Misc => ["MISC", ""],
            Aa => ["A/A", ""],
            Ag => ["A/G", ""],
            Hmd => ["HMD", ""],
            Flap => ["FLAP", ""],
            Radio => ["RADIOS", ""],
            Baro => ["BARO", "SETTING"],
            Cmc => ["CHAFF", "FLARES"],
            Tacan => ["TACAN", ""],
            MidsNet => ["MIDS", "NET"],
            Ident(k) => [IDENT[k as usize % IDENT.len()].0, ""],
            Dwp => ["WARNING", "PANEL"],
        }
    }

    /// Its legend on one line (a tooltip's title).
    pub fn label(self) -> String {
        let [a, b] = self.lines();
        if b.is_empty() { a.to_string() } else { format!("{a} {b}") }
    }

    /// What a panel key does: the autopilot (AP/AT, ALT), the approach (APP), the master modes
    /// (NAV, A/A, A/G), the helmet's display (HMD), the flaps (FLAP), the goggles (NVG), the
    /// identification (NIS), the radios (XMIT, RAD1, RAD2), the defensive aids' jammer (DAS),
    /// the flight menu (MISC), the HUD's declutter (DCLT) and the pod's infrared (FLIR), the
    /// radar warning receiver's priority, the chaff and the flares.
    /// None: a key the game has no use for (its legend shows all the same).
    pub fn action(self) -> Option<Action> {
        use Key::*;
        Some(match self {
            ApAt | Alt => Action::Autopilot,
            App => Action::Ils,
            Nvg => Action::Nvg,
            Nav => Action::HudNav,
            Nis => Action::Iff,
            Xmit | Rad1 | Rad2 => Action::RadioMenu,
            Das => Action::Ecm,
            Misc => Action::Menu,
            Hud(2) | Ufd(3) => Action::HudDeclutter,
            Hud(4) => Action::Flir,
            Rwr(0) => Action::RwrPriority,
            Rwr(8) => Action::Chaff,
            Rwr(9) => Action::Flare,
            Aa => Action::HudAir,
            Ag => Action::HudGnd,
            Hmd => Action::HmdMode,
            Flap => Action::Flaps,
            _ => return None,
        })
    }
}

/// What lights a panel key's bars and what the small displays show: the autopilot engaged, the
/// jammer on, the HUD decluttered, the goggles on, the panel's lamps (the helmet's, the flaps', the warnings),
/// the countermeasures left.
#[derive(Debug, Clone, Copy)]
pub struct Status {
    pub autopilot: bool,
    pub ecm: bool,
    pub declutter: bool,
    pub nvg: bool,
    pub lamps: [bool; LAMP_COUNT],
    pub chaff: u32,
    pub flares: u32,
}

impl Default for Status {
    fn default() -> Self {
        Status {
            autopilot: false,
            ecm: false,
            declutter: false,
            nvg: false,
            lamps: [false; LAMP_COUNT],
            chaff: 0,
            flares: 0,
        }
    }
}

/// A key's legend: its two lines and its bars (above the first line, between the lines, under
/// the second).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Legend {
    /// Its lines: a key's first two; a small display's up to three.
    pub lines: [String; 3],
    pub bars: [bool; 3],
    /// A small display's text, not a key's: no rows for the bars, the lines as big as fit.
    pub display: bool,
}

impl Legend {
    /// A legend of `text` (a page's label: split onto two lines at a line break, else at a
    /// space or a slash when it is longer than a line), its bars round it when `lit` (selected
    /// or on).
    pub fn of(text: &str, lit: bool) -> Legend {
        let text = text.trim();
        let (a, b) = if let Some((a, b)) = text.split_once('\n') {
            (a, b)
        } else if text.chars().count() > CHARS {
            text.split_once(' ').or_else(|| text.split_once('/')).unwrap_or((text, ""))
        } else {
            (text, "")
        };
        Legend { lines: [line(a), line(b), String::new()], bars: [lit, false, lit], display: false }
    }

    /// Two lines as they are.
    pub fn two(a: &str, b: &str, lit: bool) -> Legend {
        Legend { lines: [line(a), line(b), String::new()], bars: [lit, false, lit], display: false }
    }

    /// A small display's lines (`display`; empty ones left out).
    pub fn shown(lines: [&str; 3]) -> Legend {
        Legend { lines: lines.map(line), bars: [false; 3], display: true }
    }
}

/// A line's characters: upper case, at most `CHARS`.
fn line(s: &str) -> String {
    s.trim().to_uppercase().chars().take(CHARS).collect()
}

/// A panel key's legend now (the MHDDs' are `mhdd_keys`').
pub fn panel_legend(key: Key, s: &MfdState, st: Status) -> Legend {
    use Key::*;
    let lit = match key {
        ApAt | Alt => st.autopilot,
        App => s.ils,
        Nav => !s.air && !s.ground,
        Nis => s.iff_asking,
        Das => st.ecm,
        Hud(2) | Ufd(3) => st.declutter,
        Hud(4) => s.flir,
        Nvg => st.nvg,
        Aa => s.air,
        Ag => s.ground,
        Hmd => st.lamps[LampId::Hmd as usize],
        Flap => st.lamps[LampId::Flaps as usize],
        _ => false,
    };
    match key {
        // (The radios' channels: the engine panel's; the identification's modes.)
        Radio => Legend::shown(["UHF   16", "VHF    1", "M1 3 C12"]),
        Baro => Legend::shown(["1013", "", ""]),
        Cmc => Legend::shown([&format!("C {:03}", st.chaff), &format!("F {:03}", st.flares), ""]),
        Tacan => Legend::shown(["051X", "", ""]),
        MidsNet => Legend::shown(["21-X", "12-X", "39-Y"]),
        _ => {
            let [a, b] = key.lines();
            Legend::two(a, b, lit)
        }
    }
}

/// The legends and slots of a page's buttons among `slots` (those with a label), in order: a
/// readout on the second line of the key before it, under its function.
fn entries(side: MfdSide, s: &MfdState, slots: &[u8]) -> Vec<(Legend, Option<u8>)> {
    let mut keys: Vec<(Legend, Option<u8>)> = Vec::new();
    for &slot in slots {
        let Some((label, f, lit)) = osb(side, slot, s) else { continue };
        if label.is_empty() {
            continue;
        }
        if matches!(f, OsbFn::Readout)
            && let Some(last) = keys.last_mut()
            && last.0.lines[1].is_empty()
            && last.1.is_some()
        {
            last.0.lines[1] = line(label);
            continue;
        }
        let slot = (!matches!(f, OsbFn::Readout)).then_some(slot);
        keys.push((Legend::of(label, lit), slot));
    }
    keys
}

const LEFT_SLOTS: [u8; 8] = [0, 1, 2, 10, 11, 12, 13, 14];
const RIGHT_SLOTS: [u8; 7] = [3, 4, 15, 16, 17, 18, 19];

/// An MHDD's keys on its page, untruncated: down the left side, down the right side, along
/// the bottom. The formats' row along the bottom; but on the stores page's selective
/// jettison the stations go down both sides and WPN, JETT and the stations past twelve along
/// the bottom (with all thirteen stations loaded there are fifteen keys).
type Columns = [Vec<(Legend, Option<u8>)>; 3];

fn columns(side: MfdSide, s: &MfdState) -> Columns {
    let av = &s.av;
    if av.sms_jett && av.format(side) == crate::avionics::Format::Sms && av.menu(side).is_none() {
        let all = entries(side, s, &[0, 1, 2, 3, 4, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]);
        let (funcs, stations): (Vec<_>, Vec<_>) =
            all.into_iter().partition(|(_, slot)| matches!(slot, Some(0 | 4)));
        let mut stations = stations.into_iter();
        let left: Vec<_> = stations.by_ref().take(SIDE_KEYS).collect();
        let right: Vec<_> = stations.by_ref().take(SIDE_KEYS).collect();
        let bottom: Vec<_> = funcs.into_iter().chain(stations).collect();
        return [left, right, bottom];
    }
    let bottom = (5..10u8)
        .map(|slot| {
            let legend =
                osb(side, slot, s).map_or_else(Legend::default, |(l, _, lit)| Legend::of(l, lit));
            (legend, Some(slot))
        })
        .collect();
    [entries(side, s, &LEFT_SLOTS), entries(side, s, &RIGHT_SLOTS), bottom]
}

/// An MHDD's seventeen keys on its page now: each key's legend and the bezel slot it presses
/// (None: a readout only, or nothing on it).
pub fn mhdd_keys(side: MfdSide, s: &MfdState) -> [(Legend, Option<u8>); MHDD_KEYS as usize] {
    let mut out: [(Legend, Option<u8>); MHDD_KEYS as usize] = Default::default();
    let [left, right, bottom] = columns(side, s);
    for (base, col, n) in
        [(0, left, SIDE_KEYS), (SIDE_KEYS, right, SIDE_KEYS), (2 * SIDE_KEYS, bottom, 5)]
    {
        for (k, key) in col.into_iter().take(n).enumerate() {
            out[base + k] = key;
        }
    }
    out
}

/// The page's buttons that find no key on an MHDD: the packing test's measure.
#[cfg(test)]
pub fn overflow(side: MfdSide, s: &MfdState) -> usize {
    let [left, right, bottom] = columns(side, s);
    left.len().saturating_sub(SIDE_KEYS)
        + right.len().saturating_sub(SIDE_KEYS)
        + bottom.len().saturating_sub(5)
}

/// What a key press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Action(Action),
    /// An MHDD's bezel button (`Effect::Osb`).
    Osb(MfdSide, u8),
}

/// A key pressed now (None: nothing on it).
pub fn press(key: Key, s: &MfdState) -> Option<Press> {
    match key {
        Key::Mhdd(side, k) => {
            let slot = mhdd_keys(side, s).get(k as usize)?.1?;
            Some(Press::Osb(side, slot))
        }
        k => k.action().map(Press::Action),
    }
}

/// The dot rows of a key: a bar's, a line's seven, a bar's, a line's seven, a bar's, a dot's
/// gap between each.
const ROWS: usize = 1 + 1 + 7 + 1 + 1 + 1 + 7 + 1 + 1;
const LINE_ROWS: [usize; 2] = [2, 12];
const BAR_ROWS: [usize; 3] = [0, 10, 20];

/// The dots of a key's face (`chars` characters to a line): its columns, its rows and true
/// where lit. A small display's (`Legend::display`) has no bar rows: its lines a dot apart, a
/// dot over and under them.
fn dots(legend: &Legend, chars: usize) -> (usize, usize, Vec<bool>) {
    let cols = chars * 6 - 1;
    if legend.display {
        let lines: Vec<&String> = legend.lines.iter().filter(|l| !l.is_empty()).collect();
        let rows = 1 + lines.len().max(1) * 8;
        let mut px = vec![false; cols * rows];
        for (k, text) in lines.into_iter().enumerate() {
            put_line(&mut px, cols, 1 + k * 8, text, chars);
        }
        return (cols, rows, px);
    }
    let mut px = vec![false; cols * ROWS];
    for (k, on) in legend.bars.iter().enumerate() {
        if *on {
            for x in 0..cols {
                px[BAR_ROWS[k] * cols + x] = true;
            }
        }
    }
    // A single line in the middle; else each on its own.
    let lines: Vec<(usize, &String)> = if legend.lines[1].is_empty() {
        vec![(ROWS / 2 - 3, &legend.lines[0])]
    } else if legend.lines[0].is_empty() {
        vec![(LINE_ROWS[1], &legend.lines[1])]
    } else {
        vec![(LINE_ROWS[0], &legend.lines[0]), (LINE_ROWS[1], &legend.lines[1])]
    };
    for (top, text) in lines {
        put_line(&mut px, cols, top, text, chars);
    }
    (cols, ROWS, px)
}

/// Lights a line's characters (at most `chars`, centred) in the dots `px`, `cols` wide, its
/// top row `top`.
fn put_line(px: &mut [bool], cols: usize, top: usize, text: &str, chars: usize) {
    let n = text.chars().count().min(chars);
    let left = (cols + 1 - n * 6) / 2;
    for (i, ch) in text.chars().take(chars).enumerate() {
        put_glyph(px, cols, top, left + i * 6, ch);
    }
}

/// Lights a character's dots in `px` (`cols` wide), its top left dot at (`left`, `top`).
fn put_glyph(px: &mut [bool], cols: usize, top: usize, left: usize, ch: char) {
    for (y, row) in glyph(ch).iter().enumerate() {
        for x in 0..5 {
            if row & (0x10 >> x) != 0 && left + x < cols {
                px[(top + y) * cols + left + x] = true;
            }
        }
    }
}

/// Characters to a line a key's grid is laid out for: its legend's longest line, at least
/// `MIN_CHARS` (the dots are as big as the key's height lets a four-character legend have
/// them), at most `CHARS`.
pub fn chars_for(legend: &Legend) -> usize {
    let longest = legend.lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    longest.clamp(MIN_CHARS, CHARS)
}

/// A dot grid filling a face of `w` x `h` texels: its pitch (texels), its columns and rows,
/// where its first dot is and the dots' size. The grid of `cols` x `rows` fits with half a dot
/// round it; then as many dots as fit go across and down the whole face. A pitch of three
/// texels or more is a whole number of them, so the dots are crisp and even.
fn grid(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    cols: usize,
    rows: usize,
) -> (f32, i32, i32, f32, f32, i32) {
    let mut pitch = (w as f32 / (cols as f32 + 1.0)).min(h as f32 / (rows as f32 + 1.0));
    if pitch >= 3.0 {
        pitch = pitch.floor();
    }
    let gx = ((w as f32 / pitch).floor() as i32).max(cols as i32);
    let gy = ((h as f32 / pitch).floor() as i32).max(rows as i32);
    let x0 = x as f32 + (w as f32 - pitch * gx as f32) / 2.0 + pitch * 0.1;
    let y0 = y as f32 + (h as f32 - pitch * gy as f32) / 2.0 + pitch * 0.1;
    let size = (pitch * 0.8).round().max(1.0) as i32;
    (pitch, gx, gy, x0, y0, size)
}

/// Fills the face `r` of `c` with a dot grid (`grid`), the dots `px` (`cols` x `rows`, in its
/// middle) lit in `lit`, the rest barely there.
fn fill_dots(c: &mut Canvas, r: [i32; 4], cols: usize, rows: usize, px: &[bool], lit: u8) {
    let [x, y, w, h] = r;
    let (pitch, gx, gy, x0, y0, size) = grid(x, y, w, h, cols, rows);
    let (ox, oy) = ((gx - cols as i32) / 2, (gy - rows as i32) / 2);
    for row in 0..gy {
        for col in 0..gx {
            let (lx, ly) = (col - ox, row - oy);
            let on = (0..cols as i32).contains(&lx)
                && (0..rows as i32).contains(&ly)
                && px[ly as usize * cols + lx as usize];
            let dx = (x0 + col as f32 * pitch) as i32;
            let dy = (y0 + row as f32 * pitch) as i32;
            c.fill_rect(dx, dy, size, size, if on { lit } else { DOT_OFF });
        }
    }
}

/// Draws a key's face into `c` at `r` (x, y, w, h): black, filled with its grid of dots, the
/// legend's lit in the middle, the rest barely there.
pub fn draw(c: &mut Canvas, r: [i32; 4], legend: &Legend, chars: usize) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, FACE);
    let (cols, rows, px) = dots(legend, chars);
    fill_dots(c, r, cols, rows, &px, DOT_ON);
}

/// Characters to a caption of the dedicated warning panel, its columns and rows of captions.
const DWP_CHARS: usize = 8;
const DWP_COLS: usize = 2;
const DWP_ROWS: usize = 8;

/// Draws the dedicated warning panel into `c` at `r`: one dot grid over the whole face, its
/// captions (`DWP`) in two columns of eight, each lit red while its warning is (`lit`, by
/// `DWP`'s order); the unlit ones dark, like the grid.
pub fn draw_dwp(c: &mut Canvas, r: [i32; 4], lit: u16) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, FACE);
    // A caption: its characters with a dot's gap each side; a line's seven dots with a dot's
    // gap over and under it; the columns a dot apart.
    let cell_w = DWP_CHARS * 6 + 1;
    let cell_h = 7 + 2;
    let (cols, rows) = (DWP_COLS * cell_w + DWP_COLS - 1, DWP_ROWS * cell_h);
    let mut px = vec![false; cols * rows];
    for (k, (text, _)) in DWP.iter().enumerate() {
        if lit & (1 << k) == 0 {
            continue;
        }
        let (cx, cy) = (k / DWP_ROWS * (cell_w + 1), k % DWP_ROWS * cell_h + 1);
        let n = text.chars().count().min(DWP_CHARS);
        let left = cx + (cell_w + 1 - n * 6) / 2;
        for (i, ch) in text.chars().take(DWP_CHARS).enumerate() {
            for (gy, bits) in glyph(ch).iter().enumerate() {
                for gx in 0..5 {
                    if bits & (0x10 >> gx) != 0 {
                        px[(cy + gy) * cols + left + i * 6 + gx] = true;
                    }
                }
            }
        }
    }
    fill_dots(c, r, cols, rows, &px, DOT_WARN);
}

/// Dot rows of an identification column's face: its legend's (printed) and its window's.
const IDENT_LABEL_ROWS: usize = 12;
const IDENT_ROWS: usize = 96;

/// Draws an identification column (`IDENT`) into `c` at `r`: its legend printed in white at the
/// top (see-through round it, the face cut out: `TRANSPARENT`), under it its window, black
/// with a dot grid, a character wide and stepping out to the right where a code is wider, its
/// codes spread evenly down it and its state (MAN, SBY, ALT) in the window's wide foot. The
/// rows are laid out by the face's height alone, so the three columns' rows line up.
pub fn draw_column(c: &mut Canvas, r: [i32; 4], column: (&str, [&str; 5], &str)) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, crate::canvas::TRANSPARENT);
    let (head, codes, foot) = column;
    let (cols, rows) = (IDENT_CHARS * 6 - 1, IDENT_ROWS);
    let pitch = h as f32 / (rows as f32 + 1.0);
    let x0 = x as f32 + (w as f32 - pitch * cols as f32) / 2.0;
    let y0 = y as f32 + pitch / 2.0;
    let size = (pitch * 0.8).round().max(1.0) as i32;
    // The legend, printed.
    let label_h = (pitch * 6.0).min(w as f32 / 4.6);
    crate::font::stroke_text_at(
        c,
        x as f32 + w as f32 / 2.0,
        y0 + pitch * IDENT_LABEL_ROWS as f32 / 2.0,
        head,
        label_h,
        (label_h / 7.0).max(1.0),
        WHITE,
        crate::font::Align::Centre,
    );
    // The window's lines: the codes, then the state; each line's band (half way to its
    // neighbours, the last to the foot) as wide as its text.
    let lines: Vec<&str> = codes.iter().copied().chain([foot]).collect();
    let first = IDENT_LABEL_ROWS + 2;
    let step = (rows - 9 - first) as f32 / (lines.len() - 1) as f32;
    let half = ((step - 7.0) / 2.0).max(0.0) as usize;
    let left = IDENT_FIRST * 6;
    let mut px = vec![false; cols * rows];
    let mut window = vec![false; cols * rows];
    for (k, text) in lines.iter().enumerate() {
        let t = first + (k as f32 * step) as usize;
        for (i, ch) in text.chars().enumerate() {
            put_glyph(&mut px, cols, t, left + i * 6, ch);
        }
        let right = (left + text.chars().count().max(1) * 6).min(cols);
        let bottom = if k + 1 == lines.len() { rows } else { (t + 8 + half).min(rows) };
        for row in t.saturating_sub(half + 1).max(first - 1)..bottom {
            for col in left - 1..right {
                window[row * cols + col] = true;
            }
        }
    }
    let at = |i: usize| {
        let (col, row) = ((i % cols) as f32, (i / cols) as f32);
        ((x0 + col * pitch) as i32, (y0 + row * pitch) as i32)
    };
    let p = pitch.ceil() as i32;
    // The window's black, a dot's square at a time (it steps), then its dots.
    for (i, _) in window.iter().enumerate().filter(|(_, w)| **w) {
        let (dx, dy) = at(i);
        c.fill_rect(dx - p / 4, dy - p / 4, p, p, FACE);
    }
    for (i, _) in window.iter().enumerate().filter(|(_, w)| **w) {
        let (dx, dy) = at(i);
        c.fill_rect(dx, dy, size, size, if px[i] { DOT_ON } else { DOT_OFF });
    }
}

/// The dedicated warning panel's captions lit now (bit k: `DWP[k]`).
pub fn dwp_lit(st: &Status) -> u16 {
    DWP.iter()
        .enumerate()
        .filter(|(_, (_, lamp))| lamp.is_some_and(|l| st.lamps[l as usize]))
        .fold(0, |bits, (k, _)| bits | 1 << k)
}

/// Keys' faces drawn once and kept, by legend, size and characters (the atlas is drawn every
/// frame; a key's thousand dots only when its legend changes); the warning panel's by its
/// captions lit; the identification columns'.
#[derive(Resource, Default)]
pub struct KeyFaces(
    HashMap<(Legend, i32, i32, usize), Canvas>,
    HashMap<(u16, i32, i32), Canvas>,
    HashMap<(u8, i32, i32), Canvas>,
);

impl KeyFaces {
    /// Puts a key's face at `r` of `c` (drawn now if not yet).
    pub fn put(&mut self, c: &mut Canvas, r: [i32; 4], legend: &Legend) {
        let [x, y, w, h] = r;
        let chars = chars_for(legend);
        if self.0.len() > 2000 {
            self.0.clear();
        }
        let face = self.0.entry((legend.clone(), w, h, chars)).or_insert_with(|| {
            let mut f = Canvas::new(w.max(1) as usize, h.max(1) as usize);
            draw(&mut f, [0, 0, w, h], legend, chars);
            f
        });
        c.copy_rect(face, 0, 0, w, h, x, y);
    }

    /// Puts an identification column's face (`Key::Ident`) at `r` of `c`.
    pub fn put_ident(&mut self, c: &mut Canvas, r: [i32; 4], column: u8) {
        let [x, y, w, h] = r;
        let face = self.2.entry((column, w, h)).or_insert_with(|| {
            let mut f = Canvas::new(w.max(1) as usize, h.max(1) as usize);
            draw_column(&mut f, [0, 0, w, h], IDENT[column as usize % IDENT.len()]);
            f
        });
        c.copy_rect(face, 0, 0, w, h, x, y);
    }

    /// Puts the warning panel's face at `r` of `c`, its captions `lit` (`dwp_lit`).
    pub fn put_dwp(&mut self, c: &mut Canvas, r: [i32; 4], lit: u16) {
        let [x, y, w, h] = r;
        if self.1.len() > 64 {
            self.1.clear();
        }
        let face = self.1.entry((lit, w, h)).or_insert_with(|| {
            let mut f = Canvas::new(w.max(1) as usize, h.max(1) as usize);
            draw_dwp(&mut f, [0, 0, w, h], lit);
            f
        });
        c.copy_rect(face, 0, 0, w, h, x, y);
    }
}

/// The 5 x 7 dot font (rows top down, five bits each, the leftmost the highest); the arrows up
/// and down too. An unknown character is blank.
fn glyph(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '/' => [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '↑' => [0x04, 0x0E, 0x15, 0x04, 0x04, 0x04, 0x04],
        '↓' => [0x04, 0x04, 0x04, 0x04, 0x15, 0x0E, 0x04],
        '<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
        '>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '*' => [0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00],
        '#' => [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
        '%' => [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03],
        '\'' => [0x0C, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08],
        '°' => [0x0C, 0x12, 0x12, 0x0C, 0x00, 0x00, 0x00],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_parse_back() {
        let mut all = Key::panel();
        for side in [MfdSide::Left, MfdSide::Third, MfdSide::Right] {
            all.extend((0..MHDD_KEYS).map(|k| Key::Mhdd(side, k)));
        }
        for k in all {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k), "{k:?}");
        }
        assert_eq!(Key::parse("Pad(20)"), None);
        assert_eq!(Key::parse("Mhdd(Left:14)"), Some(Key::Mhdd(MfdSide::Left, 14)));
    }

    #[test]
    fn survey_names_are_distinct() {
        let mut names: Vec<String> = Key::panel().into_iter().map(Key::survey).collect();
        for side in [MfdSide::Left, MfdSide::Third, MfdSide::Right] {
            names.extend((0..MHDD_KEYS).map(|k| Key::Mhdd(side, k).survey()));
        }
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n);
        assert_eq!(Key::Pad(5).survey(), "pad_6");
        assert_eq!(Key::Ufd(0).survey(), "ufd_3");
    }

    /// Every page's buttons find a key on the Typhoon's MHDDs: none past six down a side (the
    /// format menu, the waypoint table, the stores' jettison with all thirteen stations).
    #[test]
    fn every_page_fits_the_keys() {
        let mut s = MfdState { modern: true, ..Default::default() };
        s.av.aircraft = crate::aircraft::AircraftKind::Typhoon;
        s.av.typhoon_start();
        s.jett_stations = vec![true; 13];
        let formats: Vec<_> = s.av.available().collect();
        assert!(formats.len() > 5);
        for side in [MfdSide::Left, MfdSide::Third, MfdSide::Right] {
            for &f in &formats {
                s.av.select(side, f);
                for (way, ord, jett) in
                    [(false, false, false), (true, true, false), (false, false, true)]
                {
                    s.av.map_way = way;
                    s.av.sms_ord = ord;
                    s.av.sms_jett = jett;
                    assert_eq!(
                        overflow(side, &s),
                        0,
                        "{side:?} {f:?} way {way} ord {ord} jett {jett}"
                    );
                }
            }
            // The format menu down the sides.
            s.av.menu[0] = Some(0);
            assert_eq!(overflow(MfdSide::Left, &s), 0, "format menu");
            s.av.menu[0] = None;
        }
    }

    #[test]
    fn legends_split_and_light() {
        let l = Legend::of("RNG+", true);
        assert_eq!(l.lines, ["RNG+".to_string(), String::new(), String::new()]);
        assert_eq!(l.bars, [true, false, true]);
        let l = Legend::of("SAR PROC MODE", false);
        assert_eq!(l.lines, ["SAR".to_string(), "PROC MOD".to_string(), String::new()]);
        // The lit dots of a two-line legend: its characters' and nothing else.
        let (cols, rows, px) = dots(&Legend::two("A", "1", false), CHARS);
        assert_eq!(rows, ROWS);
        assert_eq!(cols, 47);
        let lit = px.iter().filter(|p| **p).count();
        let ones = |g: [u8; 7]| g.iter().map(|r| r.count_ones() as usize).sum::<usize>();
        assert_eq!(lit, ones(glyph('A')) + ones(glyph('1')));
        // A small display's: no bar rows, its line as tall as the face lets it be.
        let (cols, rows, px) = dots(&Legend::shown(["1013", "", ""]), 4);
        assert_eq!((cols, rows), (23, 9));
        assert_eq!(
            px.iter().filter(|p| **p).count(),
            "1013".chars().map(|c| ones(glyph(c))).sum::<usize>()
        );
    }
}
