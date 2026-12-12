//! The F-111F's instrument panel (`PanelStyle::F111`, the pilot's seat; `PanelStyle::F111Wso`,
//! the weapon systems officer's), after the upgraded (AMP) panel with its two F-16 displays. One
//! wide panel across both side-by-side seats, laid out in millimetres from the cabin's centre
//! line (x right, y down from the panel's middle height), life size
//! (`tools/models/build_cockpit_f111.py`):
//! - The pilot's side (x < -150, his centre line at x -360): the attitude indicator's ball
//!   (`adi`) with the HSI (`hsi`) under it; left of the ball the airspeed / Mach indicator's
//!   vertical tapes (`Dial::SpeedTapes`), right of it the altitude / vertical velocity
//!   indicator's (`Dial::AltTapes`); right of those the engine instruments, a column for each
//!   engine (the left engine's on the left: RPM, turbine temperature, nozzle from the top) over
//!   the oil pressure and the fuel quantity; left of the tapes the clock and the accelerometer.
//!   Over them the master caution and the threat lights, the fire and damage lights; under the
//!   HSI the caution lights. Low on the left the gear lights with FLAPS, BRAKE and AUTO (the
//!   gear handle and the target buttons there are modelled).
//! - The centre: top left the terrain following radar's round scope (`tfr`) with the round
//!   radar warning scope (`rwr`) right of it, the left MFD under the terrain scope (right of the
//!   engine instruments); right of the warning scope the up-front controls (the data entry
//!   display over two rows of six caps: the HUD modes, LOCK, DCLT, NVG; ILS, MENU, VOL, TIME,
//!   STPT, ORD), under them the thrust readout, the EMV gauge, the countermeasures and the
//!   jammers.
//! - The weapon systems officer's side (x > 240, his centre line at x 360): the large attack
//!   radar / targeting display (the third MFD) in its hood, the right MFD under it; right of
//!   that his keys (WPN SEL, the red REL, LOCK, UNLK, NEAR; FLIR, STPT, MENU, VOL).
//!
//! Both cockpits have the whole panel, live: from either seat the other's instruments,
//! displays and controls work as in his own.
//!
//! No BAY cap: the Pave Tack's cradle fills the bay, the stores hang under the wings.

