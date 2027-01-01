//! Tooltips (desktop): with the mouse still over a cockpit control, display, instrument or
//! warning light, a box by the cursor names it, reads out what an instrument shows (updated
//! while the box is up), says what it does and which keys do the same.
//! It follows the view: whatever comes under the cursor while the head turns, unless something
//! in front hides it (`pick`). No tooltips when switched off (in-flight menu), outside the
//! cockpit views, while looking around (right button held), with the menu or the kneeboard over
//! the view.
//!
//! In VR the part is the control a fingertip touches, else one just ahead of the fingertip; the
//! box is drawn into an image shown on a small screen above the finger, facing the eye point,
//! drawn over the cockpit (readable where it goes into the panel).
//!
//! The texts are in `assets/i18n/*/tooltips.ftl`: the descriptions in the player's language,
//! the titles that are the cockpit's own labels (lamps, bezel and console buttons) in English.

use crate::cockpit3d::PanelKey;
use std::sync::LazyLock;

use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    TextureDimension, TextureFormat, TextureUsages,
};

use super::controls::Control;
use super::displays::{CanvasRole, ConsoleScreen, Face};
use super::layout::{ConsoleKey, Dial, Effect, Elem, PanelStyle};
use super::pick::{Picker, Pointed};
use super::{CockpitRoot, Hands};
use crate::camera::{View, ViewState};
use crate::hotas::{ButtonTarget, InputConfig};
use crate::input::{Action, key_label, qwerty_key_label};
use crate::mfd::{CamDir, LeftMfd, MfdCmd, MfdState, OsbFn, RightMfd, osb};
use crate::panel::{LAMPS, LampId, LedId, PanelParams};
use crate::settings::{AppState, Settings};
use stealth_i18n::t;

/// Seconds the mouse rests on a part before its tooltip shows.
const DELAY: f32 = 0.4;
/// A tooltip shown this recently: the next one shows at once (moving along the panel).
const LINGER: f32 = 0.3;
/// Longest tooltip line (characters): longer texts are wrapped here, not by the text layout
/// (which would size the box for one line).
const LINE_CHARS: usize = 46;

/// VR: the box's image (pixels; the box is drawn twice as large as on the desktop), the screen's
/// width (metres) and where the screen is from the fingertip (metres up and towards the eye).
const VR_IMAGE: UVec2 = UVec2::new(1024, 512);
const VR_SCALE: f32 = 2.0;
const VR_WIDTH: f32 = 0.26;
const VR_RAISE: f32 = 0.07;
const VR_TOWARDS_EYE: f32 = 0.04;

/// Tooltip of a cockpit part (the controls' come from their effect): its name, what it shows
/// now (instruments), what it does and the actions whose keys do the same.
#[derive(Component, Clone, Debug)]
pub struct Tip {
    title: String,
    readout: Option<Readout>,
    detail: String,
    actions: Vec<Action>,
}

impl Tip {
    pub fn new(title: impl Into<String>, detail: impl Into<String>, actions: &[Action]) -> Self {
        Self {
            title: title.into(),
            readout: None,
            detail: detail.into(),
            actions: actions.to_vec(),
        }
    }

    /// A lever's a right click hides (`levers::click_levers`): how, on a line of its own.
    fn hideable(self) -> Self {
        let how = t!("tip-hide-control");
        let detail = if self.detail.is_empty() {
            how.to_string()
        } else {
            format!("{}\n{how}", self.detail)
        };
        Self { detail, ..self }
    }

    /// With what a click does there on top of its detail, and that action's keys first.
    fn clicked(self, a: Action) -> Self {
        let does = crate::hotas::action_name(a);
        let actions = std::iter::once(a).chain(self.actions).collect();
        Self { detail: format!("{does}\n{}", self.detail), actions, ..self }
    }

    /// The tooltip reading out what the instrument shows.
    fn reading(self, readout: Readout) -> Self {
        Self { readout: Some(readout), ..self }
    }
}

/// An instrument whose tooltip reads out what it shows, as it shows it.
#[derive(Clone, Copy, Debug)]
enum Readout {
    Dial(Dial),
    Led(LedId),
    RadarBars,
    Attitude,
    Hsi,
    /// The nozzle lever's angle (`Aircraft::nozzle_lever`).
    Nozzles,
    /// What hangs on an A-6 station (1 to `intruder::STATIONS`).
    Station(u8),
}

/// What the instrument shows now (empty without an aircraft).
fn readout_text(readout: Readout, panel: &PanelParams) -> String {
    let Ok(a) = panel.aircraft.single() else { return String::new() };
    match readout {
        // The instruments with two values: knots and Mach; the left and the right engine.
        Readout::Dial(Dial::Mach) => format!(
            "{} kt, Mach {:.2}",
            panel.dial_value(Dial::Mach).round() as i32,
            panel.dial_aux(Dial::Mach)
        ),
        Readout::Dial(Dial::SpeedTapes) => format!(
            "{} kt, Mach {:.2}",
            panel.dial_value(Dial::SpeedTapes).round() as i32,
            panel.dial_aux(Dial::SpeedTapes)
        ),
        Readout::Dial(Dial::AltTapes) => format!(
            "{}, {}",
            dial_text(Dial::Altimeter, panel.dial_value(Dial::AltTapes)),
            dial_text(Dial::Vvi, panel.dial_aux(Dial::AltTapes))
        ),
        Readout::Dial(Dial::TapeFlow) => format!(
            "{} / {} lb/h",
            panel.dial_value(Dial::TapeFlow).round() as i32,
            panel.dial_aux(Dial::TapeFlow).round() as i32
        ),
        Readout::Dial(Dial::FuelQuantity) => dial_text(Dial::Fuel, a.fuel),
        // Where it is and where it is commanded or scans.
        Readout::Dial(dial @ (Dial::Sweep | Dial::AntennaEl)) => format!(
            "{} / {}",
            dial_text(dial, panel.dial_value(dial)),
            dial_text(dial, panel.dial_aux(dial))
        ),
        Readout::Dial(dial @ (Dial::TapeRpm | Dial::TapeEgt | Dial::TapeOil | Dial::Engines)) => {
            format!(
                "{} / {}",
                panel.dial_value(dial).round() as i32,
                dial_text(dial, panel.dial_aux(dial))
            )
        }
        Readout::Dial(dial) => dial_text(dial, panel.dial_value(dial)),
        Readout::Led(led) => match led {
            LedId::Chaff => panel.cm.chaff.to_string(),
            LedId::Flares => panel.cm.flares.to_string(),
            LedId::Decoys => panel.cm.decoys.to_string(),
            // The fuel in lbs, not divided by 10 as on the LEDs.
            LedId::Fuel => dial_text(Dial::Fuel, a.fuel),
            LedId::Thrust => format!("{} %", a.thrust.max(0.0).round() as i32),
        },
        Readout::Nozzles => t!("tip-nozzles", deg = nozzle_degrees(a.nozzle_lever)),
        Readout::Station(n) => station_text(panel.computer.stations.get(n as usize - 1).copied()),
        Readout::RadarBars => {
            let (emv, egr, ear) = panel.gauge_values();
            t!("tip-radar-bars-readout", emv = emv, egr = egr, ear = ear)
        }
        Readout::Attitude => {
            let (_, pitch, roll) = a.euler();
            let bank = roll.to_degrees().round() as i32;
            let bank = match bank {
                0 => t!("tip-wings-level").to_string(),
                1.. => t!("tip-bank-right", deg = bank),
                _ => t!("tip-bank-left", deg = -bank),
            };
            t!(
                "tip-attitude-readout",
                pitch = signed(pitch.to_degrees().round() as i32),
                bank = bank
            )
        }
        Readout::Hsi => {
            let Some((heading, bearing, dist)) = panel.hsi_values() else { return String::new() };
            let degrees = |rad: f32| rad.to_degrees().rem_euclid(360.0).round() as i32 % 360;
            let heading = t!("tip-heading", heading = format!("{:03}", degrees(heading)));
            match bearing.zip(dist) {
                Some((bearing, km)) => t!(
                    "tip-heading-waypoint",
                    heading = heading,
                    wp = panel.waypoints.current,
                    bearing = format!("{:03}", degrees(bearing)),
                    distance = km_text(km)
                ),
                None => heading,
            }
        }
    }
}

