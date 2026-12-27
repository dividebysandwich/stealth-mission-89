//! High-resolution HUD in the style of the F-16's: NAV, AA (air-to-air) and AG
//! (air-to-ground) symbology drawn with thin strokes into a large monochrome canvas. The
//! combiner glass (assets/shaders/hud_glass.wgsl) maps it to directions from the eye and draws
//! every set pixel in HUD green.
//!
//! Canvas pixels are angular: (x, y) is the direction (x - CX, CY - y) / scale in the
//! tangent plane one unit in front of the eye (aircraft frame), so symbols placed by
//! projecting a direction sit on that direction in the world. The scale is the aircraft's
//! (`HudFrame::scale`): a smaller combiner shows the same symbology over a smaller angle.

use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::font::{Align, stroke_text, stroke_text_at, stroke_width};

use super::{HudFrame, HudMode};

/// Canvas size (tall enough for the field to reach a big combiner's lower edge at the jets'
/// scales, `field`).
pub const WIDTH: usize = 1280;
pub const HEIGHT: usize = 800;
/// Boresight (canvas pixels) and pixels per unit of the tangent plane.
pub const CX: f32 = 640.0;
pub const CY: f32 = 280.0;
/// Pixels per unit of a large combiner (`AircraftSpec::hud_scale`: the aircraft that use it).
pub const SCALE: f32 = 1024.0;

/// Ink (any colour but the transparent 0; the glass draws all ink in HUD green).
pub(super) const INK: u8 = 15;
/// Pen widths and text heights (pixels).
pub(super) const PEN: f32 = 2.4;
pub(super) const THIN: f32 = 1.8;
pub(super) const TEXT: f32 = 15.0;
pub(super) const SMALL: f32 = 12.0;
/// Area symbols are kept inside (the F-117A's combiner is roughly x 182..1098, y 14..483; its
/// lower edge is seen over the glare shield, so the field reaches a little past it). Its lower
/// edge is the combiner glass's (`HudFrame::field_bottom`, `field`).
pub(super) const FIELD: (Vec2, Vec2) = (Vec2::new(250.0, 75.0), Vec2::new(1030.0, 490.0));
/// The field's lowest bottom row (over the readouts' top row) and its gap to the canvas edge.
pub(super) const FIELD_LOWEST: f32 = 400.0;
pub(super) const FIELD_MARGIN: f32 = 12.0;

/// The field of this frame: down to the combiner glass's lower edge.
pub fn field(f: &HudFrame) -> (Vec2, Vec2) {
    let bottom = f.field_bottom.unwrap_or(FIELD.1.y);
    (FIELD.0, Vec2::new(FIELD.1.x, bottom.clamp(FIELD_LOWEST, HEIGHT as f32 - FIELD_MARGIN)))
}

/// The heading tape's row, and the room over it its numbers take.
const HEADING_ROW: f32 = 58.0;
const HEADING_ROOM: f32 = 34.0;
/// The lowest the top of the picture drops to stay on a short combiner (rows over the
/// boresight left for it).
const TOP_DROP_ROOM: f32 = 110.0;

/// How far the heading tape and the readouts along the top are drawn lower than on the
/// F-117A's combiner: under the glass's upper edge (`HudFrame::field_top`), where that is
/// lower than they are.
pub fn top_drop(f: &HudFrame) -> f32 {
    f.field_top.map_or(0.0, |top| {
        (top + HEADING_ROOM - HEADING_ROW).clamp(0.0, CY - TOP_DROP_ROOM - HEADING_ROW)
    })
}

/// The canvas row (at `scale`) a point seen from the eye shows on (cockpit frame, metres from
/// the eye), a little below it (the glass's lower edge is seen over the glare shield); None
/// when it is not ahead.
pub fn glass_row(p: Vec3, scale: f32) -> Option<f32> {
    (p.z < -1e-3).then(|| CY - scale * p.y / -p.z + 8.0)
}

/// Pixel of a direction in the aircraft frame (x right, y up, -z forward) at `scale` pixels
/// per unit; None behind.
pub fn project(d: Vec3, scale: f32) -> Option<Vec2> {
    let z = -d.z;
    (z > 1e-3).then(|| Vec2::new(CX + scale * d.x / z, CY - scale * d.y / z))
}

pub(super) fn inside(field: (Vec2, Vec2), p: Vec2) -> bool {
    p.cmpge(field.0).all() && p.cmple(field.1).all()
}

pub(super) fn text(c: &mut Canvas, x: f32, y: f32, s: &str, align: Align) {
    stroke_text_at(c, x, y, s, TEXT, PEN * 0.85, INK, align);
}

pub(super) fn small(c: &mut Canvas, x: f32, y: f32, s: &str, align: Align) {
    stroke_text_at(c, x, y, s, SMALL, THIN, INK, align);
}

/// The message's width at most: the field's middle, clear of the scales at its sides.
const MESSAGE_WIDTH: f32 = 560.0;

/// The message's lines at text height `h`.
fn message_lines(message: &str, h: f32) -> Vec<String> {
    crate::font::wrap(message, |line| stroke_width(line, h) <= MESSAGE_WIDTH)
}

/// The message's text height: larger for Chinese, Japanese and Korean, whose strokes would
/// merge at the other texts' size.
fn message_height(message: &str) -> f32 {
    if message.chars().any(|c| c >= '\u{2e80}') { TEXT * 1.4 } else { TEXT }
}

/// How much lower than under one line what follows the message goes.
fn message_drop(c: &Canvas, f: &HudFrame) -> f32 {
    f.message.as_deref().map_or(0.0, |m| {
        let h = message_height(m) * c.text_scale;
        (message_lines(m, h).len() - 1) as f32 * 1.5 * h
    })
}

/// The message centred from row `y` down, broken into lines; returns its `message_drop`.
pub(super) fn message(c: &mut Canvas, f: &HudFrame, y: f32) -> f32 {
    let Some(m) = &f.message else { return 0.0 };
    let height = message_height(m);
    let h = height * c.text_scale;
    let lines = message_lines(m, h);
    for (k, line) in lines.iter().enumerate() {
        let y = y + k as f32 * 1.5 * h;
        stroke_text_at(c, CX, y, line, height, PEN * 0.85, INK, Align::Centre);
    }
    (lines.len() - 1) as f32 * 1.5 * h
}

/// Text in a box (readouts; also the helmet's, `hmd.rs`).
pub(crate) fn boxed(c: &mut Canvas, x: f32, y: f32, s: &str, min_chars: usize, align: Align) {
    let w = stroke_width(s, TEXT).max(stroke_width(&"0".repeat(min_chars), TEXT));
    let x0 = match align {
        Align::Left => x,
        Align::Centre => x - w / 2.0,
        Align::Right => x - w,
    };
    stroke_text(c, x0 + (w - stroke_width(s, TEXT)), y - TEXT / 2.0, s, TEXT, PEN * 0.85, INK);
    c.frame(
        Vec2::new(x0 - 6.0, y - TEXT / 2.0 - 6.0),
        Vec2::new(x0 + w + 6.0, y + TEXT / 2.0 + 6.0),
        THIN,
        INK,
    );
}

pub(super) fn diamond(c: &mut Canvas, p: Vec2, r: f32) {
    c.polyline(
        &[
            p + Vec2::new(0.0, -r),
            p + Vec2::new(r, 0.0),
            p + Vec2::new(0.0, r),
            p + Vec2::new(-r, 0.0),
            p + Vec2::new(0.0, -r),
        ],
        PEN,
        INK,
    );
}

/// Where a cue in direction `d` (aircraft frame) is drawn: where it is seen, else (`true`) at
/// the edge of the area inside the tapes, clear of the speed and altitude boxes and above the
/// readouts, in its direction.
pub(super) fn kept_in_field(d: Vec3, f: &HudFrame, r: f32) -> Option<(Vec2, bool)> {
    let p = project(d, f.scale);
    if let Some(p) = p.filter(|&p| inside(field(f), p)) {
        return Some((p, false));
    }
    let centre = Vec2::new(CX, CY);
    let dir = p.map_or(Vec2::new(d.x, -d.y), |p| p - centre).try_normalize()?;
    let (lo, hi) = (Vec2::new(430.0, FIELD.0.y + 2.0 * r), Vec2::new(830.0, 345.0));
    let reach = |d: f32, lo: f32, hi: f32, c: f32| match d {
        d if d > 1e-6 => (hi - c) / d,
        d if d < -1e-6 => (lo - c) / d,
        _ => f32::INFINITY,
    };
    let t = reach(dir.x, lo.x, hi.x, CX).min(reach(dir.y, lo.y, hi.y, CY));
    Some((centre + dir * t, true))
}

pub(super) fn cross_out(c: &mut Canvas, q: Vec2, r: f32) {
    let k = r * 0.7;
    c.stroke(q + Vec2::new(-k, -k), q + Vec2::new(k, k), THIN, INK);
    c.stroke(q + Vec2::new(-k, k), q + Vec2::new(k, -k), THIN, INK);
}

/// The player's kill: a cross over where it was, a box flashing round it while new, and
/// SPLASH (an aircraft) or KILL over it; off the field only the word, under the message
/// lines.
pub(super) fn kill_mark(c: &mut Canvas, f: &HudFrame, k: &super::KillCue) {
    const R: f32 = 22.0;
    let Some((q, off)) = kept_in_field(k.dir, f, R) else { return };
    if off {
        // (Under the message and status lines: at the field's edge it would sit on the flight
        // path marker.)
        let y = 183.0 + message_drop(c, f);
        text(c, CX, y, k.word(), Align::Centre);
        return;
    }
    let x = R * 0.75;
    c.stroke(q + Vec2::new(-x, -x), q + Vec2::new(x, x), PEN, INK);
    c.stroke(q + Vec2::new(-x, x), q + Vec2::new(x, -x), PEN, INK);
    if k.box_on() {
        c.frame(q - Vec2::splat(R), q + Vec2::splat(R), PEN, INK);
    }
    // (Above: the lock box's range readout goes under it.)
    text(c, q.x, q.y - R - 18.0, k.word(), Align::Centre);
}

/// The steerpoint diamond (direction in the aircraft frame); off the field it waits at the
/// field's edge in the steerpoint's direction, crossed out.
pub(super) fn steerpoint_cue(c: &mut Canvas, d: Vec3, f: &HudFrame) {
    const R: f32 = 9.0;
    let Some((q, off)) = kept_in_field(d, f, R) else { return };
    diamond(c, q, R);
    if off {
        cross_out(c, q, R);
    }
}

/// Where the targeting pod looks: a small circle with a dot; off the field at its edge,
/// crossed out.
pub(super) fn pod_cue(c: &mut Canvas, d: Vec3, f: &HudFrame) {
    const R: f32 = 8.0;
    let Some((q, off)) = kept_in_field(d, f, R) else { return };
    c.ring(q, R, THIN, INK);
    if off {
        cross_out(c, q, R);
    } else {
        c.circle(q.x, q.y, 1.5, INK);
    }
}

