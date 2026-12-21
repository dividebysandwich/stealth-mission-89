//! The F-4E Phantom II's instrument panels (`PanelStyle::F4e`, the pilot's front cockpit;
//! `PanelStyle::F4eWso`, the weapon systems officer's rear one), analog, after the real ones
//! (the Heatblur F-4E manual's cockpit chapters), laid out in millimetres from each panel's
//! centre (x right, y down), life size (`tools/models/build_cockpit_f4e.py`). Their own controls,
//! lights and counters are `phantom`'s.
//! - The pilot's: top centre the radar scope (the DSCG, `phantom::dscg`) in its frame under the
//!   lead computing sight's combiner (the HUD glass on the glare shield, its reticle
//!   `hud::lcoss`): the WHEELS light, the IN RANGE light and the scale, contrast and
//!   brightness knobs left of the tube, the range lights, the HOLD ALT light, the reticle's
//!   depression and the sight's mode knob right of it. Over the left: the Pave Spike's range
//!   indicator, the true airspeed counter and the head up display indicator lights. The
//!   weapon management group low on the left: the station select buttons (GUN over LO, LI, CTR,
//!   RI, RO) and the master arm, the delivery mode and weapon selector knobs, the missile status
//!   lights, the Sparrows' CW power, CL TK and the interlock, the selective jettison; the gear
//!   handle (the model's), its lights and the flaps, brake and autopilot lamps outboard of it.
//!   The flight director group in the middle: the radar altimeter, the airspeed and Mach
//!   indicator, the reference switch, the attitude director indicator (`adi`), the marker
//!   beacon lamp and the altimeter across; the angle of attack indicator, the HSI (`hsi`) and
//!   the vertical velocity and standby attitude indicators under them. The right main panel:
//!   the fuel quantity, the master caution and the fire lights, both engines' fuel flow,
//!   tachometer, exhaust gas temperature and nozzle position. The radar warning scope (`rwr`)
//!   and the threat lights top right, the accelerometer, oil, the telelight panel, the
//!   countermeasures and the EMV gauge outboard. The scope's keys (A/A, MAP, TV, range, STBY)
//!   and the up-front keys on the pedestal between the knees.
//! - The weapon systems officer's: up front the clock, the accelerometer, the turn indicator,
//!   the master caution, the SHOOT light, the threat lights and the radar warning scope over
//!   the airspeed and Mach indicator, the altimeter, the attitude indicator, the BDHI (`hsi`),
//!   the navigation mode selector, the ground speed and true airspeed counters, the vertical
//!   velocity indicator and both tachometers, the gear and flaps placard and the warning
//!   lights under them. His radar scope on the pedestal between his knees (layout y from
//!   `WSO_PEDESTAL` down: `build_cockpit_f4e.py` lays it on the pedestal's sloping face, no
//!   glare hood): its track and home on jam lamps, the scope, its knobs (the cursors, contrast,
//!   brightness, the mode knob), the target designator set's panel under them. The radar's and
//!   the weapons' keys, the scope's keys, the antenna elevation and the countermeasures on the
//!   left sub-panel, the pod's and the up-front keys on the right one.
//!
//! Each seat's cockpit has its own panel live; the other seat's is its plate only.

