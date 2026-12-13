//! The F-35C Lightning II's instrument panel (`PanelStyle::F35c`), laid out in millimetres (x
//! right of the centre line, y down from the panoramic display's bottom edge), life size, after
//! the user's photographs of the cockpit and its trainers (`tools/models/build_cockpit_f35c.py`):
//! - The panoramic cockpit display (the `pcd`, 508 x 215.5 mm, its canvas' shape): one
//!   touchscreen across the panel under the glare shield's hood, its portals and its top bar
//!   (`crate::f35`).
//! - The centre column under it: the HMD and MFD brightness panel (NIGHT/OFF/AUTO/DAY knobs,
//!   VIDEO BRT and CONT rockers), the armament panel (the A, B and C/BUR knobs, MASTER ARM) left
//!   of the square standby flight display (the `adi`, drawn by `f35::isfd`, ALIGN and BRT
//!   under it), the communication/display controller's keys below them.
//! - The left panel (x < -150): HOOK/STOVL over the landing gear panel (JETTISON on its
//!   stripes, the gear handle (modelled) with its lights, REMAINING BRK APPL, PARKING BRAKE,
//!   EMER GEAR EXTENSION, LAND/TAXI LIGHTS, FLAPS at its bottom).
//! - The right panel (x > 150): AUTO RECOVERY on its stripes, AIRCRAFT ZEROIZE, FTA and the
//!   backup battery switch, MASTER CAUTION, the bay doors, NVG (the helmet's night camera), HMD
//!   (the helmet display's mode).

use super::layout::{Effect, Elem, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::input::Action;
use crate::panel::LampId;

/// White legends on black keys; unlit legends of the lights the game doesn't drive (amber).
const KEY: (u8, u8) = (15, 5);
const CAUTION: (u8, u8) = (16, 43);
/// The panoramic display: its canvas' shape (`f35::pcd::TEXELS`) 508 mm wide.
pub const PCD_W: f32 = 508.0;
pub const PCD_H: f32 = PCD_W * crate::f35::pcd::TEXELS.1 as f32 / crate::f35::pcd::TEXELS.0 as f32;

impl PanelLayout {
    pub fn f35c() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>| {
            items.push(Placed { elem, rect, cap, round: false })
        };
        let key = |label| Elem::Label(label, KEY.0, KEY.1);
        // The centre column: the brightness panel's legends over the HMD and MFD knobs.
        put(Elem::Label("HMD", 47, 5), rect(-64.0, 30.0, 30.0, 9.0), None);
        put(Elem::Label("MFD", 47, 5), rect(34.0, 30.0, 30.0, 9.0), None);
        // The armament panel left of the standby display.
        put(Elem::Label("MASTER\nARM", 47, 5), rect(-40.0, 52.0, 32.0, 14.0), None);
        put(Elem::Label("C/BUR", 47, 5), rect(-76.0, 84.0, 28.0, 9.0), None);
        let adi = rect(4.0, 44.0, 64.0, 64.0);
        put(Elem::Label("ALIGN", 47, 5), rect(8.0, 112.0, 24.0, 9.0), None);
        put(Elem::Label("BRT", 47, 5), rect(40.0, 112.0, 24.0, 9.0), None);
        // The communication/display controller's keys (three rows of four; its MENU key the
        // game's flight menu, the others not wired).
        const CDC: [&str; 12] = ["MENU", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "ENT"];
        for (k, label) in CDC.into_iter().enumerate() {
            let r = rect(-74.0 + 24.0 * (k % 4) as f32, 132.0 + 18.0 * (k / 4) as f32, 20.0, 14.0);
            put(key(label), r, (k == 0).then_some(E::Action(Action::Menu)));
        }
        // The left panel: HOOK/STOVL, JETTISON on its stripes, the gear lights (the handle
        // modelled beside them), the brakes, the emergency gear extension, the lights.
        // (Each column's controls on its middle: the outer one's at -235, the inner one's at
        // -178; the builder's plates.)
        put(key("HOOK\nSTOVL"), rect(-250.0, 24.0, 30.0, 16.0), None);
        put(Elem::Hazard, rect(-255.0, 50.0, 40.0, 36.0), None);
        put(
            Elem::Label("JETTISON", 47, 5),
            rect(-255.0, 90.0, 40.0, 10.0),
            Some(E::Action(Action::EmergencyJettison)),
        );
        put(Elem::GearLights, rect(-193.0, 50.0, 30.0, 30.0), None);
        put(Elem::Label("REMAINING\nBRK APPL", 47, 5), rect(-257.0, 110.0, 44.0, 14.0), None);
        put(
            Elem::Lamp(Brake, Some("PARKING\nBRAKE")),
            rect(-257.0, 130.0, 44.0, 14.0),
            Some(E::Action(Action::Brakes)),
        );
        // At the gear panel's bottom. (The real jet's flaps follow its flight control laws:
        // the game's are the pilot's, here, lit while they are down.)
        put(
            Elem::Lamp(Flaps, Some("FLAPS")),
            rect(-193.0, 174.0, 30.0, 16.0),
            Some(E::Action(Action::Flaps)),
        );
        put(
            Elem::Label("EMER GEAR\nEXTENSION", CAUTION.0, CAUTION.1),
            rect(-198.0, 110.0, 40.0, 14.0),
            None,
        );
        put(Elem::Label("LAND/TAXI\nLIGHTS", 47, 5), rect(-198.0, 130.0, 40.0, 14.0), None);
        // The right panel: AUTO RECOVERY's red handle on its stripes, MASTER CAUTION, the
        // zeroize knob, FTA and the backup battery.
        // (Each column's controls on its middle: the inner one's at 181, the outer one's at 238.)
        put(Elem::Hazard, rect(161.0, 24.0, 40.0, 40.0), None);
        put(Elem::Label("AUTO\nRECOVERY", 47, 5), rect(161.0, 68.0, 40.0, 14.0), None);
        put(
            Elem::Lamp(Mw, Some("MASTER\nCAUTION")),
            rect(218.0, 24.0, 40.0, 16.0),
            Some(E::Action(Action::MasterCaution)),
        );
        put(Elem::Label("AIRCRAFT\nZEROIZE", 47, 5), rect(218.0, 46.0, 40.0, 14.0), None);
        put(Elem::Label("FTA", 47, 5), rect(216.0, 90.0, 18.0, 10.0), None);
        put(Elem::Label("B/U\nBATT", 47, 5), rect(240.0, 90.0, 18.0, 14.0), None);
        put(
            Elem::Lamp(Bay, None),
            rect(161.0, 88.0, 40.0, 14.0),
            Some(E::Action(Action::BayDoors)),
        );
        // The helmet's night vision camera, then its display (on, auto, off).
        put(key("NVG"), rect(161.0, 105.0, 40.0, 12.0), Some(E::Action(Action::Nvg)));
        put(
            Elem::Lamp(Hmd, None),
            rect(161.0, 120.0, 40.0, 12.0),
            Some(E::Action(Action::HmdMode)),
        );
        Self {
            style: PanelStyle::F35c,
            items,
            adi,
            mfds: Vec::new(),
            rwr: None,
            hsi: None,
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: Some(rect(-PCD_W / 2.0, -PCD_H, PCD_W, PCD_H)),
            aux: None,
        }
    }
}
