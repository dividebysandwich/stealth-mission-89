//! The F-35C's stores page (SMS, its weapons page), drawn after the real one: the aircraft from
//! above, its nose cut off by the page's top, its stores drawn on their stations over it (the
//! bays' four, the wing pylons'; the selected weapon's green) with the stations' numbers over
//! them, the gun on the left shoulder; the selected weapon and whether it is ready in a box
//! across the wings' trailing edges, the chaff and flares left in a box over the tail; the bays
//! seen from ahead under it, their stations and doors; the doors OPEN or CLOSED on the left, the
//! master mode top left. The stations are numbered as the F-35's are (the bays' 4, 5, 7 and 8).
//! Laid out on any page, clear of the bezel labels (the side ones keep the page's edges, the top
//! and bottom ones their bands).

use bevy::prelude::*;

use super::pages::{AMBER, BLACK, CYAN, GREEN, GREY, WHITE};
use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use crate::mfd::MfdParams;

/// The label bands along the page's top and bottom, and the side labels' room.
const BAND: f32 = 16.0;
const SIDE: f32 = 40.0;

// The drawing's units: the real page's, traced from a photograph of it: x across from the
// middle (right positive), y down from the page's top under its header (where the nose is cut
// off). The planform's half (the left one mirrored) runs to y 538, the bays' front view under it
// to y 720 (its doors open); it is 444 units across.
const WIDTH: f32 = 444.0;
const HEIGHT: f32 = 720.0;

/// The planform's outline, one side (x out), from the cut at the top down the fuselage, round
/// the wing and the stabilator to the nozzle.
const OUTLINE: [(f32, f32); 11] = [
    (85.0, 0.0),
    (85.0, 175.0),
    (222.0, 265.0),
    (215.0, 345.0),
    (85.0, 380.0),
    (90.0, 400.0),
    (142.0, 475.0),
    (139.0, 503.0),
    (30.0, 530.0),
    (22.0, 538.0),
    (0.0, 538.0),
];

/// The lines inside the outline, one side: the leading edge flap's hinge, the flaperon's, the
/// fin seen from above (its root and its tip).
const LINES: [[(f32, f32); 2]; 4] = [
    [(85.0, 195.0), (216.0, 283.0)],
    [(85.0, 360.0), (214.0, 327.0)],
    [(85.0, 385.0), (25.0, 530.0)],
    [(62.0, 392.0), (12.0, 528.0)],
];

/// The eight stations across (their stores' middles): two pylons under each wing, two stations
/// in each bay (the bombs' outboard, the missiles' inboard), and the F-35's numbers for them.
const STATION_X: [f32; 8] = [-165.0, -120.0, -64.0, -27.0, 27.0, 64.0, 120.0, 165.0];
const STATION_NUMBER: [u32; 8] = [2, 3, 4, 5, 7, 8, 9, 10];
/// A store's middle (y) and length, a bomb's and a missile's, and their stations' numbers' row.
const STORE_Y: f32 = 235.0;
const PYLON_Y: f32 = 255.0;
const BOMB_LEN: f32 = 160.0;
const MISSILE_LEN: f32 = 180.0;
const NUMBER_Y: f32 = 123.0;
/// The boxes: the selected weapon's middle, the countermeasures' top and bottom.
const SELECTED_Y: f32 = 353.0;
const CM_BOX: (f32, f32) = (392.0, 538.0);

/// The station's number as the F-35's (eight stations), else counted from 1.
fn number(i: usize, n: usize) -> u32 {
    if n == 8 { STATION_NUMBER[i] } else { i as u32 + 1 }
}

/// A station's store's middle across.
fn station_x(i: usize, n: usize) -> f32 {
    if n == 8 {
        return STATION_X[i];
    }
    let t = (i as f32 + 0.5) / n.max(1) as f32;
    (t - 0.5) * 2.0 * 165.0
}

