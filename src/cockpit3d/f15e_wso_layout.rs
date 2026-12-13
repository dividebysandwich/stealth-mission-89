//! The F-15E Strike Eagle's weapon systems officer's (rear) instrument panel
//! (`PanelStyle::F15eWso`), laid out in millimetres from the panel's centre between the two
//! MPDs (x right, y down), life size, after the DCS F-15E guide's pictures (p86-121;
//! `tools/models/build_cockpit_f15e_wso.py`):
//! - Under the glare shield the warning, caution and advisory lights in a strip of fourteen
//!   columns (the red warnings left, the master caution, the amber cautions, the advisories
//!   right; p104-105).
//! - The four displays in a row: the green MPDs (the left and right MFDs, 150 mm screens) either
//!   side of the centre line, the colour MPCDs (the third left, the fourth right, 130 mm
//!   screens) outboard of them, a little lower, in the same plane on the panel's sides (|x| >
//!   `WING`; p101-103).
//! - Under the MPDs the standby row (p106): the master mode lights (A/A, A/G, NAV, INST), the
//!   cabin pressure altitude indicator (modelled), the standby airspeed indicator, the standby
//!   attitude indicator (`adi`) with the vertical velocity indicator under it, the standby
//!   altimeter, the fuel quantity indicator and the clock; the emergency brake / steering
//!   and the rudder pedal adjustment placards under them.
//! - Under the left MPCD (p107): the emergency gear and hook panel, the flap lights, the gear
//!   placard and the gear lights.
//! - The up-front control (UFC) under the right MPCD, on a plate of its own turned towards him
//!   (layout x >= `UFC_REGION`, p98-100): its display (`ded`) with the function buttons, the
//!   keypad, the radios' volume knobs.
//! - The side consoles' game controls (layout |x| >= `CONSOLE_REGION`, laid on the consoles'
//!   tops, y aft from their fronts): on the right one the countermeasures (ICS, chaff, flares)
//!   and the menu, on the left one the targeting pod's power.

use super::f15e_layout::{ufc, ufc_height};
use super::layout::{Dial, Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::input::Action;
use crate::mfd::MfdSide;
use crate::panel::LampId;

/// The displays' screens: the MPDs' and the MPCDs' widths, the MPCDs' centres' drop under the
/// MPDs' (mm).
pub const MPD: f32 = 150.0;
pub const MPCD: f32 = 130.0;
pub const MPCD_DROP: f32 = 17.0;
/// The MPDs' screens' inner edges off the centre line, the MPCDs'.
const MPD_IN: f32 = 23.0;
const MPCD_IN: f32 = 219.0;
/// The panel's sides (the MPCDs' places, flush with the middle) are outboard of this (mm;
/// `build_cockpit_f15e_wso.py`'s `WING_U`).
#[cfg(test)]
pub const WING: f32 = 196.0;
/// Layout x from here on is the up-front control's plate, and beyond `CONSOLE_REGION` either
/// side the consoles' tops (`build_cockpit_f15e_wso.py`'s `UFC_U`, `CONSOLE_U`).
#[cfg(test)]
pub const UFC_REGION: f32 = 560.0;
pub const CONSOLE_REGION: f32 = 1000.0;
/// The UFC's display: its top left corner on the UFC's plate and its width.
const UFC_SCREEN: (f32, f32, f32) = (640.0, 20.0, 110.0);
/// The light strip's columns' pitch and its left edge, its rows' top and height.
const STRIP_PITCH: f32 = 25.0;
const STRIP_X: f32 = -175.0;
const STRIP_Y: f32 = -124.0;
const STRIP_ROW: f32 = 10.5;
/// The standby row's middle.
const STBY_Y: f32 = 152.0;

/// Legends: white on black engraving, black on grey keys; the unlit lights' colours (red
/// warnings, amber cautions, green advisories).
const LEGEND: (u8, u8) = (15, 5);
const KEY: (u8, u8) = (5, 14);
const WARN: (u8, u8) = (54, 55);
const CAUTION: (u8, u8) = (16, 43);
const ADVISORY: (u8, u8) = (45, 44);
/// The placards: white on red.
const PLACARD: (u8, u8) = (15, 55);

/// The unlit legends' tooltips (`tooltips::face_tip`; texts no other cockpit has): the
/// legend's text, its tooltip's id.
const TIPS: [(&str, &str); 22] = [
    ("CANOPY\nUNLOCKED", "tip-f15wso-canopy"),
    ("LOW ALT", "tip-f15wso-low-alt"),
    ("OBST", "tip-f15wso-obst"),
    ("TF FAIL", "tip-f15wso-tf-fail"),
    ("HYD", "tip-f15wso-hyd"),
    ("L GEN", "tip-f15wso-gen"),
    ("R GEN", "tip-f15wso-gen"),
    ("EMIS LMT", "tip-f15wso-emis"),
    ("MASTER\nARM", "tip-f15wso-master-arm"),
    ("PROGRAM", "tip-f15wso-program"),
    ("MINIMUM", "tip-f15wso-minimum"),
    ("DISPLAY\nFLOW LOW", "tip-f15wso-flow"),
    ("NUCLEAR", "tip-f15wso-nuclear"),
    ("UNARMED\nNO ATF", "tip-f15wso-unarmed"),
    ("OXYGEN", "tip-f15wso-oxygen"),
    ("INST", "tip-f15wso-master-mode"),
    ("FLAP\nTRANS", "tip-f15wso-flap-trans"),
    ("CAUTION: DO NOT LOWER\nGEAR ABOVE 300 KNOTS", "tip-f15wso-gear-placard"),
    ("EMERG BK\nSTEER", "tip-f15wso-emerg-brake"),
    ("RUD PED\nADJ", "tip-f15wso-pedals"),
    ("LASER\nARM", "tip-f15wso-laser"),
    ("SET 1\nFAIL", "tip-f15wso-tews-fail"),
];

/// The tooltip id of one of the back seat's legends that the game doesn't drive.
pub fn tip_of(elem: Elem) -> Option<&'static str> {
    let Elem::Label(text, ..) = elem else { return None };
    TIPS.iter().find(|(t, _)| *t == text).map(|(_, id)| *id)
}

