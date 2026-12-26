//! The F-15E's display pages after the DCS F-15E guide's pictures (MENU 1, p54-55; their
//! MPCD colours p61): the ADI (p823), the HSI (p822), the TSD over its moving map (p824), the
//! engine page (p55), the A/A radar's B-scope (p280-310), the A/G radar's real beam map and
//! high resolution patch (p321-352, the ground map's page with the F-15E's data), TEWS (p761)
//! and the black page under the HUD repeater. The targeting pod's, the armament's and the
//! terrain following radar's pages are the shared ones.
//!
//! Every page is drawn in colour: on the green MPDs the canvas goes through the phosphor
//! (`canvas::Phosphor`), so a page picks its fills by `mono` where the two differ (the ADI's
//! sky and ground).

use crate::avionics::{self, Format, HsdView};
use crate::canvas::Canvas;
use crate::flight::Aircraft;
use crate::font::{Align, Fonts, stroke_text_at};
use crate::mfd::{MfdParams, MfdSide};
use crate::world::{WorldPos, bevy_to_wu};
use bevy::math::DVec2;
use bevy::prelude::*;

// The displays' palette indices (as `avionics`').
const BLACK: u8 = 5;
const DARK: u8 = 8;
const GREY: u8 = 7;
const NAVY: u8 = 2;
const BLUE: u8 = 9;
const GREEN: u8 = 10;
const CYAN: u8 = 11;
const RED: u8 = 13;
const WHITE: u8 = 15;
const YELLOW: u8 = 17;
const AMBER: u8 = 18;
const DEEP_RED: u8 = 16;

/// Feet per metre, knots per metre a second.
const FT: f32 = 3.28084;
const KT: f32 = 1.943_84;

/// Draws an F-15E page of its own on a display (false: the page is a shared one).
pub fn draw(
    p: &MfdParams,
    side: MfdSide,
    f: Format,
    c: &mut Canvas,
    ac: Option<(&Aircraft, &WorldPos)>,
    soi: bool,
    fonts: &Fonts,
) -> bool {
    let mono = super::mpd::mono(side);
    match f {
        Format::Adi => adi(c, ac, mono),
        Format::Hsi => hsi(p, c, ac),
        Format::Hsd => tsd(p, c, ac, soi, mono),
        Format::Eng => eng(p, c, ac),
        Format::Fcr => aa_radar(p, c, ac, soi),
        Format::Gm => ag_radar(p, c, ac, soi),
        Format::Tews => tews(p, c, ac),
        // The HUD repeater's symbols go over it (`cockpit3d::displays`).
        Format::Hud => c.clear(BLACK),
        _ => return false,
    }
    let _ = fonts;
    true
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, colour: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, 1.0, colour, align);
}

/// Degrees 0..359 of an angle (radians).
fn deg360(a: f32) -> i32 {
    (a.to_degrees().rem_euclid(360.0).round() as i32) % 360
}

// ------------------------------------------------------------------------------------------
// ADI

