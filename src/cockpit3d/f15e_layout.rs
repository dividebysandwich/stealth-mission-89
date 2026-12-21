//! The F-15E Strike Eagle's pilot's (front) instrument panel (`PanelStyle::F15e`), laid out in
//! millimetres (x right of the centre line, y down from the MPD screens' middle), life size,
//! after the DCS F-15E guide's pictures (p21, p35, p37, p39, p42, p47-51;
//! `tools/models/build_cockpit_f15e.py`). The panel is one flat plate; only the UFC stands out:
//! - The up-front control (|x| <= 107, -168 <= y < 66): the UFC's face standing upright
//!   proud of the panel under the HUD, its own coordinates down its face: the display (the `ded`,
//!   six lines with the function buttons either side of the upper five), the radio volume and
//!   brightness knobs, the keypad and EMIS LMT under it; the HUD's control panel (SYM works the
//!   declutter) and the master mode buttons (A/A, A/G, NAV; INST the ILS) at its foot.
//! - The upper part (y < 94), its top under the glare shield's hood: the two green MPDs
//!   either side of the UFC (150 mm screens), EMIS LMT and MASTER CAUTION over the left one;
//!   outboard (|x| > 328) the fire panel (the discharge switch, the AMAD's and the engines'
//!   FIRE PUSH lights, BURN THRU) on the left, LASER ARMED and the hydraulic pressure
//!   indicators (UTIL, PC1, PC2) on the right.
//! - The lower part (y >= 94): the colour MPCD in the middle under the UFC; left of it the
//!   2-inch standby instruments (airspeed x100, attitude, altimeter; the angle of attack and
//!   the vertical velocity over EMERG JETT), the armament panel (the jettison knob, MASTER
//!   ARM), the landing gear lights, FLAP and the handle (modelled) low on the left; right of
//!   it the clock over the cabin pressure altimeter, the engine monitor display (EMD), FUEL
//!   QTY, the DTM receptacle (its PUSH REL: the game's flight menu) over them, BRAKEHOLD and
//!   the JFS handle under them, the caution lights panel outboard.
//!
//! `ufc` lays out the up-front control's keys (shared with the back seat's,
//! `f15e_wso_layout`).

use super::layout::{
    Dial, Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, UFC_CANVAS, rect,
};
use crate::cockpit3d::PanelKey;
use crate::input::Action;
use crate::mfd::MfdSide;
use crate::panel::LampId;
use crate::strike_eagle::ufc::Key;

/// The keys' legends: white on black.
pub const KEY: (u8, u8) = (15, 5);
/// Unlit legends of the lights the game doesn't drive: red warnings, amber cautions.
const WARN: (u8, u8) = (54, 55);
const CAUTION: (u8, u8) = (16, 43);

/// The up-front control round its display `screen` (its top left corner and width): the five
/// function buttons either side of the display's upper five lines, the keypad's four rows of
/// five keys under it (narrower than the display, between the radios' volume knobs) and EMIS
/// LMT right of the bottom row.
pub fn ufc(items: &mut Vec<Placed>, screen: PxRect) {
    let mut put =
        |elem, rect, cap: Option<Effect>| items.push(Placed { elem, rect, cap, round: false });
    let row = screen.h / 6.0;
    for i in 0..5 {
        let y = screen.y + row * (i as f32 + 0.5) - 5.0;
        for (k, x) in [(i, screen.x - 15.0), (i + 5, screen.x + screen.w + 3.0)] {
            let key = Key::Pb(k as u8);
            put(
                Elem::Label("", KEY.0, KEY.1),
                rect(x, y, 12.0, 10.0),
                Some(Effect::StrikeEagle(key)),
            );
        }
    }
    let pad = |r: usize| &Key::ALL[r * 5..r * 5 + 5];
    // Keys 0.12 of the display wide at 0.153 of it apart, rows 18 mm apart.
    let (pitch, kw, kh, rows) = (screen.w * 0.153, screen.w * 0.122, 14.0, 18.0);
    let centre = screen.x + screen.w / 2.0;
    let top = screen.y + screen.h + 12.0;
    for r in 0..4 {
        for (c, &key) in pad(r).iter().enumerate() {
            let x = centre + (c as f32 - 2.0) * pitch - kw / 2.0;
            put(
                Elem::Label(key.label(), KEY.0, KEY.1),
                rect(x, top + r as f32 * rows, kw, kh),
                Some(Effect::StrikeEagle(key)),
            );
        }
    }
    put(
        Elem::Label(Key::EmisLmt.label(), KEY.0, KEY.1),
        rect(centre + 2.5 * pitch + 7.0, top + 3.0 * rows, kw + 2.0, kh),
        Some(Effect::StrikeEagle(Key::EmisLmt)),
    );
}

