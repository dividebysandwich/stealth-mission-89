//! The F-4E's lead computing optical sight (LCOSS, AN/ASG-26): no symbology but its reticle on
//! the small combiner on the glare shield. A 50 mil ring (100 mils across) with a pipper in
//! its middle, caged a little under the boresight (inside the windscreen's oval front pane);
//! the computer moves it:
//! - Gun: the pipper on the lead computed for the rounds (`HudCues::gun`); with the radar
//!   locked on the target the range arc inside the ring unwinds with its range (a full turn
//!   2000 m), and the ring is drawn heavier while the target is in the gun's range.
//! - Air-to-air missiles: the reticle stays caged; the locked target gets a small circle while
//!   it is in or near the ring, the ring heavier while it is in the missile's range.
//! - Air-to-ground: the pipper depressed onto the bombs' (or the rockets') impact point (the
//!   CCIP solution; in CCRP on the target).
//! - The Shrike: the reticle stays caged; a small circle marks the radar its seeker has, on the
//!   ring's rim towards it while it is outside the ring (steer that way), the ring heavier
//!   when the missile can be fired. No circle: the seeker hears no radar ahead.
//!
//! Altitude, speed and attitude are on the round instruments. A small letter under the ring
//! tells the sight's mode (G gun, M missiles, B bombs, R rockets, S the Shrike).

use bevy::prelude::*;

use super::modern::{CX, CY, INK, project};
use super::{HudFrame, HudMode};
use crate::canvas::Canvas;

/// The ring's radius (mils).
pub const RING: f32 = 50.0;
/// The caged reticle under the boresight (mils): in the windscreen's oval front pane, the whole
/// ring on the combiner over the sight's head.
pub const CAGED: f32 = 70.0;
/// The reticle's travel from the boresight (mils): up (the gun's lead near the boresight:
/// its ring reaches over the oval pane's top on the combiner), down and aside. Down only as
/// far as the whole ring still shows on the combiner over the sight's head on the glare shield
/// (`build_cockpit_f4e.py`'s `HUD_GLASS`: its foot 139 mils under the boresight): an impact
/// point further down holds the pipper there until the dive brings it up.
pub const TRAVEL: (f32, f32, f32) = (10.0, 80.0, 90.0);
/// The range arc's full turn (m).
const ARC_RANGE: f32 = 2000.0;
const PEN: f32 = 2.0;

/// The sight's mode letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Gun,
    Missile,
    Bomb,
    Rocket,
    Shrike,
    Off,
}

impl Mode {
    fn letter(self) -> &'static str {
        match self {
            Mode::Gun => "G",
            Mode::Missile => "M",
            Mode::Bomb => "B",
            Mode::Rocket => "R",
            Mode::Shrike => "S",
            Mode::Off => "",
        }
    }
}

/// The sight's mode and where the computer puts the reticle (a direction from the eye,
/// aircraft frame; None: caged).
pub fn aim(f: &HudFrame) -> (Mode, Option<Vec3>) {
    let cues = &f.cues;
    if f.gun_selected {
        return (Mode::Gun, cues.gun.map(|g| g.dir));
    }
    if f.state.mode == HudMode::Gnd {
        if cues.shrike {
            return (Mode::Shrike, None);
        }
        if let Some(r) = cues.rocket {
            return (Mode::Rocket, Some(r.dir));
        }
        if let Some(b) = cues.bomb {
            return (Mode::Bomb, if b.ccrp { cues.target_dir } else { cues.ccip_dir });
        }
    }
    if f.weapon_air_to_air {
        return (Mode::Missile, None);
    }
    (Mode::Off, None)
}

/// Where the reticle is, in mils right of and below the boresight: `dir` held inside its
/// travel, caged without one.
pub fn reticle(dir: Option<Vec3>) -> Vec2 {
    let Some(d) = dir.filter(|d| d.z < -1e-3) else { return Vec2::new(0.0, CAGED) };
    let mils = Vec2::new(d.x / -d.z, -d.y / -d.z) * 1000.0;
    Vec2::new(mils.x.clamp(-TRAVEL.2, TRAVEL.2), mils.y.clamp(TRAVEL.0, TRAVEL.1))
}

/// Where the Shrike's radar at direction `d` is marked, in mils from the caged reticle's
/// middle: on the radar inside the ring, else on the ring's rim towards it.
pub fn steer(d: Vec3) -> Vec2 {
    // (Beside or behind: far out to its side.)
    let ahead = (-d.z).max(0.05);
    let off = Vec2::new(d.x / ahead, -d.y / ahead) * 1000.0 - Vec2::new(0.0, CAGED);
    off.clamp_length_max(RING)
}

