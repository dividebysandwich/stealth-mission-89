//! The F-4E's radar scope, the Digital Scan Converter Group (DSCG), after the real one (the
//! Heatblur F-4E manual's radar chapters): a round green tube in a round bezel, the orange
//! range scales round its rim. The same scope in both cockpits (the pilot's a
//! repeater of the back seat's), drawn on the whole square canvas of the left MFD
//! (`avionics::draw` hands the F-4E's to `draw`), in its own phosphor colours (`colours`).
//!
//! - Air to air (`Format::Fcr`), a B-scope: azimuth across (60 degrees either side of the
//!   nose), range up from the bottom; the grid (lines at 30 degrees left and right and the
//!   centre one, four range lines a fifth of the range apart), the range at the top left, the
//!   artificial horizon (two long lines with a gap, banked and moved with the nose), the
//!   antenna's elevation (a dash against the right hand scale) and azimuth (a tick on the
//!   bottom scale); the echoes as short bars, the cursor as two short upright bars. Locked:
//!   the acquisition symbol (a bar with end ticks) on the target, the B-sweep up its azimuth,
//!   the closure top right, the allowable steering error (ASE) circle and the aim dot, the
//!   range strobes (the missile's longest and shortest ranges) at the target's azimuth, the
//!   break X inside the shortest one.
//! - The ground map (`Format::Gm`), PPI: the radar's picture in a 120 degree wedge from the
//!   aircraft low in the tube (`backdrop`), the range arcs and the 30 degree lines, the range
//!   cursor (an arc) and the offset cursor (a line along the track down to it) through the
//!   ground map's cursor or the ground lock.
//! - The pod's television picture (`Format::Tgp`): through the tube, the Pave Spike's
//!   reticle over it.
//!
//! The back seat's scope has its mode knob (`DscgMode`): off and standby dark, the test
//! pattern's eight shades, the radar's test grid, or the picture.

use std::sync::Arc;

use bevy::math::DVec2;
use bevy::prelude::*;

use super::DscgMode;
use crate::avionics::{Format, HsdView};
use crate::canvas::{Canvas, Picture};
use crate::font::{Align, stroke_text_at};
use crate::mfd::{MfdParams, MfdSide};
use crate::world::{WU, bevy_to_wu};

/// Colours past the phosphor's ramp (`intruder::phosphor`, 1..=100): the scope's black face
/// round the tube, the bezel scales' lit orange.
pub const BEZEL: u8 = 101;
pub const SCALE: u8 = 102;
/// The tube's radius as a fraction of the canvas' width: the whole round face (the cockpit's
/// screen is a disc over the canvas' inscribed circle, its bezel round it).
pub const TUBE: f32 = 0.5;
/// The boresight's height on the tube (fraction of its height): the horizon's and the bezel's
/// elevation scale's zero, the ASE circle's centre.
const MID: f32 = 0.47;
/// The B-scope: the width (fraction of the canvas' width) a degree of azimuth takes (the grid's
/// side lines at 30 degrees), range 0 and the full range up the tube (fractions of its height).
const AZ: f32 = 0.227 / 30.0;
const RANGE_0: f32 = 0.883;
const RANGE_1: f32 = 0.026;
/// The range lines' half width (fraction of the canvas' width).
const GRID_HALF: f32 = 0.29;
/// The bezel scales: a degree (fraction of the width; 60 degrees out near the rim). The
/// horizon, the antenna's elevation and its azimuth go by them.
const DEG: f32 = 0.0036;
/// The azimuth scales' rows (fractions of the height: the top one's ticks hang from it, the
/// bottom one's stand on it) and the elevation scale's column (fraction of the width), inside
/// the round tube's rim.
const AZ_TOP: f32 = 0.085;
const AZ_BOTTOM: f32 = 0.915;
const EL_X: f32 = 0.83;
/// The range figure's and the closure's row (fraction of the height), under the top scale.
const FIGURES: f32 = 0.145;
/// The aim dot's steering error and the ASE circle: a degree (fraction of the width; the
/// largest circle 25 degrees across).
const ASE_DEG: f32 = 0.0144;
const ASE_SMALL: f32 = 0.045;
const ASE_LARGE: f32 = 0.18;
/// The ground map: the aircraft on the tube (fractions of the height), the full range's radius.
const PPI_ORIGIN: f32 = 0.985;
const PPI_RADIUS: f32 = 0.95;
/// Range lines and arcs: fractions of the range.
const RANGE_LINES: [f32; 4] = [0.2, 0.4, 0.6, 0.8];