/// A bay's station (the four in the middle of eight).
fn in_bay(i: usize, n: usize) -> bool {
    n == 8 && (2..6).contains(&i)
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// Fills a convex polygon (a fan from its first point).
fn fill(c: &mut Canvas, pts: &[Vec2], col: u8) {
    for k in 1..pts.len().saturating_sub(1) {
        c.triangle([pts[0], pts[k], pts[k + 1]], col);
    }
}

/// A store from above, nose up, its middle at `o`, `len` long (`k` pixels a unit): a bomb with
/// its rounded nose, its body and its tail kit's fins; a missile thin and pointed, its wings
/// halfway and its fins at the tail.
fn store(c: &mut Canvas, o: Vec2, len: f32, missile: bool, col: u8) {
    let (top, bottom) = (o.y - len / 2.0, o.y + len / 2.0);
    let at = |x: f32, y: f32| Vec2::new(o.x + x * len, top + y * len);
    if missile {
        let r = 0.022;
        fill(c, &[at(0.0, 0.0), at(r, 0.08), at(r, 0.94), at(-r, 0.94), at(-r, 0.08)], col);
        // Its wings and its fins.
        fill(c, &[at(0.0, 0.40), at(0.06, 0.52), at(-0.06, 0.52)], col);
        fill(c, &[at(0.0, 0.84), at(0.07, 1.0), at(-0.07, 1.0)], col);
        return;
    }
    let r = 0.075;
    // The nose rounded (an ogive in a few sides), the body down to the tail kit.
    let nose: Vec<Vec2> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0 * std::f32::consts::PI;
            at(-r * t.cos(), 0.24 - 0.24 * t.sin())
        })
        .collect();
    let mut body = vec![at(r, 0.24), at(r, 0.78), at(r * 0.7, 0.86), at(-r * 0.7, 0.86)];
    body.push(at(-r, 0.78));
    body.push(at(-r, 0.24));
    fill(c, &body, col);
    let mut pts = vec![at(0.0, 0.24)];
    pts.extend(nose);
    fill(c, &pts, col);
    // The tail kit: its band and its fins.
    let band = [at(r * 0.7, 0.86), at(r * 0.7, 0.93), at(-r * 0.7, 0.93), at(-r * 0.7, 0.86)];
    fill(c, &band, col);
    fill(c, &[at(0.0, 0.86), at(r * 1.6, 1.0), at(-r * 1.6, 1.0)], col);
    let _ = bottom;
}

/// The drawing scaled into a page `w` x `h` between the side labels and the label bands, its
/// top against the top band (the nose cut off there): pixels a unit, and a unit's point on the
/// page.
fn place(w: f32, h: f32) -> (f32, impl Fn(f32, f32) -> Vec2) {
    let (top, bottom) = (BAND + 2.0, h - BAND - 4.0);
    let k = ((w - 2.0 * SIDE) / WIDTH).min((bottom - top) / HEIGHT);
    (k, move |x: f32, y: f32| Vec2::new(w / 2.0 + x * k, top + y * k))
}

/// A store's middle (y) and length on station `i` of `n` (units).
fn store_span(i: usize, n: usize, missile: bool) -> (f32, f32) {
    let (y, len) = if missile {
        (STORE_Y, MISSILE_LEN)
    } else {
        (STORE_Y + (MISSILE_LEN - BOMB_LEN) / 2.0, BOMB_LEN)
    };
    (if in_bay(i, n) { y } else { y - STORE_Y + PYLON_Y }, len)
}

/// Where a touch selects a weapon on a page `w` x `h`: each loaded station's store with its
/// number over it and its mark in the bays' view, the gun (x, y, width, height; the station's
/// index, `stealth_sim::SELECT_GUN` the gun).
pub fn zones(st: &crate::hud::Stores, w: f32, h: f32) -> Vec<([f32; 4], u8)> {
    let (k, at) = place(w, h);
    let rect = |a: Vec2, b: Vec2| [a.x, a.y, b.x - a.x, b.y - a.y];
    let mut out = Vec::new();
    if st.gun_rounds.is_some() {
        out.push((rect(at(-62.0, 34.0), at(-32.0, 110.0)), stealth_sim::SELECT_GUN));
    }
    let n = st.stations.len();
    // Half a station's width: as far as halfway to its neighbour, at least a finger's.
    let half = (18.0 * k).max(5.0) / k;
    for (i, &(bay, count)) in st.stations.iter().enumerate() {
        let Some(bb) = bay.and_then(|b| st.bays.get(b)).filter(|_| count > 0) else { continue };
        let x = station_x(i, n);
        let (y, len) = store_span(i, n, bb.air_to_air);
        let num = NUMBER_Y + if in_bay(i, n) { 0.0 } else { PYLON_Y - STORE_Y };
        out.push((rect(at(x - half, num - 14.0), at(x + half, y + len / 2.0)), i as u8));
        if let Some(&(mx, my, _)) = in_bay(i, n).then(|| &BAY_MARKS[i - 2]) {
            out.push((rect(at(mx - 16.0, my - 30.0), at(mx + 16.0, my + 16.0)), i as u8));
        }
    }
    out
}