pub fn draw(c: &mut Canvas, f: &HudFrame) {
    let mil = f.scale * 0.001;
    let bore = project(Vec3::NEG_Z, f.scale).unwrap_or(Vec2::new(CX, CY));
    let (mode, dir) = aim(f);
    let at = bore + reticle(dir) * mil;
    let cues = &f.cues;
    let hot = match mode {
        Mode::Gun => cues.gun.is_some_and(|g| g.in_range),
        Mode::Missile => cues.lock && cues.in_range,
        Mode::Shrike => cues.launch_zone.is_some_and(|z| z.shoot),
        _ => false,
    };
    // The ring with its four ticks, the pipper.
    c.ring(at, RING * mil, if hot { PEN * 1.8 } else { PEN }, INK);
    for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        c.stroke(at + d * RING * mil, at + d * (RING + 7.0) * mil, PEN, INK);
    }
    crate::intruder::disc(c, at, (1.5 * mil).max(2.2), INK);
    // The gun's range arc from 12 o'clock clockwise.
    if mode == Mode::Gun
        && let Some(r) = cues.gun.and_then(|g| g.range_m)
    {
        let share = (r / ARC_RANGE).clamp(0.02, 1.0);
        let up = -std::f32::consts::FRAC_PI_2;
        c.arc(at, (RING - 6.0) * mil, up, up + share * std::f32::consts::TAU, PEN * 1.6, INK);
    }
    // The locked target near the ring: a small circle on it.
    if mode == Mode::Missile
        && cues.lock
        && let Some(t) = cues.target_dir.filter(|d| d.z < -1e-3)
    {
        let p = bore + Vec2::new(t.x / -t.z, -t.y / -t.z) * 1000.0 * mil;
        if p.distance(at) < (RING + 15.0) * mil {
            c.ring(p, 6.0 * mil, PEN, INK);
        }
    }
    // (No launch zone: what is locked is no radar, or destroyed.)
    if mode == Mode::Shrike
        && cues.launch_zone.is_some()
        && let Some(d) = cues.target_dir
    {
        c.ring(at + steer(d) * mil, 6.0 * mil, PEN * 1.4, INK);
    }
    let letter = mode.letter();
    if !letter.is_empty() {
        let p = at + Vec2::new(RING * 0.8, RING * 0.95) * mil;
        crate::font::stroke_text_at(c, p.x, p.y, letter, 11.0, 1.6, INK, crate::font::Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reticle cages under the boresight and follows a direction inside its travel.
    #[test]
    fn reticle_travel() {
        assert_eq!(reticle(None), Vec2::new(0.0, CAGED));
        let down = reticle(Some(Vec3::new(0.0, -0.05, -1.0)));
        assert!((down.y - 50.0).abs() < 0.5 && down.x.abs() < 0.01);
        assert_eq!(reticle(Some(Vec3::new(0.0, -1.0, -1.0))).y, TRAVEL.1);
        assert_eq!(reticle(Some(Vec3::new(0.0, 1.0, -1.0))).y, TRAVEL.0);
        assert_eq!(reticle(Some(Vec3::new(1.0, 0.0, -1.0))).x, TRAVEL.2);
        assert_eq!(reticle(Some(Vec3::new(0.0, 0.0, 1.0))), Vec2::new(0.0, CAGED));
    }

    /// The Shrike's radar is marked where it is inside the ring, on the rim towards it outside.
    #[test]
    fn shrike_steering() {
        let at = |x: f32, down: f32| steer(Vec3::new(x, -down, -1.0));
        assert!(at(0.0, CAGED / 1000.0).length() < 0.01);
        assert!((at(0.02, CAGED / 1000.0) - Vec2::new(20.0, 0.0)).length() < 0.01);
        let right = at(0.6, CAGED / 1000.0);
        assert!((right - Vec2::new(RING, 0.0)).length() < 0.01, "{right}");
        let below = at(0.0, 0.4);
        assert!((below - Vec2::new(0.0, RING)).length() < 0.01, "{below}");
        assert!(steer(Vec3::new(-1.0, 0.0, 0.5)).x < -0.9 * RING);
    }

    /// The whole reticle at its travel's ends stays on the canvas at the F-4E's scale.
    #[test]
    fn reticle_fits_the_canvas() {
        let scale = crate::aircraft::AircraftKind::F4E.spec().vr_hud_scale;
        let mil = scale * 0.001;
        for y in [TRAVEL.0, TRAVEL.1] {
            for x in [-TRAVEL.2, TRAVEL.2] {
                let at = Vec2::new(CX + x * mil, CY + y * mil);
                let r = (RING + 7.0) * mil;
                assert!(at.x - r > 0.0 && at.x + r < super::super::modern::WIDTH as f32);
                assert!(at.y - r > 0.0 && at.y + r < super::super::modern::HEIGHT as f32, "{y}");
            }
        }
    }
}
