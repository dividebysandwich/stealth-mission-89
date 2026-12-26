//! The F-15E's multipurpose displays: the green MPDs (the left and right MFD sides) and the
//! colour MPCDs (the third and fourth); MENU 1 behind every page's M button (DCS F-15E guide
//! p53: the pages along the edges, PROG and SIT along the bottom); a display's sequence of
//! three pages (its row's first three) that its castle switch steps through, programmed with
//! PROG on MENU 1 (p62). The pages are drawn by `pages`; their bezel buttons are here.

use crate::avionics::Format;
use crate::canvas::{Canvas, Phosphor};
use crate::font::{Align, stroke_text_at};
use crate::mfd::{MfdCmd, MfdSide, MfdState, OsbFn};
use bevy::prelude::*;

/// The MPDs' green phosphor.
pub const PHOSPHOR: Phosphor = Phosphor { dark: [4, 11, 6], bright: [64, 238, 96] };

/// The display is a monochrome MPD (the left and right MFD sides); the third and the fourth
/// are the colour MPCDs (the pilot's under the UFC; the WSO's outboard ones).
pub fn mono(side: MfdSide) -> bool {
    matches!(side, MfdSide::Left | MfdSide::Right)
}

/// Each display's page sequence (its first three; the rest of the row only pads it), the
/// pilot's (three displays: the A/A radar left, TEWS right, the TSD on the MPCD) and the
/// WSO's (`wso`, four: the targeting pod and the A/G radar on the MPDs, the TSD and the ADI
/// on the MPCDs).
pub fn sequence(side: MfdSide, wso: bool) -> [Format; 5] {
    use Format::*;
    match (wso, side) {
        (false, MfdSide::Left) => [Fcr, Hsi, Adi, Sms, Tf],
        (false, MfdSide::Right) => [Tews, Gm, Eng, Tf, Hud],
        (false, MfdSide::Third) => [Hsd, Tgp, Adi, Hsi, Eng],
        (false, MfdSide::Fourth) => [Eng, Hsi, Sms, Tews, Hud],
        (true, MfdSide::Left) => [Tgp, Fcr, Tews, Sms, Eng],
        (true, MfdSide::Right) => [Gm, Hsi, Tf, Sms, Eng],
        (true, MfdSide::Third) => [Hsd, Tews, Eng, Sms, Hsi],
        (true, MfdSide::Fourth) => [Adi, Hsi, Hud, Sms, Eng],
    }
}

/// The formats the F-15E has: its pages on MENU 1.
pub fn has(f: Format) -> bool {
    matches!(
        f,
        Format::Adi
            | Format::Hsi
            | Format::Hsd
            | Format::Eng
            | Format::Gm
            | Format::Tgp
            | Format::Hud
            | Format::Fcr
            | Format::Tews
            | Format::Tf
            | Format::Sms
    )
}

/// A format's page name on the F-15E's displays.
pub fn page_name(f: Format) -> &'static str {
    match f {
        Format::Hsd => "TSD",
        Format::Fcr => "A/A RDR",
        Format::Gm => "A/G RDR",
        Format::Tgp => "TPOD",
        Format::Sms => "ARMT",
        f => f.label(),
    }
}

/// MENU 1's legend by the bezel button `slot` and the page it brings up (None: a page the
/// game does not have, BIT, EVENT, VTRS; M2 and SIT).
fn menu_slot(slot: u8) -> Option<(&'static str, Option<Format>)> {
    use Format::*;
    Some(match slot {
        0 => ("BIT", None),
        1 => ("EVENT", None),
        2 => ("ENG", Some(Eng)),
        3 => ("HUD", Some(Hud)),
        4 => ("VTRS", None),
        10 => ("ADI", Some(Adi)),
        11 => ("ARMT", Some(Sms)),
        12 => ("HSI", Some(Hsi)),
        13 => ("TF", Some(Tf)),
        14 => ("TSD", Some(Hsd)),
        15 => ("A/A RDR", Some(Fcr)),
        16 => ("A/G RDR", Some(Gm)),
        17 => ("TEWS", Some(Tews)),
        18 => ("TPOD", Some(Tgp)),
        19 => ("M2", None),
        7 => ("SIT", None),
        _ => return None,
    })
}

