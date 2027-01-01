//! Input: key bindings (docs/keys.md) mapped to semantic actions, plus the
//! keyboard "virtual stick" (also gamepad stick). Game logic only reads
//! `FlightControls` and `ActionEvent`s, so other sources (HOTAS, VR controllers) can be added.

use bevy::input::gamepad::GamepadInput;
use bevy::prelude::*;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ConsoleThrottle>()
            .init_resource::<crate::mouse_flight::MouseFlight>()
            .add_message::<ActionEvent>()
            .add_plugins(crate::hotas::build)
            .add_systems(
                PreUpdate,
                (
                    read_keyboard,
                    crate::hotas::poll_hotas,
                    read_gamepad,
                    crate::hotas::read_hotas,
                    read_mouse,
                    crate::mouse_flight::steer,
                )
                    .chain()
                    .in_set(InputSystemsSet)
                    .after(bevy::input::InputSystems),
            )
            .add_systems(Update, cycle_sensitivity);
    }
}

/// While set (the in-flight menu is open), keys, buttons and sticks only open and close the menu.
#[derive(Resource, Default)]
pub struct InputBlock(pub bool);

/// While set (the radio menu is open), the digit keys pick its calls (`radio_menu.rs`) and do
/// nothing else.
#[derive(Resource, Default)]
pub struct RadioCapture(pub bool);

/// The keys the radio menu's calls are on.
pub const RADIO_KEYS: [KeyCode; 10] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
];

/// At an air defence console (the input blocked): the stick and the gun and fire triggers still
/// pass, they slew and fire its gun (`station`).
#[derive(Resource, Default)]
pub struct ConsoleStick(pub bool);

/// At a console with a throttle (the drone command center's): where it is set (0..1). The
/// throttle lever shows and is grabbed from it, not from the parked aircraft's.
#[derive(Resource, Default)]
pub struct ConsoleThrottle(pub Option<f32>);

/// Keyboard, gamepad and joystick reading (other input sources run after it and override).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InputSystemsSet;

/// Discrete actions (one message per key press).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Action {
    ThrottleUp,
    ThrottleDown,
    ThrottleMax,
    ThrottleIdle,
    /// The throttle between idle and OFF, its cut-off (aircraft with a start procedure,
    /// `flight::start`).
    ThrottleCutOff,
    /// One engine's throttle between idle and OFF (twin-engined aircraft).
    ThrottleCutOffLeft,
    ThrottleCutOffRight,
    /// The crew works through the start checklist (`flight::checklist`), or stops.
    AutoStart,
    /// V/STOL (the Harrier): the nozzle lever a notch back (the nozzles down) or forward (aft),
    /// held: moving; to the hover stop, fully forward (the nozzles aft).
    NozzleDown,
    NozzleAft,
    NozzleHover,
    NozzleFullAft,
    /// A swing wing's sweep handle (the F-14's): a step back or forward of the schedule, or
    /// back to AUTO.
    WingSweepAft,
    WingSweepForward,
    WingSweepAuto,
    SelectWeapon,
    FireWeapon,
    /// Selective jettison on or off (the SMS page's S-J): the next weapon key then steps
    /// through the stations, the trigger jettisons the one chosen.
    JettisonSelect,
    /// Emergency jettison: every store under the wings and the fuselage (not the air-to-air
    /// missiles, not what is in a bay) at once.
    EmergencyJettison,
    /// IFF: asks the aircraft ahead who they are (`crate::iff`; the F-14's AWG-9 IFF).
    Iff,
    Flare,
    Chaff,
    IrJammer,
    Ecm,
    Decoy,
    /// The F-16's CMS switch forward: the countermeasures program the PRGM knob picks
    /// (`viper::cmds`).
    CmdsDispense,
    Gear,
    Autopilot,
    /// Helicopters: auto-hover (at most 30 kt), holding the heading, the altitude and the spot.
    Hover,
    BayDoors,
    Flaps,
    Brakes,
    Eject,
    HudMode,
    /// The HUD mode NAV, AIR (A/A) or GND (A/G) directly (unbound by default).
    HudNav,
    HudAir,
    HudGnd,
    /// Bombing mode CCIP / CCRP (also the A-G button again in AG).
    BombMode,
    HudDeclutter,
    Maps,
    /// Night vision goggles (F4).
    #[serde(alias = "DayNightHud")]
    Nvg,
    /// The helmet-mounted display (HMCS, AH-1Z helmet): always on, blanked while the head looks
    /// through the HUD, off (`hmd::HmdMode`).
    HmdMode,
    /// The modern HUD's and the helmet display's colour: green, amber, cyan, white.
    HudColour,
    Ordnance,
    Flir,
    Ils,
    MissionOrders,
    CamAhead,
    CamRear,
    CamRight,
    CamLeft,
    DesignateTarget,
    SelectTarget,
    /// Locks the nearest target ahead: AIR mode with an air-to-air missile selected, else GND.
    NearestTarget,
    /// Drops both target locks and stops the automatic acquisition until a target key.
    ClearTarget,
    SelectWaypoint,
    ChangeWaypoint,
    ResetWaypoint,
    LastWaypoint,
    NextWaypoint,
    StickSensitivity,
    ViewCockpit,
    LookAhead,
    LookRear,
    LookLeft,
    LookRight,
    ViewSlot,
    ViewChase,
    ViewSide,
    ViewMissile,
    ViewTactical,
    ViewInverseTactical,
    /// The free camera, moved with the keys and turned with the mouse (`camera::FreeView`).
    ViewFree,
    /// The observer camera round the nearest aircraft, missile or vehicle, then the next
    /// (`camera::ObserveCam`).
    ViewObserve,
    /// The cockpit view's head turned after the locked target (`ViewState::padlock`).
    ViewPadlock,
    /// A camera set ahead of the aircraft's path that watches it fly past (`camera::FlyBy`).
    ViewFlyBy,
    Zoom,
    Unzoom,
    /// The main view's zoom (held, not a discrete action), as the mouse wheel with the right
    /// button held: narrows the cockpit view, moves an external view's camera in and out.
    ViewZoomIn,
    ViewZoomOut,
    /// Turns the head in the cockpit, orbits an external view's camera (held, not a discrete
    /// action), as the mouse with the right button held (unbound by default).
    PanLeft,
    PanRight,
    PanUp,
    PanDown,
    /// Looks around while held with the mouse moving, the wheel zooming (held, not a discrete
    /// action; the right mouse button by default).
    MouseLook,
    /// Presses the cockpit control or kneeboard tab under the mouse pointer, drags across a
    /// console screen while held (the left mouse button by default).
    ClickControl,
    /// Map display only (bezel buttons; Z/X also zoom the external views).
    MapZoomIn,
    MapZoomOut,
    /// Modern map: north up / heading up.
    MapOrientation,
    WideAngle,
    /// Shift-Z and the cockpit's TIME button: x1, x2, x3 the acceleration, then normal time
    /// again.
    TimeAccel,
    TimeNormal,
    /// In-flight settings menu (pauses the flight).
    #[serde(alias = "Pause")]
    Menu,
    Quit,
    Detail,
    Volume,
    Training,
    Resupply,
    /// Campaign: take the urgent mission the AWACS diverts the pilot to.
    AcceptTasking,
    /// The radio menu: calls to the AI wingman (`radio_menu.rs`).
    RadioMenu,
    DayNight,
    /// Modern avionics: lock what is under the sensor of interest's cursor.
    LockCursor,
    /// Modern avionics: the sensor of interest moves to the other MFD.
    SwapSoi,
    /// The targeting pod to where the helmet sight looks (then it settles there as if slewed).
    PodToHelmet,
    /// Hides the cockpit's stick (or yoke) and throttle, or shows them again
    /// (`cockpit3d::levers::HiddenLevers`).
    HideControls,
    /// Shows where the stick, its trim, the throttle, the rudder and the toe brakes stand, or no
    /// longer (`controls_indicator`).
    ControlsIndicator,
    /// The mouse flies the aircraft, or no longer (`mouse_flight`).
    MouseFlight,
    /// The DX shift (held, not a discrete action): the joystick and gamepad buttons do their
    /// second functions (`hotas::ButtonMapping::shifted`; unbound by default).
    DxShift,
    /// Kneeboard: desktop, shows it over the view and turns its pages; VR, shows or hides the
    /// board on the thigh.
    Kneeboard,
    /// Multiplayer: type a chat message.
    Chat,
    /// The RWR's priority mode (the five most dangerous radars only) and target separate
    /// (overlapping symbols moved apart), on / off.
    RwrPriority,
    RwrSeparate,
    /// Multiplayer: the radio's push-to-talk (held, not a discrete action).
    #[serde(alias = "Talk")]
    Ptt,
    /// Says a radio call instead of picking it (held, `voice_command`).
    VoiceCommand,
    /// Tracking camera / targeting pod zoom.
    CameraZoomIn,
    CameraZoomOut,
    /// Modern avionics: moves the sensor of interest's cursor (held, not a discrete action;
    /// the numeric keypad by default, its diagonals bound to two of them).
    SlewLeft,
    SlewRight,
    SlewUp,
    SlewDown,
    /// Modern avionics: the A-A radar's antenna elevation knob turned up or down (held, not a
    /// discrete action).
    AntennaUp,
    AntennaDown,
    /// Keyboard stick (held, not a discrete action): the arrow keys.
    PitchDown,
    PitchUp,
    RollLeft,
    RollRight,
    /// Rudder keys (unbound by default).
    YawLeft,
    YawRight,
    /// Trim switch (held, not a discrete action): moves the stick trim.
    TrimNoseDown,
    TrimNoseUp,
    TrimLeft,
    TrimRight,
    /// Centres the trim.
    TrimReset,
    /// Master caution: silences the alarms sounding.
    MasterCaution,
    /// Starts / stops recording an animated GIF (`gif_recorder`), in any screen.
    RecordGif,
}