/// The scope's colours: the phosphor's green ramp, the face's black, the scales' orange.
pub fn colours() -> Arc<[u32; 256]> {
    let mut lut = *crate::intruder::phosphor([7, 12, 9], [70, 255, 110]);
    lut[BEZEL as usize] = u32::from_le_bytes([34, 35, 37, 255]);
    lut[SCALE as usize] = u32::from_le_bytes([226, 96, 54, 255]);
    Arc::new(lut)
}

/// The phosphor at brightness `t` (0..1).
fn ink(t: f32) -> u8 {
    crate::intruder::ink(t)
}

/// Symbols, the grid, old echoes.
fn bright() -> u8 {
    ink(0.86)
}
fn grid() -> u8 {
    ink(0.6)
}
fn dim() -> u8 {
    ink(0.36)
}

/// Draws the scope (the whole canvas).
pub fn draw(p: &MfdParams, c: &mut Canvas) {
    let mode = if p.phantom.wso { p.phantom.dscg } else { DscgMode::Rdr };
    match mode {
        // Dark, but not see-through over the pod's picture.
        DscgMode::Off | DscgMode::Stby => c.clear(1),
        DscgMode::Test => {
            c.clear(0);
            test_shades(c);
        }
        DscgMode::Bit => {
            c.clear(0);
            bscope_grid(c, p, true);
        }
        DscgMode::Rdr | DscgMode::Tv => {
            c.clear(0);
            let f = p.state.av.format(MfdSide::Left);
            match f {
                Format::Gm => draw_map(p, c),
                Format::Tgp => draw_tv(p, c),
                _ => draw_aa(p, c),
            }
            legend(c, f);
        }
    }
    face(c);
    scales(c);
}

/// What the scope shows (and so what the slew controls move: the radar's cursor, the ground
/// map's, the pod), under the range figure: A/A, MAP or TV (the scope's keys).
fn legend(c: &mut Canvas, f: Format) {
    let (w, h) = (c.w as f32, c.h as f32);
    let text = match f {
        Format::Gm => "MAP",
        Format::Tgp => "TV",
        _ => "A/A",
    };
    stroke_text_at(c, 0.33 * w, (FIGURES + 0.055) * h, text, 6.5, 1.0, grid(), Align::Centre);
}

/// The DSCG shows the pod's picture through its tube (TV, the pod live).
pub fn see_through(p: &MfdParams) -> bool {
    let mode = if p.phantom.wso { p.phantom.dscg } else { DscgMode::Rdr };
    matches!(mode, DscgMode::Rdr | DscgMode::Tv) && p.camera_see_through(MfdSide::Left)
}

/// The face round the round tube, black (outside the cockpit's round screen).
fn face(c: &mut Canvas) {
    let (pw, ph) = (c.pw(), c.ph());
    let (cx, cy) = (pw as f32 / 2.0, ph as f32 / 2.0);
    let r = TUBE * pw as f32;
    for y in 0..ph {
        let dy = y as f32 + 0.5 - cy;
        let half = (r * r - dy * dy).max(0.0).sqrt();
        let (x0, x1) =
            ((cx - half).round().max(0.0) as usize, (cx + half).round().min(pw as f32) as usize);
        let row = &mut c.px[y * pw..(y + 1) * pw];
        row[..x0.min(pw)].fill(BEZEL);
        row[x1.max(x0).min(pw)..].fill(BEZEL);
    }
}

