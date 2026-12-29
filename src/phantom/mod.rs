//! The F-4E Phantom II's own cockpit equipment (after the Heatblur F-4E manual's cockpit
//! chapters): the controls of its two cockpits and the state they latch in ([`PhantomPanel`]),
//! its lights and counters (lit from [`PhantomStatus`]), and its radar scope (`dscg`).
//!
//! The pilot's: the sight's mode knob on the scope's frame (its positions the HUD's modes: CAGE
//! NAV, A/G and A/A, the reticle out in OFF and STBY), the IN RANGE, HOLD ALT and WHEELS lights
//! and the range lights round the scope, the weapon management group (the station select
//! buttons: each selects the weapon on its station, lit green while that weapon is selected
//! and ARM under it with the master arm on; the master arm, the delivery mode and weapon
//! selector knobs, the head up display indicator lights, the missile status lights, the
//! Sparrows' CW power, the interlock, the selective jettison), the Pave Spike's range
//! indicator over the scope. The weapon systems officer's: the scope's mode knob on his
//! pedestal (`DscgMode`), the target designator set's panel under it, the SHOOT and the scope's
//! track light.
//!
//! The cockpit models name these controls `Phantom(<Key>)` (`cockpit3d::layout::Effect`), as
//! scripts do (`press=Phantom(Station(Li))`). Each seat's panel is its own (nothing on one
//! seat's panel shows in the other's).

pub mod dscg;

use bevy::prelude::*;

use crate::canvas::Canvas;
use crate::cockpit3d::{PanelKeys, PanelOut};
use crate::font::{Align, Fonts, stroke_text_at};
use crate::input::{Action, ActionEvent};
use crate::settings::AppState;

pub struct PhantomPlugin;

impl Plugin for PhantomPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PhantomPanel>()
            .init_resource::<PhantomStatus>()
            .add_message::<PressKey>()
            .add_systems(OnEnter(AppState::Flight), reset)
            .add_systems(
                Update,
                (gather, follow_hud, station_select)
                    .chain()
                    .after(crate::combat::CombatSystems)
                    .run_if(in_state(AppState::Flight)),
            );
    }
}

/// A new flight: the panel as the crew finds it.
fn reset(mut panel: ResMut<PhantomPanel>, mut status: ResMut<PhantomStatus>) {
    *panel = PhantomPanel::default();
    *status = PhantomStatus::default();
}

/// A script's press of an F-4E control (`press=Phantom(Station(Li))`).
#[derive(Message, Debug, Clone, Copy)]
pub struct PressKey(pub Key);

/// The station select buttons: the nose gun and the five pylons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Station {
    Gun,
    Lo,
    Li,
    Ctr,
    Ri,
    Ro,
}

pub const STATIONS: [Station; 6] =
    [Station::Gun, Station::Lo, Station::Li, Station::Ctr, Station::Ri, Station::Ro];

impl Station {
    pub fn label(self) -> &'static str {
        match self {
            Station::Gun => "GUN",
            Station::Lo => "LO",
            Station::Li => "LI",
            Station::Ctr => "CTR",
            Station::Ri => "RI",
            Station::Ro => "RO",
        }
    }

    /// The pylon's bay (the loadout's station order, `loadout::F4_STATIONS`); None the gun.
    pub fn bay(self) -> Option<usize> {
        match self {
            Station::Gun => None,
            Station::Lo => Some(0),
            Station::Li => Some(2),
            Station::Ctr => Some(6),
            Station::Ri => Some(10),
            Station::Ro => Some(12),
        }
    }
}

/// The sidewinders' rails (2L, 2R, 8L, 8R: the HEAT lights' order) and the Sparrow wells (4,
/// 3, 6, 7: the RDR lights') as bays; the rails in the order they fire.
const RAIL_BAYS: [usize; 4] = [1, 3, 9, 11];
const RAIL_ORDER: [usize; 4] = [0, 3, 1, 2];
const WELL_BAYS: [usize; 4] = [5, 4, 7, 8];
const CENTRE_BAY: usize = 6;
const SIDEWINDER: i32 = 0;
const SPARROW: i32 = crate::loadout::SPARROW as i32;
/// The selected weapon when it is the gun (`PhantomStatus::selected`).
pub const GUN: i32 = -2;

/// The lead computing sight's mode knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SightMode {
    Off,
    Stby,
    #[default]
    Cage,
    AirGnd,
    AirAir,
}
const SIGHT_MODES: [SightMode; 5] =
    [SightMode::Off, SightMode::Stby, SightMode::Cage, SightMode::AirGnd, SightMode::AirAir];
const SIGHT_LABELS: [&str; 5] = ["OFF", "STBY", "CAGE", "A/G", "A/A"];

impl SightMode {
    /// The HUD's mode it sets (0 NAV, 1 A-A, 2 A-G; None: the reticle out).
    fn hud(self) -> Option<u8> {
        match self {
            SightMode::Off | SightMode::Stby => None,
            SightMode::Cage => Some(0),
            SightMode::AirAir => Some(1),
            SightMode::AirGnd => Some(2),
        }
    }

    /// The reticle is up.
    pub fn on(self) -> bool {
        self.hud().is_some()
    }
}

/// The delivery mode knob's positions, clockwise from the left: the ARBCS's tosses, OFF (air
/// to air) at 11 o'clock, the WRCS's modes.
const DELIVERY_LABELS: [&str; 13] = [
    "INST\nO/S",
    "LOFT",
    "O/S",
    "T\nLAD",
    "TL",
    "OFF",
    "DIRECT",
    "TGT\nFIND",
    "DT",
    "DL",
    "L",
    "OFF\nSET",
    "AGM\n45",
];
const DELIVERY_OFF: u8 = 5;
/// The weapon selector knob's positions, clockwise.
const WEAPON_LABELS: [&str; 8] = ["AGM\n12", "BOMBS", "RKTS\nDISP", "ARM", "TV", "C", "B", "A"];
/// The selective jettison knob's.
const JETTISON_LABELS: [&str; 8] =
    ["L\nWING", "L\nAFT", "L\nFWD", "OFF", "STORES", "R\nFWD", "R\nAFT", "R\nWING"];
const JETTISON_OFF: u8 = 3;

