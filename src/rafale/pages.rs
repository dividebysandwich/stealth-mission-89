//! The Rafale's display pages: the lateral displays' tabs (their touch zones too) and its
//! weapons page, the head-level display's tactical situation. The other pages are the
//! avionics' formats, drawn bare (without bezel legends: the lateral displays are touched).

use bevy::prelude::*;

use crate::avionics::Format;
use crate::canvas::Canvas;
use crate::flight::Aircraft;
use crate::font::{Align, stroke_text_at};
use crate::mfd::{ContactKind, MfdParams, MfdSide};
use crate::world::WorldPos;

pub const BLACK: u8 = 5;
pub const DARK: u8 = 8;
pub const GREY: u8 = 7;
pub const BLUE: u8 = 9;
pub const GREEN: u8 = 10;
pub const CYAN: u8 = 11;
pub const RED: u8 = 13;
pub const WHITE: u8 = 15;
pub const YELLOW: u8 = 17;
pub const AMBER: u8 = 18;

/// The Rafale's own pages' margin along their top and bottom (page units).
pub const TAB: f32 = 15.0;
/// A lateral display's canvas (units): the page's width, the shape of the display's glass
/// (`cockpit3d::rafale_layout`): the page (`units`) in its middle (`avionics::draw_bare`), the
/// tabs in the bands above and below it.
pub const LATERAL_UNITS: Vec2 = Vec2::new(231.0, 246.0);
/// The tabs along the bottom and along the top, and the format each brings up.
pub const BOTTOM_TABS: [(&str, Format); 5] = [
    ("NAV", Format::Hsi),
    ("TF", Format::Tf),
    ("ENG", Format::Eng),
    ("FUEL", Format::Fuel),
    ("WPNS", Format::Sms),
];
pub const TOP_TABS: [(&str, Format); 4] =
    [("TGP", Format::Tgp), ("GM", Format::Gm), ("FCR", Format::Fcr), ("EW", Format::Tews)];

/// A page's canvas (units: an MFD's, `mfd::HIRES`).
pub fn units() -> Vec2 {
    Vec2::new(crate::mfd::HIRES.0 as f32, crate::mfd::HIRES.1 as f32)
}

/// The page's top on a lateral display (units): the tab bands' height.
pub fn page_top() -> f32 {
    ((LATERAL_UNITS.y - units().y) / 2.0).floor()
}

/// The formats the Rafale's displays show.
pub fn has(f: Format) -> bool {
    BOTTOM_TABS.iter().chain(&TOP_TABS).any(|t| t.1 == f) || f == Format::Hsd
}

/// A lateral display's tab: a page, or HLD (its page over to the head-level display, the
/// head-level display's back here).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Page(Format),
    Hld,
}

/// A tab's rectangle (min, max; lateral display units): `k` of `n` in the band over the page or
/// the one under it.
fn tab_rect(k: usize, n: usize, top: bool) -> (Vec2, Vec2) {
    let u = LATERAL_UNITS;
    let w = u.x / n as f32;
    let band = page_top();
    let y0 = if top { 0.0 } else { u.y - band };
    (Vec2::new(k as f32 * w, y0), Vec2::new((k + 1) as f32 * w, y0 + band))
}

/// The tabs of a row: (label, tab).
fn row(top: bool) -> Vec<(&'static str, Tab)> {
    if top {
        TOP_TABS.iter().map(|&(l, f)| (l, Tab::Page(f))).chain([("HLD", Tab::Hld)]).collect()
    } else {
        BOTTOM_TABS.iter().map(|&(l, f)| (l, Tab::Page(f))).collect()
    }
}

/// The tab at a point of a lateral display (`LATERAL_UNITS`).
pub fn tab_at(at: Vec2) -> Option<Tab> {
    for top in [true, false] {
        let tabs = row(top);
        for (k, &(_, tab)) in tabs.iter().enumerate() {
            let (a, b) = tab_rect(k, tabs.len(), top);
            if at.x >= a.x && at.x < b.x && at.y >= a.y && at.y < b.y {
                return Some(tab);
            }
        }
    }
    None
}