impl Action {
    /// The (roll, pitch, yaw) direction of a held stick action; None for the others. Up is nose
    /// down, as for the stick.
    pub fn stick_direction(self) -> Option<(f32, f32, f32)> {
        match self {
            Action::PitchDown => Some((0.0, -1.0, 0.0)),
            Action::PitchUp => Some((0.0, 1.0, 0.0)),
            Action::RollLeft => Some((-1.0, 0.0, 0.0)),
            Action::RollRight => Some((1.0, 0.0, 0.0)),
            Action::YawLeft => Some((0.0, 0.0, -1.0)),
            Action::YawRight => Some((0.0, 0.0, 1.0)),
            _ => None,
        }
    }

    /// The direction (x right, y up) a held view pan action looks; None for the others.
    pub fn look_direction(self) -> Option<Vec2> {
        match self {
            Action::PanLeft => Some(Vec2::new(-1.0, 0.0)),
            Action::PanRight => Some(Vec2::new(1.0, 0.0)),
            Action::PanUp => Some(Vec2::new(0.0, 1.0)),
            Action::PanDown => Some(Vec2::new(0.0, -1.0)),
            _ => None,
        }
    }

    /// The direction (x right, y up) a held cursor slew action moves the cursor; None for the
    /// others.
    pub fn slew_direction(self) -> Option<Vec2> {
        match self {
            Action::SlewLeft => Some(Vec2::new(-1.0, 0.0)),
            Action::SlewRight => Some(Vec2::new(1.0, 0.0)),
            Action::SlewUp => Some(Vec2::new(0.0, 1.0)),
            Action::SlewDown => Some(Vec2::new(0.0, -1.0)),
            _ => None,
        }
    }

    /// The way a held antenna elevation action turns the knob (1 up, -1 down); None for the
    /// others.
    pub fn antenna_direction(self) -> Option<f32> {
        match self {
            Action::AntennaUp => Some(1.0),
            Action::AntennaDown => Some(-1.0),
            _ => None,
        }
    }

    /// The (roll, pitch) direction of a held trim switch action; None for the others.
    pub fn trim_direction(self) -> Option<Vec2> {
        match self {
            Action::TrimNoseDown => Some(Vec2::new(0.0, -1.0)),
            Action::TrimNoseUp => Some(Vec2::new(0.0, 1.0)),
            Action::TrimLeft => Some(Vec2::new(-1.0, 0.0)),
            Action::TrimRight => Some(Vec2::new(1.0, 0.0)),
            _ => None,
        }
    }
}

/// Stick deflection of a held key or button: 0x5A of 0x7F.
pub const KEY_DEFLECTION: f32 = 0x5A as f32 / 0x7F as f32;

#[derive(Message, Debug, Clone, Copy)]
pub struct ActionEvent(pub Action);

/// Looks up an action by its name (e.g. "ThrottleMax"), for scripts and config files.
pub fn action_by_name(name: &str) -> Option<Action> {
    all_actions().into_iter().find(|a| format!("{a:?}").eq_ignore_ascii_case(name))
}

/// A key with the modifier held with it, as text: "Shift+F1", "Z". Character keys are named as
/// the keyboard layout prints them (bindings are by position).
pub fn key_label(mods: Mods, key: KeyCode) -> String {
    with_mods(mods, crate::keyboard_layout::key_name(key).unwrap_or_else(|| qwerty_name(key)))
}

/// As `key_label`, the key named as on a US keyboard (for a font that lacks the layout's
/// characters).
pub fn qwerty_key_label(mods: Mods, key: KeyCode) -> String {
    with_mods(mods, qwerty_name(key))
}

/// "KeyB" -> "B", "Digit2" -> "2", "F10" -> "F10".
fn qwerty_name(key: KeyCode) -> String {
    let name = format!("{key:?}");
    name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit")).unwrap_or(&name).to_string()
}

/// The name with the modifier held with the key.
fn with_mods(mods: Mods, name: String) -> String {
    match mods {
        Mods::None => name,
        Mods::Shift => format!("Shift+{name}"),
        Mods::Alt => format!("Alt+{name}"),
        Mods::RightCtrl => format!("RCtrl+{name}"),
    }
}

/// A key by its `KeyCode` variant name (e.g. "KeyB", "F10").
pub fn key_from_name(name: &str) -> Option<KeyCode> {
    use bevy::reflect::{FromReflect, enums::DynamicEnum};
    KeyCode::from_reflect(&DynamicEnum::new(name, ()))
}

/// Actions no key is bound to by default.
const UNBOUND: &[Action] = &[
    Action::HudNav,
    Action::HudAir,
    Action::HudGnd,
    Action::PanLeft,
    Action::PanRight,
    Action::PanUp,
    Action::PanDown,
    Action::MouseLook,
    Action::ClickControl,
    Action::DxShift,
];

/// Every action, in the key summary's order (the unbound ones last).
pub fn all_actions() -> Vec<Action> {
    let mut out: Vec<Action> = Vec::new();
    for a in BINDINGS.iter().map(|&(_, _, a)| a).chain(UNBOUND.iter().copied()) {
        if !out.contains(&a) {
            out.push(a);
        }
    }
    out
}

/// Default keyboard bindings: the manual's key summary, plus Backspace for the gun.
pub fn default_key_mappings() -> Vec<crate::hotas::KeyMapping> {
    use crate::hotas::{ButtonTarget, KeyMapping};
    std::iter::once(KeyMapping {
        target: ButtonTarget::Gun,
        mods: Mods::None,
        key: KeyCode::Backspace,
    })
    .chain(BINDINGS.iter().map(|&(mods, key, action)| KeyMapping {
        target: ButtonTarget::Action(action),
        mods,
        key,
    }))
    .collect()
}