/// The bays' stations in their view from ahead: across, down, a bomb's (large).
const BAY_MARKS: [(f32, f32, bool); 4] =
    [(-44.0, 645.0, true), (-10.0, 660.0, false), (40.0, 665.0, false), (75.0, 650.0, true)];

/// Draws the page on `c`.
pub fn draw(p: &MfdParams, c: &mut Canvas) {
    c.clear(BLACK);
    let st = &p.stores;
    let (w, h) = (c.w as f32, c.h as f32);
    let th = 7.0;
    let line = 1.0;
    let a = p.aircraft.single().ok().map(|(a, _)| a);
    // The master mode, top left under the labels (over the side labels' first row).
    let master = super::pcd::master_mode(&p.state);
    let master = if p.state.av.sms_jett { "S-J" } else { master };
    text(c, 4.0, BAND + 7.0, &format!("SMS {master}"), th, GREEN, Align::Left);
    let (k, at) = place(w, h);
    // The planform: its outline, its flaps' hinges and fins.
    for sx in [-1.0f32, 1.0] {
        let pts: Vec<Vec2> = OUTLINE.iter().map(|&(x, y)| at(sx * x, y)).collect();
        c.polyline(&pts, line, WHITE);
        for [p0, p1] in LINES {
            c.stroke(at(sx * p0.0, p0.1), at(sx * p1.0, p1.1), line, WHITE);
        }
    }
    // The gun on the left shoulder (green while it is the selected weapon).
    if let Some(rounds) = st.gun_rounds {
        let col = if st.gun_selected { GREEN } else { WHITE };
        let (g0, g1) = (at(-54.0, 42.0), at(-40.0, 102.0));
        c.frame(g0, g1, line, col);
        for y in [62.0, 82.0] {
            c.stroke(at(-54.0, y), at(-40.0, y), line, col);
        }
        if rounds == 0 {
            c.stroke(g0, g1, line, GREY);
        }
    }
    // The stores on their stations, the numbers over them.
    let n = st.stations.len();
    // Selective jettison (S-J): the station chosen to jettison lit amber instead.
    let jett = p.state.av.sms_jett;
    let sel = (!st.gun_selected && !jett).then_some(st.selected);
    let mut ready = None;
    for (i, &(bay, count)) in st.stations.iter().enumerate() {
        let x = station_x(i, n);
        let num = number(i, n);
        let b = bay.and_then(|b| st.bays.get(b).map(|bb| (b, bb))).filter(|_| count > 0);
        match b {
            Some((g, bb)) => {
                let lit =
                    if jett { p.state.av.jett_station == Some(i as u8) } else { sel == Some(g) };
                if lit && ready.is_none() {
                    ready = Some((num, bb.short.clone()));
                }
                let col = match (lit, jett) {
                    (true, true) => AMBER,
                    (true, false) => GREEN,
                    _ => WHITE,
                };
                let (y, len) = store_span(i, n, bb.air_to_air);
                store(c, at(x, y), len * k, bb.air_to_air, col);
                let ny = at(0.0, NUMBER_Y + if in_bay(i, n) { 0.0 } else { PYLON_Y - STORE_Y }).y;
                text(c, at(x, 0.0).x, ny, &format!("{num}"), th, col, Align::Centre);
            }
            None if in_bay(i, n) => {
                text(
                    c,
                    at(x, 0.0).x,
                    at(0.0, NUMBER_Y).y,
                    &format!("{num}"),
                    th,
                    GREY,
                    Align::Centre,
                );
            }
            None => {}
        }
    }
    // The selected weapon (ready when there is one) across the wings' trailing edges.
    let label = match (&ready, st.gun_selected, st.gun_rounds) {
        (Some((n, short)), ..) if jett => format!("JETT STA{n} {short}"),
        _ if jett => "S-J SELECT STATION".to_string(),
        (Some((n, short)), ..) => format!("STA{n} {short} - RDY"),
        (None, true, Some(r)) => format!("GUN {r} - RDY"),
        _ => "NO WPN SELECTED".to_string(),
    };
    let mid = at(0.0, SELECTED_Y);
    let bw = (crate::font::stroke_width(&label, th) + th * 1.5).max(240.0 * k);
    let bh = (2.0 * th).max(50.0 * k);
    let lo = mid - Vec2::new(bw, bh) / 2.0;
    c.fill_rect(lo.x as i32, lo.y as i32, bw as i32, bh as i32, BLACK);
    c.frame(lo, lo + Vec2::new(bw, bh), line, GREEN);
    text(c, mid.x, mid.y, &label, th, GREEN, Align::Centre);
    // The chaff and flares left in a tall box over the tail, the lines in its top.
    let cm = [format!("CHAFF {:>3}", p.cm.chaff), format!("FLARE {:>3}", p.cm.flares)];
    let cw = (crate::font::stroke_width(&cm[0], th) + th * 1.5).max(130.0 * k);
    let (c0, c1) = (at(0.0, CM_BOX.0).y, at(0.0, CM_BOX.1).y.max(at(0.0, CM_BOX.0).y + 4.0 * th));
    let lo = Vec2::new(w / 2.0 - cw / 2.0, c0);
    c.fill_rect(lo.x as i32, lo.y as i32, cw as i32, (c1 - c0) as i32, BLACK);
    c.frame(lo, Vec2::new(lo.x + cw, c1), line, WHITE);
    for (j, s) in cm.iter().enumerate() {
        text(c, w / 2.0, c0 + th * (1.3 + 1.6 * j as f32), s, th, WHITE, Align::Centre);
    }
    // The bays from ahead: the wings, the fuselage's broad back with the canopy, the two bays
    // under it (their stations, the bombs' large, the missiles' small), the doors hanging open.
    let open = a.is_some_and(|a| a.bay_open);
    for sx in [-1.0f32, 1.0] {
        c.stroke(at(sx * 207.0, 588.0), at(sx * 82.0, 602.0), line, WHITE);
        let back = [(82.0, 602.0), (60.0, 584.0), (30.0, 574.0), (0.0, 571.0)];
        let pts: Vec<Vec2> = back.iter().map(|&(x, y)| at(sx * x, y)).collect();
        c.polyline(&pts, line, WHITE);
        // The bay: its outer wall down to its rounded floor, along to the keel.
        let bay = [(82.0, 602.0), (70.0, 662.0), (56.0, 676.0), (6.0, 680.0), (0.0, 668.0)];
        let pts: Vec<Vec2> = bay.iter().map(|&(x, y)| at(sx * x, y)).collect();
        c.polyline(&pts, line, WHITE);
        if open {
            c.stroke(at(sx * 70.0, 662.0), at(sx * 92.0, 700.0), line * 1.5, CYAN);
            c.stroke(at(sx * 6.0, 680.0), at(sx * 16.0, 718.0), line * 1.5, CYAN);
        }
    }
    c.stroke(at(0.0, 600.0), at(0.0, 668.0), line, WHITE);
    let canopy = at(-37.0, 592.0);
    let r = (8.0 * k).max(1.5);
    let dot: Vec<Vec2> = (0..12)
        .map(|i| canopy + Vec2::from_angle(i as f32 / 12.0 * std::f32::consts::TAU) * r)
        .collect();
    fill(c, &dot, GREEN);
    if n == 8 {
        for (i, (x, y, big)) in BAY_MARKS.into_iter().enumerate() {
            let s = 2;
            let (bay, count) = st.stations[s + i];
            let loaded = bay.is_some() && count > 0;
            let lit = loaded && bay == sel;
            let col = if lit {
                GREEN
            } else if loaded {
                WHITE
            } else {
                GREY
            };
            let q = at(x, y);
            let r = (if big { 10.0 } else { 6.0 } * k).max(2.0);
            if big {
                c.frame(q - Vec2::splat(r), q + Vec2::splat(r), line, col);
            }
            if loaded {
                let x = r * if big { 0.6 } else { 1.0 };
                c.stroke(q - Vec2::splat(x), q + Vec2::splat(x), line * 1.5, col);
                c.stroke(q + Vec2::new(-x, x), q + Vec2::new(x, -x), line * 1.5, col);
            }
            let num = format!("{}", number(s + i, n));
            text(c, q.x, q.y - r - th * 0.9, &num, th * 0.85, col, Align::Centre);
        }
    }
    // The doors, OPEN or CLOSED (the one they are boxed), on the left over the bays' view.
    let dy = (at(0.0, 560.0).y - th * 4.5).max(h * 0.55);
    text(c, 4.0, dy, "DOORS", th, CYAN, Align::Left);
    for (j, (name, on)) in [("OPEN", open), ("CLOSED", !open)].into_iter().enumerate() {
        let y = dy + th * 1.5 * (j + 1) as f32;
        text(c, 4.0, y, name, th, CYAN, Align::Left);
        if on {
            let tw = crate::font::stroke_width(name, th);
            c.frame(Vec2::new(2.5, y - th * 0.75), Vec2::new(5.5 + tw, y + th * 0.75), line, CYAN);
        }
    }
}