/// The bezel button `slot` of an F-15E display: MENU 1's while it is up, else the page's own
/// (M, bottom right on the right edge, opens the menu on every page).
pub fn osb(side: MfdSide, slot: u8, s: &MfdState) -> Option<(&'static str, OsbFn, bool)> {
    use OsbFn::*;
    let av = &s.av;
    if av.menu(side).is_some() {
        if slot == 5 {
            return Some(("PROG", Cmd(MfdCmd::Prog(side)), av.prog(side).is_some()));
        }
        let (label, page) = menu_slot(slot)?;
        return Some(match page.filter(|&f| av.offered(f)) {
            Some(f) => (label, Cmd(MfdCmd::Page(side, f)), false),
            None => (label, Readout, false),
        });
    }
    if slot == 19 {
        return Some(("M", Cmd(MfdCmd::Menu(side)), false));
    }
    page_osb(side, av.format(side), slot, s)
}

/// A page's own bezel buttons (functions the game has; the others' legends read as on the
/// real page). The targeting pod's and the armament page's top and side buttons are the
/// generic pages' (`avionics::page_osb`).
fn page_osb(
    side: MfdSide,
    f: Format,
    slot: u8,
    s: &MfdState,
) -> Option<(&'static str, OsbFn, bool)> {
    use OsbFn::*;
    let av = &s.av;
    Some(match (f, slot) {
        // The A/A radar (p55, p280): the mode and the channel on top, the scan down the left,
        // the range down the right, the PRF and the display's options along the bottom.
        (Format::Fcr, 0) => {
            (if av.radar_standby { "STBY" } else { "RWS" }, Cmd(MfdCmd::RadarStandby), false)
        }
        (Format::Fcr, 1) => ("CHAN A1", Readout, false),
        (Format::Fcr, 2) => ("E-1", Readout, false),
        (Format::Fcr, 3) => ("E-2", Readout, false),
        (Format::Fcr, 4) => ("E-3", Readout, false),
        (Format::Fcr, 10) => (crate::avionics::fcr_az_label(av), Cmd(MfdCmd::FcrAz), false),
        (Format::Fcr, 11) => (crate::avionics::fcr_bars_label(av), Cmd(MfdCmd::FcrBars), false),
        (Format::Fcr, 12) => ("EL+", Cmd(MfdCmd::FcrElevation(1)), false),
        (Format::Fcr, 13) => (crate::avionics::fcr_el_label(av.fcr_el), Readout, false),
        (Format::Fcr, 14) => ("EL-", Cmd(MfdCmd::FcrElevation(-1)), false),
        (Format::Fcr, 15) => ("RNG+", Cmd(MfdCmd::FcrRange(1)), false),
        (Format::Fcr, 16) => (crate::avionics::fcr_range_label(av), Readout, false),
        (Format::Fcr, 17) => ("RNG-", Cmd(MfdCmd::FcrRange(-1)), false),
        (Format::Fcr, 18) => ("RCD", Readout, false),
        (Format::Fcr, 5) => ("HI", Readout, true),
        (Format::Fcr, 6) => ("RGH", Readout, false),
        (Format::Fcr, 7) => ("VCTR", Readout, false),
        (Format::Fcr, 8) => ("IFF", Cmd(MfdCmd::Iff), s.iff_asking),
        // The A/G radar (p321, p344): real beam map or the high resolution patch (the SAR's
        // three zoom levels), its range, standby.
        (Format::Gm, 0) => (
            match av.sar.map(|s| s.level) {
                None => "RBM",
                Some(1) => "HRM 1",
                Some(2) => "HRM 2",
                Some(_) => "HRM 3",
            },
            Cmd(MfdCmd::GmSar),
            av.sar.is_some(),
        ),
        (Format::Gm, 1) => ("UPDT", Readout, false),
        (Format::Gm, 3) => ("STBY", Cmd(MfdCmd::RadarStandby), av.radar_standby),
        (Format::Gm, 10) => ("DCL", Cmd(MfdCmd::Declutter), av.declutter),
        (Format::Gm, 15) => ("RNG+", Cmd(MfdCmd::GmRange(1)), false),
        (Format::Gm, 16) => (crate::avionics::gm_range_label(av), Readout, false),
        (Format::Gm, 17) => ("RNG-", Cmd(MfdCmd::GmRange(-1)), false),
        (Format::Gm, 18) => ("RCD", Readout, false),
        (Format::Gm, 5) => ("RBM", Readout, av.sar.is_none() && !av.gmt),
        (Format::Gm, 8) => ("GMT", Cmd(MfdCmd::GmMoving), av.gmt),
        (Format::Gm, 6) => ("UPDT", Readout, false),
        (Format::Gm, 7) => ("FULL", Readout, false),
        (Format::Gm, 9) => ("1CMT", Readout, false),
        // The TSD (p824): declutter, the moving map's range down the right, centred or
        // depressed.
        (Format::Hsd, 0) => ("INV", Readout, false),
        (Format::Hsd, 1) => ("DCL", Cmd(MfdCmd::Declutter), av.declutter),
        (Format::Hsd, 2) => ("PP", Readout, false),
        (Format::Hsd, 3) => ("T-UP", Readout, true),
        (Format::Hsd, 10) => {
            (if av.hsd_centred { "CEN" } else { "DEP" }, Cmd(MfdCmd::HsdCentre), false)
        }
        (Format::Hsd, 11) => ("MASK", Readout, false),
        (Format::Hsd, 15) => ("RNG+", Cmd(MfdCmd::HsdRange(1)), false),
        (Format::Hsd, 16) => (crate::avionics::hsd_range_label(av), Readout, false),
        (Format::Hsd, 17) => ("RNG-", Cmd(MfdCmd::HsdRange(-1)), false),
        (Format::Hsd, 18) => ("RCD", Readout, false),
        (Format::Hsd, 5) => ("BOT", Readout, false),
        (Format::Hsd, 6) => ("FLR", Readout, false),
        (Format::Hsd, 9) => ("A", Readout, false),
        // The HSI (p822): the steering mode along the bottom, NAV boxed; the steerpoint.
        (Format::Hsi, 1) => ("AUTO SEQ", Readout, true),
        (Format::Hsi, 3) => ("STR+", OsbFn::Action(crate::input::Action::NextWaypoint), false),
        (Format::Hsi, 10) => ("STR-", OsbFn::Action(crate::input::Action::LastWaypoint), false),
        (Format::Hsi, 18) => ("RCD", Readout, false),
        (Format::Hsi, 5) => ("TCN", Readout, false),
        (Format::Hsi, 6) => ("ILST", Readout, false),
        (Format::Hsi, 7) => ("GT", Readout, false),
        (Format::Hsi, 8) => ("ILSN", Cmd(MfdCmd::Ils), s.ils),
        (Format::Hsi, 9) => ("NAV", Readout, !s.ils),
        // TEWS (p761): declutter.
        (Format::Tews, 10) => ("DCL", Cmd(MfdCmd::Declutter), av.declutter),
        (Format::Tews, 14) => ("AUTO", Readout, false),
        (Format::Tews, 16) => ("GLOBAL", Readout, false),
        (Format::Tews, 18) => ("RCD", Readout, false),
        // The TF radar (p54): its ride along the bottom (NORM).
        (Format::Tf, 5) => ("NORM", Readout, true),
        (Format::Tf, 6) => ("ECCM", Readout, false),
        (Format::Tf, 7) => ("WX", Readout, false),
        (Format::Tf, 8) => ("LPI", Readout, false),
        (Format::Tf, 9) => ("VLC", Readout, false),
        (Format::Tf, 18) => ("RCD", Readout, false),
        // The targeting pod (p364): its picture's options along the bottom.
        (Format::Tgp, 5) => ("A/G", Readout, !s.air),
        (Format::Tgp, 6) => ("TGT", Readout, false),
        (Format::Tgp, 7) => ("WPT", Readout, false),
        (Format::Tgp, 9) => ("ATRK", Readout, false),
        (Format::Tgp | Format::Sms, 0..=3 | 10..=18) => {
            return crate::avionics::page_osb(side, f, slot, s);
        }
        (Format::Sms, 6) => ("A/G LOAD", Readout, false),
        (Format::Sms, 8) => ("A/A LOAD", Readout, false),
        (Format::Adi, 13) => ("INS", Readout, false),
        _ => return None,
    })
}