/// Continuous controls, in the sim's stick units.
#[derive(Resource, Debug, Default, Clone)]
pub struct FlightControls {
    /// Stick roll, -1 (left) .. 1 (right).
    pub roll: f32,
    /// Stick pitch, -1 (push, nose down) .. 1 (pull, nose up).
    pub pitch: f32,
    /// Rudder, -1 (nose left) .. 1 (nose right); 0 = yaw from the bank only.
    pub yaw: f32,
    /// The toe brakes, left and right, 0 (released) .. 1 (pressed); `Action::Brakes` sets both
    /// wheels' brakes besides (`Aircraft::brakes`).
    pub toe_brakes: [f32; 2],
    /// Absolute throttle 0..1 while an analog throttle is held (VR throttle lever); None = the
    /// throttle keys set the thrust. A helicopter's collective.
    pub throttle: Option<f32>,
    /// V/STOL: the nozzle lever 0 (forward: nozzles aft) .. 1 (braking stop) while an analog
    /// control holds it (a nozzle axis, the VR nozzle lever); None = the nozzle keys move it.
    pub nozzle: Option<f32>,
    /// Helicopters: the collective moving while its keys (the throttle keys) or the gamepad
    /// triggers are held, -1 (down) .. 1 (up); flown on the keys (`keys_fly`), the climb or
    /// descent asked for.
    pub collective_rate: f32,
    /// The keys fly the stick: a stick key was the last stick input, not an analog stick (a
    /// joystick, the gamepad, a VR controller, a script). A helicopter then flies the keyboard's
    /// way (`flight::heli::keys`): a key held sets an attitude, released it settles by itself.
    pub keys_fly: bool,
    /// At a console: the throttle keys held, -1 (back) .. 1 (forward) (a drone flown by hand).
    pub console_throttle: f32,
    /// At a console: the slew keys (the numeric keypad) and axes, -1..1 (x right, y up): a
    /// drone's TGP (`slew` stays still there, for the parked aircraft's avionics).
    pub console_slew: Vec2,
    /// Fixed wing: the throttle moving while a throttle key is held past `THROTTLE_HOLD_S`, a
    /// gamepad trigger pulled or the relative throttle axis pushed, -1 (down) .. 1 (up); a key's
    /// press alone steps it (`Action::ThrottleUp`/`Down`).
    pub throttle_rate: f32,
    /// V/STOL: the nozzle lever moving while a nozzle key is held past `THROTTLE_HOLD_S`, -1
    /// (forward: nozzles aft) .. 1 (back: nozzles down); a press alone steps it a notch.
    pub nozzle_rate: f32,
    /// Trim switch held: x roll right, y nose up (-1..1).
    pub trim: Vec2,
    /// Gun trigger held.
    pub gun: bool,
    /// Fire button held (fires the gun when it is the selected weapon).
    pub fire: bool,
    /// Sensor/cursor slew, -1..1 (x right, y up): moves the sensor of interest's cursor.
    pub slew: Vec2,
    /// The A-A radar's antenna elevation: an antenna axis's position -1..1 (the whole range)
    /// when it moved this frame, else None; the antenna keys and buttons held, -1 (down) .. 1.
    pub antenna: Option<f32>,
    pub antenna_rate: f32,
    /// "Lock cursor target" held (held on the HSD or HARM display: a zoomed view to aim with).
    pub mark: bool,
    /// The radio's push-to-talk held (coop, `voice`).
    pub talk: bool,
    /// The voice order key held (`voice_command`).
    pub voice_command: bool,
    /// The view zoom keys held and the view zoom axis, -1 (out) .. 1 (in).
    pub view_zoom: f32,
    /// The view pan keys and look axes, -1..1 (x right, y up): how fast the head turns in the
    /// cockpit, the camera orbits in an external view.
    pub look: Vec2,
    /// Mouse look held (`Action::MouseLook`: the right mouse button by default, or a key or
    /// button bound to it), and just pressed this frame.
    pub mouse_look: bool,
    pub mouse_look_pressed: bool,
    /// The cockpit click held (`Action::ClickControl`: the left mouse button by default), and
    /// just pressed this frame.
    pub click: bool,
    pub click_pressed: bool,
    /// The mouse flies the aircraft (`mouse_flight`): the cursor is locked, out of sight.
    pub mouse_flies: bool,
    /// The bezel buttons of the player's own MFD panels pressed this frame: (panel 0..4, button
    /// 1..=20) (`hotas::ButtonTarget::Osb`, `cockpit3d::physical`).
    pub osb: Vec<(u8, u8)>,
    /// The F-16's ICP and power panel controls pressed this frame on a device or by a key
    /// (`hotas::ButtonTarget::Viper`, pressed as their cockpit caps in `cockpit3d::controls`).
    pub icp: Vec<crate::viper::Key>,
}

/// Toe brakes this close to each other are pressed alike: the aircraft brakes straight on.
const BRAKE_EVEN: f32 = 0.06;

impl FlightControls {
    /// An analog control moves the throttle (a helicopter's collective) as its keys held do, -1
    /// (down) .. 1 (up).
    pub fn move_throttle(&mut self, rate: f32) {
        self.throttle_rate = stronger(self.throttle_rate, rate);
        self.collective_rate = stronger(self.collective_rate, rate);
    }

    /// How the toe brakes turn the aircraft on the ground, as the rudder: -1 (the left alone
    /// pressed) .. 1 (the right alone).
    pub fn brake_steer(&self) -> f32 {
        let d = self.toe_brakes[1] - self.toe_brakes[0];
        if d.abs() < BRAKE_EVEN { 0.0 } else { d }
    }
}

/// Modifier held with a key (Alt wins over Shift, Shift over the right Ctrl). The right Ctrl is
/// one only with the keys bound with it (`InputConfig::mods_held`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Mods {
    None,
    Shift,
    Alt,
    RightCtrl,
}

