//! The F-35C's own portal formats, drawn to fit any canvas (a medium or large portal's page,
//! or one of the small windows under a portal): the engine (ENG), the fuel system (FUEL), the
//! caution, advisory and warning list (ICAWS), the flight control surfaces (FCS), the radios
//! and navigation aids (CNI). The electronic flight instruments (EFI) and the threat warning
//! display (TWD) are the F-15E's attitude and TEWS pages in colour; the radar's, the pod's, the
//! stores' and the tactical situation display's are the avionics' own (`avionics::draw`).
//!
//! On a portal's page the label bands along its top and bottom (`BAND`) stay clear for the
//! bezel labels (its touch buttons).

use bevy::prelude::*;

use crate::avionics::Format;
use crate::canvas::Canvas;
use crate::flight::Aircraft;
use crate::font::{Align, stroke_text_at};
use crate::mfd::{MfdParams, MfdSide};
use crate::world::WorldPos;

pub(crate) const BLACK: u8 = 5;
pub(crate) const GREY: u8 = 7;
pub(crate) const GREEN: u8 = 10;
pub(crate) const CYAN: u8 = 11;
pub(crate) const RED: u8 = 13;
pub(crate) const WHITE: u8 = 15;
pub(crate) const AMBER: u8 = 18;
/// The label bands along a portal page's top and bottom (`avionics::BAND`).
const BAND: f32 = 16.0;

/// Each portal's formats along its bottom (its touch tabs), left to right across the display:
/// the tactical situation display and the sensors on the left, the stores and the pod, then
/// the engine and the systems, the flight instruments on the right.
pub fn row(side: MfdSide) -> [Format; 5] {
    match side {
        MfdSide::Left => [Format::Hsd, Format::Fcr, Format::Gm, Format::Tews, Format::Rcs],
        MfdSide::Third => [Format::Sms, Format::Tgp, Format::Gm, Format::Fcr, Format::Hsd],
        MfdSide::Fourth => [Format::Eng, Format::Fcs, Format::Icaws, Format::Cni, Format::Tgp],
        MfdSide::Right => [Format::Fuel, Format::Adi, Format::Icaws, Format::Eng, Format::Sms],
    }
}

/// The F-35C's formats.
pub fn has(f: Format) -> bool {
    matches!(
        f,
        Format::Hsd
            | Format::Fcr
            | Format::Gm
            | Format::Tgp
            | Format::Sms
            | Format::Eng
            | Format::Rcs
            | Format::Adi
            | Format::Tews
            | Format::Fuel
            | Format::Icaws
            | Format::Fcs
            | Format::Cni
    )
}

/// The F-35C's own formats (`draw_own`), laid out on any canvas.
pub fn own(f: Format) -> bool {
    matches!(
        f,
        Format::Adi
            | Format::Tews
            | Format::Eng
            | Format::Fuel
            | Format::Icaws
            | Format::Fcs
            | Format::Cni
            | Format::Rcs
    )
}

/// The pages laid out on any canvas (a large portal gives them its whole width): the own
/// formats and the stores' (its WPN page, `sms`).
pub fn any_size(f: Format, av: &crate::avionics::AvionicsState) -> bool {
    own(f) || (f == Format::Sms && !av.sms_ord)
}

/// The formats the small windows under a portal cycle through (drawn here, on any size).
pub const MINIS: [Format; 7] =
    [Format::Adi, Format::Eng, Format::Fuel, Format::Icaws, Format::Fcs, Format::Cni, Format::Tews];

/// Draws format `f` if it is one of the F-35C's own (false: the avionics' page).
pub fn draw(
    p: &MfdParams,
    side: MfdSide,
    f: Format,
    c: &mut Canvas,
    ac: Option<(&Aircraft, &WorldPos)>,
    fonts: &crate::font::Fonts,
) -> bool {
    let _ = (side, fonts);
    if f == Format::Sms && !p.state.av.sms_ord {
        super::sms::draw(p, c);
        return true;
    }
    draw_own(p, f, c, ac, true)
}