/// The stations (bit k: station k of the loadout, 1 2A 2 2B 3 4 5 6 7 8B 8 8A 9) the selective
/// jettison knob's position lets go: a wing's pylons and rails, a Sparrow well, or every store
/// on the wings and the centreline (STORES).
fn jettison_stations(knob: u8) -> u32 {
    let bits = |s: &[u32]| s.iter().fold(0, |m, &k| m | 1 << k);
    match JETTISON_LABELS.get(knob as usize).copied().unwrap_or("OFF") {
        "L\nWING" => bits(&[0, 1, 2, 3]),
        "L\nAFT" => bits(&[5]),
        "L\nFWD" => bits(&[4]),
        "STORES" => bits(&[0, 1, 2, 3, 6, 9, 10, 11, 12]),
        "R\nFWD" => bits(&[8]),
        "R\nAFT" => bits(&[7]),
        "R\nWING" => bits(&[9, 10, 11, 12]),
        _ => 0,
    }
}
/// The Pave Spike's range indicator's mode knob.
const RANGE_MODE_LABELS: [&str; 3] = ["WRCS", "SET", "ROR"];

/// The back seat's scope's mode knob (`DSCG TEST` the test pattern, `RDR BIT` the radar's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DscgMode {
    Off,
    Stby,
    Test,
    Bit,
    #[default]
    Rdr,
    Tv,
}
const DSCG_MODES: [DscgMode; 6] =
    [DscgMode::Off, DscgMode::Stby, DscgMode::Test, DscgMode::Bit, DscgMode::Rdr, DscgMode::Tv];
const DSCG_LABELS: [&str; 6] = ["OFF", "STBY", "DSCG\nTEST", "RDR\nBIT", "RDR", "TV"];

/// The cursor and picture knobs on the back seat's scope, as the panel turns them (no effect).
const SCOPE_KNOB_STEPS: u8 = 6;

/// A control of either cockpit (see the module).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    // The pilot's: the scope's frame.
    SightMode,
    // The weapon management group.
    Station(Station),
    MasterArm,
    Delivery,
    WeaponSelector,
    NoseTail,
    CwPower,
    Interlock,
    Jettison,
    JettisonPush,
    // The range indicator's mode knob; the flight director group's reference switch.
    RangeMode,
    Reference,
    // The back seat's: the scope's mode knob and its picture knobs.
    DscgMode,
    Contrast,
    CursorRange,
    CursorOffset,
    Brightness,
    // The target designator control set.
    PodStow,
    LaserReady,
    PodPower,
    PodBit,
    PodReject,
    Acquisition,
    WrcsOut,
    InsOut,
    // The navigation mode selector switch by his BDHI.
    NavMode,
}

impl Key {
    /// Every key.
    pub fn all() -> Vec<Key> {
        let mut v = vec![Key::SightMode];
        v.extend(STATIONS.map(Key::Station));
        v.extend([
            Key::MasterArm,
            Key::Delivery,
            Key::WeaponSelector,
            Key::NoseTail,
            Key::CwPower,
            Key::Interlock,
            Key::Jettison,
            Key::JettisonPush,
            Key::RangeMode,
            Key::Reference,
            Key::DscgMode,
            Key::Contrast,
            Key::CursorRange,
            Key::CursorOffset,
            Key::Brightness,
            Key::PodStow,
            Key::LaserReady,
            Key::PodPower,
            Key::PodBit,
            Key::PodReject,
            Key::Acquisition,
            Key::WrcsOut,
            Key::InsOut,
            Key::NavMode,
        ]);
        v
    }

    pub fn parse(s: &str) -> Option<Key> {
        let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        Key::all().into_iter().find(|k| format!("{k:?}") == s)
    }

    /// How the control is modelled (the cockpit model's `kind`): `knob` a rotary knob (its
    /// legends on a plate round it, `Elem::PhantomPlate`), `switch` a toggle switch (its
    /// legends on its plate), `lamp` a lit pushbutton that stays in, `cap` a pushbutton or
    /// a station select button (lit by what it selected).
    pub fn kind(self) -> &'static str {
        match self {
            Key::SightMode
            | Key::Delivery
            | Key::WeaponSelector
            | Key::Jettison
            | Key::RangeMode
            | Key::DscgMode
            | Key::Contrast
            | Key::CursorRange
            | Key::CursorOffset
            | Key::Brightness => "knob",
            Key::MasterArm
            | Key::NoseTail
            | Key::CwPower
            | Key::Interlock
            | Key::Reference
            | Key::Acquisition
            | Key::NavMode => "switch",
            Key::PodStow | Key::LaserReady | Key::PodPower | Key::WrcsOut | Key::InsOut => "lamp",
            Key::Station(_) | Key::JettisonPush | Key::PodBit | Key::PodReject => "cap",
        }
    }

    /// Its legend (the panel's English).
    pub fn label(self) -> &'static str {
        match self {
            Key::SightMode => "MODE",
            Key::Station(s) => s.label(),
            Key::MasterArm => "MASTER\nARM",
            Key::Delivery => "DELIVERY\nMODE",
            Key::WeaponSelector => "WPN\nSEL",
            Key::NoseTail => "ARM",
            Key::CwPower => "RDR MSL",
            Key::Interlock => "INTLK",
            Key::Jettison => "SEL\nJETT",
            Key::JettisonPush => "PUSH\nTO\nJETT",
            Key::RangeMode => "RNG",
            Key::Reference => "REF",
            Key::DscgMode => "MODE",
            Key::Contrast => "CONTR",
            Key::CursorRange => "RNG",
            Key::CursorOffset => "OFS",
            Key::Brightness => "BRT",
            Key::PodStow => "STOW",
            Key::LaserReady => "LSR\nRDY",
            Key::PodPower => "PWR\nON",
            Key::PodBit => "BIT",
            Key::PodReject => "REJ\nOVRD",
            Key::Acquisition => "ACQ",
            Key::WrcsOut => "WRCS\nOUT",
            Key::InsOut => "INS\nOUT",
            Key::NavMode => "NAV\nMODE",
        }
    }

    /// The tooltip's message: what it does in the game.
    pub fn tip(self) -> &'static str {
        match self {
            Key::SightMode => "tip-f4-sight-mode",
            Key::Station(Station::Gun) => "tip-f4-gun-station",
            Key::Station(_) => "tip-f4-station",
            Key::MasterArm => "tip-f4-master-arm",
            Key::CwPower => "tip-f4-cw-power",
            Key::DscgMode => "tip-f4-dscg-mode",
            Key::Acquisition => "tip-f4-acquisition",
            Key::Delivery
            | Key::WeaponSelector
            | Key::NoseTail
            | Key::Interlock
            | Key::Jettison
            | Key::JettisonPush
            | Key::RangeMode
            | Key::Reference
            | Key::Contrast
            | Key::CursorRange
            | Key::CursorOffset
            | Key::Brightness
            | Key::PodStow
            | Key::LaserReady
            | Key::PodPower
            | Key::PodBit
            | Key::PodReject
            | Key::WrcsOut
            | Key::InsOut
            | Key::NavMode => "tip-a6-no-effect",
        }
    }

    /// A knob turning further than the cockpit's usual 2.6 rad from its first position to its
    /// last (rad): the many-position ones, as round their real plates.
    pub fn sweep(self) -> Option<f32> {
        match self {
            Key::Delivery => Some(5.2),
            Key::WeaponSelector => Some(4.4),
            Key::Jettison => Some(4.4),
            Key::DscgMode => Some(3.6),
            _ => None,
        }
    }

    /// A knob's position legends, clockwise (its plate's).
    pub fn legends(self) -> &'static [&'static str] {
        match self {
            Key::SightMode => &SIGHT_LABELS,
            Key::Delivery => &DELIVERY_LABELS,
            Key::WeaponSelector => &WEAPON_LABELS,
            Key::Jettison => &JETTISON_LABELS,
            Key::RangeMode => &RANGE_MODE_LABELS,
            Key::DscgMode => &DSCG_LABELS,
            Key::Contrast | Key::CursorRange | Key::CursorOffset | Key::Brightness => {
                &["0", "2", "4", "6", "8", "10"]
            }
            _ => &[],
        }
    }

    /// A switch's legends, its first position (up) first.
    pub fn switch_legends(self) -> &'static [&'static str] {
        match self {
            Key::MasterArm => &["ARM", "SAFE"],
            Key::NoseTail => &["NOSE&TAIL", "SAFE", "TAIL"],
            Key::CwPower => &["CW ON", "STBY", "OFF"],
            Key::Interlock => &["IN", "OUT"],
            Key::Reference => &["STBY", "PRIM"],
            Key::Acquisition => &["12-VIS", "WRCS", "9-VIS"],
            Key::NavMode => &["UHF/TAC", "VOR/TAC", "NAV COMP"],
            _ => &[],
        }
    }
}

