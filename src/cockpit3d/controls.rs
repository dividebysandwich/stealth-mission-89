//! Pushable cockpit controls.
//!
//! Panel buttons are caps carrying a face of the instrument atlas (a lamp or label, so lit/unlit
//! comes from the panel drawing code); the layout says which faces are caps. The modern
//! panel's MFD bezel buttons are caps too, with page-dependent labels (`mfd::osb`). Extra
//! buttons on two side panels carry text labels. Every control has a local frame with +Z pointing out of
//! its face. A VR fingertip touching a control highlights it (with a light haptic tick) and
//! pulling the trigger then fires it; a mouse click or a script `press=` fires it directly.
//!
//! The A-6's and the F-14's controls (`Effect::Intruder`, `Effect::Tomcat`) show the state they
//! latch in (their panels, `PanelKeys`): the square pushbuttons stay in, turned 45 degrees
//! (`twist`), the F-14's lit pushbuttons stay in with their legends lit (`lamp`), the toggle
//! switches and knobs stand at their position (`switch`, `knob`), the A-6's address keys stay
//! down.

use bevy::prelude::*;

use super::Hands;
use super::layout::Effect;
use super::pick::{Picker, Pointed};
use crate::camera::{View, ViewState};
use crate::flight::{Aircraft, Player};
use crate::hud::{HudMode, HudState};
use crate::input::{Action, ActionEvent};
use crate::mfd::{CamDir, MfdCmd, MfdCommand, MfdState, OsbFn, cmd_action, osb};

/// What a panel's control does besides changing its panel's state: a game action, a display
/// command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelOut {
    Action(Action),
    Mfd(MfdCmd),
    /// The HUD's mode (0 NAV, 1 A-A, 2 A-G; the F-4E's sight mode knob).
    HudMode(u8),
    /// Jettison these stations' stores (bit k: station k; the F-4E's PUSH TO JETT).
    Jettison(u32),
}

/// A control of a cockpit's own panel (the A-6's `intruder::Key`, the F-14's `tomcat::Key`): how
/// it is modelled (`twist`, `lamp`, `switch`, `knob`, `cap`), its legend and its tooltip's
/// message.
pub trait PanelKey: Copy {
    #[cfg_attr(not(test), allow(dead_code))]
    fn kind(self) -> &'static str;
    fn label(self) -> &'static str;
    fn tip(self) -> &'static str;
}

/// A cockpit's own panel of latching controls (the A-6's `IntruderPanel`, the F-14's
/// `TomcatPanel`): a control pressed (and what it does besides), whether a button stays in, a
/// switch's or knob's position and how many it has (the first up, or fully anticlockwise).
pub trait PanelKeys {
    type Key: PanelKey;
    fn press(&mut self, key: Self::Key) -> Option<PanelOut>;
    fn latched(&self, key: Self::Key) -> bool;
    fn position(&self, key: Self::Key) -> Option<(u8, u8)>;
}

/// A panel control's shown state: its position (switches, knobs) and whether it is in.
fn shown<P: PanelKeys>(panel: &P, key: P::Key) -> (Option<(u8, u8)>, bool) {
    (panel.position(key), panel.latched(key))
}

/// Presses the 3D-cockpit control bound to an action (scripts).
#[derive(Message, Debug, Clone, Copy)]
pub struct PressControl(pub Action);

/// An air defence console's button was pressed.
#[derive(Message, Debug, Clone, Copy)]
pub struct ConsoleButton(pub super::layout::ConsoleKey);

/// What the air defence console's buttons show (`station` sets it): those not used at this
/// site (hidden, not pressable) and those lit, with their light's colour.
#[derive(Resource, Default, PartialEq)]
pub struct ConsolePanel {
    pub hidden: Vec<super::layout::ConsoleKey>,
    pub lit: Vec<(super::layout::ConsoleKey, u8)>,
}

/// A console button `ConsolePanel` hides.
#[derive(Component)]
pub(super) struct Unused;

/// A console screen was clicked (mouse) or tapped (VR fingertip and trigger) at `uv` (0..1
/// across the screen, from its top left).
#[derive(Message, Debug, Clone, Copy)]
pub struct ScreenClick {
    pub screen: super::displays::ConsoleScreen,
    pub uv: Vec2,
}

/// A press on a console screen held and moved: where it started (`Start`, with the click), where
/// the pointer is while it is held (`Move`, each frame it moved), where it let go (`End`).
#[derive(Message, Debug, Clone, Copy)]
pub struct ScreenDrag {
    pub screen: super::displays::ConsoleScreen,
    pub uv: Vec2,
    pub phase: DragPhase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPhase {
    Start,
    Move,
    End,
}

/// A press held on a console screen: the screen's entity, the VR hand holding it (None: the
/// mouse), where the pointer last was on it.
#[derive(Default)]
pub(super) struct Dragging(Option<(Entity, Option<usize>, Vec2)>);

impl Effect {
    /// The key action a script `press=` names for this control (None: blank bezel button).
    pub(super) fn action(self, mfd: &MfdState) -> Option<Action> {
        Some(match self {
            Effect::Action(a) => a,
            Effect::HudMode(_) => Action::HudMode,
            Effect::LeftPage(_) => Action::Maps,
            Effect::CamCycle => Action::CamAhead,
            Effect::TimeToggle => Action::TimeAccel,
            Effect::Console(_)
            | Effect::Intruder(_)
            | Effect::Tomcat(_)
            | Effect::Phantom(_)
            | Effect::StrikeEagle(_)
            | Effect::Viper(_)
            | Effect::Cold(_)
            | Effect::A10Clock(_)
            | Effect::Ifei(_) => {
                return None;
            }
            Effect::Typhoon(k) => match crate::typhoon::keys::press(k, mfd)? {
                crate::typhoon::keys::Press::Action(a) => a,
                crate::typhoon::keys::Press::Osb(side, slot) => {
                    return Effect::Osb(side, slot).action(mfd);
                }
            },
            Effect::Mfd(c) => cmd_action(c),
            Effect::Osb(side, slot) => match osb(side, slot, mfd)?.1 {
                // The slew buttons have no key action (F8 is the MOV button's).
                OsbFn::Cmd(MfdCmd::WaypointNudge(..)) => return None,
                OsbFn::Cmd(c) => cmd_action(c),
                OsbFn::Action(a) => a,
                OsbFn::Readout => return None,
            },
        })
    }

