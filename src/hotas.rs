//! HOTAS / joystick input: raw device buttons and axes (by platform event code, so HOTAS
//! buttons that are not part of a standard gamepad layout work too), mapped to flight axes and
//! actions by an `InputConfig` that the menu's input mapping dialog edits and saves as JSON with
//! this computer's settings (`config/input.json` in the player's folder).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use bevy::input::gamepad::GamepadInput;
use bevy::platform::cell::SyncCell;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::input::{Action, ActionEvent, FlightControls, Mods};

pub fn build(app: &mut App) {
    app.insert_resource(InputConfig::load())
        .insert_resource(Hotas::new())
        .add_message::<TgpZoomAxis>()
        .add_systems(PreUpdate, mark_joysticks);
}

/// On a Bevy gamepad that is a joystick, HOTAS part or pedals (`Device::joystick`): its inputs
/// do only what the input mapping or its built-in layout binds, never the gamepad layout's
/// (menu navigation, A to fire, B for the gun...), which gilrs gives every joystick.
#[derive(Component)]
pub struct Joystick;

/// Marks the Bevy gamepads that are joysticks (by USB ids and name, as `read_gamepad` matches
/// them to devices).
fn mark_joysticks(
    mut commands: Commands,
    hotas: Res<Hotas>,
    gamepads: Query<(Entity, &Gamepad, Option<&Name>, Has<Joystick>)>,
) {
    for (entity, pad, name, marked) in &gamepads {
        let ids = pad.vendor_id().zip(pad.product_id());
        let joystick = hotas
            .devices
            .values()
            .any(|d| d.joystick && d.usb_id == ids && name.is_none_or(|n| n.as_str() == d.name));
        if joystick && !marked {
            commands.entity(entity).insert(Joystick);
        } else if marked && !joystick {
            commands.entity(entity).remove::<Joystick>();
        }
    }
}

/// The TGP zoom axis moved to another zoom step (`mfd::CAM_ZOOMS`): the targeting pod's or
/// tracking camera's, a console camera's.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TgpZoomAxis(pub u8);

/// How far past the middle between two zoom steps the axis must go to change step (of a step),
/// so a lever resting between two does not flicker.
const ZOOM_HYSTERESIS: f32 = 0.1;

/// The zoom step for a TGP zoom axis value (0..1), staying at `last` near its edges.
pub fn zoom_step(v: f32, last: Option<u8>) -> u8 {
    let max = crate::mfd::CAM_ZOOM_MAX as f32;
    let x = v.clamp(0.0, 1.0) * max;
    match last {
        Some(l) if (x - l as f32).abs() < 0.5 + ZOOM_HYSTERESIS => l,
        _ => x.round() as u8,
    }
}

/// Continuous controls a device axis can drive.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AxisControl {
    Roll,
    Pitch,
    Yaw,
    Throttle,
    /// The throttle moved by a sprung axis, a gamepad's stick (as the throttle keys held): how far
    /// it is pushed is how fast the throttle opens or closes, let go it stays; open.
    ThrottleRate,
    /// Sensor/cursor slew (modern avionics): right and up.
    SlewX,
    SlewY,
    /// The nozzle lever of a V/STOL type (the Harrier): 0 aft .. 1 the braking stop.
    Nozzle,
    /// The targeting pod's (tracking camera's) zoom: 0 widest .. 1 narrowest.
    TgpZoom,
    /// Looking around (as the view pan keys): how fast the head turns in the cockpit, the
    /// camera orbits in an external view; right and up.
    LookX,
    LookY,
    /// Zooming the view (as the view zoom keys): how fast the cockpit view narrows or an
    /// external view's camera moves in; in.
    ViewZoom,
    /// The A-A radar's antenna elevation knob: -1 the lowest .. 1 the highest.
    AntennaElevation,
    /// The toe brakes, each for the wheels on its side: 0 released .. 1 pressed
    /// (`Action::Brakes` works both).
    LeftBrake,
    RightBrake,
}

impl AxisControl {
    /// A lever (0..1, no centre and no dead zone), not a stick axis.
    pub fn lever(self) -> bool {
        matches!(self, AxisControl::Throttle | AxisControl::Nozzle | AxisControl::TgpZoom)
            || self.brake()
    }

    /// A toe brake: a pedal, whose released end is dead (`AxisMapping::deadzone`).
    pub fn brake(self) -> bool {
        matches!(self, AxisControl::LeftBrake | AxisControl::RightBrake)
    }

    pub const ALL: [AxisControl; 15] = [
        AxisControl::Roll,
        AxisControl::Pitch,
        AxisControl::Yaw,
        AxisControl::LeftBrake,
        AxisControl::RightBrake,
        AxisControl::Throttle,
        AxisControl::ThrottleRate,
        AxisControl::Nozzle,
        AxisControl::SlewX,
        AxisControl::SlewY,
        AxisControl::TgpZoom,
        AxisControl::AntennaElevation,
        AxisControl::LookX,
        AxisControl::LookY,
        AxisControl::ViewZoom,
    ];

    /// The two actions buttons work the control with instead of an axis, in the order the
    /// axis's row binds them (a hat: the direction pressed the first, the other the second);
    /// None: only an axis works it.
    pub fn buttons(self) -> Option<(Action, Action)> {
        use Action as A;
        Some(match self {
            AxisControl::LeftBrake | AxisControl::RightBrake => return None,
            // (The throttle's row has the buttons.)
            AxisControl::ThrottleRate => return None,
            AxisControl::Roll => (A::RollLeft, A::RollRight),
            AxisControl::Pitch => (A::PitchDown, A::PitchUp),
            AxisControl::Yaw => (A::YawLeft, A::YawRight),
            AxisControl::Throttle => (A::ThrottleUp, A::ThrottleDown),
            AxisControl::Nozzle => (A::NozzleDown, A::NozzleAft),
            AxisControl::SlewX => (A::SlewLeft, A::SlewRight),
            AxisControl::SlewY => (A::SlewUp, A::SlewDown),
            AxisControl::TgpZoom => (A::CameraZoomIn, A::CameraZoomOut),
            AxisControl::LookX => (A::PanLeft, A::PanRight),
            AxisControl::LookY => (A::PanUp, A::PanDown),
            AxisControl::ViewZoom => (A::ViewZoomIn, A::ViewZoomOut),
            AxisControl::AntennaElevation => (A::AntennaUp, A::AntennaDown),
        })
    }

    /// The axis's name in the player's language.
    pub fn name(self) -> &'static str {
        stealth_i18n::t!(match self {
            AxisControl::Roll => "axis-roll",
            AxisControl::Pitch => "axis-pitch",
            AxisControl::Yaw => "axis-rudder",
            AxisControl::Throttle => "axis-throttle",
            AxisControl::ThrottleRate => "axis-throttle-rate",
            AxisControl::SlewX => "axis-slew-x",
            AxisControl::SlewY => "axis-slew-y",
            AxisControl::Nozzle => "axis-nozzle",
            AxisControl::TgpZoom => "axis-tgp-zoom",
            AxisControl::LookX => "axis-look-x",
            AxisControl::LookY => "axis-look-y",
            AxisControl::ViewZoom => "axis-view-zoom",
            AxisControl::AntennaElevation => "axis-antenna-elevation",
            AxisControl::LeftBrake => "axis-left-brake",
            AxisControl::RightBrake => "axis-right-brake",
        })
    }
}

/// A bezel button binding's name: "MFD2 OSB 7" (the gun's and the actions' come from
/// `kg-gun-target` and `action_name`).
pub fn target_name(t: ButtonTarget) -> String {
    match t {
        ButtonTarget::Gun => stealth_i18n::t!("kg-gun-target").to_string(),
        ButtonTarget::Action(a) => action_name(a),
        ButtonTarget::Osb(panel, n) => {
            stealth_i18n::t!("kg-osb-target", mfd = panel as u32 + 1, osb = n as u32).to_string()
        }
        ButtonTarget::Viper(k) => k.binding_name(),
    }
}

/// What a device button does: the held gun trigger, a discrete action or an MFD panel's bezel
/// button.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonTarget {
    Gun,
    Action(Action),
    /// A bezel button of one of the player's own MFD panels: the panel (0..4, MFD1..MFD4, where
    /// it is mounted: `cockpit3d::physical`) and the button (1..=20, numbered clockwise from the
    /// top left one like the real ones).
    Osb(u8, u8),
    /// A control of the F-16's integrated control panel or power panels (`viper`), pressed as
    /// its cockpit cap is (a physical ICP's buttons, keys).
    Viper(crate::viper::Key),
}

/// A device input usable as a button: a real button, or an axis (hat, slider) pushed past half
/// way in one direction.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    Button(u32),
    AxisPositive(u32),
    AxisNegative(u32),
}

impl Source {
    /// The other direction of an axis used as a button (a hat's); None for a button.
    pub fn opposite(self) -> Option<Source> {
        match self {
            Source::Button(_) => None,
            Source::AxisPositive(c) => Some(Source::AxisNegative(c)),
            Source::AxisNegative(c) => Some(Source::AxisPositive(c)),
        }
    }

    /// The raw code of the button or axis.
    pub fn code(self) -> u32 {
        match self {
            Source::Button(c) | Source::AxisPositive(c) | Source::AxisNegative(c) => c,
        }
    }