/// The UFC's display's height for its width (`UFC_CANVAS`' shape).
pub fn ufc_height(w: f32) -> f32 {
    w * UFC_CANVAS.1 as f32 / UFC_CANVAS.0 as f32
}

/// The MPDs' middles off the centre line: their inner bezel buttons clear of the UFC's box,
/// which stands out of the panel between them and hides what lies close beside it from the
/// eye.
const MPD_X: f32 = 225.0;
/// The MPCD screen's top edge (mm down from the MPDs' middle).
const MPCD_TOP: f32 = 132.0;

/// The F-15E pilot's MPDs' and MPCD's bezel buttons: five a side, 0.15 of the screen apart,
/// close round it (`PanelLayout::osbs`).
pub(super) fn f15e_osbs(s: PxRect) -> Vec<(u8, PxRect)> {
    use crate::mfd::OsbEdge;
    const W: f32 = 12.0;
    const H: f32 = 10.0;
    let pitch = s.w * 0.15;
    let (cx, cy) = (s.x + s.w / 2.0, s.y + s.h / 2.0);
    (0..crate::mfd::OSB_COUNT)
        .map(|slot| {
            let (edge, k) = crate::mfd::osb_edge(slot);
            let along = (k as f32 - 2.0) * pitch;
            let r = match edge {
                OsbEdge::Top => rect(cx + along - W / 2.0, s.y - H - 4.5, W, H),
                OsbEdge::Bottom => rect(cx + along - W / 2.0, s.y + s.h + 4.5, W, H),
                OsbEdge::Left => rect(s.x - 7.0 - H, cy + along - W / 2.0, H, W),
                OsbEdge::Right => rect(s.x + s.w + 7.0, cy + along - W / 2.0, H, W),
            };
            (slot, r)
        })
        .collect()
}

/// The F-15E's cold start plates' top left (`cold::strike_eagle`).
const F15E_PLATES: [(crate::cold::plates::Plate, (f32, f32)); 3] = [
    (crate::cold::plates::Plate::F15eEngine, (-3595.0, 100.0)),
    (crate::cold::plates::Plate::F15eElec, (3405.0, 790.0)),
    (crate::cold::plates::Plate::F15eIns, (3405.0, 550.0)),
];