/// MENU 1's page (black, its legends drawn with the bezel labels): with PROG on, the pages of
/// the display's sequence numbered beside their legends and listed in the middle; M/M over
/// the bottom row.
pub fn draw_menu(c: &mut Canvas, side: MfdSide, s: &MfdState) {
    const GREEN: u8 = 10;
    let av = &s.av;
    let (w, h) = (c.w as f32, c.h as f32);
    stroke_text_at(c, w * 0.30, h - 30.0, "M/M", 6.0, 1.0, GREEN, Align::Centre);
    c.stroke(Vec2::new(w * 0.10, h - 25.0), Vec2::new(w * 0.40, h - 25.0), 1.0, GREEN);
    if av.prog(side).is_none() {
        return;
    }
    let row = av.formats(side);
    for (k, &f) in row[..3].iter().enumerate() {
        let number = format!("{}", k + 1);
        // In the middle: the page and its place in the sequence, boxed.
        let y = h * 0.42 + k as f32 * 12.0;
        stroke_text_at(c, w * 0.58, y, page_name(f), 7.0, 1.0, GREEN, Align::Right);
        c.frame(Vec2::new(w * 0.61, y - 5.0), Vec2::new(w * 0.61 + 10.0, y + 5.0), 1.0, GREEN);
        stroke_text_at(c, w * 0.61 + 5.0, y, &number, 7.0, 1.0, GREEN, Align::Centre);
        // Beside its legend: the number, boxed.
        let Some(slot) = (0..20).find(|&slot| menu_slot(slot).and_then(|m| m.1) == Some(f)) else {
            continue;
        };
        let (edge, i) = crate::mfd::osb_edge(slot);
        let at = match edge {
            crate::mfd::OsbEdge::Left => Vec2::new(54.0, h * (2 * i + 1) as f32 / 10.0),
            crate::mfd::OsbEdge::Right => Vec2::new(w - 64.0, h * (2 * i + 1) as f32 / 10.0),
            crate::mfd::OsbEdge::Top => Vec2::new(w * (2 * i + 1) as f32 / 10.0, 26.0),
            crate::mfd::OsbEdge::Bottom => Vec2::new(w * (2 * i + 1) as f32 / 10.0, h - 26.0),
        };
        c.frame(at - Vec2::splat(5.0), at + Vec2::splat(5.0), 1.0, GREEN);
        stroke_text_at(c, at.x, at.y, &number, 7.0, 1.0, GREEN, Align::Centre);
    }
}