/// Screen directions of the horizon (to the right) and of world "down", from the attitude.
pub(super) fn horizon_axes(f: &HudFrame) -> (Vec2, Vec2) {
    let inv = f.orientation.inverse();
    let fwd = f.orientation * Vec3::NEG_Z;
    let level = Vec3::new(fwd.x, 0.0, fwd.z).try_normalize().unwrap_or(Vec3::NEG_Z);
    let right = Vec3::new(-level.z, 0.0, level.x);
    let a = project(inv * level, f.scale);
    let b = project(inv * (level + right * 0.01), f.scale);
    let h = match (a, b) {
        (Some(a), Some(b)) => (b - a).try_normalize().unwrap_or(Vec2::X),
        _ => {
            let (_, _, roll) = euler(f);
            Vec2::new(roll.cos(), -roll.sin())
        }
    };
    (h, Vec2::new(-h.y, h.x))
}

pub(super) fn euler(f: &HudFrame) -> (f32, f32, f32) {
    let o = f.orientation;
    let fw = o * Vec3::NEG_Z;
    let r = o * Vec3::X;
    let u = o * Vec3::Y;
    (
        fw.x.atan2(-fw.z).rem_euclid(std::f32::consts::TAU),
        fw.y.clamp(-1.0, 1.0).asin(),
        (-r.y).atan2(u.y),
    )
}

/// Draws the whole HUD.
pub fn draw(c: &mut Canvas, f: &HudFrame) {
    c.reset_clip();
    let st = &f.state;
    // The F-16's mission computer down: only the standby reticle, at its depression.
    if let Some(mils) = st.standby_reticle {
        standby_reticle(c, f.scale, mils);
        return;
    }
    // The F-16's HUD panel (`viper::hud_panel`): its test pictures, the flight path switch.
    let panel = st.panel.as_ref();
    if let Some(picture) = panel.and_then(|p| p.test) {
        test_picture(c, f, picture);
        return;
    }
    let fpm_switch = panel.map_or(0, |p| p.fpm);
    let inv = f.orientation.inverse();
    let (h, down) = horizon_axes(f);

    // Flight path marker (caged to the field with an X when it would leave it).
    // A slow helicopter (or a V/STOL type with its nozzles down) has no meaningful flight path:
    // the ladder centres on the boresight, the drift vector shows where it goes.
    let jet_borne = f.vtol.is_some_and(|v| v.nozzle > HOVER_NOZZLE);
    let hover = (f.heli.is_some() || jet_borne) && f.knots < HOVER_KNOTS;
    let fpm_raw = if hover { Some(Vec2::new(CX, CY)) } else { project(inv * f.path_dir, f.scale) };
    // The drift cut-out holds it in the middle across: only its climb or dive shows.
    let fpm_raw =
        if st.drift_cutout && !hover { fpm_raw.map(|p| Vec2::new(CX, p.y)) } else { fpm_raw };
    let fld = field(f);
    let fpm = fpm_raw.map_or(Vec2::new(CX, fld.1.y), |p| p.clamp(fld.0, fld.1));
    let caged = fpm_raw.is_none_or(|p| !inside(fld, p));

    if fpm_switch == 0 && (st.declutter < 2 || st.mode == HudMode::Nav) {
        pitch_ladder(c, f, fpm, h, down);
    }
    // On an ILS approach the marker and the bars it steers by rise together as far as they
    // must to stay inside the field: the bars still show the way to the glide path from it.
    let fpm = if f.ils.is_some() && !hover {
        Vec2::new(fpm.x, fpm.y.min(fld.1.y - ILS_REACH))
    } else {
        fpm
    };
    if !hover && fpm_switch < 2 {
        flight_path_marker(c, fpm, caged);
    }
    // Gun cross at the boresight.
    for d in [Vec2::X, Vec2::Y] {
        c.stroke(Vec2::new(CX, CY) + d * 5.0, Vec2::new(CX, CY) + d * 15.0, PEN, INK);
        c.stroke(Vec2::new(CX, CY) - d * 5.0, Vec2::new(CX, CY) - d * 15.0, PEN, INK);
    }
    if f.camera_sight {
        let p = Vec2::new(CX, CY + 176.0);
        c.stroke(p - Vec2::X * 14.0, p + Vec2::X * 14.0, THIN, INK);
        c.stroke(p - Vec2::Y * 10.0, p + Vec2::Y * 10.0, THIN, INK);
    }

    airspeed(c, f);
    altitude(c, f);
    heading(c, f);
    // The F-16's DED on the HUD takes the bank scale's place; its primary reticle.
    let lines = panel.map_or(&[][..], |p| &p.lines);
    for (i, line) in lines.iter().enumerate() {
        let (x, y) = (CX - stroke_width(&"0".repeat(24), SMALL) / 2.0, ded_top(f));
        small(c, x, y + i as f32 * DED_PITCH, line.trim_end(), Align::Left);
    }
    if let Some(mils) = panel.and_then(|p| p.reticle) {
        standby_reticle(c, f.scale, mils);
    }
    if st.scales() == 0 && lines.is_empty() {
        bank_scale(c, down, f);
    }
    if let Some(heli) = &f.heli {
        helicopter(c, f, heli);
    } else {
        if f.gear_down {
            aoa_bracket(c, fpm, f.aoa);
        }
        load_and_mach(c, f);
    }
    if let Some(v) = &f.vtol {
        nozzle(c, f, v);
        if hover {
            drift_vector(c, v.drift, fld);
        }
    }

    // Lower left: mode, stores, gun.
    let bomb = f.cues.bomb.filter(|_| st.mode == HudMode::Gnd);
    let drop = shown_drop(f);
    let mode = match st.mode {
        HudMode::Nav if f.ils.is_some() => "ILS",
        _ if drop.is_some() => "DROP",
        HudMode::Nav => "NAV",
        HudMode::Air => "AA",
        HudMode::Gnd => match bomb {
            Some(b) if b.ccrp => "CCRP",
            Some(_) => "CCIP",
            None => "AG",
        },
    };
    text(c, 270.0, 392.0, mode, Align::Left);
    if let Some(t) = f.throttle {
        text(c, 270.0, 366.0, &super::throttle_text(t), Align::Left);
    }
    // A turret gun with what it is slaved to. NAV shows no weapons.
    let gun = |rounds: u32| match f.gun_slave {
        Some(s) => format!("GUN {rounds} {s}"),
        None => format!("GUN {rounds}"),
    };
    if st.mode != HudMode::Nav {
        if f.gun_selected {
            text(c, 270.0, 418.0, &gun(f.gun_rounds.unwrap_or(0)), Align::Left);
        } else {
            if let Some((count, name)) = &f.weapon {
                text(c, 270.0, 418.0, &format!("{count} {name}"), Align::Left);
            }
            if let Some(rounds) = f.gun_rounds {
                text(c, 270.0, 444.0, &gun(rounds), Align::Left);
            }
        }
    }

    // Lower right: steerpoint number, distance and time to go; with a bomb the release data,
    // on an airdrop the drop's.
    if let Some(d) = drop {
        drop_readouts(c, d);
    } else if let Some(b) = bomb {
        bomb_readouts(c, &b);
    } else if let Some(s) = f.cues.sfw.filter(|_| st.mode == HudMode::Gnd) {
        sfw_readouts(c, &s);
    } else if let Some((n, km, secs)) = f.steerpoint {
        text(c, 1010.0, 392.0, &format!("STPT {n}"), Align::Right);
        text(c, 1010.0, 418.0, &format!("{km:.1} KM"), Align::Right);
        let s = secs.clamp(0.0, 359_999.0) as i32;
        let t = if s >= 3600 {
            format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        } else {
            format!("{:02}:{:02}", s / 60, s % 60)
        };
        text(c, 1010.0, 444.0, &t, Align::Right);
    }
    // The steerpoint in every mode, so the route is never lost.
    if let Some(d) = f.steerpoint_dir {
        steerpoint_cue(c, inv * d, f);
    }
    // Targeting pod line of sight: a small circle, in every mode.
    if let Some(d) = f.tgp_dir {
        pod_cue(c, inv * d, f);
    }

    match st.mode {
        HudMode::Nav => {}
        HudMode::Air => air_to_air(c, f),
        HudMode::Gnd => air_to_ground(c, f, fpm, down),
    }
    if let Some(d) = &f.cues.drop {
        airdrop(c, f, d, fpm, down);
    }
    if let Some(g) = f.cues.side_guns {
        side_guns(c, f, g);
    }
    gun_sight(c, f);
    rocket_sight(c, f);
    if let Some(k) = f.cues.kill {
        kill_mark(c, f, &k);
    }
    if let Some((loc, gs)) = f.ils {
        ils_bars(c, fpm, h, down, loc, gs);
    }

    // Messages and status words.
    let drop = message(c, f, 105.0);
    let accel = super::accel_label(f.accel);
    let status: Vec<&str> = [(accel.as_deref(), true), (Some("TRAINING"), f.training)]
        .iter()
        .filter(|s| s.1)
        .filter_map(|s| s.0)
        .collect();
    if !status.is_empty() {
        text(c, CX, 131.0 + drop, &status.join("  "), Align::Centre);
    }
    if let Some(r) = &f.cues.recon {
        text(c, CX, 157.0 + drop, &r.text("TGP"), Align::Centre);
    }
}

/// How far the upper left readouts move from their places on the F-117A's combiner: down with
/// `top_drop`, and then, beside the airspeed scale, to the right, clear of its ticks.
fn upper_left_shift(f: &HudFrame) -> Vec2 {
    let drop = top_drop(f);
    Vec2::new(if drop > 0.0 { 26.0 } else { 0.0 }, drop)
}

/// Upper left: load factor, Mach, maximum load factor.
pub(super) fn load_and_mach(c: &mut Canvas, f: &HudFrame) {
    let g = f.gees as f32 / 16.0;
    let Vec2 { x: right, y: drop } = upper_left_shift(f);
    let x = 300.0 + right;
    text(c, x, 100.0 + drop, &format!("{g:.1}"), Align::Left);
    let mach = if f.mach < 1.0 {
        format!(".{:02}", (f.mach * 100.0).round().min(99.0) as i32)
    } else {
        format!("{:.2}", f.mach)
    };
    text(c, x, 126.0 + drop, &mach, Align::Left);
    text(c, x, 152.0 + drop, &format!("{:.1}", f.state.max_gees as f32 / 16.0), Align::Left);
}

/// Below this airspeed a helicopter's HUD shows the hover drift vector, not the flight path.
pub(super) const HOVER_KNOTS: i32 = 40;
/// Drift vector: pixels per knot, from its circle below the boresight.
pub(super) const DRIFT_SCALE: f32 = 4.0;
pub(super) const DRIFT_CENTRE: Vec2 = Vec2::new(CX, CY + 110.0);