use super::layout::{Dial, Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::input::Action;
use crate::mfd::MfdSide;
use crate::panel::{LampId, LedId};

/// Black on grey keys (as the F-16's); the weapon systems officer's own MENU, VOL and STPT
/// white on dark (his own faces of the atlas, larger than the pilot's).
const KEY: (u8, u8) = (5, 14);
const WSO_KEY: (u8, u8) = (47, 38);
/// The vertical tape instruments' faces.
const TAPES: (f32, f32) = (46.0, 110.0);
/// An F-16 display's screen: the HIRES canvas' shape, 130 mm wide.
const MFD_W: f32 = 130.0;
/// The large display's: 200 mm wide.
const LARGE_W: f32 = 200.0;

impl PanelLayout {
    fn f111_panel(style: PanelStyle) -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // --- the pilot's side
        // Over his instruments: the master caution and the threat lights, the fire and damage
        // lights over the engine instruments.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-404.0, -232.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-356.0, -232.0, 28.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-404.0, -212.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-380.0, -212.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-356.0, -212.0, 28.0, 11.0), None, false);
        put(Elem::Lamp(Fire, Some("ENG\nFIRE")), rect(-252.0, -238.0, 30.0, 14.0), None, false);
        put(Elem::Lamp(Eng, Some("ENGINE")), rect(-218.0, -238.0, 40.0, 14.0), None, false);
        put(Elem::Lamp(Fc, Some("FLCS")), rect(-252.0, -221.0, 26.0, 11.0), None, false);
        put(Elem::Lamp(Jam, None), rect(-223.0, -221.0, 21.0, 11.0), None, false);
        put(Elem::Lamp(Av, None), rect(-199.0, -221.0, 21.0, 11.0), None, false);
        // The tape instruments either side of the ball, the clock and the accelerometer left
        // of them.
        put(Elem::Dial(Dial::SpeedTapes), rect(-458.0, -163.0, TAPES.0, TAPES.1), None, false);
        put(Elem::Dial(Dial::AltTapes), rect(-308.0, -163.0, TAPES.0, TAPES.1), None, false);
        put(Elem::Dial(Dial::Clock), rect(-518.0, -162.0, 48.0, 48.0), None, true);
        put(Elem::Dial(Dial::GMeter), rect(-518.0, -106.0, 48.0, 48.0), None, true);
        // The engine instruments: a column for each engine, the oil pressure and the fuel
        // quantity under them.
        for engine in 0..2u8 {
            for (row, dial) in [Dial::EngRpm(engine), Dial::EngTbt(engine), Dial::EngNozzle(engine)]
                .into_iter()
                .enumerate()
            {
                let r = rect(-252.0 + 48.0 * engine as f32, -202.0 + 48.0 * row as f32, 44.0, 44.0);
                put(Elem::Dial(dial), r, None, true);
            }
        }
        put(Elem::Dial(Dial::Oil), rect(-252.0, -58.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::Fuel), rect(-204.0, -58.0, 44.0, 44.0), None, true);
        // Under the HSI: the caution lights.
        for (k, elem) in [
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Bd, None),
            Elem::Lamp(Blank, None),
            Elem::Label("ELEC\nSYS", 16, 43),
            Elem::Label("HYD\nPRESS", 16, 43),
            Elem::Label("OXY\nLOW", 16, 43),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(-412.0 + 35.0 * (k % 3) as f32, 42.0 + 17.0 * (k / 3) as f32, 32.0, 14.0);
            put(elem, r, None, false);
        }
        put(Elem::Lamp(LowFuel, Some("LOW\nFUEL")), rect(-300.0, 42.0, 30.0, 14.0), None, false);
        // Low on the left: the gear lights over FLAPS, BRAKE and AUTO (the gear handle beside
        // them and the target buttons under them are the model's).
        put(Elem::GearLights, rect(-640.0, -86.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes), (Auto, Action::Autopilot)]
                .into_iter()
                .enumerate()
        {
            let r = rect(-639.0, -44.0 + 18.0 * k as f32, 38.0, 14.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        // --- the centre: the up-front controls right of the radar warning scope
        let caps = [
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (Elem::Lamp(Air, None), Some(E::HudMode(1))),
            (Elem::Lamp(Gnd, None), Some(E::HudMode(2))),
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (Elem::Label("DCLT", KEY.0, KEY.1), Some(E::Action(Action::HudDeclutter))),
            (Elem::Label("NVG", KEY.0, KEY.1), Some(E::Action(Action::Nvg))),
            (Elem::Label("ILS", KEY.0, KEY.1), Some(E::Action(Action::Ils))),
            (Elem::Label("MENU", KEY.0, KEY.1), Some(E::Action(Action::Menu))),
            (Elem::Label("VOL", KEY.0, KEY.1), Some(E::Action(Action::Volume))),
            (Elem::Label("TIME", KEY.0, KEY.1), Some(E::TimeToggle)),
            (Elem::Label("STPT", KEY.0, KEY.1), Some(E::Action(Action::SelectWaypoint))),
            (Elem::Label("ORD", KEY.0, KEY.1), Some(E::Action(Action::MissionOrders))),
        ];
        for (k, (elem, cap)) in caps.into_iter().enumerate() {
            let r = rect(90.0 + 24.0 * (k % 6) as f32, -196.0 + 15.0 * (k / 6) as f32, 20.0, 12.0);
            put(elem, r, cap, false);
        }
        // Under them: thrust, the EMV gauge, the countermeasures and the jammers.
        put(Elem::Led(LedId::Thrust), rect(90.0, -160.0, 30.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(124.0, -160.0, 34.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(40.0, -132.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(62.0, -132.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(148.0, -132.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(170.0, -132.0, 18.0, 13.0), None, false);
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = -110.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(40.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(73.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(96.0, y, 16.0, 13.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(124.0 + 38.0 * k as f32, -110.0, 34.0, 13.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        // --- the weapon systems officer's side: his keys right of the lower display, the
        // release under a red legend.
        let keys = [
            ("WPN\nSEL", KEY, Action::SelectWeapon),
            ("REL", (15, 54), Action::FireWeapon),
            ("LOCK", KEY, Action::LockCursor),
            ("UNLK", KEY, Action::ClearTarget),
            ("NEAR", KEY, Action::NearestTarget),
        ];
        for (k, (label, colours, action)) in keys.into_iter().enumerate() {
            let r = rect(460.0 + 44.0 * k as f32, -24.0, 40.0, 22.0);
            put(Elem::Label(label, colours.0, colours.1), r, Some(E::Action(action)), false);
        }
        for (k, (label, colours, action)) in [
            ("FLIR", KEY, Action::Flir),
            ("STPT", WSO_KEY, Action::SelectWaypoint),
            ("MENU", WSO_KEY, Action::Menu),
            ("VOL", WSO_KEY, Action::Volume),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(460.0 + 44.0 * k as f32, 6.0, 40.0, 16.0);
            put(Elem::Label(label, colours.0, colours.1), r, Some(E::Action(action)), false);
        }

        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let ded = super::layout::DED_CANVAS;
        let unit = |side, screen| MfdUnit { side, screen, osbs: true };
        Self {
            style,
            items,
            adi: rect(-402.0, -150.0, 84.0, 84.0),
            mfds: vec![
                unit(MfdSide::Left, rect(-119.0, -98.0, MFD_W, MFD_W * hires)),
                unit(MfdSide::Right, rect(360.0 - MFD_W / 2.0, 4.0, MFD_W, MFD_W * hires)),
                unit(MfdSide::Third, rect(360.0 - LARGE_W / 2.0, -216.0, LARGE_W, LARGE_W * hires)),
            ],
            rwr: Some(rect(-14.0, -232.0, 84.0, 84.0)),
            hsi: Some(rect(-398.0, -52.0, 76.0, 76.0)),
            tfr: Some(rect(-136.0, -237.0, 100.0, 100.0)),
            ded: Some(rect(114.0, -238.0, 92.0, 92.0 * ded.1 as f32 / ded.0 as f32)),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The F-111F's pilot's cockpit (see the module).
    pub fn f111() -> Self {
        Self::f111_panel(PanelStyle::F111)
    }

    /// The F-111F's weapon systems officer's cockpit (see the module).
    pub fn f111_wso() -> Self {
        Self::f111_panel(PanelStyle::F111Wso)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both seats have the whole panel, and nothing of the Tornado's two that works is lost:
    /// every lamp, readout and gauge, every cap's effect.
    #[test]
    fn nothing_of_the_tornado_is_lost() {
        let lamps = |l: &PanelLayout| -> Vec<LampId> {
            l.items
                .iter()
                .filter_map(|p| if let Elem::Lamp(id, _) = p.elem { Some(id) } else { None })
                .collect()
        };
        let leds = |l: &PanelLayout| -> Vec<LedId> {
            l.items
                .iter()
                .filter_map(|p| if let Elem::Led(id) = p.elem { Some(id) } else { None })
                .collect()
        };
        let caps =
            |l: &PanelLayout| -> Vec<Effect> { l.items.iter().filter_map(|p| p.cap).collect() };
        for l in [PanelLayout::f111(), PanelLayout::f111_wso()] {
            for old in [PanelLayout::tornado(), PanelLayout::tornado_wso()] {
                for id in lamps(&old) {
                    assert!(lamps(&l).contains(&id), "{:?}: no {id:?} lamp", l.style);
                }
                for id in leds(&old) {
                    assert!(leds(&l).contains(&id), "{:?}: no {id:?} readout", l.style);
                }
                for e in caps(&old) {
                    assert!(caps(&l).contains(&e), "{:?}: no {e:?} cap", l.style);
                }
            }
            assert!(l.items.iter().any(|p| p.elem == Elem::Gauge));
            assert!(l.items.iter().any(|p| p.elem == Elem::GearLights));
            // The three displays, the scopes.
            assert_eq!(l.mfds.len(), l.style.mfd_count());
            assert!(l.tfr.is_some() && l.rwr.is_some() && l.hsi.is_some() && l.ded.is_some());
        }
    }

    /// The pilot's instruments stand round his seat's line, the large display and the MFD under
    /// it on the weapon systems officer's; the whole panel inside the cabin.
    #[test]
    fn each_seat_has_its_block() {
        let l = PanelLayout::f111();
        let mid = |r: &PxRect| r.x + r.w / 2.0;
        assert_eq!(mid(&l.adi), -360.0);
        assert_eq!(mid(&l.hsi.unwrap()), -360.0);
        for side in [MfdSide::Right, MfdSide::Third] {
            let m = l.mfds.iter().find(|m| m.side == side).unwrap();
            assert_eq!(mid(&m.screen), 360.0, "{side:?}");
        }
        let third = l.mfds.iter().find(|m| m.side == MfdSide::Third).unwrap().screen;
        let right = l.mfds.iter().find(|m| m.side == MfdSide::Right).unwrap().screen;
        assert!(third.y + third.h < right.y && third.w > right.w);
        let (tfr, rwr) = (l.tfr.unwrap(), l.rwr.unwrap());
        assert!(tfr.x + tfr.w < rwr.x && tfr.w > rwr.w);
        for p in &l.items {
            assert!(p.rect.x > -700.0 && p.rect.x + p.rect.w < 700.0, "{:?}", p.elem);
            assert!(p.rect.y > -250.0 && p.rect.y + p.rect.h < 200.0, "{:?}", p.elem);
        }
    }
}