    pub fn label(self) -> String {
        match self {
            Source::Button(c) => stealth_i18n::t!("input-button", n = c & 0xffff),
            Source::AxisPositive(c) => {
                format!("{} +", stealth_i18n::t!("input-axis", n = c & 0xffff))
            }
            Source::AxisNegative(c) => {
                format!("{} -", stealth_i18n::t!("input-axis", n = c & 0xffff))
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AxisMapping {
    pub control: AxisControl,
    /// The device's `Device::key` (older mappings: its name, which only counts while one
    /// connected device has it).
    pub device: String,
    /// Platform event code of the axis.
    pub code: u32,
    pub invert: bool,
    /// Centre dead zone, 0..1 (a toe brake's: of its travel from released; not used for the
    /// throttle).
    pub deadzone: f32,
    /// The response curve: 0 straight, up to 1 gentle about the centre and quick at the ends
    /// (`EXPO_RANGE`; not for the levers).
    #[serde(default)]
    pub expo: f32,
    /// The travel that gives the full value, 1 the whole (`SATURATION_RANGE`; not for the
    /// levers).
    #[serde(default = "full_travel")]
    pub saturation: f32,
}

fn full_travel() -> f32 {
    1.0
}

/// The axes' response curve and saturation ranges (`AxisMapping::expo`, `saturation`).
pub const EXPO_RANGE: std::ops::RangeInclusive<f32> = 0.0..=1.0;
pub const SATURATION_RANGE: std::ops::RangeInclusive<f32> = 0.5..=1.0;

impl AxisMapping {
    /// A mapping with the control's usual direction and dead zone: a stick or hat pushed
    /// forward reads negative, so the throttle, looking up and zooming in are inverted.
    pub fn new(control: AxisControl, device: String, code: u32) -> Self {
        let invert = matches!(
            control,
            AxisControl::Throttle
                | AxisControl::ThrottleRate
                | AxisControl::LookY
                | AxisControl::ViewZoom
        );
        let deadzone = match control {
            AxisControl::Throttle | AxisControl::Nozzle | AxisControl::TgpZoom => 0.0,
            AxisControl::ThrottleRate
            | AxisControl::SlewX
            | AxisControl::SlewY
            | AxisControl::LookX
            | AxisControl::LookY
            | AxisControl::ViewZoom => 0.1,
            // A knob's centre detent.
            AxisControl::AntennaElevation => 0.02,
            _ => 0.05,
        };
        Self { control, device, code, invert, deadzone, expo: 0.0, saturation: 1.0 }
    }

    /// The control's value from the raw axis value (-1..1): -1..1 for the stick and rudder,
    /// 0..1 for the throttle, the nozzles, the zoom and the toe brakes.
    pub fn output(&self, raw: f32) -> f32 {
        let v = if self.invert { -raw } else { raw };
        if self.control.lever() {
            let v = ((v + 1.0) / 2.0).clamp(0.0, 1.0);
            // A pedal at rest, or a foot resting on it, does not brake.
            let dz = if self.control.brake() { self.deadzone.clamp(0.0, 0.9) } else { 0.0 };
            return ((v - dz) / (1.0 - dz)).max(0.0);
        }
        // Past the dead zone to the saturation's travel, then the curve.
        let dz = self.deadzone.clamp(0.0, 0.9);
        let full = self.saturation.clamp(*SATURATION_RANGE.start(), 1.0).max(dz + 0.05);
        if v.abs() <= dz {
            return 0.0;
        }
        let x = ((v.abs() - dz) / (full - dz)).min(1.0);
        let e = self.expo.clamp(*EXPO_RANGE.start(), *EXPO_RANGE.end());
        v.signum() * ((1.0 - e) * x + e * x * x * x)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ButtonMapping {
    pub target: ButtonTarget,
    pub device: String,
    pub source: Source,
    /// The button's second function: with the DX shift (`Action::DxShift`) held.
    #[serde(default)]
    pub shifted: bool,
}

/// An input's label, with the DX shift held or not: "DX+Button 3".
pub fn shift_label(source: Source, shifted: bool) -> String {
    if shifted { format!("DX+{}", source.label()) } else { source.label() }
}

impl ButtonMapping {
    pub fn label(&self) -> String {
        shift_label(self.source, self.shifted)
    }

    /// The raw code of the button or axis.
    pub fn code(&self) -> u32 {
        self.source.code()
    }
}

/// A control or target a built-in device layout binds (`hotas_profiles`), as the player clears
/// it.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Axis(AxisControl),
    Button(ButtonTarget),
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VrHand {
    Left,
    Right,
}

/// A VR controller input usable as a button (thumbstick directions count when pushed most of
/// the way).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VrInput {
    Trigger,
    /// A / X.
    Primary,
    /// B / Y.
    Secondary,
    ThumbClick,
    ThumbUp,
    ThumbDown,
    ThumbLeft,
    ThumbRight,
    /// The grip (squeeze), pressed most of the way; free to bind once grabbing is on another
    /// input (`VrGrab`).
    Grip,
}

impl VrInput {
    pub const ALL: [VrInput; 9] = [
        VrInput::Grip,
        VrInput::Trigger,
        VrInput::Primary,
        VrInput::Secondary,
        VrInput::ThumbClick,
        VrInput::ThumbUp,
        VrInput::ThumbDown,
        VrInput::ThumbLeft,
        VrInput::ThumbRight,
    ];

    /// The input's name (the key guide draws it with the stroke font: in
    /// [`stealth_i18n::ts`]).
    pub fn name(self, hand: VrHand) -> &'static str {
        let id = match (self, hand) {
            (VrInput::Trigger, _) => "vr-trigger",
            (VrInput::Primary, VrHand::Left) => return "X",
            (VrInput::Primary, VrHand::Right) => return "A",
            (VrInput::Secondary, VrHand::Left) => return "Y",
            (VrInput::Secondary, VrHand::Right) => return "B",
            (VrInput::ThumbClick, _) => "vr-stick-click",
            (VrInput::ThumbUp, _) => "vr-stick-up",
            (VrInput::ThumbDown, _) => "vr-stick-down",
            (VrInput::ThumbLeft, _) => "vr-stick-left",
            (VrInput::ThumbRight, _) => "vr-stick-right",
            (VrInput::Grip, _) => "vr-grip",
        };
        stealth_i18n::ts!(id)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct VrButtonMapping {
    pub hand: VrHand,
    pub input: VrInput,
    pub target: ButtonTarget,
}

/// How a VR hand grabs the stick, the throttle, the ejection handle and the kneeboard: holding
/// an input (the grip by default), or with `toggle` pressing it once to take and again to let
/// go. Some runtimes and controllers (SteamVR streaming a Quest) may not report the grip, so it
/// can be another button. The input does nothing else meanwhile.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(default)]
pub struct VrGrab {
    pub input: VrInput,
    pub toggle: bool,
}

impl Default for VrGrab {
    fn default() -> Self {
        Self { input: VrInput::Grip, toggle: false }
    }
}

impl VrGrab {
    /// The inputs that can grab (the trigger fires and presses the cockpit's controls, the
    /// thumbstick's directions slew and target).
    pub const INPUTS: [VrInput; 4] =
        [VrInput::Grip, VrInput::Primary, VrInput::Secondary, VrInput::ThumbClick];
}

/// A mouse button, as saved in the mapping.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseInput {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

impl MouseInput {
    pub fn button(self) -> MouseButton {
        match self {
            MouseInput::Left => MouseButton::Left,
            MouseInput::Right => MouseButton::Right,
            MouseInput::Middle => MouseButton::Middle,
            MouseInput::Back => MouseButton::Back,
            MouseInput::Forward => MouseButton::Forward,
            MouseInput::Other(n) => MouseButton::Other(n),
        }
    }

    /// The button's name in the player's language ("Right mouse button").
    pub fn label(self) -> String {
        match self {
            MouseInput::Left => stealth_i18n::t!("input-mouse-left").to_string(),
            MouseInput::Right => stealth_i18n::t!("input-mouse-right").to_string(),
            MouseInput::Middle => stealth_i18n::t!("input-mouse-middle").to_string(),
            MouseInput::Back => stealth_i18n::t!("input-mouse-back").to_string(),
            MouseInput::Forward => stealth_i18n::t!("input-mouse-forward").to_string(),
            MouseInput::Other(n) => stealth_i18n::t!("input-mouse-other", n = n).to_string(),
        }
    }

    /// The button's short name for the key guide's stroke font ("MOUSE_R").
    pub fn short(self) -> String {
        match self {
            MouseInput::Left => "MOUSE_L".into(),
            MouseInput::Right => "MOUSE_R".into(),
            MouseInput::Middle => "MOUSE_M".into(),
            MouseInput::Back => "MOUSE_4".into(),
            MouseInput::Forward => "MOUSE_5".into(),
            MouseInput::Other(n) => format!("MOUSE_{n}"),
        }
    }
}

/// A mouse button bound to the gun or an action (no modifier).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MouseMapping {
    pub target: ButtonTarget,
    pub button: MouseInput,
}

/// The mouse buttons' default actions: the right one looks around, the left one presses the
/// cockpit's controls.
pub fn default_mouse_mappings() -> Vec<MouseMapping> {
    [(MouseInput::Right, Action::MouseLook), (MouseInput::Left, Action::ClickControl)]
        .into_iter()
        .map(|(button, a)| MouseMapping { target: ButtonTarget::Action(a), button })
        .collect()
}

/// A keyboard key (with a modifier) bound to the gun or an action.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct KeyMapping {
    pub target: ButtonTarget,
    pub mods: Mods,
    #[serde(with = "key_name")]
    pub key: KeyCode,
}

impl KeyMapping {
    pub fn label(&self) -> String {
        crate::input::key_label(self.mods, self.key)
    }
}

/// Keys saved by their `KeyCode` variant name.
mod key_name {
    use bevy::prelude::KeyCode;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(key: &KeyCode, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{key:?}"))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<KeyCode, D::Error> {
        let name = String::deserialize(d)?;
        crate::input::key_from_name(&name)
            .ok_or_else(|| D::Error::custom(format!("unknown key {name}")))
    }
}

/// Default VR controller buttons, as a HOTAS: the right hand flies and fights (trigger fires,
/// A the gun, B the next weapon), its thumbstick only targets (up: nearest target ahead, down:
/// drop the locks, right: next target, left: designate, click: the radio's push-to-talk); the
/// left hand runs
/// the aircraft (trigger brakes, X flare, Y chaff) and its thumbstick slews the cursor, its click
/// locking what is under it. The decoy is on the cockpit's DECOY button. The triggers only count
/// while the hand holds the stick or throttle (otherwise they press the cockpit control under the
/// fingertip). Wheel brakes on a VR button are on while it is held.
pub fn default_vr_buttons() -> Vec<VrButtonMapping> {
    use Action as A;
    use VrHand::*;
    use VrInput::*;
    [
        (Right, Trigger, ButtonTarget::Action(A::FireWeapon)),
        (Right, Primary, ButtonTarget::Gun),
        (Right, Secondary, ButtonTarget::Action(A::SelectWeapon)),
        (Right, ThumbUp, ButtonTarget::Action(A::NearestTarget)),
        (Right, ThumbDown, ButtonTarget::Action(A::ClearTarget)),
        (Right, ThumbRight, ButtonTarget::Action(A::SelectTarget)),
        (Right, ThumbLeft, ButtonTarget::Action(A::DesignateTarget)),
        (Right, ThumbClick, ButtonTarget::Action(A::Ptt)),
        (Left, Trigger, ButtonTarget::Action(A::Brakes)),
        (Left, Primary, ButtonTarget::Action(A::Flare)),
        (Left, Secondary, ButtonTarget::Action(A::Chaff)),
        (Left, ThumbClick, ButtonTarget::Action(A::LockCursor)),
    ]
    .into_iter()
    .map(|(hand, input, target)| VrButtonMapping { hand, input, target })
    .collect()
}

/// The default VR buttons from mapping version 5 to 8 (`migrate` replaces them, unchanged, by
/// the current ones).
fn vr_buttons_v8() -> Vec<VrButtonMapping> {
    use Action as A;
    use VrHand::*;
    use VrInput::*;
    [
        (Right, Trigger, ButtonTarget::Action(A::FireWeapon)),
        (Right, Primary, ButtonTarget::Gun),
        (Right, Secondary, ButtonTarget::Action(A::SelectWeapon)),
        (Right, ThumbUp, ButtonTarget::Action(A::NearestTarget)),
        (Right, ThumbDown, ButtonTarget::Action(A::ClearTarget)),
        (Right, ThumbRight, ButtonTarget::Action(A::SelectTarget)),
        (Right, ThumbLeft, ButtonTarget::Action(A::DesignateTarget)),
        (Right, ThumbClick, ButtonTarget::Action(A::LockCursor)),
        (Left, Trigger, ButtonTarget::Action(A::Brakes)),
        (Left, Primary, ButtonTarget::Action(A::Flare)),
        (Left, Secondary, ButtonTarget::Action(A::Chaff)),
        (Left, ThumbClick, ButtonTarget::Action(A::BayDoors)),
    ]
    .into_iter()
    .map(|(hand, input, target)| VrButtonMapping { hand, input, target })
    .collect()
}

/// The default VR buttons up to mapping version 4 (`migrate` replaces them, unchanged, by the
/// current ones).
fn vr_buttons_v4() -> Vec<VrButtonMapping> {
    use Action as A;
    use VrHand::*;
    use VrInput::*;
    [
        (Right, Trigger, ButtonTarget::Action(A::FireWeapon)),
        (Right, Primary, ButtonTarget::Gun),
        (Right, Secondary, ButtonTarget::Action(A::SelectWeapon)),
        (Right, ThumbClick, ButtonTarget::Action(A::NearestTarget)),
        (Right, ThumbRight, ButtonTarget::Action(A::SelectTarget)),
        (Right, ThumbDown, ButtonTarget::Action(A::DesignateTarget)),
        (Left, Trigger, ButtonTarget::Action(A::Brakes)),
        (Right, ThumbLeft, ButtonTarget::Action(A::BayDoors)),
        (Left, Primary, ButtonTarget::Action(A::Flare)),
        (Left, Secondary, ButtonTarget::Action(A::Chaff)),
        (Left, ThumbClick, ButtonTarget::Action(A::LockCursor)),
        (Right, ThumbUp, ButtonTarget::Action(A::Decoy)),
    ]
    .into_iter()
    .map(|(hand, input, target)| VrButtonMapping { hand, input, target })
    .collect()
}

const FILE: &str = "input.json";

/// Saved input mapping (`<config dir>/stealth-mission-89/input.json`).
#[derive(Resource, Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct InputConfig {
    /// The built-in gamepad layout (left stick, triggers, face buttons) on top of the mapping.
    pub gamepad_defaults: bool,
    pub axes: Vec<AxisMapping>,
    pub buttons: Vec<ButtonMapping>,
    pub vr_buttons: Vec<VrButtonMapping>,
    /// How the left and right hand grab (a mapping from before it grabs with the grips).
    pub vr_grab: [VrGrab; 2],
    /// Keyboard keys for the gun, the actions and the keyboard stick.
    pub keys: Vec<KeyMapping>,
    /// Mouse buttons for the gun and the actions (a mapping from before them gets the
    /// defaults).
    pub mouse: Vec<MouseMapping>,
    /// The built-in layouts of known sticks, throttles and pedals (`hotas_profiles`) under the
    /// mapping: a control or target the mapping doesn't bind does what the layout says.
    pub device_defaults: bool,
    /// The built-in layouts' bindings the player cleared.
    pub cleared_defaults: Vec<Slot>,
    /// Force feedback strength on an FFB base (`ffb`): 0 off .. 1 full.
    pub ffb_strength: f32,
    /// A WinWing ViperAce ICP plugged in shows the flown aircraft's DED, or the campaign's
    /// status (`viper::mirror`).
    pub icp_ded: bool,
    /// The control profile's name (`control_profiles`); empty: the default one.
    pub profile: String,
    /// Mapping version (`migrate`); files from before the versions read 0.
    #[serde(default)]
    pub version: u32,
}

/// 1: the cursor lock (NumpadEnter, left thumbstick click) and SOI keys. 2: camera zoom keys.
/// 3: the left VR trigger holds the brakes, the bay doors move to the right thumbstick left;
/// the bombsight mode key. 4: the stick keys (the arrows) became bindable. 5: the rudder keys
/// (Q / E); the VR thumbsticks as a HOTAS (the right one targets only). 6: the trim keys
/// (Alt + arrows, Alt + Home). 7: the master caution key (Alt + C). 8: the free view key
/// (Shift + F7). 9: the VR stick clicks swap (left locks, right bay doors). 10: the GIF
/// recording key (F12). 11: the radio's push-to-talk key (CapsLock). 12: the right VR stick
/// click talks on the radio instead of moving the bay doors. 13: the view zoom keys (Numpad *
/// and /). 14: the RWR priority and target separate keys (Alt + W, Alt + E). 15: the helmet
/// display mode key (H). 16: the HUD colour key (Shift + H). 17: the padlock and fly-by view keys
/// (Shift + P, Shift + F12). 18: the cursor slew keys, fixed before (the keypad). 19: the radar
/// antenna elevation keys (Alt + PageUp / PageDown). 20: the wing sweep keys (Alt + G / F / H).
/// 21: the jettison keys (Alt + J, Shift + J). 22: the IFF key (I). 23: the countermeasures
/// program key (Shift + 1). 24: the hide controls key (Alt + K). 25: the voice order key (U).
/// 26: the controls indicator key (Right Ctrl + Enter). 27: the mouse flight key (Alt + M).
const VERSION: u32 = 27;

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            gamepad_defaults: true,
            axes: Vec::new(),
            buttons: Vec::new(),
            vr_buttons: default_vr_buttons(),
            vr_grab: [VrGrab::default(); 2],
            keys: crate::input::default_key_mappings(),
            mouse: default_mouse_mappings(),
            device_defaults: true,
            cleared_defaults: Vec::new(),
            ffb_strength: 0.8,
            icp_ded: true,
            profile: String::new(),
            version: VERSION,
        }
    }
}

