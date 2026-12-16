//! The Rafale's small screens: the touch menu and the autopilot display under it left of the
//! left lateral display; the standby attitude display (the F-35C's standby display,
//! `f35::isfd`: speed and altitude beside the horizon, the heading under it) and the fuel display
//! under it right of the right one.

use bevy::prelude::*;

use super::Effect;
use super::pages::{BLACK, CYAN, GREEN, GREY, WHITE, YELLOW};
use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use crate::input::Action;
use crate::mfd::{MfdCmd, MfdParams, MfdSide};

/// The touch menu's canvas (units, texels a unit: a portrait screen, 3 by 4), the autopilot
/// display's (landscape, 4 by 3) and the fuel display's (its glass, 74 by 64.5 mm).
pub const MENU_CANVAS: (usize, usize, usize) = (75, 100, 2);
pub const AP_CANVAS: (usize, usize, usize) = (80, 60, 2);
pub const FUEL_CANVAS: (usize, usize, usize) = (80, 70, 2);

pub fn menu_units() -> Vec2 {
    Vec2::new(MENU_CANVAS.0 as f32, MENU_CANVAS.1 as f32)
}

pub fn ap_units() -> Vec2 {
    Vec2::new(AP_CANVAS.0 as f32, AP_CANVAS.1 as f32)
}

/// The touch menu's keys (after the Rafale's): its first page's UPD, COM, IFF / A/A, A/S, EMC
/// / APP, FPL, page 2; its second page's NAV, A/P, NVG / JAM, DCY, MAP / CAUT, TGT, page 3; its
/// third page's SOI, FLIR, NEAR / NEXT, NONE, WPN / DTL, (none), page 1: the sensors and the
/// targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    /// The navigation updated: on to the next steerpoint.
    Upd,
    Com,
    Iff,
    AirToAir,
    AirToSurface,
    /// Emission control: the radar to standby and back.
    Emc,
    /// The approach: the ILS.
    App,
    /// The flight plan: the navigation page on the left display.
    Fpl,
    Nav,
    Autopilot,
    Nvg,
    Jam,
    Decoy,
    Map,
    Caution,
    Target,
    /// The sensor of interest over to the next display with a picture that can be it.
    Soi,
    /// The pod's infrared picture on and off.
    Flir,
    Near,
    /// The next target.
    Next,
    /// The target dropped.
    NoTarget,
    /// The next weapon.
    Weapon,
    /// The target's detail view.
    Detail,
    /// A key with nothing on it.
    Blank,
    Page(u8),
}

const PAGES: [[MenuKey; 9]; 3] = {
    use MenuKey::*;
    [
        [Upd, Com, Iff, AirToAir, AirToSurface, Emc, App, Fpl, Page(1)],
        [Nav, Autopilot, Nvg, Jam, Decoy, Map, Caution, Target, Page(2)],
        [Soi, Flir, Near, Next, NoTarget, Weapon, Detail, Blank, Page(0)],
    ]
};

/// The touch menu's page `page` (the last for any past it).
fn page_keys(page: u8) -> [MenuKey; 9] {
    PAGES[(page as usize).min(PAGES.len() - 1)]
}

impl MenuKey {
    pub fn label(self) -> &'static str {
        use MenuKey::*;
        match self {
            Upd => "UPD",
            Com => "COM",
            Iff => "IFF",
            AirToAir => "A/A",
            AirToSurface => "A/S",
            Emc => "EMC",
            App => "APP",
            Fpl => "FPL",
            Nav => "NAV",
            Autopilot => "A/P",
            Nvg => "NVG",
            Jam => "JAM",
            Decoy => "DCY",
            Map => "MAP",
            Caution => "CAUT",
            Target => "TGT",
            Soi => "SOI",
            Flir => "FLIR",
            Near => "NEAR",
            Next => "NEXT",
            NoTarget => "NONE",
            Weapon => "WPN",
            Detail => "DTL",
            Blank => "",
            Page(1) => ">2",
            Page(2) => ">3",
            Page(_) => ">1",
        }
    }

    /// What the key does (None: nothing).
    pub fn effect(self) -> Option<Effect> {
        use MenuKey::*;
        Some(match self {
            Upd => Effect::Action(Action::NextWaypoint),
            Com => Effect::Action(Action::RadioMenu),
            Iff => Effect::Action(Action::Iff),
            AirToAir => Effect::Action(Action::HudAir),
            AirToSurface => Effect::Action(Action::HudGnd),
            Emc => Effect::Mfd(MfdCmd::RadarStandby),
            App => Effect::Action(Action::Ils),
            Fpl => Effect::Format(MfdSide::Left, crate::avionics::Format::Hsi),
            Nav => Effect::Action(Action::HudNav),
            Autopilot => Effect::Action(Action::Autopilot),
            Nvg => Effect::Action(Action::Nvg),
            Jam => Effect::Action(Action::Ecm),
            Decoy => Effect::Action(Action::Decoy),
            Map => Effect::Action(Action::Maps),
            Caution => Effect::Action(Action::MasterCaution),
            Target | Near => Effect::Action(Action::NearestTarget),
            Soi => Effect::Mfd(MfdCmd::SwapSoi),
            Flir => Effect::Mfd(MfdCmd::Flir),
            Next => Effect::Action(Action::SelectTarget),
            NoTarget => Effect::Action(Action::ClearTarget),
            Weapon => Effect::Action(Action::SelectWeapon),
            Detail => Effect::Action(Action::Detail),
            Blank => return None,
            Page(p) => Effect::MenuPage(p),
        })
    }
}