/// The attitude director indicator: the heading tape over a round attitude ball (on the MPCD
/// a blue sky and a tan ground in stripes; on the MPD black over a hatched ground), the
/// ladder every 10 degrees ("1-0"), the fixed W, the bank scale round its bottom with the
/// pointer, the airspeed's box left and the altitude's right.
pub(crate) fn adi(c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>, mono: bool) {
    c.clear(BLACK);
    let Some((a, _)) = ac else { return };
    let (heading, pitch, roll) = a.euler();
    let (w, h) = (c.w as f32, c.h as f32);
    // A small canvas (one of the F-35C's windows): the speed and altitude boxes in the top
    // corners either side of a shorter heading tape, the ball below them as large as fits, no
    // slip ball.
    let compact = h < 150.0 || w < 180.0;
    let top = if compact { 5.0 } else { 24.0 };
    let (box_w, box_h, box_text) = if compact { (30.0, 11.0, 5.5) } else { (0.0, 12.0, 7.0) };
    let (o, r) = if compact {
        let ball_top = top + 20.0;
        let r = ((h - ball_top - 13.0) / 2.0).min(w * 0.44);
        (Vec2::new(w / 2.0, ball_top + r), r)
    } else {
        (Vec2::new(w / 2.0, h * 0.54), h * 0.31)
    };
    // Pixels per degree of pitch: +-28 degrees inside the ball.
    let ppd = r / 28.0;
    let along = Vec2::new(roll.cos(), -roll.sin());
    let down = Vec2::new(-along.y, along.x);
    let horizon = o + down * (pitch.to_degrees() * ppd);
    // The ball's fill, row by row.
    let (x0, x1) = ((o.x - r).floor() as i32, (o.x + r).ceil() as i32);
    let (y0, y1) = ((o.y - r).floor() as i32, (o.y + r).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            if q.distance(o) > r {
                continue;
            }
            let s = (q - horizon).dot(down);
            let band = (s / 2.0).floor() as i32;
            let colour = match (s > 0.0, mono) {
                // MPCD: blue sky, tan ground, each in stripes along the horizon.
                (false, false) => {
                    if band % 2 == 0 {
                        BLUE
                    } else {
                        NAVY
                    }
                }
                (true, false) => {
                    if band % 2 == 0 {
                        AMBER
                    } else {
                        DEEP_RED
                    }
                }
                // MPD: the sky black, the ground hatched.
                (false, true) => BLACK,
                (true, true) => {
                    if band % 2 == 0 {
                        GREY
                    } else {
                        BLACK
                    }
                }
            };
            c.set(x, y, colour);
        }
    }
    c.ring(o, r, 1.3, WHITE);
    // The horizon across the ball, the ladder every 10 degrees inside it.
    let chord = |at: Vec2, half: f32| {
        let d = (at - o).dot(down);
        let reach = (r * r - d * d).max(0.0).sqrt().min(half);
        (at - along * reach, at + along * reach)
    };
    let (a0, a1) = chord(horizon, r);
    c.stroke(a0, a1, 1.6, WHITE);
    for k in (-8i32..=8).filter(|&k| k != 0) {
        let at = horizon - down * (k as f32 * 10.0 * ppd);
        if at.distance(o) > r * 0.86 {
            continue;
        }
        let half = r * if k % 2 == 0 { 0.22 } else { 0.14 };
        let (p0, p1) = (at - along * half, at + along * half);
        if k > 0 {
            c.stroke(p0, p1, 1.2, WHITE);
        } else {
            c.dashed(p0, p1, 3.0, 2.0, 1.2, WHITE);
        }
        let label = format!("{}-0", k.abs());
        let q = at - down * if k > 0 { 6.0 } else { -6.0 };
        text(c, q.x, q.y, &label, 6.0, WHITE, Align::Centre);
    }
    // The W: the aircraft, fixed.
    let s = r * 0.42;
    let wing: Vec<Vec2> = [
        (-1.0, 0.0),
        (-0.45, 0.0),
        (-0.22, 0.24),
        (0.0, 0.0),
        (0.22, 0.24),
        (0.45, 0.0),
        (1.0, 0.0),
    ]
    .iter()
    .map(|&(x, y)| o + Vec2::new(x, y) * s)
    .collect();
    c.polyline(&wing, 1.8, WHITE);
    // The bank scale round the ball's bottom (10, 20, 30, 45, 60 degrees) and its pointer.
    for d in [-60.0f32, -45.0, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 45.0, 60.0] {
        let t = (90.0 - d).to_radians();
        let dir = Vec2::new(t.cos(), t.sin());
        let len = if d.abs() < 1.0 || d.abs() == 30.0 || d.abs() == 60.0 { 7.0 } else { 4.0 };
        c.stroke(o + dir * (r + 2.0), o + dir * (r + 2.0 + len), 1.2, WHITE);
    }
    let t = std::f32::consts::FRAC_PI_2 + roll;
    let dir = Vec2::new(t.cos(), t.sin());
    let side = Vec2::new(-dir.y, dir.x);
    let tip = o + dir * (r + 2.0);
    c.triangle([tip, tip + dir * 8.0 + side * 4.0, tip + dir * 8.0 - side * 4.0], WHITE);
    // The slip indicator under it.
    if !compact {
        let base = Vec2::new(o.x, (o.y + r + 18.0).min(h - 24.0));
        c.frame(base - Vec2::new(14.0, 4.0), base + Vec2::new(14.0, 4.0), 1.0, WHITE);
        c.circle(base.x, base.y, 3.0, WHITE);
    }
    // The heading tape on top: tens of degrees labelled, 5 degree ticks, the caret.
    let px_deg = 2.2;
    let tape_half = if compact { w / 2.0 - box_w - 6.0 } else { w * 0.32 };
    let hd = heading.to_degrees();
    for k in -20..=20 {
        let d = (hd / 5.0).round() * 5.0 + k as f32 * 5.0;
        let x = w / 2.0 + (d - hd) * px_deg;
        if (x - w / 2.0).abs() > tape_half {
            continue;
        }
        let ten = (d.rem_euclid(360.0) / 10.0).round() as i32 % 36;
        if (d.rem_euclid(10.0)) < 0.5 {
            c.stroke(Vec2::new(x, top + 6.0), Vec2::new(x, top + 11.0), 1.0, WHITE);
            // (A label kept clear of the small canvas' boxes.)
            if !compact || (x - w / 2.0).abs() <= tape_half - 6.0 {
                text(c, x, top, &format!("{ten:02}"), 6.0, WHITE, Align::Centre);
            }
        } else {
            c.stroke(Vec2::new(x, top + 8.0), Vec2::new(x, top + 11.0), 1.0, WHITE);
        }
    }
    let caret = Vec2::new(w / 2.0, top + 12.0);
    c.polyline(&[caret + Vec2::new(-4.0, 6.0), caret, caret + Vec2::new(4.0, 6.0)], 1.2, WHITE);
    // The airspeed (knots) and the altitude (feet) in their boxes.
    let knots = format!("{}", a.knots().round() as i32);
    let alt = format!("{}", a.altitude.max(0.0).round() as i32);
    let ((x0, x1), (x2, x3), row) = if compact {
        let row = top + 6.0;
        ((2.0, 2.0 + box_w), (w - 2.0 - box_w, w - 2.0), row)
    } else {
        ((20.0, 54.0), (w - 62.0, w - 20.0), top + 20.0)
    };
    for ((x0, x1), v) in [((x0, x1), knots), ((x2, x3), alt)] {
        c.frame(Vec2::new(x0, row - box_h / 2.0), Vec2::new(x1, row + box_h / 2.0), 1.0, WHITE);
        text(c, (x0 + x1) / 2.0, row, &v, box_text, WHITE, Align::Centre);
    }
}

