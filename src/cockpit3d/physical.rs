//! The player's own MFD panels: bezel buttons bound to `hotas::ButtonTarget::Osb` and screens
//! that show the cockpit's displays on monitors of their own (`crate::mfd_windows`).
//!
//! The panels stay where they are mounted while the aircraft change, so they are numbered by
//! place: MFD1 the left one of a cockpit with two, MFD2 the right one, MFD3 the centre one and
//! MFD4 a fourth one wherever the aircraft has it. Each cockpit puts its displays on these
//! (`screens`); a cockpit's one display (the Tornado pilot's, the F-4E's scope) goes on MFD3,
//! on MFD1 when the player has no MFD3 (`resolve`). MFD5 is for the large displays: the
//! F-35C's panoramic cockpit display, whose screen controls the mouse or a touchscreen press
//! there (`crate::mfd_windows`).

use bevy::prelude::*;

use super::controls::{Control, Fire};
use super::displays::CanvasRole;
use super::layout::Effect;
use super::layout::{PanelLayout, PanelStyle};
use crate::canvas::CanvasTexture;
use crate::mfd::MfdSide;

/// MFD1..MFD4, MFD5 (a large display).
pub const SLOTS: usize = 5;

/// A cockpit display a panel can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// An MFD (its bezel buttons work).
    Mfd(MfdSide),
    /// The A-6's and F-14's displays (pictures only).
    Vdi,
    Phd,
    Dvri,
    Sensor,
    F14Vdi,
    F14Hsd,
    Ddd,
    Tid,
    Ecmd,
    /// The F-35C's panoramic cockpit display (MFD5).
    Pcd,
}

impl Screen {
    pub(super) fn role(self) -> CanvasRole {
        match self {
            Screen::Mfd(MfdSide::Left) => CanvasRole::Left,
            Screen::Mfd(MfdSide::Right) => CanvasRole::Right,
            Screen::Mfd(MfdSide::Third) => CanvasRole::Third,
            Screen::Mfd(MfdSide::Fourth) => CanvasRole::Fourth,
            Screen::Vdi => CanvasRole::Vdi,
            Screen::Phd => CanvasRole::Phd,
            Screen::Dvri => CanvasRole::Dvri,
            Screen::Sensor => CanvasRole::Sensor,
            Screen::F14Vdi => CanvasRole::F14Vdi,
            Screen::F14Hsd => CanvasRole::F14Hsd,
            Screen::Ddd => CanvasRole::Ddd,
            Screen::Tid => CanvasRole::Tid,
            Screen::Ecmd => CanvasRole::Ecmd,
            Screen::Pcd => CanvasRole::Pcd,
        }
    }
}

/// The displays of a cockpit on MFD1..MFD4, by where they are in front of the seat.
pub fn screens(style: PanelStyle) -> [Option<Screen>; SLOTS] {
    use MfdSide::*;
    use PanelStyle as P;
    let m = |s| Some(Screen::Mfd(s));
    match style {
        // The F-117A's: the right MFD is the large centre one, the third right of it.
        P::Modern => [m(Left), m(Third), m(Right), None, None],
        // The Rafale's head-level display between its two lateral displays.
        P::Rafale => [m(Left), m(Third), m(Right), None, None],
        // The Typhoon's centre MHDD between the left and right ones.
        P::Typhoon => [m(Left), m(Right), m(Third), None, None],
        P::F22 => [m(Left), m(Third), m(Right), m(Fourth), None],
        // The TEDAC between the gunner's MFDs; the F/A-18E's centre display under its DDIs; the
        // Tornado WSO's centre MFD and the small one under it; the side by side cockpits' other
        // seat's pair (the C-5's between the pilots).
        P::Ah64Cpg | P::Fa18e | P::Ea18gEwo | P::F111 | P::F111Wso | P::F15e => {
            [m(Left), m(Right), m(Third), None, None]
        }
        P::TornadoWso | P::C5 | P::Oh58 | P::Oh58Cpg | P::Mh60r | P::F15eWso => {
            [m(Left), m(Right), m(Third), m(Fourth), None]
        }
        // One display in the middle of the panel.
        P::Tornado | P::F4e | P::F4eWso => [None, None, m(Left), None, None],
        // The A-6 pilot's VDI over his horizontal display; the B/N's radar indicator with the
        // sensor scope right of it.
        P::A6 => [None, None, Some(Screen::Vdi), Some(Screen::Phd), None],
        P::A6Bn => [None, Some(Screen::Sensor), Some(Screen::Dvri), None, None],
        // The F-14 pilot's VDI over his HSD; the RIO's TID, the DDD over it and the ECM display
        // right of it.
        P::F14 => [None, None, Some(Screen::F14Vdi), Some(Screen::F14Hsd), None],
        P::F14Rio => [None, Some(Screen::Ecmd), Some(Screen::Tid), Some(Screen::Ddd), None],
        // The panoramic display on MFD5, the large display's panel.
        P::F35c => [None, None, None, None, Some(Screen::Pcd)],
        // The HMMWV: its one display on the middle panel.
        P::Humvee => [None, None, m(Left), None, None],
        P::Classic
        | P::F16
        | P::Ah1z
        | P::A10
        | P::Rah66
        | P::Rah66Cpg
        | P::Av8b
        | P::Ch47
        | P::C130
        | P::Ah64 => [m(Left), m(Right), None, None, None],
    }
}