/// The bezel's range scales, lit orange round the tube's rim: the azimuth scales top and
/// bottom (a tick every 10 degrees, 30 marked), the elevation scale down the right (60 and
/// 30 marked over and under its zero caret), the horizon's marks either side.
fn scales(c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32);
    let cx = w / 2.0;
    let mid = MID * h;
    let deg = DEG * w;
    let pen = 1.0;
    for d in (-60..=60).step_by(10) {
        let x = cx + d as f32 * deg;
        let long = d % 30 == 0;
        let len = if long { 0.022 * h } else { 0.012 * h };
        c.stroke(Vec2::new(x, AZ_TOP * h), Vec2::new(x, AZ_TOP * h + len), pen, SCALE);
        c.stroke(Vec2::new(x, AZ_BOTTOM * h - len), Vec2::new(x, AZ_BOTTOM * h), pen, SCALE);
    }
    for d in [-30.0f32, 30.0] {
        let x = cx + d * deg;
        stroke_text_at(c, x, (AZ_TOP - 0.03) * h, "30", 6.5, 0.9, SCALE, Align::Centre);
        stroke_text_at(c, x, (AZ_BOTTOM + 0.03) * h, "30", 6.5, 0.9, SCALE, Align::Centre);
    }
    // Elevation: ticks every 10 degrees, the 30s and 60s labelled, a caret at its zero.
    let x = EL_X * w;
    for d in (-60i32..=60).step_by(10) {
        let y = mid - d as f32 * deg;
        if d == 0 {
            continue;
        }
        let len = if d % 30 == 0 { 0.02 * w } else { 0.011 * w };
        c.stroke(Vec2::new(x, y), Vec2::new(x + len, y), pen, SCALE);
        if d % 30 == 0 {
            let label = (d.abs()).to_string();
            stroke_text_at(c, x + 0.045 * w, y, &label, 6.0, 0.9, SCALE, Align::Centre);
        }
    }
    // The horizon's marks: a Y on its side either side (the right one the elevation's zero).
    for side in [-1.0f32, 1.0] {
        let tip = Vec2::new(cx + side * (EL_X - 0.49) * w, mid);
        let back = cx + side * (EL_X - 0.455) * w;
        c.stroke(tip, Vec2::new(back, mid - 0.025 * h), pen, SCALE);
        c.stroke(tip, Vec2::new(back, mid + 0.025 * h), pen, SCALE);
        if side < 0.0 {
            c.stroke(Vec2::new(cx - (EL_X - 0.525) * w, mid), tip, pen, SCALE);
        }
    }
}

/// The B-scope's point at azimuth `az` (radians right of the nose) and a fraction `k` of the
/// range.
fn bscope(c: &Canvas, az: f32, k: f32) -> Vec2 {
    let (w, h) = (c.w as f32, c.h as f32);
    Vec2::new(w / 2.0 + az.to_degrees() * AZ * w, (RANGE_0 - k * (RANGE_0 - RANGE_1)) * h)
}

/// The air to air radar's range (nautical miles, as the scope's figure) or the ground map's.
fn range_label(nm: f32) -> String {
    format!("{}", nm.round() as i32)
}

/// The B-scope's grid, its range figure and (`all`, the radar's test grid) nothing else.
fn bscope_grid(c: &mut Canvas, p: &MfdParams, test: bool) {
    let (w, h) = (c.w as f32, c.h as f32);
    let cx = w / 2.0;
    let pen = 1.0;
    let g = grid();
    for k in RANGE_LINES {
        let y = bscope(c, 0.0, k).y;
        c.stroke(Vec2::new(cx - GRID_HALF * w, y), Vec2::new(cx + GRID_HALF * w, y), pen, g);
    }
    let (top, bottom) = (bscope(c, 0.0, 0.8).y - 0.045 * h, bscope(c, 0.0, 0.2).y + 0.045 * h);
    for az in [-30.0f32, 30.0] {
        let x = bscope(c, az.to_radians(), 0.0).x;
        c.stroke(Vec2::new(x, top), Vec2::new(x, bottom), pen, g);
    }
    c.stroke(Vec2::new(cx, 0.075 * h), Vec2::new(cx, 0.91 * h), pen, g);
    if test {
        // The test grid: the scan's edges too.
        for az in [-60.0f32, 60.0] {
            let x = bscope(c, az.to_radians(), 0.0).x;
            c.stroke(Vec2::new(x, top), Vec2::new(x, bottom), pen, g);
        }
        return;
    }
    let nm = p.state.av.fcr_range_m() / 1852.0;
    stroke_text_at(c, 0.33 * w, FIGURES * h, &range_label(nm), 9.0, 1.2, bright(), Align::Centre);
}

