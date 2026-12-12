//! The Rafale C's instrument panel (`PanelStyle::Rafale`), laid out in millimetres on the
//! contributed cockpit model's panel (`tools/models/build_cockpit_rafale.py`): x right of the
//! centre line, y down the panel from the glare shield's lip (the plane of the side wings'
//! faces, leaning back 16.7 degrees), each face then stood on the model's surface under it.
//! - The head-level display (the third MFD) under the HUD: its lens in the hood of the centre
//!   column (the screen is the lens itself, `build_cockpit_rafale.py`; its picture collimated
//!   through it, `model`), the rectangle round it its canvas's shape (`rafale::pages::HLD_UNITS`),
//!   and the two lateral touch displays either side of it (the left and right MFDs) filling the
//!   model's glasses (their canvases' shape, `rafale::pages::LATERAL_UNITS`: the MFD page in the
//!   middle, the touch tabs above and below it); none has bezel buttons (touch screens).
//! - The left wing: the brakes and flaps caps where the model has its SPOILER lamps, MENU
//!   (the flight menu), the small touch MENU screen (the `lmpd`, portrait) over the autopilot
//!   display (the `rmpd`, touched too), JETTISON on its stripes, the gear lights by the gear handle.
//! - The right wing: the standby attitude display (the `adi`, square) and the fuel display under
//!   it (the `aux`).
//! - Over each lateral display, three lamps on the glare shield's face: MASTER CAUTION,
//!   FIRE and FUEL on the left, LOCK, ENGINE and the night vision goggles on the right.

use super::layout::{Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::input::Action;
use crate::mfd::MfdSide;
use crate::panel::LampId;

/// White legends on black keys.
const KEY: (u8, u8) = (15, 5);

/// A lateral display's screen: `LD_W` wide, its canvas's shape, centred on (cx, cy).
fn lateral_screen(cx: f32, cy: f32) -> PxRect {
    let u = crate::rafale::pages::LATERAL_UNITS;
    let h = LD_W * u.y / u.x;
    rect(cx - LD_W / 2.0, cy - h / 2.0, LD_W, h)
}

/// The lateral displays' glass (the left one's middle and width, 100.8 x 107.5 mm in the model;
/// the right one's mirrors it), the
/// head-level display's lens (138 mm across at its top, 84.5 mm above the origin, narrowing to
/// 112 at its bottom, 78 mm below it).
const LD_MIDDLE: (f32, f32) = (-139.1, 7.15);
const LD_W: f32 = 100.8;
const HLD_MIDDLE: (f32, f32) = (0.0, -3.25);
const HLD_W: f32 = 138.0;
/// The glare shield's lamps over each lateral display: their middles across, their top.
const LAMPS_X: [f32; 3] = [-161.0, -143.5, -125.5];
const LAMPS_Y: f32 = -77.0;

/// The head-level display's screen: `HLD_W` wide, its canvas' shape.
fn hld_screen() -> PxRect {
    let u = crate::rafale::pages::HLD_UNITS;
    let h = HLD_W * u.y / u.x;
    rect(HLD_MIDDLE.0 - HLD_W / 2.0, HLD_MIDDLE.1 - h / 2.0, HLD_W, h)
}

impl PanelLayout {
    pub fn rafale() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>| {
            items.push(Placed { elem, rect, cap, round: false })
        };
        let lamp = |x: f32| rect(x - 7.5, LAMPS_Y, 15.0, 14.0);
        // The glare shield's lamps.
        put(
            Elem::Lamp(Mw, Some("MASTER\nCAUTION")),
            lamp(LAMPS_X[0]),
            Some(E::Action(Action::MasterCaution)),
        );
        put(Elem::Lamp(Fire, Some("FIRE")), lamp(LAMPS_X[1]), None);
        put(Elem::Lamp(LowFuel, Some("FUEL")), lamp(LAMPS_X[2]), None);
        put(Elem::Lamp(Lock, Some("LOCK")), lamp(-LAMPS_X[2]), None);
        put(Elem::Lamp(Eng, Some("ENG")), lamp(-LAMPS_X[1]), None);
        put(Elem::Label("NVG", KEY.0, KEY.1), lamp(-LAMPS_X[0]), Some(E::Action(Action::Nvg)));
        // The left wing: the brakes and flaps where the model's SPOILER lamps are.
        put(
            Elem::Lamp(Brake, Some("BRAKE")),
            rect(-229.25, -16.75, 16.0, 11.0),
            Some(E::Action(Action::Brakes)),
        );
        put(
            Elem::Lamp(Flaps, Some("FLAPS")),
            rect(-229.25, -4.25, 16.0, 11.0),
            Some(E::Action(Action::Flaps)),
        );
        // MENU (the flight menu) over the touch MENU screen, in place of a knob.
        put(
            Elem::Label("MENU", KEY.0, KEY.1),
            rect(-235.0, 55.0, 26.0, 12.0),
            Some(E::Action(Action::Menu)),
        );
        // JETTISON on its stripes (in place of the model's yellow pushbutton), the gear lights
        // in the model's GEAR lamp beside the gear handle (modelled).
        put(Elem::Hazard, rect(-258.0, 229.0, 34.0, 32.0), None);
        put(
            Elem::Label("JETTISON", 47, 5),
            rect(-262.0, 263.0, 42.0, 10.0),
            Some(E::Action(Action::EmergencyJettison)),
        );
        put(Elem::GearLights, rect(-265.0, 288.5, 20.0, 15.0), None);
        let lmpd = rect(-280.25, 76.25, 45.0, 60.0);
        let rmpd = rect(-296.75, 157.9, 67.0, 50.25);
        // The right wing: the standby attitude display (the target functions are the touch
        // menu's keys).
        let adi = rect(219.5, 97.75, 61.0, 61.0);
        // The fuel display in the recess under it (its glass).
        let aux = rect(233.4, 199.6, 73.8, 64.5);
        let screen = |side, (cx, cy): (f32, f32)| MfdUnit {
            side,
            screen: lateral_screen(cx, cy),
            osbs: false,
        };
        Self {
            style: PanelStyle::Rafale,
            items,
            adi,
            mfds: vec![
                screen(MfdSide::Left, LD_MIDDLE),
                screen(MfdSide::Right, (-LD_MIDDLE.0, LD_MIDDLE.1)),
                MfdUnit { side: MfdSide::Third, screen: hld_screen(), osbs: false },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: None,
            lmpd: Some(lmpd),
            rmpd: Some(rmpd),
            a6: None,
            f14: None,
            pcd: None,
            aux: Some(aux),
        }
    }
}