/// `screens` on the panels the player has (`configured`: a screen or a bound bezel button):
/// - without an MFD3 the centre display goes on MFD1 if the cockpit has none there;
/// - one panel alone shows a display wherever the cockpit has none in its place: MFD3 the
///   left one (else the right one) in a cockpit without a centre display, MFD1 or MFD2 the
///   centre one in a cockpit with only that.
pub fn resolve(style: PanelStyle, configured: [bool; SLOTS]) -> [Option<Screen>; SLOTS] {
    let mut s = screens(style);
    let mut on = (0..SLOTS).filter(|&k| configured[k]);
    if let (Some(k), None) = (on.next(), on.next()) {
        // (The F-35C's panoramic display on whichever panel is there.)
        let own = s[k]
            .or(match k {
                2 => s[0].or(s[1]),
                0 | 1 => s[2],
                _ => None,
            })
            .or(s[4]);
        let mut alone = [None; SLOTS];
        alone[k] = own;
        return alone;
    }
    if !configured[2] && s[0].is_none() {
        s[0] = s[2].take();
    }
    s
}

/// The panels the player has: a screen open on it (`ExternalScreens::open`) or a bezel button
/// bound to it.
pub fn configured(config: &crate::hotas::InputConfig, open: [bool; SLOTS]) -> [bool; SLOTS] {
    let mut c = open;
    let targets =
        config.buttons.iter().map(|m| m.target).chain(config.keys.iter().map(|m| m.target));
    for t in targets {
        if let crate::hotas::ButtonTarget::Osb(p, _) = t
            && let Some(c) = c.get_mut(p as usize)
        {
            *c = true;
        }
    }
    c
}

/// A script's press of a panel's bezel button (`posb=`): (panel 0..4, button 1..=20).
#[derive(Message, Debug, Clone, Copy)]
pub struct PanelOsb(pub u8, pub u8);

/// What each panel shows now (published each frame in flight for `crate::mfd_windows`, which
/// sets `open`).
#[derive(Resource, Default)]
pub struct ExternalScreens {
    /// The panels with a screen window open.
    pub open: [bool; SLOTS],
    /// The cockpit's display on each panel.
    pub screen: [Option<Screen>; SLOTS],
    /// The display's canvas on each panel (None: dark).
    pub image: [Option<Handle<Image>>; SLOTS],
    /// The pod's picture shows through it (`crate::trackcam::TrackCamImage` under it).
    pub pod: [bool; SLOTS],
    /// The display's canvas size in texels.
    pub size: [UVec2; SLOTS],
    /// Where on the display the pod's picture goes (fractions of it: x, y, width, height), the
    /// panoramic display's portal showing it; None: all of it.
    pub pod_area: [Option<Rect>; SLOTS],
}

impl ExternalScreens {
    /// A screen window shows a display with the pod's picture (its camera then runs in every
    /// view, not only from the cockpit).
    pub fn wants_pod(&self, mfd: &crate::mfd::MfdState) -> bool {
        (0..SLOTS).any(|k| {
            self.open[k]
                && match self.screen[k] {
                    Some(Screen::Mfd(side)) => mfd.camera_on(side),
                    Some(Screen::Pcd) => {
                        crate::f35::pcd::SIDES.iter().any(|&side| mfd.camera_on(side))
                    }
                    Some(Screen::Sensor | Screen::Tid | Screen::F14Vdi) => true,
                    _ => false,
                }
        })
    }
}