/// The artificial horizon: two long lines with a gap at the boresight, banked with the
/// aircraft and down as the nose comes up; the antenna's elevation against the right scale.
fn horizon(p: &MfdParams, c: &mut Canvas) {
    let Ok((a, _)) = p.aircraft.single() else { return };
    let (w, h) = (c.w as f32, c.h as f32);
    let (_, pitch, roll) = a.euler();
    let o = Vec2::new(w / 2.0, MID * h) + Vec2::Y * pitch.to_degrees() * DEG * w;
    let d = Vec2::new(roll.cos(), -roll.sin());
    for s in [-1.0, 1.0] {
        c.stroke(o + d * s * 0.11 * w, o + d * s * 0.3 * w, 1.3, bright());
    }
}

/// The antenna's elevation (a dash against the right scale) and azimuth (a tick on the
/// bottom scale), degrees.
fn antenna(c: &mut Canvas, az: f32, el: f32) {
    let (w, h) = (c.w as f32, c.h as f32);
    let y = MID * h - el.to_degrees().clamp(-60.0, 60.0) * DEG * w;
    c.stroke(Vec2::new((EL_X - 0.105) * w, y), Vec2::new((EL_X - 0.045) * w, y), 2.0, bright());
    let x = w / 2.0 + az.to_degrees().clamp(-60.0, 60.0) * DEG * w;
    c.stroke(Vec2::new(x, (AZ_BOTTOM - 0.03) * h), Vec2::new(x, AZ_BOTTOM * h), 1.6, bright());
}

/// The radar's air to air picture (the module's B-scope).
fn draw_aa(p: &MfdParams, c: &mut Canvas) {
    use crate::aa_radar::GIMBAL;
    let av = &p.state.av;
    let (w, h) = (c.w as f32, c.h as f32);
    bscope_grid(c, p, false);
    horizon(p, c);
    // The cursor the slew controls move: two short upright bars, on in standby and over a
    // lock too (pressed on another echo, the lock goes to it).
    let (az, k) = fcr_cursor(av.fcr_cursor);
    let q = bscope(c, az, k);
    for s in [-1.0, 1.0] {
        let x = q.x + s * 0.02 * w;
        c.stroke(Vec2::new(x, q.y - 0.011 * h), Vec2::new(x, q.y + 0.011 * h), 1.5, bright());
    }
    let Some(radar) = p.aa_radar.as_deref().filter(|r| r.on) else {
        if av.radar_standby {
            stroke_text_at(c, w / 2.0, 0.83 * h, "STBY", 7.0, 1.0, dim(), Align::Centre);
        }
        return;
    };
    let range = av.fcr_range_m();
    antenna(c, radar.beam, radar.elevation);
    // Jammers' strobes: bright streaks up their azimuth.
    for s in &radar.strobes {
        if s.az.abs() > GIMBAL {
            continue;
        }
        let ink = if s.age > radar.frame { dim() } else { ink(0.7) };
        for k in 0..24 {
            let (a, b) = (k as f32 / 24.0, (k as f32 + 0.6) / 24.0);
            c.stroke(bscope(c, s.az, a), bscope(c, s.az, b), 1.6, ink);
        }
    }
    // The echoes: short bars, the old ones fading.
    for b in &radar.bricks {
        let k = b.range / range;
        if k > 1.0 || b.az.abs() > GIMBAL {
            continue;
        }
        let q = bscope(c, b.az, k);
        let ink = if b.age > radar.frame { ink(0.42) } else { ink(0.95) };
        c.stroke(q - Vec2::X * 0.017 * w, q + Vec2::X * 0.017 * w, 2.2, ink);
    }
    let Some(t) = radar.track else { return };
    // Locked: the B-sweep up the antenna's azimuth, the acquisition symbol on the target.
    for k in 0..30 {
        let (a, b) = (k as f32 / 30.0, (k as f32 + 0.45) / 30.0);
        c.stroke(bscope(c, radar.beam, a), bscope(c, radar.beam, b), 1.2, ink(0.5));
    }
    let k = (t.range / range).min(1.0);
    let q = bscope(c, t.az, k);
    let (half, tick) = (0.026 * w, 0.011 * h);
    c.stroke(q - Vec2::X * half, q + Vec2::X * half, 1.4, bright());
    for s in [-1.0, 1.0] {
        let x = q.x + s * half;
        c.stroke(Vec2::new(x, q.y - tick), Vec2::new(x, q.y + tick), 1.4, bright());
    }
    // The closure (knots, opening negative) top right.
    let vc = (t.closure * 1.943_84).round() as i32;
    let text =
        if vc >= 0 { format!("{:04}", vc.min(9999)) } else { format!("-{:03}", (-vc).min(999)) };
    stroke_text_at(c, 0.64 * w, FIGURES * h, &text, 9.0, 1.2, bright(), Align::Centre);
    intercept(p, c, t, range);
}