// ------------------------------------------------------------------------------------------
// HSI

/// The HSI: the compass rose with the heading at the lubber line, the bearing to the
/// steerpoint (cyan) and the course (green), the aircraft in the middle; the commanded
/// heading (amber) and the course left and right, the steerpoint's number, bearing, range and
/// time to go bottom right.
fn hsi(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
    c.clear(BLACK);
    let Some((a, pos)) = ac else { return };
    let (w, h) = (c.w as f32, c.h as f32);
    let heading = a.euler().0;
    let (e, n, _) = bevy_to_wu(pos.0);
    let own = DVec2::new(e, n);
    let wps = &p.waypoints;
    let steer = wps.target().map(|w| DVec2::new(w.east, w.north));
    let compass = |v: DVec2| v.x.atan2(v.y) as f32;
    let bearing = steer.map(|w| compass(w - own));
    let from = match wps.current {
        0 => None,
        i => wps.points.get(i - 1).map(|w| DVec2::new(w.east, w.north)),
    };
    let course = steer.zip(from).map(|(w, f)| compass(w - f)).or(bearing);
    let o = Vec2::new(w / 2.0, h * 0.52);
    let r = h * 0.33;
    let dir = |b: f32| Vec2::new((b - heading).sin(), -(b - heading).cos());
    for k in 0..72 {
        let b = (k as f32 * 5.0).to_radians();
        let len = if k % 2 == 0 { 6.0 } else { 3.0 };
        c.stroke(o + dir(b) * r, o + dir(b) * (r - len), 1.1, WHITE);
        if k % 6 == 0 {
            let label = match k * 5 {
                0 => "N".to_string(),
                90 => "E".to_string(),
                180 => "S".to_string(),
                270 => "W".to_string(),
                d => (d / 10).to_string(),
            };
            let q = o + dir(b) * (r - 13.0);
            text(c, q.x, q.y, &label, 7.0, WHITE, Align::Centre);
        }
    }
    let lubber = o - Vec2::Y * (r + 1.0);
    c.triangle([lubber, lubber + Vec2::new(-4.0, -7.0), lubber + Vec2::new(4.0, -7.0)], WHITE);
    // The commanded heading's bug (amber) on the rose: the bearing to the steerpoint.
    if let Some(b) = bearing {
        let d = dir(b);
        let side = Vec2::new(-d.y, d.x);
        let at = o + d * (r + 3.0);
        c.polyline(
            &[
                at + side * 4.0,
                at + side * 4.0 + d * 5.0,
                at - side * 4.0 + d * 5.0,
                at - side * 4.0,
            ],
            1.2,
            AMBER,
        );
        let head = o + d * (r - 16.0);
        c.stroke(o + d * (r * 0.35), head, 1.4, CYAN);
        c.triangle([head + d * 7.0, head + side * 4.0, head - side * 4.0], CYAN);
        c.stroke(o - d * (r * 0.35), o - d * (r - 16.0), 1.4, CYAN);
    }
    if let Some(crs) = course {
        let d = dir(crs);
        c.dashed(o - d * (r * 0.7), o + d * (r * 0.7), 4.0, 3.0, 1.0, GREEN);
    }
    // The aircraft: a small cross.
    c.stroke(o - Vec2::X * 6.0, o + Vec2::X * 6.0, 1.4, WHITE);
    c.stroke(o - Vec2::Y * 6.0, o + Vec2::Y * 6.0, 1.4, WHITE);
    // Commanded heading and course, the steerpoint's data.
    let deg = |b: Option<f32>| b.map_or("---".to_string(), |b| format!("{:03}", deg360(b)));
    let y = h * 0.30;
    text(c, 22.0, y, "CMD", 6.0, AMBER, Align::Left);
    text(c, 22.0, y + 8.0, "HDG", 6.0, AMBER, Align::Left);
    text(c, 22.0, y + 16.0, &deg(bearing), 6.0, AMBER, Align::Left);
    text(c, w - 22.0, y, "CRS", 6.0, WHITE, Align::Right);
    text(c, w - 22.0, y + 8.0, &deg(course), 6.0, WHITE, Align::Right);
    let nm = steer.map(|w| ((w - own).length() * crate::world::WU / 1852.0) as f32);
    let t = p.clock.start_seconds + p.clock.elapsed.unwrap_or(a.time);
    let ms = a.ground_knots() * 0.5144;
    let eta = nm.filter(|_| ms > 1.0).map_or("--:--:--".to_string(), |d| {
        let (hh, mm, ss) = crate::mfd::hms(t + d * 1852.0 / ms * p.clock.rate);
        format!("{hh:02}:{mm:02}:{ss:02}E")
    });
    let block = h - 44.0;
    let stpt = if steer.is_some() { format!("STR {}A", wps.current + 1) } else { "STR -".into() };
    text(c, w - 22.0, block, &stpt, 6.0, CYAN, Align::Right);
    let brg_rng =
        format!("{}/{}", deg(bearing), nm.map_or("--.-".to_string(), |d| format!("{d:.1}")));
    text(c, w - 22.0, block + 8.0, &brg_rng, 6.0, CYAN, Align::Right);
    text(c, w - 22.0, block + 16.0, &eta, 6.0, CYAN, Align::Right);
    // TACAN off (the game has none), left.
    text(c, 22.0, block + 4.0, "TCN OFF", 6.0, GREEN, Align::Left);
    text(c, 22.0, block + 12.0, "OFF/OFF", 6.0, RED, Align::Left);
}

