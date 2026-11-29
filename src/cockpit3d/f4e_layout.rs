//! The F-4E Phantom II's instrument panels (`PanelStyle::F4e`, the pilot's front cockpit;
//! `PanelStyle::F4eWso`, the weapon systems officer's rear one), analog, after the real ones,
//! laid out in millimetres from each panel's centre (x right, y down), life size
//! (`tools/models/build_cockpit_f4e.py`):
//! - The pilot's: the radar scope (no MFD: a tube without bezel buttons showing the left MFD's
//!   formats bare, the radar's air-to-air and ground map pictures and the pod's picture repeated
//!   from the back seat, switched by its keys either side: A/A, MAP, TV; RNG + and -, STBY) top
//!   centre under the lead computing sight's combiner (the HUD glass on the glare shield, its
//!   reticle `hud::lcoss`), the attitude indicator (`adi`) under it and
//!   the HSI (`hsi`) under that; left of them the angle of attack indicator, the airspeed / Mach
//!   indicator, the clock and the accelerometer under the master caution and the threat lights;
//!   right of them the altimeter, the vertical velocity indicator, the radar warning scope
//!   (`rwr`) and the engine instruments (both engines' tachometer, exhaust gas temperature, fuel
//!   flow and nozzle position) under the fire and overheat lights, the oil pressure, the
//!   telelight panel, the countermeasures, the fuel quantity; low on the left the armament
//!   panel (the station lights, master arm, weapon select, the sight's modes) with the gear
//!   lights, FLAPS, BRAKE and AUTO outboard of it (the gear handle beside them is the model's);
//!   the up-front keys between the knees under the HSI.
//! - The weapon systems officer's: his large radar scope (the same tube and keys: the radar,
//!   and the Pave Spike's television picture on TV) top centre; the airspeed indicator, the altimeter, the
//!   attitude indicator and the vertical velocity indicator left of it; the BDHI (`hsi`), the
//!   radar warning scope, the antenna elevation indicator, the accelerometer and the fuel
//!   quantity right of it; under it the master caution and the threat lights, the radar's and
//!   the weapons' keys (NEAR, LOCK, UNLK, WPN SEL, the red REL), the pod's BORE, MENU, VOL,
//!   STPT and TIME; low on the left the countermeasures.
//!
//! Each seat's cockpit has its own panel live; the other seat's is its plate only.