/// A needle instrument's value (`PanelParams::dial_value`) with its unit.
fn dial_text(dial: Dial, value: f32) -> String {
    let v = value.round() as i32;
    match dial {
        Dial::Airspeed => format!("{v} kt"),
        Dial::Altimeter => format!("{v} ft"),
        Dial::Aoa => format!("{value:.1}°"),
        Dial::Vvi => format!("{} ft/min", signed(v)),
        Dial::Rpm | Dial::EngRpm(_) | Dial::EngFan(_) | Dial::ApuRpm => format!("{v} %"),
        Dial::Ftit | Dial::EngTbt(_) | Dial::EngEgt(_) | Dial::ApuEgt => format!("{v} °C"),
        Dial::Oil | Dial::EngOil(_) => format!("{v} psi"),
        Dial::Nozzle | Dial::EngNozzle(_) => t!("tip-nozzle-open", value = v),
        Dial::Fuel => format!("{} lbs", v.max(0)),
        Dial::Clock => {
            let (h, m, s) = crate::mfd::hms(value);
            format!("{h:02}:{m:02}:{s:02}")
        }
        Dial::NozzleAngle => format!("{v}°"),
        Dial::Mach | Dial::TapeFlow | Dial::Slip | Dial::StbyAttitude | Dial::Adi => format!("{v}"),
        Dial::Hsi => format!("{v}°"),
        Dial::RadarAlt => format!("{v} ft"),
        Dial::GMeter => format!("{value:.1} g"),
        Dial::TurnSlip => format!("{value:+.1}°/s"),
        Dial::Climb => format!("{} ft/min", signed(v)),
        Dial::AoaUnits | Dial::AoaTape => format!("{value:.1}"),
        Dial::TapeRpm => format!("{v} %"),
        Dial::TapeEgt => format!("{v} °C"),
        Dial::TapeOil => format!("{v} psi"),
        Dial::Engines => format!("{v} %"),
        Dial::FuelQuantity => format!("{} lbs", v.max(0)),
        Dial::Sweep => format!("{v}°"),
        Dial::AntennaEl => format!("{}°", signed(v)),
        Dial::SpeedTapes => format!("{v} kt"),
        Dial::AltTapes => format!("{v} ft"),
        Dial::EngFlow(_) => format!("{v} lb/h"),
        Dial::Hydraulic(_) => format!("{v} psi"),
        Dial::CabinAlt => format!("{v} ft"),
    }
}

/// The nozzle angle (degrees, rounded) a nozzle lever position sets.
fn nozzle_degrees(lever: f32) -> i32 {
    (lever.clamp(0.0, 1.0) * super::levers::NOZZLE_TRAVEL_DEG).round() as i32
}

/// A value with its sign ("+5", "-5", "0").
fn signed(v: i32) -> String {
    if v == 0 { "0".to_string() } else { format!("{v:+}") }
}

/// A distance as the HSI shows it (tenths under 100 km).
fn km_text(km: f32) -> String {
    if km < 100.0 { format!("{km:.1} km") } else { format!("{km:.0} km") }
}

/// An action's name and what it does (in the player's language).
pub fn action_text(a: Action) -> (String, &'static str) {
    use Action::*;
    let id = match a {
        Gear => "tip-gear",
        Autopilot => "tip-autopilot",
        Hover => "tip-hover",
        BayDoors => "tip-bay-doors",
        Flaps => "tip-flaps",
        Brakes => "tip-brakes",
        Eject => "tip-eject",
        MasterCaution => "tip-master-caution",
        HudMode => "tip-hud-mode",
        BombMode => "tip-bomb-mode",
        HudDeclutter => "tip-hud-declutter",
        Maps => "tip-maps",
        Nvg => "tip-nvg",
        HudColour => "tip-hud-colour",
        HmdMode => "tip-hmd-mode",
        Ordnance => "tip-ordnance",
        Flir => "tip-flir",
        Ils => "tip-ils",
        MissionOrders => "tip-mission-orders",
        CamAhead => "tip-cam-ahead",
        CamRear => "tip-cam-rear",
        CamRight => "tip-cam-right",
        CamLeft => "tip-cam-left",
        DesignateTarget => "tip-designate-target",
        SelectTarget => "tip-select-target",
        NearestTarget => "tip-nearest-target",
        ClearTarget => "tip-clear-target",
        SelectWeapon => "tip-select-weapon",
        FireWeapon => "tip-fire-weapon",
        JettisonSelect => "tip-jettison-select",
        EmergencyJettison => "tip-emergency-jettison",
        Iff => "tip-iff",
        Flare => "tip-flare",
        Chaff => "tip-chaff",
        Decoy => "tip-decoy",
        Ecm => "tip-ecm",
        IrJammer => "tip-ir-jammer",
        SelectWaypoint => "tip-select-waypoint",
        ChangeWaypoint => "tip-change-waypoint",
        ResetWaypoint => "tip-reset-waypoint",
        LastWaypoint => "tip-last-waypoint",
        NextWaypoint => "tip-next-waypoint",
        Menu => "tip-menu",
        Volume => "tip-volume",
        Detail => "tip-detail",
        TimeAccel => "tip-time-accel",
        TimeNormal => "tip-time-normal",
        MapZoomIn => "tip-map-zoom-in",
        MapZoomOut => "tip-map-zoom-out",
        MapOrientation => "tip-map-orientation",
        LockCursor => "tip-lock-cursor",
        SwapSoi => "tip-swap-soi",
        Kneeboard => "tip-kneeboard",
        Chat => "tip-chat",
        Ptt => "tip-ptt",
        VoiceCommand => "tip-voice-command",
        RwrPriority => "tip-rwr-priority",
        RwrSeparate => "tip-rwr-separate",
        CameraZoomIn => "tip-camera-zoom-in",
        CameraZoomOut => "tip-camera-zoom-out",
        ViewZoomIn => "tip-view-zoom-in",
        ViewZoomOut => "tip-view-zoom-out",
        _ => return (crate::hotas::action_name(a), ""),
    };
    (t!(id).to_string(), desc(id))
}

/// The `.desc` of message `id`: what it does ("" if it has none).
fn desc(id: &str) -> &'static str {
    let attr = format!("{id}.desc");
    if stealth_i18n::exists(&attr) { t!(&attr) } else { "" }
}

/// A tip from message `id` (its value the title, its `.desc` the detail).
fn tip(id: &str, actions: &[Action]) -> Tip {
    Tip::new(t!(id), desc(id), actions)
}

/// The tooltip's title of a bezel button: its label, but for the classic cockpit's waypoint
/// editing buttons, which are arrows with no label to show.
fn osb_title(label: &str, f: OsbFn, style: PanelStyle) -> String {
    if style != PanelStyle::Classic {
        return label.to_string();
    }
    match f {
        OsbFn::Cmd(MfdCmd::WaypointNudge(0, 1)) => t!("tip-osb-waypoint-up").into(),
        OsbFn::Cmd(MfdCmd::WaypointNudge(0, ..=-1)) => t!("tip-osb-waypoint-down").into(),
        OsbFn::Cmd(MfdCmd::WaypointNudge(..=-1, _)) => t!("tip-osb-waypoint-left").into(),
        OsbFn::Cmd(MfdCmd::WaypointNudge(..)) => t!("tip-osb-waypoint-right").into(),
        OsbFn::Action(Action::ResetWaypoint) => t!("tip-reset-waypoint").into(),
        _ => label.to_string(),
    }
}