impl crate::cockpit3d::PanelKey for Key {
    fn kind(self) -> &'static str {
        Key::kind(self)
    }
    fn label(self) -> &'static str {
        Key::label(self)
    }
    fn tip(self) -> &'static str {
        Key::tip(self)
    }
}

/// The state the F-4E's controls latch in (the seat's own panel).
#[derive(Resource, Clone, PartialEq, Debug)]
pub struct PhantomPanel {
    pub sight: SightMode,
    pub master_arm: bool,
    pub delivery: u8,
    pub weapon_selector: u8,
    /// Nose and tail (0), safe, tail.
    pub nose_tail: u8,
    /// CW ON (0), STBY, OFF.
    pub cw: u8,
    pub interlock_out: bool,
    pub jettison: u8,
    pub range_mode: u8,
    pub reference_prim: bool,
    pub dscg: DscgMode,
    /// The back seat's scope's contrast, cursor range and offset, brightness knobs.
    pub scope_knobs: [u8; 4],
    pub pod_stowed: bool,
    pub laser_ready: bool,
    pub pod_power: bool,
    pub pod_bit: u8,
    /// 12-VIS (0), WRCS, 9-VIS.
    pub acquisition: u8,
    pub wrcs_out: bool,
    pub ins_out: bool,
    pub nav_mode: u8,
    /// This seat is the back seat (`gather` keeps it).
    pub wso: bool,
    /// A station button pressed: its weapon is being selected (`station_select`), the weapon
    /// key pressed so many times so far.
    pub want: Option<Station>,
    pub tries: u8,
}

impl Default for PhantomPanel {
    fn default() -> Self {
        Self {
            sight: SightMode::default(),
            master_arm: true,
            delivery: DELIVERY_OFF,
            weapon_selector: 1,
            nose_tail: 0,
            cw: 0,
            interlock_out: false,
            jettison: JETTISON_OFF,
            range_mode: 0,
            reference_prim: true,
            dscg: DscgMode::default(),
            scope_knobs: [3, 3, 3, 3],
            pod_stowed: false,
            laser_ready: true,
            pod_power: true,
            pod_bit: 1,
            acquisition: 0,
            wrcs_out: false,
            ins_out: false,
            nav_mode: 1,
            wso: false,
            want: None,
            tries: 0,
        }
    }
}

fn next<T: Copy + PartialEq>(all: &[T], v: T) -> T {
    let i = all.iter().position(|x| *x == v).unwrap_or(0);
    all[(i + 1) % all.len()]
}

fn index<T: PartialEq>(all: &[T], v: T) -> u8 {
    all.iter().position(|x| *x == v).unwrap_or(0) as u8
}

/// The next of `n` positions.
fn step(v: u8, n: usize) -> u8 {
    ((v as usize + 1) % n) as u8
}

impl PhantomPanel {
    /// A control pressed: its new state, and what it does besides.
    pub fn press(&mut self, key: Key) -> Option<PanelOut> {
        match key {
            Key::SightMode => {
                self.sight = next(&SIGHT_MODES, self.sight);
                return self.sight.hud().map(PanelOut::HudMode);
            }
            Key::Station(s) => {
                self.want = Some(s);
                self.tries = 0;
            }
            Key::MasterArm => self.master_arm = !self.master_arm,
            Key::Delivery => self.delivery = step(self.delivery, DELIVERY_LABELS.len()),
            Key::WeaponSelector => {
                self.weapon_selector = step(self.weapon_selector, WEAPON_LABELS.len())
            }
            Key::NoseTail => self.nose_tail = step(self.nose_tail, 3),
            Key::CwPower => self.cw = step(self.cw, 3),
            Key::Interlock => self.interlock_out = !self.interlock_out,
            Key::Jettison => self.jettison = step(self.jettison, JETTISON_LABELS.len()),
            // PUSH TO JETT: the stations the selective jettison knob is at.
            Key::JettisonPush => {
                let mask = jettison_stations(self.jettison);
                return (mask != 0).then_some(PanelOut::Jettison(mask));
            }
            Key::PodBit | Key::PodReject => {
                if key == Key::PodBit {
                    self.pod_bit = self.pod_bit % 4 + 1;
                }
            }
            Key::RangeMode => self.range_mode = step(self.range_mode, RANGE_MODE_LABELS.len()),
            Key::Reference => self.reference_prim = !self.reference_prim,
            Key::DscgMode => {
                self.dscg = next(&DSCG_MODES, self.dscg);
                use crate::avionics::Format;
                use crate::mfd::{MfdCmd, MfdSide};
                // RDR: the radar's picture back from the pod's; TV: the pod's.
                return match self.dscg {
                    DscgMode::Rdr => {
                        Some(PanelOut::Mfd(MfdCmd::Format(MfdSide::Left, Format::Fcr)))
                    }
                    DscgMode::Tv => Some(PanelOut::Mfd(MfdCmd::Format(MfdSide::Left, Format::Tgp))),
                    _ => None,
                };
            }
            Key::Contrast | Key::CursorRange | Key::CursorOffset | Key::Brightness => {
                let i = scope_knob(key);
                self.scope_knobs[i] = step(self.scope_knobs[i], SCOPE_KNOB_STEPS as usize);
            }
            Key::PodStow => self.pod_stowed = !self.pod_stowed,
            Key::LaserReady => self.laser_ready = !self.laser_ready,
            Key::PodPower => self.pod_power = !self.pod_power,
            Key::Acquisition => {
                self.acquisition = step(self.acquisition, 3);
                // 12-VIS: the pod looks along the sight's line, ahead.
                if self.acquisition == 0 {
                    return Some(PanelOut::Action(Action::CamAhead));
                }
            }
            Key::WrcsOut => self.wrcs_out = !self.wrcs_out,
            Key::InsOut => self.ins_out = !self.ins_out,
            Key::NavMode => self.nav_mode = step(self.nav_mode, 3),
        }
        None
    }