use super::layout::{Dial, Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::avionics::Format;
use crate::input::Action;
use crate::mfd::{MfdCmd, MfdSide};
use crate::panel::{LampId, LedId};
use crate::phantom::{Key, Light, Readout, Station};

/// Black on grey keys; white legends on the dark lit buttons; amber caution legends; white on
/// black engraving.
const KEY: (u8, u8) = (5, 14);
const PUSH: (u8, u8) = (47, 38);
const CAUTION: (u8, u8) = (16, 43);
const ENGRAVED: (u8, u8) = (15, 5);
/// The F-4E's cold start plates' top left in the pilot's cockpit (`cold::phantom`).
const F4E_PLATES: [(crate::cold::plates::Plate, (f32, f32)); 2] = [
    (crate::cold::plates::Plate::F4eEngine, (-3585.0, 440.0)),
    (crate::cold::plates::Plate::F4eElec, (3419.0, 610.0)),
];
/// The radar scopes: square, the pilot's tube 132 mm across, the back seat's 130 mm.
const SCOPE_W: f32 = 132.0;
/// How far below the pilot's panel's top edge its upper instruments start, clear of the
/// glare shield's lip (mm).
const SHADE_CLEAR: f32 = 8.0;
const WSO_SHADE_CLEAR: f32 = 10.0;
const WSO_SCOPE_W: f32 = 130.0;
/// The pilot's panel's top: the scope's box in the middle (`SCOPE_BOX` either side) at y -242,
/// beside it the panel's top edge down at `STEP`, the range indicator's and the radar warning
/// scope's boxes standing on it as high as the scope's box (x from, to; `build_cockpit_f4e.py`'s
/// `PILOT_OUTLINE`, `SIDE_BOXES`), after the DCS F-4E's.
#[cfg(test)]
const STEP: f32 = -120.0;
#[cfg(test)]
const SIDE_BOXES: [(f32, f32); 2] = [(-302.0, -202.0), (202.0, 332.0)];
/// The pilot's main panel's sides (x either side of the centre) and the side panels folded
/// towards him outboard of them from y `WING.1` down (`build_cockpit_f4e.py`'s `WING_U`,
/// `WING_V`): the gear lights, the flaps, brake and autopilot lamps, the master arm and the gear
/// handle on the left one, the oil pressure and the telelight panel on the right one.
#[cfg(test)]
const WING: (f32, f32) = (330.0, -46.0);
#[cfg(test)]
const WING_OUT: f32 = 424.0;
/// How far the items over the left, the radar warning scope and the threat lights sit below
/// their places under a flat top (mm).
const LEFT_DROP: f32 = 0.0;
const RWR_DROP: f32 = 0.0;
const THREAT_DROP: f32 = 0.0;
/// The pilot's scope's box (the DSCG): square, standing out of the panel round the tube and its
/// knobs and lights, its half width (mm; `build_cockpit_f4e.py`'s `scope` margins).
#[cfg(test)]
pub const SCOPE_BOX: f32 = 198.0;
/// The back seat's pedestal: layout y from here down lies on it (`build_cockpit_f4e.py`'s
/// `PED_LINE`), its half width.
pub const WSO_PEDESTAL: f32 = 40.0;
#[cfg(test)]
const PEDESTAL_HALF: f32 = 100.0;

/// The items being laid out.
#[derive(Default)]
struct Items(Vec<Placed>);

impl Items {
    fn put(&mut self, elem: Elem, r: PxRect, cap: Option<Effect>, round: bool) {
        self.0.push(Placed { elem, rect: r, cap, round });
    }

    /// An F-4E control (a knob's face is its round top).
    fn key(&mut self, key: Key, r: PxRect) {
        self.put(Elem::Phantom(key), r, Some(Effect::Phantom(key)), key.kind() == "knob");
    }

    /// A knob `d` mm across at (x, y), its legend plate `plate` mm square round it.
    fn knob(&mut self, key: Key, x: f32, y: f32, d: f32, plate: f32) {
        self.put(
            Elem::PhantomPlate(key),
            rect(x - plate / 2.0, y - plate / 2.0, plate, plate),
            None,
            false,
        );
        self.key(key, rect(x - d / 2.0, y - d / 2.0, d, d));
    }

    fn light(&mut self, light: Light, r: PxRect) {
        self.put(Elem::PhantomLight(light), r, None, false);
    }

    fn readout(&mut self, readout: Readout, r: PxRect) {
        self.put(Elem::PhantomReadout(readout), r, None, false);
    }

    fn label(&mut self, text: &'static str, colours: (u8, u8), r: PxRect) {
        self.put(Elem::Label(text, colours.0, colours.1), r, None, false);
    }

    fn dial(&mut self, dial: Dial, r: PxRect, round: bool) {
        self.put(Elem::Dial(dial), r, None, round);
    }

    /// A key doing a game action.
    fn action(&mut self, text: &'static str, colours: (u8, u8), r: PxRect, action: Action) {
        self.put(Elem::Label(text, colours.0, colours.1), r, Some(Effect::Action(action)), false);
    }

    /// A lamp, pressable with `action`.
    fn lamp(&mut self, id: LampId, label: Option<&'static str>, r: PxRect, action: Option<Action>) {
        self.put(Elem::Lamp(id, label), r, action.map(Effect::Action), false);
    }

    /// The scope's keys (the radar's air-to-air picture, the ground map, the pod's TV picture;
    /// the range a step out and in, the radar's standby) in a row from (x, y), `w` wide, `pitch`
    /// apart, then the extra keys `more` on.
    fn scope_keys(&mut self, x: f32, y: f32, (w, h, pitch): (f32, f32, f32), per_row: usize) {
        let mode = |f| Some(Effect::Mfd(MfdCmd::Format(MfdSide::Left, f)));
        let keys = [
            ("A/A", mode(Format::Fcr)),
            ("MAP", mode(Format::Gm)),
            ("TV", mode(Format::Tgp)),
            // RNG+ steps the range out (zooming out), RNG- in.
            ("RNG\n+", Some(Effect::Action(Action::Unzoom))),
            ("RNG\n-", Some(Effect::Action(Action::Zoom))),
            ("STBY", Some(Effect::Mfd(MfdCmd::RadarStandby))),
        ];
        for (k, (label, cap)) in keys.into_iter().enumerate() {
            let r =
                rect(x + pitch * (k % per_row) as f32, y + (h + 3.0) * (k / per_row) as f32, w, h);
            self.put(Elem::Label(label, KEY.0, KEY.1), r, cap, false);
        }
    }

    /// The countermeasures: CHAFF and FLARE (counter and light beside each), ECM beside them
    /// (or under them: `ecm_below`).
    fn countermeasures(&mut self, x: f32, y: f32, ecm_below: bool) {
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, LampId::ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, LampId::FlareAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = y + 17.0 * k as f32;
            self.put(
                Elem::Label(label, PUSH.0, PUSH.1),
                rect(x, y, 30.0, 13.0),
                Some(Effect::Action(action)),
                false,
            );
            self.put(Elem::Led(led), rect(x + 33.0, y, 20.0, 13.0), None, false);
            self.lamp(act, None, rect(x + 56.0, y, 16.0, 13.0), None);
        }
        let ecm =
            if ecm_below { rect(x, y + 34.0, 34.0, 13.0) } else { rect(x + 78.0, y, 34.0, 13.0) };
        self.lamp(LampId::Ecm, None, ecm, Some(Action::Ecm));
    }
}