/// What a display command does.
fn cmd_text(c: MfdCmd) -> String {
    use crate::avionics::Format;
    t!(match c {
        MfdCmd::LeftPage(LeftMfd::Map) => "tip-cmd-map-page",
        MfdCmd::LeftPage(LeftMfd::Tac) => "tip-cmd-tac-page",
        MfdCmd::RightPage(RightMfd::Camera) => "tip-cmd-camera-page",
        MfdCmd::RightPage(RightMfd::Way) => "tip-cmd-way-page",
        MfdCmd::RightPage(RightMfd::Wpn) => "tip-cmd-wpn-page",
        MfdCmd::RightPage(RightMfd::Ord) => "tip-cmd-ord-page",
        MfdCmd::ZoomIn | MfdCmd::MapZoom(1..) => "tip-cmd-map-zoom-in",
        MfdCmd::ZoomOut | MfdCmd::MapZoom(..=0) => "tip-cmd-map-zoom-out",
        MfdCmd::ToggleOrient => "tip-cmd-orientation",
        MfdCmd::Flir => "tip-cmd-flir",
        MfdCmd::F117(command) => return command.tooltip(),
        MfdCmd::Cam(CamDir::Ahead) => "tip-cmd-cam-ahead",
        MfdCmd::Cam(CamDir::Right) => "tip-cmd-cam-right",
        MfdCmd::Cam(CamDir::Rear) => "tip-cmd-cam-rear",
        MfdCmd::Cam(CamDir::Left) => "tip-cmd-cam-left",
        MfdCmd::Ils => "tip-cmd-ils",
        MfdCmd::Row(..) => "tip-cmd-format-row",
        MfdCmd::Menu(_) => "tip-cmd-mpd-menu",
        MfdCmd::Prog(_) => "tip-cmd-mpd-prog",
        MfdCmd::Declutter => "tip-cmd-declutter",
        MfdCmd::Format(_, f) | MfdCmd::Assign(_, f) | MfdCmd::Page(_, f) => match f {
            Format::F117(page) => page.tooltip(),
            Format::Hsd => "tip-cmd-hsd",
            Format::Harm => "tip-cmd-harm",
            Format::Tgp => "tip-cmd-tgp",
            Format::Map => "tip-cmd-map",
            Format::Sms => "tip-cmd-sms",
            Format::Hsi => "tip-cmd-hsi",
            Format::Gm => "tip-cmd-gm",
            Format::Fcr => "tip-cmd-fcr",
            Format::Eng => "tip-cmd-eng",
            Format::Rcs => "tip-cmd-rcs",
            Format::Cgo => "tip-cmd-cgo",
            Format::Mad => "tip-cmd-mad",
            Format::Slam => "tip-cmd-slam",
            Format::Mav => "tip-cmd-mav",
            Format::Jam => "tip-cmd-jam",
            Format::Tf => "tip-cmd-tf",
            Format::Adi => "tip-cmd-adi",
            Format::Hud => "tip-cmd-hud-repeater",
            Format::Tews => "tip-cmd-tews",
            Format::Fuel => "tip-cmd-fuel",
            Format::Icaws => "tip-cmd-icaws",
            Format::Fcs => "tip-cmd-fcs",
            Format::Cni => "tip-cmd-cni",
        },
        MfdCmd::Jam(crate::jam_page::JamOsb::Pick(_)) => "tip-cmd-jam-pick",
        MfdCmd::Jam(crate::jam_page::JamOsb::Pod(_)) => "tip-cmd-jam-pod",
        MfdCmd::Jam(crate::jam_page::JamOsb::Ahead(_)) => "tip-cmd-jam-ahead",
        MfdCmd::Jam(crate::jam_page::JamOsb::Xmit) => "tip-cmd-jam-xmit",
        MfdCmd::Asw(crate::avionics::AswOsb::Mad) => "tip-cmd-mad-body",
        MfdCmd::Asw(crate::avionics::AswOsb::Mark) => "tip-cmd-mad-mark",
        MfdCmd::Asw(crate::avionics::AswOsb::Dip) => "tip-cmd-dip-sonar",
        MfdCmd::Asw(crate::avionics::AswOsb::Gain(_)) => "tip-cmd-mad-gain",
        MfdCmd::Soi(_) => "tip-cmd-soi",
        MfdCmd::SwapSoi => "tip-cmd-swap-soi",
        MfdCmd::HsdRange(1..) => "tip-cmd-hsd-range-up",
        MfdCmd::HsdRange(..=0) => "tip-cmd-hsd-range-down",
        MfdCmd::HsdCentre => "tip-cmd-hsd-centre",
        MfdCmd::GmRange(1..) => "tip-cmd-gm-range-up",
        MfdCmd::GmRange(..=0) => "tip-cmd-gm-range-down",
        MfdCmd::RadarStandby => "tip-cmd-gm-standby",
        MfdCmd::GmSar => "tip-cmd-gm-sar",
        MfdCmd::GmMoving => "tip-cmd-gm-moving",
        MfdCmd::FcrRange(1..) => "tip-cmd-fcr-range-up",
        MfdCmd::FcrRange(..=0) => "tip-cmd-fcr-range-down",
        MfdCmd::RcsRange(1..) => "tip-cmd-rcs-range-up",
        MfdCmd::RcsRange(..=0) => "tip-cmd-rcs-range-down",
        MfdCmd::FcrAz => "tip-cmd-fcr-azimuth",
        MfdCmd::FcrBars => "tip-cmd-fcr-bars",
        MfdCmd::FcrElevation(1..) => "tip-cmd-fcr-elevation-up",
        MfdCmd::FcrElevation(..=0) => "tip-cmd-fcr-elevation-down",
        MfdCmd::MapWay => "tip-cmd-map-way",
        MfdCmd::WaypointNudge(0, 1) => "tip-cmd-waypoint-up",
        MfdCmd::WaypointNudge(0, ..=-1) => "tip-cmd-waypoint-down",
        MfdCmd::WaypointNudge(..=-1, _) => "tip-cmd-waypoint-left",
        MfdCmd::WaypointNudge(..) => "tip-cmd-waypoint-right",
        MfdCmd::Sms(true) => "tip-cmd-sms-orders",
        MfdCmd::Jett => "tip-cmd-jett",
        MfdCmd::JettStation(_) => "tip-cmd-jett-station",
        MfdCmd::Iff => "tip-cmd-iff",
        MfdCmd::RcsView => "tip-cmd-rcs-view",
        MfdCmd::RcsFilter => "tip-cmd-rcs-filter",
        MfdCmd::Sms(false) => "tip-cmd-sms-weapons",
        MfdCmd::Ripple(1..) => "tip-cmd-ripple-up",
        MfdCmd::Ripple(..=0) => "tip-cmd-ripple-down",
        MfdCmd::RippleSpacing(1..) => "tip-cmd-ripple-spacing-up",
        MfdCmd::RippleSpacing(..=0) => "tip-cmd-ripple-spacing-down",
        MfdCmd::Burst(1..) => "tip-cmd-burst-up",
        MfdCmd::Burst(..=0) => "tip-cmd-burst-down",
        MfdCmd::HarmFilter => "tip-cmd-harm-filter",
        MfdCmd::CamZoom(1..) => "tip-cmd-cam-zoom-in",
        MfdCmd::CamZoom(..=0) => "tip-cmd-cam-zoom-out",
        MfdCmd::CamZoomCycle => "tip-cmd-cam-zoom-cycle",
        MfdCmd::MavFov(_) => "tip-cmd-mav-fov",
        MfdCmd::TgpSp => "tip-cmd-tgp-sp",
        MfdCmd::TgpSlave => "tip-cmd-tgp-slave",
        MfdCmd::TgpCz => "tip-cmd-tgp-cz",
        MfdCmd::Slam(crate::slam_page::SlamOsb::Channel(_)) => "tip-cmd-slam-channel",
        MfdCmd::Slam(crate::slam_page::SlamOsb::Flt) => "tip-cmd-slam-flt",
        MfdCmd::Slam(crate::slam_page::SlamOsb::Target) => "tip-cmd-slam-target",
        MfdCmd::Slam(crate::slam_page::SlamOsb::Seeker(1..)) => "tip-cmd-slam-seeker-up",
        MfdCmd::Slam(crate::slam_page::SlamOsb::Seeker(..=0)) => "tip-cmd-slam-seeker-down",
    })
    .to_string()
}

/// An air defence console button's title (its label, in English) and what it does.
fn console_text(k: ConsoleKey) -> (&'static str, &'static str) {
    let (title, id) = match k {
        ConsoleKey::Tracks => ("TRACKS", "tip-console-tracks"),
        ConsoleKey::Site => ("SITE", "tip-console-site"),
        ConsoleKey::Lock => ("LOCK", "tip-console-lock"),
        ConsoleKey::Drop => ("DROP", "tip-console-drop"),
        ConsoleKey::Guided => ("GUIDED", "tip-console-guided"),
        ConsoleKey::Semi => ("SEMI-ACTIVE", "tip-console-semi"),
        ConsoleKey::Fire => ("FIRE", "tip-console-fire"),
        ConsoleKey::Launcher(_) => ("LAUNCHER", "tip-console-launcher"),
        ConsoleKey::Refill(_) => ("RELOAD", "tip-console-refill"),
        ConsoleKey::Flir => ("FLIR", "tip-console-flir"),
        ConsoleKey::ZoomIn => ("ZOOM IN", "tip-console-zoom"),
        ConsoleKey::ZoomOut => ("ZOOM OUT", "tip-console-zoom"),
        ConsoleKey::RangeIn => ("RANGE -", "tip-console-range"),
        ConsoleKey::RangeOut => ("RANGE +", "tip-console-range"),
        ConsoleKey::Leave => ("LEAVE", "tip-console-leave"),
        // (`control_tip` tells the driver's from the gunner's.)
        ConsoleKey::Seat => ("SEAT", "tip-vehicle-driver"),
        ConsoleKey::Dve => ("DVE", "tip-vehicle-dve"),
        ConsoleKey::Radar => ("RADAR", "tip-console-radar"),
        ConsoleKey::Auto => ("AUTO", "tip-console-auto"),
        ConsoleKey::Manual => ("MANUAL", "tip-console-manual"),
        ConsoleKey::Track => ("TRACK", "tip-console-track"),
        ConsoleKey::Slave => ("SLAVE", "tip-console-slave"),
        ConsoleKey::View => ("FWD", "tip-console-view"),
        ConsoleKey::Gun(1) => ("40MM", "tip-console-gun"),
        ConsoleKey::Gun(_) => ("105MM", "tip-console-gun"),
        ConsoleKey::AswPage(0) => ("SONAR", "tip-console-asw-page"),
        ConsoleKey::AswPage(1) => ("WPN", "tip-console-asw-page"),
        ConsoleKey::AswPage(_) => ("MAP", "tip-console-asw-page"),
        ConsoleKey::Buoy(1) => ("DIFAR", "tip-console-buoy"),
        ConsoleKey::Buoy(2) => ("DICASS", "tip-console-buoy"),
        ConsoleKey::Buoy(_) => ("BT", "tip-console-buoy"),
        ConsoleKey::Ping => ("PING", "tip-console-ping"),
        ConsoleKey::Dip => ("DIP", "tip-console-dip"),
        ConsoleKey::Depth(1) => ("DEPTH-", "tip-console-depth"),
        ConsoleKey::Depth(_) => ("DEPTH+", "tip-console-depth"),
        ConsoleKey::Audio => ("AUDIO", "tip-console-audio"),
        ConsoleKey::Mad => ("MAD", "tip-console-mad"),
        ConsoleKey::Mark => ("MARK", "tip-console-mark"),
        ConsoleKey::Arm => ("ARM", "tip-console-arm"),
        ConsoleKey::Release => ("RELEASE", "tip-console-release"),
    };
    (title, t!(id))
}