/// Fills `ExternalScreens` with the displays of the cockpit flown.
pub(super) fn publish(
    mut ext: ResMut<ExternalScreens>,
    settings: Res<crate::settings::Settings>,
    config: Res<crate::hotas::InputConfig>,
    roles: Query<(&CanvasRole, &CanvasTexture)>,
    cam: Res<crate::mfd::TrackCam>,
    (pcd, mfd, copies): (
        Res<crate::f35::pcd::PcdState>,
        Res<crate::mfd::MfdState>,
        Query<(&super::displays::TyphoonPanelCopy, &CanvasTexture)>,
    ),
) {
    let on = resolve(settings.cockpit().0, configured(&config, ext.open));
    if ext.screen != on {
        ext.screen = on;
    }
    let typhoon = settings.cockpit().0 == super::layout::PanelStyle::Typhoon;
    for k in 0..SLOTS {
        // (The Typhoon's MHDDs: their pages with the bezel legends the cockpit's keys carry.)
        let copy = match on[k] {
            Some(Screen::Mfd(side)) if typhoon => {
                copies.iter().find(|(c, _)| c.0 == side).map(|(_, t)| t)
            }
            _ => None,
        };
        let tex = copy.or_else(|| {
            on[k].and_then(|s| roles.iter().find(|(r, _)| **r == s.role())).map(|(_, t)| t)
        });
        let image = tex.map(|t| t.image.clone());
        if ext.image[k] != image {
            ext.image[k] = image;
        }
        let pod = tex.is_some_and(|t| t.transparent) && cam.live;
        if ext.pod[k] != pod {
            ext.pod[k] = pod;
        }
        let size =
            tex.map_or(UVec2::ZERO, |t| UVec2::new(t.canvas.pw() as u32, t.canvas.ph() as u32));
        if ext.size[k] != size {
            ext.size[k] = size;
        }
        let area =
            (on[k] == Some(Screen::Pcd)).then(|| crate::f35::pcd::pod_area(&pcd, &mfd)).flatten();
        if ext.pod_area[k] != area {
            ext.pod_area[k] = area;
        }
    }
}

/// Out of the cockpit the panels go dark.
pub(super) fn clear(mut ext: ResMut<ExternalScreens>) {
    ext.image = Default::default();
    ext.screen = [None; SLOTS];
    ext.pod = [false; SLOTS];
}

