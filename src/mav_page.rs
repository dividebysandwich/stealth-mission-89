//! The Maverick page (`avionics::Format::Mav`), offered with Mavericks aboard: the missile's
//! seeker picture with its own symbology.
//!
//! - The picture is the tracking camera's, in infrared, along the line of sight the targeting
//!   pod and the locks share (`avionics::update_pod`): with the page the SOI the slew controls
//!   move it and the lock key locks what it holds, as on the pod's page. The camera is the
//!   page's while it is the SOI, or while the pod's page is not up (`MfdState::mav_picture`);
//!   else the page waits (STBY).
//! - Two fields of view, wide and narrow (twice the wide one's magnification): the first top
//!   button, and the zoom keys with the page the SOI. The wide one shows the narrow one's
//!   corners.
//! - The symbology is white: the cross's four lines run from the picture's edges and leave a
//!   gap in the middle, wide while nothing is locked, closed round the target once locked. The
//!   small pointing cross shows where the seeker looks off the nose (the middle: straight
//!   ahead); locked, it is steady while the seeker is within its launch limits and flashes
//!   outside them.

use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::font::stroke_text;
use crate::mfd::MfdParams;

/// The Maverick's weapon type.
pub const MAVERICK_WEAPON: i32 = 5;
/// The tracking camera's zoom steps of the wide and the narrow field of view (2X and 4X:
/// `mfd::CAM_ZOOMS`).
pub const ZOOM_WIDE: u8 = 1;
pub const ZOOM_NARROW: u8 = 2;
/// The pointing cross is at the picture's edge with the seeker this far off the nose (rad),
/// and flashes with a lock farther off than the launch limit (rad).
const GIMBAL: f32 = 0.75;
const LAUNCH_LIMIT: f32 = 0.52;

/// Colours (palette).
const BLACK: u8 = 5;
const WHITE: u8 = 15;
/// Height of the bezel label bands (`avionics::BAND`).
const BAND: f32 = 16.0;

/// The gap the cross leaves round the middle (half its width, pixels): wide, and closed round
/// a locked target.
const GAP_OPEN: f32 = 26.0;
const GAP_LOCKED: f32 = 7.0;

/// Where the pointing cross is from the picture's middle (x right, y down, in half-pictures:
/// 1 at the edge) with the seeker looking along `los` (the aircraft's frame, -Z ahead), and
/// whether that is within the launch limits.
pub fn pointing(los: Vec3) -> (Vec2, bool) {
    let (az, el) = crate::avionics::pod_angles(los);
    let p = Vec2::new(az, -el) / GIMBAL;
    (p.clamp(Vec2::NEG_ONE, Vec2::ONE), az.hypot(el) <= LAUNCH_LIMIT)
}