/// What hangs on an A-6 station: its weapon and how many (weapon names stay English), the
/// centre line's pod, or nothing.
fn station_text(store: Option<Option<(i32, i32)>>) -> String {
    match store {
        Some(None) => "TRIM pod".to_string(),
        Some(Some((w, n))) if n > 0 => match crate::loadout::WEAPONS.get(w.max(0) as usize) {
            Some((name, _)) if w >= 0 => format!("{name} x{n}"),
            _ => t!("tip-a6-station-empty").to_string(),
        },
        _ => t!("tip-a6-station-empty").to_string(),
    }
}

/// A control's tooltip (bezel buttons: on the current page; None for a blank one).
fn control_tip(effect: Effect, mfd: &MfdState, style: PanelStyle) -> Option<Tip> {
    let (title, detail) = match effect {
        // A ground vehicle's: it drives.
        Effect::Action(Action::Autopilot) if style == PanelStyle::Humvee => {
            (action_text(Action::Autopilot).0, t!("tip-vehicle-autopilot").to_string())
        }
        // (The driver's button, the gunner's lever.)
        Effect::Console(ConsoleKey::Seat) => {
            let (title, id) = if mfd.car {
                ("GUNNER", "tip-vehicle-gunner")
            } else {
                ("DRIVER", "tip-vehicle-driver")
            };
            (title.to_string(), t!(id).to_string())
        }
        Effect::Action(a) => {
            let (title, detail) = action_text(a);
            (title, detail.to_string())
        }
        Effect::HudMode(m) => {
            let id = match m {
                0 => "tip-hud-nav",
                1 => "tip-hud-air",
                _ => "tip-hud-gnd",
            };
            (t!(id).to_string(), desc(id).to_string())
        }
        Effect::LeftPage(p) => (cmd_text(MfdCmd::LeftPage(p)), t!("tip-left-mfd").to_string()),
        Effect::CamCycle => (t!("tip-cam-cycle").to_string(), desc("tip-cam-cycle").to_string()),
        Effect::TimeToggle => {
            let (title, detail) = action_text(Action::TimeAccel);
            (title, detail.to_string())
        }
        Effect::Console(k) => {
            let (title, detail) = console_text(k);
            (title.to_string(), detail.to_string())
        }
        // An A-6 control: its legend (English, as on the panel) and what it does.
        Effect::Intruder(k) => panel_key_text(k),
        // An F-14 control: its legend (as on the panel; a lit button's with the panel's name
        // for it) and what it does.
        Effect::Tomcat(k) => (tomcat_title(k), t!(k.tip()).to_string()),
        // An F-4E control: its legend and what it does.
        Effect::Phantom(k) => phantom_title(k),
        // An F-15E up-front control's key: its legend and what it does.
        Effect::StrikeEagle(k) => {
            let legend = PanelKey::label(k).replace('\n', " ");
            let title = if legend.is_empty() { "UFC".to_string() } else { format!("UFC {legend}") };
            (title, t!(PanelKey::tip(k)).to_string())
        }
        // An F-16 ICP control: its legend and what it does.
        // (A knob that turns back: how, on a line of its own.)
        Effect::Viper(k) => {
            let legend = PanelKey::label(k).replace('\n', " ");
            let mut detail = t!(PanelKey::tip(k)).to_string();
            if k.back().is_some() {
                detail = format!("{detail}\n{}", t!("tip-knob-back"));
            }
            let panel = if k.left_console() || k.right_console() { "" } else { "ICP " };
            (format!("{panel}{legend}"), detail)
        }
        // A cold start switch: its legend and what it does (a three-position one: how it turns
        // back).
        Effect::Cold(k) => {
            let mut detail = t!(PanelKey::tip(k)).to_string();
            if k.back().is_some() {
                detail = format!("{detail}\n{}", t!("tip-knob-back"));
            }
            (PanelKey::label(k).replace('\n', " "), detail)
        }
        // A display command from a panel cap (the F-4E's scope modes): what it does.
        Effect::Mfd(c) => (cmd_text(c), String::new()),
        // The A-10C's clock buttons: the legend and what it does.
        // The F/A-18E's IFEI keys: the legend and what it does.
        Effect::Ifei(k) => (k.label().to_string(), t!(k.tip()).to_string()),
        // A Typhoon key: an MHDD's is the bezel button it presses now (a blank one its
        // number); one round the panel its legend and what it does.
        Effect::Typhoon(crate::typhoon::Key::Mhdd(side, k)) => {
            let pressed = crate::typhoon::keys::press(crate::typhoon::Key::Mhdd(side, k), mfd);
            if let Some(crate::typhoon::keys::Press::Osb(side, slot)) = pressed
                && let Some(tip) = control_tip(Effect::Osb(side, slot), mfd, style)
            {
                return Some(tip);
            }
            (format!("MHDD {}", k + 1), String::new())
        }
        Effect::Typhoon(k) => {
            let detail = k.action().map_or(String::new(), |a| {
                let (title, detail) = action_text(a);
                if detail.is_empty() { title } else { detail.to_string() }
            });
            (k.label(), detail)
        }
        Effect::A10Clock(k) => {
            let id = match k {
                crate::warthog::ClockKey::Sel => "tip-a10-clock-sel",
                crate::warthog::ClockKey::Ctrl => "tip-a10-clock-ctrl",
            };
            (k.label().to_string(), t!(id).to_string())
        }
        Effect::Osb(side, slot) => {
            let (label, f, _) = osb(side, slot, mfd)?;
            // An unassigned bottom button (modern avionics): it opens the format menu.
            if label.is_empty() && matches!(f, OsbFn::Cmd(MfdCmd::Row(..))) {
                return Some(Tip {
                    title: t!("tip-osb-unassigned").to_string(),
                    readout: None,
                    detail: t!("tip-cmd-format-blank").to_string(),
                    actions: Vec::new(),
                });
            }
            let detail = match f {
                OsbFn::Cmd(c) => cmd_text(c),
                OsbFn::Action(a) => {
                    let (title, detail) = action_text(a);
                    if detail.is_empty() { title } else { format!("{title}: {detail}") }
                }
                // The readouts: the HSD's and the ground map's range between their RNG- and
                // RNG+ buttons.
                OsbFn::Readout if mfd.av.format(side) == crate::avionics::Format::Gm => {
                    t!("tip-gm-range").to_string()
                }
                OsbFn::Readout if mfd.av.format(side) == crate::avionics::Format::Fcr => {
                    t!(match slot {
                        1 => "tip-fcr-mode",
                        16 => "tip-fcr-elevation",
                        _ => "tip-fcr-range",
                    })
                    .to_string()
                }
                OsbFn::Readout => t!("tip-hsd-range").to_string(),
            };
            (osb_title(label, f, style), detail)
        }
    };
    // The key a script `press=` names; both time keys; none for the camera cycle (one key per
    // direction).
    let actions = match effect {
        Effect::TimeToggle => vec![Action::TimeAccel, Action::TimeNormal],
        Effect::CamCycle => Vec::new(),
        _ => effect.action(mfd).into_iter().collect(),
    };
    // An A-6 station switch reads out what hangs on its station.
    let readout = match effect {
        Effect::Intruder(crate::intruder::Key::Station(n)) => Some(Readout::Station(n)),
        _ => None,
    };
    Some(Tip { title, readout, detail, actions })
}

/// A panel control's legend (as on the panel) and what it does.
fn panel_key_text<K: super::controls::PanelKey>(k: K) -> (String, String) {
    (k.label().replace('\n', " "), t!(k.tip()).to_string())
}