// ------------------------------------------------------------------------------------------
// TSD

/// The tactical situation display: the moving map (decluttered: none) under the HSD's
/// symbols, the aircraft, the route, the threats, the cursor as the SOI.
fn tsd(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>, soi: bool, mono: bool) {
    let av = &p.state.av;
    let Some(view) = avionics::hsd_view(av, ac) else {
        c.clear(BLACK);
        return;
    };
    if av.declutter {
        c.clear(BLACK);
    } else {
        p.draw_tsd_map(c, &view, mono);
    }
    avionics::hsd_picture(p, c, view);
    tsd_aircraft(c, view);
    if soi {
        avionics::draw_cursor(c, av.hsd_cursor);
    }
}

/// The TSD's aircraft symbol at its origin.
fn tsd_aircraft(c: &mut Canvas, view: HsdView) {
    let o = view.origin;
    c.stroke(o + Vec2::new(0.0, -6.0), o + Vec2::new(0.0, 6.0), 1.6, WHITE);
    c.stroke(o + Vec2::new(-6.0, -1.0), o + Vec2::new(6.0, -1.0), 1.6, WHITE);
    c.stroke(o + Vec2::new(-3.0, 5.0), o + Vec2::new(3.0, 5.0), 1.4, WHITE);
}

// ------------------------------------------------------------------------------------------
// ENG