/// The panels' bezel buttons pressed (`FlightControls::osb`): the button of the MFD on that
/// panel, whatever the view (the cockpit's cap goes in too).
pub(super) fn press(
    pointer: Res<crate::input::FlightControls>,
    settings: Res<crate::settings::Settings>,
    config: Res<crate::hotas::InputConfig>,
    ext: Res<ExternalScreens>,
    mut scripted: MessageReader<PanelOsb>,
    mut controls: Query<&mut Control>,
    mut fire: Fire,
) {
    let pressed: Vec<(u8, u8)> =
        pointer.osb.iter().copied().chain(scripted.read().map(|p| (p.0, p.1))).collect();
    if pressed.is_empty() {
        return;
    }
    let style = settings.cockpit().0;
    let on = resolve(style, configured(&config, ext.open));
    let layout = PanelLayout::for_style(style);
    for (panel, n) in pressed {
        let Some(Screen::Mfd(side)) = on.get(panel as usize).copied().flatten() else { continue };
        let Some(slot) = crate::mfd::real_osb_slot(n) else { continue };
        // Only the MFDs with bezel buttons (not the F-4E's scope).
        if !layout.mfds.iter().any(|u| u.side == side && u.osbs) {
            continue;
        }
        let effect = Effect::Osb(side, slot);
        if let Some(mut c) = controls.iter_mut().find(|c| c.effect == effect) {
            c.click = super::controls::CLICK_SECONDS;
        }
        fire.fire(effect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLES: &[PanelStyle] = &{
        use PanelStyle::*;
        [
            Classic, Modern, F16, Ah1z, Tornado, A10, Rah66, Av8b, Oh58, Ch47, F22, C5, C130, Ah64,
            Ah64Cpg, Oh58Cpg, Rah66Cpg, Mh60r, Fa18e, Ea18gEwo, A6, A6Bn, F14, F14Rio, TornadoWso,
            F111, F111Wso, F4e, F4eWso, F15e, F15eWso, F35c, Rafale, Typhoon, Humvee,
        ]
    };

    /// Every display of every cockpit is on one panel, and only the cockpit's own.
    #[test]
    fn every_display_on_one_panel() {
        for &style in STYLES {
            let layout = PanelLayout::for_style(style);
            let mut want: Vec<Screen> = layout.mfds.iter().map(|u| Screen::Mfd(u.side)).collect();
            if layout.pcd.is_some() {
                want.push(Screen::Pcd);
            }
            if let Some(a) = layout.a6 {
                for (s, r) in [
                    (Screen::Vdi, a.vdi),
                    (Screen::Phd, a.phd),
                    (Screen::Dvri, a.dvri),
                    (Screen::Sensor, a.sensor),
                ] {
                    // Both A-6 seats have all four; each seat's panels show its own.
                    let own = matches!(
                        (style, s),
                        (PanelStyle::A6, Screen::Vdi | Screen::Phd)
                            | (PanelStyle::A6Bn, Screen::Dvri | Screen::Sensor)
                    );
                    if r.is_some() && own {
                        want.push(s);
                    }
                }
            }
            if let Some(f) = layout.f14 {
                for (s, r) in [
                    (Screen::F14Vdi, f.vdi),
                    (Screen::F14Hsd, f.hsd),
                    (Screen::Ddd, f.ddd),
                    (Screen::Tid, f.tid),
                    (Screen::Ecmd, f.ecmd),
                ] {
                    if r.is_some() {
                        want.push(s);
                    }
                }
            }
            let mut got: Vec<Screen> = screens(style).into_iter().flatten().collect();
            let key = |s: &Screen| format!("{s:?}");
            want.sort_by_key(key);
            got.sort_by_key(key);
            assert_eq!(got, want, "{style:?}");
        }
    }

    /// MFD1 is left of MFD2 wherever a cockpit has both (screen x, millimetres).
    #[test]
    fn mfd1_left_of_mfd2() {
        for &style in STYLES {
            let layout = PanelLayout::for_style(style);
            let x = |s: Option<Screen>| match s {
                Some(Screen::Mfd(side)) => {
                    layout.mfds.iter().find(|u| u.side == side).map(|u| u.screen.x)
                }
                _ => None,
            };
            let s = screens(style);
            if let (Some(a), Some(b)) = (x(s[0]), x(s[1])) {
                assert!(a < b, "{style:?}");
            }
        }
    }

    /// A cockpit's one display goes on MFD1 without an MFD3; two-MFD cockpits stay put.
    #[test]
    fn centre_display_falls_back_to_mfd1() {
        let tornado = Some(Screen::Mfd(MfdSide::Left));
        assert_eq!(resolve(PanelStyle::Tornado, [true; 5]), [None, None, tornado, None, None]);
        assert_eq!(
            resolve(PanelStyle::Tornado, [true, true, false, false, false]),
            [tornado, None, None, None, None]
        );
        assert_eq!(
            resolve(PanelStyle::F14, [false; 5]),
            [Some(Screen::F14Vdi), None, None, Some(Screen::F14Hsd), None]
        );
        assert_eq!(
            resolve(PanelStyle::F16, [true, true, false, false, false]),
            screens(PanelStyle::F16)
        );
        // One panel alone: MFD3 shows the F-16's left MFD; MFD2 the Tornado's centre display
        // (and MFD1 the F-14 pilot's VDI); MFD4 alone keeps only what is there.
        let left = Some(Screen::Mfd(MfdSide::Left));
        let only = |k: usize| std::array::from_fn(|i| i == k);
        assert_eq!(resolve(PanelStyle::F16, only(2)), [None, None, left, None, None]);
        assert_eq!(resolve(PanelStyle::Tornado, only(1)), [None, tornado, None, None, None]);
        assert_eq!(resolve(PanelStyle::Tornado, only(0)), [tornado, None, None, None, None]);
        assert_eq!(
            resolve(PanelStyle::F14, only(0)),
            [Some(Screen::F14Vdi), None, None, None, None]
        );
        assert_eq!(resolve(PanelStyle::F16, only(3)), [None; 5]);
        // A panel with a display of its own keeps it.
        let right = Some(Screen::Mfd(MfdSide::Right));
        assert_eq!(resolve(PanelStyle::F16, only(1)), [None, right, None, None, None]);
        assert_eq!(
            resolve(PanelStyle::Fa18e, only(2)),
            [None, None, Some(Screen::Mfd(MfdSide::Third)), None, None]
        );
        assert_eq!(
            resolve(PanelStyle::Fa18e, [true, true, false, true, false]),
            screens(PanelStyle::Fa18e)
        );
        // The F-35C's panoramic display on MFD5, or on whichever panel the player has alone.
        let pcd = Some(Screen::Pcd);
        assert_eq!(resolve(PanelStyle::F35c, [true; 5]), [None, None, None, None, pcd]);
        assert_eq!(resolve(PanelStyle::F35c, only(0)), [pcd, None, None, None, None]);
        assert_eq!(resolve(PanelStyle::F16, only(4)), [None; 5]);
    }
}