/// Default bindings, from the manual's key summary (IBM version); the input mapping can change
/// them.
const BINDINGS: &[(Mods, KeyCode, Action)] = {
    use Action::*;
    use KeyCode as K;
    use Mods::*;
    &[
        (None, K::ArrowUp, PitchDown),
        (None, K::ArrowDown, PitchUp),
        (None, K::ArrowLeft, RollLeft),
        (None, K::ArrowRight, RollRight),
        // Remake: the rudder (the helicopters' pedals), left hand.
        (None, K::KeyQ, YawLeft),
        (None, K::KeyE, YawRight),
        // Remake: the trim switch.
        (Alt, K::ArrowUp, TrimNoseDown),
        (Alt, K::ArrowDown, TrimNoseUp),
        (Alt, K::ArrowLeft, TrimLeft),
        (Alt, K::ArrowRight, TrimRight),
        (Alt, K::Home, TrimReset),
        (None, K::Equal, ThrottleUp),
        (None, K::NumpadAdd, ThrottleUp),
        (None, K::Minus, ThrottleDown),
        (None, K::NumpadSubtract, ThrottleDown),
        (Shift, K::Equal, ThrottleMax),
        (Shift, K::Minus, ThrottleIdle),
        (Alt, K::Minus, ThrottleCutOff),
        (Alt, K::BracketLeft, ThrottleCutOffLeft),
        (Alt, K::BracketRight, ThrottleCutOffRight),
        (Alt, K::Equal, AutoStart),
        // Remake: the nozzle lever, left hand beside the rudder keys.
        (None, K::KeyF, NozzleDown),
        (None, K::KeyR, NozzleAft),
        (Shift, K::KeyF, NozzleHover),
        (Shift, K::KeyR, NozzleFullAft),
        // Remake: the wing sweep handle (F-14), beside the nozzle lever.
        (Alt, K::KeyG, WingSweepAft),
        (Alt, K::KeyF, WingSweepForward),
        (Alt, K::KeyH, WingSweepAuto),
        (None, K::Space, SelectWeapon),
        (None, K::Enter, FireWeapon),
        (None, K::NumpadEnter, LockCursor),
        // The cursor slew: the keypad's arrows, its diagonals both of theirs.
        (None, K::Numpad4, SlewLeft),
        (None, K::Numpad7, SlewLeft),
        (None, K::Numpad1, SlewLeft),
        (None, K::Numpad6, SlewRight),
        (None, K::Numpad9, SlewRight),
        (None, K::Numpad3, SlewRight),
        (None, K::Numpad8, SlewUp),
        (None, K::Numpad7, SlewUp),
        (None, K::Numpad9, SlewUp),
        (None, K::Numpad2, SlewDown),
        (None, K::Numpad1, SlewDown),
        (None, K::Numpad3, SlewDown),
        (Alt, K::KeyS, SwapSoi),
        (None, K::KeyL, PodToHelmet),
        (None, K::BracketRight, CameraZoomIn),
        (None, K::BracketLeft, CameraZoomOut),
        (None, K::Digit1, Flare),
        (None, K::Digit2, Chaff),
        (None, K::Digit3, IrJammer),
        (None, K::Digit4, Ecm),
        (None, K::Digit5, Decoy),
        (Shift, K::Digit1, CmdsDispense),
        (Alt, K::KeyJ, JettisonSelect),
        (Shift, K::KeyJ, EmergencyJettison),
        (None, K::KeyI, Iff),
        (Alt, K::KeyW, RwrPriority),
        (Alt, K::KeyE, RwrSeparate),
        (None, K::Digit6, Gear),
        (None, K::Digit7, Autopilot),
        (Shift, K::Digit7, Hover),
        (None, K::Digit8, BayDoors),
        (None, K::Digit9, Flaps),
        (None, K::Digit0, Brakes),
        (Shift, K::F10, Eject),
        (Alt, K::KeyC, MasterCaution),
        (None, K::F2, HudMode),
        (Alt, K::F2, BombMode),
        (None, K::KeyV, HudDeclutter),
        (None, K::F3, Maps),
        (None, K::F4, Nvg),
        (None, K::KeyH, HmdMode),
        (Shift, K::KeyH, HudColour),
        (None, K::F5, Ordnance),
        (None, K::F6, Flir),
        (None, K::F9, Ils),
        (None, K::F10, MissionOrders),
        (None, K::Slash, CamAhead),
        (None, K::Period, CamRear),
        (None, K::Comma, CamRight),
        (None, K::KeyM, CamLeft),
        (None, K::KeyN, DesignateTarget),
        (None, K::KeyB, SelectTarget),
        (None, K::KeyT, NearestTarget),
        (Shift, K::KeyB, ClearTarget),
        (None, K::F7, SelectWaypoint),
        (None, K::F8, ChangeWaypoint),
        (Shift, K::F8, ResetWaypoint),
        (None, K::PageUp, LastWaypoint),
        (None, K::PageDown, NextWaypoint),
        (Alt, K::PageUp, AntennaUp),
        (Alt, K::PageDown, AntennaDown),
        (None, K::Insert, StickSensitivity),
        (None, K::F1, ViewCockpit),
        (Shift, K::Slash, LookAhead),
        (Shift, K::Period, LookRear),
        (Shift, K::Comma, LookLeft),
        (Shift, K::KeyM, LookRight),
        (Shift, K::F1, ViewSlot),
        (Shift, K::F2, ViewChase),
        (Shift, K::F3, ViewSide),
        (Shift, K::F4, ViewMissile),
        (Shift, K::F5, ViewTactical),
        (Shift, K::F6, ViewInverseTactical),
        (Shift, K::F7, ViewFree),
        (Shift, K::F9, ViewObserve),
        (Shift, K::KeyP, ViewPadlock),
        (Shift, K::F12, ViewFlyBy),
        (None, K::KeyZ, Zoom),
        (None, K::KeyX, Unzoom),
        (None, K::NumpadMultiply, ViewZoomIn),
        (None, K::NumpadDivide, ViewZoomOut),
        (Alt, K::KeyZ, MapZoomIn),
        (Alt, K::KeyX, MapZoomOut),
        (Alt, K::F3, MapOrientation),
        (None, K::KeyC, WideAngle),
        (Shift, K::KeyZ, TimeAccel),
        (Shift, K::KeyX, TimeNormal),
        (Alt, K::KeyP, Menu),
        (None, K::Pause, Menu),
        (None, K::Escape, Menu),
        (Alt, K::KeyQ, Quit),
        (Alt, K::KeyD, Detail),
        (Alt, K::KeyV, Volume),
        (Alt, K::KeyT, Training),
        (Alt, K::KeyR, Resupply),
        (Alt, K::KeyA, AcceptTasking),
        (None, K::Backslash, RadioMenu),
        (Alt, K::KeyN, DayNight),
        (None, K::KeyK, Kneeboard),
        (Alt, K::KeyK, HideControls),
        (RightCtrl, K::Enter, ControlsIndicator),
        (Alt, K::KeyM, MouseFlight),
        (None, K::KeyY, Chat),
        (None, K::CapsLock, Ptt),
        (None, K::KeyU, VoiceCommand),
        (None, K::F12, RecordGif),
    ]
};

/// Keyboard stick: a direction key deflects the stick (0x5A of 0x7F);
/// tapping the same key again quickly gives full deflection; releasing re-centres.
/// Ins cycles the sensitivity (tiny, small, medium).
#[derive(Resource)]
pub struct VirtualStick {
    sensitivity: u8,
    last_key: Option<(KeyCode, f64)>,
    full: bool,
    /// The keys fly the stick (`FlightControls::keys_fly`): until an analog stick moves.
    flying: bool,
    /// The roll and pitch the keys gave last frame (another source's differ).
    out: Vec2,
}

impl Default for VirtualStick {
    fn default() -> Self {
        Self { sensitivity: 2, last_key: None, full: false, flying: true, out: Vec2::ZERO }
    }
}

impl VirtualStick {
    /// How far the stick goes over at the chosen sensitivity: (sens+1)/3.
    pub fn sensitivity(&self) -> f32 {
        (self.sensitivity as f32 + 1.0) / 3.0
    }

    /// Another source flies the stick from now on, however little it is moved.
    pub fn let_go(&mut self, controls: &mut FlightControls) {
        self.flying = false;
        controls.keys_fly = false;
    }
}

/// How far another source's stick differs from the keys' that it flies the stick instead.
const ANALOG_TAKEOVER: f32 = 0.15;

/// A gamepad's triggers pulled less than this leave the throttle alone.
const TRIGGER_DEAD: f32 = 0.08;

/// Double-tap window: 5 BIOS ticks.
const DOUBLE_TAP_S: f64 = 5.0 / 18.2;

/// The modifier held on the keyboard (as `Mods`).
pub fn held_mods(keys: &ButtonInput<KeyCode>) -> Mods {
    if keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        Mods::Alt
    } else if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        Mods::Shift
    } else if keys.pressed(KeyCode::ControlRight) {
        Mods::RightCtrl
    } else {
        Mods::None
    }
}

