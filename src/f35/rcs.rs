//! The F-35C's RCS portal: its own radar signature as a globe round the aircraft, seen from
//! its right side (the nose to the left), from above or from ahead (`AvionicsState::rcs_view`,
//! the VIEW key): each point of the globe the direction a radar would look at the aircraft
//! from, shaded by the return it gets there (`mpd::rcs_dir`: dark red the strongest, abeam,
//! then dark amber, blue, navy the weakest, nose and tail on), dark so the symbols over it
//! read. Against the strongest radar signal reaching the aircraft (`mpd::signal`) the aspects
//! whose return it would see are hatched red inside a yellow contour: the RCS against the
//! pulses, as the RAH-66's and F-22A's ASPECT bloom and its detection ring show it.
//!
//! Over it the grid (meridians grey, the aircraft's own horizon and its middle meridian white
//! with ticks every 30 / 15 degrees), the world's horizon as the aircraft's attitude tilts it
//! (green), and the radars painting the aircraft where they look from (filled on the near
//! side, hollow behind; red where our return toward them is past what they see or they launch,
//! amber tracking, green searching; a ring spreading from one whose pulse just hit; the most
//! dangerous a square joined to the middle), filtered by the F-ALL / F-TRK key, labelled on
//! black where the labels don't collide.
//!
//! Under it the signature (RCS), the strongest signal (SIG) and the margin between them (MRG,
//! negative when seen), and the last 30 seconds as the strip chart the other RCS pages have
//! (`mpd::strip_chart`: the signature filled, the detection line over it, red where it
//! crossed), with whether the stores are inside (INT) or on the pylons (EXT).

use std::sync::Mutex;

use bevy::prelude::*;

use super::pages::{AMBER, BLACK, CYAN, GREEN, GREY, RED, WHITE};
use crate::canvas::Canvas;
use crate::flight::Aircraft;
use crate::font::{Align, stroke_text_at, stroke_width};
use crate::mfd::MfdParams;
use crate::mpd::{bloom_size, detected, pct, pulse_of, signal, strip_chart};
use crate::world::{bevy_to_wu, wu_to_bevy};

/// The signature's bands, weakest first, and the returns (`mpd::rcs_dir`) they start at: dark
/// shades (navy, deep blue, dark amber, dark red) under the bright symbols.
const NAVY: u8 = 2;
const DEEP_BLUE: u8 = 1;
const DARK_AMBER: u8 = 6;
const DARK_RED: u8 = 12;
const BANDS: [(f32, u8); 4] =
    [(0.0, NAVY), (0.76, DEEP_BLUE), (0.92, DARK_AMBER), (1.08, DARK_RED)];
/// The contour round the aspects a radar's signal would see us from, and the hatch inside it.
const YELLOW: u8 = 17;
const DARK: u8 = 8;
/// Every this many texels along the diagonal the hatch is red.
const HATCH: usize = 4;