impl PanelLayout {
    /// The back seat's panel, its up-front control and its consoles' game controls (the module
    /// doc).
    pub fn f15e_wso() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let (ux, uy, uw) = UFC_SCREEN;
        let ded = rect(ux, uy, uw, ufc_height(uw));
        ufc(&mut items, ded);
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        let label = |text, (fg, bg): (u8, u8)| Elem::Label(text, fg, bg);

        // The light strip under the glare shield: two rows of fourteen, the master caution
        // one tall light in the fifth column. The game's lights where it has them, the rest
        // unlit legends.
        let mc = Some(E::Action(Action::MasterCaution));
        let cell = |col: usize, row: usize| {
            rect(
                STRIP_X + STRIP_PITCH * col as f32,
                STRIP_Y + STRIP_ROW * row as f32,
                STRIP_PITCH - 1.5,
                STRIP_ROW - 1.0,
            )
        };
        let strip: [[Elem; 2]; 13] = [
            [Elem::Lamp(Fire, Some("ENG FIRE\nLEFT")), Elem::Lamp(Trak, Some("AI"))],
            [Elem::Lamp(Fire, Some("ENG FIRE\nRIGHT")), Elem::Lamp(Rad, Some("SAM"))],
            [label("CANOPY\nUNLOCKED", WARN), label("OBST", WARN)],
            [label("LOW ALT", WARN), label("TF FAIL", WARN)],
            [Elem::Lamp(Eng, Some("ENGINE")), Elem::Lamp(Av, Some("AV BIT"))],
            [label("HYD", CAUTION), label("L GEN", CAUTION)],
            [Elem::Lamp(Fc, Some("FLT\nCONTR")), label("R GEN", CAUTION)],
            [Elem::Lamp(LowFuel, Some("FUEL\nLOW")), label("EMIS LMT", CAUTION)],
            [label("MASTER\nARM", ADVISORY), label("NUCLEAR", ADVISORY)],
            [Elem::Lamp(Auto, Some("A/P")), label("UNARMED\nNO ATF", ADVISORY)],
            [label("PROGRAM", ADVISORY), Elem::Lamp(ChaffAct, Some("CHAFF"))],
            [label("MINIMUM", ADVISORY), Elem::Lamp(FlareAct, Some("FLARE"))],
            [label("DISPLAY\nFLOW LOW", ADVISORY), label("OXYGEN", ADVISORY)],
        ];
        for (k, pair) in strip.into_iter().enumerate() {
            // (The master caution in column 4.)
            let col = if k < 4 { k } else { k + 1 };
            for (row, elem) in pair.into_iter().enumerate() {
                put(elem, cell(col, row), None, false);
            }
        }
        let r = cell(4, 0);
        put(
            Elem::Lamp(Mw, Some("MASTER\nCAUTION")),
            rect(r.x, r.y, r.w, 2.0 * STRIP_ROW - 1.0),
            mc,
            false,
        );