/// The cursor slew of the keys held that are bound to the slew actions with the modifier held,
/// -1..1 (x right, y up); `diagonals` false leaves out a key bound to two directions (a keypad
/// diagonal).
pub fn key_slew(
    config: &crate::hotas::InputConfig,
    keys: &ButtonInput<KeyCode>,
    diagonals: bool,
) -> Vec2 {
    let mods = held_mods(keys);
    let direction = |m: &crate::hotas::KeyMapping| match m.target {
        crate::hotas::ButtonTarget::Action(a) if config.mods_held(m, mods) => a.slew_direction(),
        _ => None,
    };
    let mut slew = Vec2::ZERO;
    for m in config.keys.iter().filter(|m| keys.pressed(m.key)) {
        let Some(d) = direction(m) else { continue };
        let single =
            || config.keys.iter().filter(|o| o.key == m.key && direction(o).is_some()).count() == 1;
        if diagonals || single() {
            slew += d;
        }
    }
    slew.clamp(Vec2::splat(-1.0), Vec2::ONE)
}

/// The next stick sensitivity, asked by a key, a button or a spoken order.
fn cycle_sensitivity(mut actions: MessageReader<ActionEvent>, mut stick: ResMut<VirtualStick>) {
    for _ in actions.read().filter(|a| a.0 == Action::StickSensitivity) {
        stick.sensitivity = (stick.sensitivity + 1) % 3;
    }
}

/// How long a throttle key is held before the throttle moves on its own (seconds).
const THROTTLE_HOLD_S: f64 = 0.3;

#[allow(clippy::too_many_arguments)]
fn read_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    config: Res<crate::hotas::InputConfig>,
    time: Res<Time<Real>>,
    mut stick: ResMut<VirtualStick>,
    mut controls: ResMut<FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    (block, console, radio): (Res<InputBlock>, Res<ConsoleStick>, Res<RadioCapture>),
    view: Option<Res<crate::camera::ViewState>>,
    mut throttle_since: Local<Option<f64>>,
    mut nozzle_since: Local<Option<f64>>,
) {
    let mods = held_mods(&keys);
    controls.osb.clear();
    controls.toe_brakes = [0.0; 2];
    controls.icp.clear();
    // Last frame's stick is what every source made of it: one off the keys' own is an analog
    // stick's (a stick key pressed below gives the stick back to the keys).
    let analog = Vec2::new(controls.roll, controls.pitch) - stick.out;
    if analog.x.abs().max(analog.y.abs()) > ANALOG_TAKEOVER {
        stick.flying = false;
    }
    stick.out = Vec2::ZERO;
    controls.keys_fly = stick.flying;
    // The free view's movement keys move it, not the aircraft (with Alt they still do).
    let free = view.is_some_and(|v| v.view == crate::camera::View::Free) && mods != Mods::Alt;
    let camera_key = |k: KeyCode| free && crate::camera::FREE_KEYS.contains(&k);
    for m in &config.keys {
        // A key bound to a bezel button of an MFD panel.
        if let crate::hotas::ButtonTarget::Osb(panel, n) = m.target {
            if !block.0 && !console.0 && config.mods_held(m, mods) && keys.just_pressed(m.key) {
                controls.osb.push((panel, n));
            }
            continue;
        }
        // A key bound to an F-16 ICP control.
        if let crate::hotas::ButtonTarget::Viper(k) = m.target {
            if !block.0 && !console.0 && config.mods_held(m, mods) && keys.just_pressed(m.key) {
                controls.icp.push(k);
            }
            continue;
        }
        let crate::hotas::ButtonTarget::Action(action) = m.target else { continue };
        // The stick and slew keys are held, read below. The menu and recording keys work in
        // the menu.
        if (block.0 && !matches!(action, Action::Menu | Action::RecordGif))
            || action.stick_direction().is_some()
            || action.slew_direction().is_some()
            || action.antenna_direction().is_some()
            || camera_key(m.key)
            || (radio.0 && RADIO_KEYS.contains(&m.key))
        {
            continue;
        }
        if config.mods_held(m, mods) && keys.just_pressed(m.key) {
            actions.write(ActionEvent(action));
        }
    }

    let key_held = |a: Action| {
        config.keys.iter().any(|m| {
            m.target == crate::hotas::ButtonTarget::Action(a)
                && keys.pressed(m.key)
                && (m.mods == Mods::None && mods != Mods::RightCtrl || config.mods_held(m, mods))
        })
    };
    // Talking works over the Ops screen and the menus too (a text field being typed in takes
    // the keys).
    controls.talk = key_held(Action::Ptt);
    // The pointer's buttons pass the menus too (they only look and click in the cockpit).
    controls.mouse_look = key_held(Action::MouseLook);
    controls.click = key_held(Action::ClickControl);
    if block.0 && !console.0 {
        // The menu reads the arrow keys.
        controls.voice_command = false;
        controls.roll = 0.0;
        controls.pitch = 0.0;
        controls.gun = false;
        controls.fire = false;
        controls.mark = false;
        controls.yaw = 0.0;
        controls.throttle = None;
        controls.collective_rate = 0.0;
        controls.throttle_rate = 0.0;
        *throttle_since = None;
        controls.nozzle = None;
        controls.nozzle_rate = 0.0;
        *nozzle_since = None;
        controls.trim = Vec2::ZERO;
        controls.slew = Vec2::ZERO;
        controls.console_slew = Vec2::ZERO;
        controls.view_zoom = 0.0;
        controls.look = Vec2::ZERO;
        return;
    }
    // Virtual stick: the keys bound to the stick actions, with the modifier they were bound with
    // (the arrows have none, so Shift+arrows still move waypoints).
    let now = time.elapsed_secs_f64();
    let (mut roll, mut pitch, mut yaw) = (0.0, 0.0, 0.0);
    let mut held = false;
    for m in &config.keys {
        let crate::hotas::ButtonTarget::Action(action) = m.target else { continue };
        let Some((r, p, y)) = action.stick_direction() else { continue };
        if !config.mods_held(m, mods) || camera_key(m.key) {
            continue;
        }
        if keys.just_pressed(m.key) {
            stick.full =
                matches!(stick.last_key, Some((k, t)) if k == m.key && now - t < DOUBLE_TAP_S);
            stick.last_key = Some((m.key, now));
            stick.flying = true;
        }
        if keys.pressed(m.key) {
            roll += r;
            pitch += p;
            yaw += y;
            held = true;
        }
    }
    let deflection = if stick.full { 1.0 } else { KEY_DEFLECTION };
    let scale = deflection * stick.sensitivity();
    controls.roll = roll.clamp(-1.0, 1.0) * scale;
    controls.pitch = pitch.clamp(-1.0, 1.0) * scale;
    stick.out = Vec2::new(controls.roll, controls.pitch);
    controls.keys_fly = stick.flying;
    if !held {
        stick.full = false;
    }
    // The gun fires with any modifier unless its key needs one.
    controls.gun = config.keys.iter().any(|m| {
        m.target == crate::hotas::ButtonTarget::Gun
            && keys.pressed(m.key)
            && !camera_key(m.key)
            && (m.mods == Mods::None && mods != Mods::RightCtrl || config.mods_held(m, mods))
    });
    controls.fire = key_held(Action::FireWeapon) && !crate::fullscreen::alt_enter(&keys);
    controls.voice_command = key_held(Action::VoiceCommand);
    controls.mark = key_held(Action::LockCursor);
    controls.view_zoom =
        key_held(Action::ViewZoomIn) as i8 as f32 - key_held(Action::ViewZoomOut) as i8 as f32;
    controls.yaw = yaw.clamp(-1.0, 1.0) * scale;
    controls.throttle = None;
    controls.collective_rate =
        key_held(Action::ThrottleUp) as i8 as f32 - key_held(Action::ThrottleDown) as i8 as f32;
    let throttle = controls.collective_rate;
    *throttle_since = (throttle != 0.0).then(|| throttle_since.unwrap_or(now));
    controls.throttle_rate =
        if throttle_since.is_some_and(|t| now - t >= THROTTLE_HOLD_S) { throttle } else { 0.0 };
    // The nozzle keys (with no modifier: Shift sends the lever to its stops).
    controls.nozzle = None;
    let nozzle_key = |a: Action| {
        config.keys.iter().any(|m| {
            m.target == crate::hotas::ButtonTarget::Action(a)
                && keys.pressed(m.key)
                && config.mods_held(m, mods)
        })
    };
    let nozzle =
        nozzle_key(Action::NozzleDown) as i8 as f32 - nozzle_key(Action::NozzleAft) as i8 as f32;
    *nozzle_since = (nozzle != 0.0).then(|| nozzle_since.unwrap_or(now));
    controls.nozzle_rate =
        if nozzle_since.is_some_and(|t| now - t >= THROTTLE_HOLD_S) { nozzle } else { 0.0 };
    controls.trim = config
        .keys
        .iter()
        .filter_map(|m| {
            let crate::hotas::ButtonTarget::Action(a) = m.target else { return None };
            let d = a.trim_direction()?;
            (config.mods_held(m, mods) && keys.pressed(m.key)).then_some(d)
        })
        .sum();
    controls.look = config
        .keys
        .iter()
        .filter_map(|m| {
            let crate::hotas::ButtonTarget::Action(a) = m.target else { return None };
            let d = a.look_direction()?;
            (config.mods_held(m, mods) && keys.pressed(m.key)).then_some(d)
        })
        .sum::<Vec2>()
        .clamp(Vec2::splat(-1.0), Vec2::ONE);
    controls.slew = key_slew(&config, &keys, true);
    controls.console_slew = Vec2::ZERO;
    // The antenna keys with the modifier they were bound with (plain PageUp/PageDown step the
    // waypoints).
    controls.antenna = None;
    controls.antenna_rate = config
        .keys
        .iter()
        .filter_map(|m| {
            let crate::hotas::ButtonTarget::Action(a) = m.target else { return None };
            let d = a.antenna_direction()?;
            (config.mods_held(m, mods) && keys.pressed(m.key)).then_some(d)
        })
        .sum::<f32>()
        .clamp(-1.0, 1.0);
    if block.0 {
        // At a console: only the stick, the rudder and the triggers and the throttle and slew
        // keys (a drone's).
        controls.console_throttle = controls.collective_rate;
        controls.console_slew = controls.slew;
        controls.mark = false;
        controls.collective_rate = 0.0;
        controls.throttle_rate = 0.0;
        *throttle_since = None;
        controls.nozzle_rate = 0.0;
        *nozzle_since = None;
        controls.trim = Vec2::ZERO;
        controls.slew = Vec2::ZERO;
        controls.look = Vec2::ZERO;
        controls.antenna_rate = 0.0;
    }
}