/// A helicopter's readouts: torque and rotor speed (upper left), the radar altitude (under the
/// altitude scale) and, slow, the drift over the ground from a circle below the boresight.
pub(super) fn helicopter(c: &mut Canvas, f: &HudFrame, h: &super::HeliHud) {
    text(c, 300.0, 100.0, &format!("TRQ {:.0}", h.torque), Align::Left);
    text(c, 300.0, 126.0, &format!("NR {:.0}", h.rotor), Align::Left);
    if h.rotor < 95.0 && f.blink {
        text(c, 300.0, 152.0, "LOW ROTOR", Align::Left);
    }
    if f.knots < HOVER_KNOTS {
        drift_vector(c, h.drift, field(f));
    }
}

/// The drift over the ground (knots, x right, y ahead) from a circle below the boresight.
pub(super) fn drift_vector(c: &mut Canvas, drift: Vec2, field: (Vec2, Vec2)) {
    c.ring(DRIFT_CENTRE, 6.0, PEN, INK);
    let end = (DRIFT_CENTRE + Vec2::new(drift.x, -drift.y) * DRIFT_SCALE).clamp(field.0, field.1);
    if end.distance(DRIFT_CENTRE) > 8.0 {
        c.stroke(DRIFT_CENTRE, end, PEN, INK);
        c.ring(end, 4.0, THIN, INK);
    }
}

/// Nozzle angle (degrees) past which a V/STOL type's HUD shows the hover symbology when slow.
pub(super) const HOVER_NOZZLE: f32 = 20.0;
/// The nozzle readout under the load factor and Mach: "NOZ 84" and beside it the nozzle as
/// seen from the left, its pivot and the exit pointing aft (left) at 0, down at 90.
pub(super) const NOZZLE_AT: Vec2 = Vec2::new(300.0, 178.0);
pub(super) const NOZZLE_GLYPH: Vec2 = Vec2::new(410.0, 172.0);

pub(super) fn nozzle(c: &mut Canvas, f: &HudFrame, v: &super::VtolHud) {
    let shift = upper_left_shift(f);
    let (at, glyph) = (NOZZLE_AT + shift, NOZZLE_GLYPH + shift);
    let deg = v.nozzle.round().clamp(0.0, 99.0);
    text(c, at.x, at.y, &format!("NOZ {deg:.0}"), Align::Left);
    let a = deg.to_radians();
    c.circle(glyph.x, glyph.y, 2.5, INK);
    c.stroke(glyph, glyph + Vec2::new(-a.cos(), a.sin()) * 20.0, PEN, INK);
    // The aft and the hover marks the exit moves between.
    c.stroke(glyph + Vec2::new(-24.0, 0.0), glyph + Vec2::new(-28.0, 0.0), THIN, INK);
    c.stroke(glyph + Vec2::new(0.0, 24.0), glyph + Vec2::new(0.0, 28.0), THIN, INK);
}

/// Drawn in the HUD's own frame, as on a real HUD: its wings stay parallel to the aircraft's
/// and bank with it against the rolling ladder.
pub(super) fn flight_path_marker(c: &mut Canvas, p: Vec2, caged: bool) {
    let (h, down) = (Vec2::X, Vec2::Y);
    let r = 9.0;
    c.ring(p, r, PEN, INK);
    c.stroke(p + h * r, p + h * (r + 17.0), PEN, INK);
    c.stroke(p - h * r, p - h * (r + 17.0), PEN, INK);
    c.stroke(p - down * r, p - down * (r + 9.0), PEN, INK);
    if caged {
        c.stroke(p + Vec2::new(-r, -r), p + Vec2::new(r, r), THIN, INK);
        c.stroke(p + Vec2::new(-r, r), p + Vec2::new(r, -r), THIN, INK);
    }
}

/// Pitch ladder centred on the flight path: a rung every 5 degrees, solid above the horizon
/// with tips pointing down to it, dashed below with tips up; the horizon line is longer.
pub(super) fn pitch_ladder(c: &mut Canvas, f: &HudFrame, fpm: Vec2, h: Vec2, down: Vec2) {
    let inv = f.orientation.inverse();
    let track = Vec3::new(f.path_dir.x, 0.0, f.path_dir.z)
        .try_normalize()
        .or_else(|| {
            let n = f.orientation * Vec3::NEG_Z;
            Vec3::new(n.x, 0.0, n.z).try_normalize()
        })
        .unwrap_or(Vec3::NEG_Z);
    let gamma = f.path_dir.y.clamp(-1.0, 1.0).asin().to_degrees();
    let fld = field(f);
    c.set_clip(fld.0.x as i32 - 20, fld.0.y as i32 - 10, fld.1.x as i32 + 20, fld.1.y as i32 + 10);
    for k in -18..=18 {
        let deg = k as f32 * 5.0;
        if (deg - gamma).abs() > 22.0 || deg.abs() > 89.0 {
            continue;
        }
        let rad = deg.to_radians();
        let dir = track * rad.cos() + Vec3::Y * rad.sin();
        let Some(p) = project(inv * dir, f.scale) else { continue };
        // Centre the rung laterally on the flight path marker (along the horizon direction).
        let p = p + h * (fpm - p).dot(h);
        if k == 0 {
            c.stroke(p - h * 330.0, p - h * 40.0, PEN, INK);
            c.stroke(p + h * 40.0, p + h * 330.0, PEN, INK);
            continue;
        }
        let (gap, len, tip) = (28.0, 72.0, 12.0);
        let tip_dir = if k > 0 { down } else { -down };
        for side in [-1.0f32, 1.0] {
            let a = p + h * side * gap;
            let b = p + h * side * (gap + len);
            if k > 0 {
                c.stroke(a, b, PEN, INK);
            } else {
                // Below the horizon the rungs bend away from it by half the angle (F-16).
                let bend = (deg.abs() * 0.5).to_radians().tan() * len;
                c.dashed(a, b + tip_dir * bend, 12.0, 8.0, PEN, INK);
            }
            let end =
                if k > 0 { b } else { b + tip_dir * (deg.abs() * 0.5).to_radians().tan() * len };
            c.stroke(a, a + tip_dir * tip, PEN, INK);
            let label = format!("{}", deg.abs() as i32);
            let lp = end + h * side * 26.0 + tip_dir * 2.0;
            small(c, lp.x, lp.y, &label, Align::Centre);
        }
    }
    c.reset_clip();
}

/// The DED's lines on the F-16's HUD: their pitch, the first one's row (the last clear of the
/// glass's lower edge).
const DED_PITCH: f32 = 17.0;
fn ded_top(f: &HudFrame) -> f32 {
    field(f).1.y - 5.5 * DED_PITCH
}

/// The F-16's HUD test pictures (its HUD panel's TEST switch): the field's frame with its
/// diagonals and circles, the characters, a grid.
fn test_picture(c: &mut Canvas, f: &HudFrame, picture: u8) {
    let (lo, hi) = field(f);
    let centre = Vec2::new(CX, CY);
    c.frame(lo, hi, PEN, INK);
    match picture {
        0 => {
            for corner in [lo, hi, Vec2::new(lo.x, hi.y), Vec2::new(hi.x, lo.y)] {
                c.stroke(centre, corner, THIN, INK);
            }
            for r in [50.0, 100.0, 150.0] {
                c.ring(centre, r, PEN, INK);
            }
        }
        1 => {
            for (i, line) in
                ["ABCDEFGHIJKLM", "NOPQRSTUVWXYZ", "0123456789", "+-./:()"].into_iter().enumerate()
            {
                text(c, CX, CY + (i as f32 - 1.5) * 40.0, line, Align::Centre);
            }
        }
        _ => {
            let n = 8;
            for k in 1..n {
                let p = lo + (hi - lo) * (k as f32 / n as f32);
                c.stroke(Vec2::new(p.x, lo.y), Vec2::new(p.x, hi.y), THIN, INK);
                c.stroke(Vec2::new(lo.x, p.y), Vec2::new(hi.x, p.y), THIN, INK);
            }
        }
    }
}

/// The calibrated airspeed (kt) at a Mach number and altitude (ft, standard atmosphere).
fn calibrated(mach: f32, alt: f32) -> f32 {
    let theta = super::speed_of_sound(alt).0;
    let tropo = theta.powf(5.2559);
    let delta = tropo * (-(alt - 36_089.0).max(0.0) / 20_806.0).exp();
    let impact = (1.0 + 0.2 * mach * mach).powf(3.5) - 1.0;
    661.47 * (5.0 * ((impact * delta + 1.0).powf(2.0 / 7.0) - 1.0)).sqrt()
}

/// The airdrop whose readouts are shown lower right: with pallets left and a zone to drop on.
fn shown_drop(f: &HudFrame) -> Option<&super::DropCue> {
    f.cues.drop.as_ref().filter(|d| d.zone_dir.is_some() && d.pallets > 0)
}

/// The bottom row of the airspeed and altitude scales, `half` under the boresight at most:
/// over the lower readouts beside them, whose top line is at row `readouts`.
fn scale_bottom(half: f32, readouts: f32) -> i32 {
    (CY + half).min(readouts - TEXT) as i32
}

/// Airspeed scale (left): 2 pixels per knot, ticks every 10 kt, labels every 50 kt, and the
/// boxed readout inside the scale. The F-16's is the speed its HUD panel's switch says, its
/// letter over it: calibrated (C), true (T), over the ground (G).
pub(super) fn airspeed(c: &mut Canvas, f: &HudFrame) {
    let (kt, letter) = match f.state.panel.as_ref().map(|p| (p.velocity, p.ground_knots)) {
        None => (f.knots, None),
        Some((0, _)) => (calibrated(f.mach, f.alt as f32).round() as i32, Some("C")),
        Some((1, _)) => (f.knots, Some("T")),
        Some((_, ground)) => (ground, Some("G")),
    };
    let kt = kt.max(0) as f32;
    let (x, half) = (300.0, 120.0);
    if f.state.scales() == 0 {
        let bottom = scale_bottom(half, if f.throttle.is_some() { 366.0 } else { 392.0 });
        c.set_clip(0, (CY - half) as i32, WIDTH as i32 - 1, bottom);
        let first = ((kt - 60.0) / 10.0).floor() as i32 * 10;
        for v in (first..first + 130).step_by(10) {
            if v < 0 {
                continue;
            }
            let y = CY - (v as f32 - kt) * 2.0;
            let long = v % 50 == 0;
            c.stroke(Vec2::new(x, y), Vec2::new(x - if long { 14.0 } else { 8.0 }, y), THIN, INK);
            if long {
                small(c, x - 20.0, y, &v.to_string(), Align::Right);
            }
        }
        c.reset_clip();
        c.polyline(
            &[
                Vec2::new(x + 4.0, CY),
                Vec2::new(x + 12.0, CY - 6.0),
                Vec2::new(x + 12.0, CY + 6.0),
                Vec2::new(x + 4.0, CY),
            ],
            THIN,
            INK,
        );
    }
    boxed(c, x + 22.0, CY, &format!("{}", kt.round() as i32), 3, Align::Left);
    if let Some(letter) = letter {
        small(c, x + 22.0, CY - 28.0, letter, Align::Left);
    }
}