/// An F-4E control's tooltip: its legend (a station button's with STATION), what it does.
fn phantom_title(k: crate::phantom::Key) -> (String, String) {
    use crate::phantom::Key;
    let legend = k.label().replace('\n', " ");
    let title = match k {
        Key::Station(_) => format!("STATION {legend}"),
        Key::SightMode => "SIGHT MODE".to_string(),
        Key::DscgMode => "DSCG MODE".to_string(),
        Key::Contrast | Key::CursorRange | Key::CursorOffset | Key::Brightness => {
            format!("DSCG {legend}")
        }
        _ => legend,
    };
    (title, t!(k.tip()).to_string())
}

/// An F-14 control's tooltip title: its legend; the lit buttons whose legend is their state
/// (ON, HIGH) and the knobs named by the panel with the panel's name for them.
fn tomcat_title(k: crate::tomcat::Key) -> String {
    use crate::tomcat::{Key, RioKnob};
    let name = match k {
        Key::GunRate => "GUN RATE",
        Key::SwCool => "SW COOL",
        Key::MslPrep => "MSL PREP",
        Key::MslMode => "MSL MODE",
        Key::Knob(RioKnob::PdClear) => "PD THRLD CLEAR",
        Key::Knob(RioKnob::PdClutter) => "PD THRLD CLUTTER",
        Key::Steer(_) => return format!("MODE {}", k.label().replace('\n', " ")),
        Key::SteerCmd(_) => return format!("STEER CMD {}", k.label().replace('\n', " ")),
        Key::DddRange(_) => return format!("RANGE {}", k.label()),
        Key::Wcs(_) => return format!("WCS {}", k.label().replace('\n', " ")),
        Key::LtsMode(_) | Key::LtsOper => {
            return format!("LANTIRN {}", k.label().replace('\n', " "));
        }
        _ => return k.label().replace('\n', " "),
    };
    name.to_string()
}

/// The tooltip of an instrument atlas face that is not a button (None: a plain label).
pub(super) fn face_tip(face: Face) -> Option<Tip> {
    let Face::Item(elem) = face else {
        return matches!(face, Face::LedBars).then(radar_bars);
    };
    // The F-15E back seat's legends the game doesn't light.
    if let (Elem::Label(text, ..), Some(id)) = (elem, super::f15e_wso_layout::tip_of(elem)) {
        return Some(Tip::new(text.replace('\n', " "), t!(id), &[]));
    }
    let (title, detail): (String, &str) = match elem {
        Elem::Lamp(id, label) => {
            let lamp = match id {
                LampId::Stall => "tip-lamp-stall",
                LampId::Trak => "tip-lamp-trak",
                LampId::Ir => "tip-lamp-ir",
                LampId::Rad => "tip-lamp-rad",
                LampId::Fire => "tip-lamp-fire",
                LampId::Eng => "tip-lamp-eng",
                LampId::Fc => "tip-lamp-fc",
                LampId::Jam => "tip-lamp-jam",
                LampId::Av => "tip-lamp-av",
                LampId::Fuel => "tip-lamp-fuel",
                LampId::Bd => "tip-lamp-bd",
                LampId::ChaffAct => "tip-lamp-chaff-act",
                LampId::FlareAct => "tip-lamp-flare-act",
                LampId::DecoyAct => "tip-lamp-decoy-act",
                LampId::EmvWarn => "tip-lamp-emv-warn",
                LampId::LowFuel => "tip-lamp-low-fuel",
                _ => return None,
            };
            // The lamp's label (English, as on the panel), but for the unlabelled lights.
            let (title, detail) = match id {
                LampId::ChaffAct | LampId::FlareAct | LampId::DecoyAct | LampId::EmvWarn => {
                    (t!(lamp), desc(lamp))
                }
                _ => (label.unwrap_or(LAMPS[id as usize].1), t!(lamp)),
            };
            (title.replace('\n', " "), detail)
        }
        Elem::Led(led) => {
            let id = match led {
                LedId::Chaff => "tip-led-chaff",
                LedId::Flares => "tip-led-flares",
                LedId::Decoys => "tip-led-decoys",
                LedId::Fuel => "tip-led-fuel",
                LedId::Thrust => "tip-led-thrust",
            };
            return Some(tip(id, &[]).reading(Readout::Led(led)));
        }
        Elem::Gauge => return Some(radar_bars()),
        Elem::GearLights => (t!("tip-gear-lights").into(), desc("tip-gear-lights")),
        Elem::Dial(dial) => {
            let id = match dial {
                Dial::Airspeed => "tip-dial-airspeed",
                Dial::Altimeter => "tip-dial-altimeter",
                Dial::Aoa => "tip-dial-aoa",
                Dial::Vvi => "tip-dial-vvi",
                Dial::Rpm | Dial::EngRpm(_) | Dial::EngFan(_) | Dial::ApuRpm => "tip-dial-rpm",
                Dial::EngTbt(_) | Dial::EngEgt(_) | Dial::ApuEgt => "tip-dial-egt",
                Dial::EngFlow(_) => "tip-dial-fuel-flow",
                Dial::Ftit => "tip-dial-ftit",
                Dial::Oil | Dial::EngOil(_) => "tip-dial-oil",
                Dial::Nozzle | Dial::EngNozzle(_) => "tip-dial-nozzle",
                Dial::Fuel => "tip-dial-fuel",
                Dial::Clock => "tip-dial-clock",
                Dial::NozzleAngle => "tip-dial-nozzle-angle",
                Dial::Mach => "tip-dial-airspeed",
                Dial::RadarAlt => "tip-dial-radar-alt",
                Dial::GMeter => "tip-dial-g",
                Dial::TurnSlip | Dial::Slip => "tip-dial-turn-slip",
                Dial::Climb => "tip-dial-vvi",
                Dial::AoaUnits | Dial::AoaTape => "tip-dial-aoa",
                Dial::TapeRpm => "tip-dial-rpm",
                Dial::TapeEgt => "tip-dial-egt",
                Dial::TapeFlow => "tip-dial-fuel-flow",
                Dial::TapeOil => "tip-dial-oil",
                Dial::Engines => "tip-dial-rpm",
                Dial::FuelQuantity => "tip-dial-fuel",
                Dial::Sweep => "tip-dial-sweep",
                Dial::AntennaEl => "tip-dial-antenna",
                Dial::SpeedTapes => "tip-dial-airspeed",
                Dial::AltTapes => "tip-dial-altimeter",
                Dial::StbyAttitude | Dial::Adi => "tip-display-adi",
                Dial::Hsi => "tip-display-hsi",
                Dial::Hydraulic(_) => "tip-f15-hyd",
                Dial::CabinAlt => "tip-f15-cabin-alt",
            };
            // The balls show no number.
            if matches!(dial, Dial::Slip | Dial::StbyAttitude | Dial::Adi | Dial::Hsi) {
                return Some(tip(id, &[]));
            }
            return Some(tip(id, &[]).reading(Readout::Dial(dial)));
        }
        // The A-6's lights and counters: the legend (English, as on the panel) and what they
        // show. (Its controls are buttons: `control_tip`.)
        Elem::Light(light) => (light.label().replace('\n', " "), t!(light.tip())),
        Elem::Readout(r) => (r.label().to_string(), t!(r.tip())),
        // The F-14's lights and counters.
        Elem::TomcatLight(light) => (light.label().replace('\n', " "), t!(light.tip())),
        Elem::TomcatReadout(r) => (r.label().to_string(), t!(r.tip())),
        // The F-4E's lights and counters (some without a tooltip).
        Elem::PhantomLight(light) => (light.label().replace('\n', ""), t!(light.tip()?)),
        Elem::PhantomReadout(r) => (r.label().to_string(), t!(r.tip()?)),
        Elem::Phantom(..)
        | Elem::PhantomPlate(..)
        | Elem::ViperPlate(..)
        | Elem::ViperLight(..)
        | Elem::ColdPlate(..)
        | Elem::ColdLight(..) => return None,
        // The A-10C's clock (the time of day), the countermeasures set control's windows and
        // the UHF repeater: the legend and what they show.
        // The F-15E's engine monitor display.
        Elem::StrikeEagle(crate::strike_eagle::Face::Emd) => ("EMD".to_string(), t!("tip-f15-emd")),
        // The F/A-18E's integrated fuel/engine indicator's windows.
        Elem::Ifei(face) => {
            let id = match face {
                crate::ifei::Face::Engine => "tip-f15-emd",
                crate::ifei::Face::Fuel => "tip-ifei-fuel",
                crate::ifei::Face::Time => "tip-ifei-time",
            };
            (face.label().to_string(), t!(id))
        }
        Elem::Dagr => ("AN/PSN-13 DAGR".to_string(), t!("tip-vehicle-gps")),
        Elem::A10(crate::warthog::Face::Clock) => {
            return Some(tip("tip-dial-clock", &[]).reading(Readout::Dial(Dial::Clock)));
        }
        Elem::A10(face) => {
            let id = match face {
                crate::warthog::Face::Jmr => "tip-a10-jmr",
                crate::warthog::Face::Mws => "tip-a10-mws",
                crate::warthog::Face::ChaffFlare => "tip-a10-chaff-flare",
                _ => "tip-a10-uhf",
            };
            (face.label().to_string(), t!(id))
        }
        Elem::Label(..)
        | Elem::SoftKey(..)
        | Elem::Arrow(..)
        | Elem::Hazard
        | Elem::Control(..)
        | Elem::Tomcat(..)
        | Elem::Typhoon(..) => {
            return None;
        }
    };
    Some(Tip::new(title, detail, &[]))
}