/// How the globe is seen: the direction it is seen from, the screen's right and up (the
/// aircraft's frame: x right, y up, -z ahead).
fn axes(view: u8) -> (Vec3, Vec3, Vec3) {
    match view {
        // From above: the nose up the page.
        1 => (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        // From ahead: its right wing on the page's left.
        2 => (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
        // From the right side: the nose to the left.
        _ => (Vec3::X, Vec3::Z, Vec3::Y),
    }
}

/// The globe's returns (`mpd::rcs_dir`, a square of `2 * r` texels, negative outside the disc),
/// worked out once a view, size and configuration: the per-texel signature is too much for
/// every frame.
type Globe = ((u8, usize, bool, bool), Vec<f32>);
static GLOBE: Mutex<Option<Globe>> = Mutex::new(None);

fn globe(view: u8, r: usize, gear: bool, bay: bool) -> Vec<f32> {
    let (look, right, up) = axes(view);
    let n = 2 * r;
    let mut px = vec![-1.0f32; n * n];
    for ty in 0..n {
        for tx in 0..n {
            let u = (tx as f32 + 0.5 - r as f32) / r as f32;
            let v = (r as f32 - ty as f32 - 0.5) / r as f32;
            let s = u * u + v * v;
            if s > 1.0 {
                continue;
            }
            let d = look * (1.0 - s).sqrt() + right * u + up * v;
            px[ty * n + tx] = crate::mpd::rcs_dir(d, gear, bay);
        }
    }
    px
}

/// A return's band colour (0 outside the disc).
fn band(k: f32) -> u8 {
    if k < 0.0 {
        return 0;
    }
    BANDS.iter().rev().find(|b| k >= b.0).map_or(NAVY, |b| b.1)
}

/// The globe's texels (`globe`) as drawn: the band, or within the aspects seen (return past
/// `seen`) the red hatch, the yellow contour round them.
fn shade(px: &[f32], n: usize, seen: f32) -> Vec<u8> {
    let over = |i: usize| px[i] >= seen;
    let mut out = vec![0u8; n * n];
    for ty in 0..n {
        for tx in 0..n {
            let i = ty * n + tx;
            let k = px[i];
            if k < 0.0 {
                continue;
            }
            out[i] = if !over(i) {
                band(k)
            } else {
                // The contour: a seen texel beside one not seen (or the rim).
                let edge = [(tx > 0, i.wrapping_sub(1)), (tx + 1 < n, i + 1)]
                    .into_iter()
                    .chain([(ty > 0, i.wrapping_sub(n)), (ty + 1 < n, i + n)])
                    .any(|(inside, j)| inside && px[j] >= 0.0 && !over(j));
                if edge {
                    YELLOW
                } else if (tx + ty) % HATCH == 0 {
                    RED
                } else {
                    band(k)
                }
            };
        }
    }
    out
}

/// The return (on `rcs_dir`'s scale) past which a radar's signal `signal` sees a signature
/// `emv`: our return there swells past the detection ring, as on the other RCS pages' ASPECT
/// (`bloom_size(emv)` times the lobe against `bloom_size(1 - signal)`). None while no signal
/// reaches us.
fn seen_from(emv: f32, signal: f32) -> Option<f32> {
    (signal > 0.0).then(|| bloom_size(1.0 - signal, 1.0) / bloom_size(emv, 1.0).max(1e-3))
}

/// Draws the page in `area` (x0, y0, width, height) of `c`.
pub fn draw(p: &MfdParams, c: &mut Canvas, a: Option<&Aircraft>, area: (f32, f32, f32, f32)) {
    c.clear(BLACK);
    let (x0, y0, w, h) = area;
    let th = (w.min(h) / 16.0).clamp(5.0, 10.0);
    let text = |c: &mut Canvas, x: f32, y: f32, s: &str, col: u8, align: Align| {
        stroke_text_at(c, x, y, s, th, (th / 7.0).max(1.0), col, align);
    };
    let av = &p.state.av;
    let blink = crate::hud::blink(&p.time);
    let (emv, sig) = (p.emv.emv, signal(&p.emv));
    let seen = seen_from(emv, sig);
    let caught = detected(&p.threats);
    // The panel under the globe: the readouts and the strip chart with its seconds.
    let k = c.scale as i32;
    let chart_h = (h * 0.13).clamp(12.0, 26.0).round() as i32;
    let panel = th * 4.6 + chart_h as f32;
    let view = av.rcs_view % 3;
    let (look, right, up) = axes(view);
    let globe_h = h - panel - th * 1.6;
    let centre = Vec2::new(x0 + w / 2.0, y0 + th * 1.6 + globe_h / 2.0);
    let radius = (w.min(globe_h) * 0.47).max(10.0);
    let (gear, bay) = a.map_or((false, false), |a| (a.gear_down, a.bay_open));
    // The globe, texel by texel (its returns cached), into the canvas.
    let scale = c.scale as f32;
    let r = (radius * scale) as usize;
    let key = (view, r, gear, bay);
    if let Ok(mut cache) = GLOBE.lock() {
        if cache.as_ref().is_none_or(|g| g.0 != key) {
            *cache = Some((key, globe(view, r, gear, bay)));
        }
        if let Some((_, px)) = cache.as_ref() {
            let n = 2 * r;
            let shaded = shade(px, n, seen.unwrap_or(f32::INFINITY));
            let (pw, ph) = (c.pw() as i64, c.ph() as i64);
            let left = (centre.x * scale) as i64 - r as i64;
            let top = (centre.y * scale) as i64 - r as i64;
            for ty in 0..n {
                let y = top + ty as i64;
                if !(0..ph).contains(&y) {
                    continue;
                }
                for tx in 0..n {
                    let x = left + tx as i64;
                    let v = shaded[ty * n + tx];
                    if v != 0 && (0..pw).contains(&x) {
                        c.px[(y * pw + x) as usize] = v;
                    }
                }
            }
        }
    }
    // Directions to the page: (point, on the near side).
    let to_page =
        |d: Vec3| (centre + Vec2::new(d.dot(right), -d.dot(up)) * radius, d.dot(look) >= -1e-3);
    let line = (th / 7.0).max(1.0);
    // The meridians (grey, the near side), every 30 degrees round the vertical axis.
    for k in 0..12 {
        let az = (k as f32 * 30.0).to_radians();
        let pts: Vec<(Vec2, bool)> = (0..=36)
            .map(|i| {
                let el = (i as f32 * 5.0 - 90.0).to_radians();
                to_page(Vec3::new(el.cos() * az.sin(), el.sin(), -el.cos() * az.cos()))
            })
            .collect();
        for s in pts.windows(2) {
            if s[0].1 && s[1].1 {
                c.stroke(s[0].0, s[1].0, line * 0.7, DARK);
            }
        }
    }
    // The aircraft's horizon and the meridian through the middle of the view, white, ticked.
    let mid_az = {
        let m = look.reject_from(Vec3::Y);
        if m.length_squared() < 1e-6 { 0.0 } else { m.x.atan2(-m.z) }
    };
    for (circle, tick_every) in [(0, 30), (1, 15)] {
        let at = |deg: f32| {
            let t = deg.to_radians();
            match circle {
                0 => Vec3::new(t.sin(), 0.0, -t.cos()),
                _ => Vec3::new(t.cos() * mid_az.sin(), t.sin(), -t.cos() * mid_az.cos()),
            }
        };
        let range = if circle == 0 { 0..=72 } else { 0..=36 };
        let start = if circle == 0 { 0.0 } else { -90.0 };
        let pts: Vec<(Vec2, bool)> = range.map(|i| to_page(at(start + i as f32 * 5.0))).collect();
        for s in pts.windows(2) {
            if s[0].1 && s[1].1 {
                c.stroke(s[0].0, s[1].0, line, GREY);
            }
        }
        // Ticks across it, on the near side.
        for i in 0..=(if circle == 0 { 360 } else { 180 }) / tick_every {
            let deg = start + (i * tick_every) as f32;
            let (q, near) = to_page(at(deg));
            let (q2, _) = to_page(at(deg + 1.0));
            if !near {
                continue;
            }
            let across = (q2 - q).perp().normalize_or_zero() * th * 0.35;
            c.stroke(q - across, q + across, line, GREY);
        }
    }
    c.ring(centre, radius, line, GREY);
    // The world's horizon in the aircraft's frame: the great circle square to the world's up.
    if let Some(a) = a {
        let up_body = a.orientation.inverse() * Vec3::Y;
        let e1 = up_body.any_orthonormal_vector();
        let e2 = up_body.cross(e1);
        let pts: Vec<(Vec2, bool)> = (0..=72)
            .map(|i| {
                let t = (i as f32 * 5.0).to_radians();
                to_page(e1 * t.cos() + e2 * t.sin())
            })
            .collect();
        for s in pts.windows(2) {
            let w = if s[0].1 && s[1].1 { line * 1.6 } else { line * 0.8 };
            c.stroke(s[0].0, s[1].0, w, GREEN);
        }
    }
    // Which way the nose is.
    let (nose, near) = to_page(Vec3::NEG_Z);
    if view == 2 {
        text(c, centre.x, centre.y - th * 1.2, "FWD", WHITE, Align::Centre);
    } else if near {
        let out = (nose - centre).normalize_or_zero();
        let q = centre + out * (radius + th * 1.2);
        text(c, q.x, q.y, "FWD", WHITE, Align::Centre);
    }
    // The radars painting the aircraft where they look from.
    if let (Some(a), Ok((_, pos))) = (a, p.aircraft.single()) {
        let (e, n, _) = bevy_to_wu(pos.0);
        let own = wu_to_bevy(e, n, 0.0).with_y(pos.0.y);
        let shown = p.emitters.list.iter().filter(|r| !av.rcs_tracking || r.tracking || r.launch);
        // Labels on black, as many as don't overlap one already there (the most dangerous
        // first).
        let mut labels: Vec<Rect> = Vec::new();
        let size = th * c.text_scale;
        for (k, r) in shown.enumerate() {
            let at = wu_to_bevy(r.east, r.north, r.alt as f64);
            let Some(d) = (at - own).as_vec3().try_normalize() else { continue };
            let body = a.orientation.inverse() * d;
            let (q, near) = to_page(body);
            // Our return toward it against what its signal would see.
            let sees = seen.is_some_and(|s| crate::mpd::rcs_dir(body, gear, bay) >= s);
            let col = if r.launch || sees {
                RED
            } else if r.tracking {
                AMBER
            } else {
                GREEN
            };
            let s = th * 0.6;
            if k == 0 {
                c.stroke(centre, q, line, WHITE);
            }
            // A black ring round each symbol so it stands off the globe.
            c.circle(q.x, q.y, s * 1.5, BLACK);
            if k == 0 {
                let half = Vec2::splat(s);
                if near {
                    c.fill_rect(
                        (q.x - s) as i32,
                        (q.y - s) as i32,
                        (2.0 * s) as i32,
                        (2.0 * s) as i32,
                        col,
                    );
                }
                c.frame(q - half, q + half, line, if near { WHITE } else { col });
            } else if near {
                c.circle(q.x, q.y, s, col);
            } else {
                c.ring(q, s, line, col);
            }
            // Its pulse just hit: a ring spreading from it (red if it saw us).
            if let Some(f) = pulse_of(&p.threats, r.source) {
                let saw = p.threats.pulse.is_some_and(|(_, _, d)| d);
                c.ring(q, s * (1.6 + 2.4 * f), line, if saw { RED } else { WHITE });
            }
            let lx = q.x + s * 1.8;
            let ly = q.y - s * 1.8;
            let lw = stroke_width(&r.label, size);
            let rect = Rect::new(lx - 1.0, ly - size * 0.7, lx + lw + 1.0, ly + size * 0.7);
            if labels.iter().all(|l| l.intersect(rect).is_empty()) {
                c.fill_rect(
                    rect.min.x as i32,
                    rect.min.y as i32,
                    rect.width().ceil() as i32,
                    rect.height().ceil() as i32,
                    BLACK,
                );
                text(c, lx, ly, &r.label, col, Align::Left);
                labels.push(rect);
            }
        }
    }
    // The readouts: the signature, the strongest signal and the margin between them.
    let top = y0 + h - panel + th * 0.4;
    let margin = 1.0 - emv - sig;
    let rcs_col = if caught { RED } else { CYAN };
    let mrg_col = if sig <= 0.0 {
        GREY
    } else if margin < 0.0 {
        RED
    } else if margin < 0.15 {
        AMBER
    } else {
        GREEN
    };
    let mrg = if sig > 0.0 {
        format!("{:+}", (margin.clamp(-1.0, 1.0) * 99.0).round() as i32)
    } else {
        "--".into()
    };
    let col_w = w / 4.0;
    for (i, (name, value, col)) in [
        ("RCS", format!("{}", pct(emv)), rcs_col),
        ("SIG", if sig > 0.0 { format!("{}", pct(sig)) } else { "--".into() }, AMBER),
        ("MRG", mrg, mrg_col),
    ]
    .into_iter()
    .enumerate()
    {
        let x = x0 + th * 0.5 + i as f32 * col_w;
        text(c, x, top, name, col, Align::Left);
        let big = th * 1.3;
        stroke_text_at(c, x, top + th * 1.4, &value, big, (big / 7.0).max(1.0), col, Align::Left);
    }
    // The stores inside the bays (the stealthy return) or on the pylons; DETECTED flashing
    // while a radar's pulse sees us.
    let ext = a.is_some_and(|_| {
        p.stores.stations.iter().enumerate().any(|(i, &(g, n))| {
            g.is_some()
                && n > 0
                && !crate::loadout::layout(crate::aircraft::AircraftKind::F35C)
                    .hardpoints
                    .get(i)
                    .is_some_and(|h| h.bay)
        })
    });
    let rx = x0 + w - th * 0.5;
    text(
        c,
        rx,
        top,
        if ext { "EXT" } else { "INT" },
        if ext { AMBER } else { GREEN },
        Align::Right,
    );
    if caught && blink {
        text(c, rx, y0 + th * 0.8, "DETECTED", RED, Align::Right);
    }
    // The strip chart: the last 30 seconds, a grid every 5, the legend left of it, the seconds
    // under it (as wide as the samples go, one a texel column, or the page).
    let legend = stroke_width("RCS", th * 0.8 * c.text_scale) + th;
    let cx = (x0 + th * 0.5 + legend).round() as i32;
    let room = (x0 + w - th * 0.5).floor() as i32 - cx;
    let cw = (crate::mpd::HISTORY as i32 / k + 2).min(room);
    let cy = (top + th * 2.5).round() as i32;
    let right_x = (cx + cw - 1) as f32;
    let span = (cw - 2) as f32;
    let secs = (cw - 2) as f32 * k as f32 * crate::mpd::SAMPLE_S;
    for t in (5..30).step_by(5) {
        let x = right_x - t as f32 / secs * span;
        if x > cx as f32 {
            c.dashed(
                Vec2::new(x, (cy + 1) as f32),
                Vec2::new(x, (cy + chart_h - 1) as f32),
                1.0,
                2.0,
                0.5,
                DARK,
            );
        }
    }
    strip_chart(c, &p.threats, cx, cy, cw, chart_h);
    let lx = x0 + th * 0.5;
    let small = th * 0.8;
    let legend = |c: &mut Canvas, y: f32, s: &str, col: u8| {
        stroke_text_at(c, lx, y, s, small, (small / 7.0).max(1.0), col, Align::Left);
    };
    legend(c, cy as f32 + small * 0.7, "RCS", CYAN);
    legend(c, (cy + chart_h) as f32 - small * 0.7, "DET", AMBER);
    for t in [30, 20, 10, 0] {
        let x = right_x - t as f32 / secs * span;
        if x < cx as f32 {
            continue;
        }
        let s = if t == 0 { "0".to_string() } else { format!("-{t}") };
        stroke_text_at(
            c,
            x,
            (cy + chart_h) as f32 + small * 0.9,
            &s,
            small,
            (small / 7.0).max(1.0),
            GREY,
            Align::Centre,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seen from the side, the middle (abeam) is the strongest return, the nose's edge the
    /// weakest; from above and below the planform's, between.
    #[test]
    fn the_beam_is_red_the_nose_navy() {
        let r = 40;
        let g = globe(0, r, false, false);
        let at = |u: f32, v: f32| {
            let (tx, ty) = (((u + 1.0) * r as f32) as usize, ((1.0 - v) * r as f32) as usize);
            band(g[ty.min(2 * r - 1) * 2 * r + tx.min(2 * r - 1)])
        };
        assert_eq!(at(0.0, 0.0), DARK_RED, "abeam");
        assert_eq!(at(-0.99, 0.0), NAVY, "nose on");
        assert_ne!(at(0.0, 0.97), DARK_RED, "from above");
        assert_eq!(at(0.97, 0.97), 0, "outside");
    }

    /// A strong signal hatches the aspects it would see us from (abeam first) inside a yellow
    /// contour; the nose stays clear; no signal, no hatch.
    #[test]
    fn the_seen_aspects_are_hatched_inside_a_contour() {
        let r = 40;
        let n = 2 * r;
        let g = globe(0, r, false, false);
        let quiet = shade(&g, n, f32::INFINITY);
        assert!(!quiet.contains(&YELLOW) && !quiet.contains(&RED));
        let seen = seen_from(0.3, 0.75).expect("a signal");
        // Abeam (1.2) is seen, nose on (0.65) is not.
        assert!(seen < 1.2 && seen > 0.65, "{seen}");
        let s = shade(&g, n, seen);
        assert!(s.contains(&YELLOW) && s.contains(&RED));
        let middle = &s[(r - 3) * n + r - 3..(r - 3) * n + r + 3];
        assert!(middle.contains(&RED), "abeam hatched: {middle:?}");
        assert_eq!(s[r * n + 1], NAVY, "the nose's edge clear");
        assert_eq!(seen_from(0.3, 0.0), None);
        // A weaker signal sees less of it.
        let weak = seen_from(0.3, 0.4).unwrap();
        assert!(weak > seen);
    }
}