/// The altitude readout: feet to the nearest 10, "12,340".
pub(crate) fn altitude_text(alt: f32) -> String {
    let a = (alt / 10.0).round() as i32 * 10;
    if a >= 1000 { format!("{},{:03}", a / 1000, a % 1000) } else { a.to_string() }
}

/// The standby reticle: a 50 mil ring with a centre dot and four ticks, `mils` under the
/// boresight (the ICP's RET DEPR wheel).
pub(super) fn standby_reticle(c: &mut Canvas, scale: f32, mils: u16) {
    let centre = Vec2::new(CX, CY + mils as f32 / 1000.0 * scale);
    let r = 0.05 * scale;
    c.ring(centre, r, THIN, INK);
    c.ring(centre, 1.5, PEN, INK);
    for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        c.polyline(&[centre + d * r, centre + d * (r + 0.015 * scale)], THIN, INK);
    }
}

/// The radar altimeter's reach (ft).
const RADAR_ALT_MAX: f32 = 50_000.0;

/// Altitude scale (right): 0.2 pixels per foot, ticks every 100 ft, labels every 500 ft
/// ("12,5" = 12,500), the boxed readout and the radar altitude below it when low, "TF" under
/// that while the autopilot follows the terrain.
pub(super) fn altitude(c: &mut Canvas, f: &HudFrame) {
    // (The F-16's: the radar altitude with its HUD panel's switch at RADAR, at AUTO low.)
    use crate::viper::hud_panel::AUTO_FT;
    let panel = f.state.panel.as_ref();
    let radar = panel.is_some_and(|p| match p.altitude {
        0 => f.radar_alt < RADAR_ALT_MAX,
        1 => false,
        _ => f.radar_alt < AUTO_FT,
    });
    let alt = if radar { f.radar_alt } else { f.alt.max(0) as f32 };
    let (x, half) = (980.0, 120.0);
    if f.state.scales() == 0 {
        let bottom = scale_bottom(half, if shown_drop(f).is_some() { 366.0 } else { 392.0 });
        c.set_clip(0, (CY - half) as i32, WIDTH as i32 - 1, bottom);
        let first = ((alt - 600.0) / 100.0).floor() as i32 * 100;
        for v in (first..first + 1300).step_by(100) {
            if v < 0 {
                continue;
            }
            let y = CY - (v as f32 - alt) * 0.2;
            let long = v % 500 == 0;
            c.stroke(Vec2::new(x, y), Vec2::new(x + if long { 14.0 } else { 8.0 }, y), THIN, INK);
            if long {
                small(c, x + 20.0, y, &format!("{},{}", v / 1000, v % 1000 / 100), Align::Left);
            }
        }
        c.reset_clip();
        c.polyline(
            &[
                Vec2::new(x - 4.0, CY),
                Vec2::new(x - 12.0, CY - 6.0),
                Vec2::new(x - 12.0, CY + 6.0),
                Vec2::new(x - 4.0, CY),
            ],
            THIN,
            INK,
        );
    }
    boxed(c, x - 22.0, CY, &altitude_text(alt), 6, Align::Right);
    if radar {
        small(c, x - 22.0, CY + 28.0, "R", Align::Right);
    } else if f.radar_alt < 5000.0 {
        text(
            c,
            x - 22.0,
            CY + 40.0,
            &format!("R {:05}", (f.radar_alt / 10.0).round() as i32 * 10),
            Align::Right,
        );
    }
    // The F-16's helmet being aligned: the reference cross on the boresight.
    if f.state.hmcs_cross {
        let o = Vec2::new(CX, CY);
        c.stroke(o - Vec2::X * 40.0, o + Vec2::X * 40.0, PEN, INK);
        c.stroke(o - Vec2::Y * 40.0, o + Vec2::Y * 40.0, PEN, INK);
    }
    // The F-16's INS ready to navigate while it aligns: ALIGN under the boresight, flashing
    // once fully aligned.
    if let Some(flash) = f.state.align
        && (!flash || f.blink)
    {
        // (Over the DED's lines, if they are on the HUD.)
        let y =
            if panel.is_some_and(|p| !p.lines.is_empty()) { ded_top(f) - 28.0 } else { CY + 150.0 };
        text(c, CX, y, "ALIGN", Align::Centre);
    }
    // The F-16's altitude advisory floor under it, flashing while it warns.
    if let Some(cara) = f.state.alow
        && (!f.state.alow_warn || f.blink)
    {
        small(c, x - 22.0, CY + 54.0, &format!("AL {cara}"), Align::Right);
    }
    // Terrain following under it.
    if f.terrain_following {
        text(c, x - 22.0, CY + 64.0, "TF", Align::Right);
    }
    // Climb rate (feet per minute) above the readout.
    let vvi = (f.climb as f32 * 60.0 / 10.0).round() as i32 * 10;
    if vvi.abs() >= 100 && panel.is_none_or(|p| p.scales == 0) {
        small(c, x - 22.0, CY - 36.0, &format!("{vvi:+}"), Align::Right);
    }
}

/// Heading tape along the top: 6 pixels per degree, labels every 10 degrees in tens.
pub(super) fn heading(c: &mut Canvas, f: &HudFrame) {
    let hdg = f.heading as f32 / 65536.0 * 360.0;
    let (y, half) = (HEADING_ROW + top_drop(f), 170.0);
    if f.state.scales() == 2 {
        boxed(c, CX, y - 10.0, &format!("{:03}", hdg.round() as i32 % 360), 3, Align::Centre);
        return;
    }
    c.set_clip((CX - half) as i32, 0, (CX + half) as i32, HEIGHT as i32 - 1);
    let first = ((hdg - 32.0) / 5.0).floor() as i32 * 5;
    for v in (first..first + 70).step_by(5) {
        let x = CX + (v as f32 - hdg) * 6.0;
        let long = v.rem_euclid(10) == 0;
        c.stroke(Vec2::new(x, y), Vec2::new(x, y - if long { 12.0 } else { 6.0 }), THIN, INK);
        if long {
            small(c, x, y - 24.0, &format!("{:02}", v.rem_euclid(360) / 10), Align::Centre);
        }
    }
    // Steerpoint bearing caret.
    if let Some(brg) = f.waypoint_bearing {
        let d = ((brg as f32 / 65536.0 * 360.0 - hdg + 540.0).rem_euclid(360.0)) - 180.0;
        let x = CX + d.clamp(-28.0, 28.0) * 6.0;
        c.polyline(
            &[Vec2::new(x - 6.0, y + 12.0), Vec2::new(x, y + 4.0), Vec2::new(x + 6.0, y + 12.0)],
            PEN,
            INK,
        );
    }
    c.reset_clip();
    c.stroke(Vec2::new(CX, y + 2.0), Vec2::new(CX, y + 14.0), PEN, INK);
}

/// Bank angle scale under the boresight: ticks at 10, 20, 30 and 45 degrees each way and a
/// pointer that stays towards the ground.
pub(super) fn bank_scale(c: &mut Canvas, down: Vec2, f: &HudFrame) {
    let centre = Vec2::new(CX, CY);
    let r = 165.0;
    for deg in [0.0f32, 10.0, 20.0, 30.0, 45.0] {
        for s in [-1.0f32, 1.0] {
            let a = (90.0 + s * deg).to_radians();
            let d = Vec2::new(a.cos(), a.sin());
            let len = if deg == 0.0 || deg == 30.0 { 12.0 } else { 7.0 };
            c.stroke(centre + d * r, centre + d * (r + len), THIN, INK);
        }
    }
    let (_, _, roll) = euler(f);
    if roll.abs() < 1.2 {
        let p = centre + down * (r - 4.0);
        let side = Vec2::new(-down.y, down.x);
        c.polyline(&[p, p - down * 10.0 + side * 6.0, p - down * 10.0 - side * 6.0, p], THIN, INK);
    }
}

/// Approach (on speed) angle of attack in degrees: the middle of the HUD's AOA bracket and
/// the approach indexer's green circle.
pub const APPROACH_AOA: f32 = 10.0;

/// Approach angle-of-attack bracket left of the flight path marker (gear down): centred on
/// the marker at the approach angle of attack, marker high in the bracket = fast.
pub(super) fn aoa_bracket(c: &mut Canvas, fpm: Vec2, aoa: f32) {
    let x = fpm.x - 48.0;
    let y = fpm.y - (aoa - APPROACH_AOA) * 8.0;
    let half = 18.0;
    c.polyline(
        &[
            Vec2::new(x + 6.0, y - half),
            Vec2::new(x, y - half),
            Vec2::new(x, y + half),
            Vec2::new(x + 6.0, y + half),
        ],
        PEN,
        INK,
    );
}

/// AA: target designator box with the missile diamond when locked, SHOOT cue in range,
/// allowable steering error circle, launch zone scale and the gun pipper.
pub(super) fn air_to_air(c: &mut Canvas, f: &HudFrame) {
    let fld = field(f);
    let cues = &f.cues;
    let target = cues.target_dir.and_then(|d| project(d, f.scale));
    if let Some(p) = target {
        let q = p.clamp(fld.0, fld.1);
        let s = 20.0;
        c.frame(q - Vec2::splat(s), q + Vec2::splat(s), PEN, INK);
        if q != p {
            c.stroke(q - Vec2::splat(s), q + Vec2::splat(s), THIN, INK);
            c.stroke(q + Vec2::new(-s, s), q + Vec2::new(s, -s), THIN, INK);
        }
        if cues.lock {
            diamond(c, q, 10.0);
        }
        if let Some(r) = f.target_range_km {
            small(c, q.x, q.y + s + 16.0, &format!("{r:.1}"), Align::Centre);
        }
        // The F-14's single target track: the closing speed under the range.
        if let Some(v) = f.tomcat.as_ref().and_then(|t| t.closure) {
            small(c, q.x, q.y + s + 32.0, &format!("VC {v:+.0}"), Align::Centre);
        }
    }
    // The F-14 in track while scan with nothing locked: the track the next Phoenix goes for, a
    // circle with its number over it and its range under it (crossed out at the field's edge).
    let track =
        f.tomcat.as_ref().and_then(|t| t.next).filter(|_| target.is_none()).and_then(
            |(d, km, n)| project(f.orientation.inverse() * d, f.scale).map(|p| (p, km, n)),
        );
    if let Some((p, km, n)) = track {
        let q = p.clamp(fld.0, fld.1);
        let r = 16.0;
        c.ring(q, r, PEN, INK);
        if q != p {
            cross_out(c, q, r);
        }
        small(c, q.x, q.y - r - 12.0, &format!("{n}"), Align::Centre);
        small(c, q.x, q.y + r + 14.0, &format!("{km:.1}"), Align::Centre);
    }
    let target = target.or(track.map(|t| t.0));
    if let Some(t) = &f.tomcat {
        tomcat(c, f, t);
    }
    if f.weapon_air_to_air {
        // Allowable steering error circle and the steering dot towards the target.
        let ase = 95.0;
        c.ring(Vec2::new(CX, CY), ase, THIN, INK);
        if let Some(p) = target {
            let d = p - Vec2::new(CX, CY);
            let dot = Vec2::new(CX, CY) + d.clamp_length_max(ase);
            c.ring(dot, 4.0, PEN * 1.5, INK);
        }
        let cue = match cues.launch_zone {
            Some(z) if z.shoot => f.blink.then_some("SHOOT"),
            Some(z) if z.too_close => Some("TOO CLOSE"),
            Some(_) => None,
            None => (cues.lock && cues.in_range && f.blink).then_some("SHOOT"),
        };
        if let Some(s) = cue {
            text(c, CX, CY - ase - 22.0, s, Align::Centre);
        }
        match &cues.launch_zone {
            Some(z) => dynamic_launch_zone(c, z),
            None => launch_zone(c, f),
        }
    }
}