    /// A lit pushbutton stays in.
    pub fn latched(&self, key: Key) -> bool {
        match key {
            Key::PodStow => self.pod_stowed,
            Key::LaserReady => self.laser_ready && self.pod_power,
            Key::PodPower => self.pod_power,
            Key::WrcsOut => self.wrcs_out,
            Key::InsOut => self.ins_out,
            _ => false,
        }
    }

    /// A switch's or knob's position and how many it has: a switch's first is up, a knob's is
    /// fully anticlockwise. None for the buttons.
    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        let two = |up: bool| Some((!up as u8, 2));
        let n = |v: u8, all: &[&str]| Some((v, all.len() as u8));
        match key {
            Key::SightMode => Some((index(&SIGHT_MODES, self.sight), SIGHT_MODES.len() as u8)),
            Key::Delivery => n(self.delivery, &DELIVERY_LABELS),
            Key::WeaponSelector => n(self.weapon_selector, &WEAPON_LABELS),
            Key::Jettison => n(self.jettison, &JETTISON_LABELS),
            Key::RangeMode => n(self.range_mode, &RANGE_MODE_LABELS),
            Key::DscgMode => Some((index(&DSCG_MODES, self.dscg), DSCG_MODES.len() as u8)),
            Key::Contrast | Key::CursorRange | Key::CursorOffset | Key::Brightness => {
                Some((self.scope_knobs[scope_knob(key)], SCOPE_KNOB_STEPS))
            }
            Key::MasterArm => two(self.master_arm),
            Key::Interlock => two(!self.interlock_out),
            Key::Reference => two(!self.reference_prim),
            Key::NoseTail => Some((self.nose_tail, 3)),
            Key::CwPower => Some((self.cw, 3)),
            Key::Acquisition => Some((self.acquisition, 3)),
            Key::NavMode => Some((self.nav_mode, 3)),
            _ => None,
        }
    }
}

fn scope_knob(key: Key) -> usize {
    match key {
        Key::Contrast => 0,
        Key::CursorRange => 1,
        Key::CursorOffset => 2,
        _ => 3,
    }
}

impl PanelKeys for PhantomPanel {
    type Key = Key;
    fn press(&mut self, key: Key) -> Option<PanelOut> {
        PhantomPanel::press(self, key)
    }
    fn latched(&self, key: Key) -> bool {
        PhantomPanel::latched(self, key)
    }
    fn position(&self, key: Key) -> Option<(u8, u8)> {
        PhantomPanel::position(self, key)
    }
}

/// What the rest of the aircraft tells the panel's lights and counters (`gather`).
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct PhantomStatus {
    /// The stations' weapons and rounds (the loadout's station order; -1 empty).
    pub bays: Vec<(i32, i32)>,
    /// The selected weapon (`GUN` the gun; None nothing).
    pub selected: Option<i32>,
    pub gear_up: bool,
    /// Slow with the gear up, in the air.
    pub wheels: bool,
    /// Locked, and the selected missile's ranges: inside them, and the shoot cue.
    pub locked: bool,
    pub in_range: bool,
    pub shoot: bool,
    pub hold_alt: bool,
    /// The Shrike selected: the radar site its seeker has (the simulation's object), boxed on
    /// the RWR scope.
    pub shrike: Option<usize>,
    /// The scope's range (nautical miles).
    pub range_nm: f32,
    /// The pod's slant range (feet).
    pub pod_ft: Option<f32>,
    /// True airspeed and ground speed (knots).
    pub tas: f32,
    pub ground_speed: f32,
}

impl PhantomStatus {
    fn bay(&self, b: usize) -> (i32, i32) {
        self.bays.get(b).copied().unwrap_or((-1, 0))
    }

    /// A station holds the selected weapon (the gun: the gun selected).
    pub fn selected(&self, s: Station) -> bool {
        match (s.bay(), self.selected) {
            (None, Some(w)) => w == GUN,
            (Some(b), Some(w)) => {
                let (bw, n) = self.bay(b);
                bw == w && n > 0
            }
            _ => false,
        }
    }

    /// The Sidewinder rail to fire next (0..4, the HEAT lights' order), once the gear is up.
    pub fn next_rail(&self) -> Option<usize> {
        if !self.gear_up {
            return None;
        }
        RAIL_ORDER.into_iter().find(|&k| {
            let (w, n) = self.bay(RAIL_BAYS[k]);
            w == SIDEWINDER && n > 0
        })
    }

    /// A Sparrow in well `k` (the RDR lights' order).
    pub fn sparrow(&self, k: usize) -> bool {
        let (w, n) = self.bay(WELL_BAYS[k]);
        w == SPARROW && n > 0
    }
}