fn radar_bars() -> Tip {
    tip("tip-radar-bars", &[]).reading(Readout::RadarBars)
}

/// The tooltip of a live display (None: the HUD and the atlases).
pub(super) fn display_tip(role: CanvasRole, style: PanelStyle) -> Option<Tip> {
    let rafale = style == PanelStyle::Rafale;
    let id = match role {
        // The Rafale's lateral displays, head-level display, touch menu, autopilot display and
        // fuel display.
        CanvasRole::Left if rafale => "tip-display-lateral-left",
        CanvasRole::Right if rafale => "tip-display-lateral-right",
        CanvasRole::Third if rafale => "tip-display-hld",
        CanvasRole::Lmpd if rafale => "tip-display-touch-menu",
        CanvasRole::Rmpd if rafale => "tip-display-autopilot",
        CanvasRole::Aux => "tip-display-fuel",
        CanvasRole::Left if style == PanelStyle::Humvee => "tip-display-vehicle",
        CanvasRole::Left => "tip-display-left",
        CanvasRole::Right if style == PanelStyle::Modern => "tip-display-centre",
        CanvasRole::Right if style == PanelStyle::F22 => "tip-display-centre-mfd",
        CanvasRole::Right => "tip-display-right",
        CanvasRole::Third => "tip-display-third",
        CanvasRole::Fourth => "tip-display-fourth",
        CanvasRole::Adi => "tip-display-adi",
        CanvasRole::Approach => "tip-display-approach",
        CanvasRole::Rwr => "tip-display-rwr",
        CanvasRole::Tfr => "tip-display-tfr",
        CanvasRole::Hsi => "tip-display-hsi",
        CanvasRole::Ded if matches!(style, PanelStyle::Rah66 | PanelStyle::Rah66Cpg) => {
            "tip-display-scratchpad"
        }
        CanvasRole::Ded => "tip-display-ded",
        CanvasRole::Lmpd => "tip-display-lmpd",
        CanvasRole::Rmpd if style == PanelStyle::Ch47 => "tip-display-rmpd-ch47",
        CanvasRole::Rmpd => "tip-display-rmpd",
        CanvasRole::Vdi => "tip-display-vdi",
        CanvasRole::Phd => "tip-display-phd",
        CanvasRole::Dvri => "tip-display-dvri",
        CanvasRole::Sensor => "tip-display-sensor",
        CanvasRole::F14Vdi => "tip-display-vdi",
        CanvasRole::F14Hsd => "tip-display-hsd",
        CanvasRole::Ddd => "tip-display-ddd",
        CanvasRole::Tid => "tip-display-tid",
        CanvasRole::Ecmd => "tip-display-ecmd",
        CanvasRole::Pcd => "tip-display-pcd",
        CanvasRole::Console(ConsoleScreen::Scope) => "tip-display-scope",
        CanvasRole::Console(ConsoleScreen::Board) => "tip-display-board",
        CanvasRole::Console(ConsoleScreen::Eo) => "tip-display-eo",
        CanvasRole::Console(ConsoleScreen::Info) => "tip-display-info",
        CanvasRole::Console(ConsoleScreen::Feed) => "tip-display-feed",
        CanvasRole::Console(ConsoleScreen::Map) => "tip-display-map",
        CanvasRole::Console(ConsoleScreen::Asw) => "tip-display-asw",
        CanvasRole::Atlas | CanvasRole::Glow | CanvasRole::Hud => return None,
    };
    let tip = tip(id, &[]);
    Some(match role {
        CanvasRole::Adi => tip.reading(Readout::Attitude),
        CanvasRole::Hsi => tip.reading(Readout::Hsi),
        _ => tip,
    })
}

pub(super) fn stick_tip() -> Tip {
    use Action::*;
    tip("tip-stick", &[PitchDown, PitchUp, RollLeft, RollRight]).hideable()
}

/// The air defence console's hand controller (`station`).
pub(super) fn console_stick_tip() -> Tip {
    use Action::*;
    tip("tip-console-stick", &[PitchDown, PitchUp, RollLeft, RollRight, FireWeapon])
}

/// A gunner's cockpit's stick (the A-6's slew stick, the AH-64's and OH-58D's gunner's): it
/// slews the pod.
pub(super) fn slew_stick_tip() -> Tip {
    use Action::*;
    tip("tip-slew-stick", &[PitchDown, PitchUp, RollLeft, RollRight]).hideable()
}

pub(super) fn throttle_tip() -> Tip {
    use Action::*;
    tip("tip-throttle", &[ThrottleUp, ThrottleDown, ThrottleMax, ThrottleIdle]).hideable()
}

/// A V/STOL type's nozzle lever (the AV-8B's, inboard of the throttle).
pub(super) fn nozzle_tip() -> Tip {
    tip("tip-nozzle-lever", &[]).reading(Readout::Nozzles)
}

/// The tooltips' font: egui's Hack (as the menus), which has the accented letters of the
/// keyboard layouts (Bevy's built-in font only has ASCII: "é" would show as a box).
const FONT: &[u8] = epaint_default_fonts::HACK_REGULAR;

/// Whether the tooltip font draws every character of `s`.
fn drawable(s: &str) -> bool {
    static FACE: LazyLock<Option<ttf_parser::Face<'static>>> =
        LazyLock::new(|| ttf_parser::Face::parse(FONT, 0).ok());
    FACE.as_ref().is_some_and(|f| s.chars().all(|c| f.glyph_index(c).is_some()))
}

/// The keys bound to the actions: "Key: 9", "Keys: Shift+Z, Shift+X", and "Keys: Up/Z, Down/S"
/// when an action has several keys (those of one action joined by "/", the actions' by ", "). A
/// key whose label on the layout the font can't draw (a non-Latin layout) is named as on a US
/// keyboard.
fn keys_text(actions: &[Action], input: &InputConfig) -> String {
    let groups = actions.iter().map(|&a| {
        input
            .keys_for(ButtonTarget::Action(a))
            .map(|m| {
                let k = key_label(m.mods, m.key);
                if drawable(&k) { k } else { qwerty_key_label(m.mods, m.key) }
            })
            .collect()
    });
    join_keys(groups)
}

/// The keys of each action as text (see `keys_text`); a key already shown is not repeated.
fn join_keys(groups: impl IntoIterator<Item = Vec<String>>) -> String {
    let mut seen: Vec<String> = Vec::new();
    let mut shown: Vec<String> = Vec::new();
    for group in groups {
        let start = seen.len();
        for k in group {
            if !seen.contains(&k) {
                seen.push(k);
            }
        }
        if seen.len() > start {
            shown.push(seen[start..].join("/"));
        }
    }
    match seen.as_slice() {
        [] => String::new(),
        [key] => t!("tip-key", key = key.as_str()),
        _ => t!("tip-keys", keys = shown.join(", ")),
    }
}

/// The text broken into lines of at most `LINE_CHARS` (at spaces; a longer word on its own),
/// its own line breaks kept.
fn wrap(text: &str) -> String {
    text.split('\n').map(wrap_line).collect::<Vec<_>>().join("\n")
}

fn wrap_line(text: &str) -> String {
    let mut out = String::new();
    let mut len = 0;
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let n = word.chars().count();
        if len > 0 && len + 1 + n > LINE_CHARS {
            out.push('\n');
            len = 0;
        } else if len > 0 {
            out.push(' ');
            len += 1;
        }
        out.push_str(word);
        len += n;
    }
    out
}

/// The tooltip box (title, readout, detail and keys lines).
#[derive(Component)]
pub(super) struct TipBox;

#[derive(Component)]
pub(super) struct TipLine(usize);

/// VR: the camera drawing the box into its image.
#[derive(Component)]
pub(super) struct TipCamera;

/// VR: the screen showing the box's image (a child of the cockpit root).
#[derive(Component)]
pub(super) struct TipScreen;

/// VR: the screen's material, drawn over whatever is in front of it.
pub(crate) type TipScreenMaterial = ExtendedMaterial<StandardMaterial, OnTop>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub(crate) struct OnTop {}