/// A key's cell (min, max): `k` of nine, three to a row, the clock's row under them.
fn key_rect(k: usize) -> (Vec2, Vec2) {
    let (col, row) = ((k % 3) as f32, (k / 3) as f32);
    let a = Vec2::new(col * 25.0, row * KEY_H);
    (a, a + Vec2::new(25.0, KEY_H))
}

/// The touch menu's rows' height (units): three of keys, the clock's.
const KEY_H: f32 = 25.0;

/// The touch menu key doing `effect` (the tutorial's arrow): its middle (units) on page `page`
/// when it has one, else the middle of that page's key turning to the next page that has.
pub fn menu_key_for(effect: Effect, page: u8) -> Option<Vec2> {
    let on = |p: u8| page_keys(p).iter().position(|k| k.effect() == Some(effect));
    let mid = |k: usize| {
        let (a, b) = key_rect(k);
        (a + b) / 2.0
    };
    if let Some(k) = on(page) {
        return Some(mid(k));
    }
    (0..PAGES.len() as u8).any(|p| on(p).is_some()).then(|| mid(8))
}

/// The middle of the autopilot display's engage key (units).
pub fn ap_engage_key() -> Vec2 {
    ap_key(0).0
}

/// The key at a point of the touch menu (units) on page `page`.
pub fn menu_key_at(at: Vec2, page: u8) -> Option<MenuKey> {
    (0..9).find_map(|k| {
        let (a, b) = key_rect(k);
        (at.x >= a.x && at.x <= b.x && at.y >= a.y && at.y <= b.y).then(|| page_keys(page)[k])
    })
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// Draws the touch menu (after the Rafale's): its page's nine keys in a white grid, their
/// legends white, a lit one yellow with a black legend; the mission's clock under them.
pub fn draw_menu(c: &mut Canvas, p: &MfdParams, page: u8, hud: crate::hud::HudMode) {
    c.clear(BLACK);
    for (k, key) in page_keys(page).into_iter().enumerate() {
        let (a, b) = key_rect(k);
        let lit = matches!(
            (key, hud),
            (MenuKey::AirToAir, crate::hud::HudMode::Air)
                | (MenuKey::AirToSurface, crate::hud::HudMode::Gnd)
                | (MenuKey::Nav, crate::hud::HudMode::Nav)
        ) || (key == MenuKey::Emc && p.state.av.radar_standby)
            || (key == MenuKey::Flir && p.state.flir);
        if lit {
            c.fill_rect(
                a.x as i32 + 2,
                a.y as i32 + 2,
                (b.x - a.x) as i32 - 3,
                (b.y - a.y) as i32 - 3,
                YELLOW,
            );
        }
        let mid = (a + b) / 2.0;
        let label = key.label();
        let h = if label.len() > 3 { 5.0 } else { 6.0 };
        text(c, mid.x, mid.y, label, h, if lit { BLACK } else { WHITE }, Align::Centre);
    }
    // The grid: the columns down the keys, the rows across.
    for x in [25.0, 50.0] {
        c.stroke(Vec2::new(x, 2.0), Vec2::new(x, 3.0 * KEY_H - 2.0), 1.2, WHITE);
    }
    for k in 1..=3 {
        let y = k as f32 * KEY_H;
        c.stroke(Vec2::new(2.0, y), Vec2::new(73.0, y), 1.2, WHITE);
    }
    let t = p.clock.start_seconds + p.clock.elapsed.unwrap_or(0.0) * p.clock.rate.max(1.0);
    let (h, m, s) = crate::mfd::hms(t);
    let y = 3.0 * KEY_H + 12.5;
    text(c, 6.0, y, "T", 6.5, WHITE, Align::Left);
    text(c, 71.0, y, &format!("{h:02}:{m:02}:{s:02}"), 6.0, WHITE, Align::Right);
}

/// The autopilot display's keys (touched): the autopilot on and off; the altitude hold (or
/// the terrain following) and the navigation it flies, lit while it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApKey {
    Engage,
    Alt,
    Nav,
}