impl PanelLayout {
    /// The pilot's panel (see the module's doc).
    pub fn f15e() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        // The up-front control: its display, the function buttons, the keypad.
        let ded = rect(-70.0, -160.0, 140.0, ufc_height(140.0));
        ufc(&mut items, ded);
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        let legend = |s| Elem::Label(s, KEY.0, KEY.1);
        // The HUD's control panel at the UFC's foot: SYM (the declutter); the master mode
        // buttons under it.
        put(
            legend("SYM"),
            rect(-52.0, 27.0, 22.0, 12.0),
            Some(E::Action(Action::HudDeclutter)),
            false,
        );
        for (k, (elem, cap)) in [
            (Elem::Lamp(Air, Some("A/A")), E::HudMode(1)),
            (Elem::Lamp(Gnd, Some("A/G")), E::HudMode(2)),
            (Elem::Lamp(Nav, Some("NAV")), E::HudMode(0)),
            (legend("INST"), E::Action(Action::Ils)),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(-80.0 + 42.0 * k as f32, 47.0, 34.0, 12.0), Some(cap), false);
        }
        // Over the left MPD: EMIS LMT (lit by the UFC's key) and MASTER CAUTION.
        put(
            Elem::Label("EMIS\nLMT", CAUTION.0, CAUTION.1),
            rect(-256.0, -124.0, 30.0, 20.0),
            None,
            false,
        );
        put(
            Elem::Lamp(Mw, Some("MASTER\nCAUTION")),
            rect(-218.0, -124.0, 34.0, 20.0),
            Some(E::Action(Action::MasterCaution)),
            false,
        );
        // The fire panel on the left wing: the extinguisher's DISCHARGE / TEST switch on its
        // striped plate, the AMAD's FIRE PUSH light, the engines' under L ENGINE R (lit with
        // an engine fire), their afterburners' BURN THRU lights.
        put(legend("DISCHARGE"), rect(-371.0, -76.0, 42.0, 7.0), None, false);
        put(Elem::Hazard, rect(-371.0, -67.0, 42.0, 24.0), None, false);
        put(legend("AMAD"), rect(-360.0, -39.0, 20.0, 6.0), None, false);
        put(
            Elem::Label("FIRE\nPUSH", WARN.0, WARN.1),
            rect(-361.0, -31.0, 22.0, 16.0),
            None,
            false,
        );
        put(legend("L  ENGINE  R"), rect(-371.0, -11.0, 42.0, 6.0), None, false);
        for x in [-371.0, -349.0] {
            put(Elem::Lamp(Fire, Some("FIRE\nPUSH")), rect(x, -3.0, 20.0, 16.0), None, false);
            put(Elem::Label("BURN\nTHRU", WARN.0, WARN.1), rect(x, 17.0, 20.0, 10.0), None, false);
        }
        // The right wing: LASER ARMED, the hydraulic pressure indicators (UTIL over PC1 and
        // PC2).
        put(
            Elem::Label("LASER\nARMED", CAUTION.0, CAUTION.1),
            rect(332.0, -66.0, 24.0, 14.0),
            None,
            false,
        );
        put(legend("UTIL"), rect(342.0, -42.0, 20.0, 6.0), None, false);
        put(Elem::Dial(Dial::Hydraulic(0)), rect(337.0, -34.0, 30.0, 30.0), None, true);
        for (k, label) in ["PC1", "PC2"].into_iter().enumerate() {
            let x = 331.0 + 26.0 * k as f32;
            put(legend(label), rect(x + 2.0, 0.0, 20.0, 6.0), None, false);
            put(Elem::Dial(Dial::Hydraulic(1 + k as u8)), rect(x, 8.0, 24.0, 24.0), None, true);
        }
        // The lower part, left: the standby instruments (2-inch), airspeed, attitude (the
        // layout's `adi`) and the altimeter over the angle of attack and the vertical velocity
        // (EMERG JETT modelled beside them).
        let col = |c: f32| -240.0 + 52.0 * c;
        put(Elem::Dial(Dial::Airspeed), rect(col(0.0), 111.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(col(2.0), 111.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::AoaUnits), rect(col(0.0), 163.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::Climb), rect(col(1.0), 163.0, 44.0, 44.0), None, true);
        // The landing gear lights, FLAP (lit while the flaps are down) beside the handle.
        put(Elem::GearLights, rect(-300.0, 200.0, 34.0, 26.0), None, false);
        put(
            Elem::Lamp(Flaps, Some("FLAP")),
            rect(-342.0, 200.0, 24.0, 14.0),
            Some(E::Action(Action::Flaps)),
            false,
        );
        // The emergency gear handle's striped plate and the hook switch's legend on the left.
        put(Elem::Hazard, rect(-362.0, 150.0, 30.0, 16.0), None, false);
        put(legend("EMERG LG"), rect(-362.0, 168.0, 30.0, 6.0), None, false);
        put(legend("HOOK"), rect(-326.0, 168.0, 20.0, 6.0), None, false);
        // Right: the clock over the cabin pressure altimeter, the engine monitor display, FUEL
        // QTY; the DTM receptacle's release over them (the game's flight menu).
        put(Elem::Dial(Dial::Clock), rect(84.0, 124.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::CabinAlt), rect(84.0, 172.0, 44.0, 44.0), None, true);
        put(
            Elem::StrikeEagle(crate::strike_eagle::Face::Emd),
            rect(149.0, 146.0, 68.0, 59.0),
            None,
            false,
        );
        put(Elem::Dial(Dial::FuelQuantity), rect(230.0, 135.0, 64.0, 82.0), None, false);
        put(legend("DTM RECEPTACLE"), rect(196.0, 108.0, 64.0, 6.0), None, false);
        put(
            legend("PUSH\nREL"),
            rect(160.0, 109.0, 24.0, 15.0),
            Some(E::Action(Action::Menu)),
            false,
        );
        // The caution lights panel outboard of FUEL QTY: the game's lights where the F-15E has
        // them (CHAFF, FLARE, FUEL LOW, ENGINE, FLT CONTR, AV BIT), the others unlit.
        let caution = |s| Elem::Label(s, CAUTION.0, CAUTION.1);
        for (k, elem) in [
            Elem::Label("PROGRAM", 45, 44),
            caution("MINIMUM"),
            Elem::Lamp(ChaffAct, Some("CHAFF")),
            Elem::Lamp(FlareAct, Some("FLARE")),
            caution("EMER BST ON"),
            caution("BST SYS MAL"),
            caution("NUCLEAR"),
            Elem::Lamp(LowFuel, Some("FUEL LOW")),
            caution("L GEN"),
            caution("R GEN"),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::Lamp(Fc, Some("FLT CONTR")),
            caution("HYD"),
            Elem::Lamp(Av, Some("AV BIT")),
            caution("DSPFLO LO"),
            caution("OXYGEN"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(304.0 + 27.0 * (k % 2) as f32, 142.0 + 11.0 * (k / 2) as f32, 25.0, 9.5);
            put(elem, r, None, false);
        }
        let unit = |side, screen| MfdUnit { side, screen, osbs: true };
        let mpd = 150.0;
        // The cold start panels (`cold::strike_eagle`; layout x across a console from its
        // middle at -/+ 3500, y aft from the consoles' front, read looking forward): the
        // engine panel on the left console outboard of the throttle, the generators aft and the INS
        // knob ahead on the right one.
        {
            use crate::cold::Key::F15e as C;
            use crate::cold::plates::Plate;
            use crate::cold::strike_eagle::{self as mud, Key as M};
            for (plate, at) in F15E_PLATES {
                let size = plate.size();
                put(Elem::ColdPlate(plate), rect(at.0, at.1, size.0, size.1), None, false);
            }
            let plate_at = |plate| F15E_PLATES.iter().find(|(p, _)| *p == plate).map(|p| p.1);
            let label = |k| Elem::Label(PanelKey::label(C(k)), 15, 5);
            for (plate, at, key) in [
                (Plate::F15eEngine, mud::MASTER[0], M::MasterL),
                (Plate::F15eEngine, mud::MASTER[1], M::MasterR),
                (Plate::F15eEngine, mud::JFS_ENABLE, M::JfsEnable),
                (Plate::F15eEngine, mud::JFS_HANDLE, M::Jfs),
                (Plate::F15eElec, mud::GEN[0], M::GenL),
                (Plate::F15eElec, mud::GEN[1], M::GenR),
            ] {
                let (x, y) = plate_at(plate).unwrap_or_default();
                let r = rect(x + at.0 - 7.0, y + at.1 - 9.0, 14.0, 18.0);
                put(label(key), r, Some(E::Cold(C(key))), false);
            }
            let (x, y) = plate_at(Plate::F15eEngine).unwrap_or_default();
            for (at, key) in mud::LIFT.into_iter().zip([M::Lift(false), M::Lift(true)]) {
                let d = mud::LIFT_SIZE;
                let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
                put(label(key), r, Some(E::Cold(C(key))), true);
            }
            let (at, d) = (mud::READY, mud::READY_SIZE);
            let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
            put(Elem::ColdLight(crate::cold::Light::F15eJfsReady), r, None, true);
            let (x, y) = plate_at(Plate::F15eIns).unwrap_or_default();
            let (at, d) = (mud::INS_KNOB, mud::INS_KNOB_SIZE);
            let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
            put(label(M::Ins(true)), r, Some(E::Cold(C(M::Ins(true)))), true);
        }

        Self {
            style: PanelStyle::F15e,
            items,
            adi: rect(col(1.0), 111.0, 44.0, 44.0),
            mfds: vec![
                unit(MfdSide::Left, rect(-MPD_X - mpd / 2.0, -mpd / 2.0, mpd, mpd)),
                unit(MfdSide::Right, rect(MPD_X - mpd / 2.0, -mpd / 2.0, mpd, mpd)),
                // (Low enough that its top row of buttons is seen under the UFC, which
                // stands 17 cm proud of the panel over it.)
                unit(MfdSide::Third, rect(-60.0, MPCD_TOP, 120.0, 120.0)),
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