impl InputConfig {
    /// Whether a key's binding is the one meant with the modifier held (`input::held_mods`). The
    /// right Ctrl with a key that has no binding with it is no modifier (it may be bound to
    /// something itself, held as another key is pressed).
    pub fn mods_held(&self, m: &KeyMapping, held: crate::input::Mods) -> bool {
        use crate::input::Mods;
        let bound = || self.keys.iter().any(|o| o.key == m.key && o.mods == Mods::RightCtrl);
        m.mods == held || held == Mods::RightCtrl && m.mods == Mods::None && !bound()
    }

    pub fn load() -> Self {
        let Some(mut c) = crate::prefs::load_json::<Self>(FILE) else { return Self::default() };
        if c.migrate()
            && let Err(e) = c.save()
        {
            warn!("saving {FILE}: {e}");
        }
        c
    }

    /// A mapping from its JSON (a control profile's), brought up to date.
    pub fn from_json(text: &str) -> anyhow::Result<Self> {
        // Every field has a default: anything else's JSON would read as the default mapping.
        let v: serde_json::Value = serde_json::from_str(text)?;
        let mapping = ["axes", "buttons", "keys"].iter().all(|k| v[k].is_array());
        anyhow::ensure!(mapping, "not a control profile");
        let mut c: Self = serde_json::from_value(v)?;
        c.migrate();
        Ok(c)
    }

    /// Brings an older saved mapping up to date; true if it changed. Every version: new actions
    /// get their default keys where those are free. Version 1: NumpadEnter locks the cursor
    /// target instead of firing, the left thumbstick click locks (the decoy moves to the right
    /// stick up).
    fn migrate(&mut self) -> bool {
        if self.version >= VERSION {
            return false;
        }
        use crate::input::{Action, Mods};
        if self.version < 1 {
            for k in &mut self.keys {
                if k.mods == Mods::None
                    && k.key == KeyCode::NumpadEnter
                    && k.target == ButtonTarget::Action(Action::FireWeapon)
                {
                    k.target = ButtonTarget::Action(Action::LockCursor);
                }
            }
            let slot = |c: &Self, hand: VrHand, input: VrInput| {
                c.vr_buttons.iter().position(|m| m.hand == hand && m.input == input)
            };
            if let Some(i) = slot(self, VrHand::Left, VrInput::ThumbClick)
                && self.vr_buttons[i].target == ButtonTarget::Action(Action::Decoy)
            {
                self.vr_buttons[i].target = ButtonTarget::Action(Action::LockCursor);
                if slot(self, VrHand::Right, VrInput::ThumbUp).is_none() {
                    self.vr_buttons.push(VrButtonMapping {
                        hand: VrHand::Right,
                        input: VrInput::ThumbUp,
                        target: ButtonTarget::Action(Action::Decoy),
                    });
                }
            }
        }
        if self.version < 3 {
            let slot = |c: &Self, hand: VrHand, input: VrInput| {
                c.vr_buttons.iter().position(|m| m.hand == hand && m.input == input)
            };
            if let Some(i) = slot(self, VrHand::Left, VrInput::Trigger)
                && self.vr_buttons[i].target == ButtonTarget::Action(Action::BayDoors)
            {
                self.vr_buttons[i].target = ButtonTarget::Action(Action::Brakes);
                if slot(self, VrHand::Right, VrInput::ThumbLeft).is_none() {
                    self.vr_buttons.push(VrButtonMapping {
                        hand: VrHand::Right,
                        input: VrInput::ThumbLeft,
                        target: ButtonTarget::Action(Action::BayDoors),
                    });
                }
            }
        }
        // The old default VR buttons, unchanged, become the new ones (a customised set stays).
        if self.version < 5 {
            let old = vr_buttons_v4();
            if self.vr_buttons.len() == old.len() && old.iter().all(|m| self.vr_buttons.contains(m))
            {
                self.vr_buttons = default_vr_buttons();
            }
        }
        if self.version < 9 {
            let old = vr_buttons_v8();
            if self.vr_buttons.len() == old.len() && old.iter().all(|m| self.vr_buttons.contains(m))
            {
                self.vr_buttons = default_vr_buttons();
            }
        }
        if self.version < 12
            && let Some(m) = self.vr_buttons.iter_mut().find(|m| {
                m.hand == VrHand::Right
                    && m.input == VrInput::ThumbClick
                    && m.target == ButtonTarget::Action(Action::BayDoors)
            })
        {
            m.target = ButtonTarget::Action(Action::Ptt);
        }
        // The cursor slew keys were fixed: the keypad, its diagonals bound to two directions
        // (which the loop below would leave out), where the keys are still free.
        if self.version < 18 {
            let slew = |t: ButtonTarget| matches!(t, ButtonTarget::Action(a) if a.slew_direction().is_some());
            if !self.keys.iter().any(|k| slew(k.target)) {
                let taken: Vec<(Mods, KeyCode)> =
                    self.keys.iter().map(|k| (k.mods, k.key)).collect();
                self.keys.extend(
                    crate::input::default_key_mappings()
                        .into_iter()
                        .filter(|d| slew(d.target) && !taken.contains(&(d.mods, d.key))),
                );
            }
        }
        for d in crate::input::default_key_mappings() {
            let free = !self.keys.iter().any(|k| k.mods == d.mods && k.key == d.key);
            if free && self.keys_for(d.target).next().is_none() {
                self.keys.push(d);
            }
        }
        self.version = VERSION;
        true
    }

    pub fn save(&self) -> anyhow::Result<()> {
        crate::prefs::save_json(FILE, self)
    }

    pub fn button(&self, target: ButtonTarget) -> Option<&ButtonMapping> {
        self.buttons.iter().find(|m| m.target == target)
    }

    /// Binds an axis, taking it away from any other control.
    pub fn bind_axis(&mut self, control: AxisControl, device: String, code: u32) {
        self.axes.retain(|m| m.control != control && !(m.device == device && m.code == code));
        self.axes.push(AxisMapping::new(control, device, code));
    }

    /// Whether the mapping binds this device input to anything (a function with the DX shift
    /// leaves what it does without free).
    fn uses(&self, device: &str, code: u32) -> bool {
        self.axes.iter().any(|m| m.device == device && m.code == code)
            || self.buttons.iter().any(|m| !m.shifted && m.device == device && m.code() == code)
    }

    /// Whether a built-in layout's axis binding counts: the mapping binds neither its control
    /// nor its axis, and the player hasn't cleared it.
    fn takes_default_axis(&self, m: &AxisMapping) -> bool {
        self.device_defaults
            && !self.cleared_defaults.contains(&Slot::Axis(m.control))
            && !self.axes.iter().any(|a| a.control == m.control)
            && !self.uses(&m.device, m.code)
    }

    /// Whether a built-in layout's button binding counts (as `takes_default_axis`).
    fn takes_default_button(&self, m: &ButtonMapping) -> bool {
        self.device_defaults
            && !self.cleared_defaults.contains(&Slot::Button(m.target))
            && self.button(m.target).is_none()
            && !self.uses(&m.device, m.code())
    }

    /// Binds a button, taking it away from any other target.
    pub fn bind_button(&mut self, target: ButtonTarget, device: String, source: Source) {
        self.bind_button_on(target, device, source, false);
    }

    /// Binds a button, with the DX shift held (`shifted`) or without, taking it away from the
    /// target it had so. The DX shift itself takes the button whole.
    pub fn bind_button_on(
        &mut self,
        target: ButtonTarget,
        device: String,
        source: Source,
        shifted: bool,
    ) {
        let whole = target == DX_SHIFT;
        let shifted = shifted && !whole;
        self.buttons.retain(|m| {
            let same = m.device == device && m.source == source;
            m.target != target && !(same && (whole || m.shifted == shifted))
        });
        self.buttons.push(ButtonMapping { target, device, source, shifted });
    }

    /// Keys bound to a target.
    pub fn keys_for(&self, target: ButtonTarget) -> impl Iterator<Item = &KeyMapping> {
        self.keys.iter().filter(move |m| m.target == target)
    }

    /// Adds a key to a target, taking it away from any other target.
    pub fn bind_key(&mut self, target: ButtonTarget, mods: Mods, key: KeyCode) {
        self.keys.retain(|m| !(m.mods == mods && m.key == key));
        self.keys.push(KeyMapping { target, mods, key });
    }

    /// Mouse buttons bound to a target.
    pub fn mouse_for(&self, target: ButtonTarget) -> impl Iterator<Item = MouseInput> + '_ {
        self.mouse.iter().filter(move |m| m.target == target).map(|m| m.button)
    }

    /// Adds a mouse button to a target, taking it away from any other target.
    pub fn bind_mouse(&mut self, target: ButtonTarget, button: MouseInput) {
        self.mouse.retain(|m| m.button != button);
        self.mouse.push(MouseMapping { target, button });
    }

    pub fn vr_button(&self, hand: VrHand, input: VrInput) -> Option<ButtonTarget> {
        self.vr_buttons.iter().find(|m| m.hand == hand && m.input == input).map(|m| m.target)
    }

    /// How a hand grabs.
    pub fn vr_grab(&self, hand: VrHand) -> VrGrab {
        self.vr_grab[hand as usize]
    }

    /// Whether a VR controller input grabs (and so does not do what it is mapped to).
    pub fn vr_grabs(&self, hand: VrHand, input: VrInput) -> bool {
        self.vr_grab(hand).input == input
    }

    /// Sets (or with None clears) what a VR controller input does.
    pub fn bind_vr(&mut self, hand: VrHand, input: VrInput, target: Option<ButtonTarget>) {
        self.vr_buttons.retain(|m| !(m.hand == hand && m.input == input));
        if let Some(target) = target {
            self.vr_buttons.push(VrButtonMapping { hand, input, target });
        }
    }
}

/// The DX shift: held, the joystick buttons do their second functions
/// (`ButtonMapping::shifted`).
pub const DX_SHIFT: ButtonTarget = ButtonTarget::Action(Action::DxShift);

/// How far (-1..1) an analog trigger is let go that it is at rest (it does not always come back
/// to nothing).
const TRIGGER_REST: f32 = -0.6;

/// A connected joystick, HOTAS part, pedals or gamepad.
#[derive(Debug, Default, Clone)]
pub struct Device {
    pub name: String,
    /// The USB product name, where the platform's name is a generic one (Windows calls every
    /// stick, throttle and pedal set "HID-compliant game controller" or "USB HID device").
    product: Option<String>,
    /// What mappings name the device by: the product name (else the name), the USB vendor and
    /// product ids, and "#2", "#3" for further devices of the same model.
    pub key: String,
    /// The key by the platform's name, as older mappings named a device with a product name.
    alias: String,
    usb_id: Option<(u16, u16)>,
    /// The device's built-in layout, if it is a known model.
    profile: Option<&'static crate::hotas_profiles::Profile>,
    /// The layout's bindings, under this device's key (the first device of the model only).
    default_axes: Vec<AxisMapping>,
    default_buttons: Vec<ButtonMapping>,
    /// The standard gamepad layout's inputs and their raw codes, as Bevy's gamepad layer sees
    /// the device (through gilrs' mapping: an SDL one, else gilrs' fallback Xbox layout, which
    /// makes every HOTAS a gamepad there).
    standard: Vec<(u32, GamepadInput)>,
    /// A joystick, HOTAS part or pedals rather than a gamepad (see `is_joystick`).
    joystick: bool,
    pub axes: BTreeMap<u32, f32>,
    /// Analog buttons also exposed as axes; button capture must not bind their release.
    pub button_axes: BTreeSet<u32>,
    pub buttons: BTreeSet<u32>,
    /// Buttons pressed since the last poll, released again or not: a short press (a switch
    /// sending a pulse) can come and go between two frames and must still count once.
    pub pulsed: BTreeSet<u32>,
    prev_buttons: BTreeSet<u32>,
    prev_axes: BTreeMap<u32, f32>,
    /// The inputs that do their second function (`set_layers`).
    on_shift: HashSet<Source>,
}

impl Device {
    /// Which of the inputs with a second function do it, the DX shift held (`shift`) or not. A
    /// button keeps the function it was pressed with until let go, so letting go of the shift
    /// first does not set off the other one.
    fn set_layers(&mut self, second: &[Source], shift: bool) {
        let on = second.iter().copied().filter(|&s| {
            let was = self.on_shift.contains(&s);
            if self.active(s, false) {
                return if self.active(s, true) { was } else { shift };
            }
            // A trigger on its way back does not yet do anything else.
            let pulled = matches!(s, Source::Button(c) if self.button_axes.contains(&c)
                && self.axes.get(&c).is_some_and(|&v| v > TRIGGER_REST));
            shift || was && pulled
        });
        self.on_shift = on.collect();
    }