/// The intercept computer's symbols against the locked target (`t`, the range `range` m to
/// the scope's top): the range strobes at its azimuth, the ASE circle and the aim dot, the
/// break X inside the missile's shortest range.
fn intercept(p: &MfdParams, c: &mut Canvas, t: crate::aa_radar::Track, range: f32) {
    let Some(z) = p.cues.launch_zone else { return };
    let (w, h) = (c.w as f32, c.h as f32);
    let centre = Vec2::new(w / 2.0, MID * h);
    let strobe = |c: &mut Canvas, km: f32| {
        let k = km * 1000.0 / range;
        if k <= 1.0 {
            let q = bscope(c, t.az, k);
            c.stroke(q - Vec2::X * 0.045 * w, q + Vec2::X * 0.045 * w, 1.5, bright());
        }
    };
    if let Some((lo, hi)) = z.zone_km {
        strobe(c, hi);
        strobe(c, z.no_escape_km.filter(|n| *n < hi).unwrap_or(lo));
    }
    if z.too_close {
        // The break X: its four arms, the middle clear.
        for d in
            [Vec2::new(1.0, 1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0)]
        {
            let d = d.normalize();
            c.stroke(centre + d * 0.1 * w, centre + d * 0.38 * w, 1.5, bright());
        }
        return;
    }
    // The ASE circle: small out of the zone, growing to its largest in the middle of it.
    let f =
        z.zone_km.map_or(0.0, |(lo, hi)| ((hi - z.range_km) / (hi - lo).max(0.01)).clamp(0.0, 1.0));
    let grow = (3.0 * f).min(3.0 * (1.0 - f)).min(1.0);
    let r = (ASE_SMALL + (ASE_LARGE - ASE_SMALL) * grow) * w;
    c.ring(centre, r, 1.4, bright());
    // The aim dot: the steering error to the target.
    let err = Vec2::new(t.az.to_degrees(), -t.el.to_degrees()) * ASE_DEG * w;
    let q = centre + err.clamp_length_max(0.42 * w);
    let s = 0.012 * w;
    c.fill_rect(
        (q.x - s) as i32,
        (q.y - s) as i32,
        (2.0 * s).ceil() as i32,
        (2.0 * s).ceil() as i32,
        bright(),
    );
}