impl MaterialExtension for OnTop {
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_compare = Some(CompareFunction::Always);
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

/// VR: the screen's mesh and material (the screen goes with the cockpit when it is rebuilt).
#[derive(Resource)]
pub(super) struct TipScreenLook {
    mesh: Handle<Mesh>,
    material: Handle<TipScreenMaterial>,
}

/// VR: the fingertip (cockpit frame) whose part's tooltip shows.
#[derive(Resource, Default)]
pub(super) struct TipAnchor(Option<Vec3>);

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_box(
    mut commands: Commands,
    settings: Res<Settings>,
    ui_font: Res<crate::i18n::UiFont>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<TipScreenMaterial>>,
) {
    let font = ui_font.handle();
    let k = if settings.vr { VR_SCALE } else { 1.0 };
    let line = |i: usize, size: f32, color: Color| {
        (
            TipLine(i),
            Text::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: bevy::text::FontSize::Px(size * k),
                ..default()
            },
            TextColor(color),
            TextLayout::no_wrap(),
            Node::default(),
        )
    };
    let tip_box = commands
        .spawn((
            TipBox,
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                row_gap: px(2.0 * k),
                padding: UiRect::axes(px(8.0 * k), px(5.0 * k)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.04, 0.88)),
            Outline::new(px(k), Val::ZERO, Color::srgba(1.0, 0.85, 0.3, 0.5)),
            GlobalZIndex(10),
            Visibility::Hidden,
            DespawnOnExit(AppState::Flight),
            children![
                line(0, 17.0, Color::srgb(1.0, 0.85, 0.3)),
                line(1, 15.0, Color::srgb(0.6, 0.95, 0.65)),
                line(2, 14.0, Color::srgb(0.85, 0.87, 0.9)),
                line(3, 13.0, Color::srgb(0.55, 0.6, 0.65)),
            ],
        ))
        .id();
    if !settings.vr {
        return;
    }
    // VR: the box is drawn into an image (only while it shows) for the screen by the finger.
    let mut image = Image::new_fill(
        Extent3d { width: VR_IMAGE.x, height: VR_IMAGE.y, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    let image = images.add(image);
    let camera = commands
        .spawn((
            TipCamera,
            Camera2d,
            Camera { order: -2, is_active: false, clear_color: Color::NONE.into(), ..default() },
            RenderTarget::Image(image.clone().into()),
            RenderLayers::none(),
            DespawnOnExit(AppState::Flight),
        ))
        .id();
    commands.entity(tip_box).insert(UiTargetCamera(camera));
    let size = Vec2::new(VR_WIDTH, VR_WIDTH * VR_IMAGE.y as f32 / VR_IMAGE.x as f32);
    commands.insert_resource(TipScreenLook {
        mesh: meshes.add(Rectangle::from_size(size)),
        material: materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color_texture: Some(image),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                fog_enabled: false,
                ..default()
            },
            extension: OnTop {},
        }),
    });
}

pub(super) struct Hover {
    pointed: Option<Pointed>,
    /// Seconds on the same part.
    resting: f32,
    /// Seconds since a tooltip was up.
    since_shown: f32,
    /// The language the lines' font was set for.
    font_for: Option<stealth_i18n::Language>,
}

impl Default for Hover {
    fn default() -> Self {
        Self { pointed: None, resting: 0.0, since_shown: f32::INFINITY, font_for: None }
    }
}

/// Shows the tooltip of the part under the cursor.
#[allow(clippy::too_many_arguments)]
pub(super) fn hover(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    view: Res<ViewState>,
    menu: Res<crate::flight_menu::FlightMenu>,
    hide: Option<Res<crate::camera::HideOwnAircraft>>,
    kneeboard: Option<Res<crate::kneeboard::Kneeboard>>,
    pointer: Res<crate::input::FlightControls>,
    mut picker: Picker,
    controls: Query<(Entity, &Control, &Transform), Without<super::controls::Unused>>,
    tips: Query<&Tip>,
    panel: PanelParams,
    input: Res<InputConfig>,
    mut state: Local<Hover>,
    (hands, mut anchor, root, ui_font, throttle): (
        Res<Hands>,
        ResMut<TipAnchor>,
        Query<&CockpitRoot>,
        Res<crate::i18n::UiFont>,
        super::levers::ThrottleClick,
    ),
    mut boxes: Query<(&mut Node, &mut Visibility, &ComputedNode), With<TipBox>>,
    mut lines: Query<(&TipLine, &mut Text, &mut Node, &mut TextFont), Without<TipBox>>,
) {
    let dt = time.delta_secs();
    let cockpit_view =
        matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);
    let pressing = if settings.vr {
        hands.hands.iter().any(|h| h.trigger > 0.7)
    } else {
        kneeboard.is_some_and(|k| k.overlay_shown())
            || pointer.mouse_look
            || pointer.click
            || pointer.mouse_flies
    };
    let active =
        settings.tooltips && cockpit_view && !menu.open && !hide.is_some_and(|h| h.0) && !pressing;
    let all: Vec<_> = if active { controls.iter().collect() } else { Vec::new() };
    let (pointed, ray, finger) = if !active {
        (None, None, None)
    } else if settings.vr {
        finger_pointed(&hands, &mut picker, &all)
            .map_or((None, None, None), |(p, ray, finger)| (Some(p), Some(ray), Some(finger)))
    } else {
        let ray = picker.cursor_ray();
        (ray.and_then(|ray| picker.pick(ray, &all, |_| true)), ray, None)
    };
    if pointer.click_pressed {
        // A click puts the tooltip away until the mouse rests again.
        state.since_shown = f32::INFINITY;
    }
    if pointed == state.pointed {
        state.resting += dt;
    } else {
        state.pointed = pointed;
        state.resting = 0.0;
    }
    let style = root.single().map_or(PanelStyle::Classic, |r| r.0);
    let tip = pointed.and_then(|p| match p {
        Pointed::Control(e) => {
            controls.get(e).ok().and_then(|(_, c, _)| control_tip(c.effect, &panel.mfd, style))
        }
        Pointed::Tip(e) => {
            let tip = tips.get(e).ok().cloned();
            match ray.and_then(|ray| throttle.action(&picker, e, ray)) {
                // The throttle: what a click there does, and its key.
                Some(a) => tip.map(|t| t.clicked(a)),
                None => tip,
            }
        }
    });
    let show = tip.is_some() && (state.resting >= DELAY || state.since_shown < LINGER);
    state.since_shown = if show { 0.0 } else { state.since_shown + dt };
    anchor.0 = finger.filter(|_| show);

    let Ok((mut node, mut vis, computed)) = boxes.single_mut() else { return };
    vis.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    let (Some(tip), true) = (tip, show) else { return };
    let readout = tip.readout.map_or(String::new(), |r| readout_text(r, &panel));
    let texts = [
        wrap(&tip.title),
        wrap(&readout),
        wrap(&tip.detail),
        wrap(&keys_text(&tip.actions, &input)),
    ];
    let language = stealth_i18n::language();
    let new_font = state.font_for != Some(language);
    state.font_for = Some(language);
    for (TipLine(i), mut text, mut line, mut text_font) in &mut lines {
        if new_font {
            text_font.font = ui_font.handle().into();
        }
        let s = &texts[*i];
        if text.0 != *s {
            text.0.clone_from(s);
        }
        let display = if s.is_empty() { Display::None } else { Display::Flex };
        if line.display != display {
            line.display = display;
        }
    }
    let size = computed.size() * computed.inverse_scale_factor();
    let (x, y) = if settings.vr {
        // In the middle of the image, so in the middle of the screen.
        ((VR_IMAGE.as_vec2() - size) / 2.0).max(Vec2::ZERO).into()
    } else {
        // By the cursor, inside the window (above the cursor near the bottom).
        let (Some(cursor), Some(window)) = (picker.cursor(), picker.window_size()) else { return };
        let x = (cursor.x + 14.0).min(window.x - size.x - 4.0).max(4.0);
        let below = cursor.y + 22.0;
        let y = if below + size.y > window.y - 4.0 { cursor.y - size.y - 8.0 } else { below };
        (x, y.max(4.0))
    };
    if node.left != px(x) || node.top != px(y) {
        node.left = px(x);
        node.top = px(y);
    }
}