use super::layout::{Dial, Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::avionics::Format;
use crate::input::Action;
use crate::mfd::{MfdCmd, MfdSide};
use crate::panel::{LampId, LedId};

/// Black on grey keys; white legends on the dark lit buttons; amber caution legends.
const KEY: (u8, u8) = (5, 14);
const PUSH: (u8, u8) = (47, 38);
const CAUTION: (u8, u8) = (16, 43);
/// The pilot's radar scope: the HIRES canvas' shape, 120 mm wide; the back seat's 160 mm.
const SCOPE_W: f32 = 120.0;
const WSO_SCOPE_W: f32 = 160.0;
/// The scope's buttons either side of its tube (mm): their size and their pitch down the side.
const SCOPE_KEY: (f32, f32) = (16.0, 13.0);
const SCOPE_KEY_PITCH: f32 = 22.0;

/// A radar scope's buttons, a column either side of its screen `screen` from its top `top`
/// down (no bezel buttons: the formats drawn bare, `PanelStyle::bare_scopes`): left the
/// scope's modes (the radar's air-to-air picture, the ground map, the pod's TV picture), right
/// the range a step out and in (the sensor of interest's, `mfd::soi_zoom`) and the radar's
/// standby.
fn scope_keys(items: &mut Vec<Placed>, screen: PxRect, top: f32) {
    let key = |label| Elem::Label(label, KEY.0, KEY.1);
    let mode = |f| Some(Effect::Mfd(MfdCmd::Format(MfdSide::Left, f)));
    let left = [("A/A", mode(Format::Fcr)), ("MAP", mode(Format::Gm)), ("TV", mode(Format::Tgp))];
    let right = [
        ("RNG\n+", Some(Effect::Action(Action::Zoom))),
        ("RNG\n-", Some(Effect::Action(Action::Unzoom))),
        ("STBY", Some(Effect::Mfd(MfdCmd::RadarStandby))),
    ];
    for (x, column) in [(screen.x - 4.0 - SCOPE_KEY.0, left), (screen.x + screen.w + 4.0, right)] {
        for (k, (label, cap)) in column.into_iter().enumerate() {
            let r = rect(x, top + SCOPE_KEY_PITCH * k as f32, SCOPE_KEY.0, SCOPE_KEY.1);
            items.push(Placed { elem: key(label), rect: r, cap, round: false });
        }
    }
}

impl PanelLayout {
    /// The F-4E pilot's front cockpit (see the module).
    pub fn f4e() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // --- left: the master caution and the threat lights under the glare shield, the angle
        // of attack and airspeed / Mach indicators, the clock and the accelerometer under them
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-300.0, -224.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-252.0, -224.0, 28.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-300.0, -205.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-276.0, -205.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-252.0, -205.0, 28.0, 11.0), None, false);
        put(Elem::Dial(Dial::AoaUnits), rect(-296.0, -186.0, 66.0, 66.0), None, true);
        put(Elem::Dial(Dial::Mach), rect(-178.0, -212.0, 90.0, 90.0), None, true);
        put(Elem::Dial(Dial::Clock), rect(-222.0, -110.0, 54.0, 54.0), None, true);
        put(Elem::Dial(Dial::GMeter), rect(-150.0, -110.0, 58.0, 58.0), None, true);
        // The armament panel low on the left: the station lights, master arm and the weapon
        // keys, the sight's modes (its knobs under them are the model's).
        for (k, label) in
            ["L\nOUTBD", "L\nINBD", "CTR", "R\nINBD", "R\nOUTBD"].into_iter().enumerate()
        {
            let r = rect(-298.0 + 46.0 * k as f32, -36.0, 40.0, 18.0);
            put(Elem::Label(label, PUSH.0, PUSH.1), r, None, false);
        }
        put(Elem::Label("MASTER\nARM", 15, 38), rect(-298.0, -12.0, 40.0, 18.0), None, false);
        let keys = [
            (Elem::Label("WPN\nSEL", KEY.0, KEY.1), Action::SelectWeapon),
            (Elem::Lamp(Lock, None), Action::DesignateTarget),
            (Elem::Label("NEAR", KEY.0, KEY.1), Action::NearestTarget),
            (Elem::Label("UNLK", KEY.0, KEY.1), Action::ClearTarget),
        ];
        for (k, (elem, action)) in keys.into_iter().enumerate() {
            let r = rect(-252.0 + 46.0 * k as f32, -12.0, 40.0, 18.0);
            put(elem, r, Some(E::Action(action)), false);
        }
        for (k, (id, label)) in [(Nav, "NAV"), (Air, "A/A"), (Gnd, "A/G")].into_iter().enumerate() {
            let r = rect(-298.0 + 46.0 * k as f32, 12.0, 40.0, 16.0);
            put(Elem::Lamp(id, Some(label)), r, Some(E::HudMode(k as u8)), false);
        }
        // Outboard of it: the gear lights over FLAPS, BRAKE and AUTO (the gear handle between
        // them and the armament panel is the model's).
        put(Elem::GearLights, rect(-414.0, -30.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes), (Auto, Action::Autopilot)]
                .into_iter()
                .enumerate()
        {
            let r = rect(-413.0, 10.0 + 18.0 * k as f32, 38.0, 14.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        // --- the centre: the keys between the knees under the HSI
        let caps = [
            ("ILS", Action::Ils),
            ("DCLT", Action::HudDeclutter),
            ("NVG", Action::Nvg),
            ("ORD", Action::MissionOrders),
            ("MENU", Action::Menu),
            ("VOL", Action::Volume),
            ("STPT", Action::SelectWaypoint),
        ];
        for (k, (label, action)) in caps.into_iter().enumerate() {
            let r = rect(-70.0 + 36.0 * (k % 4) as f32, 118.0 + 18.0 * (k / 4) as f32, 32.0, 14.0);
            put(Elem::Label(label, KEY.0, KEY.1), r, Some(E::Action(action)), false);
        }
        put(
            Elem::Label("TIME", KEY.0, KEY.1),
            rect(38.0, 136.0, 32.0, 14.0),
            Some(E::TimeToggle),
            false,
        );
        // --- right: the fire and overheat lights, the altimeter, the vertical velocity
        // indicator, the radar warning scope, the engine instruments (the left engine's on the
        // left: tachometer, exhaust gas temperature, fuel flow and nozzle from the top), the oil
        // pressure, the telelight panel, the countermeasures and the fuel quantity
        put(Elem::Lamp(Fire, Some("FIRE")), rect(220.0, -224.0, 34.0, 16.0), None, false);
        put(Elem::Lamp(Eng, Some("ENGINE")), rect(258.0, -224.0, 44.0, 16.0), None, false);
        put(Elem::Dial(Dial::Altimeter), rect(88.0, -212.0, 90.0, 90.0), None, true);
        put(Elem::Dial(Dial::Climb), rect(88.0, -110.0, 66.0, 66.0), None, true);
        for engine in 0..2u8 {
            for (row, dial) in [
                Dial::EngRpm(engine),
                Dial::EngEgt(engine),
                Dial::EngFlow(engine),
                Dial::EngNozzle(engine),
            ]
            .into_iter()
            .enumerate()
            {
                let r = rect(166.0 + 48.0 * engine as f32, -114.0 + 46.0 * row as f32, 44.0, 44.0);
                put(Elem::Dial(dial), r, None, true);
            }
        }
        put(Elem::Dial(Dial::Oil), rect(268.0, -114.0, 44.0, 44.0), None, true);
        for (k, elem) in [
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Bd, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Fc, Some("FLT\nCONT")),
            Elem::Lamp(LowFuel, Some("LOW\nFUEL")),
            Elem::Lamp(Blank, None),
            Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("OXY\nLOW", CAUTION.0, CAUTION.1),
            Elem::Label("GEN\nOUT", CAUTION.0, CAUTION.1),
            Elem::Label("CANOPY", CAUTION.0, CAUTION.1),
            Elem::Label("BLEED\nAIR", CAUTION.0, CAUTION.1),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(268.0 + 34.0 * (k % 3) as f32, -62.0 + 17.0 * (k / 3) as f32, 32.0, 14.0);
            put(elem, r, None, false);
        }
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 12.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, PUSH.0, PUSH.1), rect(268.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(301.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(324.0, y, 16.0, 13.0), None, false);
        }
        put(
            Elem::Lamp(Ecm, None),
            rect(346.0, 12.0, 34.0, 13.0),
            Some(E::Action(Action::Ecm)),
            false,
        );
        put(Elem::Label("EGR\nEAR", 47, 33), rect(268.0, 76.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(290.0, 76.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(376.0, 76.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(398.0, 76.0, 18.0, 13.0), None, false);
        put(Elem::Dial(Dial::FuelQuantity), rect(166.0, 82.0, 92.0, 92.0), None, false);

        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let screen = rect(-SCOPE_W / 2.0, -200.0, SCOPE_W, SCOPE_W * hires);
        scope_keys(&mut items, screen, -196.0);
        Self {
            style: PanelStyle::F4e,
            items,
            adi: rect(-50.0, -86.0, 100.0, 100.0),
            mfds: vec![MfdUnit { side: MfdSide::Left, screen, osbs: false }],
            rwr: Some(rect(214.0, -198.0, 72.0, 72.0)),
            hsi: Some(rect(-42.0, 22.0, 84.0, 84.0)),
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
        }
    }

    /// The F-4E weapon systems officer's rear cockpit (see the module).
    pub fn f4e_wso() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Left of the scope: the airspeed indicator and the altimeter, the attitude indicator
        // and the vertical velocity indicator under them, the clock.
        put(Elem::Dial(Dial::Mach), rect(-262.0, -196.0, 72.0, 72.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(-182.0, -196.0, 72.0, 72.0), None, true);
        put(Elem::Dial(Dial::Climb), rect(-182.0, -116.0, 72.0, 72.0), None, true);
        put(Elem::Dial(Dial::Clock), rect(-262.0, -36.0, 54.0, 54.0), None, true);
        // Right of it: the radar warning scope beside the BDHI, the antenna elevation
        // indicator, the accelerometer and the fuel quantity under them.
        put(Elem::Dial(Dial::AntennaEl), rect(112.0, -116.0, 24.0, 90.0), None, false);
        put(Elem::Dial(Dial::GMeter), rect(146.0, -116.0, 60.0, 60.0), None, true);
        put(Elem::Dial(Dial::FuelQuantity), rect(216.0, -116.0, 80.0, 80.0), None, false);
        // Under the scope: the master caution and the threat lights over the radar's and the
        // weapons' keys (the release red), the pod's and the up-front keys under them.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-100.0, -30.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-52.0, -30.0, 30.0, 16.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-18.0, -30.0, 24.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(10.0, -30.0, 30.0, 16.0), None, false);
        put(Elem::Lamp(Lock, None), rect(44.0, -30.0, 28.0, 16.0), None, false);
        put(Elem::Lamp(Stall, None), rect(76.0, -30.0, 30.0, 16.0), None, false);
        let keys = [
            ("NEAR", KEY, Action::NearestTarget),
            ("LOCK", KEY, Action::LockCursor),
            ("UNLK", KEY, Action::ClearTarget),
            ("WPN\nSEL", KEY, Action::SelectWeapon),
            ("REL", (15, 54), Action::FireWeapon),
        ];
        for (k, (label, colours, action)) in keys.into_iter().enumerate() {
            let r = rect(-100.0 + 44.0 * k as f32, -8.0, 40.0, 22.0);
            put(Elem::Label(label, colours.0, colours.1), r, Some(E::Action(action)), false);
        }
        for (k, (label, action)) in [
            ("BORE", Action::CamAhead),
            ("MENU", Action::Menu),
            ("VOL", Action::Volume),
            ("STPT", Action::SelectWaypoint),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(-100.0 + 44.0 * k as f32, 20.0, 40.0, 16.0);
            put(Elem::Label(label, KEY.0, KEY.1), r, Some(E::Action(action)), false);
        }
        put(
            Elem::Label("TIME", KEY.0, KEY.1),
            rect(76.0, 20.0, 40.0, 16.0),
            Some(E::TimeToggle),
            false,
        );
        // Low on the left: the countermeasures.
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 30.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, PUSH.0, PUSH.1), rect(-262.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(-229.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(-206.0, y, 16.0, 13.0), None, false);
        }
        put(
            Elem::Lamp(Ecm, None),
            rect(-262.0, 64.0, 34.0, 13.0),
            Some(E::Action(Action::Ecm)),
            false,
        );

        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let screen = rect(-WSO_SCOPE_W / 2.0, -182.0, WSO_SCOPE_W, WSO_SCOPE_W * hires);
        scope_keys(&mut items, screen, -176.0);
        Self {
            style: PanelStyle::F4eWso,
            items,
            adi: rect(-262.0, -116.0, 72.0, 72.0),
            mfds: vec![MfdUnit { side: MfdSide::Left, screen, osbs: false }],
            rwr: Some(rect(190.0, -192.0, 64.0, 64.0)),
            hsi: Some(rect(110.0, -196.0, 72.0, 72.0)),
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each seat has the one scope (the left MFD) top centre, the flight instruments round it,
    /// the master caution and the controls the game needs; everything inside the panel.
    #[test]
    fn each_seat_has_its_scope() {
        for l in [PanelLayout::f4e(), PanelLayout::f4e_wso()] {
            assert_eq!(l.mfds.len(), l.style.mfd_count());
            let scope = l.mfds[0];
            assert_eq!(scope.side, MfdSide::Left);
            assert_eq!(scope.screen.x + scope.screen.w / 2.0, 0.0);
            assert!(l.items.iter().all(|p| p.rect.y >= scope.screen.y - 30.0));
            assert!(l.hsi.is_some() && l.rwr.is_some() && l.ded.is_none() && l.tfr.is_none());
            let caps: Vec<Effect> = l.items.iter().filter_map(|p| p.cap).collect();
            for a in [Action::MasterCaution, Action::Menu, Action::Chaff, Action::Flare] {
                assert!(caps.contains(&Effect::Action(a)), "{:?}: no {a:?}", l.style);
            }
            // A radar scope, no MFD: no bezel buttons, the modes and the standby on its keys.
            assert!(!scope.osbs && l.style.bare_scopes());
            for f in [Format::Fcr, Format::Gm, Format::Tgp] {
                let e = Effect::Mfd(MfdCmd::Format(MfdSide::Left, f));
                assert!(caps.contains(&e), "{:?}: no {f:?} key", l.style);
            }
            assert!(caps.contains(&Effect::Mfd(MfdCmd::RadarStandby)));
            for p in &l.items {
                assert!(p.rect.x > -430.0 && p.rect.x + p.rect.w < 430.0, "{:?}", p.elem);
                assert!(p.rect.y > -235.0 && p.rect.y + p.rect.h < 215.0, "{:?}", p.elem);
            }
        }
        let pilot = PanelLayout::f4e();
        // The attitude indicator under the scope, the HSI under it.
        let (adi, hsi, scope) = (pilot.adi, pilot.hsi.unwrap(), pilot.mfds[0].screen);
        assert!(scope.y + scope.h < adi.y && adi.y + adi.h < hsi.y);
        for e in [Effect::HudMode(0), Effect::HudMode(1), Effect::HudMode(2)] {
            assert!(pilot.items.iter().any(|p| p.cap == Some(e)), "{e:?}");
        }
        // Both engines' four instruments.
        for engine in 0..2 {
            for dial in [Dial::EngRpm(engine), Dial::EngEgt(engine), Dial::EngFlow(engine)] {
                assert!(pilot.items.iter().any(|p| p.elem == Elem::Dial(dial)), "{dial:?}");
            }
        }
        // The back seat's scope is the larger one.
        assert!(PanelLayout::f4e_wso().mfds[0].screen.w > scope.w);
    }
}
