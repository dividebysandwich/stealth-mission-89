//! The Tornado's terrain page (`avionics::Format::Tf`): what lies ahead and what the route
//! has in store.
//!
//! * The upper two thirds: a stylised picture of the terrain following radar's view ahead: the
//!   terrain's ridges out to `REACH` across `HALF_FAN` either side of the nose, each range's
//!   skyline a line at its elevation angle from the aircraft, the nearer ones brighter and
//!   hiding what lies behind them; the horizon and the flight path marker over them.
//! * The lower third: the flight plan's vertical profile on a strip: the route's legs laid out
//!   left to right, the terrain under them, the waypoints' marks (the primary target's red, the
//!   secondary's amber) and the aircraft where it is along the route, at its altitude. The
//!   strip's height is the higher of the aircraft's altitude and the terrain's highest point
//!   under the route.

use bevy::math::DVec2;
use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use crate::mfd::MfdParams;
use crate::world::{WU, bevy_to_wu};

const BLACK: u8 = 5;
const DIM: u8 = 4;
const GREY: u8 = 7;
const GREEN: u8 = 10;
const WHITE: u8 = 15;
const CYAN: u8 = 11;
const RED: u8 = 13;
const AMBER: u8 = 18;
/// The label bands at the page's top and bottom (the bezel buttons' legends).
const BAND: f32 = 16.0;

/// The radar picture: its ranges (m, from the nearest; the skylines are spaced evenly in the
/// logarithm of the range), half its width (rad) and the columns across it.
const NEAR: f32 = 400.0;
const REACH: f32 = 18_000.0;
const RINGS: usize = 22;
const HALF_FAN: f32 = 0.52;
const COLUMNS: usize = 33;
/// The elevation angles (rad from the horizon) at the picture's foot and top.
const ANGLE_LO: f32 = -0.38;
const ANGLE_HI: f32 = 0.12;
/// The strip's columns, and the least altitude its scale reaches (m: on the ground over a
/// plain it has something to show).
const SAMPLES: usize = 96;
const LEAST_TOP: f32 = 30.0;

/// The terrain's height (m) at a point (metres east and north).
type Ground<'a> = &'a dyn Fn(DVec2) -> f32;

/// What the page shows.
pub struct Scene<'a> {
    /// The aircraft: metres east and north, altitude (m), heading (rad, clockwise from north)
    /// and flight path angle (rad).
    pub at: DVec2,
    pub alt: f32,
    pub heading: f32,
    pub gamma: f32,
    /// The route's points (metres east, north) and the one steered to.
    pub route: &'a [DVec2],
    pub current: usize,
    /// The route's points that are the mission's primary and secondary targets.
    pub targets: [Option<usize>; 2],
    pub ground: Ground<'a>,
    /// The terrain following autopilot flies.
    pub following: bool,
}

pub fn draw(p: &MfdParams, c: &mut Canvas) {
    let flat = |_: DVec2| 0.0;
    let hills = p.theater.as_deref().map(|t| &t.hills);
    let ground = |q: DVec2| hills.map_or(0.0, |h| h.ground_m(q.x, q.y).max(0.0));
    let route: Vec<DVec2> =
        p.waypoints.points.iter().map(|w| DVec2::new(w.east * WU, w.north * WU)).collect();
    let Ok((a, pos)) = p.aircraft.single() else {
        c.clear(BLACK);
        return;
    };
    let (e, n, _) = bevy_to_wu(pos.0);
    let (heading, pitch, _) = a.euler();
    let scene = Scene {
        at: DVec2::new(e * WU, n * WU),
        alt: (a.altitude as f64 * WU) as f32,
        heading,
        gamma: a.tf_gamma.unwrap_or(pitch),
        route: &route,
        current: p.waypoints.current,
        targets: [1usize, 2].map(|k| {
            let i = p.waypoints.anchors.get(k).copied().unwrap_or(k);
            (i < route.len()).then_some(i)
        }),
        ground: if hills.is_some() { &ground } else { &flat },
        following: a.tf_gamma.is_some(),
    };
    draw_scene(c, &scene);
}