/// The mouse buttons as bound (after the keyboard and the joysticks, adding to them), and the
/// pointer's buttons' presses this frame from every source.
fn read_mouse(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    config: Res<crate::hotas::InputConfig>,
    mut controls: ResMut<FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    (block, console): (Res<InputBlock>, Res<ConsoleStick>),
    mut was: Local<(bool, bool)>,
) {
    if let Some(mouse) = mouse {
        for m in &config.mouse {
            let b = m.button.button();
            let (now, pressed) = (mouse.pressed(b), mouse.just_pressed(b));
            let pointer = matches!(
                m.target,
                crate::hotas::ButtonTarget::Action(Action::MouseLook | Action::ClickControl)
            );
            if block.0 && !console.0 && !pointer {
                // The radio talks over the menus, the menu button closes them.
                let action = |a| m.target == crate::hotas::ButtonTarget::Action(a);
                controls.talk |= now && action(Action::Ptt);
                if pressed && action(Action::Menu) {
                    actions.write(ActionEvent(Action::Menu));
                }
                continue;
            }
            crate::hotas::hold_button(m.target, now, pressed, block.0, &mut controls, &mut actions);
        }
    }
    controls.mouse_look_pressed = controls.mouse_look && !was.0;
    controls.click_pressed = controls.click && !was.1;
    *was = (controls.mouse_look, controls.click);
}

/// The larger of two deflections: an analog stick resting a little off centre does not cancel
/// a held stick key, and the stick still overrides the keys when deflected further.
pub fn stronger(current: f32, v: f32) -> f32 {
    if v.abs() > current.abs() { v } else { current }
}