    fn new(pad: gilrs::Gamepad) -> Self {
        let usb_id = pad.vendor_id().zip(pad.product_id());
        #[cfg(windows)]
        let product = usb_id.and_then(|(v, p)| windows_hid::product(v, p));
        // The browser's id carries the USB ids (Chrome: "Name (... Vendor: 045e Product: 0b13)",
        // Firefox: "045e-0b13-Name"): without them, a mapping fits the device in either.
        #[cfg(target_arch = "wasm32")]
        let product = Some(web_name(pad.name()).to_string()).filter(|n| n != pad.name());
        #[cfg(not(any(windows, target_arch = "wasm32")))]
        let product = None;
        let buttons = STANDARD_BUTTONS
            .iter()
            .filter_map(|&(g, b)| Some((pad.button_code(g)?.into_u32(), GamepadInput::Button(b))));
        let axes = STANDARD_AXES
            .iter()
            .filter_map(|&(g, a)| Some((pad.axis_code(g)?.into_u32(), GamepadInput::Axis(a))));
        let dpad = STANDARD_DPAD_AXES.iter().filter_map(|&(g, bs)| Some((pad.axis_code(g)?, bs)));
        let dpad = dpad.flat_map(|(c, bs)| bs.map(|b| (c.into_u32(), GamepadInput::Button(b))));
        let standard = buttons.chain(axes).chain(dpad).collect();
        let profile = usb_id.and_then(crate::hotas_profiles::find);
        if let Some(p) = profile {
            info!("joystick {}: built-in layout {}", pad.name(), p.name);
        }
        let joystick = is_joystick(&pad, profile.is_some());
        Self {
            name: pad.name().to_string(),
            product,
            usb_id,
            profile,
            standard,
            joystick,
            ..default()
        }
    }

    /// The USB vendor and product ids, where the platform tells them.
    pub fn usb_id(&self) -> Option<(u16, u16)> {
        self.usb_id
    }

    /// A buttons-only joystick read from its evdev node: no gamepad layout.
    #[cfg(target_os = "linux")]
    fn evdev(name: String, usb_id: Option<(u16, u16)>) -> Self {
        let profile = usb_id.and_then(crate::hotas_profiles::find);
        if let Some(p) = profile {
            info!("joystick {name}: built-in layout {}", p.name);
        }
        Self { name, usb_id, profile, joystick: true, ..default() }
    }

    /// gilrs sends values for digital buttons too. Read these directly so analog releases
    /// and repeated pulls do not depend on its synthesized ButtonPressed/ButtonReleased events.
    pub(super) fn button_changed(&mut self, code: u32, value: f32, analog: bool) {
        // Match gilrs' default press/release thresholds, with hysteresis near the press point.
        if value >= 0.75 {
            if self.buttons.insert(code) {
                self.pulsed.insert(code);
            }
        } else if value <= 0.65 {
            self.buttons.remove(&code);
        }
        if analog {
            self.button_axes.insert(code);
            // AxisMapping expects -1..1, including for throttle and other 0..1 controls.
            self.axes.insert(code, value * 2.0 - 1.0);
        }
    }

    fn active(&self, source: Source, prev: bool) -> bool {
        let (buttons, axes) =
            if prev { (&self.prev_buttons, &self.prev_axes) } else { (&self.buttons, &self.axes) };
        match source {
            Source::Button(c) => buttons.contains(&c) || !prev && self.pulsed.contains(&c),
            Source::AxisPositive(c) => axes.get(&c).is_some_and(|v| *v > 0.5),
            Source::AxisNegative(c) => axes.get(&c).is_some_and(|v| *v < -0.5),
        }
    }

    /// The built-in layout's bindings, for the first device of its model only (a second one of
    /// a pair is left for the player to bind).
    fn set_defaults(&mut self) {
        let first = self
            .key
            .rsplit_once(" #")
            .is_none_or(|(_, n)| n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()));
        (self.default_axes, self.default_buttons) =
            match (self.profile, crate::hotas_profiles::PLATFORM) {
                (Some(p), Some(platform)) if first => p.mappings(&self.key, platform),
                _ => Default::default(),
            };
    }

    /// Starts a poll: the state so far becomes the previous one.
    pub(crate) fn next_frame(&mut self) {
        self.prev_buttons.clone_from(&self.buttons);
        self.prev_axes.clone_from(&self.axes);
        self.pulsed.clear();
    }

    /// The buttons pressed since the last poll (a press already released too).
    pub fn just_pressed(&self) -> impl Iterator<Item = u32> + '_ {
        self.pulsed.difference(&self.prev_buttons).copied()
    }

    /// The buttons down now or pressed since the last poll.
    pub fn down(&self) -> impl Iterator<Item = u32> + '_ {
        self.buttons.union(&self.pulsed).copied()
    }
}

/// Whether a device (before `raw_mapping`) is a joystick, HOTAS part or pedals, not a gamepad:
/// a model with a built-in layout, else one neither SDL's database maps nor the platform knows
/// as a gamepad (Windows Gaming Input's Gamepad, which gilrs gives a nil UUID; on Linux a
/// gamepad's buttons, BTN_SOUTH and on, which gilrs' own mapping keeps). Elsewhere (macOS, the
/// browser) only the built-in layouts tell.
fn is_joystick(pad: &gilrs::Gamepad, profiled: bool) -> bool {
    if profiled {
        return true;
    }
    if pad.mapping_source() == gilrs::MappingSource::SdlMappings {
        return false;
    }
    if cfg!(windows) {
        pad.uuid() != [0; 16]
    } else if cfg!(target_os = "linux") {
        pad.button_code(gilrs::Button::South).is_none()
    } else {
        false
    }
}

/// A browser gamepad id without the USB ids and mapping Chrome and Firefox add to the name.
#[cfg(any(target_arch = "wasm32", test))]
fn web_name(id: &str) -> &str {
    let hex4 = |s: &str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_hexdigit());
    // Firefox: "045e-0b13-Name".
    let id = match id.get(..10) {
        Some(p) if hex4(&p[..4]) && &p[4..5] == "-" && hex4(&p[5..9]) && &p[9..] == "-" => {
            &id[10..]
        }
        _ => id,
    };
    // Chrome: "Name (STANDARD GAMEPAD Vendor: 045e Product: 0b13)", "Name (Vendor: ...)".
    match id.strip_suffix(')').and_then(|s| s.rfind(" (").map(|i| (i, s))) {
        Some((i, s)) if s[i..].contains("Vendor: ") || s[i..].contains("STANDARD GAMEPAD") => {
            id[..i].trim_end()
        }
        _ => id,
    }
}

/// The inputs the standard gamepad layout uses (`crate::input::read_gamepad`), as gilrs and
/// Bevy name them.
const STANDARD_BUTTONS: [(gilrs::Button, GamepadButton); 15] = [
    (gilrs::Button::South, GamepadButton::South),
    (gilrs::Button::East, GamepadButton::East),
    (gilrs::Button::North, GamepadButton::North),
    (gilrs::Button::West, GamepadButton::West),
    (gilrs::Button::LeftTrigger, GamepadButton::LeftTrigger),
    (gilrs::Button::RightTrigger, GamepadButton::RightTrigger),
    (gilrs::Button::LeftTrigger2, GamepadButton::LeftTrigger2),
    (gilrs::Button::RightTrigger2, GamepadButton::RightTrigger2),
    (gilrs::Button::Select, GamepadButton::Select),
    (gilrs::Button::LeftThumb, GamepadButton::LeftThumb),
    (gilrs::Button::RightThumb, GamepadButton::RightThumb),
    (gilrs::Button::DPadUp, GamepadButton::DPadUp),
    (gilrs::Button::DPadDown, GamepadButton::DPadDown),
    (gilrs::Button::DPadLeft, GamepadButton::DPadLeft),
    (gilrs::Button::DPadRight, GamepadButton::DPadRight),
];
/// The D-pad as a hat's two axes (gilrs' fallback layout makes a joystick's point-of-view hat
/// one): binding the hat frees both of its directions.
const STANDARD_DPAD_AXES: [(gilrs::Axis, [GamepadButton; 2]); 2] = [
    (gilrs::Axis::DPadX, [GamepadButton::DPadLeft, GamepadButton::DPadRight]),
    (gilrs::Axis::DPadY, [GamepadButton::DPadUp, GamepadButton::DPadDown]),
];
const STANDARD_AXES: [(gilrs::Axis, GamepadAxis); 3] = [
    (gilrs::Axis::LeftStickX, GamepadAxis::LeftStickX),
    (gilrs::Axis::LeftStickY, GamepadAxis::LeftStickY),
    (gilrs::Axis::RightStickX, GamepadAxis::RightStickX),
];

/// A device: one gilrs reads, or (Linux) a buttons-only one read from its evdev node
/// (`hotas_evdev`), which gilrs leaves out.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum DeviceId {
    Gilrs(gilrs::GamepadId),
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Evdev(u32),
}

impl DeviceId {
    /// Connection order: gilrs' devices, then the evdev ones.
    fn order(self) -> (u8, usize) {
        match self {
            DeviceId::Gilrs(id) => (0, usize::from(id)),
            DeviceId::Evdev(id) => (1, id as usize),
        }
    }
}

/// Sets each device's `key`; devices of the same model are numbered in connection order.
fn assign_keys(devices: &mut HashMap<DeviceId, Device>) {
    let mut ids: Vec<_> = devices.keys().copied().collect();
    ids.sort_by_key(|id| id.order());
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut key = |name: &str, usb_id: Option<(u16, u16)>| {
        let base = match usb_id {
            Some((v, p)) => format!("{name} [{v:04x}:{p:04x}]"),
            None => name.to_string(),
        };
        let n = seen.entry(base.clone()).or_default();
        *n += 1;
        if *n == 1 { base } else { format!("{base} #{n}") }
    };
    for id in ids {
        let d = devices.get_mut(&id).unwrap();
        d.key = key(d.product.as_deref().unwrap_or(&d.name), d.usb_id);
        d.alias = if d.product.is_some() { key(&d.name, d.usb_id) } else { d.key.clone() };
        d.set_defaults();
    }
}

/// The USB product name of a HID device, from its descriptor.
#[cfg(windows)]
pub(crate) mod windows_hid {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, SP_DEVICE_INTERFACE_DATA,
        SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList,
        SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HIDD_ATTRIBUTES, HidD_GetAttributes, HidD_GetHidGuid, HidD_GetProductString,
    };
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    /// The device paths (NUL-terminated UTF-16) of the present HID interfaces with these
    /// vendor and product ids (`viper::ded_device` writes to the ViperAce ICP's).
    pub fn paths(vendor: u16, product: u16) -> Vec<Vec<u16>> {
        // SAFETY: as `product`: SetupAPI and HID calls on structures sized and initialised as
        // the API asks; the list and each handle are released before returning.
        unsafe {
            let mut guid = std::mem::zeroed();
            HidD_GetHidGuid(&mut guid);
            let set = SetupDiGetClassDevsW(
                &guid,
                std::ptr::null(),
                std::ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if set == -1 {
                return Vec::new();
            }
            let mut out = Vec::new();
            let mut i = 0;
            loop {
                let mut iface: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
                iface.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
                if SetupDiEnumDeviceInterfaces(set, std::ptr::null(), &guid, i, &mut iface) == 0 {
                    break;
                }
                i += 1;
                let mut size = 0;
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    std::ptr::null_mut(),
                    0,
                    &mut size,
                    std::ptr::null_mut(),
                );
                let mut buf = vec![0u32; (size as usize).div_ceil(4).max(2)];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
                if SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    detail,
                    size,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ) == 0
                {
                    continue;
                }
                let path = std::ptr::addr_of!((*detail).DevicePath) as *const u16;
                let handle = CreateFileW(
                    path,
                    0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                );
                if handle == INVALID_HANDLE_VALUE {
                    continue;
                }
                let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
                attrs.Size = size_of::<HIDD_ATTRIBUTES>() as u32;
                if HidD_GetAttributes(handle, &mut attrs)
                    && attrs.VendorID == vendor
                    && attrs.ProductID == product
                {
                    let mut len = 0;
                    while *path.add(len) != 0 {
                        len += 1;
                    }
                    out.push(std::slice::from_raw_parts(path, len + 1).to_vec());
                }
                CloseHandle(handle);
            }
            SetupDiDestroyDeviceInfoList(set);
            out
        }
    }

    /// The product string of the first present HID interface with these vendor and product ids.
    pub fn product(vendor: u16, product: u16) -> Option<String> {
        // SAFETY: plain SetupAPI / HID calls on structures sized and initialised as the API
        // asks; the device info list and each opened handle are released before returning.
        unsafe {
            let mut guid = std::mem::zeroed();
            HidD_GetHidGuid(&mut guid);
            let set = SetupDiGetClassDevsW(
                &guid,
                std::ptr::null(),
                std::ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if set == -1 {
                return None;
            }
            let mut found = None;
            let mut i = 0;
            while found.is_none() {
                let mut iface: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
                iface.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
                if SetupDiEnumDeviceInterfaces(set, std::ptr::null(), &guid, i, &mut iface) == 0 {
                    break;
                }
                i += 1;
                let mut size = 0;
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    std::ptr::null_mut(),
                    0,
                    &mut size,
                    std::ptr::null_mut(),
                );
                // u32s: aligned for the detail struct.
                let mut buf = vec![0u32; (size as usize).div_ceil(4).max(2)];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
                if SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    detail,
                    size,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ) == 0
                {
                    continue;
                }
                // No access rights: enough to query the attributes and strings.
                let path = std::ptr::addr_of!((*detail).DevicePath) as *const u16;
                let handle = CreateFileW(
                    path,
                    0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                );
                if handle == INVALID_HANDLE_VALUE {
                    continue;
                }
                let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
                attrs.Size = size_of::<HIDD_ATTRIBUTES>() as u32;
                if HidD_GetAttributes(handle, &mut attrs)
                    && attrs.VendorID == vendor
                    && attrs.ProductID == product
                {
                    // The USB limit: 126 UTF-16 units and the NUL.
                    let mut name = [0u16; 127];
                    if HidD_GetProductString(
                        handle,
                        name.as_mut_ptr().cast(),
                        size_of_val(&name) as u32,
                    ) {
                        let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                        let text = String::from_utf16_lossy(&name[..len]).trim().to_string();
                        found = Some(text).filter(|t| !t.is_empty());
                    }
                }
                CloseHandle(handle);
            }
            SetupDiDestroyDeviceInfoList(set);
            found
        }
    }
}