pub fn draw_scene(c: &mut Canvas, s: &Scene) {
    c.clear(BLACK);
    let (w, h) = (c.w as f32, c.h as f32);
    let (top, foot) = (BAND + 2.0, h - BAND - 2.0);
    let split = top + (foot - top) * 2.0 / 3.0;
    radar_picture(c, s, Vec2::new(4.0, top), Vec2::new(w - 4.0, split - 3.0));
    c.stroke(Vec2::new(4.0, split), Vec2::new(w - 4.0, split), 1.0, GREY);
    route_strip(c, s, Vec2::new(4.0, split + 3.0), Vec2::new(w - 4.0, foot));
}

/// The stylised radar picture between `lo` (top left) and `hi` (bottom right).
fn radar_picture(c: &mut Canvas, s: &Scene, lo: Vec2, hi: Vec2) {
    c.set_clip(lo.x as i32, lo.y as i32, hi.x as i32 + 1, hi.y as i32 + 1);
    let y_of = |angle: f32| hi.y - (angle - ANGLE_LO) / (ANGLE_HI - ANGLE_LO) * (hi.y - lo.y);
    let x_of = |k: usize| lo.x + (hi.x - lo.x) * k as f32 / (COLUMNS - 1) as f32;
    // The skylines from the farthest in: each hides what it stands in front of.
    for ring in (0..RINGS).rev() {
        let d = NEAR * (REACH / NEAR).powf(ring as f32 / (RINGS - 1) as f32);
        let line: Vec<Vec2> = (0..COLUMNS)
            .map(|k| {
                let az = s.heading + HALF_FAN * (2.0 * k as f32 / (COLUMNS - 1) as f32 - 1.0);
                let q = s.at + DVec2::new(az.sin() as f64, az.cos() as f64) * d as f64;
                let angle = ((s.ground)(q) - s.alt).atan2(d);
                Vec2::new(x_of(k), y_of(angle).clamp(lo.y - 4.0, hi.y + 4.0))
            })
            .collect();
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (fa, fb) = (Vec2::new(a.x, hi.y + 6.0), Vec2::new(b.x, hi.y + 6.0));
            c.triangle([a, b, fb], BLACK);
            c.triangle([a, fb, fa], BLACK);
        }
        let near = ring < RINGS / 3;
        c.polyline(
            &line,
            if near { 1.4 } else { 1.0 },
            if ring < 2 * RINGS / 3 { GREEN } else { DIM },
        );
    }
    // The horizon's marks at either side, the flight path marker, the nose's line.
    let horizon = y_of(0.0);
    for (a, b) in [(lo.x, lo.x + 10.0), (hi.x - 10.0, hi.x)] {
        c.stroke(Vec2::new(a, horizon), Vec2::new(b, horizon), 1.2, WHITE);
    }
    let mid = Vec2::new((lo.x + hi.x) / 2.0, y_of(s.gamma.clamp(ANGLE_LO, ANGLE_HI)));
    let colour = if s.following { GREEN } else { WHITE };
    c.stroke(mid - Vec2::X * 12.0, mid - Vec2::X * 4.0, 1.4, colour);
    c.stroke(mid + Vec2::X * 4.0, mid + Vec2::X * 12.0, 1.4, colour);
    c.stroke(mid - Vec2::Y * 4.0, mid - Vec2::Y * 8.0, 1.4, colour);
    c.reset_clip();
    let km = (REACH / 1000.0).round();
    stroke_text_at(c, lo.x + 2.0, lo.y + 5.0, &format!("{km:.0} KM"), 6.0, 1.0, GREEN, Align::Left);
    let mode = if s.following { "TF" } else { "MAN" };
    stroke_text_at(c, hi.x - 2.0, lo.y + 5.0, mode, 6.0, 1.0, colour, Align::Right);
}

/// Where the aircraft is along the route (m from its first point; negative before it): on the
/// leg to the point steered to, that far short of it.
pub fn along(route: &[DVec2], current: usize, at: DVec2) -> f64 {
    let Some(&target) = route.get(current) else { return 0.0 };
    let to: f64 = route[..=current].windows(2).map(|l| l[0].distance(l[1])).sum();
    let leg = if current > 0 { route[current - 1].distance(target) } else { f64::MAX };
    to - at.distance(target).min(leg)
}