/// Gathers `PhantomStatus` and which seat this is.
#[allow(clippy::too_many_arguments)]
fn gather(
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    aircraft: Query<
        (&crate::flight::Aircraft, &crate::world::WorldPos),
        With<crate::flight::Player>,
    >,
    cues: Res<crate::hud::HudCues>,
    aa: Option<Res<crate::aa_radar::AaRadar>>,
    mfd: Res<crate::mfd::MfdState>,
    cam: Res<crate::mfd::TrackCam>,
    mut status: ResMut<PhantomStatus>,
    mut panel: ResMut<PhantomPanel>,
) {
    if settings.aircraft != crate::aircraft::AircraftKind::F4E {
        return;
    }
    let wso = settings.cockpit().0 == crate::cockpit3d::layout::PanelStyle::F4eWso;
    if panel.wso != wso {
        panel.wso = wso;
    }
    let mut s = PhantomStatus::default();
    if let Some(c) = combat.as_deref() {
        let (bays, cur) = c.sim.bays();
        s.bays = bays.to_vec();
        s.selected = if c.sim.gun_selected() {
            Some(GUN)
        } else {
            bays.get(cur).map(|b| b.0).filter(|w| *w >= 0)
        };
    }
    let own = aircraft.single().ok();
    if let Some((a, _)) = own {
        s.gear_up = !a.gear_down;
        s.wheels = !a.gear_down && !a.on_ground && a.knots() < 200.0;
        s.tas = a.knots();
        s.ground_speed = a.knots() * a.euler().1.cos();
    }
    let av = &mfd.av;
    s.range_nm = if av.format(crate::mfd::MfdSide::Left) == crate::avionics::Format::Gm {
        av.gm_range_km() / 1.852
    } else {
        av.fcr_range_m() / 1852.0
    };
    s.pod_ft = cam.range_km.map(|km| km * 3280.84);
    let track = aa.as_deref().filter(|r| r.on).and_then(|r| r.track);
    if let Some(t) = track {
        s.locked = true;
        if let Some(z) = cues.launch_zone {
            let inside = z.zone_km.is_some_and(|(lo, hi)| (lo..=hi).contains(&z.range_km));
            s.in_range = inside;
            s.shoot = z.shoot;
            // Hold altitude for a snap-up: high, the target far above, out of range.
            let own_ft = own.map_or(0.0, |(_, p)| p.0.y as f32 * 3.28084);
            let above_ft = t.alt * 3.28084 - own_ft;
            let beyond = z.zone_km.is_none_or(|(_, hi)| z.range_km > hi);
            s.hold_alt = own_ft > 32_000.0 && above_ft > 8_000.0 && beyond;
        }
    }
    // The Shrike's radar: heard by its seeker, not the F-4's radar (no track light).
    if cues.shrike {
        s.shrike = combat.as_deref().and_then(|c| c.sim.targeting().ground);
        if let Some(z) = cues.launch_zone {
            s.in_range = z.zone_km.is_some_and(|(lo, hi)| (lo..=hi).contains(&z.range_km));
            s.shoot = z.shoot;
        }
    }
    if *status != s {
        *status = s;
    }
}

/// The sight's mode knob follows the HUD's mode changed by its keys (in CAGE, A/G or A/A).
fn follow_hud(
    settings: Res<crate::settings::Settings>,
    hud: Res<crate::hud::HudState>,
    mut panel: ResMut<PhantomPanel>,
) {
    if settings.aircraft != crate::aircraft::AircraftKind::F4E || !panel.sight.on() {
        return;
    }
    let sight = match hud.mode {
        crate::hud::HudMode::Nav => SightMode::Cage,
        crate::hud::HudMode::Air => SightMode::AirAir,
        crate::hud::HudMode::Gnd => SightMode::AirGnd,
    };
    if panel.sight != sight {
        panel.sight = sight;
    }
}

/// Seconds between the weapon key's presses while a station button selects its weapon (the
/// selection to have moved), and the most presses (round all the weapons).
const SELECT_WAIT: f32 = 0.2;
const SELECT_TRIES: u8 = 16;

/// A station button pressed: the weapon key steps through the weapons until the station's
/// is selected (none if the station is empty or its weapon cannot be selected now).
fn station_select(
    time: Res<Time>,
    status: Res<PhantomStatus>,
    mut panel: ResMut<PhantomPanel>,
    mut actions: MessageWriter<ActionEvent>,
    mut wait: Local<f32>,
) {
    let Some(s) = panel.want else {
        *wait = 0.0;
        return;
    };
    let target = match s.bay() {
        None => Some(GUN),
        Some(b) => Some(status.bay(b)).filter(|(w, n)| *w >= 0 && *n > 0).map(|(w, _)| w),
    };
    let Some(target) = target else {
        panel.want = None;
        return;
    };
    if status.selected == Some(target) || panel.tries >= SELECT_TRIES {
        panel.want = None;
        return;
    }
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        *wait = SELECT_WAIT;
        panel.tries += 1;
        actions.write(ActionEvent(Action::SelectWeapon));
    }
}

/// The F-4E's lights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Light {
    /// Round the pilot's scope.
    InRange,
    HoldAlt,
    Wheels,
    /// The range lights' window (5 to 200 miles, the scope's lit).
    RangeLights,
    /// The head up display indicator panel: radar or heat missiles selected, the gun, master
    /// arm.
    Radar,
    Heat,
    Gun,
    Arm,
    /// The missile status lights: HEAT the rails 2L, 2R, 8L, 8R; RDR the wells 4, 3, 6, 7.
    HeatRail(u8),
    RdrWell(u8),
    /// The centreline store aboard.
    ClTank,
    /// The back seat's: shoot, and the scope's T (track) and H (home on jam) lamps.
    Shoot,
    Track,
    Hoj,
}

#[cfg_attr(not(test), allow(dead_code))]
pub const LIGHTS: [Light; 20] = [
    Light::InRange,
    Light::HoldAlt,
    Light::Wheels,
    Light::RangeLights,
    Light::Radar,
    Light::Heat,
    Light::Gun,
    Light::Arm,
    Light::HeatRail(0),
    Light::HeatRail(1),
    Light::HeatRail(2),
    Light::HeatRail(3),
    Light::RdrWell(0),
    Light::RdrWell(1),
    Light::RdrWell(2),
    Light::RdrWell(3),
    Light::ClTank,
    Light::Shoot,
    Light::Track,
    Light::Hoj,
];