/// Drops gilrs' fallback Xbox layout from a device without an SDL mapping (every HOTAS): it
/// turns four axis slots into triggers, which arrive as button events, so a throttle there
/// couldn't be bound as an axis.
fn raw_mapping(g: &mut gilrs::Gilrs, id: gilrs::GamepadId) {
    if g.gamepad(id).mapping_source() != gilrs::MappingSource::Driver {
        return;
    }
    if let Err(e) = g.set_mapping(usize::from(id), &gilrs::Mapping::new(), None) {
        warn!("joystick {}: can't clear the default mapping: {e}", g.gamepad(id).name());
    }
}

/// A stick or throttle axis moving this far (raw, -1..1) is flying with the HOTAS.
const FLOWN_MOVE: f32 = 0.04;

/// Raw joystick state, read through our own gilrs instance (Bevy's gamepad layer drops the
/// buttons and axes a standard gamepad doesn't have).
#[derive(Resource)]
pub struct Hotas {
    gilrs: Option<SyncCell<gilrs::Gilrs>>,
    /// The buttons-only joysticks gilrs leaves out (None in tests).
    #[cfg(target_os = "linux")]
    evdev: Option<crate::hotas_evdev::ButtonDevices>,
    devices: HashMap<DeviceId, Device>,
    /// Last throttle value written, so the throttle keys work until the lever moves.
    throttle_applied: Option<f32>,
    /// Last nozzle axis value seen (the first only noted), so the nozzles follow the axis once
    /// it moves and not before.
    nozzle_seen: Option<f32>,
    /// The TGP zoom axis's zoom step (the first only noted, like the nozzles').
    zoom_seen: Option<u8>,
    /// The antenna elevation axis's last value, so the EL buttons and the antenna keys work
    /// until it moves.
    antenna_seen: Option<f32>,
    /// The stick's and the throttle's axes where they last moved (device, code, raw value), and
    /// how often they moved (`flown`).
    flight_seen: Vec<(String, u32, f32)>,
    flown: u32,
    /// The DX shift is held.
    pub shift: bool,
}

impl Hotas {
    /// No joystick library and no devices (tests).
    #[cfg(test)]
    pub fn empty() -> Self {
        Self {
            gilrs: None,
            #[cfg(target_os = "linux")]
            evdev: None,
            devices: HashMap::new(),
            throttle_applied: None,
            nozzle_seen: None,
            zoom_seen: None,
            antenna_seen: None,
            flight_seen: Vec::new(),
            flown: 0,
            shift: false,
        }
    }

    fn new() -> Self {
        let mut gilrs = match gilrs::GilrsBuilder::new().with_default_filters(false).build() {
            Ok(g) => Some(g),
            Err(e) => {
                warn!("joystick input unavailable: {e}");
                None
            }
        };
        let mut devices = HashMap::new();
        if let Some(g) = &mut gilrs {
            let ids: Vec<_> = g.gamepads().map(|(id, _)| id).collect();
            for id in ids {
                devices.insert(DeviceId::Gilrs(id), Device::new(g.gamepad(id)));
                raw_mapping(g, id);
            }
        }
        let mut hotas = Self {
            gilrs: gilrs.map(SyncCell::new),
            #[cfg(target_os = "linux")]
            evdev: Some(crate::hotas_evdev::ButtonDevices::new()),
            devices,
            throttle_applied: None,
            nozzle_seen: None,
            zoom_seen: None,
            antenna_seen: None,
            flight_seen: Vec::new(),
            flown: 0,
            shift: false,
        };
        #[cfg(target_os = "linux")]
        hotas.poll_evdev();
        assign_keys(&mut hotas.devices);
        for d in hotas.devices.values() {
            info!("joystick: {}", d.key);
        }
        hotas
    }

    /// Reads the buttons-only joysticks (connects and disconnects them too).
    #[cfg(target_os = "linux")]
    fn poll_evdev(&mut self) {
        use crate::hotas_evdev::Change;
        let Some(evdev) = &mut self.evdev else { return };
        let mut changes = Vec::new();
        evdev.poll(&mut changes);
        for change in changes {
            match change {
                Change::Connected { id, name, usb_id, path } => {
                    self.devices.insert(DeviceId::Evdev(id), Device::evdev(name, usb_id));
                    assign_keys(&mut self.devices);
                    let key = &self.devices[&DeviceId::Evdev(id)].key;
                    info!("joystick connected: {key} (buttons only, {})", path.display());
                }
                Change::Disconnected(id) => {
                    self.devices.remove(&DeviceId::Evdev(id));
                    assign_keys(&mut self.devices);
                }
                Change::Button(id, code, down) => {
                    if let Some(d) = self.devices.get_mut(&DeviceId::Evdev(id)) {
                        d.button_changed(code, if down { 1.0 } else { 0.0 }, false);
                    }
                }
                Change::Axis(id, code, v) => {
                    if let Some(d) = self.devices.get_mut(&DeviceId::Evdev(id)) {
                        d.axes.insert(code, v);
                    }
                }
            }
        }
    }

    /// A connected force feedback base (`ffb::BASES`).
    pub fn ffb_base(&self) -> Option<&Device> {
        let base = |d: &&Device| {
            d.usb_id.is_some_and(|id| crate::ffb::BASES.iter().any(|b| (b.0, b.1) == id))
        };
        self.devices.values().find(base)
    }

    /// Counts the stick's or the throttle's moves (past `FLOWN_MOVE`): the VR controllers put
    /// down are put away when it changes (`cockpit3d::park_idle_hands`).
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub fn flown(&self) -> u32 {
        self.flown
    }

    /// Notes a stick or throttle axis's raw value (the first only noted).
    fn note_flown(&mut self, device: &str, code: u32, raw: f32) {
        let seen = self.flight_seen.iter_mut().find(|(d, c, _)| d == device && *c == code);
        match seen {
            Some((_, _, v)) if (*v - raw).abs() > FLOWN_MOVE => {
                *v = raw;
                self.flown = self.flown.wrapping_add(1);
            }
            Some(_) => {}
            None => self.flight_seen.push((device.to_owned(), code, raw)),
        }
    }

    /// Connected devices, sorted by key.
    pub fn devices(&self) -> Vec<&Device> {
        let mut v: Vec<_> = self.devices.values().collect();
        v.sort_by(|a, b| a.key.cmp(&b.key));
        v
    }

    /// The device a mapping names (see `mapped`).
    fn mapped<'a>(&'a self, device: &'a str) -> impl Iterator<Item = &'a Device> {
        mapped(self.devices.values(), device)
    }

    /// Current raw value of a device axis (None until it has moved).
    pub fn axis(&self, device: &str, code: u32) -> Option<f32> {
        self.mapped(device).find_map(|d| d.axes.get(&code).copied())
    }

    /// Whether a device axis is an analog trigger (at rest at -1).
    pub fn trigger(&self, device: &str, code: u32) -> bool {
        self.mapped(device).any(|d| d.button_axes.contains(&code))
    }

    /// Raw value of a mapping's axis, as `AxisMapping::output` takes it (None until it has
    /// moved). A trigger moves the throttle one way only: released it leaves it alone.
    pub fn raw(&self, m: &AxisMapping) -> Option<f32> {
        let v = self.axis(&m.device, m.code)?;
        let from_rest = m.control == AxisControl::ThrottleRate && self.trigger(&m.device, m.code);
        Some(if from_rest { (v + 1.0) / 2.0 } else { v })
    }

    pub fn active(&self, device: &str, source: Source, prev: bool) -> bool {
        self.mapped(device).any(|d| d.active(source, prev))
    }

    /// A button mapping's input is held, and does this function rather than its other one (with
    /// or without the DX shift).
    pub fn held(&self, m: &ButtonMapping) -> bool {
        self.mapped(&m.device)
            .any(|d| d.active(m.source, false) && d.on_shift.contains(&m.source) == m.shifted)
    }

    /// As `held`, since the last poll.
    pub fn pressed(&self, m: &ButtonMapping) -> bool {
        self.held(m) && !self.active(&m.device, m.source, true)
    }

    /// The device inputs (by device key) bound to the DX shift.
    pub fn shift_inputs(&self, config: &InputConfig) -> Vec<(String, Source)> {
        self.buttons(config)
            .filter(|m| m.target == DX_SHIFT)
            .flat_map(|m| self.mapped(&m.device).map(|d| (d.key.clone(), m.source)))
            .collect()
    }

    /// Reads the DX shift (`other`: held on the keyboard or the mouse) and what each button does
    /// with it.
    fn read_shift(&mut self, config: &InputConfig, other: bool) {
        let shift = other
            || self
                .buttons(config)
                .any(|m| m.target == DX_SHIFT && self.active(&m.device, m.source, false));
        let second: Vec<(String, Source)> = config
            .buttons
            .iter()
            .filter(|m| m.shifted)
            .flat_map(|m| self.mapped(&m.device).map(|d| (d.key.clone(), m.source)))
            .collect();
        for d in self.devices.values_mut() {
            let of: Vec<Source> =
                second.iter().filter(|(key, _)| *key == d.key).map(|&(_, s)| s).collect();
            d.set_layers(&of, shift);
        }
        self.shift = shift;
    }

    /// Whether an axis (a hat's, a trigger's) works as a button's second function now, not as
    /// the axis.
    fn shifted_axis(&self, device: &str, code: u32) -> bool {
        self.mapped(device).any(|d| d.on_shift.iter().any(|s| s.code() == code))
    }

    /// The standard gamepad layout's inputs that the mapping binds (see `bound_standard`).
    pub fn bound_standard<'a>(&'a self, config: &'a InputConfig) -> Vec<BoundStandard<'a>> {
        bound_standard(self.devices.values(), config)
    }

    /// The axis mappings in effect: the player's, then the connected devices' built-in
    /// layouts' where the player's leave them free.
    pub fn axes<'a>(&'a self, config: &'a InputConfig) -> impl Iterator<Item = &'a AxisMapping> {
        effective_axes(self.devices.values(), config)
    }

    /// The button mappings in effect (as `axes`).
    pub fn buttons<'a>(
        &'a self,
        config: &'a InputConfig,
    ) -> impl Iterator<Item = &'a ButtonMapping> {
        effective_buttons(self.devices.values(), config)
    }

    /// The built-in layout's binding the dialog shows for an axis control the player's
    /// mapping doesn't bind.
    pub fn default_axis<'a>(
        &'a self,
        config: &'a InputConfig,
        control: AxisControl,
    ) -> Option<&'a AxisMapping> {
        self.axes(config).find(|m| m.control == control).filter(|m| !config.axes.contains(m))
    }

    /// The built-in layout's binding the dialog shows for a target (as `default_axis`).
    pub fn default_button<'a>(
        &'a self,
        config: &'a InputConfig,
        target: ButtonTarget,
    ) -> Option<&'a ButtonMapping> {
        self.buttons(config).find(|m| m.target == target).filter(|m| !config.buttons.contains(m))
    }

    fn poll(&mut self) {
        for d in self.devices.values_mut() {
            d.next_frame();
        }
        #[cfg(target_os = "linux")]
        self.poll_evdev();
        let Some(g) = &mut self.gilrs else { return };
        let g = g.get();
        while let Some(ev) = g.next_event() {
            use gilrs::EventType as E;
            let id = DeviceId::Gilrs(ev.id);
            if matches!(ev.event, E::Connected) {
                self.devices.entry(id).or_insert_with(|| Device::new(g.gamepad(ev.id)));
                raw_mapping(g, ev.id);
                assign_keys(&mut self.devices);
                info!("joystick connected: {}", self.devices[&id].key);
                continue;
            }
            if matches!(ev.event, E::Disconnected) {
                self.devices.remove(&id);
                assign_keys(&mut self.devices);
                continue;
            }
            let Some(d) = self.devices.get_mut(&id) else { continue };
            match ev.event {
                E::ButtonChanged(_, value, code) => {
                    // Only physical axes have deadzone metadata. Ordinary buttons must not
                    // become bindable axes merely because gilrs also gives them 0/1 values.
                    // The browser's Gamepad API backend gives every code axis info, so there
                    // a button event is never analog: under the raw mapping its analog
                    // triggers come as axis events.
                    let analog =
                        !cfg!(target_arch = "wasm32") && g.gamepad(ev.id).deadzone(code).is_some();
                    d.button_changed(code.into_u32(), value, analog);
                }
                E::AxisChanged(_, v, code) => {
                    d.axes.insert(code.into_u32(), v);
                }
                _ => {}
            }
        }
    }
}

/// A standard gamepad layout input the mapping binds, with its device's USB ids and name.
pub type BoundStandard<'a> = (Option<(u16, u16)>, &'a str, GamepadInput);