const AP_KEYS: [ApKey; 3] = [ApKey::Engage, ApKey::Alt, ApKey::Nav];

/// An autopilot key's middle (units) and its half width and height.
fn ap_key(k: usize) -> (Vec2, Vec2) {
    (Vec2::new(14.0 + 26.0 * k as f32, 15.0), Vec2::new(12.0, 9.0))
}

/// The autopilot key at a point of its display (units).
pub fn ap_key_at(at: Vec2) -> Option<ApKey> {
    (0..AP_KEYS.len()).find_map(|k| {
        let (o, h) = ap_key(k);
        ((at - o).abs().cmple(h + Vec2::splat(1.0)).all()).then_some(AP_KEYS[k])
    })
}

impl ApKey {
    pub fn effect(self) -> Effect {
        // Each key engages (or leaves) the one autopilot: it holds the height (or follows the
        // terrain) and steers to the waypoint.
        Effect::Action(Action::Autopilot)
    }
}

/// A hexagon key (after the Rafale's autopilot keys): lit green with a black legend, else
/// green outline and legend.
fn hex_key(c: &mut Canvas, o: Vec2, h: Vec2, label: &str, lit: bool) {
    let pts = [
        o + Vec2::new(-h.x, 0.0),
        o + Vec2::new(-h.x * 0.55, -h.y),
        o + Vec2::new(h.x * 0.55, -h.y),
        o + Vec2::new(h.x, 0.0),
        o + Vec2::new(h.x * 0.55, h.y),
        o + Vec2::new(-h.x * 0.55, h.y),
    ];
    if lit {
        for k in 1..pts.len() - 1 {
            c.triangle([pts[0], pts[k], pts[k + 1]], GREEN);
        }
    }
    let mut ring = pts.to_vec();
    ring.push(pts[0]);
    c.polyline(&ring, 1.2, GREEN);
    let lines: Vec<&str> = label.split('\n').collect();
    let n = lines.len() as f32;
    for (i, l) in lines.iter().enumerate() {
        let y = o.y + (i as f32 - (n - 1.0) / 2.0) * 6.0;
        text(
            c,
            o.x,
            y,
            l,
            if n > 1.0 { 4.2 } else { 5.5 },
            if lit { BLACK } else { GREEN },
            Align::Centre,
        );
    }
}

/// Draws the autopilot display (after the Rafale's): its three hexagon keys, A/P, ALT (TF
/// while it follows the terrain) and NAV, over the table of what it holds: the height (feet),
/// the speed (knots), the waypoint's bearing and its number.
pub fn draw_ap(c: &mut Canvas, p: &MfdParams) {
    c.clear(BLACK);
    let Ok((a, _)) = p.aircraft.single() else { return };
    let on = a.autopilot();
    for (k, key) in AP_KEYS.into_iter().enumerate() {
        let (o, h) = ap_key(k);
        let label = match key {
            ApKey::Engage => "A/P",
            ApKey::Alt if a.terrain_following() => "TF",
            ApKey::Alt => "ALT\nSEL",
            ApKey::Nav => "NAV",
        };
        hex_key(c, o, h, label, on);
    }
    let held =
        if on && !a.terrain_following() { feet_of_view_z(a.autopilot_alt) } else { a.altitude };
    let hdg = (a.waypoint_bearing / 65536.0 * 360.0).rem_euclid(360.0).round() as i32 % 360;
    let cols = [
        ("ALT", format!("{:.0}", (held / 100.0).round() * 100.0)),
        ("KT", format!("{:.0}", a.knots())),
        ("HDG", format!("{hdg:03}")),
        ("WP", format!("{}", p.waypoints.current + 1)),
    ];
    let (y0, y1, y2) = (30.0, 42.0, 56.0);
    c.stroke(Vec2::new(2.0, y0), Vec2::new(78.0, y0), 1.0, WHITE);
    for (i, (name, v)) in cols.iter().enumerate() {
        let x0 = 2.0 + 19.0 * i as f32;
        if i > 0 {
            c.stroke(Vec2::new(x0, y0), Vec2::new(x0, y2), 1.0, WHITE);
        }
        let mid = x0 + 9.5;
        text(c, mid, (y0 + y1) / 2.0, name, 5.0, CYAN, Align::Centre);
        text(c, mid, (y1 + y2) / 2.0, v, if v.len() > 3 { 3.8 } else { 5.0 }, WHITE, Align::Centre);
    }
    c.stroke(Vec2::new(2.0, y1), Vec2::new(78.0, y1), 1.0, GREY);
}