/// The F-14's radar on the glass: its mode under the weapons at the lower left, an ACM mode's
/// scan against the nose (the boresight beam's circle, a vertical scan's strip as far as the
/// field shows it), and at the lower right the radar missiles in flight with the soonest one's
/// seconds to go (ACT: to its seeker coming on; TTI: to impact).
pub(super) fn tomcat(c: &mut Canvas, f: &HudFrame, t: &super::TomcatHud) {
    text(c, 270.0, 470.0, t.mode, Align::Left);
    acm_scan(c, f, t);
    let soonest = t.in_flight.iter().copied().min_by(|a, b| a.abs().total_cmp(&b.abs()));
    if let Some(s) = soonest {
        let word = if s < 0.0 { "ACT" } else { "TTI" };
        let line = format!("{} {word} {:.0}", t.in_flight.len(), s.abs().min(999.0));
        text(c, 1010.0, 470.0, &line, Align::Right);
    }
}

/// An ACM mode's scan against the nose.
pub(super) fn acm_scan(c: &mut Canvas, f: &HudFrame, t: &super::TomcatHud) {
    let fld = field(f);
    match t.acm {
        Some(super::AcmScan::Boresight(half)) => {
            c.ring(Vec2::new(CX, CY), half.tan() * f.scale, THIN, INK);
        }
        Some(super::AcmScan::Vertical(half, low, high)) => {
            let w = half.tan() * f.scale;
            let y = |el: f32| (CY - el.tan() * f.scale).clamp(fld.0.y, fld.1.y);
            let (top, bottom) = (y(high), y(low));
            for x in [CX - w, CX + w] {
                c.stroke(Vec2::new(x, top), Vec2::new(x, bottom), THIN, INK);
            }
            // The ends the field shows are closed.
            for (el, yy) in [(high, top), (low, bottom)] {
                if (CY - el.tan() * f.scale - yy).abs() < 0.5 {
                    c.stroke(Vec2::new(CX - w, yy), Vec2::new(CX + w, yy), THIN, INK);
                }
            }
        }
        Some(super::AcmScan::Wide) | None => {}
    }
}

/// ILS deviations at full scale (degrees): localizer and glideslope.
pub(super) const ILS_FULL_SCALE: (f32, f32) = (2.5, 0.7);
/// Bar offset at full scale, bar half length, and the ladder ticks on each bar: their distance
/// from its middle and half length (pixels; the F-16's bars are about 5.5 flight path marker
/// radii long either side, ticks at 60 %).
pub(super) const ILS_DEFLECTION: f32 = 60.0;
pub(super) const ILS_BAR: f32 = 50.0;
pub(super) const ILS_TICK: (f32, f32) = (30.0, 7.0);
/// How far the ILS bars and the AOA bracket reach below the flight path marker (pixels).
pub(super) const ILS_REACH: f32 = ILS_DEFLECTION + ILS_TICK.1 + 4.0;

/// ILS steering, as the F-16's: the localizer deviation bar (upright) and the glideslope
/// deviation bar (level), each with two short ladder ticks, referenced to the flight path
/// marker. Fly the marker to where they cross; each stops at full-scale deflection.
pub(super) fn ils_bars(c: &mut Canvas, fpm: Vec2, h: Vec2, down: Vec2, loc: f32, gs: f32) {
    // Right of the centreline: the course is left. Above the glide path: it is below.
    let x = -(loc / ILS_FULL_SCALE.0).clamp(-1.0, 1.0) * ILS_DEFLECTION;
    let y = (gs / ILS_FULL_SCALE.1).clamp(-1.0, 1.0) * ILS_DEFLECTION;
    for (mid, along, across) in [(fpm + h * x, down, h), (fpm + down * y, h, down)] {
        c.stroke(mid - along * ILS_BAR, mid + along * ILS_BAR, PEN, INK);
        for side in [-1.0, 1.0] {
            let t = mid + along * ILS_TICK.0 * side;
            c.stroke(t - across * ILS_TICK.1, t + across * ILS_TICK.1, PEN, INK);
        }
    }
}

/// Gun selected: the pipper (where the target has to be for the rounds fired now to hit it),
/// with a locked target's range as an arc unwinding from 12 o'clock (a full circle is
/// 12,000 ft), the range in km under it and SHOOT within the gun's range.
pub(super) fn gun_sight(c: &mut Canvas, f: &HudFrame) {
    let fld = field(f);
    let Some(g) = f.cues.gun else { return };
    let Some(p) = project(g.dir, f.scale) else { return };
    let q = p.clamp(fld.0, fld.1);
    let r = 28.0;
    c.ring(q, r, PEN, INK);
    c.ring(q, 1.5, PEN * 1.4, INK);
    if q != p {
        c.stroke(q - Vec2::splat(r * 0.7), q + Vec2::splat(r * 0.7), THIN, INK);
        c.stroke(q + Vec2::new(-r * 0.7, r * 0.7), q + Vec2::new(r * 0.7, -r * 0.7), THIN, INK);
    }
    let Some(m) = g.range_m else { return };
    let sweep = (m / 3657.6).clamp(0.0, 1.0) * std::f32::consts::TAU;
    let n = ((sweep / std::f32::consts::TAU) * 48.0).ceil().max(1.0) as usize;
    let arc: Vec<Vec2> = (0..=n)
        .map(|k| sweep * k as f32 / n as f32)
        .map(|a| q + Vec2::new(a.sin(), -a.cos()) * (r + 6.0))
        .collect();
    c.polyline(&arc, PEN * 1.3, INK);
    small(c, q.x, q.y + r + 22.0, &format!("{:.1}", m / 1000.0), Align::Centre);
    if g.in_range && f.blink {
        text(c, q.x, q.y - r - 22.0, "SHOOT", Align::Centre);
    }
}

/// Rockets selected: the CCIP rocket reticle (where a rocket fired now lands): a ring with four
/// ticks round a dot, the slant range in km under it, the time of flight over it; IN RNG
/// blinks within the rockets' effective range.
pub(super) fn rocket_sight(c: &mut Canvas, f: &HudFrame) {
    let fld = field(f);
    let Some(g) = f.cues.rocket else { return };
    let Some(p) = project(g.dir, f.scale) else { return };
    let q = p.clamp(fld.0, fld.1);
    let r = 22.0;
    rocket_reticle(c, q, r, q != p && f.blink);
    small(c, q.x, q.y + r + 22.0, &format!("{:.1}", g.range_m / 1000.0), Align::Centre);
    small(c, q.x, q.y - r - 14.0, &format!("{:.1}s", g.tof), Align::Centre);
    if g.in_range && f.blink {
        small(c, q.x + r + 12.0, q.y + 5.0, "IN RNG", Align::Left);
    }
}

/// The rocket reticle at `q` (radius `r`): a ring, its four ticks pointing out and the centre
/// dot; `crossed` when it waits at the field's edge.
pub(crate) fn rocket_reticle(c: &mut Canvas, q: Vec2, r: f32, crossed: bool) {
    c.ring(q, r, PEN, INK);
    c.ring(q, 1.5, PEN * 1.4, INK);
    for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        c.stroke(q + d * r, q + d * (r + 9.0), PEN, INK);
    }
    if crossed {
        c.stroke(q - Vec2::splat(r * 0.7), q + Vec2::splat(r * 0.7), THIN, INK);
        c.stroke(q + Vec2::new(-r * 0.7, r * 0.7), q + Vec2::new(r * 0.7, -r * 0.7), THIN, INK);
    }
}

/// Launch zone right of the boresight without a locked target's zone: the weapon's nominal
/// maximum and minimum range and the target range caret.
pub(super) fn launch_zone(c: &mut Canvas, f: &HudFrame) {
    let Some(rmax) = f.weapon_range_km.filter(|r| *r > 0.0) else { return };
    let (x, top, bottom) = (880.0, CY - 100.0, CY + 100.0);
    let full = rmax * 1.25;
    let y = |r: f32| bottom - (r / full).clamp(0.0, 1.0) * (bottom - top);
    c.stroke(Vec2::new(x, top), Vec2::new(x, bottom), THIN, INK);
    c.stroke(Vec2::new(x, y(rmax)), Vec2::new(x + 12.0, y(rmax)), PEN, INK);
    c.stroke(Vec2::new(x, y(rmax * 0.12)), Vec2::new(x + 12.0, y(rmax * 0.12)), PEN, INK);
    small(c, x + 16.0, top - 14.0, &format!("{:.0}", full), Align::Centre);
    if let Some(r) = f.target_range_km {
        let yy = y(r);
        c.polyline(
            &[
                Vec2::new(x - 2.0, yy),
                Vec2::new(x - 12.0, yy - 6.0),
                Vec2::new(x - 12.0, yy + 6.0),
                Vec2::new(x - 2.0, yy),
            ],
            PEN,
            INK,
        );
    }
}

/// Dynamic launch zone right of the boresight, clear of the altitude readout (F-16 style): a
/// line from the shortest range up to the longest with ticks at both ends, the no-escape part
/// a box on it (AA), and the target range caret left of it. The line fills the scale unless
/// the target is out of range: then it shrinks to leave the caret above it.
pub(super) fn dynamic_launch_zone(c: &mut Canvas, z: &super::LaunchZoneCue) {
    let Some((lo, hi)) = z.zone_km else { return };
    let (x, top, bottom) = (820.0, CY - 100.0, CY + 100.0);
    let full = hi.max(z.range_km * 1.1).max(0.1);
    let y = |r: f32| bottom - (r / full).clamp(0.0, 1.0) * (bottom - top);
    let (a, b) = (y(hi), y(lo));
    c.polyline(
        &[Vec2::new(x + 10.0, a), Vec2::new(x, a), Vec2::new(x, b), Vec2::new(x + 10.0, b)],
        PEN,
        INK,
    );
    if let Some(ne) = z.no_escape_km {
        c.frame(Vec2::new(x, y(ne)), Vec2::new(x + 10.0, b), PEN, INK);
    }
    let yy = y(z.range_km);
    c.polyline(
        &[
            Vec2::new(x - 2.0, yy),
            Vec2::new(x - 12.0, yy - 6.0),
            Vec2::new(x - 12.0, yy + 6.0),
            Vec2::new(x - 2.0, yy),
        ],
        PEN,
        INK,
    );
}