/// The engine page: a table of both engines' speed, turbine temperature, fuel flow, nozzle
/// and oil pressure, the cruise data under it, the fuel at the end of the route.
fn eng(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
    c.clear(BLACK);
    let Some((a, _)) = ac else { return };
    let kind = p.state.av.aircraft;
    let e = crate::eng_page::Eng::of(kind, a, p.constants.as_deref());
    let (w, h) = (c.w as f32, c.h as f32);
    let (x0, xl, xr) = (w * 0.16, w * 0.60, w * 0.80);
    let mut y = 32.0;
    text(c, x0, y, "ENGINE", 7.0, WHITE, Align::Left);
    text(c, xl, y, "L", 7.0, WHITE, Align::Centre);
    text(c, xr, y, "R", 7.0, WHITE, Align::Centre);
    let per = (e.flow / e.engines.max(1) as f32).round();
    let rows: [(&str, [f32; 2]); 5] = [
        ("RPM %", [e.core[0], e.core[1]]),
        ("TEMP C", [e.temp[0], e.temp[1]]),
        ("FF/PPH", [per, per]),
        ("NOZ POS%", [e.nozzle[0], e.nozzle[1]]),
        ("OIL PSI", [e.oil[0], e.oil[1]]),
    ];
    for (label, v) in rows {
        y += 10.0;
        text(c, x0, y, label, 6.0, GREEN, Align::Left);
        text(c, xl, y, &format!("{:.0}", v[0]), 6.0, WHITE, Align::Centre);
        text(c, xr, y, &format!("{:.0}", v[1]), 6.0, WHITE, Align::Centre);
    }
    y += 14.0;
    text(c, w * 0.5, y, "CRUISE DATA", 7.0, WHITE, Align::Centre);
    // The range and the time the fuel left gives at this flow, the cruise's altitude (kft)
    // and Mach: the aircraft's.
    let hours = if e.flow > 1.0 { a.fuel / e.flow } else { 0.0 };
    let range_nm = hours * a.ground_knots();
    let mach = a.knots() / 661.5 * (1.0 + a.altitude.max(0.0) / 60_000.0);
    let cruise = [
        ("RANGE NM", format!("{:.0}", range_nm)),
        ("TIME HRS MIN", format!("{:02}:{:02}", hours as i32, (hours.fract() * 60.0) as i32)),
        ("COMMAND ALT KFT", format!("{:.0}", a.altitude.max(0.0) / 1000.0)),
        ("COMMAND MACH", format!("{mach:.2}")),
    ];
    for (label, v) in cruise {
        y += 10.0;
        text(c, x0, y, label, 6.0, GREEN, Align::Left);
        text(c, xr, y, &v, 6.0, WHITE, Align::Centre);
    }
    text(c, x0, h - 34.0, "END FUEL", 6.0, GREEN, Align::Left);
    text(c, x0, h - 26.0, &format!("{:.0}", e.fuel), 6.0, WHITE, Align::Left);
    if e.fire || e.hit {
        text(c, w * 0.5, 26.0, if e.fire { "FIRE" } else { "ENG DMG" }, 8.0, RED, Align::Centre);
    }
}

// ------------------------------------------------------------------------------------------
// A/A radar