impl Light {
    pub fn label(self) -> &'static str {
        match self {
            Light::InRange => "I\nN\n \nR\nA\nN\nG\nE",
            Light::HoldAlt => "H\nO\nL\nD\n \nA\nL\nT",
            Light::Wheels => "WHEELS",
            Light::RangeLights => "RANGE",
            Light::Radar => "RADAR",
            Light::Heat => "HEAT",
            Light::Gun => "GUN",
            Light::Arm => "ARM",
            Light::HeatRail(_) => "HEAT",
            Light::RdrWell(_) => "RDR",
            Light::ClTank => "CL\nTK",
            Light::Shoot => "SHOOT",
            Light::Track => "T",
            Light::Hoj => "H",
        }
    }

    /// The tooltip's text: when it lights (None: no tooltip).
    pub fn tip(self) -> Option<&'static str> {
        Some(match self {
            Light::InRange => "tip-f4-in-range",
            Light::HoldAlt => "tip-f4-hold-alt",
            Light::Wheels => "tip-f4-wheels",
            Light::RangeLights => "tip-f4-range-lights",
            Light::Radar | Light::Heat | Light::Gun | Light::Arm => "tip-f4-weapon-lights",
            Light::HeatRail(_) | Light::RdrWell(_) => "tip-f4-missile-lights",
            Light::Shoot => "tip-f4-shoot",
            Light::Track => "tip-f4-track",
            Light::ClTank | Light::Hoj => return None,
        })
    }
}

/// Whether a light is lit (`blink`: the flashing ones' phase).
pub fn lit(light: Light, panel: &PhantomPanel, status: &PhantomStatus, blink: bool) -> bool {
    match light {
        Light::InRange => status.in_range,
        Light::HoldAlt => status.hold_alt,
        Light::Wheels => status.wheels && blink,
        Light::RangeLights => true,
        Light::Radar => status.selected == Some(SPARROW),
        Light::Heat => status.selected == Some(SIDEWINDER),
        Light::Gun => status.selected == Some(GUN),
        Light::Arm => panel.master_arm,
        Light::HeatRail(k) => status.next_rail() == Some(k as usize),
        Light::RdrWell(k) => panel.cw == 0 && status.sparrow(k as usize),
        Light::ClTank => status.bay(CENTRE_BAY).0 >= 0 && status.bay(CENTRE_BAY).1 > 0,
        Light::Shoot => status.shoot,
        Light::Track => status.locked,
        Light::Hoj => false,
    }
}

/// The F-4E's counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Readout {
    /// The Pave Spike's slant range (hundreds of feet), red.
    PodRange,
    /// True airspeed, ground speed (knots).
    Tas,
    GroundSpeed,
}

impl Readout {
    pub fn label(self) -> &'static str {
        match self {
            Readout::PodRange => "RANGE X100",
            Readout::Tas => "TAS",
            Readout::GroundSpeed => "GROUND SPEED",
        }
    }

    pub fn tip(self) -> Option<&'static str> {
        match self {
            Readout::PodRange => Some("tip-f4-pod-range"),
            Readout::Tas | Readout::GroundSpeed => None,
        }
    }
}

/// A counter's figures.
pub fn readout(r: Readout, status: &PhantomStatus) -> String {
    match r {
        Readout::PodRange => {
            format!(
                "{:03}",
                status.pod_ft.map_or(0, |ft| (ft / 100.0).round().clamp(0.0, 999.0) as u32)
            )
        }
        Readout::Tas => format!("{:04}", status.tas.round().clamp(0.0, 9999.0) as u32),
        Readout::GroundSpeed => {
            format!("{:04}", status.ground_speed.round().clamp(0.0, 9999.0) as u32)
        }
    }
}

/// Palette colours of the faces: black, white legends, the dark caps, the station buttons'
/// lit green and their ARM's amber, the missile lights' blue, the warning red, the counters'
/// LED red.
const BLACK: u8 = 5;
const WHITE: u8 = 15;
const GREY: u8 = 7;
const DIM: u8 = 8;
const CAP: u8 = 38;
const LIT_GREEN: u8 = 10;
const AMBER: u8 = 19;
const AMBER_OFF: u8 = 6;
const BLUE: u8 = 11;
const BLUE_OFF: u8 = 36;
const RED: u8 = 41;
const RED_OFF: u8 = 43;
const LED: u8 = 13;
const LED_OFF: u8 = 16;
const YELLOW: u8 = 86;

/// The stroke font's advance per character (fractions of its height), to fit text.
const ADVANCE: f32 = 1.05;

/// The height text `s` takes at most to fit `width` (its longest line), and at most `h`.
fn fit(s: &str, width: f32, h: f32) -> f32 {
    let n = s.lines().map(|l| l.chars().count()).max().unwrap_or(1).max(1) as f32;
    h.min(width / (n * ADVANCE))
}

/// Stroke text centred at `(x, y)` (texels), lines apart by `h * 1.35`.
fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, ink: u8) {
    let lines: Vec<&str> = s.lines().collect();
    let pitch = h * 1.35;
    let top = y - pitch * (lines.len() as f32 - 1.0) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        let pen = (h / 7.0).max(1.0);
        stroke_text_at(c, x, top + pitch * i as f32, line, h, pen, ink, Align::Centre);
    }
}

/// A knob position's angle (radians clockwise from up), as the cockpit turns it
/// (`cockpit3d::controls`: a radian apart, at most 2.6 from the first to the last).
pub fn knob_angle(i: u8, n: u8, sweep: Option<f32>) -> f32 {
    let n = n.max(2) as f32;
    let step = (sweep.unwrap_or(2.6) / (n - 1.0)).min(1.0);
    (i as f32 - (n - 1.0) / 2.0) * step
}