/// The generic B-scope's cursor (`avionics::fcr_scope` pixels) as an azimuth and a fraction of
/// the range.
fn fcr_cursor(cursor: Vec2) -> (f32, f32) {
    let (lo, hi) = crate::avionics::fcr_scope();
    let az = ((cursor.x - lo.x) / (hi.x - lo.x) * 2.0 - 1.0) * crate::aa_radar::GIMBAL;
    let k = ((hi.y - cursor.y) / (hi.y - lo.y)).clamp(0.0, 1.0);
    (az, k)
}

/// The ground map's view of the tube (`w` by `h` drawing units): the aircraft low in it, the
/// map's range to `PPI_RADIUS`.
fn map_view(p: &MfdParams, w: f32, h: f32) -> Option<HsdView> {
    let (a, pos) = p.aircraft.single().ok()?;
    let (e, n, _) = bevy_to_wu(pos.0);
    let radius = PPI_RADIUS * h;
    let range_m = p.state.av.gm_range_km() as f64 * 1000.0;
    Some(HsdView {
        own: DVec2::new(e, n),
        heading: a.euler().0 as f64,
        origin: Vec2::new(w / 2.0, PPI_ORIGIN * h),
        scale: radius as f64 / (range_m / WU),
        radius,
    })
}

/// The ground map (PPI): the radar's picture is the backdrop (`backdrop`); over it the range
/// arcs, the 30 degree lines and the centre line, the cursors, the horizon and the antenna's
/// elevation.
fn draw_map(p: &MfdParams, c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32);
    let Some(view) = map_view(p, w, h) else { return };
    let (o, r) = (view.origin, view.radius);
    let g = grid();
    let half = crate::ground_radar::SCAN_HALF;
    // Arcs from the display's +x axis, clockwise (y down): up is -90 degrees.
    let (a0, a1) = (-std::f32::consts::FRAC_PI_2 - half, -std::f32::consts::FRAC_PI_2 + half);
    for k in RANGE_LINES {
        c.arc(o, r * k, a0, a1, 1.0, g);
    }
    let at = |az: f32, k: f32| o + Vec2::new(az.sin(), -az.cos()) * r * k;
    for deg in [-30.0f32, 30.0] {
        c.stroke(o, at(deg.to_radians(), 1.05), 1.0, g);
    }
    c.stroke(o, at(0.0, 1.05), 1.0, g);
    let nm = p.state.av.gm_range_km() / 1.852;
    stroke_text_at(c, 0.33 * w, FIGURES * h, &range_label(nm), 9.0, 1.2, bright(), Align::Centre);
    horizon(p, c);
    let radar_on = p.radar.as_deref().is_some_and(|r| r.on);
    if let Some(radar) = p.aa_radar.as_deref().filter(|_| radar_on) {
        antenna(c, 0.0, radar.elevation);
    }
    if !radar_on && p.state.av.radar_standby {
        stroke_text_at(c, w / 2.0, 0.5 * h, "STBY", 7.0, 1.0, dim(), Align::Centre);
    }
    // The ground lock: a small diamond.
    if let Some((e, n)) = p.contacts.ground_lock {
        let q = view.to_screen(e, n);
        if (q - o).length() <= r * 1.05 && q.y <= o.y {
            let s = 0.022 * w;
            let pts = [q - Vec2::Y * s, q + Vec2::X * s, q + Vec2::Y * s, q - Vec2::X * s];
            c.polyline(&[pts[0], pts[1], pts[2], pts[3], pts[0]], 1.4, bright());
        }
    }
    // The cursors the slew controls move (the ground map's cursor, kept inside the wedge): the
    // range cursor, an arc at its range across the wedge; the offset cursor, a line along the
    // track from the top down to it. Pressed on a lock, the lock lets go.
    let ac = p.aircraft.single().ok();
    let Some(t) =
        crate::avionics::gm_view(&p.state.av, ac).map(|v| v.to_world(p.state.av.gm_cursor))
    else {
        return;
    };
    let d = view.to_screen(t.x, t.y) - o;
    let az = d.x.atan2(-d.y).clamp(-half, half);
    let k = (d.length() / r).clamp(0.02, 1.0);
    let q = at(az, k);
    c.arc(o, k * r, a0, a1, 1.6, bright());
    c.stroke(Vec2::new(q.x, 0.03 * h), q, 1.4, bright());
}