/// The A/A radar's B-scope in its grid (four by four), the antenna's elevation caret down
/// the left and its azimuth along the bottom, the search hits and the lock (the shared
/// radar's), the lock's data on top, the range top right, the ground and true airspeeds
/// along the bottom.
fn aa_radar(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>, soi: bool) {
    use crate::aa_radar::GIMBAL;
    c.clear(BLACK);
    let av = &p.state.av;
    let (lo, hi) = avionics::fcr_scope();
    let range = av.fcr_range_m();
    c.frame(lo, hi, 1.0, GREEN);
    for k in 1..4 {
        let t = k as f32 / 4.0;
        let x = lo.x + (hi.x - lo.x) * t;
        let y = lo.y + (hi.y - lo.y) * t;
        c.stroke(Vec2::new(x, lo.y), Vec2::new(x, hi.y), 1.0, GREEN);
        c.stroke(Vec2::new(lo.x, y), Vec2::new(hi.x, y), 1.0, GREEN);
    }
    // The range top right, the channel's legend is the bezel's.
    text(c, hi.x - 2.0, lo.y - 8.0, avionics::fcr_range_label(av), 7.0, WHITE, Align::Right);
    let Some((a, _)) = ac else { return };
    let heading = deg360(a.euler().0);
    text(c, lo.x + 2.0, lo.y - 8.0, &format!("{heading:03}"), 7.0, WHITE, Align::Left);
    // The speeds along the bottom.
    let bottom = hi.y + 9.0;
    text(
        c,
        lo.x,
        bottom,
        &format!("G {}", a.ground_knots().round() as i32),
        6.0,
        WHITE,
        Align::Left,
    );
    text(c, hi.x, bottom, &format!("T {}", a.knots().round() as i32), 6.0, WHITE, Align::Right);
    let Some(radar) = p.aa_radar.as_deref().filter(|r| r.on) else {
        let mid = (lo + hi) / 2.0;
        let label = if av.radar_standby { "STBY" } else { "NO RAD" };
        text(c, mid.x, mid.y, label, 10.0, GREEN, Align::Centre);
        return;
    };
    // The antenna's carets: elevation left of the scope, azimuth under it.
    let x = avionics::fcr_point(radar.beam, 0.0).x;
    c.triangle(
        [Vec2::new(x, hi.y + 1.0), Vec2::new(x - 3.0, hi.y + 6.0), Vec2::new(x + 3.0, hi.y + 6.0)],
        WHITE,
    );
    let mid_y = (lo.y + hi.y) / 2.0;
    let y = mid_y - (radar.elevation / GIMBAL).clamp(-1.0, 1.0) * (hi.y - lo.y) / 2.0;
    c.triangle(
        [Vec2::new(lo.x - 1.0, y), Vec2::new(lo.x - 6.0, y - 3.0), Vec2::new(lo.x - 6.0, y + 3.0)],
        WHITE,
    );
    avionics::fcr_contacts(c, radar, range, avionics::fcr_point);
    // The lock's aspect, heading, closure and speed over the scope.
    if let Some(t) = radar.track {
        let aspect = (t.aspect.to_degrees() / 10.0).round() as i32;
        let side = if aspect == 0 || aspect == 18 {
            ""
        } else if t.right {
            "R"
        } else {
            "L"
        };
        let line = format!(
            "{aspect}{side} {:03} {:+} {}",
            deg360(t.heading),
            (t.closure * KT).round() as i32,
            (t.speed * KT).round() as i32
        );
        text(c, (lo.x + hi.x) / 2.0, lo.y - 8.0, &line, 6.0, WHITE, Align::Centre);
        let alt = format!("{}", (t.alt * FT / 1000.0).round() as i32);
        text(c, hi.x - 2.0, hi.y - 8.0, &alt, 6.0, WHITE, Align::Right);
    }
    if soi {
        avionics::draw_cursor(c, av.fcr_cursor);
    }
}

// ------------------------------------------------------------------------------------------
// A/G radar

/// The A/G radar: the ground map's page (the real beam map's wedge, or the HRM patch) with
/// the F-15E's mode and the antenna's azimuth top left.
fn ag_radar(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>, soi: bool) {
    avionics::draw_gm(p, c, ac, soi);
    let av = &p.state.av;
    let mode = match (av.sar.is_some(), av.gmt) {
        (true, _) => "HRM",
        (false, true) => "GMT",
        (false, false) => "RBM",
    };
    let beam = p.radar.as_deref().filter(|r| r.on).map(|r| r.beam.to_degrees().round() as i32);
    let az = beam.map_or("AZ ---".to_string(), |b| {
        format!("AZ {:03}{}", b.abs(), if b < 0 { "L" } else { "R" })
    });
    text(c, 24.0, 24.0, &az, 6.0, WHITE, Align::Left);
    text(c, 24.0, 32.0, mode, 6.0, WHITE, Align::Left);
    let range = format!("R {}", avionics::gm_range_label(av));
    text(c, 24.0, 40.0, &range, 6.0, WHITE, Align::Left);
}

// ------------------------------------------------------------------------------------------
// TEWS