/// A control's face in the instrument atlas (rectangle `r`, `k` texels per millimetre). True
/// if it glows.
pub fn draw_control(
    c: &mut Canvas,
    fonts: &Fonts,
    r: [i32; 4],
    key: Key,
    panel: &PhantomPanel,
    status: &PhantomStatus,
    k: i32,
) -> bool {
    let [x, y, w, h] = r;
    let (xf, yf, wf, hf) = (x as f32, y as f32, w as f32, h as f32);
    let centre = Vec2::new(xf + wf / 2.0, yf + hf / 2.0);
    let rad = w.min(h) as f32 / 2.0;
    let pen = k as f32;
    match (key.kind(), key) {
        ("cap", Key::Station(s)) => {
            // The upper half the station's name, pale green while its weapon is selected; the
            // lower half ARM, amber with the master arm on too.
            let sel = status.selected(s);
            let arm = sel && panel.master_arm;
            c.fill_rect(x, y, w, h, BLACK);
            let half = h / 2;
            c.fill_rect(x + k, y + k, w - 2 * k, half - k, if sel { LIT_GREEN } else { CAP });
            text(
                c,
                centre.x,
                yf + half as f32 / 2.0 + pen * 0.5,
                s.label(),
                hf * 0.26,
                if sel { BLACK } else { GREY },
            );
            text(
                c,
                centre.x,
                yf + half as f32 * 1.5,
                "ARM",
                hf * 0.24,
                if arm { AMBER } else { AMBER_OFF },
            );
            sel || arm
        }
        ("lamp", _) => {
            let on = panel.latched(key);
            c.fill_rect(x, y, w, h, BLACK);
            c.fill_rect(x + k, y + k, w - 2 * k, h - 2 * k, CAP);
            let inner = [x + 2 * k, y + 2 * k, w - 4 * k, h - 4 * k];
            crate::panel::draw_label(
                c,
                fonts,
                inner,
                key.label(),
                if on { 47 } else { GREY },
                CAP,
                3,
            );
            on
        }
        ("switch", _) => {
            // The plate under the lever: its legends over and under it (the third beside), the
            // master arm's on yellow and black stripes.
            if key == Key::MasterArm {
                let band = 4 * k;
                for yy in 0..h {
                    for xx in 0..w {
                        c.set(x + xx, y + yy, if (xx + yy) / band % 2 == 0 { 18 } else { BLACK });
                    }
                }
                c.fill_rect(x + 2 * k, y + k, w - 4 * k, (hf * 0.22) as i32, BLACK);
                c.fill_rect(
                    x + 2 * k,
                    y + h - k - (hf * 0.16) as i32,
                    w - 4 * k,
                    (hf * 0.16) as i32,
                    BLACK,
                );
            } else {
                c.fill_rect(x, y, w, h, BLACK);
            }
            let legends = key.switch_legends();
            let room = wf * 0.92;
            let name = if key == Key::MasterArm {
                "MASTER ARM".to_string()
            } else {
                key.label().replace('\n', " ")
            };
            text(c, centre.x, yf + hf * 0.1, &name, fit(&name, room, hf * 0.1), WHITE);
            if let Some(first) = legends.first() {
                text(c, centre.x, yf + hf * 0.27, first, fit(first, room, hf * 0.1), WHITE);
            }
            if legends.len() == 3 {
                // The middle one beside the lever.
                let x = centre.x + wf * 0.3;
                text(c, x, centre.y, legends[1], fit(legends[1], wf * 0.38, hf * 0.08), WHITE);
            }
            if let Some(last) = legends.last().filter(|_| legends.len() > 1) {
                text(c, centre.x, yf + hf * 0.9, last, fit(last, room, hf * 0.1), WHITE);
            }
            false
        }
        ("knob", _) => {
            // The knob's top: black, a white index line out to its rim (the knob turns).
            c.fill_rect(x, y, w, h, BLACK);
            c.ring(centre, rad * 0.86, pen, DIM);
            c.stroke(
                centre - Vec2::Y * rad * 0.15,
                centre - Vec2::Y * (rad * 0.92),
                pen * 1.6,
                WHITE,
            );
            false
        }
        _ => {
            // A pushbutton: the jettison's red PUSH TO JETT, the grey keys.
            let (back, ink) = if key == Key::JettisonPush { (RED, WHITE) } else { (GREY, BLACK) };
            c.fill_rect(x, y, w, h, BLACK);
            c.fill_rect(x + k, y + k, w - 2 * k, h - 2 * k, back);
            let inner = [x + 2 * k, y + 2 * k, w - 4 * k, h - 4 * k];
            crate::panel::draw_label(c, fonts, inner, key.label(), ink, back, 3);
            false
        }
    }
}

/// A knob's plate round it: its legends at its positions' angles, a tick at each, its name
/// under it (the plate `r` square; the knob a little under half its width across).
pub fn draw_plate(c: &mut Canvas, r: [i32; 4], key: Key, k: i32) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, BLACK);
    let centre = Vec2::new(x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
    let half = w.min(h) as f32 / 2.0;
    let legends = key.legends();
    let n = legends.len() as u8;
    // Each legend as large as the room between its neighbours allows.
    let step = if n > 1 {
        (knob_angle(1, n, key.sweep()) - knob_angle(0, n, key.sweep())).abs()
    } else {
        1.0
    };
    let ring = half * 0.74;
    let room = (step * ring * 1.1).min(half * 0.62);
    for (i, label) in legends.iter().enumerate() {
        let a = knob_angle(i as u8, n, key.sweep());
        let d = Vec2::new(a.sin(), -a.cos());
        c.stroke(centre + d * half * 0.46, centre + d * half * 0.54, k as f32, WHITE);
        let lines = label.lines().count() as f32;
        let size = fit(label, room, (half * 0.12).min(half * 0.3 / lines)).max(2.5 * k as f32);
        let q = centre + d * (ring + if lines > 1.0 { half * 0.04 } else { 0.0 });
        text(c, q.x, q.y, label, size, WHITE);
    }
    let size = half * 0.12;
    let name = key.label().replace('\n', " ");
    if key.legends().len() < 8 {
        text(c, centre.x, centre.y + half * 0.8, &name, size * 0.9, YELLOW);
    }
}

/// A light's face: its legend dark on the lit lamp, pale on the dark one (the HEAT and RDR
/// lights blue, the range lights a window of the six ranges, the current one lit green).
pub fn draw_light(
    c: &mut Canvas,
    r: [i32; 4],
    light: Light,
    on: bool,
    status: &PhantomStatus,
) -> bool {
    let [x, y, w, h] = r;
    let (xf, yf, wf, hf) = (x as f32, y as f32, w as f32, h as f32);
    c.fill_rect(x, y, w, h, BLACK);
    let centre = Vec2::new(xf + wf / 2.0, yf + hf / 2.0);
    match light {
        Light::RangeLights => {
            // 5 10 25 50 100 200 in a row, the scope's range lit.
            let ranges = [5.0f32, 10.0, 25.0, 50.0, 100.0, 200.0];
            let lit = ranges.iter().position(|r| (r - status.range_nm).abs() < 1.0);
            let cell = wf / ranges.len() as f32;
            for (i, r) in ranges.iter().enumerate() {
                let ink = if Some(i) == lit { LIT_GREEN } else { 44 };
                let s = format!("{r}");
                text(
                    c,
                    xf + cell * (i as f32 + 0.5),
                    centre.y,
                    &s,
                    fit(&s, cell * 0.85, hf * 0.55),
                    ink,
                );
            }
            lit.is_some()
        }
        Light::InRange | Light::HoldAlt => {
            let lines = light.label().lines().count() as f32;
            let size = (hf / lines / 1.45).min(wf * 0.5);
            text(c, centre.x, centre.y, light.label(), size, if on { YELLOW } else { DIM });
            on
        }
        Light::Wheels => {
            c.fill_rect(x + 1, y + 1, w - 2, h - 2, if on { RED } else { RED_OFF });
            text(c, centre.x, centre.y, light.label(), hf * 0.45, if on { 90 } else { 54 });
            on
        }
        Light::Radar
        | Light::Heat
        | Light::Gun
        | Light::Arm
        | Light::HeatRail(_)
        | Light::RdrWell(_)
        | Light::ClTank => {
            let ink = if on { BLUE } else { BLUE_OFF };
            let vertical = hf > wf * 1.6;
            if vertical {
                let s: String = light.label().chars().map(|ch| format!("{ch}\n")).collect();
                let n = light.label().len() as f32;
                text(c, centre.x, centre.y, s.trim_end(), (hf / n / 1.5).min(wf * 0.6), ink);
            } else {
                let lines = light.label().lines().count() as f32;
                text(c, centre.x, centre.y, light.label(), (hf / lines * 0.5).min(wf * 0.16), ink);
            }
            on
        }
        Light::Shoot => {
            c.fill_rect(x + 1, y + 1, w - 2, h - 2, if on { LIT_GREEN } else { 44 });
            text(c, centre.x, centre.y, "SHOOT", hf * 0.45, if on { BLACK } else { 45 });
            on
        }
        Light::Track | Light::Hoj => {
            text(c, centre.x, centre.y, light.label(), hf * 0.7, if on { LIT_GREEN } else { DIM });
            on
        }
    }
}