/// The device a mapping names, by key (or alias) or (older mappings) by a name no other device
/// has.
fn mapped<'a>(
    devices: impl Iterator<Item = &'a Device> + Clone,
    device: &'a str,
) -> impl Iterator<Item = &'a Device> {
    let by_key = devices.clone().find(|d| d.key == device || d.alias == device);
    let by_name = || {
        let mut named = devices.filter(|d| d.name == device);
        named.next().filter(|_| named.next().is_none())
    };
    by_key.or_else(by_name).into_iter()
}

/// The player's axis mappings, then the devices' built-in layouts' they leave free.
fn effective_axes<'a>(
    devices: impl Iterator<Item = &'a Device>,
    config: &'a InputConfig,
) -> impl Iterator<Item = &'a AxisMapping> {
    let defaults = devices.flat_map(|d| &d.default_axes).filter(|m| config.takes_default_axis(m));
    config.axes.iter().chain(defaults)
}

/// The player's button mappings, then the devices' built-in layouts' they leave free.
fn effective_buttons<'a>(
    devices: impl Iterator<Item = &'a Device>,
    config: &'a InputConfig,
) -> impl Iterator<Item = &'a ButtonMapping> {
    let defaults =
        devices.flat_map(|d| &d.default_buttons).filter(|m| config.takes_default_button(m));
    config.buttons.iter().chain(defaults)
}

/// The standard gamepad layout's inputs that the mapping binds, with their device's USB ids and
/// name: those only do what they are bound to (a Windows joystick's buttons 0 to 3 are the
/// layout's X, A, B and Y, its axes 3 and 4 the triggers). A device with a built-in layout in
/// use is a joystick, not a gamepad: none of its inputs follow the gamepad layout. One bound with
/// the DX shift only leaves the layout while it does that.
fn bound_standard<'a>(
    devices: impl Iterator<Item = &'a Device> + Clone,
    config: &'a InputConfig,
) -> Vec<BoundStandard<'a>> {
    let buttons = effective_buttons(devices.clone(), config)
        .map(|m| (&m.device, m.code(), m.shifted.then_some(m.source)));
    let axes = effective_axes(devices.clone(), config).map(|m| (&m.device, m.code, None));
    let mut out = Vec::new();
    for (device, code, shifted) in buttons.chain(axes) {
        for d in mapped(devices.clone(), device) {
            if shifted.is_some_and(|s| !d.on_shift.contains(&s)) {
                continue;
            }
            for &(c, input) in &d.standard {
                if c == code {
                    out.push((d.usb_id, d.name.as_str(), input));
                }
            }
        }
    }
    for d in devices {
        if config.device_defaults && !(d.default_axes.is_empty() && d.default_buttons.is_empty()) {
            out.extend(d.standard.iter().map(|&(_, input)| (d.usb_id, d.name.as_str(), input)));
        }
    }
    out
}

/// Reads the joysticks and the DX shift (before the gamepad layout, which leaves the buttons with
/// a second function to it).
pub fn poll_hotas(
    mut hotas: ResMut<Hotas>,
    config: Res<InputConfig>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
) {
    hotas.poll();
    let mods = crate::input::held_mods(&keys);
    let key = config.keys_for(DX_SHIFT).any(|m| {
        keys.pressed(m.key)
            && (m.mods == Mods::None && mods != Mods::RightCtrl || config.mods_held(m, mods))
    });
    let mouse = mouse.is_some_and(|b| config.mouse_for(DX_SHIFT).any(|m| b.pressed(m.button())));
    hotas.read_shift(&config, key || mouse);
}

/// Applies the mapping to the joysticks (after the keyboard and gamepad, overriding them).
pub fn read_hotas(
    mut hotas: ResMut<Hotas>,
    config: Res<InputConfig>,
    mut controls: ResMut<FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    mut zoom: MessageWriter<TgpZoomAxis>,
    (block, console): (Res<crate::input::InputBlock>, Res<crate::input::ConsoleStick>),
) {
    if block.0 {
        for m in hotas.buttons(&config) {
            // The radio talks over the Ops screen and the menus too.
            if m.target == ButtonTarget::Action(Action::Ptt) {
                controls.talk |= hotas.held(m);
            }
            if m.target == ButtonTarget::Action(Action::Menu) && hotas.pressed(m) {
                actions.write(ActionEvent(Action::Menu));
            }
        }
        if !console.0 {
            return;
        }
    }
    // At a console only the stick, the rudder, the camera's zoom and slew and the triggers pass
    // (the slew to a drone's TGP).
    let console = block.0;
    let axes: Vec<AxisMapping> = hotas.axes(&config).cloned().collect();
    for m in &axes {
        if console
            && !matches!(
                m.control,
                AxisControl::Roll
                    | AxisControl::Pitch
                    | AxisControl::Yaw
                    | AxisControl::Throttle
                    | AxisControl::ThrottleRate
                    | AxisControl::TgpZoom
                    | AxisControl::SlewX
                    | AxisControl::SlewY
            )
        {
            continue;
        }
        if hotas.shifted_axis(&m.device, m.code) {
            continue;
        }
        let Some(raw) = hotas.raw(m) else { continue };
        if matches!(
            m.control,
            AxisControl::Roll
                | AxisControl::Pitch
                | AxisControl::Throttle
                | AxisControl::ThrottleRate
        ) {
            hotas.note_flown(&m.device, m.code, raw);
        }
        let v = m.output(raw);
        match m.control {
            AxisControl::Roll => controls.roll = crate::input::stronger(controls.roll, v),
            AxisControl::Pitch => controls.pitch = crate::input::stronger(controls.pitch, v),
            AxisControl::Yaw => controls.yaw = crate::input::stronger(controls.yaw, v),
            AxisControl::ThrottleRate if console => {
                controls.console_throttle = crate::input::stronger(controls.console_throttle, v)
            }
            AxisControl::ThrottleRate => controls.move_throttle(v),
            AxisControl::SlewX if console => {
                controls.console_slew.x = crate::input::stronger(controls.console_slew.x, v)
            }
            AxisControl::SlewY if console => {
                controls.console_slew.y = crate::input::stronger(controls.console_slew.y, v)
            }
            AxisControl::LeftBrake => controls.toe_brakes[0] = controls.toe_brakes[0].max(v),
            AxisControl::RightBrake => controls.toe_brakes[1] = controls.toe_brakes[1].max(v),
            AxisControl::SlewX => controls.slew.x = crate::input::stronger(controls.slew.x, v),
            AxisControl::SlewY => controls.slew.y = crate::input::stronger(controls.slew.y, v),
            AxisControl::LookX => controls.look.x = crate::input::stronger(controls.look.x, v),
            AxisControl::LookY => controls.look.y = crate::input::stronger(controls.look.y, v),
            AxisControl::ViewZoom => {
                controls.view_zoom = crate::input::stronger(controls.view_zoom, v)
            }
            AxisControl::Throttle
                if hotas.throttle_applied.is_none_or(|t| (t - v).abs() > 0.01) =>
            {
                hotas.throttle_applied = Some(v);
                controls.throttle = Some(v);
            }
            // The nozzles stay where they are (aft at the start) until the axis moves.
            AxisControl::Nozzle => match hotas.nozzle_seen {
                None => hotas.nozzle_seen = Some(v),
                Some(t) if (t - v).abs() > 0.01 => {
                    hotas.nozzle_seen = Some(v);
                    controls.nozzle = Some(v);
                }
                _ => {}
            },
            AxisControl::TgpZoom => {
                let step = zoom_step(v, hotas.zoom_seen);
                if hotas.zoom_seen.is_some_and(|s| s != step) {
                    zoom.write(TgpZoomAxis(step));
                }
                hotas.zoom_seen = Some(step);
            }
            AxisControl::AntennaElevation
                if hotas.antenna_seen.is_none_or(|a| (a - v).abs() > 0.01) =>
            {
                hotas.antenna_seen = Some(v);
                controls.antenna = Some(v);
            }
            _ => {}
        }
    }
    for m in hotas.buttons(&config) {
        let (now, pressed) = (hotas.held(m), hotas.pressed(m));
        hold_button(m.target, now, pressed, console, &mut controls, &mut actions);
    }
}

/// A device or mouse button bound to `target`: held (`now`), pressed this frame (`pressed`); at
/// a console (`console`) only the stick, the triggers, the radio, the view zoom, the cursor
/// slew and the pointer's buttons pass.
pub fn hold_button(
    target: ButtonTarget,
    now: bool,
    pressed: bool,
    console: bool,
    controls: &mut FlightControls,
    actions: &mut MessageWriter<ActionEvent>,
) {
    let a = match target {
        ButtonTarget::Gun => {
            controls.gun |= now;
            return;
        }
        ButtonTarget::Osb(panel, n) => {
            if pressed && !console {
                controls.osb.push((panel, n));
            }
            return;
        }
        ButtonTarget::Viper(k) => {
            if pressed && !console {
                controls.icp.push(k);
            }
            return;
        }
        // (`poll_hotas` reads it.)
        DX_SHIFT => return,
        ButtonTarget::Action(a) => a,
    };
    if let Some((r, p, y)) = a.stick_direction() {
        if now {
            let d = crate::input::KEY_DEFLECTION;
            controls.roll = crate::input::stronger(controls.roll, r * d);
            controls.pitch = crate::input::stronger(controls.pitch, p * d);
            controls.yaw = crate::input::stronger(controls.yaw, y * d);
        }
        return;
    }
    controls.fire |= now && a == Action::FireWeapon;
    controls.talk |= now && a == Action::Ptt;
    controls.voice_command |= now && a == Action::VoiceCommand;
    if now && a == Action::ViewZoomIn {
        controls.view_zoom = 1.0;
    } else if now && a == Action::ViewZoomOut {
        controls.view_zoom = -1.0;
    }
    if let Some(d) = a.antenna_direction() {
        if now && !console {
            controls.antenna_rate = (controls.antenna_rate + d).clamp(-1.0, 1.0);
        }
        return;
    }
    // The cursor slew, held (at a console a drone's TGP).
    if let Some(d) = a.slew_direction() {
        let slew = if console { &mut controls.console_slew } else { &mut controls.slew };
        if now {
            *slew = (*slew + d).clamp(Vec2::splat(-1.0), Vec2::ONE);
        }
        return;
    }
    // The pointer's buttons, held.
    match a {
        Action::MouseLook => controls.mouse_look |= now,
        Action::ClickControl => controls.click |= now,
        _ => {}
    }
    if console || matches!(a, Action::MouseLook | Action::ClickControl) {
        return;
    }
    if let Some(d) = a.trim_direction() {
        if now {
            controls.trim += d;
        }
        return;
    }
    if let Some(d) = a.look_direction() {
        if now {
            controls.look = (controls.look + d).clamp(Vec2::splat(-1.0), Vec2::ONE);
        }
        return;
    }
    controls.mark |= now && a == Action::LockCursor;
    if pressed {
        actions.write(ActionEvent(a));
    }
}