/// TEWS: the radar warning receiver's picture on a compass rose (north turning with the
/// heading, the nose up), each emitter's symbol on its bearing (the air ones with a hat, the
/// tracking ones boxed, the launching ones flashing in red), nearer the middle the closer it
/// is to its missile's reach; the chaff and flares left top right, the dispensing program.
pub(crate) fn tews(p: &MfdParams, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
    c.clear(BLACK);
    let (w, h) = (c.w as f32, c.h as f32);
    let o = Vec2::new(w / 2.0, h * 0.52);
    let r = h * 0.33;
    let heading = ac.map_or(0.0, |(a, _)| a.euler().0);
    let dir = |b: f32| Vec2::new((b - heading).sin(), -(b - heading).cos());
    // The rose's dots every 10 degrees, numbers every 30, the inner ring dotted.
    for k in 0..36 {
        let b = (k as f32 * 10.0).to_radians();
        let q = o + dir(b) * r;
        c.circle(q.x, q.y, 0.8, GREEN);
        if k % 3 == 0 {
            let label = match k * 10 {
                0 => "N".to_string(),
                90 => "E".to_string(),
                180 => "S".to_string(),
                270 => "W".to_string(),
                d => (d / 10).to_string(),
            };
            let q = o + dir(b) * (r + 8.0);
            text(c, q.x, q.y, &label, 6.0, GREEN, Align::Centre);
        }
    }
    for k in 0..24 {
        let t = k as f32 / 24.0 * std::f32::consts::TAU;
        let q = o + Vec2::new(t.cos(), t.sin()) * r * 0.5;
        c.circle(q.x, q.y, 0.6, DARK);
    }
    // The nose's mark at the top (clear of the rose's numbers), the aircraft in the middle,
    // the azimuth arrows either side.
    let top = o - Vec2::Y * (r + 20.0);
    c.triangle([top + Vec2::Y * 6.0, top + Vec2::new(-5.0, 0.0), top + Vec2::new(5.0, 0.0)], WHITE);
    for s in [-1.0f32, 1.0] {
        let q = o + Vec2::X * s * (r + 18.0);
        c.triangle([q, q + Vec2::new(s * 6.0, -5.0), q + Vec2::new(s * 6.0, 5.0)], GREEN);
    }
    c.stroke(o - Vec2::X * 4.0, o + Vec2::X * 4.0, 1.0, WHITE);
    c.stroke(o - Vec2::Y * 4.0, o + Vec2::Y * 4.0, 1.0, WHITE);
    let blink = crate::hud::blink(&p.time);
    let declutter = p.state.av.declutter;
    // The launching ones first, then the tracking ones: they keep their places, the others
    // step along their bearings off the symbols already there.
    let mut shown: Vec<_> =
        p.emitters.list.iter().filter(|e| !declutter || e.tracking || e.launch).collect();
    shown.sort_by_key(|e| (!e.launch, !e.tracking));
    let mut placed: Vec<(Vec2, Vec2)> = Vec::new();
    for e in shown {
        // Within its reach: inside the inner ring; else out to the rose.
        let k = (e.range_km / e.lock_range_km.max(1.0)).clamp(0.2, 2.0) * 0.5;
        let along = Vec2::new(e.rel_bearing.sin(), -e.rel_bearing.cos());
        let half = tews_symbol_half(e, c.text_scale);
        let q = tews_symbol_place(o, along, r * k.min(0.92), r, half, &placed);
        placed.push((q, half));
        let colour = if e.launch {
            RED
        } else if e.tracking {
            YELLOW
        } else {
            GREEN
        };
        if e.launch && !blink {
            continue;
        }
        text(c, q.x, q.y, &e.label, 7.0, colour, Align::Centre);
        if e.air {
            c.polyline(
                &[q + Vec2::new(-5.0, -6.0), q + Vec2::new(0.0, -10.0), q + Vec2::new(5.0, -6.0)],
                1.0,
                colour,
            );
        }
        if e.tracking || e.launch {
            c.frame(q - Vec2::splat(7.0), q + Vec2::splat(7.0), 1.0, colour);
        }
    }
    // The countermeasures left and the program, top right above the bezel's legends; the
    // built-in test top left.
    let cm = &p.cm;
    let rows = [
        (format!("CHF {}", cm.chaff), WHITE),
        (format!("FLR {}", cm.flares), WHITE),
        if cm.ecm { ("ICS XMIT".to_string(), CYAN) } else { ("CMD PFM".to_string(), WHITE) },
    ];
    for (i, (s, colour)) in rows.iter().enumerate() {
        let y = TEWS_ROW_TOP + TEWS_ROW_STEP * i as f32 * c.text_scale;
        text(c, w - 24.0, y, s, 6.0, *colour, Align::Right);
    }
    text(c, 36.0, TEWS_ROW_TOP, "B3 BIT", 6.0, GREEN, Align::Left);
}