/// Test aid `SM89_A6_PNG=<dir>`: an F-15E display's picture as the screen shows it (through
/// the phosphor on the MPDs, the radar's picture under the page) written as
/// `f15e_<side>.png`, about once a second.
pub fn dump_png(
    tex: &crate::canvas::CanvasTexture,
    palette: &crate::palette::Palette,
    side: MfdSide,
) {
    if std::env::var_os("SM89_A6_PNG").is_none() {
        return;
    }
    let mut lut = [0u32; 256];
    for (i, v) in lut.iter_mut().enumerate() {
        let c = palette.color(i as u8).to_srgba();
        let w = u32::from_le_bytes([
            (c.red * 255.0) as u8,
            (c.green * 255.0) as u8,
            (c.blue * 255.0) as u8,
            255,
        ]);
        *v = tex.mono.map_or(w, |m| m.colour(w));
    }
    let c = &tex.canvas;
    let name = match side {
        MfdSide::Left => "f15e_left",
        MfdSide::Right => "f15e_right",
        MfdSide::Third => "f15e_third",
        MfdSide::Fourth => "f15e_fourth",
    };
    if let Some(b) = tex.backdrop.as_ref().filter(|b| b.w == c.pw()) {
        dump_with_backdrop(c, &lut, b, tex.mono, name);
        return;
    }
    crate::intruder::dump_png(c, &lut, name);
}

/// As `intruder::dump_png`, the backdrop's colours where the canvas is index 0.
fn dump_with_backdrop(
    c: &Canvas,
    lut: &[u32; 256],
    b: &crate::canvas::Picture,
    mono: Option<Phosphor>,
    name: &'static str,
) {
    use std::sync::Mutex;
    static LAST: Mutex<Vec<(&'static str, std::time::Instant)>> = Mutex::new(Vec::new());
    let Ok(dir) = std::env::var("SM89_A6_PNG") else { return };
    let Ok(mut last) = LAST.lock() else { return };
    let now = std::time::Instant::now();
    match last.iter_mut().find(|l| l.0 == name) {
        Some(l) if now.duration_since(l.1).as_secs_f32() < 1.0 => return,
        Some(l) => l.1 = now,
        None => last.push((name, now)),
    }
    let mut px = Vec::with_capacity(c.px.len() * 3);
    for (i, &v) in c.px.iter().enumerate() {
        let w = if v == 0 {
            let t = &b.rgba[i * 4..i * 4 + 4];
            let w = u32::from_le_bytes([t[0], t[1], t[2], 255]);
            mono.map_or(w, |m| m.colour(w))
        } else {
            lut[v as usize]
        };
        px.extend_from_slice(&w.to_le_bytes()[..3]);
    }
    if let Some(img) = image::RgbImage::from_raw(c.pw() as u32, c.ph() as u32, px) {
        let _ = img.save(format!("{dir}/{name}.png"));
    }
}