/// The point `d` metres along the route (clamped to its ends).
fn route_point(route: &[DVec2], d: f64) -> DVec2 {
    let mut left = d.max(0.0);
    for l in route.windows(2) {
        let len = l[0].distance(l[1]);
        if left <= len && len > 0.0 {
            return l[0].lerp(l[1], left / len);
        }
        left -= len;
    }
    route.last().copied().unwrap_or_default()
}

/// The flight plan's vertical profile between `lo` (top left) and `hi` (bottom right).
fn route_strip(c: &mut Canvas, s: &Scene, lo: Vec2, hi: Vec2) {
    let (x0, x1) = (lo.x + 22.0, hi.x - 2.0);
    let (y0, y1) = (lo.y + 9.0, hi.y - 8.0);
    c.stroke(Vec2::new(x0, y1), Vec2::new(x1, y1), 1.0, GREY);
    c.stroke(Vec2::new(x0, y0), Vec2::new(x0, y1), 1.0, GREY);
    if s.route.is_empty() {
        return;
    }
    let total: f64 = s.route.windows(2).map(|l| l[0].distance(l[1])).sum();
    let own = along(s.route, s.current, s.at);
    // Before the first point the strip starts at the aircraft.
    let start = own.min(0.0);
    let span = (total - start).max(1000.0);
    let first = s.route[0];
    let lead = (s.at - first).try_normalize().unwrap_or(DVec2::Y);
    let at = |d: f64| if d < 0.0 { first + lead * -d } else { route_point(s.route, d) };
    let heights: Vec<f32> = (0..SAMPLES)
        .map(|k| (s.ground)(at(start + span * k as f64 / (SAMPLES - 1) as f64)))
        .collect();
    // The scale's top: the aircraft's altitude or the highest terrain under the route.
    let ceiling = heights.iter().copied().fold(s.alt, f32::max).max(LEAST_TOP);
    let x_of = |d: f64| x0 + ((d - start) / span) as f32 * (x1 - x0);
    let y_of = |m: f32| y1 - (m / ceiling).clamp(0.0, 1.0) * (y1 - y0);
    // The terrain under the route: filled, its skyline brighter.
    let mut line = Vec::with_capacity(SAMPLES);
    for (k, &m) in heights.iter().enumerate() {
        let x = x0 + (x1 - x0) * k as f32 / (SAMPLES - 1) as f32;
        let y = y_of(m);
        if y < y1 - 0.5 {
            c.stroke(Vec2::new(x, y), Vec2::new(x, y1), (x1 - x0) / SAMPLES as f32 + 0.6, DIM);
        }
        line.push(Vec2::new(x, y));
    }
    c.polyline(&line, 1.0, GREEN);
    // The waypoints: a tick with its number, the one steered to brighter.
    let mut d = 0.0;
    for (i, q) in s.route.iter().enumerate() {
        if i > 0 {
            d += s.route[i - 1].distance(*q);
        }
        let x = x_of(d);
        // The targets in their colours (the primary red, the secondary amber), the point
        // steered to white, the others grey with green numbers.
        let target = s.targets.iter().position(|&t| t == Some(i)).map(|k| [RED, AMBER][k]);
        let tick = target.unwrap_or(if i == s.current { WHITE } else { GREY });
        let colour = target.unwrap_or(if i == s.current { WHITE } else { GREEN });
        let width = if target.is_some() { 1.6 } else { 1.0 };
        c.stroke(Vec2::new(x, y0 - 2.0), Vec2::new(x, y1 + 2.0), width, tick);
        if target.is_some() {
            // A target's mark: a diamond on the ground line.
            let q = Vec2::new(x, y1);
            c.triangle([q - Vec2::X * 3.0, q - Vec2::Y * 3.0, q + Vec2::X * 3.0], tick);
            c.triangle([q - Vec2::X * 3.0, q + Vec2::Y * 3.0, q + Vec2::X * 3.0], tick);
        }
        stroke_text_at(c, x, y1 + 6.0, &(i + 1).to_string(), 5.0, 1.0, colour, Align::Centre);
    }
    // The aircraft: a chevron at its place and altitude, a dashed line down to the ground.
    let p = Vec2::new(x_of(own.max(start)).clamp(x0, x1), y_of(s.alt));
    let mut y = p.y + 3.0;
    while y < y1 {
        c.stroke(Vec2::new(p.x, y), Vec2::new(p.x, (y + 2.0).min(y1)), 1.0, CYAN);
        y += 4.0;
    }
    c.triangle(
        [p + Vec2::new(4.0, 0.0), p + Vec2::new(-4.0, -3.0), p + Vec2::new(-4.0, 3.0)],
        CYAN,
    );
    // The scale: the altitude at its top (feet), the route's length (km).
    let feet = (ceiling * 3.28084 / 100.0).round() * 100.0;
    stroke_text_at(c, x0 - 2.0, y0, &format!("{feet:.0}"), 5.0, 1.0, GREEN, Align::Right);
    stroke_text_at(c, x0 - 2.0, y1 - 2.0, "0", 5.0, 1.0, GREEN, Align::Right);
    stroke_text_at(
        c,
        x1,
        lo.y + 3.0,
        &format!("{:.0} KM", span / 1000.0),
        5.0,
        1.0,
        GREEN,
        Align::Right,
    );
    stroke_text_at(c, x0 + 2.0, lo.y + 3.0, "ROUTE", 5.0, 1.0, GREEN, Align::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route() -> Vec<DVec2> {
        vec![DVec2::new(0.0, 0.0), DVec2::new(0.0, 10_000.0), DVec2::new(10_000.0, 10_000.0)]
    }

    /// The aircraft's place along the route: short of the point it steers to, never back
    /// beyond the leg's start, before the first point negative.
    #[test]
    fn place_along_the_route() {
        let r = route();
        assert!((along(&r, 1, DVec2::new(0.0, 4_000.0)) - 4_000.0).abs() < 1.0);
        assert!((along(&r, 2, DVec2::new(7_000.0, 10_000.0)) - 17_000.0).abs() < 1.0);
        // Far off the leg: at its start.
        assert!((along(&r, 2, DVec2::new(-50_000.0, 10_000.0)) - 10_000.0).abs() < 1.0);
        assert!((along(&r, 0, DVec2::new(0.0, -3_000.0)) + 3_000.0).abs() < 1.0);
        assert_eq!(along(&[], 0, DVec2::ZERO), 0.0);
    }

    /// The page draws a ridge ahead above the flat ground's line, the route's terrain and the
    /// aircraft's mark, on a route with a hill on it; with no route only the radar picture.
    #[test]
    fn page_draws_the_ridge_and_the_route() {
        let hill = |q: DVec2| if (q.y - 6_000.0).abs() < 1_500.0 { 900.0 } else { 0.0 };
        let flat = |_: DVec2| 0.0;
        let r = route();
        let ink = |ground: Ground, route: &[DVec2]| {
            let mut c = Canvas::scaled(crate::mfd::HIRES.0, crate::mfd::HIRES.1, 2);
            let s = Scene {
                at: DVec2::new(0.0, 1_000.0),
                alt: 300.0,
                heading: 0.0,
                gamma: 0.0,
                route,
                current: 1,
                targets: [Some(1), Some(2)],
                ground,
                following: true,
            };
            draw_scene(&mut c, &s);
            // The skylines' ink over the horizon in the middle of the picture (clear of the
            // legends in its corners), and the aircraft's mark.
            let k = c.scale;
            let width = c.w * k;
            let over = (26 * k..38 * k)
                .flat_map(|y| (80 * k..150 * k).map(move |x| y * width + x))
                .filter(|&i| c.px[i] == GREEN)
                .count();
            (over, c.px.iter().filter(|&&p| p == CYAN).count())
        };
        let (with_hill, mark) = ink(&hill, &r);
        let (level, _) = ink(&flat, &r);
        // (On level ground only the flight path marker is there.)
        assert!(with_hill > level + 50, "{with_hill}, {level}");
        assert!(mark > 0);
        // The two targets' marks in their colours.
        let mut c = Canvas::scaled(crate::mfd::HIRES.0, crate::mfd::HIRES.1, 2);
        let s = Scene {
            at: DVec2::new(0.0, 1_000.0),
            alt: 300.0,
            heading: 0.0,
            gamma: 0.0,
            route: &r,
            current: 0,
            targets: [Some(1), Some(2)],
            ground: &flat,
            following: false,
        };
        draw_scene(&mut c, &s);
        assert!(c.px.contains(&RED) && c.px.contains(&AMBER));
        let (_, no_mark) = ink(&flat, &[]);
        assert_eq!(no_mark, 0);
    }
}