/// The first of the TEWS page's corner rows (their middle from the page's top) and the rows'
/// spacing: three rows end above the right bezel's second legend.
const TEWS_ROW_TOP: f32 = 9.0;
const TEWS_ROW_STEP: f32 = 10.0;

/// Half the room a TEWS symbol takes: its letters, the box round a tracking one, the hat
/// over an airborne one.
fn tews_symbol_half(e: &crate::rwr::EmitterView, text_scale: f32) -> Vec2 {
    let wide = crate::font::stroke_width(&e.label, 7.0 * text_scale) / 2.0 + 1.0;
    if e.tracking || e.launch {
        Vec2::new(wide.max(8.0), 8.0)
    } else {
        Vec2::new(wide, if e.air { 7.0 } else { 5.0 })
    }
}

/// Where a TEWS symbol goes: `out` from the middle `o` along its bearing, or the nearest place
/// where it clears the symbols `placed` (middle, half size) already: a step along the bearing
/// (out, then in, within the rose of radius `r`), then beside it; where it belongs if none
/// does.
fn tews_symbol_place(
    o: Vec2,
    along: Vec2,
    out: f32,
    r: f32,
    half: Vec2,
    placed: &[(Vec2, Vec2)],
) -> Vec2 {
    let clear = |q: Vec2| {
        placed.iter().all(|&(at, h)| {
            (q.x - at.x).abs() >= half.x + h.x || (q.y - at.y).abs() >= half.y + h.y
        })
    };
    let (step, beside) = (4.0, Vec2::new(-along.y, along.x));
    let reach = 0.22 * r..=0.92 * r;
    [0.0f32, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0]
        .into_iter()
        .flat_map(|m| {
            (0..=32).flat_map(move |n| {
                [out + n as f32 * step, out - n as f32 * step].map(|d| (d, m * 10.0))
            })
        })
        .filter(|(d, _)| reach.contains(d))
        .map(|(d, m)| o + along * d + beside * m)
        .find(|&q| clear(q))
        .unwrap_or(o + along * out)
}

// ------------------------------------------------------------------------------------------
// HUD repeater

/// HUD pixels per display texel on the repeater: the HUD's field nearly its whole width.
const HUD_REPEAT_K: f32 = 1.5;
/// How far under the HUD's boresight the repeater's middle is (HUD pixels): its symbols run
/// lower than higher.
const HUD_REPEAT_DROP: f32 = 40.0;

/// The HUD repeater: the HUD's symbols (`hud::modern`) over the page, in green, a texel lit
/// where any of the HUD's pixels under it is.
pub fn hud_repeat(c: &mut Canvas, f: &crate::hud::HudFrame) {
    use crate::hud::modern::{CX, CY, HEIGHT, WIDTH};
    let mut wide = f.clone();
    wide.field_bottom = None;
    wide.field_top = None;
    let mut hud = Canvas::new(WIDTH, HEIGHT);
    crate::hud::modern::draw(&mut hud, &wide);
    let (pw, ph, hw) = (c.pw(), c.ph(), hud.pw());
    let band = (18 * c.scale) as usize;
    let lit = |x: f32, y: f32| {
        let (x, y) = (x as isize, y as isize);
        x >= 0
            && y >= 0
            && (x as usize) < hw
            && (y as usize) < hud.ph()
            && hud.px[y as usize * hw + x as usize] != 0
    };
    let k = HUD_REPEAT_K * 2.0 / c.scale as f32;
    for y in band..ph.saturating_sub(band) {
        for x in band / 2..pw.saturating_sub(band / 2) {
            let hx = CX + (x as f32 - pw as f32 / 2.0) * k;
            let hy = CY + HUD_REPEAT_DROP + (y as f32 - ph as f32 / 2.0) * k;
            if lit(hx, hy)
                || lit(hx + k / 2.0, hy)
                || lit(hx, hy + k / 2.0)
                || lit(hx + k / 2.0, hy + k / 2.0)
            {
                c.px[y * pw + x] = GREEN;
            }
        }
    }
}