/// Gamepad (every controller SDL's database maps: Xbox, PlayStation, Switch Pro, 8BitDo...):
/// left stick = stick, right stick X = rudder, triggers = throttle (a helicopter's collective),
/// moving as fast as they are pulled far (the shoulder buttons step it), A = fire, B = gun, Y = next weapon, X = bay doors, Back /
/// Select = gear, the stick clicks = flare (left) and chaff (right), the D-pad targets as the
/// right VR thumbstick (up: nearest, down: drop the locks, right: next, left: designate), Start =
/// the menu (unless turned off in the input mapping). An input the mapping binds does only what it is bound to:
/// a joystick's button the gamepad mapping calls Start (often button 9) can be bound to anything.
/// A joystick, HOTAS part or pedals (`hotas::Joystick`) gets none of this layout.
fn read_gamepad(
    gamepads: Query<(&Gamepad, Option<&Name>), Without<crate::hotas::Joystick>>,
    (config, hotas): (Res<crate::hotas::InputConfig>, Res<crate::hotas::Hotas>),
    mut controls: ResMut<FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    (block, console): (Res<InputBlock>, Res<ConsoleStick>),
) {
    if !config.gamepad_defaults {
        return;
    }
    let bound = hotas.bound_standard(&config);
    let free_on = |pad: &Gamepad, name: Option<&Name>, i: GamepadInput| {
        let ids = pad.vendor_id().zip(pad.product_id());
        !bound
            .iter()
            .any(|&(usb, n, b)| b == i && usb == ids && name.is_none_or(|name| name.as_str() == n))
    };
    // Start opens and closes the menu (also while it is open).
    for (pad, name) in &gamepads {
        if pad.just_pressed(GamepadButton::Start)
            && free_on(pad, name, GamepadInput::Button(GamepadButton::Start))
        {
            actions.write(ActionEvent(Action::Menu));
        }
    }
    if block.0 && !console.0 {
        return;
    }
    for (pad, name) in &gamepads {
        let free = |i: GamepadInput| free_on(pad, name, i);
        let axis =
            |a: GamepadAxis| pad.get(a).filter(|_| free(GamepadInput::Axis(a))).unwrap_or(0.0);
        let pressed = |b: GamepadButton| pad.pressed(b) && free(GamepadInput::Button(b));
        let (x, y) = (axis(GamepadAxis::LeftStickX), axis(GamepadAxis::LeftStickY));
        if x.abs() > 0.1 || y.abs() > 0.1 {
            controls.roll = stronger(controls.roll, x);
            controls.pitch = stronger(controls.pitch, -y);
        }
        let rx = axis(GamepadAxis::RightStickX);
        if rx.abs() > 0.15 {
            controls.yaw = rx;
        }
        let pull = |b: GamepadButton| {
            if !free(GamepadInput::Button(b)) {
                return 0.0;
            }
            pad.get(b).unwrap_or(0.0).max(if pad.pressed(b) { 1.0 } else { 0.0 })
        };
        let (lt, rt) = (pull(GamepadButton::LeftTrigger2), pull(GamepadButton::RightTrigger2));
        // (A trigger does not always come back to nothing.)
        let d = rt - lt;
        let rate = d.signum() * ((d.abs() - TRIGGER_DEAD) / (1.0 - TRIGGER_DEAD)).max(0.0);
        if block.0 {
            // At a console: only the stick, the rudder, its throttle and the fire buttons.
            controls.console_throttle = stronger(controls.console_throttle, rate);
            controls.gun |= pressed(GamepadButton::East);
            controls.fire |= pressed(GamepadButton::South);
            continue;
        }
        controls.move_throttle(rate);
        // The shoulder buttons step a jet's throttle (below) and move the collective.
        let step = pull(GamepadButton::RightTrigger) - pull(GamepadButton::LeftTrigger);
        controls.collective_rate = stronger(controls.collective_rate, step);
        controls.gun |= pressed(GamepadButton::East);
        controls.fire |= pressed(GamepadButton::South);
        for (b, a) in [
            (GamepadButton::South, Action::FireWeapon),
            (GamepadButton::RightTrigger, Action::ThrottleUp),
            (GamepadButton::LeftTrigger, Action::ThrottleDown),
            (GamepadButton::North, Action::SelectWeapon),
            (GamepadButton::West, Action::BayDoors),
            (GamepadButton::Select, Action::Gear),
            (GamepadButton::LeftThumb, Action::Flare),
            (GamepadButton::RightThumb, Action::Chaff),
            (GamepadButton::DPadUp, Action::NearestTarget),
            (GamepadButton::DPadDown, Action::ClearTarget),
            (GamepadButton::DPadRight, Action::SelectTarget),
            (GamepadButton::DPadLeft, Action::DesignateTarget),
        ] {
            if pad.just_pressed(b) && free(GamepadInput::Button(b)) {
                actions.write(ActionEvent(a));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A held arrow key deflects the stick, and keeps doing so with a joystick axis resting
    /// slightly off centre.
    #[test]
    fn arrow_keys_steer() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(crate::hotas::InputConfig::default())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        for (key, roll, pitch) in [
            (KeyCode::ArrowLeft, -1.0, 0.0),
            (KeyCode::ArrowRight, 1.0, 0.0),
            (KeyCode::ArrowUp, 0.0, -1.0),
            (KeyCode::ArrowDown, 0.0, 1.0),
        ] {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.update();
            let c = app.world().resource::<FlightControls>().clone();
            assert!(c.roll * roll > 0.5 || c.pitch * pitch > 0.5, "{key:?}: {c:?}");
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        }
        assert_eq!(stronger(-0.71, 0.06), -0.71);
        assert_eq!(stronger(-0.71, 0.9), 0.9);
        assert_eq!(stronger(0.0, 0.06), 0.06);
    }

    /// Right Ctrl + Enter shows the controls indicator and fires nothing; bound to something
    /// itself, the right Ctrl held leaves the other keys as they are.
    #[test]
    fn right_ctrl_is_a_modifier_where_bound() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(crate::hotas::InputConfig::default())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        let mut press = |held: Option<KeyCode>, key: KeyCode| {
            let world = app.world_mut();
            world.resource_mut::<Messages<ActionEvent>>().clear();
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            held.into_iter().for_each(|k| keys.press(k));
            keys.press(key);
            app.update();
            let mut events = app.world_mut().resource_mut::<Messages<ActionEvent>>();
            let actions: Vec<Action> = events.drain().map(|a| a.0).collect();
            (actions, app.world().resource::<FlightControls>().fire)
        };
        let ctrl = Some(KeyCode::ControlRight);
        assert_eq!(press(ctrl, KeyCode::Enter), (vec![Action::ControlsIndicator], false));
        assert_eq!(press(None, KeyCode::Enter), (vec![Action::FireWeapon], true));
        assert_eq!(press(ctrl, KeyCode::Digit1), (vec![Action::Flare], false));
        assert_eq!(press(Some(KeyCode::ControlLeft), KeyCode::Digit1).0, [Action::Flare]);
    }

    /// The keys fly the stick until an analog stick moves it, and again from the next stick key.
    #[test]
    fn keys_fly_until_a_stick_moves() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(crate::hotas::InputConfig::default())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        let keys_fly = |app: &mut App| {
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            app.world().resource::<FlightControls>().keys_fly
        };
        assert!(keys_fly(&mut app), "from the start");
        // A key held and a joystick resting a little off centre: still the keys'.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ArrowLeft);
        assert!(keys_fly(&mut app));
        app.world_mut().resource_mut::<FlightControls>().roll += 0.05;
        assert!(keys_fly(&mut app), "resting joystick");
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::ArrowLeft);
        assert!(keys_fly(&mut app));
        // The joystick pulled (after the keys read, as `hotas::read_hotas` does).
        app.world_mut().resource_mut::<FlightControls>().pitch = 0.4;
        assert!(!keys_fly(&mut app), "joystick");
        assert!(!keys_fly(&mut app), "joystick centred");
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ArrowUp);
        assert!(keys_fly(&mut app), "a stick key again");
    }

    /// At an air defence console the stick keys and the fire key still pass the block (they
    /// slew and fire its gun); the throttle and the actions do not.
    #[test]
    fn a_console_passes_the_stick_and_the_trigger() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .insert_resource(InputBlock(true))
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(crate::hotas::InputConfig::default())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        let press = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for k in [KeyCode::ArrowRight, KeyCode::Enter, KeyCode::Equal, KeyCode::Numpad8] {
                keys.press(k);
            }
            app.update();
            app.world().resource::<FlightControls>().clone()
        };
        let c = press(&mut app);
        assert!(c.roll == 0.0 && !c.fire, "blocked: {c:?}");
        assert_eq!(c.console_slew, Vec2::ZERO, "blocked: {c:?}");
        app.world_mut().resource_mut::<ConsoleStick>().0 = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        let c = press(&mut app);
        assert!(c.roll > 0.5 && c.fire, "at a console: {c:?}");
        assert_eq!(c.collective_rate, 0.0, "no throttle");
        // The keypad slews a drone's TGP, not the parked aircraft's sensors.
        assert_eq!((c.console_slew, c.slew), (Vec2::Y, Vec2::ZERO), "slew: {c:?}");
        let events = app.world().resource::<Messages<ActionEvent>>();
        assert!(events.iter_current_update_messages().next().is_none(), "no actions");
    }

    /// A throttle key steps the throttle when pressed and moves it on its own once held.
    #[test]
    fn held_throttle_key_ramps() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(crate::hotas::InputConfig::default())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        app.world_mut().resource_mut::<Time<Real>>().update_with_instant(std::time::Instant::now());
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Equal);
        app.update();
        assert_eq!(app.world().resource::<FlightControls>().throttle_rate, 0.0);
        let mut time = app.world_mut().resource_mut::<Time<Real>>();
        let last = time.last_update().unwrap();
        time.update_with_instant(last + std::time::Duration::from_millis(400));
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.update();
        assert_eq!(app.world().resource::<FlightControls>().throttle_rate, 1.0);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Equal);
        app.update();
        assert_eq!(app.world().resource::<FlightControls>().throttle_rate, 0.0);
    }

    /// A gamepad's triggers move a jet's throttle and a helicopter's collective, as fast as they
    /// are pulled; released a little off nothing they leave it.
    #[test]
    fn gamepad_triggers_move_the_throttle() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<InputBlock>()
            .init_resource::<ConsoleStick>()
            .insert_resource(crate::hotas::InputConfig::default())
            .insert_resource(crate::hotas::Hotas::empty())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_gamepad);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        let mut pull = |lt: f32, rt: f32| {
            let mut p = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            p.analog_mut().set(GamepadButton::LeftTrigger2, lt);
            p.analog_mut().set(GamepadButton::RightTrigger2, rt);
            app.insert_resource(FlightControls::default());
            app.update();
            let c = app.world().resource::<FlightControls>();
            assert_eq!(c.throttle_rate, c.collective_rate);
            c.throttle_rate
        };
        assert_eq!(pull(0.0, 1.0), 1.0);
        assert_eq!(pull(1.0, 0.0), -1.0);
        assert!((0.3..0.5).contains(&pull(0.0, 0.5)));
        assert_eq!(pull(0.05, 0.0), 0.0);
    }

    /// The radio's push-to-talk key works while the Ops screen or a menu blocks the flight's
    /// keys.
    #[test]
    fn talk_key_works_over_the_menus() {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .insert_resource(InputBlock(true))
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(crate::hotas::InputConfig::default())
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::CapsLock);
        app.update();
        assert!(app.world().resource::<FlightControls>().talk);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::CapsLock);
        app.update();
        assert!(!app.world().resource::<FlightControls>().talk);
    }

    /// The keypad slews the cursor (its diagonals both ways) through bindable actions: a key
    /// bound to one slews, and the keypad key it replaces no longer does.
    #[test]
    fn slew_keys_are_bindable() {
        use crate::hotas::{ButtonTarget, InputConfig};
        let mut config = InputConfig::default();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Numpad7);
        assert_eq!(key_slew(&config, &keys, true), Vec2::new(-1.0, 1.0));
        assert_eq!(key_slew(&config, &keys, false), Vec2::ZERO, "a diagonal");
        keys.press(KeyCode::Numpad6);
        assert_eq!(key_slew(&config, &keys, false), Vec2::X);
        config.bind_key(ButtonTarget::Action(Action::SlewLeft), Mods::None, KeyCode::KeyJ);
        config.bind_key(ButtonTarget::Action(Action::Brakes), Mods::None, KeyCode::Numpad6);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyJ);
        keys.press(KeyCode::Numpad6);
        assert_eq!(key_slew(&config, &keys, true), Vec2::NEG_X);
        keys.press(KeyCode::ShiftLeft);
        assert_eq!(key_slew(&config, &keys, true), Vec2::ZERO, "bound without Shift");
    }

    /// The view pan actions have no key by default; a key bound to one looks that way while
    /// held, with its modifier only.
    #[test]
    fn pan_keys_look() {
        use crate::hotas::{ButtonTarget, InputConfig};
        let mut config = InputConfig::default();
        assert!(config.keys.iter().all(|m| {
            !matches!(m.target, ButtonTarget::Action(a) if a.look_direction().is_some())
        }));
        config.bind_key(ButtonTarget::Action(Action::PanLeft), Mods::Shift, KeyCode::KeyJ);
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(config)
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
        app.update();
        assert_eq!(app.world().resource::<FlightControls>().look, Vec2::ZERO);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftLeft);
        app.update();
        assert_eq!(app.world().resource::<FlightControls>().look, Vec2::new(-1.0, 0.0));
    }

    fn mouse_app(config: crate::hotas::InputConfig) -> App {
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(config)
            .add_message::<ActionEvent>()
            .add_systems(Update, read_mouse);
        app
    }

    /// By default the right mouse button looks around and the left one clicks, pressed only on
    /// the first frame; rebound, the right button flares instead.
    #[test]
    fn mouse_buttons_are_bound() {
        use crate::hotas::{ButtonTarget, InputConfig, MouseInput};
        let mut app = mouse_app(InputConfig::default());
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        let c = app.world().resource::<FlightControls>();
        assert!(c.click && c.click_pressed && !c.mouse_look);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().clear();
        app.update();
        let c = app.world().resource::<FlightControls>();
        assert!(c.click && !c.click_pressed);

        let mut config = InputConfig::default();
        config.bind_mouse(ButtonTarget::Action(Action::Flare), MouseInput::Right);
        config.bind_mouse(ButtonTarget::Action(Action::MouseLook), MouseInput::Middle);
        assert_eq!(
            config.mouse_for(ButtonTarget::Action(Action::MouseLook)).collect::<Vec<_>>(),
            [MouseInput::Middle]
        );
        let mut app = mouse_app(config);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        app.update();
        assert!(!app.world().resource::<FlightControls>().mouse_look);
        let flares: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<ActionEvent>>()
            .drain()
            .map(|ActionEvent(a)| a)
            .collect();
        assert_eq!(flares, [Action::Flare]);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Middle);
        app.update();
        assert!(app.world().resource::<FlightControls>().mouse_look_pressed);
    }

    /// A key bound to mouse look holds it like the mouse button, also over the menus.
    #[test]
    fn mouse_look_key() {
        use crate::hotas::{ButtonTarget, InputConfig};
        let mut config = InputConfig::default();
        config.bind_key(ButtonTarget::Action(Action::MouseLook), Mods::None, KeyCode::KeyJ);
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .insert_resource(InputBlock(true))
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(config)
            .add_message::<ActionEvent>()
            .add_systems(Update, (read_keyboard, read_mouse).chain());
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
        app.update();
        let c = app.world().resource::<FlightControls>();
        assert!(c.mouse_look && c.mouse_look_pressed);
    }

    /// A mapping saved before the mouse buttons were bindable gets their defaults.
    #[test]
    fn old_mapping_gets_mouse_defaults() {
        let c: crate::hotas::InputConfig = serde_json::from_str(r#"{"version": 16}"#).unwrap();
        assert_eq!(c.mouse, crate::hotas::default_mouse_mappings());
        let saved = serde_json::to_string(&c).unwrap();
        let back: crate::hotas::InputConfig = serde_json::from_str(&saved).unwrap();
        assert_eq!(back.mouse, c.mouse);
    }

    /// The rudder keys are listed with the other stick keys, not at the end.
    #[test]
    fn yaw_actions_follow_roll() {
        let all = all_actions();
        let i = all.iter().position(|a| *a == Action::RollRight).unwrap();
        assert_eq!(all[i + 1..i + 3], [Action::YawLeft, Action::YawRight]);
        assert_eq!(all.iter().filter(|a| **a == Action::YawLeft).count(), 1);
    }

    /// Stick keys moved to the positions of ZQSD and AE on an AZERTY keyboard (KeyW, KeyA, KeyS,
    /// KeyD, KeyQ, KeyE) steer, and the arrows no longer do.
    #[test]
    fn rebound_stick_keys_steer() {
        use crate::hotas::{ButtonTarget, InputConfig};
        let mut config = InputConfig::default();
        for (action, key) in [
            (Action::PitchDown, KeyCode::KeyW),
            (Action::PitchUp, KeyCode::KeyS),
            (Action::RollLeft, KeyCode::KeyA),
            (Action::RollRight, KeyCode::KeyD),
            (Action::YawLeft, KeyCode::KeyQ),
            (Action::YawRight, KeyCode::KeyE),
        ] {
            config.keys.retain(|m| m.target != ButtonTarget::Action(action));
            config.bind_key(ButtonTarget::Action(action), Mods::None, key);
        }
        let mut app = App::new();
        app.init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<RadioCapture>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Real>>()
            .insert_resource(config)
            .add_message::<ActionEvent>()
            .add_systems(Update, read_keyboard);
        for (key, roll, pitch, yaw) in [
            (KeyCode::KeyA, -1.0, 0.0, 0.0),
            (KeyCode::KeyD, 1.0, 0.0, 0.0),
            (KeyCode::KeyW, 0.0, -1.0, 0.0),
            (KeyCode::KeyS, 0.0, 1.0, 0.0),
            (KeyCode::KeyQ, 0.0, 0.0, -1.0),
            (KeyCode::KeyE, 0.0, 0.0, 1.0),
            (KeyCode::ArrowLeft, 0.0, 0.0, 0.0),
        ] {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.update();
            let c = app.world().resource::<FlightControls>().clone();
            let sign = |v: f32| if v == 0.0 { 0.0 } else { v.signum() };
            assert_eq!(
                (sign(c.roll), sign(c.pitch), sign(c.yaw)),
                (roll, pitch, yaw),
                "{key:?}: {c:?}"
            );
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        }
    }
}