/// A counter's face: the pod's range in red LED figures, the speeds white on black drums.
pub fn draw_readout(c: &mut Canvas, r: [i32; 4], readout: Readout, status: &PhantomStatus) -> bool {
    let s = self::readout(readout, status);
    match readout {
        Readout::PodRange => {
            let [x, y, w, h] = r;
            c.fill_rect(x, y, w, h, BLACK);
            let n = s.chars().count() as f32;
            let cell = w as f32 / n;
            for (i, ch) in s.chars().enumerate() {
                let cx = x as f32 + cell * (i as f32 + 0.5);
                let cy = y as f32 + h as f32 / 2.0;
                // The unlit segments under the lit ones.
                text(c, cx, cy, "8", h as f32 * 0.62, LED_OFF);
                text(c, cx, cy, &ch.to_string(), h as f32 * 0.62, LED);
            }
            true
        }
        _ => {
            crate::intruder::draw_readout(c, r, &s);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control, light and readout has its tooltip text.
    #[test]
    fn tips_exist() {
        let ids = Key::all()
            .into_iter()
            .map(Key::tip)
            .chain(LIGHTS.iter().filter_map(|l| l.tip()))
            .chain(
                [Readout::PodRange, Readout::Tas, Readout::GroundSpeed]
                    .iter()
                    .filter_map(|r| r.tip()),
            );
        for id in ids {
            assert!(stealth_i18n::exists(id), "{id}");
        }
    }

    /// The models' and scripts' names of the keys read back.
    #[test]
    fn keys_parse() {
        let all = Key::all();
        for (i, k) in all.iter().enumerate() {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(*k));
            assert!(!all[..i].contains(k), "{k:?} twice");
            assert!(!k.label().is_empty());
        }
        assert_eq!(Key::parse("Station( Li )"), Some(Key::Station(Station::Li)));
        assert_eq!(Key::parse("Bogus"), None);
    }

    /// The switches and knobs go round their positions and have their legends; only they have
    /// one.
    #[test]
    fn switches_and_knobs() {
        let mut p = PhantomPanel::default();
        for k in Key::all() {
            let Some((at, n)) = p.position(k) else {
                assert!(matches!(k.kind(), "lamp" | "cap"), "{k:?}");
                continue;
            };
            match k.kind() {
                "knob" => assert_eq!(k.legends().len(), n as usize, "{k:?}"),
                "switch" => assert_eq!(k.switch_legends().len(), n as usize, "{k:?}"),
                _ => panic!("{k:?} has a position"),
            }
            assert!(at < n, "{k:?}");
            let mut seen = vec![at];
            for _ in 1..n {
                p.press(k);
                seen.push(p.position(k).unwrap().0);
            }
            seen.sort();
            assert_eq!(seen, (0..n).collect::<Vec<_>>(), "{k:?}");
            p.press(k);
            assert_eq!(p.position(k).unwrap().0, at, "{k:?} round again");
        }
        assert_eq!(p, PhantomPanel::default());
    }

    /// The sight's knob sets the HUD's modes; OFF and STBY take the reticle away.
    #[test]
    fn sight_knob_sets_the_hud() {
        let mut p = PhantomPanel::default();
        assert_eq!(p.sight, SightMode::Cage);
        assert_eq!(p.press(Key::SightMode), Some(PanelOut::HudMode(2)));
        assert_eq!(p.press(Key::SightMode), Some(PanelOut::HudMode(1)));
        assert_eq!(p.press(Key::SightMode), None);
        assert!(!p.sight.on());
        assert_eq!(p.press(Key::SightMode), None);
        assert_eq!(p.press(Key::SightMode), Some(PanelOut::HudMode(0)));
    }

    /// The station buttons light by what their stations hold, the missile lights by the
    /// missiles aboard.
    #[test]
    fn station_and_missile_lights() {
        let mut bays = vec![(-1, 0); 13];
        bays[2] = (9, 3);
        bays[10] = (9, 3);
        bays[1] = (SIDEWINDER, 1);
        bays[11] = (SIDEWINDER, 1);
        bays[4] = (SPARROW, 1);
        let mut s = PhantomStatus { bays, selected: Some(9), gear_up: true, ..default() };
        assert!(s.selected(Station::Li) && s.selected(Station::Ri));
        assert!(!s.selected(Station::Lo) && !s.selected(Station::Gun));
        assert_eq!(s.next_rail(), Some(0));
        s.bays[1].1 = 0;
        assert_eq!(s.next_rail(), Some(3));
        assert!(s.sparrow(1) && !s.sparrow(0));
        let p = PhantomPanel::default();
        assert!(lit(Light::RdrWell(1), &p, &s, true));
        let off = PhantomPanel { cw: 2, ..default() };
        assert!(!lit(Light::RdrWell(1), &off, &s, true));
        s.selected = Some(GUN);
        assert!(s.selected(Station::Gun) && lit(Light::Gun, &p, &s, true));
    }

    /// The counters.
    #[test]
    fn readouts() {
        let s = PhantomStatus { pod_ft: Some(70_040.0), tas: 421.4, ..default() };
        assert_eq!(readout(Readout::PodRange, &s), "700");
        assert_eq!(readout(Readout::Tas, &s), "0421");
        assert_eq!(readout(Readout::PodRange, &PhantomStatus::default()), "000");
    }
}