/// An action's name in the player's language: message `action-throttle-up` ("Throttle up").
pub fn action_name(a: Action) -> String {
    if a == Action::Ptt {
        return "PTT".to_string();
    }
    let mut id = String::from("action-");
    for (i, c) in format!("{a:?}").chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            id.push('-');
        }
        id.push(c.to_ascii_lowercase());
    }
    stealth_i18n::tr(&id).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An MFD panel's bezel buttons are saved and read back, one input each.
    #[test]
    fn panel_buttons_round_trip() {
        let mut c = InputConfig::default();
        let source = Source::Button(0x10126);
        c.bind_button(ButtonTarget::Osb(1, 7), "Panel".into(), source);
        c.bind_button(ButtonTarget::Osb(2, 7), "Panel".into(), source);
        assert_eq!(c.button(ButtonTarget::Osb(1, 7)), None, "the input moved to MFD3's button");
        let back: InputConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.button(ButtonTarget::Osb(2, 7)).map(|m| m.source), Some(source));
        assert_eq!(target_name(ButtonTarget::Osb(2, 7)), "MFD3 OSB 7");
    }

    #[test]
    fn browser_gamepad_names() {
        let chrome = "Xbox Wireless Controller (STANDARD GAMEPAD Vendor: 045e Product: 0b13)";
        assert_eq!(web_name(chrome), "Xbox Wireless Controller");
        let chrome = "Thrustmaster T.16000M (Vendor: 044f Product: b10a)";
        assert_eq!(web_name(chrome), "Thrustmaster T.16000M");
        assert_eq!(web_name("044f-b10a-Thrustmaster T.16000M"), "Thrustmaster T.16000M");
        assert_eq!(web_name("Saitek X52 (rev 2)"), "Saitek X52 (rev 2)");
        assert_eq!(web_name("Pedals"), "Pedals");
    }

    #[test]
    fn trigger_releases_and_repeats() {
        let mut d = Device::default();
        let code = 0x30002;
        for _ in 0..2 {
            d.next_frame();
            d.button_changed(code, 0.3, true);
            assert!(!d.active(Source::Button(code), false));
            d.button_changed(code, 0.75, true);
            assert_eq!(d.just_pressed().collect::<Vec<_>>(), [code]);
            d.next_frame();
            d.button_changed(code, 0.7, true);
            assert!(d.active(Source::Button(code), false), "hysteresis holds the press");
            assert_eq!(d.just_pressed().count(), 0);
            d.button_changed(code, 0.65, true);
            assert!(!d.active(Source::Button(code), false), "partial release clears it");
            d.button_changed(code, 0.0, true);
            assert!(!d.active(Source::Button(code), false));
        }
    }

    /// A switch's pulse, pressed and released between two polls, counts as one press.
    #[test]
    fn a_pulse_between_polls_is_a_press() {
        let mut d = Device::default();
        d.next_frame();
        d.button_changed(7, 1.0, false);
        d.button_changed(7, 0.0, false);
        assert_eq!(d.just_pressed().collect::<Vec<_>>(), [7]);
        assert!(d.active(Source::Button(7), false));
        assert!(!d.active(Source::Button(7), true));
        d.next_frame();
        assert_eq!(d.just_pressed().count(), 0);
        assert!(!d.active(Source::Button(7), false));
    }

    #[test]
    fn trigger_axis_has_the_full_lever_range() {
        let mut d = Device::default();
        let m = AxisMapping {
            control: AxisControl::Throttle,
            device: String::new(),
            code: 0x30005,
            invert: false,
            deadzone: 0.0,
            expo: 0.0,
            saturation: 1.0,
        };
        for pull in [0.0, 0.25, 0.5, 1.0, 0.0] {
            d.button_changed(m.code, pull, true);
            assert_eq!(m.output(d.axes[&m.code]), pull);
        }
        assert!(d.button_axes.contains(&m.code));
        // Face buttons and bumpers also send ButtonChanged, but must remain buttons only.
        d.button_changed(0x10130, 1.0, false);
        assert!(d.active(Source::Button(0x10130), false));
        d.next_frame();
        d.button_changed(0x10130, 0.0, false);
        assert!(!d.active(Source::Button(0x10130), false));
        assert!(!d.axes.contains_key(&0x10130));
        assert!(!d.button_axes.contains(&0x10130));
    }

    /// A sprung axis on the relative throttle opens it pushed forward, closes it pulled back and
    /// leaves it alone let go, at a console the console's; a trigger only opens it.
    #[test]
    fn relative_throttle_axis() {
        use crate::input::{ConsoleStick, InputBlock};
        let mut hotas = Hotas::empty();
        let mut pad = Device { name: "Pad".into(), key: "Pad".into(), ..default() };
        pad.axes.insert(4, 0.0);
        pad.button_changed(5, 0.0, true);
        hotas.devices.insert(DeviceId::Evdev(0), pad);
        let mut config = InputConfig::default();
        config.bind_axis(AxisControl::ThrottleRate, "Pad".into(), 4);
        let mut app = App::new();
        app.insert_resource(hotas)
            .insert_resource(config)
            .init_resource::<FlightControls>()
            .init_resource::<InputBlock>()
            .init_resource::<ConsoleStick>()
            .add_message::<ActionEvent>()
            .add_message::<TgpZoomAxis>()
            .add_systems(Update, read_hotas);
        let read = |app: &mut App, change: &dyn Fn(&mut Device)| {
            let mut hotas = app.world_mut().resource_mut::<Hotas>();
            change(hotas.devices.get_mut(&DeviceId::Evdev(0)).unwrap());
            app.insert_resource(FlightControls::default());
            app.update();
            app.world().resource::<FlightControls>().clone()
        };
        let stick = |v: f32| move |d: &mut Device| _ = d.axes.insert(4, v);
        let c = read(&mut app, &stick(-1.0));
        assert_eq!((c.throttle_rate, c.collective_rate, c.throttle), (1.0, 1.0, None));
        let half = read(&mut app, &stick(0.5)).throttle_rate;
        assert!((-0.6..-0.3).contains(&half), "{half}");
        assert_eq!(read(&mut app, &stick(0.05)).throttle_rate, 0.0);
        app.insert_resource(InputBlock(true));
        assert_eq!(read(&mut app, &stick(-1.0)).throttle_rate, 0.0, "a menu");
        app.insert_resource(ConsoleStick(true));
        let c = read(&mut app, &stick(-1.0));
        assert_eq!((c.throttle_rate, c.console_throttle), (0.0, 1.0));
        app.insert_resource(InputBlock(false)).insert_resource(ConsoleStick(false));
        let mut config = app.world_mut().resource_mut::<InputConfig>();
        config.bind_axis(AxisControl::ThrottleRate, "Pad".into(), 5);
        config.axes[0].invert = false;
        assert_eq!(read(&mut app, &|_| ()).throttle_rate, 0.0, "a trigger released");
        assert_eq!(read(&mut app, &|d| d.button_changed(5, 1.0, true)).throttle_rate, 1.0);
    }

    #[test]
    fn trigger_bindings_override_the_standard_layout() {
        let pad = Device {
            name: "Xbox".into(),
            key: "Xbox".into(),
            standard: vec![
                (2, GamepadInput::Button(GamepadButton::LeftTrigger2)),
                (5, GamepadInput::Button(GamepadButton::RightTrigger2)),
            ],
            ..default()
        };
        let mut c = InputConfig::default();
        c.bind_axis(AxisControl::Throttle, pad.key.clone(), 2);
        c.bind_button(ButtonTarget::Gun, pad.key.clone(), Source::Button(5));
        let bound: Vec<_> =
            bound_standard([&pad].into_iter(), &c).into_iter().map(|b| b.2).collect();
        assert!(bound.contains(&GamepadInput::Button(GamepadButton::LeftTrigger2)));
        assert!(bound.contains(&GamepadInput::Button(GamepadButton::RightTrigger2)));
    }

    /// A known device's built-in layout applies where the mapping leaves it free: a control
    /// bound elsewhere, an input bound to something else, a cleared binding or the layouts off
    /// drop it; a second device of the model gets none.
    #[test]
    fn built_in_layouts_fill_the_free_controls() {
        use crate::hotas_profiles::{Platform, find};
        let profile = find((0x044f, 0xb10a)).expect("the T.16000M has a layout");
        let mut stick = Device {
            name: "T.16000M".into(),
            key: "T.16000M [044f:b10a]".into(),
            usb_id: Some((0x044f, 0xb10a)),
            profile: Some(profile),
            standard: vec![(0x10120, GamepadInput::Button(GamepadButton::South))],
            ..default()
        };
        (stick.default_axes, stick.default_buttons) = profile.mappings(&stick.key, Platform::Linux);
        let mut second = Device { key: "T.16000M [044f:b10a] #2".into(), ..stick.clone() };
        second.set_defaults();
        assert!(second.default_axes.is_empty() && second.default_buttons.is_empty());

        let devices = [&stick, &second];
        let mut c = InputConfig::default();
        let roll = |c: &InputConfig| {
            effective_axes(devices.into_iter(), c).find(|m| m.control == AxisControl::Roll).cloned()
        };
        let fire = |c: &InputConfig| {
            effective_buttons(devices.into_iter(), c)
                .find(|m| m.target == ButtonTarget::Action(Action::FireWeapon))
                .map(|m| m.source)
        };
        assert_eq!(roll(&c).map(|m| m.code), Some(0x30000));
        assert_eq!(fire(&c), Some(Source::Button(0x10120)));
        // A gamepad layout input under a built-in layout does nothing else.
        assert!(
            bound_standard(devices.into_iter(), &c)
                .iter()
                .any(|b| b.2 == GamepadInput::Button(GamepadButton::South))
        );

        // Roll on the pedals: the stick's X no longer rolls.
        c.bind_axis(AxisControl::Roll, "Pedals".into(), 0x30005);
        assert_eq!(roll(&c).map(|m| m.device), Some("Pedals".into()));
        // The trigger bound to the gun: it no longer also fires the weapon.
        c.bind_button(ButtonTarget::Gun, stick.key.clone(), Source::Button(0x10120));
        assert_eq!(fire(&c), None);
        c.buttons.clear();
        assert!(fire(&c).is_some());
        c.cleared_defaults.push(Slot::Button(ButtonTarget::Action(Action::FireWeapon)));
        assert_eq!(fire(&c), None);
        c.cleared_defaults.clear();
        c.device_defaults = false;
        assert_eq!(fire(&c), None);
        assert_eq!(effective_axes(devices.into_iter(), &c).count(), 1);

        // Saved and read back; an older file turns the layouts on.
        let back: InputConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        let partial: InputConfig = serde_json::from_str("{}").unwrap();
        assert!(partial.device_defaults);
    }

    /// A joypad with button 6 the DX shift, button 1 the layout's A, and flares on 1 with the
    /// shift.
    fn shifted_pad() -> (Hotas, InputConfig) {
        let mut hotas = Hotas::empty();
        let pad = Device {
            name: "Pad".into(),
            key: "Pad".into(),
            standard: vec![(1, GamepadInput::Button(GamepadButton::South))],
            ..default()
        };
        hotas.devices.insert(DeviceId::Evdev(0), pad);
        let mut c = InputConfig::default();
        c.bind_button(DX_SHIFT, "Pad".into(), Source::Button(6));
        let flare = ButtonTarget::Action(Action::Flare);
        c.bind_button_on(flare, "Pad".into(), Source::Button(1), true);
        (hotas, c)
    }

    /// A frame with these buttons pressed (1.0) or let go; the targets held and pressed then.
    fn frame(
        hotas: &mut Hotas,
        c: &InputConfig,
        changes: &[(u32, f32)],
    ) -> (Vec<ButtonTarget>, Vec<ButtonTarget>) {
        let d = hotas.devices.get_mut(&DeviceId::Evdev(0)).unwrap();
        d.next_frame();
        for &(code, v) in changes {
            d.button_changed(code, v, false);
        }
        hotas.read_shift(c, false);
        let of = |f: &dyn Fn(&ButtonMapping) -> bool| {
            c.buttons.iter().filter(|m| m.target != DX_SHIFT && f(m)).map(|m| m.target).collect()
        };
        (of(&|m| hotas.held(m)), of(&|m| hotas.pressed(m)))
    }

    /// A button does its second function with the DX shift held, and goes on with the one it
    /// was pressed with whichever of the two is let go first; one without a second function
    /// does its own.
    #[test]
    fn dx_shift_gives_buttons_a_second_function() {
        let (mut hotas, mut c) = shifted_pad();
        let (gun, flare) = (ButtonTarget::Gun, ButtonTarget::Action(Action::Flare));
        let gear = ButtonTarget::Action(Action::Gear);
        c.bind_button(gun, "Pad".into(), Source::Button(1));
        c.bind_button(gear, "Pad".into(), Source::Button(2));
        assert_eq!(c.buttons.len(), 4, "both functions of button 1 stay");
        let h = &mut hotas;
        assert_eq!(frame(h, &c, &[(1, 1.0)]), (vec![gun], vec![gun]));
        assert_eq!(frame(h, &c, &[(6, 1.0)]), (vec![gun], vec![]), "still the gun");
        assert_eq!(frame(h, &c, &[(1, 0.0)]), (vec![], vec![]));
        assert_eq!(frame(h, &c, &[(1, 1.0)]), (vec![flare], vec![flare]));
        assert_eq!(frame(h, &c, &[(6, 0.0)]), (vec![flare], vec![]), "no gun");
        assert_eq!(frame(h, &c, &[(1, 0.0)]), (vec![], vec![]));
        assert_eq!(frame(h, &c, &[(6, 1.0), (1, 1.0)]).1, [flare], "both at once");
        assert_eq!(frame(h, &c, &[(2, 1.0)]).1, [gear]);
        // The shift on the keyboard.
        frame(h, &c, &[(1, 0.0), (2, 0.0), (6, 0.0)]);
        frame(h, &c, &[]);
        h.devices.get_mut(&DeviceId::Evdev(0)).unwrap().button_changed(1, 1.0, false);
        h.read_shift(&c, true);
        assert!(h.shift && h.held(c.button(flare).unwrap()) && !h.held(c.button(gun).unwrap()));
    }

    /// The gamepad layout keeps a button with a second function but for while the shift is held.
    #[test]
    fn dx_shift_over_the_gamepad_layout() {
        let (mut hotas, c) = shifted_pad();
        let south = |h: &Hotas| {
            h.bound_standard(&c).iter().any(|b| b.2 == GamepadInput::Button(GamepadButton::South))
        };
        frame(&mut hotas, &c, &[(1, 1.0)]);
        assert!(!south(&hotas));
        frame(&mut hotas, &c, &[(1, 0.0), (6, 1.0)]);
        assert!(south(&hotas));
        frame(&mut hotas, &c, &[(1, 1.0)]);
        frame(&mut hotas, &c, &[(6, 0.0)]);
        assert!(south(&hotas), "A does not fire as the shift is let go first");
        frame(&mut hotas, &c, &[(1, 0.0)]);
        assert!(!south(&hotas));
    }

    /// A trigger with a second function leaves its axis alone meanwhile, until it is back at
    /// rest.
    #[test]
    fn dx_shift_on_a_trigger() {
        let mut d = Device::default();
        let second = [Source::Button(5)];
        let mut pull = |v: f32, shift: bool| {
            d.next_frame();
            d.button_changed(5, v, true);
            d.set_layers(&second, shift);
            !d.on_shift.is_empty()
        };
        assert!(!pull(0.5, false) && !pull(0.0, false));
        assert!(pull(0.0, true) && pull(1.0, true) && pull(1.0, false) && pull(0.5, false));
        assert!(!pull(0.1, false));
    }

    /// The DX shift takes its button whole; bindings with it are saved, older ones have none;
    /// a built-in layout's function stays under one.
    #[test]
    fn dx_shift_bindings() {
        let (_, mut c) = shifted_pad();
        let back: InputConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        let old: ButtonMapping =
            serde_json::from_str(r#"{"target":"Gun","device":"x","source":{"Button":1}}"#).unwrap();
        assert!(!old.shifted);
        let builtin = ButtonMapping { target: ButtonTarget::Gun, device: "Pad".into(), ..old };
        assert!(c.takes_default_button(&builtin));
        c.bind_button_on(DX_SHIFT, "Pad".into(), Source::Button(1), true);
        assert_eq!(c.buttons.len(), 1);
        assert!(!c.buttons[0].shifted && !c.takes_default_button(&builtin));
    }

    /// The TGP zoom axis is a lever over the zoom steps, holding a step near its edges.
    #[test]
    fn tgp_zoom_axis_steps() {
        let max = crate::mfd::CAM_ZOOM_MAX;
        let m = AxisMapping {
            control: AxisControl::TgpZoom,
            device: String::new(),
            code: 0,
            invert: false,
            deadzone: 0.0,
            expo: 0.0,
            saturation: 1.0,
        };
        assert_eq!(zoom_step(m.output(-1.0), None), 0);
        assert_eq!(zoom_step(m.output(1.0), None), max);
        let edge = 2.5 / max as f32;
        assert_eq!(zoom_step(edge + 0.01, Some(2)), 2, "held near the edge");
        assert_eq!(zoom_step(edge + 0.01, None), 3);
        assert_eq!(zoom_step(edge + 0.1 / max as f32 + 0.01, Some(2)), 3);
    }

    /// A mapping saved before the cursor lock: NumpadEnter fired, the left thumbstick click
    /// dropped a decoy.
    #[test]
    fn old_mapping_migrates() {
        use crate::input::Mods;
        let mut c = InputConfig { version: 0, ..InputConfig::default() };
        c.keys.retain(|k| {
            !matches!(
                k.target,
                ButtonTarget::Action(
                    Action::LockCursor
                        | Action::SwapSoi
                        | Action::CameraZoomIn
                        | Action::CameraZoomOut
                )
            )
        });
        c.keys.push(KeyMapping {
            target: ButtonTarget::Action(Action::FireWeapon),
            mods: Mods::None,
            key: KeyCode::NumpadEnter,
        });
        c.vr_buttons = vr_buttons_v4();
        c.vr_buttons.retain(|m| !(m.hand == VrHand::Right && m.input == VrInput::ThumbUp));
        for m in &mut c.vr_buttons {
            if m.hand == VrHand::Left && m.input == VrInput::ThumbClick {
                m.target = ButtonTarget::Action(Action::Decoy);
            }
        }
        let json = serde_json::to_string(&c).unwrap().replace(",\"version\":0", "");
        let mut c: InputConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(c.version, 0);
        assert!(c.migrate());
        let key =
            |t| c.keys_for(ButtonTarget::Action(t)).map(|k| (k.mods, k.key)).collect::<Vec<_>>();
        assert_eq!(key(Action::LockCursor), vec![(Mods::None, KeyCode::NumpadEnter)]);
        assert_eq!(key(Action::SwapSoi), vec![(Mods::Alt, KeyCode::KeyS)]);
        assert_eq!(key(Action::CameraZoomIn), vec![(Mods::None, KeyCode::BracketRight)]);
        assert_eq!(key(Action::FireWeapon), vec![(Mods::None, KeyCode::Enter)]);
        // Brought up to the version 4 defaults, then on to the current ones.
        assert_eq!(c.vr_buttons, default_vr_buttons());
        assert!(!c.migrate());
    }

    /// A mapping from before the slew keys could be bound gets the keypad's, the diagonals
    /// too, but not a keypad key the player bound to something else.
    #[test]
    fn slew_keys_migrate() {
        use crate::input::Mods;
        let slew =
            |t: ButtonTarget| matches!(t, ButtonTarget::Action(a) if a.slew_direction().is_some());
        let mut c = InputConfig { version: 17, ..InputConfig::default() };
        c.keys.retain(|k| !slew(k.target));
        c.bind_key(ButtonTarget::Action(Action::Brakes), Mods::None, KeyCode::Numpad3);
        assert!(c.migrate());
        let keys = |t| c.keys_for(ButtonTarget::Action(t)).map(|k| k.key).collect::<BTreeSet<_>>();
        use KeyCode::*;
        assert_eq!(keys(Action::SlewUp), BTreeSet::from([Numpad7, Numpad8, Numpad9]));
        assert_eq!(keys(Action::SlewDown), BTreeSet::from([Numpad1, Numpad2]));
        assert_eq!(keys(Action::SlewRight), BTreeSet::from([Numpad6, Numpad9]));
        assert!(keys(Action::Brakes).contains(&Numpad3));
    }

    /// A mapping from before the grab setting grabs with the grips; the setting is saved.
    #[test]
    fn vr_grab_defaults_and_round_trip() {
        let mut v = serde_json::to_value(InputConfig::default()).unwrap();
        v.as_object_mut().unwrap().remove("vr_grab");
        let c: InputConfig = serde_json::from_value(v).unwrap();
        assert_eq!(c.vr_grab, [VrGrab::default(); 2]);
        assert!(c.vr_grabs(VrHand::Left, VrInput::Grip));

        let mut c = InputConfig::default();
        c.vr_grab[1] = VrGrab { input: VrInput::Secondary, toggle: true };
        let back: InputConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        assert!(back.vr_grabs(VrHand::Right, VrInput::Secondary));
        assert!(!back.vr_grabs(VrHand::Right, VrInput::Grip));
    }

    /// The old default VR buttons become the new ones; a customised set stays as it is.
    #[test]
    fn vr_buttons_migrate() {
        let mut c = InputConfig { version: 4, vr_buttons: vr_buttons_v4(), ..default() };
        c.vr_buttons.reverse();
        assert!(c.migrate());
        assert_eq!(c.vr_buttons, default_vr_buttons());

        let mut custom = vr_buttons_v4();
        custom[0].target = ButtonTarget::Action(Action::Kneeboard);
        let mut c = InputConfig { version: 4, vr_buttons: custom.clone(), ..default() };
        assert!(c.migrate());
        assert_eq!(c.vr_buttons, custom);

        let mut c = InputConfig { version: 8, vr_buttons: vr_buttons_v8(), ..default() };
        assert!(c.migrate());
        assert_eq!(c.vr_buttons, default_vr_buttons());

        // The right stick click moved the bay doors up to version 11; now it talks.
        let mut v11 = default_vr_buttons();
        v11.iter_mut().find(|m| m.target == ButtonTarget::Action(Action::Ptt)).unwrap().target =
            ButtonTarget::Action(Action::BayDoors);
        let mut c = InputConfig { version: 11, vr_buttons: v11, ..default() };
        assert!(c.migrate());
        assert_eq!(c.vr_buttons, default_vr_buttons());
    }

    /// A mapping saved while the stick keys were fixed gets the arrows back as bindings, and
    /// keeps a key the player already moved them to.
    #[test]
    fn stick_keys_migrate() {
        use crate::input::Mods;
        let mut c = InputConfig { version: 3, ..InputConfig::default() };
        c.keys.retain(|k| {
            !matches!(
                k.target,
                ButtonTarget::Action(
                    Action::PitchUp | Action::PitchDown | Action::RollLeft | Action::RollRight
                )
            )
        });
        assert!(c.migrate());
        let key = |c: &InputConfig, t| {
            c.keys_for(ButtonTarget::Action(t)).map(|k| (k.mods, k.key)).collect::<Vec<_>>()
        };
        assert_eq!(key(&c, Action::PitchUp), vec![(Mods::None, KeyCode::ArrowDown)]);
        assert_eq!(key(&c, Action::RollLeft), vec![(Mods::None, KeyCode::ArrowLeft)]);
        assert_eq!(key(&c, Action::YawLeft), vec![(Mods::None, KeyCode::KeyQ)]);

        let mut c = InputConfig { version: 3, ..InputConfig::default() };
        c.keys.retain(|k| {
            !matches!(
                k.target,
                ButtonTarget::Action(
                    Action::PitchUp | Action::PitchDown | Action::RollLeft | Action::RollRight
                )
            )
        });
        c.bind_key(ButtonTarget::Action(Action::RollLeft), Mods::None, KeyCode::KeyA);
        c.migrate();
        assert_eq!(key(&c, Action::RollLeft), vec![(Mods::None, KeyCode::KeyA)]);
    }

    #[test]
    fn binding_replaces_and_round_trips() {
        let mut c = InputConfig::default();
        c.bind_axis(AxisControl::Roll, "Stick".into(), 0x30000);
        c.bind_axis(AxisControl::Pitch, "Stick".into(), 0x30000);
        assert_eq!(c.axes.len(), 1, "an axis drives one control");
        c.bind_button(ButtonTarget::Gun, "Stick".into(), Source::Button(0x10120));
        c.bind_button(ButtonTarget::Action(Action::Flare), "Stick".into(), Source::Button(0x10120));
        c.bind_button(
            ButtonTarget::Action(Action::Chaff),
            "Stick".into(),
            Source::AxisNegative(0x30010),
        );
        assert_eq!(c.buttons.len(), 2, "a button does one thing");
        c.bind_vr(VrHand::Left, VrInput::Trigger, Some(ButtonTarget::Gun));
        assert_eq!(c.vr_button(VrHand::Left, VrInput::Trigger), Some(ButtonTarget::Gun));
        c.bind_vr(VrHand::Left, VrInput::Primary, None);
        assert_eq!(c.vr_button(VrHand::Left, VrInput::Primary), None);
        let back: InputConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        // Missing fields fall back to the defaults.
        let partial: InputConfig = serde_json::from_str("{}").unwrap();
        assert!(partial.gamepad_defaults);
        assert_eq!(partial.vr_buttons, default_vr_buttons());
        assert_eq!(partial.keys, crate::input::default_key_mappings());
        c.bind_key(ButtonTarget::Action(Action::Chaff), Mods::None, KeyCode::Digit1);
        assert!(
            c.keys_for(ButtonTarget::Action(Action::Flare)).next().is_none(),
            "a key does one thing"
        );
        assert_eq!(c.keys_for(ButtonTarget::Action(Action::Chaff)).count(), 2);
        let back: InputConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn axis_shaping() {
        let m = AxisMapping {
            control: AxisControl::Roll,
            device: String::new(),
            code: 0,
            invert: false,
            deadzone: 0.1,
            expo: 0.0,
            saturation: 1.0,
        };
        assert_eq!(m.output(0.05), 0.0);
        assert_eq!(m.output(1.0), 1.0);
        assert!((m.output(-0.55) + 0.5).abs() < 1e-6);
        let t = AxisMapping { control: AxisControl::Throttle, invert: true, ..m.clone() };
        assert_eq!(t.output(-1.0), 1.0);
        assert_eq!(t.output(1.0), 0.0);
        // The curve: gentler about the centre, the ends unchanged; a lever has none.
        let curved = AxisMapping { expo: 0.6, ..m.clone() };
        assert!(curved.output(0.55).abs() < m.output(0.55).abs() * 0.7);
        // A toe brake: released -1, its first bit of travel dead, 1 pressed right down.
        let b = AxisMapping::new(AxisControl::LeftBrake, String::new(), 0);
        assert_eq!((b.output(-1.0), b.output(-0.92), b.output(1.0)), (0.0, 0.0, 1.0));
        assert!((b.output(0.05) - 0.5).abs() < 0.01);
        assert_eq!(curved.output(1.0), 1.0);
        assert_eq!(curved.output(-1.0), -1.0);
        let lever = AxisMapping { expo: 0.6, ..t.clone() };
        assert_eq!(lever.output(0.0), t.output(0.0));
        // Saturation: the full value at 80 % travel.
        let short = AxisMapping { saturation: 0.8, ..m.clone() };
        assert_eq!(short.output(0.8), 1.0);
        assert!((short.output(0.45) - 0.5).abs() < 1e-6);
        // Older mappings: no curve, the whole travel.
        let old: AxisMapping = serde_json::from_str(
            r#"{"control":"Roll","device":"x","code":1,"invert":false,"deadzone":0.1}"#,
        )
        .unwrap();
        assert_eq!((old.expo, old.saturation), (0.0, 1.0));
    }

    /// A Windows joystick's buttons 2 and 3 are the standard layout's B and Y (gilrs' fallback
    /// Xbox layout): bound, they no longer also fire the gun and select weapons; button 1 (A)
    /// and the other device keep the layout.
    #[test]
    fn bound_inputs_leave_the_standard_layout() {
        let stick = Device {
            name: "SideWinder Force Feedback 2 Joystick".into(),
            key: "SideWinder Force Feedback 2 Joystick [045e:001b]".into(),
            usb_id: Some((0x045e, 0x001b)),
            standard: vec![
                (1, GamepadInput::Button(GamepadButton::South)),
                (2, GamepadInput::Button(GamepadButton::East)),
                (3, GamepadInput::Button(GamepadButton::North)),
                (10, GamepadInput::Axis(GamepadAxis::LeftStickX)),
            ],
            ..default()
        };
        let pad = Device { name: "Xbox".into(), key: "Xbox".into(), ..stick.clone() };
        let mut c = InputConfig::default();
        let device = stick.key.clone();
        c.bind_button(
            ButtonTarget::Action(Action::NearestTarget),
            device.clone(),
            Source::Button(2),
        );
        c.bind_button(
            ButtonTarget::Action(Action::SelectTarget),
            device.clone(),
            Source::Button(3),
        );
        c.bind_axis(AxisControl::Roll, device, 10);
        let bound: Vec<GamepadInput> =
            bound_standard([&stick, &pad].into_iter(), &c).into_iter().map(|b| b.2).collect();
        assert_eq!(
            bound,
            [
                GamepadInput::Button(GamepadButton::East),
                GamepadInput::Button(GamepadButton::North),
                GamepadInput::Axis(GamepadAxis::LeftStickX),
            ]
        );
    }
}