        // The standby row under the MPDs: the master mode lights left, then the cabin pressure
        // altitude indicator, the airspeed indicator,
        // the attitude indicator (`adi`), the altimeter, the fuel quantity and the clock; the
        // vertical velocity indicator under the attitude indicator.
        for (k, elem) in [
            Elem::Lamp(Air, Some("A/A")),
            Elem::Lamp(Gnd, Some("A/G")),
            Elem::Lamp(Nav, Some("NAV")),
            label("INST", ADVISORY),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(-190.0, 130.0 + 11.0 * k as f32, 18.0, 10.0), None, false);
        }
        let dial = |d: f32, x: f32| rect(x - d / 2.0, STBY_Y - d / 2.0, d, d);
        put(Elem::Dial(Dial::Airspeed), dial(48.0, -60.0), None, true);
        put(Elem::Dial(Dial::Altimeter), dial(48.0, 58.0), None, true);
        // (His fuel quantity is the round 3-inch one: the internal fuel's pointer, the total.)
        put(Elem::Dial(Dial::Fuel), dial(50.0, 119.0), None, true);
        put(Elem::Dial(Dial::CabinAlt), dial(46.0, -118.0), None, true);
        put(Elem::Dial(Dial::Clock), dial(46.0, 172.0), None, true);
        put(Elem::Dial(Dial::Climb), rect(-24.0, 186.0, 48.0, 48.0), None, true);
        // The emergency brake / steering handle's and the rudder pedal adjustment's placards
        // under the vertical velocity indicator (the handles modelled under them).
        put(label("EMERG BK\nSTEER", LEGEND), rect(-66.0, 242.0, 34.0, 11.0), None, false);
        put(Elem::Hazard, rect(-66.0, 254.0, 34.0, 8.0), None, false);
        put(label("RUD PED\nADJ", LEGEND), rect(32.0, 242.0, 34.0, 11.0), None, false);

        // Under the left MPCD (on the panel's side): the emergency gear handle's stripes beside
        // the hook switch (modelled), the flap lights (in transition, deployed), the gear
        // placard and the gear lights.
        put(Elem::Hazard, rect(-382.0, 112.0, 40.0, 16.0), None, false);
        put(label("FLAP\nTRANS", CAUTION), rect(-318.0, 140.0, 22.0, 10.0), None, false);
        put(Elem::Lamp(Flaps, Some("FLAP")), rect(-318.0, 151.0, 22.0, 10.0), None, false);
        put(
            label("CAUTION: DO NOT LOWER\nGEAR ABOVE 300 KNOTS", PLACARD),
            rect(-372.0, 196.0, 110.0, 12.0),
            None,
            false,
        );
        put(Elem::GearLights, rect(-256.0, 192.0, 34.0, 28.0), None, false);

        // The UFC's radios' volume knobs either side of the keypad's top row (the game's
        // volume).
        let vol = Some(E::Action(Action::Volume));
        let pad = ded.y + ded.h + 10.0;
        put(label("VOL", LEGEND), rect(ux - 30.0, pad + 1.0, 18.0, 18.0), vol, true);
        put(label("VOL", LEGEND), rect(ux + uw + 6.0, pad + 1.0, 18.0, 18.0), vol, true);

        // The right console (layout x from `CONSOLE_REGION` outboard, y aft from its front):
        // the TEWS panel's ICS switch (the jammer), its set fail lights, the countermeasures
        // dispenser's chaff and flare switches; the game's menu at its back.
        let rc = |x: f32, y: f32, w: f32, h: f32| rect(CONSOLE_REGION + x, y, w, h);
        put(
            Elem::Lamp(Ecm, Some("ICS")),
            rc(20.0, 150.0, 26.0, 14.0),
            Some(E::Action(Action::Ecm)),
            false,
        );
        put(label("SET 1\nFAIL", CAUTION), rc(52.0, 150.0, 20.0, 12.0), None, false);
        put(Elem::Lamp(Jam, Some("JAM")), rc(52.0, 166.0, 20.0, 12.0), None, false);
        put(
            label("CHAFF", KEY),
            rc(96.0, 150.0, 26.0, 14.0),
            Some(E::Action(Action::Chaff)),
            false,
        );
        put(
            label("FLARE", KEY),
            rc(126.0, 150.0, 26.0, 14.0),
            Some(E::Action(Action::Flare)),
            false,
        );
        put(label("MENU", KEY), rc(110.0, 440.0, 30.0, 14.0), Some(E::Action(Action::Menu)), false);
        // The left console (layout x from -`CONSOLE_REGION` outboard, mirrored: x grows
        // outboard): the targeting pod's power and the laser arm switch ahead of the
        // countermeasures panel.
        let lc = |x: f32, y: f32, w: f32, h: f32| rect(-CONSOLE_REGION - x - w, y, w, h);
        let flir = Some(E::Action(Action::Flir));
        put(label("TGT\nFLIR", KEY), lc(24.0, 300.0, 26.0, 14.0), flir, false);
        put(label("LASER\nARM", LEGEND), lc(24.0, 318.0, 26.0, 12.0), None, false);

        let unit = |side, screen| MfdUnit { side, screen, osbs: true };
        let mpcd_y = -MPCD / 2.0 + MPCD_DROP;
        Self {
            style: PanelStyle::F15eWso,
            items,
            adi: rect(-27.0, STBY_Y - 27.0, 54.0, 54.0),
            mfds: vec![
                unit(MfdSide::Third, rect(-MPCD_IN - MPCD, mpcd_y, MPCD, MPCD)),
                unit(MfdSide::Left, rect(-MPD_IN - MPD, -MPD / 2.0, MPD, MPD)),
                unit(MfdSide::Right, rect(MPD_IN, -MPD / 2.0, MPD, MPD)),
                unit(MfdSide::Fourth, rect(MPCD_IN, mpcd_y, MPCD, MPCD)),
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(ded),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing overlaps; each item is on one plane of the cockpit (the main panel's flat middle
    /// or a side, the UFC's plate, a console).
    #[test]
    fn layout_is_tidy() {
        let l = PanelLayout::f15e_wso();
        let mut rects: Vec<PxRect> = l.items.iter().map(|p| p.rect).collect();
        rects.push(l.adi);
        rects.extend(l.ded);
        for m in &l.mfds {
            rects.push(m.screen);
            rects.extend(l.osbs(m).into_iter().map(|(_, r)| r));
        }
        let overlaps = |a: &PxRect, b: &PxRect| {
            a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
        };
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(!overlaps(a, b), "{a:?} overlaps {b:?}");
            }
        }
        let zone = |x: f32| {
            if x.abs() >= CONSOLE_REGION {
                3
            } else if x >= UFC_REGION {
                2
            } else if x.abs() > WING {
                1
            } else {
                0
            }
        };
        for r in &rects {
            assert_eq!(zone(r.x), zone(r.x + r.w), "{r:?} straddles two planes");
        }
        // The MPCDs outboard of the MPDs and lower; every display has its twenty buttons.
        let (third, fourth) = (l.mfds[0].screen, l.mfds[3].screen);
        assert!(third.y > l.mfds[1].screen.y && fourth.x > l.mfds[2].screen.x);
        assert!(l.mfds.iter().all(|m| l.osbs(m).len() == 20));
    }

    /// Every unlit legend has its tooltip.
    #[test]
    fn legends_have_tips() {
        for p in PanelLayout::f15e_wso().items {
            if matches!(p.elem, Elem::Label(..)) && p.cap.is_none() {
                assert!(tip_of(p.elem).is_some(), "{:?}", p.elem);
            }
        }
    }
}