/// Draws the page (`live`: the seeker's picture shows through).
pub fn draw(p: &MfdParams, c: &mut Canvas, live: bool) {
    let av = &p.state.av;
    let (w, h) = (c.w as f32, c.h as f32);
    c.clear(if live { 0 } else { BLACK });
    let o = Vec2::new(w / 2.0, h / 2.0);
    let (top, bottom) = (BAND, h - BAND);
    // Locked: the picture follows a target, or the line of sight holds a unit.
    let locked = live && (p.cam.focus.is_some() || av.tgp.track.is_some());
    let gap = if locked { GAP_LOCKED } else { GAP_OPEN };
    let pen = 1.6;
    c.stroke(Vec2::new(0.0, o.y), Vec2::new(o.x - gap, o.y), pen, WHITE);
    c.stroke(Vec2::new(o.x + gap, o.y), Vec2::new(w, o.y), pen, WHITE);
    c.stroke(Vec2::new(o.x, top), Vec2::new(o.x, o.y - gap), pen, WHITE);
    c.stroke(Vec2::new(o.x, o.y + gap), Vec2::new(o.x, bottom), pen, WHITE);
    // The wide field of view: the narrow one's corners.
    if !av.mav_narrow {
        let half = Vec2::new(w, bottom - top) / 4.0;
        for s in [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0), Vec2::ONE] {
            let corner = o + half * s;
            c.stroke(corner, corner - Vec2::new(s.x * 8.0, 0.0), 1.3, WHITE);
            c.stroke(corner, corner - Vec2::new(0.0, s.y * 8.0), 1.3, WHITE);
        }
    }
    // The pointing cross: the seeker's line of sight off the nose.
    let body =
        p.aircraft.single().ok().zip(av.tgp.los).map(|((a, _), d)| a.orientation.inverse() * d);
    if let Some((at, inside)) = body.map(pointing) {
        let m = o + at * Vec2::new(w / 2.0 - 10.0, (bottom - top) / 2.0 - 10.0);
        if !locked || inside || crate::hud::blink(&p.time) {
            c.stroke(m - Vec2::X * 6.0, m + Vec2::X * 6.0, 1.6, WHITE);
            c.stroke(m - Vec2::Y * 6.0, m + Vec2::Y * 6.0, 1.6, WHITE);
        }
    }
    // The rounds left, the page waiting for the camera, the range to the lock (nm).
    let rounds = p.stores.bays.iter().find(|b| b.weapon == MAVERICK_WEAPON).map_or(0, |b| b.count);
    let text = |c: &mut Canvas, x: f32, y: f32, s: &str| stroke_text(c, x, y, s, 7.0, 1.0, WHITE);
    text(c, 6.0, top + 4.0, &format!("MAV {rounds}"));
    if !live {
        text(c, o.x - crate::font::stroke_width("STBY", 7.0) / 2.0, o.y + GAP_OPEN + 8.0, "STBY");
    } else if let Some(km) = p.cam.range_km.filter(|_| locked) {
        text(c, 6.0, bottom - 14.0, &format!("{:.1}", km / 1.852));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avionics::Format;
    use crate::mfd::{MfdCmd, MfdSide, MfdState};

    /// The page comes with Mavericks aboard, on the right MFD's row; its picture is the
    /// camera's while it is the SOI or the pod's page is not up, in its own two fields of view.
    #[test]
    fn page_comes_with_mavericks_and_takes_the_camera_as_the_soi() {
        let mut s = MfdState { modern: true, ..Default::default() };
        assert!(!s.av.offered(Format::Mav));
        s.av.set_stores(false, false, false, true);
        assert_eq!(s.av.formats(MfdSide::Right)[3], Format::Mav);
        assert!(!s.mav_picture());
        s.av.select(MfdSide::Right, Format::Mav);
        assert!(s.mav_picture() && s.camera_shown() && s.flir_on());
        assert!(s.camera_on(MfdSide::Right));
        assert_eq!(s.zoom_setting(), Some(ZOOM_WIDE));
        let mut raster = Default::default();
        crate::mfd::apply(&mut s, &mut raster, MfdCmd::MavFov(0));
        assert_eq!(s.zoom_setting(), Some(ZOOM_NARROW));
        crate::mfd::apply(&mut s, &mut raster, MfdCmd::MavFov(-1));
        assert_eq!(s.zoom_setting(), Some(ZOOM_WIDE));
        // The pod's page beside it: the camera is the SOI's.
        s.av.select(MfdSide::Left, Format::Tgp);
        s.av.soi = Some(Format::Tgp);
        assert!(!s.mav_picture() && s.camera_on(MfdSide::Left));
        assert_eq!(s.zoom_setting(), s.cam_zoom);
        s.av.soi = Some(Format::Mav);
        assert!(s.mav_picture() && s.camera_on(MfdSide::Right) && !s.camera_on(MfdSide::Left));
        // Without Mavericks the page goes.
        s.av.set_stores(false, false, false, false);
        assert!(s.av.shown(Format::Mav).is_none() && !s.mav_picture());
    }

    #[test]
    fn pointing_cross_follows_the_seeker_and_flashes_outside_the_launch_limits() {
        let (at, inside) = pointing(Vec3::NEG_Z);
        assert!(at.length() < 1e-4 && inside);
        // Right and down of the nose: right and down of the middle.
        let (at, inside) = pointing(crate::avionics::pod_dir(0.3, -0.2));
        assert!(at.x > 0.0 && at.y > 0.0 && inside);
        let (at, inside) = pointing(crate::avionics::pod_dir(-1.4, 0.0));
        assert_eq!(at.x, -1.0);
        assert!(!inside);
    }
}
