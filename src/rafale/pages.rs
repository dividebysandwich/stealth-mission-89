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
pub const GREEN: u8 = 10;
pub const CYAN: u8 = 11;
pub const RED: u8 = 13;
pub const WHITE: u8 = 15;
pub const YELLOW: u8 = 17;
pub const AMBER: u8 = 18;

/// The tab bands' height (canvas units).
pub const TAB: f32 = 15.0;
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

/// A lateral display's canvas (units: an MFD's, `mfd::HIRES`).
pub fn units() -> Vec2 {
    Vec2::new(crate::mfd::HIRES.0 as f32, crate::mfd::HIRES.1 as f32)
}

/// The formats the Rafale's displays show.
pub fn has(f: Format) -> bool {
    BOTTOM_TABS.iter().chain(&TOP_TABS).any(|t| t.1 == f) || f == Format::Hsd
}

/// A tab's rectangle (min, max): `k` of `n` along the top or the bottom.
fn tab_rect(k: usize, n: usize, top: bool) -> (Vec2, Vec2) {
    let u = units();
    let w = u.x / n as f32;
    let y0 = if top { 0.0 } else { u.y - TAB };
    (Vec2::new(k as f32 * w, y0), Vec2::new((k + 1) as f32 * w, y0 + TAB))
}

