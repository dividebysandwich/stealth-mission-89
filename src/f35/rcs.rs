//! The F-35C's RCS portal: its own radar signature as a globe round the aircraft, seen from
//! its right side (the nose to the left), from above or from ahead (`AvionicsState::rcs_view`,
//! the VIEW key): each point of the globe the direction a radar would look at the aircraft
//! from, coloured by the return it gets there (`mpd::rcs_dir`: red the strongest, abeam, then
//! yellow, blue, navy the weakest, nose and tail on). Over it the grid (meridians grey, the
//! aircraft's own horizon and its middle meridian white with ticks every 30 / 15 degrees), the
//! world's horizon as the aircraft's attitude tilts it (green), and the radars painting the
//! aircraft where they look from (filled on the near side, hollow behind; the most dangerous
//! a white square joined to the middle, the others by whether they track, launch or just
//! search), filtered by the F-ALL / F-TRK key. Under it whether the stores are inside (INT) or
//! on the pylons (EXT, the signature the radars see much larger).

use std::sync::Mutex;

use bevy::prelude::*;

use super::pages::{AMBER, BLACK, GREEN, GREY, RED, WHITE};
use crate::canvas::Canvas;
use crate::flight::Aircraft;
use crate::font::{Align, stroke_text_at};
use crate::mfd::MfdParams;
use crate::world::{bevy_to_wu, wu_to_bevy};

/// The signature's bands, weakest first, and the returns (`mpd::rcs_dir`) they start at.
const NAVY: u8 = 2;
const BLUE: u8 = 9;
const YELLOW: u8 = 17;
const BANDS: [(f32, u8); 4] = [(0.0, NAVY), (0.76, BLUE), (0.92, YELLOW), (1.08, RED)];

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

/// The globe's colours (a square of `2 * r` texels, 0 outside the disc), drawn once a view,
/// size and configuration: the per-texel signature is too much for every frame.
type Globe = ((u8, usize, bool, bool), Vec<u8>);
static GLOBE: Mutex<Option<Globe>> = Mutex::new(None);

fn globe(view: u8, r: usize, gear: bool, bay: bool) -> Vec<u8> {
    let (look, right, up) = axes(view);
    let n = 2 * r;
    let mut px = vec![0u8; n * n];
    for ty in 0..n {
        for tx in 0..n {
            let u = (tx as f32 + 0.5 - r as f32) / r as f32;
            let v = (r as f32 - ty as f32 - 0.5) / r as f32;
            let s = u * u + v * v;
            if s > 1.0 {
                continue;
            }
            let d = look * (1.0 - s).sqrt() + right * u + up * v;
            let k = crate::mpd::rcs_dir(d, gear, bay);
            px[ty * n + tx] = BANDS.iter().rev().find(|b| k >= b.0).map_or(NAVY, |b| b.1);
        }
    }
    px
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
    let view = av.rcs_view % 3;
    let (look, right, up) = axes(view);
    let centre = Vec2::new(x0 + w / 2.0, y0 + h / 2.0 - th * 0.5);
    let radius = (w.min(h - th * 3.0) * 0.46).max(10.0);
    let (gear, bay) = a.map_or((false, false), |a| (a.gear_down, a.bay_open));
    // The globe, texel by texel (cached), into the canvas.
    let scale = c.scale as f32;
    let r = (radius * scale) as usize;
    let key = (view, r, gear, bay);
    if let Ok(mut cache) = GLOBE.lock() {
        if cache.as_ref().is_none_or(|g| g.0 != key) {
            *cache = Some((key, globe(view, r, gear, bay)));
        }
        if let Some((_, px)) = cache.as_ref() {
            let (pw, ph) = (c.pw() as i64, c.ph() as i64);
            let left = (centre.x * scale) as i64 - r as i64;
            let top = (centre.y * scale) as i64 - r as i64;
            let n = 2 * r;
            for ty in 0..n {
                let y = top + ty as i64;
                if !(0..ph).contains(&y) {
                    continue;
                }
                for tx in 0..n {
                    let x = left + tx as i64;
                    let v = px[ty * n + tx];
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
                c.stroke(s[0].0, s[1].0, line * 0.8, GREY);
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
                c.stroke(s[0].0, s[1].0, line, WHITE);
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
            c.stroke(q - across, q + across, line, WHITE);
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
        let q = centre + out * (radius + th * 1.6);
        text(c, q.x, q.y, "FWD", WHITE, Align::Centre);
    }
    // The radars painting the aircraft where they look from.
    if let (Some(a), Ok((_, pos))) = (a, p.aircraft.single()) {
        let (e, n, _) = bevy_to_wu(pos.0);
        let own = wu_to_bevy(e, n, 0.0).with_y(pos.0.y);
        let shown = p.emitters.list.iter().filter(|r| !av.rcs_tracking || r.tracking || r.launch);
        for (k, r) in shown.enumerate() {
            let at = wu_to_bevy(r.east, r.north, r.alt as f64);
            let Some(d) = (at - own).as_vec3().try_normalize() else { continue };
            let (q, near) = to_page(a.orientation.inverse() * d);
            let col = match (k, r.launch, r.tracking) {
                (0, ..) => WHITE,
                (_, true, _) => RED,
                (_, _, true) => AMBER,
                _ => GREEN,
            };
            let s = th * 0.6;
            if k == 0 {
                c.stroke(centre, q, line, WHITE);
                if near {
                    c.fill_rect(
                        (q.x - s) as i32,
                        (q.y - s) as i32,
                        (2.0 * s) as i32,
                        (2.0 * s) as i32,
                        col,
                    );
                } else {
                    c.frame(q - Vec2::splat(s), q + Vec2::splat(s), line, col);
                }
            } else if near {
                c.circle(q.x, q.y, s, col);
            } else {
                c.ring(q, s, line, col);
            }
            text(c, q.x + s * 1.6, q.y - s * 1.6, &r.label, col, Align::Left);
        }
    }
    // The stores inside the bays (the stealthy return) or on the pylons.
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
    let y = y0 + h - th;
    text(
        c,
        x0 + th * 0.5,
        y,
        if ext { "RCS EXT" } else { "RCS INT" },
        if ext { AMBER } else { GREEN },
        Align::Left,
    );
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
            g[ty.min(2 * r - 1) * 2 * r + tx.min(2 * r - 1)]
        };
        assert_eq!(at(0.0, 0.0), RED, "abeam");
        assert_eq!(at(-0.99, 0.0), NAVY, "nose on");
        assert_ne!(at(0.0, 0.97), RED, "from above");
        assert_eq!(at(0.97, 0.97), 0, "outside");
    }
}