/// The ground map's picture for the F-4E's scope (`avionics::gm_backdrop`'s): the radar's
/// picture through the PPI's view, `pw` by `ph` texels of `scale` drawing units.
pub fn backdrop(
    p: &MfdParams,
    prev: Option<Arc<Picture>>,
    pw: usize,
    ph: usize,
    scale: f32,
) -> Option<Arc<Picture>> {
    let mode = if p.phantom.wso { p.phantom.dscg } else { DscgMode::Rdr };
    if !matches!(mode, DscgMode::Rdr | DscgMode::Tv)
        || p.state.av.format(MfdSide::Left) != Format::Gm
    {
        return None;
    }
    let view = map_view(p, pw as f32 / scale, ph as f32 / scale)?;
    let radar = p.radar.as_deref()?;
    let mut pic = prev
        .filter(|pic| pic.w == pw && pic.h == ph)
        .unwrap_or_else(|| Arc::new(Picture { w: pw, h: ph, rgba: vec![0; pw * ph * 4] }));
    if Arc::get_mut(&mut pic).is_none() {
        pic = Arc::new(Picture { w: pw, h: ph, rgba: vec![0; pw * ph * 4] });
    }
    radar.draw(&view, scale, Arc::get_mut(&mut pic)?);
    Some(pic)
}

/// The pod's television picture through the tube: the Pave Spike's reticle (a cross with its
/// middle open) and its mode.
fn draw_tv(p: &MfdParams, c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32);
    let o = Vec2::new(w / 2.0, h / 2.0);
    if !p.cam.live {
        c.clear(1);
        stroke_text_at(c, o.x, o.y, "NO VIDEO", 7.0, 1.0, dim(), Align::Centre);
        return;
    }
    let ink = bright();
    for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        c.stroke(o + d * 0.035 * w, o + d * 0.2 * w, 1.3, ink);
    }
    let mode = p.state.av.tgp.mode.label();
    stroke_text_at(c, 0.22 * w, 0.84 * h, mode, 6.5, 1.0, ink, Align::Left);
    if let Some(km) = p.cam.range_km {
        let nm = format!("{:.1}", km / 1.852);
        stroke_text_at(c, 0.78 * w, 0.84 * h, &nm, 6.5, 1.0, ink, Align::Right);
    }
}

/// The DSCG's test pattern: eight bars of the phosphor's shades.
fn test_shades(c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32);
    let x0 = 0.12 * w;
    let bar = 0.76 * w / 8.0;
    for k in 0..8 {
        let x = x0 + k as f32 * bar;
        c.fill_rect(
            x as i32,
            (0.2 * h) as i32,
            bar.ceil() as i32,
            (0.6 * h) as i32,
            ink(k as f32 / 7.0),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cursor's corners map to the gimbals' edges and the range's ends.
    #[test]
    fn cursor_maps_to_the_bscope() {
        let (lo, hi) = crate::avionics::fcr_scope();
        let (az, k) = fcr_cursor(lo);
        assert!((az + crate::aa_radar::GIMBAL).abs() < 1e-4 && (k - 1.0).abs() < 1e-4);
        let (az, k) = fcr_cursor(hi);
        assert!((az - crate::aa_radar::GIMBAL).abs() < 1e-4 && k.abs() < 1e-4);
    }

    /// The grid's side lines stand at 30 degrees; the B-scope's 60 degrees stay on the tube.
    #[test]
    fn bscope_fits_the_tube() {
        let c = Canvas::scaled(231, 231, 2);
        let x = |deg: f32| bscope(&c, deg.to_radians(), 0.5).x / c.w as f32 - 0.5;
        assert!((x(30.0) - 0.227).abs() < 1e-3);
        assert!(x(60.0) < TUBE);
    }
}