/// "m:ss" of seconds (0 and up).
pub(super) fn min_sec(secs: f32) -> String {
    let s = secs.max(0.0).round() as i32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Bomb readouts in the lower right: the slant range (nautical miles, F) to the impact point
/// (CCIP) or the target (CCRP), the time to release (CCRP, REL) and the bomb's time of fall
/// (TOF).
pub(super) fn bomb_readouts(c: &mut Canvas, b: &super::BombCue) {
    let range = b.range_m.map_or("F---.-".to_string(), |m| format!("F{:05.1}", m / 1852.0));
    text(c, 1010.0, 392.0, &range, Align::Right);
    if b.ccrp {
        let rel = b.release_secs.map_or("--:--".to_string(), min_sec);
        text(c, 1010.0, 418.0, &format!("REL {rel}"), Align::Right);
    }
    text(
        c,
        1010.0,
        if b.ccrp { 444.0 } else { 418.0 },
        &format!("TOF {:.1}", b.fall_secs),
        Align::Right,
    );
}

/// The CBU-105's release data: its burst altitude, and below it ALT LOW, else whether one
/// released now reaches the marked point.
pub(super) fn sfw_readouts(c: &mut Canvas, s: &stealth_sim::sfw::SfwSolution) {
    text(c, 1010.0, 392.0, &format!("BA {}", s.burst_ft), Align::Right);
    let state = match s.in_range {
        _ if s.low => "ALT LOW",
        None => "NO TGT",
        Some(true) => "IN RNG",
        Some(false) => "OUT RNG",
    };
    text(c, 1010.0, 418.0, state, Align::Right);
}

/// The airdrop's readouts in the lower right: the drop zone's range, the time to the release
/// point, the pallets' time of fall, the pallets left.
pub(super) fn drop_readouts(c: &mut Canvas, d: &super::DropCue) {
    text(c, 1010.0, 366.0, &format!("PLT {}", d.pallets), Align::Right);
    text(c, 1010.0, 392.0, &format!("DZ {:.1}", d.zone_km.unwrap_or(0.0)), Align::Right);
    let rel = match d.release_secs {
        Some(s) if s < 0.0 => "REL PAST".to_string(),
        Some(s) => format!("REL {}", min_sec(s)),
        None => "REL --:--".to_string(),
    };
    text(c, 1010.0, 418.0, &rel, Align::Right);
    text(c, 1010.0, 444.0, &format!("TOF {:.0}", d.fall_secs), Align::Right);
}

/// Seconds before the release point the jump light's warnings come up (the ramp still up).
pub(super) const DROP_WARN_SECS: f32 = 30.0;

/// The airdrop (the C-5, in every HUD mode): the drop zone's diamond with its range, the
/// azimuth steering line through it with the release cue sliding down to the flight path marker
/// (the computed air release point: the pallets go when it reaches the marker), the impact point
/// of a pallet released now (a ring with a cross), and over the marker the jump light: GREEN
/// LIGHT with the ramp down and the pallets landing in the zone (DROP flashing at the release
/// point), else what holds it back (the ramp up or moving). Without a drop zone only the ramp
/// while it is not up.
/// The AC-130's guns, low on the left of the field: the gun and its rounds, then whether it
/// bears on where the pod looks (its slant range in nautical miles when it does; GIMBAL when the
/// orbit doesn't bring it to bear, NO TGP without the pod).
pub(super) fn side_guns(c: &mut Canvas, f: &HudFrame, g: super::SideGunCue) {
    let fld = field(f);
    let (x, y) = (fld.0.x + 20.0, fld.1.y - 70.0);
    let gun = stealth_sim::gunship::gun_name(g.gun as usize);
    small(c, x, y, &format!("{gun} {}", g.rounds[g.gun as usize]), Align::Left);
    let status = if g.in_gimbal {
        format!("IN RNG {:.1}", g.range / 1852.0)
    } else if f.tgp_dir.is_some() {
        "GIMBAL".to_string()
    } else {
        "NO TGP".to_string()
    };
    small(c, x, y + 24.0, &status, Align::Left);
}

pub(super) fn airdrop(c: &mut Canvas, f: &HudFrame, d: &super::DropCue, fpm: Vec2, down: Vec2) {
    let fld = field(f);
    let light = Vec2::new(CX, fpm.y.min(fld.1.y) - 64.0).max(Vec2::new(CX, fld.0.y + 20.0));
    let Some(zone) = d.zone_dir.filter(|_| d.pallets > 0) else {
        if d.ramp > 0.0 {
            let s = if d.ramp >= 1.0 { "RAMP DOWN" } else { "RAMP MOVING" };
            small(c, light.x, light.y, s, Align::Centre);
        }
        return;
    };
    if let Some(p) = project(zone, f.scale) {
        let q = p.clamp(fld.0, fld.1);
        let r = 14.0;
        c.polyline(
            &[
                q + Vec2::new(0.0, -r),
                q + Vec2::new(r, 0.0),
                q + Vec2::new(0.0, r),
                q + Vec2::new(-r, 0.0),
                q + Vec2::new(0.0, -r),
            ],
            PEN,
            INK,
        );
        small(c, q.x + r + 6.0, q.y - 6.0, "DZ", Align::Left);
        if let Some(km) = d.zone_km {
            small(c, q.x, q.y + r + 16.0, &format!("{km:.1}"), Align::Centre);
        }
        // The azimuth steering line through the drop zone, the release cue sliding down it.
        if let Some((a, e)) = field_line(fld, q, down) {
            c.stroke(a, e, THIN, INK);
        }
        if let Some(secs) = d.release_secs {
            let base = q + down * (fpm - q).dot(down);
            let mut cue = base - down * secs.max(0.0) * SOLUTION_PX_PER_S;
            if let Some((a, e)) = field_line(fld, q, down) {
                let top = if a.y < e.y { a } else { e };
                if (cue - top).dot(down) < 0.0 {
                    cue = top + down * 6.0;
                }
            }
            let h = down.perp();
            c.stroke(cue - h * 24.0, cue + h * 24.0, PEN * 1.3, INK);
        }
    }
    // Where a pallet released now comes down.
    if let Some(p) = d.impact_dir.and_then(|dir| project(dir, f.scale)).filter(|&p| inside(fld, p))
    {
        c.ring(p, 8.0, PEN, INK);
        c.stroke(p - Vec2::X * 4.0, p + Vec2::X * 4.0, THIN, INK);
        c.stroke(p - Vec2::Y * 4.0, p + Vec2::Y * 4.0, THIN, INK);
    }
    // The jump light.
    let soon = d.release_secs.is_some_and(|s| s < DROP_WARN_SECS);
    let msg = if d.green() {
        let at = d.release_secs.is_some_and(|s| s.abs() < 1.5);
        if at && f.blink {
            Some("DROP")
        } else if at {
            None
        } else {
            Some("GREEN LIGHT")
        }
    } else if d.ramp > 0.0 && d.ramp < 1.0 {
        Some("RAMP MOVING")
    } else if d.ramp <= 0.0 && soon {
        if f.blink { Some("RAMP UP") } else { None }
    } else {
        None
    };
    if let Some(m) = msg {
        text(c, light.x, light.y, m, Align::Centre);
    }
}

/// Pixels per second to the release the CCRP solution cue sits above the flight path marker.
pub(super) const SOLUTION_PX_PER_S: f32 = 10.0;

/// The part of the line through `p` along `d` inside the field.
pub(super) fn field_line(field: (Vec2, Vec2), p: Vec2, d: Vec2) -> Option<(Vec2, Vec2)> {
    let (mut t0, mut t1) = (-1e4f32, 1e4f32);
    for a in 0..2 {
        let (lo, hi, o, v) = (field.0[a], field.1[a], p[a], d[a]);
        if v.abs() < 1e-6 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let (a0, a1) = ((lo - o) / v, (hi - o) / v);
            t0 = t0.max(a0.min(a1));
            t1 = t1.min(a0.max(a1));
        }
    }
    (t0 < t1).then(|| (p + d * t0, p + d * t1))
}