impl PanelLayout {
    /// The F-4E pilot's front cockpit (see the module).
    pub fn f4e() -> Self {
        let mut it = Items::default();
        // --- The scope's frame (the screen top centre, 132 mm): the WHEELS light top left, the
        // scale / reticle intensity, contrast and brightness / horizon knobs down the left (the
        // model's) with the IN RANGE light beside the tube; right of it the range lights, the
        // HOLD ALT light, the reticle's depression in mils and the sight's mode knob.
        let screen = rect(-SCOPE_W / 2.0, -238.0 + SHADE_CLEAR, SCOPE_W, SCOPE_W);
        it.light(Light::Wheels, rect(-190.0, -238.0, 40.0, 11.0));
        it.label("o SCALE\no RET INT", ENGRAVED, rect(-190.0, -224.0, 44.0, 12.0));
        it.label("o OPR/ERS\no CONTR", ENGRAVED, rect(-190.0, -184.0, 44.0, 12.0));
        it.label("x BRT\no HOR LN", ENGRAVED, rect(-190.0, -144.0, 44.0, 12.0));
        it.light(Light::InRange, rect(-85.0, -212.0, 15.0, 82.0));
        it.light(Light::RangeLights, rect(110.0, -238.0, 60.0, 11.0));
        it.light(Light::HoldAlt, rect(70.0, -212.0, 15.0, 82.0));
        it.label("RETICLE", ENGRAVED, rect(130.0, -224.0, 42.0, 8.0));
        it.label("000\nMILS", ENGRAVED, rect(130.0, -214.0, 24.0, 16.0));
        it.knob(Key::SightMode, 160.0, -147.0, 20.0, 50.0);
        // --- Left of the scope's box: the Pave Spike's range indicator (its counter, the mode
        // knob), the true airspeed counter, the arming switch; the head up display indicator
        // lights under them.
        let y = LEFT_DROP;
        it.readout(Readout::PodRange, rect(-296.0, y - 236.0, 46.0, 18.0));
        it.label("RNG SET\nX100", ENGRAVED, rect(-296.0, y - 216.0, 46.0, 12.0));
        it.knob(Key::RangeMode, -224.0, y - 222.0, 12.0, 34.0);
        it.label("TAS", ENGRAVED, rect(-296.0, y - 198.0, 46.0, 8.0));
        it.readout(Readout::Tas, rect(-296.0, y - 188.0, 46.0, 14.0));
        it.key(Key::NoseTail, rect(-242.0, y - 196.0, 32.0, 46.0));
        for (k, light) in
            [Light::Radar, Light::Heat, Light::Gun, Light::Arm].into_iter().enumerate()
        {
            let (col, row) = ((k % 2) as f32, (k / 2) as f32);
            it.light(light, rect(-326.0 + 40.0 * col, -78.0 + 14.0 * row, 38.0, 12.0));
        }
        // --- The weapon management group: the station select buttons (GUN over the centre);
        // the delivery mode knob and the weapon selector under them; the missile status lights
        // (HEAT the rails 2L 2R and 8L 8R outside, RDR the wells 4 3 and 6 7 between), CW
        // power, CL TK and the interlock under them; the selective jettison. The master arm
        // on the left side panel.
        it.key(Key::Station(Station::Gun), rect(-259.0, -2.0, 32.0, 22.0));
        for (k, s) in [Station::Lo, Station::Li, Station::Ctr, Station::Ri, Station::Ro]
            .into_iter()
            .enumerate()
        {
            it.key(Key::Station(s), rect(-326.0 + 34.0 * k as f32, 24.0, 30.0, 24.0));
        }
        it.key(Key::MasterArm, rect(-399.0, 26.0, 40.0, 54.0));
        it.knob(Key::Delivery, -292.0, 94.0, 30.0, 72.0);
        it.knob(Key::WeaponSelector, -292.0, 172.0, 26.0, 68.0);
        for (col, top, bottom) in [
            (0, Light::HeatRail(0), Light::HeatRail(1)),
            (1, Light::RdrWell(0), Light::RdrWell(1)),
            (2, Light::RdrWell(2), Light::RdrWell(3)),
            (3, Light::HeatRail(2), Light::HeatRail(3)),
        ] {
            let x = -250.0 + 19.0 * col as f32;
            it.light(top, rect(x, 64.0, 17.0, 22.0));
            it.light(bottom, rect(x, 88.0, 17.0, 22.0));
        }
        it.key(Key::CwPower, rect(-252.0, 118.0, 26.0, 42.0));
        it.light(Light::ClTank, rect(-222.0, 124.0, 16.0, 22.0));
        it.key(Key::Interlock, rect(-202.0, 118.0, 26.0, 42.0));
        it.knob(Key::Jettison, -118.0, 140.0, 24.0, 64.0);
        it.key(Key::JettisonPush, rect(-130.0, 176.0, 24.0, 16.0));
        // On the left side panel: the gear lights, FLAPS, BRAKE and AUTO, the master arm (the
        // gear handle under them is the model's).
        it.put(Elem::GearLights, rect(-420.0, -40.0, 40.0, 30.0), None, false);
        it.lamp(LampId::Flaps, None, rect(-419.0, -6.0, 38.0, 12.0), Some(Action::Flaps));
        it.lamp(LampId::Brake, None, rect(-419.0, 8.0, 38.0, 12.0), Some(Action::Brakes));
        it.lamp(LampId::Auto, None, rect(-378.0, -6.0, 38.0, 12.0), Some(Action::Autopilot));
        // --- The flight director group: the radar altimeter, the airspeed and Mach indicator,
        // the reference switch, the ADI, the marker beacon lamp and the altimeter across; the
        // angle of attack indicator, the HSI, the vertical velocity and standby attitude
        // indicators under them.
        it.dial(Dial::RadarAlt, rect(-230.0, -76.0, 72.0, 72.0), true);
        it.dial(Dial::Mach, rect(-150.0, -64.0, 80.0, 80.0), true);
        it.key(Key::Reference, rect(-68.0, -62.0, 16.0, 30.0));
        it.label("MKR\nBCN", (5, 18), rect(54.0, -62.0, 16.0, 14.0));
        it.dial(Dial::Altimeter, rect(72.0, -64.0, 80.0, 80.0), true);
        it.dial(Dial::AoaUnits, rect(-150.0, 28.0, 70.0, 70.0), true);
        it.dial(Dial::Climb, rect(62.0, 46.0, 62.0, 62.0), true);
        it.dial(Dial::StbyAttitude, rect(64.0, 112.0, 56.0, 56.0), true);
        // --- The right main panel: the fuel quantity; the master caution, FIRE and OVHT; both
        // engines' fuel flow, tachometer, exhaust gas temperature and nozzle (the left engine's
        // on the left).
        it.dial(Dial::FuelQuantity, rect(162.0, -64.0, 84.0, 84.0), false);
        it.lamp(
            LampId::Mw,
            Some("MASTER\nCAUTION"),
            rect(160.0, 24.0, 46.0, 15.0),
            Some(Action::MasterCaution),
        );
        it.lamp(LampId::Fire, Some("FIRE"), rect(210.0, 24.0, 18.0, 15.0), None);
        it.lamp(LampId::Eng, Some("OVHT"), rect(230.0, 24.0, 18.0, 15.0), None);
        for engine in 0..2u8 {
            for (row, dial) in [
                Dial::EngFlow(engine),
                Dial::EngRpm(engine),
                Dial::EngEgt(engine),
                Dial::EngNozzle(engine),
            ]
            .into_iter()
            .enumerate()
            {
                let r = rect(162.0 + 44.0 * engine as f32, 43.0 + 43.0 * row as f32, 41.0, 41.0);
                it.dial(dial, r, true);
            }
        }
        // --- Top right: the radar warning scope (its controls under it, the model's) and the
        // threat lights.
        for (k, (id, label)) in [
            (LampId::Rad, Some("LAUNCH")),
            (LampId::Ir, None),
            (LampId::Trak, Some("TRACK")),
            (LampId::Stall, None),
        ]
        .into_iter()
        .enumerate()
        {
            it.lamp(
                id,
                label,
                rect(288.0, THREAT_DROP - 238.0 + 16.0 * k as f32, 40.0, 14.0),
                None,
            );
        }
        // --- Outboard right: the accelerometer, the countermeasures and the EMV gauge under
        // it; on the right side panel the oil pressure over the telelight panel.
        it.dial(Dial::GMeter, rect(270.0, -62.0, 52.0, 52.0), true);
        it.dial(Dial::Oil, rect(356.0, -40.0, 46.0, 46.0), true);
        for (k, elem) in [
            Elem::Lamp(LampId::Fuel, None),
            Elem::Lamp(LampId::Bd, None),
            Elem::Lamp(LampId::Av, None),
            Elem::Lamp(LampId::Jam, None),
            Elem::Lamp(LampId::Fc, Some("FLT\nCONT")),
            Elem::Lamp(LampId::LowFuel, Some("LOW\nFUEL")),
            Elem::Lamp(LampId::Blank, None),
            Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("OXY\nLOW", CAUTION.0, CAUTION.1),
            Elem::Label("GEN\nOUT", CAUTION.0, CAUTION.1),
            Elem::Label("CANOPY", CAUTION.0, CAUTION.1),
            Elem::Label("BLEED\nAIR", CAUTION.0, CAUTION.1),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(342.0 + 34.0 * (k % 2) as f32, 12.0 + 17.0 * (k / 2) as f32, 32.0, 14.0);
            it.put(elem, r, None, false);
        }
        it.countermeasures(254.0, 0.0, true);
        it.label("EGR\nEAR", (47, 33), rect(254.0, 54.0, 20.0, 13.0));
        it.put(Elem::Gauge, rect(276.0, 54.0, 50.0, 13.0), None, false);
        it.label("EMV", (47, 33), rect(254.0, 70.0, 20.0, 13.0));
        it.lamp(LampId::EmvWarn, None, rect(276.0, 70.0, 18.0, 13.0), None);
        // --- The pedestal between the knees: the scope's keys, the up-front keys.
        it.scope_keys(-84.0, 154.0, (26.0, 12.0, 28.0), 5);
        for (k, (label, action)) in [
            ("ILS", Action::Ils),
            ("DCLT", Action::HudDeclutter),
            ("NVG", Action::Nvg),
            ("ORD", Action::MissionOrders),
            ("MENU", Action::Menu),
            ("VOL", Action::Volume),
            ("STPT", Action::SelectWaypoint),
        ]
        .into_iter()
        .enumerate()
        {
            let n = k + 6;
            let r = rect(-84.0 + 28.0 * (n % 5) as f32, 154.0 + 15.0 * (n / 5) as f32, 26.0, 12.0);
            it.action(label, KEY, r, action);
        }
        it.put(
            Elem::Label("TIME", KEY.0, KEY.1),
            rect(0.0, 184.0, 26.0, 12.0),
            Some(Effect::TimeToggle),
            false,
        );
        // (The upper part laid out from the panel's top edge, down out from under the glare
        // shield's lip.)
        for p in &mut it.0 {
            if p.rect.y < -100.0 {
                p.rect.y += SHADE_CLEAR;
            }
        }
        // The cold start panels (`cold::phantom`; layout x across a console from its middle at
        // -/+ 3500, y aft from the consoles' front, read looking forward): ENGINE START on the
        // left console, GENERATORS on the right one.
        {
            use crate::cold::Key::F4e as C;
            use crate::cold::phantom::{self as rhino, Key as P};
            use crate::cold::plates::Plate;
            let mut put = |elem, rect, cap, round| it.0.push(Placed { elem, rect, cap, round });
            for (plate, at) in F4E_PLATES {
                let size = plate.size();
                put(Elem::ColdPlate(plate), rect(at.0, at.1, size.0, size.1), None, false);
            }
            let plate_at = |plate| F4E_PLATES.iter().find(|(p, _)| *p == plate).map(|p| p.1);
            let label =
                |k| Elem::Label(crate::cockpit3d::PanelKey::label(C(k)), ENGRAVED.0, ENGRAVED.1);
            for (plate, at, key) in [
                (Plate::F4eEngine, rhino::MASTER[0], P::MasterL),
                (Plate::F4eEngine, rhino::MASTER[1], P::MasterR),
                (Plate::F4eElec, rhino::GEN[0], P::GenL),
                (Plate::F4eElec, rhino::GEN[1], P::GenR),
            ] {
                let (x, y) = plate_at(plate).unwrap_or_default();
                let r = rect(x + at.0 - 7.0, y + at.1 - 9.0, 14.0, 18.0);
                put(label(key), r, Some(Effect::Cold(C(key))), false);
            }
            let (x, y) = plate_at(Plate::F4eEngine).unwrap_or_default();
            for (at, key) in rhino::IGNITION.into_iter().zip([P::Ign(false), P::Ign(true)]) {
                let d = rhino::IGNITION_SIZE;
                let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
                put(label(key), r, Some(Effect::Cold(C(key))), true);
            }
        }
        Self {
            style: PanelStyle::F4e,
            items: it.0,
            adi: rect(-50.0, -62.0, 100.0, 100.0),
            mfds: vec![MfdUnit { side: MfdSide::Left, screen, osbs: false }],
            rwr: Some(rect(210.0, RWR_DROP - 238.0 + SHADE_CLEAR, 68.0, 68.0)),
            hsi: Some(rect(-50.0, 48.0, 100.0, 100.0)),
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The F-4E weapon systems officer's rear cockpit (see the module).
    pub fn f4e_wso() -> Self {
        let mut it = Items::default();
        // --- Up front, the top row: the clock, the accelerometer, the turn indicator; the
        // master caution, SHOOT and the threat lights; the radar warning scope (its controls
        // beside it, the model's).
        it.dial(Dial::Clock, rect(-154.0, -212.0, 56.0, 56.0), true);
        it.dial(Dial::GMeter, rect(-90.0, -214.0, 60.0, 60.0), true);
        it.dial(Dial::TurnSlip, rect(-22.0, -214.0, 60.0, 60.0), true);
        it.lamp(
            LampId::Mw,
            Some("MASTER\nCAUTION"),
            rect(46.0, -214.0, 44.0, 16.0),
            Some(Action::MasterCaution),
        );
        it.light(Light::Shoot, rect(46.0, -194.0, 44.0, 14.0));
        for (k, (id, label)) in
            [(LampId::Rad, Some("LAUNCH")), (LampId::Ir, None), (LampId::Trak, Some("TRACK"))]
                .into_iter()
                .enumerate()
        {
            it.lamp(id, label, rect(96.0, -214.0 + 16.0 * k as f32, 40.0, 14.0), None);
        }
        // --- The flight instruments: the airspeed and Mach indicator, the altimeter, the
        // attitude indicator, the BDHI, the navigation mode selector, the ground speed and true
        // airspeed, the vertical velocity indicator, both tachometers.
        it.dial(Dial::Mach, rect(-302.0, -128.0, 80.0, 80.0), true);
        it.dial(Dial::Altimeter, rect(-216.0, -128.0, 80.0, 80.0), true);
        it.key(Key::NavMode, rect(52.0, -126.0, 34.0, 46.0));
        it.label("GROUND SPEED", ENGRAVED, rect(92.0, -128.0, 58.0, 8.0));
        it.readout(Readout::GroundSpeed, rect(92.0, -118.0, 58.0, 16.0));
        it.label("TRUE AIRSPEED", ENGRAVED, rect(92.0, -98.0, 58.0, 8.0));
        it.readout(Readout::Tas, rect(92.0, -88.0, 58.0, 16.0));
        it.dial(Dial::Climb, rect(156.0, -126.0, 70.0, 70.0), true);
        it.dial(Dial::EngRpm(0), rect(234.0, -128.0, 48.0, 48.0), true);
        it.dial(Dial::EngRpm(1), rect(286.0, -128.0, 48.0, 48.0), true);
        // --- Under them: the gear and flaps placard, the warning lights.
        it.label(
            "CAUTION  DO NOT LOWER GEAR OR FLAPS ABOVE 250 KTS",
            (15, 39),
            rect(-170.0, -38.0, 300.0, 10.0),
        );
        for (k, text) in
            ["CANOPY\nUNLOCKED", "INERTIAL\nNAV OUT", "RADAR CNI\nCOOL OFF"].into_iter().enumerate()
        {
            it.label(text, CAUTION, rect(176.0 + 46.0 * k as f32, -40.0, 42.0, 16.0));
        }
        // --- The left sub-panel: the radar's and the weapons' keys (the release red), the
        // scope's keys, the antenna's elevation, the countermeasures.
        for (k, (label, colours, action)) in [
            ("NEAR", KEY, Action::NearestTarget),
            ("LOCK", KEY, Action::LockCursor),
            ("UNLK", KEY, Action::ClearTarget),
            ("WPN\nSEL", KEY, Action::SelectWeapon),
            ("REL", (15, 54), Action::FireWeapon),
        ]
        .into_iter()
        .enumerate()
        {
            it.action(label, colours, rect(-330.0 + 40.0 * k as f32, -16.0, 36.0, 20.0), action);
        }
        it.scope_keys(-330.0, 12.0, (36.0, 14.0, 40.0), 3);
        it.dial(Dial::AntennaEl, rect(-128.0, -16.0, 24.0, 90.0), false);
        it.countermeasures(-330.0, 52.0, false);
        // --- The right sub-panel: the pod's boresight and the up-front keys.
        for (k, (label, action)) in [
            ("BORE", Action::CamAhead),
            ("MENU", Action::Menu),
            ("VOL", Action::Volume),
            ("STPT", Action::SelectWaypoint),
        ]
        .into_iter()
        .enumerate()
        {
            it.action(label, KEY, rect(130.0 + 40.0 * k as f32, -10.0, 36.0, 16.0), action);
        }
        it.put(
            Elem::Label("TIME", KEY.0, KEY.1),
            rect(290.0, -10.0, 36.0, 16.0),
            Some(Effect::TimeToggle),
            false,
        );
        // --- The pedestal: the scope's track (T) and home on jam (H) lamps in its top corners,
        // the scope, its knobs (the cursors' range and offset, the mode knob; contrast and
        // brightness), the target designator set (its stow, laser and power buttons, BIT, the
        // acquisition switch, the reject and the WRCS and INS integration buttons).
        let p = WSO_PEDESTAL;
        it.label("GRID", ENGRAVED, rect(-96.0, p + 2.0, 26.0, 8.0));
        it.label("SCALE", ENGRAVED, rect(70.0, p + 2.0, 26.0, 8.0));
        it.light(Light::Hoj, rect(-64.0, p + 16.0, 12.0, 12.0));
        it.light(Light::Track, rect(52.0, p + 16.0, 12.0, 12.0));
        let screen = rect(-WSO_SCOPE_W / 2.0, p + 30.0, WSO_SCOPE_W, WSO_SCOPE_W);
        let knobs = p + 178.0;
        it.label("CURSOR", ENGRAVED, rect(-56.0, knobs - 14.0, 52.0, 8.0));
        it.knob(Key::CursorRange, -46.0, knobs + 18.0, 18.0, 38.0);
        it.knob(Key::CursorOffset, 4.0, knobs + 18.0, 18.0, 38.0);
        it.knob(Key::DscgMode, 62.0, knobs + 26.0, 22.0, 54.0);
        it.knob(Key::Contrast, -74.0, knobs + 60.0, 18.0, 38.0);
        it.knob(Key::Brightness, -24.0, knobs + 60.0, 18.0, 38.0);
        let tds = p + 260.0;
        it.label("TARGET DESIGNATOR", ENGRAVED, rect(-90.0, tds, 120.0, 8.0));
        it.key(Key::PodStow, rect(-90.0, tds + 12.0, 30.0, 18.0));
        it.key(Key::LaserReady, rect(-56.0, tds + 12.0, 30.0, 18.0));
        it.key(Key::PodPower, rect(-22.0, tds + 12.0, 30.0, 18.0));
        it.key(Key::PodBit, rect(14.0, tds + 12.0, 24.0, 18.0));
        it.key(Key::Acquisition, rect(50.0, tds + 6.0, 30.0, 44.0));
        it.key(Key::PodReject, rect(-90.0, tds + 36.0, 30.0, 18.0));
        it.key(Key::WrcsOut, rect(-56.0, tds + 36.0, 30.0, 18.0));
        it.key(Key::InsOut, rect(-22.0, tds + 36.0, 30.0, 18.0));
        // (The top row down out from under his glare shield's lip.)
        for p in &mut it.0 {
            if p.rect.y < -140.0 {
                p.rect.y += WSO_SHADE_CLEAR;
            }
        }
        Self {
            style: PanelStyle::F4eWso,
            items: it.0,
            adi: rect(-130.0, -132.0, 84.0, 84.0),
            mfds: vec![MfdUnit { side: MfdSide::Left, screen, osbs: false }],
            rwr: Some(rect(150.0, -214.0 + WSO_SHADE_CLEAR, 66.0, 66.0)),
            hsi: Some(rect(-40.0, -132.0, 86.0, 86.0)),
            tfr: None,
            ded: None,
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

    fn overlaps(a: PxRect, b: PxRect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    /// Each seat has the one square scope (the left MFD) on its centre line, the flight
    /// instruments round it, the master caution and the controls the game needs; everything
    /// inside the panel and nothing on top of anything else (a knob on its own plate).
    #[test]
    fn each_seat_has_its_scope() {
        for l in [PanelLayout::f4e(), PanelLayout::f4e_wso()] {
            assert_eq!(l.mfds.len(), l.style.mfd_count());
            let scope = l.mfds[0];
            assert_eq!(scope.side, MfdSide::Left);
            assert_eq!(scope.screen.x + scope.screen.w / 2.0, 0.0);
            assert_eq!(scope.screen.w, scope.screen.h);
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
            // (The front panel's; the cold start panels are on the consoles, `cold::phantom`.)
            let mut rects: Vec<(String, PxRect)> = l
                .items
                .iter()
                .filter(|p| p.rect.x.abs() < 3000.0)
                .map(|p| (format!("{:?}", p.elem), p.rect))
                .collect();
            rects.push(("scope".into(), scope.screen));
            rects.push(("adi".into(), l.adi));
            rects.push(("hsi".into(), l.hsi.unwrap()));
            rects.push(("rwr".into(), l.rwr.unwrap()));
            for (i, (a, ra)) in rects.iter().enumerate() {
                assert!(ra.x > -430.0 && ra.x + ra.w < 430.0, "{a}");
                assert!(ra.y > -243.0, "{a}");
                for (b, rb) in &rects[..i] {
                    let plate = |s: &str, t: &str| {
                        s.starts_with("PhantomPlate(")
                            && t.starts_with("Phantom(")
                            && s[13..] == t[8..]
                    };
                    if overlaps(*ra, *rb) && !plate(a, b) && !plate(b, a) {
                        panic!("{:?}: {a} {ra:?} overlaps {b} {rb:?}", l.style);
                    }
                }
            }
        }
        let mut pilot = PanelLayout::f4e();
        pilot.items.retain(|p| p.rect.x.abs() < 3000.0);
        for p in &pilot.items {
            assert!(p.rect.y + p.rect.h < 215.0, "{:?}", p.elem);
        }
        // Over the panel's top edge beside the scope's box only on the side boxes: the items,
        // the radar warning scope's square case (its bezel 6 mm and the case 2 mm round the
        // tube).
        let rwr = pilot.rwr.unwrap();
        let case = rect(rwr.x - 8.0, rwr.y - 8.0, rwr.w + 16.0, rwr.h + 16.0);
        let tops = pilot.items.iter().map(|p| (format!("{:?}", p.elem), p.rect));
        for (name, r) in tops.chain([("rwr case".to_string(), case)]) {
            let inside = |(a, b): (f32, f32)| r.x >= a && r.x + r.w <= b;
            let boxed = inside((-SCOPE_BOX, SCOPE_BOX)) || SIDE_BOXES.into_iter().any(inside);
            assert!(r.y >= STEP + 2.0 || (boxed && r.y >= -240.0), "{name} {r:?} over the top");
            // On the main panel, or wholly on a side panel.
            let main = r.x >= -WING.0 && r.x + r.w <= WING.0;
            let left = r.x >= -WING_OUT && r.x + r.w <= -WING.0 - 2.0;
            let right = r.x >= WING.0 + 2.0 && r.x + r.w <= WING_OUT;
            assert!(main || ((left || right) && r.y >= WING.1 + 4.0), "{name} {r:?} across a fold");
        }
        // Left and right of the scope's box: the range indicator, the radar warning scope.
        let rwr = pilot.rwr.unwrap();
        assert!(rwr.x - 8.0 > SCOPE_BOX);
        for p in &pilot.items {
            if let Elem::PhantomReadout(Readout::PodRange) = p.elem {
                assert!(p.rect.x + p.rect.w < -SCOPE_BOX);
            }
        }
        // The attitude indicator under the scope, the HSI under it.
        let (adi, hsi, scope) = (pilot.adi, pilot.hsi.unwrap(), pilot.mfds[0].screen);
        assert!(scope.y + scope.h < adi.y && adi.y + adi.h < hsi.y);
        // Both engines' four instruments, the station buttons, the sight's knob.
        for engine in 0..2 {
            for dial in [
                Dial::EngRpm(engine),
                Dial::EngEgt(engine),
                Dial::EngFlow(engine),
                Dial::EngNozzle(engine),
            ] {
                assert!(pilot.items.iter().any(|p| p.elem == Elem::Dial(dial)), "{dial:?}");
            }
        }
        for s in crate::phantom::STATIONS {
            assert!(pilot.items.iter().any(|p| p.cap == Some(Effect::Phantom(Key::Station(s)))));
        }
        assert!(pilot.items.iter().any(|p| p.cap == Some(Effect::Phantom(Key::SightMode))));
        // The back seat's scope on his pedestal, its mode knob under it; the up-front panel
        // clear of the pedestal.
        let wso = PanelLayout::f4e_wso();
        let scope = wso.mfds[0].screen;
        assert!(scope.y > WSO_PEDESTAL);
        // (On the pedestal: below its top edge, inside its width; the rest clear of it.)
        for p in &wso.items {
            let r = p.rect;
            let across = r.x < PEDESTAL_HALF && r.x + r.w > -PEDESTAL_HALF;
            if r.y >= WSO_PEDESTAL && across {
                assert!(r.x >= -PEDESTAL_HALF && r.x + r.w <= PEDESTAL_HALF, "{:?}", p.elem);
            } else if across {
                assert!(r.y + r.h < WSO_PEDESTAL, "{:?} across the pedestal's edge", p.elem);
            }
        }
        assert!(
            wso.items
                .iter()
                .any(|p| p.cap == Some(Effect::Phantom(Key::DscgMode))
                    && p.rect.y > scope.y + scope.h)
        );
    }
}