/// Feet of a compressed altitude (`flight::view_z`).
fn feet_of_view_z(v: f32) -> f32 {
    if v < 8192.0 {
        v
    } else if v < 12288.0 {
        8192.0 + (v - 8192.0) * 2.0
    } else {
        16384.0 + (v - 12288.0) * 4.0
    }
}

/// The feeder tanks' fuel each (kg): what of the fuel inside they hold.
const FEEDER_KG: f32 = 541.0;
/// Pounds a kilogram.
const LB_KG: f32 = 2.2046;

/// Draws the fuel display (after the Rafale's, under its standby display): the two feeder
/// tanks' bars left and right with their fuel over them, the total and the fuel flow between
/// them, the engines' core speeds (N2) under them. Kilograms and tonnes an hour; the total
/// amber at the bingo, red under it.
pub fn draw_fuel(c: &mut Canvas, p: &MfdParams) {
    c.clear(BLACK);
    let Ok((a, _)) = p.aircraft.single() else { return };
    let k = p.constants.as_deref();
    let bingo = k.map_or(2000.0, |k| k.bingo);
    let e = crate::eng_page::Eng::of(crate::aircraft::AircraftKind::Rafale, a, k);
    let total = a.fuel / LB_KG;
    let feeder = (total / 2.0).min(FEEDER_KG);
    let col = if a.fuel < bingo * 0.8 {
        super::pages::RED
    } else if a.fuel < bingo {
        super::pages::AMBER
    } else {
        GREEN
    };
    let (w, h) = (FUEL_CANVAS.0 as f32, FUEL_CANVAS.1 as f32);
    // The feeders' bars, full at FEEDER_KG.
    let (top, bottom) = (10.0, 54.0);
    for x in [4.0, w - 14.0] {
        let fill = (feeder / FEEDER_KG).clamp(0.0, 1.0) * (bottom - top);
        c.frame(Vec2::new(x, top), Vec2::new(x + 10.0, bottom), 1.0, GREEN);
        c.fill_rect(x as i32 + 1, (bottom - fill) as i32, 9, fill as i32, GREEN);
        c.stroke(
            Vec2::new(x + 10.0, bottom - 0.2 * (bottom - top)),
            Vec2::new(x + 13.0, bottom - 0.2 * (bottom - top)),
            1.0,
            WHITE,
        );
        text(c, x + 5.0, 5.0, &format!("{feeder:.0}"), 5.0, GREEN, Align::Centre);
    }
    text(c, w / 2.0, 5.0, "FEEDERS", 4.6, WHITE, Align::Centre);
    text(c, w / 2.0, 17.0, "TOTAL", 5.5, WHITE, Align::Centre);
    text(c, w / 2.0, 25.0, &format!("{total:.0}"), 6.5, col, Align::Centre);
    text(c, w / 2.0, 35.0, "FUEL FLOW", 5.0, WHITE, Align::Centre);
    text(c, w / 2.0, 43.0, &format!("{:.1}", e.flow / LB_KG / 1000.0), 6.5, GREEN, Align::Centre);
    // The engines' core speeds under the bars.
    c.stroke(Vec2::new(2.0, 58.0), Vec2::new(w - 2.0, 58.0), 1.0, WHITE);
    for (i, x) in [9.0, w - 9.0].into_iter().enumerate() {
        text(
            c,
            x,
            64.0,
            &format!("{:.0}", e.core[i.min(e.engines.saturating_sub(1))]),
            7.0,
            GREEN,
            Align::Centre,
        );
    }
    text(c, w / 2.0, 64.0, "N2", 5.0, WHITE, Align::Centre);
    let _ = h;
}