/// AG, F-16 style: the Sidearm's seeker circle; the target designator box; with a free-fall or
/// retarded bomb in CCIP the pipper on the bomb fall line from the flight path marker (a delay
/// cue across the line while the impact point is below the field), in CCRP the azimuth steering
/// line through the target with the solution cue sliding down it to the flight path marker (the
/// bomb goes when the cue reaches the marker with the button held); for the guided release
/// (flight-path guide) the steering line with the release cue.
pub(super) fn air_to_ground(c: &mut Canvas, f: &HudFrame, fpm: Vec2, down: Vec2) {
    let fld = field(f);
    let cues = &f.cues;
    // The Sidearm's seeker circle, where it looks (the boresight, or the helmet sight).
    if let Some(p) =
        cues.sidearm_seeker.and_then(|d| project(d, f.scale)).filter(|&p| inside(fld, p))
    {
        c.ring(p, f.scale * (stealth_sim::HELMET_SEEKER as f32).tan(), PEN, INK);
    }
    if let Some(p) = cues.target_dir.and_then(|d| project(d, f.scale)) {
        let q = p.clamp(fld.0, fld.1);
        let s = 16.0;
        c.frame(q - Vec2::splat(s), q + Vec2::splat(s), PEN, INK);
        c.ring(q, 1.5, PEN, INK);
        // A zone against the slewed pod point has its cue by the zone scale instead.
        match cues.launch_zone.filter(|z| z.at_lock) {
            Some(z) if z.shoot => {
                if f.blink {
                    small(c, q.x, q.y - s - 14.0, "SHOOT", Align::Centre);
                }
            }
            Some(z) if z.too_close => small(c, q.x, q.y - s - 14.0, "TOO CLOSE", Align::Centre),
            Some(_) => {}
            None if cues.lock && cues.in_range => {
                small(c, q.x, q.y - s - 14.0, "IN RNG", Align::Centre)
            }
            None => {}
        }
        if let Some(r) = f.target_range_km {
            small(c, q.x, q.y + s + 16.0, &format!("{r:.1}"), Align::Centre);
        }
    }
    if let Some(z) = &cues.launch_zone {
        dynamic_launch_zone(c, z);
        let cue =
            if z.shoot { f.blink.then_some("SHOOT") } else { z.too_close.then_some("TOO CLOSE") };
        if let Some(s) = cue.filter(|_| !z.at_lock || cues.target_dir.is_none()) {
            small(c, 820.0, CY + 124.0, s, Align::Centre);
        }
    }
    let bomb = cues.bomb;
    if let Some(dir) = cues.ccip_dir.filter(|_| bomb.is_none_or(|b| !b.ccrp)) {
        // The bomb fall line from the flight path marker to the pipper, a circle with a dot on
        // the impact point; while that is below the field the pipper stays on the line at the
        // field's edge and the time delay cue crosses the line there.
        let r = 10.0;
        let p = project(dir, f.scale).unwrap_or(Vec2::new(CX, fld.1.y));
        let along = (p - fpm).normalize_or(Vec2::Y);
        let q = if inside(fld, p) {
            p
        } else {
            field_line(fld, fpm, along).map_or(p.clamp(fld.0, fld.1), |(_, e)| e - along * r)
        };
        if (q - fpm).dot(along) > r + 9.0 {
            c.stroke(fpm + along * 9.0, q - along * r, PEN, INK);
        }
        if q != p {
            let across = along.perp();
            let tdc = q - along * (r + 24.0);
            c.stroke(tdc - across * 16.0, tdc + across * 16.0, PEN, INK);
        }
        c.ring(q, r, PEN, INK);
        c.ring(q, 1.5, PEN * 1.4, INK);
    }
    if let Some(b) = bomb.filter(|b| b.ccrp)
        && let Some(p) = cues.target_dir.and_then(|d| project(d, f.scale))
    {
        let q = p.clamp(fld.0, fld.1);
        if let Some((a, e)) = field_line(fld, q, down) {
            c.stroke(a, e, PEN, INK);
        }
        if let Some(secs) = b.release_secs {
            // On the steering line, level with the flight path marker at release.
            let base = q + down * (fpm - q).dot(down);
            // It waits at the top of the line until the release comes within reach.
            let mut cue = base - down * secs.max(0.0) * SOLUTION_PX_PER_S;
            if let Some((a, e)) = field_line(fld, q, down) {
                let top = if a.y < e.y { a } else { e };
                if (cue - top).dot(down) < 0.0 {
                    cue = top + down * 6.0;
                }
            }
            let h = down.perp();
            c.stroke(cue - h * 24.0, cue + h * 24.0, PEN * 1.3, INK);
        }
    }
    if let Some(p) = cues.diamond_dir.and_then(|d| project(d, f.scale)) {
        // Azimuth steering line through the release point, release cue sliding down to the
        // flight path marker.
        let x = p.x.clamp(fld.0.x, fld.1.x);
        c.stroke(Vec2::new(x, fld.0.y + 40.0), Vec2::new(x, fld.1.y - 40.0), THIN, INK);
        if let Some((bar, flash)) = cues.ranging_bar
            && (!flash || f.blink)
        {
            let y = (fpm.y - bar as f32 * 4.0).max(fld.0.y);
            c.stroke(Vec2::new(fpm.x - 22.0, y), Vec2::new(fpm.x + 22.0, y), PEN * 1.3, INK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::HudState;

    #[test]
    fn a_long_message_is_broken_into_lines_the_field_holds() {
        let long = "掩护我".repeat(30);
        let lines = message_lines(&long, TEXT);
        assert!(lines.len() > 1, "{lines:?}");
        assert!(lines.iter().all(|l| stroke_width(l, TEXT) <= MESSAGE_WIDTH), "{lines:?}");
        assert_eq!(lines.concat(), long);
        assert_eq!(message_lines("CARGO HOOKED", TEXT), ["CARGO HOOKED"]);
    }

    fn frame(mode: HudMode) -> HudFrame {
        HudFrame {
            scale: SCALE,
            state: HudState { mode, ..Default::default() },
            knots: 420,
            alt: 12_480,
            gees: 16,
            orientation: Quat::IDENTITY,
            path_dir: Vec3::new(0.0, -0.03, -1.0).normalize(),
            mach: 0.66,
            aoa: 3.0,
            radar_alt: 2000.0,
            steerpoint: Some((2, 12.4, 200.0)),
            steerpoint_dir: Some(Vec3::new(0.2, -0.3, -1.0)),
            waypoint_bearing: Some(0x400),
            weapon: Some((2, "MAVERICK".into())),
            gun_rounds: Some(650),
            weapon_range_km: Some(8.0),
            target_range_km: Some(5.0),
            ..Default::default()
        }
    }

    /// The F-14 in AA: the next Phoenix's track is circled where it is, an ACM scan and the
    /// missiles' time to go are drawn, and none of it shows in NAV.
    #[test]
    fn tomcat_cues_show_in_air_to_air() {
        use crate::hud::{AcmScan, TomcatHud};
        let ink = |f: &HudFrame| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            c.px
        };
        let at = |px: &[u8], p: Vec2, r: i32| {
            (-r..=r).any(|dy| {
                (-r..=r).any(|dx| {
                    px[(p.y as i32 + dy) as usize * WIDTH + (p.x as i32 + dx) as usize] != 0
                })
            })
        };
        let plain = ink(&frame(HudMode::Air));
        let dir = Vec3::new(0.1, 0.05, -1.0);
        let cue = TomcatHud {
            mode: "TWS AUTO",
            next: Some((dir, 74.0, 3)),
            in_flight: vec![-12.0, 40.0],
            ..Default::default()
        };
        let mut f = frame(HudMode::Air);
        f.tomcat = Some(cue.clone());
        let tws = ink(&f);
        assert_ne!(tws, plain);
        // The track's circle: ink on its rim, where the plain HUD has none.
        let p = project(dir, SCALE).unwrap() + Vec2::X * 16.0;
        assert!(at(&tws, p, 2) && !at(&plain, p, 2));
        // The boresight beam's circle and a vertical scan's strip.
        f.tomcat = Some(TomcatHud { acm: Some(AcmScan::Boresight(0.04)), ..cue.clone() });
        let rim = Vec2::new(CX + 0.04f32.tan() * SCALE, CY);
        assert!(at(&ink(&f), rim, 3));
        f.tomcat = Some(TomcatHud { acm: Some(AcmScan::Vertical(0.06, 0.05, 0.9)), ..cue.clone() });
        let strip = Vec2::new(CX + 0.06f32.tan() * SCALE, CY - 120.0);
        assert!(at(&ink(&f), strip, 2) && !at(&tws, strip, 2));
        // Nothing of it in NAV.
        let mut nav = frame(HudMode::Nav);
        let before = ink(&nav);
        nav.tomcat = Some(cue);
        assert_eq!(ink(&nav), before);
    }

    /// Sidearms selected in AG: the seeker's circle where it looks, its size the seeker's view.
    #[test]
    fn marks_the_kill_and_flashes_its_box() {
        let ink = |f: &HudFrame, p: Vec2, r: f32| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            (0..HEIGHT)
                .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
                .filter(|&(x, y)| (x as f32 - p.x).abs() < r && (y as f32 - p.y).abs() < r)
                .filter(|&(x, y)| c.px[y * WIDTH + x] != 0)
                .count()
        };
        for mode in [HudMode::Nav, HudMode::Air, HudMode::Gnd] {
            let mut f = frame(mode);
            let d = Vec3::new(-0.12, 0.08, -1.0);
            let p = project(d, f.scale).unwrap();
            let without = ink(&f, p, 26.0);
            let kill = super::super::KillCue { dir: d, air: true, age: 0.0 };
            f.cues.kill = Some(kill);
            let flashing = ink(&f, p, 26.0);
            f.cues.kill = Some(super::super::KillCue { age: 1.5, ..kill });
            let steady = ink(&f, p, 26.0);
            assert!(steady > without + 40, "{mode:?} {without} {steady}");
            assert!(flashing > steady + 80, "{mode:?} {steady} {flashing}");
        }
    }

    #[test]
    fn draws_the_sidearm_seeker_circle() {
        let ink = |f: &HudFrame, x0: f32, x1: f32| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            (0..HEIGHT)
                .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
                .filter(|&(x, y)| (x0..x1).contains(&(x as f32)) && c.px[y * WIDTH + x] != 0)
                .count()
        };
        let mut f = frame(HudMode::Gnd);
        let d = Vec3::new(0.15, 0.05, -1.0);
        let p = project(d, f.scale).unwrap();
        let r = f.scale * (stealth_sim::HELMET_SEEKER as f32).tan();
        let around = |f: &HudFrame| ink(f, p.x - r - 4.0, p.x + r + 4.0);
        let without = around(&f);
        f.cues.sidearm_seeker = Some(d);
        assert!(around(&f) > without + (3.0 * r) as usize, "{without} {}", around(&f));
    }

    #[test]
    fn draws_every_mode() {
        for mode in [HudMode::Nav, HudMode::Air, HudMode::Gnd] {
            for declutter in 0..3 {
                let mut f = frame(mode);
                f.state.declutter = declutter;
                f.cues.target_dir = Some(Vec3::new(0.05, 0.02, -1.0));
                f.cues.ccip_dir = Some(Vec3::new(0.0, -0.4, -1.0));
                f.cues.diamond_dir = Some(Vec3::new(0.01, -0.1, -1.0));
                f.cues.ranging_bar = Some((10, false));
                f.weapon_air_to_air = mode == HudMode::Air;
                let mut c = Canvas::new(WIDTH, HEIGHT);
                draw(&mut c, &f);
                let ink = c.px.iter().filter(|&&p| p != 0).count();
                assert!(ink > 2000, "{mode:?} {declutter}");
                // The gun pipper with its range arc adds ink in every mode.
                f.gun_selected = true;
                let mut c = Canvas::new(WIDTH, HEIGHT);
                draw(&mut c, &f);
                let ink = c.px.iter().filter(|&&p| p != 0).count();
                f.cues.gun = Some(crate::hud::GunCue {
                    dir: Vec3::new(0.0, -0.01, -1.0),
                    screen: None,
                    range_m: Some(900.0),
                    in_range: true,
                });
                let mut c = Canvas::new(WIDTH, HEIGHT);
                draw(&mut c, &f);
                assert!(c.px.iter().filter(|&&p| p != 0).count() > ink, "{mode:?} {declutter} gun");
            }
        }
    }

    /// The Harrier's nozzle readout, its glyph turning with the angle; slow with the nozzles
    /// down the hover drift vector instead of the flight path marker.
    #[test]
    fn draws_the_nozzles() {
        let ink = |f: &HudFrame, area: (Vec2, Vec2)| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            let mut n = 0;
            for y in area.0.y as usize..area.1.y as usize {
                for x in area.0.x as usize..area.1.x as usize {
                    n += (c.px[y * WIDTH + x] != 0) as usize;
                }
            }
            n
        };
        let readout = (NOZZLE_AT - Vec2::new(5.0, 16.0), NOZZLE_GLYPH + Vec2::new(30.0, 32.0));
        let glyph_down = (NOZZLE_GLYPH + Vec2::new(-3.0, 8.0), NOZZLE_GLYPH + Vec2::new(3.0, 21.0));
        let mut f = frame(HudMode::Nav);
        let (jet, jet_down) = (ink(&f, readout), ink(&f, glyph_down));
        f.vtol = Some(crate::hud::VtolHud { nozzle: 0.0, drift: Vec2::ZERO });
        assert!(ink(&f, readout) > jet + 100, "the readout");
        assert_eq!(ink(&f, glyph_down), jet_down, "aft");
        f.vtol = Some(crate::hud::VtolHud { nozzle: 84.0, drift: Vec2::new(0.0, 6.0) });
        assert!(ink(&f, glyph_down) > jet_down + 10, "down");
        let drift = (DRIFT_CENTRE - Vec2::splat(8.0), DRIFT_CENTRE + Vec2::splat(8.0));
        assert_eq!(ink(&f, drift), 0, "fast: no drift vector");
        f.knots = 5;
        assert!(ink(&f, drift) > 0, "hovering: the drift vector");
    }

    /// Under a low glass top (the Harrier's) the upper left readouts drop together: neither they
    /// nor the mode under the airspeed scale overlap each other or the scale.
    #[test]
    fn left_readouts_stay_apart() {
        let mut f = frame(HudMode::Nav);
        f.knots = 153;
        let vtol = crate::hud::VtolHud { nozzle: 0.0, drift: Vec2::ZERO };
        for (field_top, throttle) in [(Some(51.0), None), (Some(51.0), Some(80))] {
            f.field_top = field_top;
            f.throttle = throttle;
            let layer = |draw: &dyn Fn(&mut Canvas)| {
                let mut c = Canvas::new(WIDTH, HEIGHT);
                draw(&mut c);
                c.px
            };
            let layers = [
                layer(&|c| airspeed(c, &f)),
                layer(&|c| load_and_mach(c, &f)),
                layer(&|c| nozzle(c, &f, &vtol)),
                layer(&|c| text(c, 270.0, 392.0, "NAV", Align::Left)),
                layer(&|c| {
                    if let Some(t) = f.throttle {
                        text(c, 270.0, 366.0, &crate::hud::throttle_text(t), Align::Left);
                    }
                }),
            ];
            for i in 0..WIDTH * HEIGHT {
                let n = layers.iter().filter(|l| l[i] != 0).count();
                assert!(n < 2, "overlap at {},{} ({field_top:?})", i % WIDTH, i / WIDTH);
            }
        }
    }

    #[test]
    fn draws_the_bombsights() {
        let ink = |f: &HudFrame| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            c.px.iter().filter(|&&p| p != 0).count()
        };
        let mut f = frame(HudMode::Gnd);
        f.cues.target_dir = Some(Vec3::new(0.05, -0.2, -1.0));
        let plain = ink(&f);
        // CCIP: the pipper on its fall line.
        f.cues.ccip_dir = Some(Vec3::new(0.0, -0.3, -1.0));
        f.cues.bomb = Some(crate::hud::BombCue {
            ccrp: false,
            fall_secs: 5.5,
            range_m: Some(1200.0),
            release_secs: None,
        });
        let ccip = ink(&f);
        assert!(ccip > plain);
        // CCRP: no pipper, the steering line and the solution cue instead.
        f.cues.bomb = Some(crate::hud::BombCue {
            ccrp: true,
            fall_secs: 5.5,
            range_m: Some(4000.0),
            release_secs: None,
        });
        let asl = ink(&f);
        f.cues.bomb = Some(crate::hud::BombCue {
            ccrp: true,
            fall_secs: 5.5,
            range_m: Some(4000.0),
            release_secs: Some(8.0),
        });
        assert!(ink(&f) > asl, "solution cue");
    }

    #[test]
    fn draws_the_air_to_ground_launch_zone() {
        let ink = |f: &HudFrame| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            c.px.iter().filter(|&&p| p != 0).count()
        };
        let mut f = frame(HudMode::Gnd);
        f.blink = true;
        f.cues.target_dir = Some(Vec3::new(0.05, -0.2, -1.0));
        let plain = ink(&f);
        let mut z = crate::hud::LaunchZoneCue {
            range_km: 20.0,
            zone_km: None,
            no_escape_km: None,
            shoot: false,
            too_close: false,
            at_lock: true,
        };
        // No zone: nothing to draw.
        f.cues.launch_zone = Some(z);
        assert_eq!(ink(&f), plain);
        z.zone_km = Some((3.0, 25.0));
        f.cues.launch_zone = Some(z);
        let zone = ink(&f);
        assert!(zone > plain);
        z.shoot = true;
        f.cues.launch_zone = Some(z);
        assert!(ink(&f) > zone, "SHOOT");
        // Against a pod point slewed off the lock: SHOOT by the zone scale, not over the box.
        let lower_right = |f: &HudFrame| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            let rows = (CY + 110.0) as usize..(CY + 140.0) as usize;
            rows.flat_map(|y| (760..880).map(move |x| (x, y)))
                .filter(|&(x, y)| c.px[y * WIDTH + x] != 0)
                .count()
        };
        let at_box = lower_right(&f);
        z.at_lock = false;
        f.cues.launch_zone = Some(z);
        assert!(lower_right(&f) > at_box, "SHOOT by the scale");
        assert_eq!(ink(&f) - lower_right(&f), zone - at_box, "no SHOOT over the box");
        z.at_lock = true;
        z.shoot = false;
        z.too_close = true;
        z.range_km = 1.0;
        f.cues.launch_zone = Some(z);
        assert!(ink(&f) > zone, "TOO CLOSE");
    }

    #[test]
    fn draws_the_air_to_air_launch_zone() {
        let ink = |f: &HudFrame| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            c.px.iter().filter(|&&p| p != 0).count()
        };
        let mut f = frame(HudMode::Air);
        f.blink = true;
        f.weapon_air_to_air = true;
        f.cues.target_dir = Some(Vec3::new(0.05, 0.02, -1.0));
        let mut z = crate::hud::LaunchZoneCue {
            range_km: 30.0,
            zone_km: Some((2.0, 25.0)),
            no_escape_km: None,
            shoot: false,
            too_close: false,
            at_lock: true,
        };
        f.cues.launch_zone = Some(z);
        let zone = ink(&f);
        z.no_escape_km = Some(12.0);
        f.cues.launch_zone = Some(z);
        let no_escape = ink(&f);
        assert!(no_escape > zone, "no-escape box");
        z.shoot = true;
        z.range_km = 20.0;
        f.cues.launch_zone = Some(z);
        assert!(ink(&f) > no_escape, "SHOOT");
    }

    #[test]
    fn flight_path_marker_sits_on_the_velocity() {
        // 5 degrees below the nose: the marker's ring is 5 degrees under the boresight.
        let mut f = frame(HudMode::Nav);
        f.path_dir = Vec3::new(0.0, -(5f32.to_radians().sin()), -(5f32.to_radians().cos()));
        let p = project(f.orientation.inverse() * f.path_dir, f.scale).unwrap();
        assert!((p.x - CX).abs() < 0.01);
        assert!((p.y - (CY + SCALE * 5f32.to_radians().tan())).abs() < 0.01);
    }

    /// The C-5's airdrop in NAV: the drop zone's diamond, the steering line and the release
    /// cue, the impact point, the readouts; the jump light changes with the ramp.
    #[test]
    fn draws_the_airdrop() {
        let pic = |f: &HudFrame| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, f);
            c.px
        };
        let ink = |f: &HudFrame| pic(f).iter().filter(|&&p| p != 0).count();
        let mut f = frame(HudMode::Nav);
        f.blink = false;
        let plain = ink(&f);
        let mut d = crate::hud::DropCue {
            pallets: 4,
            capacity: 4,
            zone_dir: Some(Vec3::new(0.03, -0.12, -1.0)),
            zone_km: Some(6.0),
            impact_dir: Some(Vec3::new(0.0, -0.25, -1.0)),
            fall_secs: 14.0,
            release_secs: Some(12.0),
            cross_m: Some(40.0),
            ..Default::default()
        };
        f.cues.drop = Some(d.clone());
        let up = pic(&f);
        assert!(up.iter().filter(|&&p| p != 0).count() > plain + 200, "drop cues");
        d.ramp = 1.0;
        d.in_zone = true;
        assert!(d.green());
        f.cues.drop = Some(d.clone());
        assert_ne!(pic(&f), up, "green light");
        // Without pallets or a zone only the ramp's state.
        f.cues.drop = Some(crate::hud::DropCue { ramp: 0.0, ..Default::default() });
        assert_eq!(ink(&f), plain);
    }

    /// A CCIP impact point far below the nose: the pipper waits on the fall line low on the
    /// combiner, below the weapon readouts' top row.
    #[test]
    fn ccip_pipper_waits_low_in_the_field() {
        let mut f = frame(HudMode::Gnd);
        f.cues.ccip_dir = Some(Vec3::new(0.0, -0.9, -0.4));
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw(&mut c, &f);
        let lowest = (0..HEIGHT)
            .rev()
            .find(|&y| (CX as usize - 12..CX as usize + 12).any(|x| c.px[y * WIDTH + x] != 0))
            .unwrap();
        assert!(lowest as f32 > 475.0 && lowest as f32 <= FIELD.1.y, "pipper down to {lowest}");
    }

    /// On an ILS approach at the approach angle of attack the marker and the bars (the glide
    /// path far below) stay inside a short combiner's field.
    #[test]
    fn ils_bars_stay_in_a_short_field() {
        let mut f = frame(HudMode::Nav);
        f.scale = 2080.0;
        f.field_bottom = Some(560.0);
        f.ils = Some((-2.5, 0.7));
        let a = APPROACH_AOA.to_radians();
        f.path_dir = Vec3::new(0.0, -a.sin(), -a.cos());
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw(&mut c, &f);
        let lowest = (0..HEIGHT)
            .rev()
            .find(|&y| (CX as usize - 80..CX as usize + 80).any(|x| c.px[y * WIDTH + x] != 0))
            .unwrap();
        assert!(lowest as f32 <= field(&f).1.y + 4.0, "ILS bars down to {lowest}");
        // The field reaches down to the glass's lower edge, not the F-117A's.
        assert!(field(&f).1.y > FIELD.1.y);
    }

    /// NAV shows no weapon or gun readouts; AG does.
    #[test]
    fn nav_shows_no_weapons() {
        let ink = |mode| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, &frame(mode));
            (410..452)
                .flat_map(|y| (265..420).map(move |x| (x, y)))
                .filter(|&(x, y)| c.px[y * WIDTH + x] != 0)
                .count()
        };
        assert_eq!(ink(HudMode::Nav), 0);
        assert!(ink(HudMode::Gnd) > 0);
    }

    /// Off the field the steerpoint and the pod's sight wait crossed out at its edge, clear of
    /// the speed and altitude boxes.
    #[test]
    fn cues_kept_in_the_field() {
        let mut f = frame(HudMode::Air);
        f.steerpoint_dir = Some(Vec3::new(0.86, 0.0, -0.5));
        f.tgp_dir = Some(Vec3::new(-0.3, -0.2, 0.9));
        let (q, off) = kept_in_field(f.steerpoint_dir.unwrap(), &f, 9.0).unwrap();
        assert!(off && q.x + 9.0 < 850.0 && (q.y - CY).abs() < 1.0, "{q}");
        let (p, off) = kept_in_field(f.tgp_dir.unwrap(), &f, 8.0).unwrap();
        assert!(off && inside(field(&f), p), "{p}");
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw(&mut c, &f);
        for q in [q, p] {
            let n = (q.y as usize - 3..q.y as usize + 3)
                .flat_map(|y| (q.x as usize - 3..q.x as usize + 3).map(move |x| (x, y)))
                .filter(|&(x, y)| c.px[y * WIDTH + x] != 0)
                .count();
            assert!(n > 0, "drawn at {q}");
        }
    }
}