    /// A knob's own turn from its first position to its last (rad; None: `KNOB_SWEEP`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn knob_sweep(self) -> Option<f32> {
        match self {
            Effect::Phantom(k) => k.sweep(),
            Effect::Viper(k) => k.sweep(),
            Effect::Cold(k) => k.sweep(),
            _ => None,
        }
    }

    /// A knob's middle position's angle (rad clockwise from up) where it is not straight up:
    /// the model's knob mounted turned so (the F-16's INS knob).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn knob_mount(self) -> Option<f32> {
        match self {
            Effect::Viper(k) => k.mount().filter(|&a| a != 0.0),
            _ => None,
        }
    }

    /// The control turning this knob back (anticlockwise), if it has one.
    pub fn back(self) -> Option<Effect> {
        match self {
            Effect::Viper(k) => k.back().map(Effect::Viper),
            Effect::Cold(k) => k.back().map(Effect::Cold),
            _ => None,
        }
    }

    /// A panel control's kind, as its model has it (the A-6's and the F-14's controls; the
    /// layout files' tests write it).
    pub fn panel_kind(self) -> Option<&'static str> {
        match self {
            Effect::Intruder(k) => Some(PanelKey::kind(k)),
            Effect::Tomcat(k) => Some(PanelKey::kind(k)),
            Effect::Phantom(k) => Some(PanelKey::kind(k)),
            Effect::StrikeEagle(k) => Some(PanelKey::kind(k)),
            Effect::Viper(k) => Some(PanelKey::kind(k)),
            Effect::Cold(k) => Some(PanelKey::kind(k)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Cap on the panel carrying an atlas face (uv min, max), size in panel pixels.
    Cap,
    /// MFD bezel button.
    Osb,
    /// Labelled button on a side panel.
    Side,
    /// Landing gear lever (left of the panel).
    GearLever,
    /// Ejection handle (front of the seat pan).
    EjectHandle,
    /// The A-6's square pushbutton: latched in, it sits deeper and is turned 45 degrees about
    /// its own axis (it shows as a diamond); out, flush and square.
    Twist,
    /// A toggle switch: its `moving` lever leans up the panel in its first position, down in
    /// its last (`intruder::IntruderPanel::position`).
    Switch,
    /// A switch's guard: its `moving` part down over the switch in its first position, folded up
    /// about its hinge in its last.
    Guard,
    /// A rotary knob: its `moving` part turned to its position, the first fully anticlockwise.
    Knob,
    /// The F-14's lit pushbutton: latched in, it sits deeper (its legend lit, `tomcat`).
    Lamp,
}

/// Seconds a pushbutton takes to turn its 45 degrees (a switch or knob to its next position).
const TURN_SECONDS: f32 = 0.15;
/// How far in a latched pushbutton or key stays, of its travel.
const LATCH_DEPTH: f32 = 0.6;
/// A switch's lever's lean from one position to the next (rad); a knob's turn from one position
/// to the next, and at most from its first to its last.
const SWITCH_STEP: f32 = 0.5;
/// How far a guard folds up (rad).
const GUARD_TURN: f32 = 1.75;
const KNOB_STEP: f32 = 1.0;
const KNOB_SWEEP: f32 = 2.6;

/// Fingertip radius.
const FINGER: f32 = 0.008;
/// A fingertip touches a control within this distance of its face (in front or pushed in), and
/// this far beyond its footprint.
const TOUCH_GAP: f32 = 0.012;
const TOUCH_MARGIN: f32 = 0.006;

#[derive(Component)]
pub(super) struct Control {
    kind: Kind,
    pub(super) effect: Effect,
    half: Vec2,
    height: f32,
    travel: f32,
    /// Current push depth (metres), from the fingers or a click animation.
    depth: f32,
    /// A VR fingertip touches it.
    touched: bool,
    /// Seconds left of a click/script press animation.
    pub(super) click: f32,
    /// An A-6 control's shown state, moving to the panel's (`TURN_SECONDS` a step): a
    /// pushbutton or key 0 out .. 1 latched in, a switch or knob its position's index; and how
    /// many positions it has.
    pos: f32,
    positions: u8,
    /// A knob's turn from its first position to its last (rad; the model's `sweep`, else
    /// `KNOB_SWEEP`).
    sweep: f32,
    /// The lean of the gear lever or a toggle switch about its pivot (rad, its moving part's
    /// turn about X): its face (the gear lever's knob, a hook handle's grip) goes with it.
    lean: f32,
}

/// The gear lever's lean from the middle about its pivot (rad): down with the gear down, up
/// with it up.
const GEAR_LEAN: f32 = 0.5;

/// The moving part of a control (cap, lever arm).
#[derive(Component)]
pub(super) struct Moving;

/// Frame around a control shown while a fingertip touches it.
#[derive(Component)]
pub(super) struct Highlight;

impl Control {
    /// A control from the cockpit model's object properties: `kind` (cap, osb, side, gear,
    /// eject; the A-6's and the F-14's twist, switch, knob; the F-14's lamp), `control` (the effect, e.g. `Action(Gear)`,
    /// `HudMode(1)`, `Osb(Left, 3)`, `Intruder(MasterArm)`), `half` (half width and height of the
    /// face, metres), `height` (face above the origin) and `travel` (press depth).
    pub(super) fn from_model(extras: &serde_json::Value) -> Option<Self> {
        let kind = match extras["kind"].as_str()? {
            // (A thumbwheel's half: a cap with no face of its own, the wheel's drum beside it.)
            "cap" | "wheel" | "button" => Kind::Cap,
            "osb" => Kind::Osb,
            "side" => Kind::Side,
            "gear" => Kind::GearLever,
            "eject" => Kind::EjectHandle,
            "twist" => Kind::Twist,
            // (A toggle switch, a pointer knob: their legends on the panel's plate.)
            "switch" | "toggle" | "lever" | "ball" | "bat" | "paddle" => Kind::Switch,
            "guard" => Kind::Guard,
            "knob" | "pointer" => Kind::Knob,
            "lamp" => Kind::Lamp,
            _ => return None,
        };
        let effect = parse_effect(extras["control"].as_str()?)?;
        let f = |v: &serde_json::Value| v.as_f64().map(|x| x as f32);
        let half = Vec2::new(f(&extras["half"][0])?, f(&extras["half"][1])?);
        Some(Self {
            kind,
            effect,
            half,
            height: f(&extras["height"])?,
            travel: f(&extras["travel"])?,
            depth: 0.0,
            touched: false,
            click: 0.0,
            pos: 0.0,
            positions: 1,
            sweep: f(&extras["sweep"]).unwrap_or(KNOB_SWEEP),
            lean: 0.0,
        })
    }

    /// The face's frame (cockpit frame, `tf` the control's): the control's own, turned with
    /// the lever's lean.
    fn face_rotation(&self, tf: &Transform) -> Quat {
        tf.rotation * Quat::from_rotation_x(self.lean)
    }

    pub(super) fn is_eject(&self) -> bool {
        self.kind == Kind::EjectHandle
    }

    /// A VR fingertip touches it.
    pub(super) fn touched(&self) -> bool {
        self.touched
    }

    /// Where the ray o + t d (cockpit frame, `tf` the control's) goes through the face
    /// rectangle: t.
    pub(super) fn face_hit(&self, tf: &Transform, o: Vec3, d: Vec3) -> Option<f32> {
        let rotation = self.face_rotation(tf);
        let n = rotation * Vec3::Z;
        let plane = tf.translation + n * self.height;
        let denom = d.dot(n);
        if denom.abs() < 1e-9 {
            return None;
        }
        let t = (plane - o).dot(n) / denom;
        let local = rotation.inverse() * (o + d * t - tf.translation);
        (t > 0.0 && local.x.abs() <= self.half.x && local.y.abs() <= self.half.y).then_some(t)
    }
}

/// Parses an effect as written in the cockpit model (`Effect`'s `Debug` text).
pub(super) fn parse_effect(s: &str) -> Option<Effect> {
    let s = s.trim();
    if let Some(inner) = s.strip_prefix("Mfd(").and_then(|r| r.strip_suffix(')')) {
        return parse_mfd_cmd(inner).map(Effect::Mfd);
    }
    if let Some(inner) = s.strip_prefix("Typhoon(").and_then(|r| r.strip_suffix(')')) {
        return crate::typhoon::Key::parse(inner).map(Effect::Typhoon);
    }
    let (name, args) = match s.split_once('(') {
        Some((n, rest)) => {
            (n.trim(), rest.strip_suffix(')')?.split(',').map(str::trim).collect::<Vec<_>>())
        }
        None => (s, Vec::new()),
    };
    Some(match (name, args.as_slice()) {
        ("Action", [a]) => Effect::Action(crate::input::action_by_name(a)?),
        ("HudMode", [n]) => Effect::HudMode(n.parse().ok()?),
        ("LeftPage", ["Map"]) => Effect::LeftPage(crate::mfd::LeftMfd::Map),
        ("LeftPage", ["Tac"]) => Effect::LeftPage(crate::mfd::LeftMfd::Tac),
        ("CamCycle", []) => Effect::CamCycle,
        ("Intruder", [key]) => Effect::Intruder(crate::intruder::Key::parse(key)?),
        ("Tomcat", [key]) => Effect::Tomcat(crate::tomcat::Key::parse(key)?),
        ("Phantom", [key]) => Effect::Phantom(crate::phantom::Key::parse(key)?),
        ("StrikeEagle", [key]) => Effect::StrikeEagle(crate::strike_eagle::ufc::Key::parse(key)?),
        ("Viper", [key]) => Effect::Viper(crate::viper::Key::parse(key)?),
        ("Cold", [key]) => Effect::Cold(crate::cold::Key::parse(key)?),
        ("A10Clock", [key]) => Effect::A10Clock(crate::warthog::ClockKey::parse(key)?),
        ("Ifei", [key]) => Effect::Ifei(crate::ifei::Key::parse(key)?),
        ("Console", [key, rest @ ..]) => {
            use super::layout::ConsoleKey as K;
            let n = || rest.first().and_then(|n| n.parse::<u8>().ok());
            Effect::Console(match *key {
                "Tracks" => K::Tracks,
                "Site" => K::Site,
                "Lock" => K::Lock,
                "Drop" => K::Drop,
                "Guided" => K::Guided,
                "Semi" => K::Semi,
                "Fire" => K::Fire,
                "Launcher" => K::Launcher(n()?),
                "Refill" => K::Refill(n()?),
                "Flir" => K::Flir,
                "ZoomIn" => K::ZoomIn,
                "ZoomOut" => K::ZoomOut,
                "RangeIn" => K::RangeIn,
                "RangeOut" => K::RangeOut,
                "Leave" => K::Leave,
                "Seat" => K::Seat,
                "Dve" => K::Dve,
                "Radar" => K::Radar,
                "Auto" => K::Auto,
                "Manual" => K::Manual,
                "Track" => K::Track,
                "Slave" => K::Slave,
                "View" => K::View,
                "Gun" => K::Gun(n()?),
                "AswPage" => K::AswPage(n()?),
                "Buoy" => K::Buoy(n()?),
                "Ping" => K::Ping,
                "Dip" => K::Dip,
                "Depth" => K::Depth(n()?),
                "Audio" => K::Audio,
                "Mad" => K::Mad,
                "Mark" => K::Mark,
                "Arm" => K::Arm,
                "Release" => K::Release,
                _ => return None,
            })
        }
        ("TimeToggle", []) => Effect::TimeToggle,
        ("Osb", [side, n]) => Effect::Osb(
            match *side {
                "Left" => crate::mfd::MfdSide::Left,
                "Right" => crate::mfd::MfdSide::Right,
                "Third" => crate::mfd::MfdSide::Third,
                "Fourth" => crate::mfd::MfdSide::Fourth,
                _ => return None,
            },
            n.parse().ok()?,
        ),
        _ => return None,
    })
}

/// A display command as written in the cockpit model (`MfdCmd`'s `Debug` text): the ones the
/// panels' caps give (`Effect::Mfd`).
fn parse_mfd_cmd(s: &str) -> Option<MfdCmd> {
    let (name, args) = match s.split_once('(') {
        Some((n, rest)) => {
            (n.trim(), rest.strip_suffix(')')?.split(',').map(str::trim).collect::<Vec<_>>())
        }
        None => (s.trim(), Vec::new()),
    };
    let side = |s: &str| {
        Some(match s {
            "Left" => crate::mfd::MfdSide::Left,
            "Right" => crate::mfd::MfdSide::Right,
            "Third" => crate::mfd::MfdSide::Third,
            "Fourth" => crate::mfd::MfdSide::Fourth,
            _ => return None,
        })
    };
    Some(match (name, args.as_slice()) {
        ("Format", [s, f]) => MfdCmd::Format(
            side(s)?,
            crate::avionics::ALL_FORMATS.into_iter().find(|g| format!("{g:?}") == *f)?,
        ),
        ("RadarStandby", []) => MfdCmd::RadarStandby,
        ("FcrRange", [d]) => MfdCmd::FcrRange(d.parse().ok()?),
        ("GmRange", [d]) => MfdCmd::GmRange(d.parse().ok()?),
        ("CamZoom", [d]) => MfdCmd::CamZoom(d.parse().ok()?),
        ("Flir", []) => MfdCmd::Flir,
        _ => return None,
    })
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Fire<'w, 's> {
    actions: MessageWriter<'w, ActionEvent>,
    mfd_commands: MessageWriter<'w, MfdCommand>,
    jettison: MessageWriter<'w, crate::combat::JettisonStations>,
    hud: Res<'w, HudState>,
    mfd: Res<'w, MfdState>,
    console: MessageWriter<'w, ConsoleButton>,
    /// The A-6's panel and the scripts' presses of its controls.
    intruder: ResMut<'w, crate::intruder::IntruderPanel>,
    keys: MessageReader<'w, 's, crate::intruder::PressKey>,
    /// The F-14's.
    tomcat: ResMut<'w, crate::tomcat::TomcatPanel>,
    tomcat_keys: MessageReader<'w, 's, crate::tomcat::PressKey>,
    /// The F-4E's.
    phantom: ResMut<'w, crate::phantom::PhantomPanel>,
    phantom_keys: MessageReader<'w, 's, crate::phantom::PressKey>,
    /// The F-15E's up-front control (this seat's).
    ufc: ResMut<'w, crate::strike_eagle::ufc::Ufc>,
    ufc_keys: MessageReader<'w, 's, crate::strike_eagle::ufc::PressKey>,
    /// The F-16's integrated control panel.
    icp: ResMut<'w, crate::viper::icp::Icp>,
    icp_keys: MessageReader<'w, 's, crate::viper::PressKey>,
    /// The cold start panels of the types after the F-16 (`cold`).
    cold: ResMut<'w, crate::cold::ColdStart>,
    cold_keys: MessageReader<'w, 's, crate::cold::PressKey>,
    /// The A-10C's digital clock, timed by the game's clock.
    a10_clock: ResMut<'w, crate::warthog::Clock>,
    /// The F/A-18E's integrated fuel/engine indicator, and the flown aircraft (its own bingo
    /// fuel).
    ifei: ResMut<'w, crate::ifei::Ifei>,
    ifei_keys: MessageReader<'w, 's, crate::ifei::PressKey>,
    /// The scripts' presses of the Typhoon's keys.
    typhoon_keys: MessageReader<'w, 's, crate::typhoon::PressKey>,
    settings: Res<'w, crate::settings::Settings>,
    time: Res<'w, Time>,
}

impl Fire<'_, '_> {
    pub(super) fn fire(&mut self, effect: Effect) {
        match effect {
            Effect::Action(a) => {
                self.actions.write(ActionEvent(a));
            }
            Effect::HudMode(target) => {
                let cur = match self.hud.mode {
                    HudMode::Nav => 0,
                    HudMode::Air => 1,
                    HudMode::Gnd => 2,
                };
                // A-G again switches between CCIP and CCRP; A-A again goes back to NAV (the
                // F-16's A-A / A-G).
                if target == 2 && cur == 2 {
                    self.actions.write(ActionEvent(Action::BombMode));
                    return;
                }
                let target = if target == cur { 0 } else { target };
                for _ in 0..(target + 3 - cur) % 3 {
                    self.actions.write(ActionEvent(Action::HudMode));
                }
            }
            Effect::LeftPage(p) => {
                if self.mfd.left != p {
                    self.actions.write(ActionEvent(Action::Maps));
                }
            }
            Effect::Osb(side, slot) => match osb(side, slot, &self.mfd).map(|o| o.1) {
                Some(OsbFn::Cmd(c)) => {
                    self.mfd_commands.write(MfdCommand(c));
                }
                Some(OsbFn::Action(a)) => {
                    self.actions.write(ActionEvent(a));
                }
                Some(OsbFn::Readout) | None => {}
            },
            Effect::CamCycle => {
                let next = match self.mfd.cam_dir {
                    CamDir::Ahead => Action::CamRight,
                    CamDir::Right => Action::CamRear,
                    CamDir::Rear => Action::CamLeft,
                    CamDir::Left => Action::CamAhead,
                };
                self.actions.write(ActionEvent(next));
            }
            Effect::TimeToggle => {
                self.actions.write(ActionEvent(Action::TimeAccel));
            }
            Effect::Console(key) => {
                self.console.write(ConsoleButton(key));
            }
            Effect::Intruder(key) => {
                let out = PanelKeys::press(&mut *self.intruder, key);
                self.out(out);
            }
            Effect::Tomcat(key) => {
                let out = PanelKeys::press(&mut *self.tomcat, key);
                self.out(out);
            }
            Effect::Phantom(key) => {
                let out = PanelKeys::press(&mut *self.phantom, key);
                self.out(out);
            }
            Effect::StrikeEagle(key) => {
                let out = PanelKeys::press(&mut *self.ufc, key);
                self.out(out);
            }
            // The F-16's master mode buttons: A-A or A-G, again back to NAV (A-G again switches
            // CCIP and CCRP).
            Effect::Viper(crate::viper::Key::AA) => self.fire(Effect::HudMode(1)),
            Effect::Viper(crate::viper::Key::AG) => self.fire(Effect::HudMode(2)),
            Effect::Viper(key) => {
                let out = PanelKeys::press(&mut *self.icp, key);
                self.out(out);
            }
            Effect::Cold(key) => {
                let out = PanelKeys::press(&mut *self.cold, key);
                self.out(out);
            }
            Effect::Mfd(c) => {
                self.mfd_commands.write(MfdCommand(c));
            }
            Effect::A10Clock(key) => self.a10_clock.press(key, self.time.elapsed_secs_f64()),
            Effect::Ifei(key) => {
                let bingo = self.ifei.bingo.unwrap_or(self.settings.aircraft.spec().flight().bingo);
                self.ifei.press(key, self.time.elapsed_secs_f64(), bingo);
            }
            // A Typhoon key: its action, or an MHDD's bezel button under it now.
            Effect::Typhoon(key) => match crate::typhoon::keys::press(key, &self.mfd) {
                Some(crate::typhoon::keys::Press::Action(a)) => {
                    self.actions.write(ActionEvent(a));
                }
                Some(crate::typhoon::keys::Press::Osb(side, slot)) => {
                    self.fire(Effect::Osb(side, slot));
                }
                None => {}
            },
        }
    }

    /// What a panel's control does besides.
    fn out(&mut self, out: Option<PanelOut>) {
        match out {
            Some(PanelOut::Action(a)) => {
                self.actions.write(ActionEvent(a));
            }
            Some(PanelOut::Mfd(c)) => {
                self.mfd_commands.write(MfdCommand(c));
            }
            Some(PanelOut::Jettison(mask)) => {
                self.jettison.write(crate::combat::JettisonStations(mask));
            }
            Some(PanelOut::HudMode(target)) => {
                let cur = match self.hud.mode {
                    HudMode::Nav => 0,
                    HudMode::Air => 1,
                    HudMode::Gnd => 2,
                };
                for _ in 0..(target + 3 - cur) % 3 {
                    self.actions.write(ActionEvent(Action::HudMode));
                }
            }
            None => {}
        }
    }

    /// A panel control's shown state (None: not a panel's control).
    fn shown(&self, effect: Effect) -> Option<(Option<(u8, u8)>, bool)> {
        match effect {
            Effect::Intruder(k) => Some(shown(&*self.intruder, k)),
            Effect::Tomcat(k) => Some(shown(&*self.tomcat, k)),
            Effect::Phantom(k) => Some(shown(&*self.phantom, k)),
            Effect::StrikeEagle(k) => Some(shown(&*self.ufc, k)),
            Effect::Viper(k) => Some(shown(&*self.icp, k)),
            Effect::Cold(k) => Some(shown(&*self.cold, k)),
            _ => None,
        }
    }
}

/// Seconds a clicked control stays pushed in.
pub(super) const CLICK_SECONDS: f32 = 0.18;
/// A VR fingertip taps a console screen this close to it (metres).
const SCREEN_TAP: f32 = 0.025;

/// Fingertip touches with the trigger, mouse clicks and script presses.
#[allow(clippy::too_many_arguments)]
pub(super) fn interact(
    time: Res<Time<Real>>,
    view: Res<ViewState>,
    mut hands: ResMut<Hands>,
    mut controls: Query<(Entity, &mut Control, &Transform), Without<Unused>>,
    mut was_touching: Local<[Option<Entity>; 2]>,
    mut fire: Fire,
    mut presses: MessageReader<PressControl>,
    mut pointer: ResMut<crate::input::FlightControls>,
    mut picker: Picker,
    menu: Res<crate::flight_menu::FlightMenu>,
    hide: Option<Res<crate::camera::HideOwnAircraft>>,
    screens: Query<&super::displays::ConsoleCanvas>,
    mut clicks: MessageWriter<ScreenClick>,
    (mut drags, mut dragging, mut turning_back): (
        MessageWriter<ScreenDrag>,
        Local<Dragging>,
        Local<bool>,
    ),
    (roles, mut pcd_taps, mut rafale_taps, settings, throttle): (
        Query<&super::displays::CanvasRole>,
        MessageWriter<crate::f35::pcd::PcdTouch>,
        MessageWriter<crate::rafale::RafaleTouch>,
        Res<crate::settings::Settings>,
        super::levers::ThrottleClick,
    ),
) {
    let dt = time.delta_secs();
    // The F-35C's panoramic display: a touchscreen.
    let is_pcd = |e: Entity| roles.get(e).is_ok_and(|r| *r == super::displays::CanvasRole::Pcd);
    // The Rafale's touchscreens: its lateral displays, its touch menu and its autopilot
    // display.
    let rafale = settings.aircraft == crate::aircraft::AircraftKind::Rafale;
    let rafale_screen = |e: Entity| {
        use super::displays::CanvasRole as R;
        use crate::rafale::Screen;
        match roles.get(e).ok().filter(|_| rafale)? {
            R::Left => Some(Screen::Left),
            R::Right => Some(Screen::Right),
            R::Lmpd => Some(Screen::Menu),
            R::Rmpd => Some(Screen::Autopilot),
            _ => None,
        }
    };
    // The cockpit is not there (VR, the campaign's Ops screen): nothing to touch.
    if hide.is_some_and(|h| h.0) {
        presses.clear();
        fire.keys.clear();
        fire.tomcat_keys.clear();
        for hand in hands.hands.iter_mut() {
            hand.touching = false;
        }
        *was_touching = [None; 2];
        for (_, mut c, _) in &mut controls {
            c.click = 0.0;
            c.depth = 0.0;
            if c.touched {
                c.touched = false;
            }
        }
        return;
    }
    // With the menu open only the MENU button works (it closes the menu again).
    let usable = |c: &Control| !menu.open || c.effect == Effect::Action(Action::Menu);
    for PressControl(a) in presses.read() {
        // Panel caps and bezel buttons before the side panel duplicates; of two bezel buttons
        // with the same key action (MAP / TAC), the one not selected.
        let mfd = fire.mfd.clone();
        let rank = |c: &Control| {
            let lit = matches!(c.effect, Effect::Osb(side, slot) if osb(side, slot, &mfd).is_some_and(|o| o.2));
            (!matches!(c.kind, Kind::Cap | Kind::Osb), lit)
        };
        if let Some((_, mut c, _)) = controls
            .iter_mut()
            .filter(|(_, c, _)| c.effect.action(&mfd) == Some(*a))
            .min_by_key(|(_, c, _)| rank(c))
        {
            c.click = CLICK_SECONDS;
            fire.fire(c.effect);
        } else {
            warn!("no 3D cockpit control for {a:?}");
        }
    }
    // A script's press of an A-6 or F-14 control: in whichever seat it is (the control goes in
    // if this cockpit has it).
    let keys: Vec<_> = fire
        .keys
        .read()
        .map(|k| Effect::Intruder(k.0))
        .chain(fire.tomcat_keys.read().map(|k| Effect::Tomcat(k.0)))
        .chain(fire.phantom_keys.read().map(|k| Effect::Phantom(k.0)))
        .chain(fire.ufc_keys.read().map(|k| Effect::StrikeEagle(k.0)))
        .chain(fire.ifei_keys.read().map(|k| Effect::Ifei(k.0)))
        .chain(fire.typhoon_keys.read().map(|k| Effect::Typhoon(k.0)))
        .chain(fire.icp_keys.read().map(|k| Effect::Viper(k.0)))
        .chain(fire.cold_keys.read().map(|k| Effect::Cold(k.0)))
        // (Bound to a device button or a key: `hotas::ButtonTarget::Viper`.)
        .chain(pointer.icp.iter().map(|&k| Effect::Viper(k)))
        .collect();
    for effect in keys {
        if let Some((_, mut c, _)) = controls.iter_mut().find(|(_, c, _)| c.effect == effect) {
            c.click = CLICK_SECONDS;
        }
        fire.fire(effect);
    }
    let cockpit_view =
        matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);

    // The mouse-look button (the right one) pressed on a knob turns it back (anticlockwise)
    // instead of looking: no mouse look until it is let go (`mouse_look` runs after this).
    if !pointer.mouse_look {
        *turning_back = false;
    }
    if cockpit_view
        && pointer.mouse_look_pressed
        && let Some(ray) = picker.cursor_ray()
    {
        let picked = {
            let all: Vec<_> = controls.iter().collect();
            picker.pick(ray, &all, usable)
        };
        if let Some(Pointed::Control(e)) = picked
            && let Ok((_, mut c, _)) = controls.get_mut(e)
            && usable(&c)
            && let Some(back) = c.effect.back()
        {
            c.click = CLICK_SECONDS;
            fire.fire(back);
            *turning_back = true;
        }
    }
    if *turning_back {
        pointer.mouse_look = false;
        pointer.mouse_look_pressed = false;
    }

    // Mouse click (`Action::ClickControl`): the control under the cursor, unless something in front
    // hides it (in VR the cursor on the desktop mirror).
    if cockpit_view
        && pointer.click_pressed
        && let Some(ray) = picker.cursor_ray()
    {
        let picked = {
            let all: Vec<_> = controls.iter().collect();
            picker.pick(ray, &all, usable)
        };
        if let Some(Pointed::Control(e)) = picked
            && let Ok((_, mut c, _)) = controls.get_mut(e)
            && usable(&c)
        {
            c.click = CLICK_SECONDS;
            fire.fire(c.effect);
        }
        // The throttle: between OFF and idle.
        if let Some(Pointed::Tip(e)) = picked
            && !menu.open
            && let Some(a) = throttle.action(&picker, e, ray)
        {
            fire.fire(Effect::Action(a));
        }
        // A console screen: where on it.
        if let Some(Pointed::Tip(e)) = picked
            && !menu.open
            && let Ok(screen) = screens.get(e)
            && let Some((_, uv)) = picker.uv_at(e, ray)
        {
            clicks.write(ScreenClick { screen: screen.0, uv });
            drags.write(ScreenDrag { screen: screen.0, uv, phase: DragPhase::Start });
            dragging.0 = Some((e, None, uv));
        }
        if let Some(Pointed::Tip(e)) = picked
            && !menu.open
            && is_pcd(e)
            && let Some((_, uv)) = picker.uv_at(e, ray)
        {
            pcd_taps.write(crate::f35::pcd::PcdTouch { uv });
        }
        if let Some(Pointed::Tip(e)) = picked
            && !menu.open
            && let Some(screen) = rafale_screen(e)
            && let Some((_, uv)) = picker.uv_at(e, ray)
        {
            rafale_taps.write(crate::rafale::RafaleTouch { screen, uv });
        }
    }

    // VR: a fingertip on the throttle (not holding it) and the trigger moves it between OFF and
    // idle.
    if cockpit_view && !menu.open {
        for hand in &mut hands.hands {
            if !hand.active || hand.touching || hand.lever || !hand.trigger_pulled() {
                continue;
            }
            let all: Vec<_> = controls.iter().collect();
            if let Some((Pointed::Tip(e), ray)) = picker.fingertip(hand, &all)
                && let Some(a) = throttle.action(&picker, e, ray)
            {
                hand.haptic = hand.haptic.max(0.6);
                fire.fire(Effect::Action(a));
            }
        }
    }

    // VR: a fingertip on a console screen and the trigger taps it there (seen from the eye, so
    // where the finger shows on the picture).
    let pcd = roles.iter().any(|r| *r == super::displays::CanvasRole::Pcd) || rafale;
    if cockpit_view && !menu.open && (!screens.is_empty() || pcd) {
        for (h, hand) in hands.hands.iter_mut().enumerate() {
            if !hand.active || hand.touching || !hand.trigger_pulled() {
                continue;
            }
            let Some((ray, reach)) = picker.eye_through(hand.finger) else { continue };
            let picked = {
                let all: Vec<_> = controls.iter().collect();
                picker.pick_within(ray, reach + SCREEN_TAP, &all, |_| false)
            };
            if let Some(Pointed::Tip(e)) = picked
                && let Ok(screen) = screens.get(e)
                && let Some((t, uv)) = picker.uv_at(e, ray)
                && t > reach - SCREEN_TAP
            {
                hand.haptic = hand.haptic.max(0.4);
                clicks.write(ScreenClick { screen: screen.0, uv });
                drags.write(ScreenDrag { screen: screen.0, uv, phase: DragPhase::Start });
                dragging.0 = Some((e, Some(h), uv));
            } else if let Some(Pointed::Tip(e)) = picked
                && is_pcd(e)
                && let Some((t, uv)) = picker.uv_at(e, ray)
                && t > reach - SCREEN_TAP
            {
                hand.haptic = hand.haptic.max(0.4);
                pcd_taps.write(crate::f35::pcd::PcdTouch { uv });
            } else if let Some(Pointed::Tip(e)) = picked
                && let Some(screen) = rafale_screen(e)
                && let Some((t, uv)) = picker.uv_at(e, ray)
                && t > reach - SCREEN_TAP
            {
                hand.haptic = hand.haptic.max(0.4);
                rafale_taps.write(crate::rafale::RafaleTouch { screen, uv });
            }
        }
    }

    // A press held on a screen drags across it: the mouse button or the trigger still down (the
    // fingertip may leave the screen's face, seen from the eye it still points at it).
    if let Some((e, hand, last)) = dragging.0
        && let Ok(screen) = screens.get(e)
    {
        let (held, ray) = match hand {
            None => (pointer.click, picker.cursor_ray()),
            Some(h) => {
                let hand = &hands.hands[h];
                (hand.active && hand.trigger > 0.5, picker.eye_through(hand.finger).map(|r| r.0))
            }
        };
        let uv = ray.and_then(|ray| picker.uv_at(e, ray)).map_or(last, |(_, uv)| uv);
        if !held || menu.open {
            drags.write(ScreenDrag { screen: screen.0, uv, phase: DragPhase::End });
            dragging.0 = None;
        } else if uv != last {
            drags.write(ScreenDrag { screen: screen.0, uv, phase: DragPhase::Move });
            dragging.0 = Some((e, hand, uv));
        }
    } else {
        dragging.0 = None;
    }

    // VR fingertips: each hand touches the control whose face is nearest its fingertip (not
    // while it holds the stick or throttle); the trigger fires it and holds it pushed in.
    let mut touching: [Option<(f32, Entity)>; 2] = [None; 2];
    for (e, mut c, tf) in &mut controls {
        c.click = (c.click - dt).max(0.0);
        for (h, hand) in hands.hands.iter().enumerate() {
            // The ejection handle has to be grabbed and pulled (no accidental pokes).
            if !hand.active || !cockpit_view || c.kind == Kind::EjectHandle || !usable(&c) {
                continue;
            }
            let local = c.face_rotation(tf).inverse() * (hand.finger - tf.translation);
            let inside = local.x.abs() <= c.half.x + TOUCH_MARGIN
                && local.y.abs() <= c.half.y + TOUCH_MARGIN
                && local.z > -0.04;
            if !inside {
                continue;
            }
            let face = c.height + FINGER;
            let gap = local.z - face;
            if !hand.grab
                && gap < TOUCH_GAP
                && gap > -c.travel - TOUCH_GAP
                && touching[h].is_none_or(|(g, _)| gap.abs() < g)
            {
                touching[h] = Some((gap.abs(), e));
            }
        }
        c.depth = if c.click > 0.0 { c.travel } else { 0.0 };
        // A panel's control (the A-6's, the F-14's) goes to the state it latched in.
        if let Some((position, latched)) = fire.shown(c.effect) {
            let target = match position {
                Some((at, n)) => {
                    c.positions = n;
                    at as f32
                }
                None => latched as u8 as f32,
            };
            let step = dt / TURN_SECONDS;
            c.pos = if (target - c.pos).abs() <= step {
                target
            } else {
                c.pos + step * (target - c.pos).signum()
            };
            if matches!(c.kind, Kind::Twist | Kind::Cap | Kind::Lamp) {
                c.depth = c.depth.max(c.travel * LATCH_DEPTH * c.pos.clamp(0.0, 1.0));
            }
        }
    }
    for (h, hand) in hands.hands.iter_mut().enumerate() {
        let touched = touching[h].map(|(_, e)| e);
        hand.touching = touched.is_some();
        if touched.is_some() && touched != was_touching[h] {
            hand.haptic = hand.haptic.max(0.1);
        }
        was_touching[h] = touched;
        if let Some(e) = touched
            && let Ok((_, mut c, _)) = controls.get_mut(e)
        {
            if hand.trigger_pulled() {
                hand.haptic = hand.haptic.max(0.6);
                c.click = CLICK_SECONDS;
                fire.fire(c.effect);
            }
            // The thumbstick pushed left turns a knob back (taken: not its mapped action too).
            if hand.just_pressed(super::BUTTON_STICK_LEFT)
                && let Some(back) = c.effect.back()
            {
                hand.haptic = hand.haptic.max(0.6);
                hand.prev_buttons |= super::BUTTON_STICK_LEFT;
                c.click = CLICK_SECONDS;
                fire.fire(back);
            }
            if hand.trigger > 0.7 {
                c.depth = c.travel;
            }
        }
    }
    for (e, mut c, _) in &mut controls {
        let touched = touching.iter().flatten().any(|&(_, t)| t == e);
        if c.touched != touched {
            c.touched = touched;
        }
    }
}

/// Moves the caps in, the gear lever to the gear position, the A-6's pushbuttons, switches and
/// knobs to their state, and shows the touched controls' highlights.
pub(super) fn animate(
    mut controls: Query<(&mut Control, &Children)>,
    mut moving: Query<(&mut Transform, &Children), With<Moving>>,
    mut highlights: Query<&mut Visibility, With<Highlight>>,
    aircraft: Query<&Aircraft, With<Player>>,
) {
    let gear = aircraft.single().is_ok_and(|a| a.gear_down);
    for (mut c, children) in &mut controls {
        // A switch's or knob's position from its middle one.
        let off = c.pos - (c.positions.max(1) - 1) as f32 / 2.0;
        let lean = match c.kind {
            Kind::GearLever if gear => GEAR_LEAN,
            Kind::GearLever => -GEAR_LEAN,
            Kind::Switch => off * SWITCH_STEP,
            _ => 0.0,
        };
        if c.lean != lean {
            c.lean = lean;
        }
        let shown = if c.touched { Visibility::Inherited } else { Visibility::Hidden };
        for child in children.iter() {
            // The highlight round the control (most cockpits'), or on its moving part (below).
            if let Ok(mut v) = highlights.get_mut(child) {
                v.set_if_neq(shown);
            }
            if let Ok((mut tf, parts)) = moving.get_mut(child) {
                for part in parts.iter() {
                    if let Ok(mut v) = highlights.get_mut(part) {
                        v.set_if_neq(shown);
                    }
                }
                let mut t = Transform::from_xyz(0.0, 0.0, -c.depth);
                match c.kind {
                    // (A guard's place to press stays at its hinge.)
                    Kind::Guard => t.rotation = Quat::from_rotation_x(c.pos * GUARD_TURN),
                    Kind::GearLever | Kind::Switch => t.rotation = Quat::from_rotation_x(c.lean),
                    Kind::Twist => {
                        t.rotation = Quat::from_rotation_z(-c.pos * std::f32::consts::FRAC_PI_4)
                    }
                    Kind::Knob => {
                        let last = (c.positions.max(2) - 1) as f32;
                        t.rotation = Quat::from_rotation_z(-off * KNOB_STEP.min(c.sweep / last))
                    }
                    _ => {}
                }
                if *tf != t {
                    *tf = t;
                }
            }
        }
    }
}

/// Hides the console's unused buttons and lights its lit ones (`ConsolePanel`).
pub(super) fn console_panel(
    mut commands: Commands,
    panel: Res<ConsolePanel>,
    fonts: Res<crate::font::Fonts>,
    controls: Query<(Entity, &Control, Has<Unused>)>,
    mut labels: Query<(Entity, &mut super::displays::SideLabel, &mut crate::canvas::CanvasTexture)>,
    parents: Query<&ChildOf>,
) {
    let key = |e: Entity| match controls.get(e).ok()?.1.effect {
        Effect::Console(k) => Some(k),
        _ => None,
    };
    for (e, c, unused) in &controls {
        let Effect::Console(k) = c.effect else { continue };
        let hide = panel.hidden.contains(&k);
        if hide != unused {
            let mut ec = commands.entity(e);
            if hide {
                ec.insert((Unused, Visibility::Hidden));
            } else {
                ec.remove::<Unused>().insert(Visibility::Inherited);
            }
        }
    }
    for (e, mut label, mut tex) in &mut labels {
        let Some(k) = parents.iter_ancestors(e).find_map(key) else { continue };
        let lit = panel.lit.iter().find(|(l, _)| *l == k).map(|&(_, c)| c);
        if label.lit != lit {
            label.lit = lit;
            super::displays::draw_side_label(&mut tex.canvas, &fonts, &label.text, lit);
            tex.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gear lever's face (its knob) leans with the lever: a click straight at the knob
    /// finds it in either position, where the knob of the upright lever would be does not.
    #[test]
    fn the_gear_levers_face_leans_with_it() {
        let extras = serde_json::json!({
            "control": "Action(Gear)", "kind": "gear", "half": [0.0136, 0.0136],
            "height": 0.0476, "travel": 0.0068,
        });
        let mut c = Control::from_model(&extras).unwrap();
        let tf = Transform::IDENTITY;
        for lean in [GEAR_LEAN, -GEAR_LEAN] {
            c.lean = lean;
            let knob = Quat::from_rotation_x(lean) * Vec3::Z * c.height;
            let hit = |at: Vec3| c.face_hit(&tf, at + Vec3::Z, Vec3::NEG_Z);
            assert!(hit(knob).is_some(), "the knob at lean {lean}");
            assert!(hit(Vec3::Z * c.height).is_none(), "the upright lever's knob at lean {lean}");
        }
    }
}