/// VR: what a fingertip points at, along which ray (a part's), and the fingertip: the control it touches, else the part
/// just ahead of it (along the controller from the grip to the fingertip). Not while the hand
/// holds a lever or the kneeboard.
fn finger_pointed(
    hands: &Hands,
    picker: &mut Picker,
    controls: &[(Entity, &Control, &Transform)],
) -> Option<(Pointed, Ray3d, Vec3)> {
    let mut free = hands.hands.iter().filter(|h| h.active && !h.lever && !h.carrying);
    if let Some(&(e, ..)) = controls.iter().find(|(_, c, _)| c.touched())
        && let Some(hand) = free.clone().find(|h| h.touching)
    {
        let ray = Ray3d::new(hand.finger, Dir3::NEG_Z);
        return Some((Pointed::Control(e), ray, hand.finger));
    }
    free.find_map(|hand| {
        // Controls are pointed at by touching them only.
        match picker.fingertip(hand, controls)? {
            (p @ Pointed::Tip(_), ray) => Some((p, ray, hand.finger)),
            (Pointed::Control(_), _) => None,
        }
    })
}

/// VR: the screen above the fingertip, facing the eye point (the cockpit's origin), drawn while
/// the tooltip shows.
pub(super) fn place_screen(
    mut commands: Commands,
    anchor: Res<TipAnchor>,
    look: Option<Res<TipScreenLook>>,
    roots: Query<Entity, With<CockpitRoot>>,
    mut screens: Query<(Entity, &ChildOf, &mut Transform, &mut Visibility), With<TipScreen>>,
    mut cams: Query<&mut Camera, With<TipCamera>>,
) {
    let Some(look) = look else { return };
    let Ok(root) = roots.single() else { return };
    if let Ok(mut cam) = cams.single_mut()
        && cam.is_active != anchor.0.is_some()
    {
        cam.is_active = anchor.0.is_some();
    }
    let Some(finger) = anchor.0 else {
        for (.., mut vis) in &mut screens {
            vis.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let to_eye = (-finger).normalize_or_zero();
    let at = finger + to_eye * VR_TOWARDS_EYE + Vec3::Y * VR_RAISE;
    // The screen's front (+Z) faces the eye.
    let place = Transform::from_translation(at).looking_to(at, Vec3::Y);
    match screens.iter_mut().find(|(_, parent, ..)| parent.parent() == root) {
        Some((_, _, mut tf, mut vis)) => {
            *tf = place;
            vis.set_if_neq(Visibility::Inherited);
        }
        // The first time, and after the cockpit was rebuilt (the old screen went with it).
        None => {
            commands.spawn((
                TipScreen,
                Mesh3d(look.mesh.clone()),
                MeshMaterial3d(look.material.clone()),
                place,
                NotShadowCaster,
                ChildOf(root),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A station switch's tooltip names the weapon on its station and how many.
    #[test]
    fn station_switch_names_its_weapon() {
        let shrike = crate::loadout::SHRIKE as i32;
        assert_eq!(station_text(Some(Some((shrike, 2)))), "AGM-45 Shrike x2");
        assert_eq!(station_text(Some(None)), "TRIM pod");
        assert_eq!(station_text(Some(Some((shrike, 0)))), t!("tip-a6-station-empty"));
        assert_eq!(station_text(Some(Some((-1, 0)))), t!("tip-a6-station-empty"));
    }

    #[test]
    fn keys_of_one_action_are_joined_by_a_slash() {
        let g = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        assert_eq!(join_keys(vec![]), "");
        assert_eq!(join_keys(vec![g(&[]), g(&[])]), "");
        assert_eq!(join_keys(vec![g(&["9"])]), "Key: 9");
        assert_eq!(join_keys(vec![g(&["ArrowUp", "Z"])]), "Keys: ArrowUp/Z");
        assert_eq!(
            join_keys(vec![g(&["ArrowUp", "Z"]), g(&[]), g(&["ArrowDown", "S"])]),
            "Keys: ArrowUp/Z, ArrowDown/S"
        );
        // A key shared by two actions, or bound twice to one, shows once.
        assert_eq!(join_keys(vec![g(&["A", "A"]), g(&["B"])]), "Keys: A, B");
        assert_eq!(join_keys(vec![g(&["A", "B"]), g(&["B"]), g(&["C"])]), "Keys: A/B, C");
    }

    /// Every key shows: the US names, the accented letters and symbols of the European layouts
    /// (AZERTY, QWERTZ, Nordic, Spanish...); what the font lacks falls back to the US name.
    #[test]
    fn key_labels_are_drawable() {
        for m in crate::input::default_key_mappings() {
            let k = qwerty_key_label(m.mods, m.key);
            assert!(drawable(&k), "{k}");
        }
        for c in crate::keyboard_layout::EUROPEAN_KEYCAPS.chars() {
            assert!(drawable(&c.to_string()), "{c}");
        }
        assert!(!drawable("你"));
    }

    /// Every panel button has a tooltip, and every bezel button on the first pages but the blank
    /// ones.
    #[test]
    fn every_control_has_a_tooltip() {
        use super::super::layout::PanelLayout;
        let mfd = MfdState::default();
        for style in [
            PanelStyle::Classic,
            PanelStyle::Modern,
            PanelStyle::F16,
            PanelStyle::Tornado,
            PanelStyle::A10,
            PanelStyle::Rah66,
            PanelStyle::Av8b,
            PanelStyle::Oh58,
            PanelStyle::Ch47,
            PanelStyle::F22,
            PanelStyle::C5,
            PanelStyle::C130,
            PanelStyle::Ah64,
            PanelStyle::Ah64Cpg,
            PanelStyle::Oh58Cpg,
            PanelStyle::Rah66Cpg,
            PanelStyle::Mh60r,
            PanelStyle::Fa18e,
            PanelStyle::Ea18gEwo,
            PanelStyle::A6,
            PanelStyle::A6Bn,
            PanelStyle::F14,
            PanelStyle::F14Rio,
            PanelStyle::TornadoWso,
            PanelStyle::F111,
            PanelStyle::F111Wso,
            PanelStyle::F4e,
            PanelStyle::F4eWso,
            PanelStyle::F15e,
            PanelStyle::F15eWso,
            PanelStyle::Rafale,
            PanelStyle::Typhoon,
            PanelStyle::Humvee,
        ] {
            for effect in PanelLayout::for_style(style).items.iter().filter_map(|p| p.cap) {
                let tip = control_tip(effect, &mfd, style).unwrap_or_else(|| panic!("{effect:?}"));
                assert!(!tip.title.is_empty() && !tip.title.contains('_'), "{effect:?}");
            }
        }
        for side in [crate::mfd::MfdSide::Left, crate::mfd::MfdSide::Right] {
            for slot in 0..crate::mfd::OSB_COUNT {
                let effect = Effect::Osb(side, slot);
                assert_eq!(
                    control_tip(effect, &mfd, PanelStyle::Classic).is_some(),
                    osb(side, slot, &mfd).is_some()
                );
            }
        }
    }

    /// Instrument readouts: units, signs, the clock's time of day; the font draws them all.
    #[test]
    fn dial_readouts() {
        assert_eq!(dial_text(Dial::Clock, 3725.4), "01:02:05");
        assert_eq!(dial_text(Dial::Clock, 86400.0 + 60.0), "00:01:00");
        assert_eq!(dial_text(Dial::Altimeter, 12449.6), "12450 ft");
        assert_eq!(dial_text(Dial::Vvi, -1200.0), "-1200 ft/min");
        assert_eq!(dial_text(Dial::Vvi, 0.3), "0 ft/min");
        assert_eq!(dial_text(Dial::Vvi, 600.0), "+600 ft/min");
        assert_eq!(dial_text(Dial::Aoa, 4.26), "4.3°");
        assert_eq!(km_text(12.34), "12.3 km");
        assert_eq!(km_text(123.4), "123 km");
        assert_eq!(dial_text(Dial::Fuel, -3.0), "0 lbs");
        use Dial::*;
        for dial in [
            Airspeed,
            Altimeter,
            Aoa,
            Vvi,
            Rpm,
            Ftit,
            Oil,
            Nozzle,
            Fuel,
            Clock,
            NozzleAngle,
            Mach,
            RadarAlt,
            GMeter,
            TurnSlip,
            Climb,
            AoaUnits,
            Slip,
            TapeRpm,
            TapeEgt,
            TapeFlow,
            TapeOil,
            Sweep,
            AoaTape,
            AntennaEl,
            EngRpm(0),
            EngTbt(1),
            EngNozzle(1),
            EngEgt(0),
            EngFlow(1),
        ] {
            let text = dial_text(dial, 950.0);
            assert!(drawable(&text), "{text}");
        }
    }

    #[test]
    fn long_texts_wrap_at_spaces() {
        let text = "Horizontal situation indicator: heading, bearing and distance to the waypoint";
        let wrapped = wrap(text);
        assert!(wrapped.lines().count() > 1);
        assert!(wrapped.lines().all(|l| l.chars().count() <= LINE_CHARS), "{wrapped}");
        assert_eq!(wrapped.replace('\n', " "), text);
        assert_eq!(wrap("Flaps"), "Flaps");
        assert_eq!(wrap(""), "");
    }
}