/// The tab at a point of a lateral display (units).
pub fn tab_at(at: Vec2) -> Option<Format> {
    for (top, tabs) in [(true, &TOP_TABS[..]), (false, &BOTTOM_TABS[..])] {
        for (k, &(_, f)) in tabs.iter().enumerate() {
            let (a, b) = tab_rect(k, tabs.len(), top);
            if at.x >= a.x && at.x < b.x && at.y >= a.y && at.y < b.y {
                return Some(f);
            }
        }
    }
    None
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// The lateral display's tab bands over its page: the page's tab lit (green on dark), the
/// others cyan in their frames.
pub fn chrome(c: &mut Canvas, f: Format) {
    let u = units();
    c.fill_rect(0, 0, u.x as i32, TAB as i32, BLACK);
    c.fill_rect(0, (u.y - TAB) as i32, u.x as i32, TAB as i32 + 1, BLACK);
    for (top, tabs) in [(true, &TOP_TABS[..]), (false, &BOTTOM_TABS[..])] {
        for (k, &(label, tf)) in tabs.iter().enumerate() {
            let (a, b) = tab_rect(k, tabs.len(), top);
            let (a, b) = (a + Vec2::splat(1.5), b - Vec2::splat(1.5));
            let on = tf == f;
            if on {
                c.fill_rect(a.x as i32, a.y as i32, (b.x - a.x) as i32, (b.y - a.y) as i32, DARK);
            }
            c.frame(a, b, 1.0, if on { GREEN } else { GREY });
            let mid = (a + b) / 2.0;
            text(c, mid.x, mid.y, label, 7.0, if on { GREEN } else { CYAN }, Align::Centre);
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
        Format::Fuel | Format::Tews => crate::f35::pages::draw_own(p, f, c, ac, true),
        Format::Hsd if side == MfdSide::Third => {
            tac(p, c, ac);
            true
        }
        _ => false,
    }
}

// --- the weapons page

/// The stores' row: their middle's height, the drawings' length and the station numbers'
/// height (units).
const STORE_Y: f32 = 70.0;
const STORE_LEN: f32 = 62.0;
const NUMBER_Y: f32 = 112.0;
/// The gun's box (min, max).
const GUN_BOX: (Vec2, Vec2) = (Vec2::new(6.0, 136.0), Vec2::new(70.0, 158.0));

fn station_x(i: usize, n: usize) -> f32 {
    (i as f32 + 0.5) / n.max(1) as f32 * units().x
}

/// The station (or `SELECT_GUN`) touched at a point of the weapons page.
pub fn station_at(at: Vec2, n: usize) -> Option<u8> {
    let (a, b) = GUN_BOX;
    if at.x >= a.x && at.x <= b.x && at.y >= a.y && at.y <= b.y {
        return Some(stealth_sim::SELECT_GUN);
    }
    if !(TAB..NUMBER_Y + 8.0).contains(&at.y) || n == 0 {
        return None;
    }
    let i = (at.x / units().x * n as f32).floor() as usize;
    (i < n).then_some(i as u8)
}

/// Fills a convex polygon (a fan from its first point).
fn fill(c: &mut Canvas, pts: &[Vec2], col: u8) {
    for k in 1..pts.len().saturating_sub(1) {
        c.triangle([pts[0], pts[k], pts[k + 1]], col);
    }
}

/// A store's side view, nose up, its middle at `o`: a missile thin with its strakes and
/// fins, a tank fat and round-ended, a bomb in between with its tail kit.
fn store(c: &mut Canvas, o: Vec2, missile: bool, tank: bool, col: u8) {
    let len = if tank { STORE_LEN * 1.15 } else { STORE_LEN };
    let at = |x: f32, y: f32| Vec2::new(o.x + x * len, o.y - len / 2.0 + y * len);
    if missile {
        let r = 0.028;
        fill(c, &[at(0.0, 0.0), at(r, 0.07), at(r, 0.97), at(-r, 0.97), at(-r, 0.07)], col);
        fill(c, &[at(0.0, 0.35), at(0.07, 0.72), at(-0.07, 0.72)], col);
        fill(c, &[at(0.0, 0.85), at(0.08, 1.0), at(-0.08, 1.0)], col);
    } else if tank {
        let r = 0.075;
        fill(
            c,
            &[at(0.0, 0.0), at(r, 0.15), at(r, 0.85), at(0.0, 1.0), at(-r, 0.85), at(-r, 0.15)],
            col,
        );
    } else {
        let r = 0.06;
        fill(c, &[at(0.0, 0.0), at(r, 0.12), at(r, 0.85), at(-r, 0.85), at(-r, 0.12)], col);
        fill(c, &[at(0.0, 0.78), at(0.11, 1.0), at(-0.11, 1.0)], col);
        fill(c, &[at(0.0, 0.10), at(0.07, 0.30), at(-0.07, 0.30)], col);
    }
}

/// The weapons page (after the Rafale's): the stations across, each with its stores' side
/// view and how many (the selected weapon's green, the others white), the station numbers
/// under them; the selected weapon's name and rounds; the gun's box with its rounds.
fn wpns(p: &MfdParams, c: &mut Canvas) {
    c.clear(BLACK);
    let s = &p.stores;
    let n = s.stations.len();
    let selected = (!s.gun_selected).then_some(s.selected);
    // The aircraft's line across behind the pylons.
    let u = units();
    c.stroke(Vec2::new(8.0, TAB + 12.0), Vec2::new(u.x - 8.0, TAB + 12.0), 1.0, GREY);
    for (i, &(bay, rounds)) in s.stations.iter().enumerate() {
        let x = station_x(i, n);
        c.stroke(Vec2::new(x, TAB + 12.0), Vec2::new(x, TAB + 20.0), 1.0, GREY);
        let Some(b) = bay.and_then(|b| s.bays.get(b).map(|bay| (b, bay))) else {
            text(c, x, NUMBER_Y, &format!("{}", i + 1), 6.0, GREY, Align::Centre);
            continue;
        };
        let (k, bay) = b;
        let col = if Some(k) == selected {
            GREEN
        } else if rounds == 0 {
            GREY
        } else {
            WHITE
        };
        if rounds > 0 {
            store(c, Vec2::new(x, STORE_Y), bay.air_to_air, bay.fuel_tank, col);
        }
        if rounds > 1 {
            text(
                c,
                x,
                STORE_Y + STORE_LEN / 2.0 + 8.0,
                &format!("X{rounds}"),
                6.0,
                col,
                Align::Centre,
            );
        }
        text(c, x, NUMBER_Y, &format!("{}", i + 1), 6.0, col, Align::Centre);
        if Some(k) == selected {
            let (a, b) = (Vec2::new(x - 9.0, NUMBER_Y - 5.0), Vec2::new(x + 9.0, NUMBER_Y + 5.0));
            c.frame(a, b, 1.0, GREEN);
        }
    }
    // The selected weapon.
    let line = match selected.and_then(|k| s.bays.get(k)) {
        Some(b) => format!("SEL {}  {}", b.short.to_uppercase(), b.count),
        None if s.gun_selected => "SEL GUN".to_string(),
        None => "SEL ---".to_string(),
    };
    text(c, u.x / 2.0, 128.0, &line, 8.0, GREEN, Align::Centre);
    let (a, b) = GUN_BOX;
    c.frame(a, b, 1.0, if s.gun_selected { GREEN } else { GREY });
    let gun = format!("GUN {}", s.gun_rounds.unwrap_or(0));
    text(
        c,
        (a.x + b.x) / 2.0,
        (a.y + b.y) / 2.0,
        &gun,
        7.0,
        if s.gun_selected { GREEN } else { WHITE },
        Align::Centre,
    );
    let master = if p.state.av.sms_jett { "JETT" } else { "SIM" };
    text(c, u.x - 8.0, 147.0, master, 7.0, CYAN, Align::Right);
}

// --- the head-level display's tactical situation

/// The situation's range (km from the aircraft to its arc), and the vertical profile's ceiling
/// (thousands of feet).
const TAC_KM: f64 = 80.0;
const PROFILE_KFT: f32 = 45.0;

/// The tactical situation (after the Rafale's head-level display): the heading arc over the
/// aircraft's half of the plan view, the route, the air tracks and the threat rings in it;
/// under it a close-up of the locked target (left) and the vertical profile of the tracks
/// against the aircraft's height (right).
fn tac(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
    c.clear(BLACK);
    let u = units();
    let Some((a, pos)) = ac else { return };
    let (e, n, _) = crate::world::bevy_to_wu(pos.0);
    let heading = a.euler().0 as f64;
    let split = 118.0;
    let o = Vec2::new(u.x / 2.0, split - 6.0);
    let radius = split - 14.0;
    let size = Vec2::new(u.x, u.y);
    let mut view = crate::avionics::HsdView::new(
        bevy::math::DVec2::new(e, n),
        heading,
        TAC_KM as f32,
        false,
        size,
    );
    view.origin = o;
    view.scale = radius as f64 / (TAC_KM * 1000.0 / crate::world::WU);
    view.radius = radius;
    // The heading arc: ticks every 5 degrees, numbers every 30 (in tens, N for north).
    let hdg = heading.to_degrees();
    c.set_clip(0, 0, u.x as i32, split as i32);
    for k in -18..=18 {
        let d = (hdg / 5.0).round() * 5.0 + k as f64 * 5.0;
        let off = (d - hdg).to_radians();
        if off.abs() > 1.45 {
            continue;
        }
        let dir = Vec2::new(off.sin() as f32, -(off.cos() as f32));
        let big = (d.rem_euclid(30.0)).abs() < 0.01;
        c.stroke(o + dir * radius, o + dir * (radius - if big { 6.0 } else { 3.0 }), 1.0, WHITE);
        if big {
            let v = d.rem_euclid(360.0).round() as i32;
            let label = if v == 0 { "N".to_string() } else { format!("{:02}", v / 10) };
            let q = o + dir * (radius + 6.0);
            text(c, q.x, q.y, &label, 6.0, WHITE, Align::Centre);
        }
    }
    c.arc(
        o,
        radius,
        -std::f32::consts::FRAC_PI_2 - 1.45,
        -std::f32::consts::FRAC_PI_2 + 1.45,
        1.0,
        YELLOW,
    );
    c.arc(
        o,
        radius / 2.0,
        -std::f32::consts::FRAC_PI_2 - 1.45,
        -std::f32::consts::FRAC_PI_2 + 1.45,
        1.0,
        DARK,
    );
    // The route.
    let wps: Vec<Vec2> =
        p.waypoints.points.iter().map(|w| view.to_screen(w.east, w.north)).collect();
    if let Some(&q) = wps.get(p.waypoints.current) {
        c.stroke(o, q, 1.0, CYAN);
        c.ring(q, 3.0, 1.0, CYAN);
    }
    for pair in wps.windows(2) {
        c.dashed(pair[0], pair[1], 3.0, 3.0, 1.0, GREY);
    }
    // Threats and tracks.
    let px_per_km = (view.scale * 1000.0 / crate::world::WU) as f32;
    let mut profile = Vec::new();
    for k in p.contacts.shown() {
        let q = view.to_screen(k.east, k.north);
        match k.kind {
            ContactKind::GroundRadar | ContactKind::Ship => {
                if let Some(t) = k.threat.filter(|t| t.ring && !k.friendly) {
                    c.ring(q, t.km * px_per_km, 1.0, RED);
                }
            }
            ContactKind::Aircraft | ContactKind::Drone if k.seen => {
                let col = match k.identity {
                    Some(true) => GREEN,
                    Some(false) => YELLOW,
                    None => WHITE,
                };
                let dir = {
                    let h = (k.heading as f32 / 65536.0) * std::f32::consts::TAU - heading as f32;
                    Vec2::new(h.sin(), -h.cos())
                };
                c.frame(q - Vec2::splat(2.5), q + Vec2::splat(2.5), 1.0, col);
                c.stroke(q, q + dir * 7.0, 1.0, col);
                let km = ((k.east - e).hypot(k.north - n) * crate::world::WU / 1000.0) as f32;
                profile.push((km, k.alt * 3.28084 / 1000.0, col));
            }
            _ => {}
        }
    }
    c.reset_clip();
    // The aircraft.
    c.polyline(
        &[o + Vec2::new(-5.0, 5.0), o + Vec2::new(0.0, -5.0), o + Vec2::new(5.0, 5.0)],
        1.2,
        GREEN,
    );
    // The split and the lower boxes.
    c.stroke(Vec2::new(0.0, split + 2.0), Vec2::new(u.x, split + 2.0), 1.2, WHITE);
    c.stroke(Vec2::new(62.0, split + 2.0), Vec2::new(62.0, u.y), 1.2, WHITE);
    let zc = Vec2::new(31.0, split + 31.0);
    c.ring(zc, 24.0, 1.0, GREY);
    let target = p.state.av.soi.is_some();
    if target {
        c.frame(zc - Vec2::splat(4.0), zc + Vec2::splat(4.0), 1.0, YELLOW);
    }
    // The vertical profile: 0 to the ceiling up, 0 to the situation's range across.
    let (x0, x1, y0, y1) = (78.0, u.x - 6.0, u.y - 8.0, split + 10.0);
    c.stroke(Vec2::new(x0, y0), Vec2::new(x1, y0), 1.0, GREEN);
    c.stroke(Vec2::new(x0, y0), Vec2::new(x0, y1), 1.0, GREEN);
    for (k, label) in [(0.0, "0"), (15.0, "15"), (30.0, "30"), (45.0, "45")] {
        let y = y0 + (y1 - y0) * k / PROFILE_KFT;
        text(c, x0 - 3.0, y, label, 5.5, GREEN, Align::Right);
    }
    let at = |km: f32, kft: f32| {
        Vec2::new(
            x0 + (x1 - x0) * (km / TAC_KM as f32).clamp(0.0, 1.0),
            y0 + (y1 - y0) * (kft / PROFILE_KFT).clamp(0.0, 1.0),
        )
    };
    let own = at(0.0, a.altitude / 1000.0);
    c.stroke(own, Vec2::new(x1, own.y), 1.0, WHITE);
    c.triangle(
        [own + Vec2::new(-4.0, -3.0), own + Vec2::new(-4.0, 3.0), own + Vec2::new(1.0, 0.0)],
        GREEN,
    );
    for (km, kft, col) in profile {
        let q = at(km, kft);
        c.frame(q - Vec2::splat(2.0), q + Vec2::splat(2.0), 1.0, col);
    }
}