/// Draws one of the own formats on `c`; `bands`: keep the label bands clear (a portal's page),
/// else the whole canvas (a small window).
pub fn draw_own(
    p: &MfdParams,
    f: Format,
    c: &mut Canvas,
    ac: Option<(&Aircraft, &WorldPos)>,
    bands: bool,
) -> bool {
    let a = ac.map(|(a, _)| a);
    match f {
        Format::Adi => crate::strike_eagle::pages::adi(c, ac, false),
        Format::Tews => crate::strike_eagle::pages::tews(p, c, ac),
        Format::Eng => eng(p, c, a, bands),
        Format::Fuel => fuel(p, c, a, bands),
        Format::Icaws => icaws(p, c, a, bands),
        Format::Fcs => fcs(c, a, bands),
        Format::Cni => cni(p, c, ac, bands),
        Format::Rcs => super::rcs::draw(p, c, a, area(c, bands)),
        _ => return false,
    }
    true
}

/// The page's drawing area (x0, y0, w, h): clear of the label bands on a portal's page.
fn area(c: &Canvas, bands: bool) -> (f32, f32, f32, f32) {
    let b = if bands { BAND + 2.0 } else { 2.0 };
    (2.0, b, c.w as f32 - 4.0, c.h as f32 - 2.0 * b)
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// The format's title top left of its page, the way the F-35's portals name theirs.
fn title(c: &mut Canvas, x: f32, y: f32, s: &str, th: f32) {
    text(c, x, y + th * 0.6, s, th, CYAN, Align::Left);
}

/// A text's height at most `h`, so it is no wider than `room`.
fn fit(s: &str, h: f32, room: f32) -> f32 {
    h.min(room / crate::font::stroke_width(s, 1.0).max(0.1))
}

/// A round gauge: an arc from 7 o'clock clockwise to 5 o'clock (`v` 0..1 of it) and the needle,
/// its reading over it and its name under it (text `th` high, kept `room` wide), clear of the
/// arc.
#[allow(clippy::too_many_arguments)]
fn dial(
    c: &mut Canvas,
    o: Vec2,
    r: f32,
    v: f32,
    reading: &str,
    name: &str,
    col: u8,
    th: f32,
    room: f32,
) {
    use std::f32::consts::PI;
    let (a0, a1) = (0.75 * PI, 2.25 * PI);
    let w = (r / 12.0).max(1.0);
    c.arc(o, r, a0, a1, w, GREY);
    let t = a0 + (a1 - a0) * v.clamp(0.0, 1.0);
    c.arc(o, r, a0, t, w * 1.6, col);
    c.stroke(o, o + Vec2::from_angle(t) * r * 0.9, w * 1.3, WHITE);
    let rh = fit(reading, th, room);
    text(c, o.x, o.y - r - w - DIAL_GAP - rh / 2.0, reading, rh, WHITE, Align::Centre);
    let nh = fit(name, th * 0.85, room);
    text(c, o.x, o.y + r * 0.8 + w + DIAL_GAP + nh / 2.0, name, nh, GREEN, Align::Centre);
}

/// The room between a dial's arc and its reading or name.
const DIAL_GAP: f32 = 3.0;

/// The height a dial takes over (`above`) and under (`below`) its middle, radius `r`, text
/// `th` high.
fn dial_extent(r: f32, th: f32) -> (f32, f32) {
    let w = (r / 12.0).max(1.0);
    (r + w + DIAL_GAP + th, r * 0.8 + w + DIAL_GAP + th * 0.85)
}

/// A framed readout box: its name before it.
fn readout(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, value: &str, col: u8) {
    c.frame(Vec2::new(x, y), Vec2::new(x + w, y + h), (h / 14.0).max(1.0), CYAN);
    let vh = fit(value, h * 0.62, w - h * 0.5);
    text(c, x + w - h * 0.25, y + h / 2.0, value, vh, col, Align::Right);
}

/// ENG: thrust, turbine temperature (EGT), nozzle, core speed (N2) and oil pressure dials, the
/// fuel flow and the two hydraulic systems, in two rows of three under the title.
fn eng(p: &MfdParams, c: &mut Canvas, a: Option<&Aircraft>, bands: bool) {
    c.clear(BLACK);
    let (x0, y0, w, h) = area(c, bands);
    let th = (w.min(h) / 13.0).clamp(5.0, 12.0);
    title(c, x0 + 2.0, y0, "ENG", th);
    let Some(a) = a else { return };
    let kind = p.state.av.aircraft;
    let e = crate::eng_page::Eng::of(kind, a, p.constants.as_deref());
    let fire = e.fire;
    // The rows share the height under the title: each a dial with its reading and name.
    let top = y0 + th * 1.6;
    let cell = (h - th * 1.6 - if fire { th * 1.5 } else { 0.0 }) / 2.0;
    let col_w = w / 3.0;
    let (above0, below0) = dial_extent(0.0, th);
    let r = ((cell - above0 - below0 - 4.0) / 1.8).min(col_w * 0.36).max(4.0);
    let (above, below) = dial_extent(r, th);
    let row = |k: f32| top + cell * k + (cell - above - below) / 2.0 + above;
    let (row1, row2) = (row(0.0), row(1.0));
    let cols = [x0 + col_w * 0.5, x0 + col_w * 1.5, x0 + col_w * 2.5];
    let room = col_w - 4.0;
    let thrust = a.thrust.clamp(0.0, 100.0) + a.afterburner * 50.0;
    let hot = if fire { RED } else { GREEN };
    let dials = [
        (cols[0], row1, thrust / 150.0, format!("{:.0}", thrust), "THRUST", GREEN),
        (cols[1], row1, e.temp[0] / 1000.0, format!("{:.0}", e.temp[0]), "EGT", hot),
        (cols[2], row1, e.nozzle[0] / 100.0, format!("{:.0}", e.nozzle[0]), "NOZZLE", GREEN),
        (cols[0], row2, e.core[0] / 110.0, format!("{:.1}", e.core[0]), "N2 RPM", GREEN),
        (cols[1], row2, e.oil[0] / 100.0, format!("{:.0}", e.oil[0]), "OIL", GREEN),
    ];
    for (x, y, v, reading, name, col) in dials {
        dial(c, Vec2::new(x, y), r, v, &reading, name, col, th, room);
    }
    // The fuel flow and the hydraulic systems' pressure (the pumps on the engine's gearbox):
    // each a name over its box, the two stacked round the second row's middle.
    let lh = th * 0.8;
    let bh = th * 1.5;
    let bw = room.min(th * 4.8);
    let bx = cols[2] - bw / 2.0;
    let block = lh + 2.0 + bh;
    let gap = th * 0.6;
    let mut y = (row2 - (2.0 * block + gap) / 2.0).max(row2 - above);
    let hyd = if e.core[0] > 50.0 { 4000.0 } else { e.core[0] * 80.0 };
    for (name, v) in [("FF", e.flow), ("HYD A/B", hyd)] {
        text(c, bx, y + lh / 2.0, name, fit(name, lh, bw), GREEN, Align::Left);
        readout(c, bx, y + lh + 2.0, bw, bh, &format!("{:.0}", v), WHITE);
        y += block + gap;
    }
    if fire {
        text(c, x0 + w / 2.0, y0 + h - th, "ENGINE FIRE", th, RED, Align::Centre);
    }
}

/// FUEL: the gross weight, the total, internal and external fuel, the tanks (fuselage tanks
/// down the middle, the wing tanks either side) by how full they are, JOKER and BINGO.
fn fuel(p: &MfdParams, c: &mut Canvas, a: Option<&Aircraft>, bands: bool) {
    c.clear(BLACK);
    let (x0, y0, w, h) = area(c, bands);
    let th = (w.min(h) / 13.0).clamp(5.0, 12.0);
    title(c, x0 + 2.0, y0, "FUEL", th);
    let Some(a) = a else { return };
    let k = p.constants.as_deref();
    let full = k.map_or(19_750.0, |k| k.fuel);
    let bingo = k.map_or(3000.0, |k| k.bingo);
    let dry = k.map_or(34_800.0, |k| k.aero.dry_weight);
    let fuel = a.fuel.max(0.0);
    let int = a.internal_fuel();
    let gw = dry + fuel;
    // The readouts down the right.
    let bx = x0 + w * 0.60;
    let bw = w * 0.36;
    let bh = th * 1.5;
    let mut y = y0 + th * 2.2;
    for (name, v, col) in [
        ("GW", gw, WHITE),
        ("TOT", fuel, WHITE),
        ("INT", int, WHITE),
        ("EXT", fuel - int, WHITE),
        ("JOKER", bingo + 2000.0, CYAN),
        ("BINGO", bingo, if fuel < bingo { AMBER } else { CYAN }),
    ] {
        text(c, bx, y - th * 0.1, name, th * 0.7, GREEN, Align::Left);
        readout(c, bx, y + th * 0.4, bw, bh, &format!("{:.0}", v), col);
        y += bh + th * 1.3;
        if y > y0 + h - bh {
            break;
        }
    }
    // The tanks: three fuselage tanks down the middle, two wing tanks each side, filled from
    // the bottom by the fuel left (the wing tanks empty first).
    let tx = x0 + w * 0.05;
    let tw = w * 0.5;
    let ty = y0 + th * 2.2;
    let tank_h = (h - th * 3.0) / 3.2;
    let frac = (int / full).clamp(0.0, 1.0);
    let wing = ((frac - 0.6) / 0.4).clamp(0.0, 1.0);
    let body = (frac / 0.6).clamp(0.0, 1.0);
    let tanks: [(f32, f32, f32, f32, f32); 7] = [
        (0.30, 0.0, 0.40, 1.0, body),
        (0.30, 1.1, 0.40, 1.0, body),
        (0.30, 2.2, 0.40, 1.0, body),
        (0.0, 0.6, 0.26, 1.2, wing),
        (0.74, 0.6, 0.26, 1.2, wing),
        (0.0, 1.9, 0.26, 1.0, wing),
        (0.74, 1.9, 0.26, 1.0, wing),
    ];
    let line = (th / 8.0).max(1.0);
    for (fx, fy, fw, fh, fill) in tanks {
        let (x, y, ww, hh) = (tx + fx * tw, ty + fy * tank_h, fw * tw, fh * tank_h * 0.95);
        let level = hh * fill;
        if level > 0.5 {
            c.fill_rect(x as i32, (y + hh - level) as i32, ww as i32, level.ceil() as i32, CYAN);
        }
        c.frame(Vec2::new(x, y), Vec2::new(x + ww, y + hh), line, WHITE);
    }
}

/// ICAWS: the integrated caution, advisory and warning system's list, warnings red, cautions
/// amber, advisories cyan; the ones the master caution acknowledged in grey.
fn icaws(p: &MfdParams, c: &mut Canvas, a: Option<&Aircraft>, bands: bool) {
    c.clear(BLACK);
    let (x0, y0, w, h) = area(c, bands);
    let th = (w.min(h) / 14.0).clamp(5.0, 11.0);
    title(c, x0 + 2.0, y0, "ICAWS", th);
    let bingo = p.constants.as_deref().map_or(3000.0, |k| k.bingo);
    let list = crate::mpd::alerts(&p.warnings, a, &p.cm, bingo);
    let mut y = y0 + th * 2.4;
    let bh = th * 1.6;
    if list.is_empty() {
        text(c, x0 + w / 2.0, y0 + h / 2.0, "NO ICAWS", th, GREEN, Align::Centre);
    }
    for (level, s) in list {
        if y + bh > y0 + h {
            break;
        }
        let acked = p.wca_ack.0.contains(&s);
        let col = match level {
            crate::mpd::Level::Warning => RED,
            crate::mpd::Level::Caution => AMBER,
            _ => CYAN,
        };
        let col = if acked { GREY } else { col };
        c.frame(Vec2::new(x0 + 4.0, y), Vec2::new(x0 + w - 4.0, y + bh), (th / 9.0).max(1.0), col);
        text(c, x0 + 4.0 + th * 0.5, y + bh / 2.0, s, th * 0.9, col, Align::Left);
        y += bh + th * 0.4;
    }
}

/// FCS: the control surfaces over the planform (flaperons, the stabilators, the rudders as
/// they move), the flaps, the angle of attack, g, the gear and the speed.
fn fcs(c: &mut Canvas, a: Option<&Aircraft>, bands: bool) {
    c.clear(BLACK);
    let (x0, y0, w, h) = area(c, bands);
    let th = (w.min(h) / 13.0).clamp(5.0, 12.0);
    title(c, x0 + 2.0, y0, "FCS", th);
    let Some(a) = a else { return };
    // The planform, nose up, scaled to the page.
    let k = (w * 0.8 / 13.1).min((h - th * 6.0) / 15.7);
    let o = Vec2::new(x0 + w / 2.0, y0 + th * 2.5);
    let pt = |x: f32, s: f32| o + Vec2::new(x * k, s * k);
    let line = (th / 8.0).max(1.0);
    let outline = [
        (0.0, 0.0),
        (0.9, 4.0),
        (1.7, 7.1),
        (6.5, 10.4),
        (6.5, 11.8),
        (2.4, 12.8),
        (4.0, 14.1),
        (4.0, 15.1),
        (1.0, 15.6),
        (0.0, 14.0),
    ];
    let mut pts: Vec<Vec2> = outline.iter().map(|&(x, s)| pt(x, s)).collect();
    pts.extend(outline.iter().rev().map(|&(x, s)| pt(-x, s)));
    pts.push(pts[0]);
    c.polyline(&pts, line, GREEN);
    // The surfaces: their deflection as the stick and the flaps move them.
    let (_, pitch_rate, roll_rate) = a.euler();
    let _ = (pitch_rate, roll_rate);
    let flap = a.flap_extension();
    for sx in [-1.0f32, 1.0] {
        let flaperon = [pt(sx * 2.4, 12.4), pt(sx * 6.4, 11.6)];
        c.stroke(flaperon[0], flaperon[1], line * 3.0, if flap > 0.05 { CYAN } else { WHITE });
        let stab = [pt(sx * 1.2, 15.3), pt(sx * 3.9, 15.0)];
        c.stroke(stab[0], stab[1], line * 3.0, WHITE);
    }
    // The readouts under the planform.
    let y = y0 + h - th * 2.6;
    let aoa = a.angle_of_attack().unwrap_or(0.0);
    for (k, (name, v)) in [
        ("AOA", format!("{aoa:.1}")),
        ("G", format!("{:.1}", a.gees / 16.0)),
        ("FLAP", format!("{:.0}", flap * 100.0)),
        ("GEAR", if a.gear_down { "DN".into() } else { "UP".into() }),
    ]
    .into_iter()
    .enumerate()
    {
        let x = x0 + w * (0.125 + 0.25 * k as f32);
        text(c, x, y, name, th * 0.7, GREEN, Align::Centre);
        text(c, x, y + th * 1.2, &v, th * 0.9, WHITE, Align::Centre);
    }
}

/// CNI: the radios (COM1 and COM2), the IFF, the navigation aid and the steerpoint: its name,
/// bearing, distance and time to go.
fn cni(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>, bands: bool) {
    c.clear(BLACK);
    let (x0, y0, w, h) = area(c, bands);
    let th = (w.min(h) / 14.0).clamp(5.0, 11.0);
    title(c, x0 + 2.0, y0, "CNI", th);
    let mut y = y0 + th * 2.6;
    let mut line = |c: &mut Canvas, name: &str, v: &str, col: u8| {
        if y + th > y0 + h {
            return;
        }
        text(c, x0 + th * 0.5, y, name, th * 0.8, GREEN, Align::Left);
        text(c, x0 + w - th * 0.5, y, v, th * 0.9, col, Align::Right);
        y += th * 1.8;
    };
    line(c, "COM1", "251.000", WHITE);
    line(c, "COM2", "305.550", WHITE);
    line(c, "IFF", "M3 4521", WHITE);
    line(c, "NAV", "TCN 73X", WHITE);
    let wp = p.waypoints.target();
    match (wp, ac) {
        (Some(wp), Some((a, pos))) => {
            let (e, n, _) = crate::world::bevy_to_wu(pos.0);
            let (dx, dy) = ((wp.east - e) as f32, (wp.north - n) as f32);
            let metres = dx.hypot(dy) * crate::world::WU as f32;
            let brg = dx.atan2(dy).to_degrees().rem_euclid(360.0);
            line(c, "STPT", &format!("{}", p.waypoints.current + 1), CYAN);
            line(c, "BRG", &format!("{brg:03.0}"), WHITE);
            line(c, "DIST", &format!("{:.1} NM", metres / 1852.0), WHITE);
            let ttg = metres / (a.knots().max(60.0) * 0.5144);
            line(c, "TTG", &format!("{}:{:02}", (ttg / 60.0) as u32, ttg as u32 % 60), WHITE);
        }
        _ => line(c, "STPT", "---", GREY),
    }
}