/// The sensor of interest's frame round a page (min, max: units).
pub fn soi_frame(c: &mut Canvas, a: Vec2, b: Vec2) {
    c.frame(a + Vec2::splat(1.0), b - Vec2::splat(1.0), 1.5, GREEN);
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// The lateral display's tabs in the bands over and under its page: the page's tab lit (green on dark), the
/// others cyan in their frames (HLD last along the top); the page framed green while it is the
/// sensor of interest.
pub fn chrome(c: &mut Canvas, f: Format, soi: bool) {
    let u = LATERAL_UNITS;
    let band = page_top();
    c.fill_rect(0, 0, u.x as i32, band as i32, BLACK);
    c.fill_rect(0, (u.y - band) as i32, u.x as i32, band as i32 + 1, BLACK);
    if soi {
        soi_frame(c, Vec2::new(0.0, band), Vec2::new(u.x, u.y - band));
    }
    for top in [true, false] {
        let tabs = row(top);
        for (k, &(label, tab)) in tabs.iter().enumerate() {
            let (a, b) = tab_rect(k, tabs.len(), top);
            let (a, b) = (a + Vec2::splat(2.5), b - Vec2::splat(2.5));
            let on = tab == Tab::Page(f);
            if on {
                c.fill_rect(a.x as i32, a.y as i32, (b.x - a.x) as i32, (b.y - a.y) as i32, DARK);
            }
            c.frame(a, b, 1.0, if on { GREEN } else { GREY });
            let mid = (a + b) / 2.0;
            text(c, mid.x, mid.y, label, 8.5, if on { GREEN } else { CYAN }, Align::Centre);
        }
    }
}

/// Draws the Rafale's own version of format `f` on side `side`; false: the avionics' page.
pub fn draw(
    p: &MfdParams,
    side: MfdSide,
    f: Format,
    c: &mut Canvas,
    ac: Option<(&Aircraft, &WorldPos)>,
) -> bool {
    match f {
        Format::Sms if !p.state.av.sms_ord => {
            wpns(p, c);
            true
        }
        Format::Fuel => crate::f35::pages::draw_own(p, f, c, ac, true),
        Format::Tews => {
            spectra(p, c);
            true
        }
        Format::Eng => {
            eng(p, c, ac);
            true
        }
        Format::Hsd if side == MfdSide::Third => {
            tac(p, c, ac);
            true
        }
        _ => false,
    }
}

// --- the weapons page

/// The planform's scale (units a metre), its nose and centre line (units).
const PLAN_K: f32 = 9.0;
const PLAN_NOSE: f32 = TAB + 5.0;
const PLAN_X: f32 = 115.5;
/// The gun's box (min, max): over the gun's place right of the nose.
const GUN_BOX: (Vec2, Vec2) = (Vec2::new(150.0, 40.0), Vec2::new(184.0, 56.0));

/// A planform point (metres right of the centre line, aft of the nose) on the page.
fn plan(x: f32, y: f32) -> Vec2 {
    Vec2::new(PLAN_X + x * PLAN_K, PLAN_NOSE + y * PLAN_K)
}

/// A store's length on the page (units): its kind's.
fn store_len(missile: bool, tank: bool) -> f32 {
    if tank {
        52.0
    } else if missile {
        28.0
    } else {
        24.0
    }
}

/// Where station `i`'s store is drawn: its middle (the pylon's place, the store hung forward of
/// it as the real ones are).
pub(super) fn store_at(i: usize) -> Option<Vec2> {
    let hp = crate::loadout::layout(crate::aircraft::AircraftKind::Rafale).hardpoints.get(i)?;
    Some(plan(hp.pos.0, hp.pos.1 - 1.2))
}

/// The station (or `SELECT_GUN`) touched at a point of the weapons page: the store nearest it
/// (within its length and a few units across).
pub fn station_at(at: Vec2, n: usize) -> Option<u8> {
    let (a, b) = GUN_BOX;
    if at.x >= a.x && at.x <= b.x && at.y >= a.y && at.y <= b.y {
        return Some(stealth_sim::SELECT_GUN);
    }
    (0..n)
        .filter_map(|i| {
            let o = store_at(i)?;
            let d = (at - o).abs();
            (d.x < 6.0 && d.y < 18.0).then_some((i, d.x * 3.0 + d.y))
        })
        .min_by(|x, y| x.1.total_cmp(&y.1))
        .map(|(i, _)| i as u8)
}

/// A store's outline seen from above, nose up, its middle at `o`: a missile thin with its
/// strakes and fins, a tank fat and round-ended, a bomb in between with its tail kit.
fn store(c: &mut Canvas, o: Vec2, missile: bool, tank: bool, col: u8) {
    let len = store_len(missile, tank);
    let at = |x: f32, y: f32| Vec2::new(o.x + x * len, o.y - len / 2.0 + y * len);
    let pts: Vec<Vec2> = if missile {
        let r = 0.045;
        vec![
            at(0.0, 0.0),
            at(r, 0.08),
            at(r, 0.35),
            at(0.11, 0.55),
            at(r, 0.58),
            at(r, 0.86),
            at(0.13, 1.0),
            at(-0.13, 1.0),
            at(-r, 0.86),
            at(-r, 0.58),
            at(-0.11, 0.55),
            at(-r, 0.35),
            at(-r, 0.08),
        ]
    } else if tank {
        let r = 0.085;
        vec![
            at(0.0, 0.0),
            at(r * 0.7, 0.06),
            at(r, 0.18),
            at(r, 0.82),
            at(r * 0.6, 0.95),
            at(0.0, 1.0),
            at(-r * 0.6, 0.95),
            at(-r, 0.82),
            at(-r, 0.18),
            at(-r * 0.7, 0.06),
        ]
    } else {
        let r = 0.09;
        vec![
            at(0.0, 0.0),
            at(r, 0.15),
            at(r, 0.78),
            at(0.2, 1.0),
            at(-0.2, 1.0),
            at(-r, 0.78),
            at(-r, 0.15),
        ]
    };
    let mut ring = pts;
    ring.push(ring[0]);
    c.polyline(&ring, 1.2, col);
}

/// A boxed legend (min corner, label): framed in `col`.
fn tag(c: &mut Canvas, a: Vec2, label: &str, col: u8) {
    let w = 6.0 + 4.6 * label.chars().count() as f32;
    c.frame(a, a + Vec2::new(w, 11.0), 1.0, col);
    text(c, a.x + w / 2.0, a.y + 5.5, label, 6.0, col, Align::Centre);
}

/// The weapons page (after the Rafale's): the aircraft's planform dashed blue, each station's
/// store over it where it hangs (the selected weapon's green, the others cyan, the tanks
/// white) with its rounds; the gun's box with its rounds right of the nose; the master mode
/// and the selected weapon's kind left (REAL, A/A, A/G), the selected weapon right.
fn wpns(p: &MfdParams, c: &mut Canvas) {
    c.clear(BLACK);
    let s = &p.stores;
    let selected = (!s.gun_selected).then_some(s.selected);
    // The planform, dashed.
    let outline = crate::loadout::layout(crate::aircraft::AircraftKind::Rafale).outline;
    for k in 0..outline.len() {
        let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
        c.dashed(plan(a.0, a.1), plan(b.0, b.1), 2.0, 2.0, 1.0, BLUE);
    }
    for (i, &(bay, rounds)) in s.stations.iter().enumerate() {
        let Some(o) = store_at(i) else { continue };
        let Some((k, bay)) = bay.and_then(|b| s.bays.get(b).map(|bay| (b, bay))) else {
            c.ring(o, 1.5, 1.0, GREY);
            continue;
        };
        if rounds == 0 {
            c.ring(o, 1.5, 1.0, GREY);
            continue;
        }
        let missile = bay.air_to_air || bay.weapon == crate::loadout::HAMMER as i32;
        let col = if Some(k) == selected {
            GREEN
        } else if bay.fuel_tank {
            WHITE
        } else {
            CYAN
        };
        store(c, o, missile, bay.fuel_tank, col);
        if rounds > 1 {
            let y = o.y + store_len(missile, bay.fuel_tank) / 2.0 + 5.0;
            text(c, o.x, y, &format!("{rounds}"), 5.5, col, Align::Centre);
        }
    }
    // The gun.
    let (a, b) = GUN_BOX;
    let gun_col = if s.gun_selected { GREEN } else { WHITE };
    c.frame(a, b, 1.0, gun_col);
    text(
        c,
        (a.x + b.x) / 2.0,
        (a.y + b.y) / 2.0,
        &format!("{}", s.gun_rounds.unwrap_or(0)),
        7.0,
        gun_col,
        Align::Centre,
    );
    c.stroke(Vec2::new(a.x, (a.y + b.y) / 2.0), plan(0.95, 6.6), 1.0, GREY);
    // The master mode and the selected weapon's kind, left.
    let bay = selected.and_then(|k| s.bays.get(k));
    let air = bay.is_some_and(|b| b.air_to_air) || s.gun_selected;
    let master = if p.state.av.sms_jett { "JETT" } else { "REAL" };
    text(c, 8.0, TAB + 12.0, master, 6.5, WHITE, Align::Left);
    tag(c, Vec2::new(6.0, TAB + 22.0), "A/A", if air { YELLOW } else { GREY });
    tag(c, Vec2::new(6.0, TAB + 37.0), "A/G", if bay.is_some() && !air { YELLOW } else { GREY });
    // The selected weapon, right.
    let line = match bay {
        Some(b) => format!("{} {}", b.short.to_uppercase(), b.count),
        None if s.gun_selected => "GUN".to_string(),
        None => "---".to_string(),
    };
    text(c, 225.0, TAB + 12.0, "SEL", 6.0, WHITE, Align::Right);
    text(c, 225.0, TAB + 22.0, &line, 6.5, GREEN, Align::Right);
}

// --- the engine page

/// The engine page (after the Rafale's): for each M88 a column of dials, N1 (the fan), T4
/// (the turbine temperature), N2 (the core) and A8 (the nozzle), its reading inside; between
/// the columns the fuel flows (tonnes an hour) and the oil pressures.
fn eng(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
    c.clear(BLACK);
    let Some((a, _)) = ac else { return };
    let e =
        crate::eng_page::Eng::of(crate::aircraft::AircraftKind::Rafale, a, p.constants.as_deref());
    let rows: [(&str, [f32; 2], (f32, f32), f32); 4] = [
        ("N1", [e.fan[0], e.fan[1]], (0.0, 110.0), 104.0),
        ("T4", [e.temp[0], e.temp[1]], (200.0, 1100.0), 1000.0),
        ("N2", [e.core[0], e.core[1]], (0.0, 110.0), 104.0),
        ("A8", [e.nozzle[0], e.nozzle[1]], (0.0, 100.0), f32::INFINITY),
    ];
    let r = 11.0;
    let a0 = 135f32.to_radians();
    let span = 270f32.to_radians();
    for (k, (name, v, (lo, hi), amber)) in rows.into_iter().enumerate() {
        let y = TAB + 20.0 + 32.0 * k as f32;
        for (i, x) in [36.0, units().x - 36.0].into_iter().enumerate() {
            let o = Vec2::new(x, y);
            let share = ((v[i] - lo) / (hi - lo)).clamp(0.0, 1.0);
            let col = if v[i] > amber { AMBER } else { GREEN };
            c.arc(o, r, a0, a0 + span, 1.0, DARK);
            if share > 0.0 {
                c.arc(o, r, a0, a0 + span * share, 2.4, col);
            }
            // The limit's tick.
            if amber.is_finite() {
                let t = a0 + span * ((amber - lo) / (hi - lo)).clamp(0.0, 1.0);
                let d = Vec2::new(t.cos(), t.sin());
                c.stroke(o + d * (r - 3.0), o + d * (r + 2.0), 1.2, WHITE);
            }
            text(c, x, y, &format!("{:.0}", v[i]), 5.5, WHITE, Align::Centre);
            text(c, x, y + r + 5.0, name, 5.0, WHITE, Align::Centre);
        }
    }
    let mid = units().x / 2.0;
    let flow = e.flow / 2.2046 / 1000.0 / e.engines.max(1) as f32;
    let y = TAB + 20.0;
    text(c, mid, y, "F/F", 7.0, WHITE, Align::Centre);
    text(c, mid - 26.0, y, &format!("{flow:.1}"), 7.0, GREEN, Align::Centre);
    text(c, mid + 26.0, y, &format!("{flow:.1}"), 7.0, GREEN, Align::Centre);
    text(c, mid - 26.0, y + 32.0, "L", 7.0, WHITE, Align::Centre);
    text(c, mid + 26.0, y + 32.0, "R", 7.0, WHITE, Align::Centre);
    text(c, mid, y + 64.0, "OIL", 7.0, WHITE, Align::Centre);
    text(c, mid - 26.0, y + 64.0, &format!("{:.0}", e.oil[0]), 7.0, GREEN, Align::Centre);
    text(c, mid + 26.0, y + 64.0, &format!("{:.0}", e.oil[1]), 7.0, GREEN, Align::Centre);
    text(c, mid, y + 96.0, "FUEL", 7.0, WHITE, Align::Centre);
    text(c, mid, y + 106.0, &format!("{:.0}", a.fuel / 2.2046), 7.0, GREEN, Align::Centre);
}

// --- the self-protection page

/// The countermeasures' bars: their names and what fills each (rounds).
const CM_FULL: [f32; 4] = [112.0, 4.0, 1.0, 32.0];

/// The self-protection page (after the Rafale's SPECTRA page): left its settings (the jammer
/// off or on, its EM jammer, laser warner and infrared jammer, inhibition, the threat library
/// and the dispensing programmes), the lit ones green; right the aircraft dashed blue in its
/// sectors' rings with the radars heard round it on their bearings (green searching, yellow
/// tracking, red launching), the countermeasures' bars under it: chaff (CD), decoys (EM),
/// the infrared jammer (EO) and flares (IR).
fn spectra(p: &MfdParams, c: &mut Canvas) {
    c.clear(BLACK);
    let cm = &*p.cm;
    let row = |k: usize| TAB + 12.0 + 19.0 * k as f32;
    // Settings: a name, then options boxed (lit green, else framed grey).
    let opts: [(&str, &[(&str, bool)]); 6] = [
        ("", &[("OFF", !cm.ecm), ("ON", cm.ecm)]),
        ("", &[("EM-J", cm.ecm), ("LAS", true), ("IR-D", cm.ir_jammer)]),
        ("INIB", &[("AUTO", true)]),
        ("SA", &[("SSA", true)]),
        ("MAN", &[]),
        ("1DIS", &[("4DIS", true)]),
    ];
    for (k, (name, boxes)) in opts.into_iter().enumerate() {
        let y = row(k);
        let mut x = 6.0;
        if !name.is_empty() {
            text(c, x, y, name, 6.0, WHITE, Align::Left);
            x += 5.6 * name.len() as f32 + 5.0;
        }
        if name == "MAN" {
            text(c, x, y, &format!("{}", cm.decoys.min(9)), 6.0, AMBER, Align::Left);
        }
        for &(label, lit) in boxes {
            let w = 6.0 + 5.6 * label.len() as f32;
            let (a, b) = (Vec2::new(x, y - 5.5), Vec2::new(x + w, y + 5.5));
            c.frame(a, b, 1.0, if lit { GREEN } else { GREY });
            text(c, x + w / 2.0, y, label, 6.0, if lit { GREEN } else { WHITE }, Align::Centre);
            x += w + 4.0;
        }
    }
    // The aircraft in its sectors' rings.
    let o = Vec2::new(162.0, 80.0);
    let k = 3.4;
    let outline = crate::loadout::layout(crate::aircraft::AircraftKind::Rafale).outline;
    let at = |(x, y): (f32, f32)| o + Vec2::new(x * k, (y - 7.7) * k);
    for i in 0..outline.len() {
        c.dashed(at(outline[i]), at(outline[(i + 1) % outline.len()]), 1.5, 1.5, 1.0, BLUE);
    }
    for (r, start) in [(32.0f32, 0.0f32), (40.0, 0.0), (48.0, 0.0)] {
        for side in [-1.0f32, 1.0] {
            let mid = -std::f32::consts::FRAC_PI_2 + side * (std::f32::consts::FRAC_PI_4 + start);
            c.arc(o, r, mid - 0.5, mid + 0.5, 1.0, DARK);
            let aft = std::f32::consts::FRAC_PI_2 + side * std::f32::consts::FRAC_PI_4;
            c.arc(o, r, aft - 0.45, aft + 0.45, 1.0, DARK);
        }
    }
    for e in &p.emitters.list {
        let col = if e.launch {
            RED
        } else if e.tracking {
            YELLOW
        } else {
            GREEN
        };
        let r = 24.0 + 24.0 * (e.range_km / e.lock_range_km.max(1.0)).clamp(0.0, 1.0);
        let q = o + Vec2::new(e.rel_bearing.sin(), -e.rel_bearing.cos()) * r;
        text(c, q.x, q.y, &e.label, 6.0, col, Align::Centre);
        if e.air {
            c.stroke(q + Vec2::new(-4.0, -5.0), q + Vec2::new(4.0, -5.0), 1.0, col);
        }
    }
    // The countermeasures' bars.
    let n =
        [cm.chaff as f32, cm.decoys as f32, if cm.ir_jammer { 1.0 } else { 0.0 }, cm.flares as f32];
    for (i, name) in ["CD", "EM", "EO", "IR"].into_iter().enumerate() {
        let x = 128.0 + 18.0 * i as f32 + if i >= 2 { 14.0 } else { 0.0 };
        let (top, bottom) = (134.0, 152.0);
        let fill = (n[i] / CM_FULL[i]).clamp(0.0, 1.0) * (bottom - top);
        c.frame(Vec2::new(x - 4.0, top), Vec2::new(x + 4.0, bottom), 1.0, GREEN);
        if fill > 0.0 {
            c.fill_rect(x as i32 - 3, (bottom - fill) as i32, 7, fill.ceil() as i32, GREEN);
        }
        text(c, x, bottom + 6.0, name, 5.5, GREEN, Align::Centre);
    }
}

// --- the head-level display's tactical situation

/// The head-level display's canvas (units): the MFDs' width, its lens's shape
/// (`cockpit3d::rafale_layout`).
pub const HLD_UNITS: Vec2 = Vec2::new(231.0, 272.0);
/// The situation's compass rose: its middle (the aircraft) and radius (units), and the range
/// out to it (km).
const ROSE_O: Vec2 = Vec2::new(115.5, 140.0);
const ROSE_R: f32 = 82.0;
const TAC_KM: f32 = 40.0;
const TAC_PER_KM: f32 = ROSE_R / TAC_KM;
/// Nautical miles a kilometre; feet a metre.
const NM_KM: f32 = 1.0 / 1.852;

/// The plan view of the situation for the aircraft at `own` (wu east, north) heading
/// `heading`: heading up, the aircraft in the rose's middle.
pub fn tac_view(own: bevy::math::DVec2, heading: f64) -> crate::avionics::HsdView {
    crate::avionics::HsdView {
        own,
        heading,
        origin: ROSE_O,
        scale: (TAC_PER_KM as f64) * crate::world::WU / 1000.0,
        radius: ROSE_R,
    }
}

/// The moving map's ground under the head-level display (`mfd::update_map_raster`): its map
/// units a canvas unit, the canvas's size (units) and how far its middle lies ahead of the
/// aircraft (units).
pub fn tac_map_area() -> (f64, Vec2, f32) {
    let per_unit = 1000.0 / (TAC_PER_KM as f64 * crate::world::WU) / 32.0;
    (per_unit, HLD_UNITS, ROSE_O.y - HLD_UNITS.y / 2.0)
}

/// A boxed legend (the display's buttons along its bottom): yellow on when `on`.
fn boxed(c: &mut Canvas, o: Vec2, label: &str, on: bool) {
    let half = Vec2::new(4.0 + 3.4 * label.len() as f32, 6.0);
    let col = if on { YELLOW } else { WHITE };
    c.frame(o - half, o + half, 1.0, col);
    text(c, o.x, o.y, label, 7.0, col, Align::Centre);
}

/// The tactical situation (after the Rafale's head-level display, filling its lens): over the
/// moving map (dark) the compass rose round the aircraft, heading up, its heading boxed over
/// it; the route and its waypoint, the air tracks and the threats' rings; the steering to the
/// waypoint top left (bearing / nautical miles), the safety height, the speed and the
/// waypoint's number, bearing and range top right; the display's mode buttons along the
/// bottom. The lens's edges cut its corners: everything stays well inside.
fn tac(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
    c.clear(BLACK);
    let Some((a, pos)) = ac else { return };
    let (e, n, _) = crate::world::bevy_to_wu(pos.0);
    let heading = a.euler().0 as f64;
    let view = tac_view(bevy::math::DVec2::new(e, n), heading);
    let o = ROSE_O;
    // The moving map, dark (`MfdState::rafale_tac_shown` keeps its raster).
    if !p.state.av.declutter {
        p.draw_tsd_map(c, &view, true);
    }
    // Threats and tracks (under the rose's ticks).
    for k in p.contacts.shown() {
        let q = view.to_screen(k.east, k.north);
        match k.kind {
            ContactKind::GroundRadar | ContactKind::Ship => {
                if let Some(t) = k.threat.filter(|t| t.ring && !k.friendly) {
                    c.ring(q, t.km * TAC_PER_KM, 1.2, RED);
                    text(c, q.x, q.y, "S", 6.0, RED, Align::Centre);
                }
            }
            ContactKind::Aircraft | ContactKind::Drone if k.seen => {
                let col = match k.identity {
                    Some(true) => GREEN,
                    Some(false) => YELLOW,
                    None => WHITE,
                };
                let hd = (k.heading as f32 / 65536.0) * std::f32::consts::TAU - heading as f32;
                track(c, q, hd, col);
            }
            _ => {}
        }
    }
    // The route and the waypoint steered to.
    let wps: Vec<Vec2> =
        p.waypoints.points.iter().map(|w| view.to_screen(w.east, w.north)).collect();
    for pair in wps.windows(2) {
        c.stroke(pair[0], pair[1], 1.0, WHITE);
    }
    for (i, &q) in wps.iter().enumerate() {
        let current = i == p.waypoints.current;
        let col = if current { CYAN } else { WHITE };
        c.ring(q, 2.5, 1.2, col);
        text(c, q.x + 6.0, q.y, &format!("WP{}", i + 1), 6.0, col, Align::Left);
    }
    if let Some(&q) = wps.get(p.waypoints.current) {
        c.stroke(o, q, 1.2, CYAN);
    }
    rose(c, heading);
    // The steering top left: the waypoint's bearing and range.
    let wp = p.waypoints.points.get(p.waypoints.current);
    let (brg, nm) = wp.map_or((0, 0.0), |w| {
        let (de, dn) = (w.east - e, w.north - n);
        let b = (de.atan2(dn).to_degrees().rem_euclid(360.0).round() as i32) % 360;
        (b, (de.hypot(dn) * crate::world::WU / 1000.0) as f32 * NM_KM)
    });
    // Top right: the safety height, the speed.
    let safety = ((a.ground_altitude + 1000.0) / 100.0).round() * 100.0;
    readouts(c, (brg, nm, p.waypoints.current + 1), safety, a.knots());
}

/// A track of a menu scene's tactical situation (`tac_scene`): where it is from the aircraft
/// (km right, ahead), its heading off the nose (rad), friendly or not.
pub struct SceneTrack {
    pub at: Vec2,
    pub heading: f32,
    pub friendly: bool,
}

/// The tactical situation of a menu scene (`menu_scene::duel`): the tracks, a threat's ring
/// (km right, ahead; its radius), the missile on its way (km), the waypoint (bearing rad off
/// the nose, km).
pub fn tac_scene(
    c: &mut Canvas,
    heading: f64,
    knots: f32,
    tracks: &[SceneTrack],
    threat: (Vec2, f32),
    missile: Option<Vec2>,
    waypoint: (f32, f32),
) {
    c.reset_clip();
    c.clear(BLACK);
    let on = |km: Vec2| ROSE_O + Vec2::new(km.x, -km.y) * TAC_PER_KM;
    let q = on(threat.0);
    c.ring(q, threat.1 * TAC_PER_KM, 1.2, RED);
    text(c, q.x, q.y, "S", 6.0, RED, Align::Centre);
    let w = on(Vec2::new(waypoint.0.sin(), waypoint.0.cos()) * waypoint.1);
    c.stroke(ROSE_O, w, 1.2, CYAN);
    c.ring(w, 2.5, 1.2, CYAN);
    text(c, w.x + 6.0, w.y, "WP2", 6.0, CYAN, Align::Left);
    for t in tracks {
        track(c, on(t.at), t.heading, if t.friendly { GREEN } else { YELLOW });
    }
    if let Some(m) = missile {
        let m = on(m);
        c.stroke(ROSE_O, m, 1.0, RED);
        c.circle(m.x, m.y, 1.8, RED);
    }
    rose(c, heading);
    let brg = (heading + waypoint.0 as f64).to_degrees().rem_euclid(360.0).round() as i32 % 360;
    readouts(c, (brg, waypoint.1 * NM_KM, 2), 1200.0, knots);
}

/// An air track: its half circle, open aft, and its heading stroke (`hd`: rad off up).
fn track(c: &mut Canvas, q: Vec2, hd: f32, col: u8) {
    let dir = Vec2::new(hd.sin(), -hd.cos());
    let side = Vec2::new(-dir.y, dir.x);
    c.arc(q, 4.0, hd - std::f32::consts::PI, hd, 1.2, col);
    c.stroke(q - side * 4.0, q + side * 4.0, 1.2, col);
    c.stroke(q, q + dir * 9.0, 1.2, col);
}

/// The situation's compass rose round the aircraft, `heading` (rad) up and boxed over it.
fn rose(c: &mut Canvas, heading: f64) {
    let o = ROSE_O;
    // Its ring, ticks every 5 degrees (longer every 10), numbers every 30.
    let hdg = heading.to_degrees();
    c.ring(o, ROSE_R, 1.4, WHITE);
    for k in 0..72 {
        let d = k as f64 * 5.0;
        let off = (d - hdg).to_radians() as f32;
        let dir = Vec2::new(off.sin(), -off.cos());
        let len = if k % 2 == 0 { 7.0 } else { 3.5 };
        c.stroke(o + dir * ROSE_R, o + dir * (ROSE_R - len), 1.2, WHITE);
        if k % 6 == 0 {
            let v = k / 2;
            let label = if v == 0 { "N".to_string() } else { format!("{v:02}") };
            let q = o + dir * (ROSE_R - 15.0);
            text(c, q.x, q.y, &label, 8.0, WHITE, Align::Centre);
        }
    }
    // The aircraft in the middle.
    c.polyline(
        &[
            o + Vec2::new(0.0, -8.0),
            o + Vec2::new(6.0, 6.0),
            o + Vec2::new(-6.0, 6.0),
            o + Vec2::new(0.0, -8.0),
        ],
        1.4,
        WHITE,
    );
    // The heading, boxed over the rose.
    let hv = (hdg.rem_euclid(360.0).round() as i32) % 360;
    c.fill_rect((o.x - 16.0) as i32, 20, 32, 16, BLACK);
    c.frame(Vec2::new(o.x - 16.0, 20.0), Vec2::new(o.x + 16.0, 36.0), 1.2, WHITE);
    text(c, o.x, 28.0, &format!("{hv:03}"), 9.0, WHITE, Align::Centre);
    c.stroke(Vec2::new(o.x, 36.0), Vec2::new(o.x, o.y - ROSE_R - 2.0), 1.2, WHITE);
}

/// The situation's readouts: the waypoint's bearing (degrees), range (nautical miles) and
/// number, the safety height (feet), the speed (knots); the mode buttons.
fn readouts(c: &mut Canvas, (brg, nm, number): (i32, f32, usize), safety: f32, knots: f32) {
    let (w, h) = (HLD_UNITS.x, c.h as f32);
    text(c, 16.0, 28.0, &format!("{brg:03}° / {nm:03.0}"), 7.0, CYAN, Align::Left);
    // Top right: the safety height, the speed, the waypoint's number, bearing and range.
    let x = w - 14.0;
    text(c, x, 22.0, &format!("SFTY {safety:.0}"), 6.5, YELLOW, Align::Right);
    text(c, x, 33.0, &format!("- {TAC_KM:.0} +"), 6.5, YELLOW, Align::Right);
    text(c, x, 44.0, &format!("{knots:03.0} KT"), 6.5, YELLOW, Align::Right);
    text(c, 16.0, 40.0, &format!("N{number:03}"), 6.0, CYAN, Align::Left);
    text(c, 16.0, 50.0, &format!("B{brg:03}"), 6.0, CYAN, Align::Left);
    text(c, 16.0, 60.0, &format!("R{:.0}", nm.min(999.0)), 6.0, CYAN, Align::Left);
    // The mode buttons along the bottom (inside the lens's narrower foot).
    let y = h - 28.0;
    boxed(c, Vec2::new(w / 2.0 - 40.0, y), "BTM", false);
    boxed(c, Vec2::new(w / 2.0, y), "MOV", true);
    boxed(c, Vec2::new(w / 2.0 + 40.0, y), "T", false);
}
