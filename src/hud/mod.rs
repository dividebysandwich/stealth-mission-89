//! Head-up display state and the per-frame [`HudFrame`] (gathered from the ECS by
//! [`HudParams`]). Two looks draw it, each a pure function of the frame:
//! * [`classic`]: the classic low-resolution HUD in 320x200 screen pixels;
//! * [`modern`]: a high-resolution F-16 style HUD (NAV / AA / AG), drawn as a monochrome
//!   mask that the combiner glass shows in HUD green.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::flight::{Aircraft, Player, to_bam};
use crate::input::{Action, ActionEvent};
use crate::world::{WorldPos, bevy_to_wu};

pub mod classic;
pub mod lcoss;
pub mod modern;
pub mod vdig;

pub use classic::draw;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudState>()
            .init_resource::<HudMessages>()
            .init_resource::<Stores>()
            .init_resource::<Waypoints>()
            .init_resource::<GunLead>()
            .init_resource::<HudCues>()
            .add_systems(OnEnter(crate::settings::AppState::Flight), reset_hud)
            // The menus are not seen through the goggles.
            .add_systems(OnExit(crate::settings::AppState::Flight), |mut hud: ResMut<HudState>| {
                hud.nvg = false
            })
            .add_systems(
                Update,
                (hud_keys, update_messages, track_throttle, advance_waypoints, track_max_g)
                    .after(crate::flight::FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// HUD centre (boresight) in screen pixels.
pub const CX: i32 = 159;
pub const CY: i32 = 52;

/// How much smaller the classic HUD is drawn on the combiner glass than at full 320x200 size
/// (focal length factor) at the modern HUD's `scale`: it fits the F-16's small combiner and the VR
/// symbology size as the modern HUD does. Given `Settings::classic_hud_scale`, which shrinks it
/// further on a combiner too small for it.
pub fn classic_zoom(scale: f32) -> f32 {
    scale / modern::SCALE
}

/// F2: NAV / AIR / GND.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum HudMode {
    #[default]
    Nav,
    Air,
    Gnd,
}

/// Kept in saved missions: what a save from before a field was added does not have is at its
/// default.
#[derive(Resource, Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HudState {
    pub mode: HudMode,
    /// V: 0 = tapes, 1 = boxed digits, 2 = boxed digits + heading box.
    pub declutter: u8,
    /// F4: night vision goggles (the world drawn green and brightened, palette.wgsl).
    pub nvg: bool,
    /// Highest load factor of the flight (1/16 g), shown by the modern HUD.
    pub max_gees: i32,
    /// Bombing mode: CCRP (release on the target with the button held) instead of CCIP.
    pub ccrp: bool,
    /// The F-16's DRIFT C/O: the flight path marker held in the middle across (`viper`).
    pub drift_cutout: bool,
    /// The F-16's altitude advisory (`viper`): the radar altitude floor shown under the radar
    /// altitude (ft), and its warning flashing until WARN RESET.
    pub alow: Option<u32>,
    pub alow_warn: bool,
    /// The F-16's mission computer is down: the HUD shows only the standby reticle, depressed
    /// this many mils (`viper`).
    pub standby_reticle: Option<u16>,
    /// The F-16's radar altimeter is off or in standby: no radar altitude (`viper`).
    pub radalt_off: bool,
    /// The F-16's INS aligning and ready to navigate: ALIGN, flashing once fully aligned
    /// (`viper::ins`).
    pub align: Option<bool>,
    /// The F-16's helmet being aligned: the HUD's reference cross on the boresight.
    pub hmcs_cross: bool,
    /// What the F-16's HUD control panel makes it show (`viper::hud_panel`; the cockpit's own,
    /// not saved).
    #[serde(skip)]
    pub panel: Option<crate::viper::hud_panel::HudView>,
}

impl HudState {
    /// The scales as figures (as `declutter`): also with the F-16's scales switched off.
    pub fn scales(&self) -> u8 {
        if self.panel.as_ref().is_some_and(|p| p.scales == 2) { 2 } else { self.declutter }
    }
}

/// Main HUD colour and second colour (pitch ladder).
pub const HUD_COLOURS: (u8, u8) = (15, 7);

/// HUD message line (y = 20, centred) and status words. Other systems post messages with
/// [`HudMessages::show`].
#[derive(Resource, Debug, Clone, Default)]
pub struct HudMessages {
    /// Translated where it is drawn: in the player's language on the modern HUD (its stroke
    /// font draws any script), for the classic HUD's flight font in English where that
    /// language is not Latin. Raw for the cockpit's own words.
    pub text: stealth_i18n::Text,
    /// Seconds the message stays up.
    pub timer: f32,
    /// "ACCEL" (time acceleration active), "ACCEL x2" and up from the second step; 0: normal time.
    pub accel: u8,
    /// "TRAINING".
    pub training: bool,
    /// The throttle setting last seen (percent) and the seconds its readout stays up since it
    /// last changed.
    pub throttle: Option<f32>,
    pub throttle_timer: f32,
}

/// The status word of an acceleration `level` (`HudMessages::accel`): none in normal time.
pub fn accel_label(level: u8) -> Option<String> {
    match level {
        0 => None,
        1 => Some("ACCEL".to_string()),
        n => Some(format!("ACCEL x{n}")),
    }
}

/// Damage flash request: rows 0..89 are filled with colour 0x0D for one frame in the cockpit
/// views when the aircraft is hit.
#[derive(Resource, Default)]
pub struct DamageFlash(pub u8);

impl HudMessages {
    pub fn show(&mut self, text: impl Into<stealth_i18n::Text>) {
        self.text = text.into();
        self.timer = 3.0;
    }
}

/// One weapon bay.
#[derive(Debug, Clone)]
pub struct Bay {
    /// Classic weapon name, e.g. "Incendiary".
    pub name: String,
    /// Designation, e.g. "Mk 82" (the modern SMS page).
    pub short: String,
    pub count: u32,
    /// Index of the weapon's side view picture (WPN page).
    pub picture: usize,
    /// Air-to-air missile (weapon class 7): AIR mode shows the missile envelope.
    pub air_to_air: bool,
    /// Lock range of the weapon's missile (km), 0 for unguided stores.
    pub range_km: f32,
    /// The CBU-105 (the SMS page sets its burst altitude).
    pub sfw: bool,
    /// Weapon type (`units.ron` weapons index; -1 unknown).
    pub weapon: i32,
    /// An external fuel tank: no weapon, never selected.
    pub fuel_tank: bool,
}

/// `Stores::selected` with no weapon selected.
pub const NO_STORE: usize = usize::MAX;

/// Weapon stores (mirrored from the combat simulation every frame; defaults to a typical load).
#[derive(Resource, Debug, Clone)]
pub struct Stores {
    pub bays: Vec<Bay>,
    /// The selected weapon's index in `bays` (`NO_STORE`: none, e.g. only tanks aboard).
    pub selected: usize,
    pub gun_rounds: Option<u32>,
    /// The gun is the selected weapon (no bay is).
    pub gun_selected: bool,
    /// What a turret gun is slaved to ("HMS": the helmet sight, "TGP": the targeting pod);
    /// None for a fixed gun.
    pub gun_slave: Option<&'static str>,
    /// The stations in order: the index in `bays` of the weapon each carries (None empty) and
    /// its rounds.
    pub stations: Vec<(Option<usize>, u32)>,
}

impl Default for Stores {
    fn default() -> Self {
        let bay = |name: &str, count, picture, air_to_air| Bay {
            name: name.into(),
            short: name.into(),
            count,
            picture,
            air_to_air,
            range_km: 0.0,
            sfw: false,
            weapon: -1,
            fuel_tank: false,
        };
        Self {
            bays: vec![
                bay("Incendiary", 2, 9, false),
                bay("Durandal", 2, 8, false),
                bay("Maverick", 2, 16, false),
                bay("Sidewinder", 4, 0, true),
            ],
            selected: 0,
            gun_rounds: Some(650),
            gun_selected: false,
            gun_slave: None,
            stations: vec![(Some(0), 2), (Some(1), 2), (Some(2), 2), (Some(3), 4)],
        }
    }
}

/// A navigation waypoint in world units.
#[derive(Debug, Clone, Copy)]
pub struct Waypoint {
    pub east: f64,
    pub north: f64,
}

/// INS waypoints (from the mission: 0 midpoint, 1 primary, 2 secondary, 3 landing base). The
/// HUD cue and the autopilot point at `points[current]`; empty = no waypoint.
#[derive(Resource, Debug, Clone, Default)]
pub struct Waypoints {
    pub points: Vec<Waypoint>,
    pub current: usize,
    /// Whether each route point has actually been reached. Kept separate from `current` so
    /// selecting or repositioning another point cannot make it inherit a passed colour.
    pub passed: Vec<bool>,
    /// Waypoint selected by the mission logic; Shift-F8 returns to it. Actual passage is
    /// tracked separately in `passed`.
    pub mission_current: usize,
    /// Index of the mission's waypoints 0..3 (midpoint, primary, secondary, landing base) in
    /// a planned route (`NO_POINT`: it has none); empty: the points are the mission's own 4.
    pub anchors: Vec<usize>,
    /// The route's points as planned: Shift-F8 puts the waypoints back to them.
    pub initial: Vec<Waypoint>,
    /// F8: the WAY page is in edit mode (shown in red) and the keypad moves the selected
    /// waypoint over the map. F7 leaves it.
    pub editing: bool,
    /// The first points are this many tactical ones (the MH-60R operator's route, `asw`):
    /// reached within `TACTICAL_REACH`, wherever the leg into them starts.
    pub tactical: usize,
    /// Of those, the ones a buoy is dropped at: reached within `DROP_REACH`, inside the drop's
    /// own radius, so the aircraft does not turn away before the buoy goes.
    pub drop_points: Vec<usize>,
    /// A markpoint flown to instead of the route's point (the F-16's steerpoints 26-30,
    /// `viper`): stepping the steerpoint goes back to the route.
    pub mark: Option<Waypoint>,
    /// The markpoint's number (26-30), shown on the HUD while it is flown to.
    pub mark_number: usize,
    /// The route's points are not stepped on as they are reached (the F-16's MAN sequencing).
    pub manual: bool,
    /// The F-16's INS position error (world units east, north: where it thinks it is less
    /// where it is, `viper::ins`): every point is flown to and shown where the INS puts it,
    /// this much off its place.
    pub nav_error: (f64, f64),
    /// The F-16's INS does not navigate (unaligned, off, ATT): no point to fly to.
    pub nav_lost: bool,
}

/// The anchor of a target the mission does not have (no secondary): no point's index.
pub const NO_POINT: usize = usize::MAX;

/// Map units within which a tactical waypoint is reached (1 km).
const TACTICAL_REACH: f64 = 64.0;
/// Map units within which a tactical waypoint with a buoy drop is reached (some 110 m).
const DROP_REACH: f64 = 7.0;

impl Waypoints {
    /// The landing base's index among the waypoints.
    pub fn land_index(&self) -> usize {
        self.anchors.get(3).copied().unwrap_or(3)
    }

    /// The waypoints of a route about to be flown: none passed, the first selected.
    pub fn planned(points: Vec<Waypoint>, anchors: Vec<usize>) -> Self {
        Self {
            passed: vec![false; points.len()],
            initial: points.clone(),
            points,
            current: 0,
            mission_current: 0,
            anchors,
            editing: false,
            tactical: 0,
            drop_points: Vec::new(),
            mark: None,
            mark_number: 0,
            manual: false,
            nav_error: (0.0, 0.0),
            nav_lost: false,
        }
    }

    /// Point to fly to when the mission logic selects its waypoint `w` (1 primary next after
    /// the secondary, 2 secondary next after the primary, 3 home): with a planned route, the
    /// points after the target just done are flown in order.
    pub fn for_mission_waypoint(&self, w: usize) -> usize {
        let a = |k: usize| self.anchors.get(k).copied().unwrap_or(k);
        let i = match w {
            1 => a(1),
            2 => a(1) + 1,
            3 if a(2) == NO_POINT => a(1) + 1,
            3 => a(1).max(a(2)) + 1,
            _ => 0,
        };
        i.min(self.points.len().saturating_sub(1))
    }

    /// The point flown to: a markpoint selected, else the route's current point (where the
    /// INS puts it; none while it does not navigate).
    pub fn target(&self) -> Option<Waypoint> {
        if self.nav_lost {
            return None;
        }
        self.mark.or_else(|| self.points.get(self.current).copied()).map(|w| self.shifted(w))
    }

    /// Route point `i` where the INS puts it.
    pub fn nav_point(&self, i: usize) -> Option<Waypoint> {
        self.points.get(i).map(|&w| self.shifted(w))
    }

    fn shifted(&self, w: Waypoint) -> Waypoint {
        Waypoint { east: w.east - self.nav_error.0, north: w.north - self.nav_error.1 }
    }
}

/// What the player's own weapon just destroyed, marked on the HUD for a moment
/// (`KILL_MARK_SECS`): its direction (aircraft frame), whether it was an aircraft, seconds
/// since.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KillCue {
    pub dir: Vec3,
    pub air: bool,
    pub age: f32,
}

/// Seconds the HUD marks a kill, and flashes the box round it.
pub const KILL_MARK_SECS: f32 = 2.0;
pub const KILL_FLASH_SECS: f32 = 1.2;

impl KillCue {
    /// Its word: SPLASH for an aircraft, KILL for the ground.
    pub fn word(&self) -> &'static str {
        if self.air { "SPLASH" } else { "KILL" }
    }

    /// The box round it shows (flashing at 4 Hz while it is new).
    pub fn box_on(&self) -> bool {
        self.age < KILL_FLASH_SECS && (self.age * 8.0) as i32 % 2 == 0
    }
}

/// Weapon cues over the 3D view, in 320x200 screen pixels; filled by
/// the combat simulation.
#[derive(Resource, Debug, Clone, Default)]
pub struct HudCues {
    /// Tracking box around the locked target.
    pub target_box: Option<TargetBox>,
    /// CCIP bomb impact point (free-fall bombs), screen position.
    pub ccip: Option<(i32, i32)>,
    /// Ranging bar half-length and whether it flashes.
    pub ranging_bar: Option<(i32, bool)>,
    /// Flight-path guide diamond (128 map units past the target at the own altitude).
    pub diamond: Option<(i32, i32)>,
    /// The same cues as directions from the eye (aircraft frame: x right, y up, -z forward),
    /// for the high-resolution HUD; also set when off the HUD.
    pub target_dir: Option<Vec3>,
    /// The player's last kill, for a moment.
    pub kill: Option<KillCue>,
    pub ccip_dir: Option<Vec3>,
    pub diamond_dir: Option<Vec3>,
    /// Lock valid and target in range (the LOCK oval and its red state).
    pub lock: bool,
    pub in_range: bool,
    /// Gun selected: the gun pipper.
    pub gun: Option<GunCue>,
    /// The helmet-mounted display's cues, in every cockpit view whatever the HUD mode: the
    /// locked target's direction (aircraft frame) and whether it is an aircraft, and a turret
    /// gun's pipper (selected or not), or a fixed gun's while selected.
    pub helmet_lock: Option<(Vec3, bool)>,
    /// Sidearms selected in AG: where their seeker looks in its visual mode (aircraft frame;
    /// its circle, `stealth_sim::HELMET_SEEKER` round, on the HUD).
    pub sidearm_seeker: Option<Vec3>,
    /// The Shrike selected in AG (its radar, if it has one, is at `target_dir`).
    pub shrike: bool,
    pub turret_gun: Option<GunCue>,
    /// Rockets selected: the CCIP rocket reticle (on the HUD in AG, on a full helmet display
    /// in every cockpit view).
    pub rocket: Option<RocketCue>,
    /// The AH-64's chin gun and TADS as they point (azimuth right and elevation up in the
    /// aircraft frame, rad), for its model.
    pub chin_gun: Option<(f32, f32)>,
    pub tads_azimuth: Option<f32>,
    /// Unguided bomb selected in AG: the CCIP or CCRP solution.
    pub bomb: Option<BombCue>,
    /// CBU-105 selected in AG: its burst altitude and release cues.
    pub sfw: Option<stealth_sim::sfw::SfwSolution>,
    /// A recon target still to photograph is locked.
    pub recon: Option<ReconCue>,
    /// Missile selected with a target locked (AG: air-to-ground, AA: air-to-air): its launch
    /// zone.
    pub launch_zone: Option<LaunchZoneCue>,
    /// The cargo jet's hold, ramp and airdrop (the C-5's: its HUD's drop cues, the cargo page).
    pub drop: Option<DropCue>,
    /// The AC-130's side guns: the selected gun, its rounds, whether it bears (its TGP page's
    /// gimbal scope and the HUD's gun box).
    pub side_guns: Option<SideGunCue>,
}

/// The AC-130's side guns (`stealth_sim::gunship`).
#[derive(Debug, Clone, Copy, Default)]
pub struct SideGunCue {
    /// The selected gun: 0 the 40 mm, 1 the 105 mm.
    pub gun: u8,
    pub rounds: [i32; 2],
    /// The fire control has a solution inside the gimbal.
    pub in_gimbal: bool,
    /// The solution's time of flight (s) and slant range (m), when the pod looks at the ground.
    pub tof: Option<f32>,
    pub range: f32,
    /// The selected gun has its next round loaded.
    pub ready: bool,
}

/// The C-5's cargo and airdrop: the ramp, what is in the hold, and while a drop zone is still to
/// supply, where a pallet released now comes down and when to release.
#[derive(Debug, Clone, Default)]
pub struct DropCue {
    /// The ramp: 0 up .. 1 down (the pallets go only with it down), and whether it is going
    /// down.
    pub ramp: f32,
    pub lowering: bool,
    /// Airdrop pallets in the hold, of the hold's `capacity`.
    pub pallets: u32,
    pub capacity: u32,
    /// Seconds since the last pallet went out over the ramp (its animation on the cargo page).
    pub since_release: Option<f32>,
    /// A campaign cargo run's load (one pallet a line) and the base it is for.
    pub manifest: Vec<String>,
    pub destination: Option<String>,
    /// The drop zone (direction from the eye, aircraft frame) and its ground range (km).
    pub zone_dir: Option<Vec3>,
    pub zone_km: Option<f32>,
    /// Where a pallet released now lands (direction from the eye), its time of fall (s).
    pub impact_dir: Option<Vec3>,
    pub fall_secs: f32,
    /// Seconds to the computed air release point (negative past it); None without a zone.
    pub release_secs: Option<f32>,
    /// Metres the pallet released now lands off the drop zone's track (positive: right).
    pub cross_m: Option<f32>,
    /// A pallet released now lands within the drop zone.
    pub in_zone: bool,
}

impl DropCue {
    /// The jump light: green with the ramp down and a pallet released now landing in the zone.
    pub fn green(&self) -> bool {
        self.ramp >= 1.0 && self.in_zone && self.pallets > 0
    }
}

/// Dynamic launch zone of the selected missile against the locked target
/// (`stealth_sim::dlz`): the ground ranges (km) from which a missile fired now reaches it.
/// Drawn F-16 style: a line from the shortest range up to the longest, the no-escape part a
/// box on it, and the target range caret beside it (above the line out of range, the line
/// scaled down to make room).
#[derive(Debug, Clone, Copy)]
pub struct LaunchZoneCue {
    pub range_km: f32,
    /// Shortest and longest range; None when it reaches the target from none.
    pub zone_km: Option<(f32, f32)>,
    /// Air-to-air: the longest range a target turning tail at the launch cannot escape from.
    pub no_escape_km: Option<f32>,
    /// In the zone (AG: with the lock): fire.
    pub shoot: bool,
    /// Inside the shortest range.
    pub too_close: bool,
    /// The zone is against the locked target (its box), not a pod point slewed away from it.
    pub at_lock: bool,
}

/// How close the camera has to get to the locked recon target: a frame counts within
/// `max_km`, which shrinks the farther the nose points off the target (None: too far off
/// to count at any range). One frame in view is enough.
#[derive(Debug, Clone, Copy)]
pub struct ReconCue {
    pub range_km: f32,
    pub max_km: Option<f32>,
    pub in_view: bool,
    pub needs: stealth_sim::PhotoNeeds,
}

impl ReconCue {
    /// The HUD's recon line (in [`stealth_i18n::flight_language`]); `page` names the camera
    /// page.
    pub fn text(&self, page: &str) -> String {
        use stealth_i18n::tf;
        use stealth_sim::PhotoNeeds;
        let step = match self.needs {
            PhotoNeeds::Camera => Some(tf!("hud-select-camera").to_string()),
            PhotoNeeds::BayOpen => Some(tf!("hud-open-bay").to_string()),
            PhotoNeeds::CameraPage => Some(tf!("hud-camera-page", page = page)),
            PhotoNeeds::Nothing => None,
        };
        let state = if self.in_view {
            tf!(if step.is_none() { "hud-target-in-view-shoot" } else { "hud-target-in-view" })
                .to_string()
        } else {
            // Rounded apart, so that a range still too far never reads as the maximum.
            let range = (self.range_km * 10.0).ceil() / 10.0;
            match self.max_km {
                Some(max) => format!("{range:.1} KM / MAX {:.1}", (max * 10.0).floor() / 10.0),
                None => format!("{range:.1} KM / {}", tf!("hud-aim-at-target")),
            }
        };
        let state = if self.in_view { state } else { tf!("hud-photo", state = state) };
        match step {
            Some(s) => format!("{state}  {s}"),
            None => state,
        }
    }
}

/// The bombsight's solution for the selected free-fall or retarded bomb.
#[derive(Debug, Clone, Copy)]
pub struct BombCue {
    pub ccrp: bool,
    /// Seconds a bomb released now falls.
    pub fall_secs: f32,
    /// Slant range (m) to the impact point (CCIP) or the target (CCRP; None without one).
    pub range_m: Option<f32>,
    /// CCRP: seconds to the release point (negative past it); None without a target.
    pub release_secs: Option<f32>,
}

/// Where the target has to be for the rounds fired now to hit it: compensates the time of
/// flight to the target's range for its motion relative to the rounds and for their drop.
#[derive(Debug, Clone, Copy)]
pub struct GunCue {
    /// Direction from the eye (aircraft frame: x right, y up, -z forward).
    pub dir: Vec3,
    /// The pipper on the 320x200 screen (classic HUD).
    pub screen: Option<(i32, i32)>,
    /// Range to the locked target (m); None: no target, the pipper is for 1000 m.
    pub range_m: Option<f32>,
    /// Locked target within the gun's range.
    pub in_range: bool,
}

/// Where a rocket fired now lands (`stealth_sim::rockets::impact`).
#[derive(Debug, Clone, Copy)]
pub struct RocketCue {
    /// Direction from the eye (aircraft frame: x right, y up, -z forward).
    pub dir: Vec3,
    /// The reticle on the 320x200 screen (classic HUD).
    pub screen: Option<(i32, i32)>,
    /// Slant range (m) and time of flight (s) to the impact.
    pub range_m: f32,
    pub tof: f32,
    /// Close enough to hit what is there (the rockets' effective range).
    pub in_range: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct TargetBox {
    pub x: i32,
    pub y: i32,
    /// Half width (half height = size - size/4).
    pub size: i32,
    /// 0 = HUD colour, 6 = wrong weapon, 0x29 = in range.
    pub colour: u8,
    /// LOCK oval shown; `red` = in range (the oval contracts).
    pub oval: bool,
    pub red: bool,
}

/// AIR-mode gun sight lead (pixels << 4). STUB: 0 = boresight.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct GunLead {
    pub x: i32,
    pub y: i32,
}

pub(crate) fn reset_hud(mut hud: ResMut<HudState>, mut msg: ResMut<HudMessages>) {
    *hud = HudState::default();
    *msg = HudMessages::default();
}

fn hud_keys(
    mut actions: MessageReader<ActionEvent>,
    mut hud: ResMut<HudState>,
    mut wps: ResMut<Waypoints>,
    stores: Res<Stores>,
    mfd: Res<crate::mfd::MfdState>,
    mut msg: ResMut<HudMessages>,
) {
    let n = wps.points.len();
    for ActionEvent(a) in actions.read() {
        match a {
            Action::HudMode => {
                hud.mode = match hud.mode {
                    HudMode::Nav => HudMode::Air,
                    HudMode::Air => HudMode::Gnd,
                    HudMode::Gnd => HudMode::Nav,
                }
            }
            Action::HudNav => hud.mode = HudMode::Nav,
            Action::HudAir => hud.mode = HudMode::Air,
            Action::HudGnd => hud.mode = HudMode::Gnd,
            // With the modern avionics the key puts the HUD in the selected weapon's mode; with the
            // classic ones it looks for its target in the mode as it is (the simulation).
            Action::NearestTarget if mfd.modern => {
                // A turret gun is aimed at the ground as much as at aircraft.
                let air = (stores.gun_selected && stores.gun_slave.is_none())
                    || stores.bays.get(stores.selected).is_some_and(|b| b.air_to_air);
                hud.mode = if air { HudMode::Air } else { HudMode::Gnd };
            }
            Action::BombMode => {
                hud.ccrp = !hud.ccrp;
                msg.show(if hud.ccrp { "CCRP" } else { "CCIP" });
            }
            Action::HudDeclutter => hud.declutter = (hud.declutter + 1) % 3,
            Action::Nvg => hud.nvg = !hud.nvg,
            // INS: PgUp / PgDn step through the waypoints. F7 shows the WAY page; F8 puts it in
            // edit mode, where the keypad moves the selected waypoint over the map (see
            // `mfd::edit_waypoints`). Shift-F8 puts every waypoint back to its planned place
            // and returns to the mission's current one. Weapon selection (Space) is done by
            // the combat simulation.
            Action::SelectWaypoint => wps.editing = false,
            Action::ChangeWaypoint => wps.editing = true,
            // From a markpoint stepping goes back to the route's point.
            Action::LastWaypoint if wps.mark.is_some() => wps.mark = None,
            Action::NextWaypoint if wps.mark.is_some() => wps.mark = None,
            Action::LastWaypoint if n > 0 => wps.current = (wps.current + n - 1) % n,
            Action::NextWaypoint if n > 0 => wps.current = (wps.current + 1) % n,
            Action::ResetWaypoint if n > 0 => {
                wps.mark = None;
                if wps.initial.len() == n {
                    wps.points = wps.initial.clone();
                }
                wps.current = wps.mission_current.min(n - 1);
            }
            _ => {}
        }
    }
}

fn track_max_g(q: Query<&Aircraft, With<Player>>, mut hud: ResMut<HudState>) {
    if let Ok(a) = q.single()
        && !a.on_ground
        && a.gees as i32 > hud.max_gees
    {
        hud.max_gees = a.gees as i32;
    }
}

fn update_messages(time: Res<Time>, mut msg: ResMut<HudMessages>) {
    if msg.timer > 0.0 {
        msg.timer = (msg.timer - time.delta_secs()).max(0.0);
    }
}

/// How long the throttle readout stays up after the throttle last moved (seconds).
const THROTTLE_READOUT_S: f32 = 1.0;

/// The throttle readout: up while the throttle moves, and a second after (and all the while the
/// afterburner is on).
fn track_throttle(
    time: Res<Time>,
    aircraft: Query<&Aircraft, With<Player>>,
    mut msg: ResMut<HudMessages>,
) {
    let Ok(a) = aircraft.single() else { return };
    // Past 100: the afterburner's setting.
    let t = a.set_afterburner.map_or(a.set_thrust, |l| 101.0 + l * 100.0);
    if msg.throttle.is_some_and(|x| x != t) {
        msg.throttle_timer = THROTTLE_READOUT_S;
    } else {
        msg.throttle_timer = (msg.throttle_timer - time.delta_secs()).max(0.0);
    }
    msg.throttle = Some(t);
}

/// The throttle readout of a setting (`HudFrame::throttle`): "AB" after full dry thrust while
/// the afterburner is on.
pub fn throttle_text(t: i32) -> String {
    if t > 100 { "THR 100% AB".to_string() } else { format!("THR {t}%") }
}

/// Map units (wu >> 5, y growing southward) of a world position.
pub fn map_units(pos: &WorldPos) -> (i32, i32) {
    let (e, n, _) = bevy_to_wu(pos.0);
    ((e / 32.0) as i32, 0x8000 - (n / 32.0) as i32)
}

/// Bearing (binary angle) from a position to a waypoint.
fn waypoint_bearing(pos: &WorldPos, wp: Waypoint) -> u16 {
    let (x, y) = map_units(pos);
    let dx = (wp.east / 32.0) as i32 - x;
    let dy_north = y - (0x8000 - (wp.north / 32.0) as i32);
    to_bam((dx as f32).atan2(dy_north as f32)) as i32 as u16
}

/// Map units within which a waypoint is reached: 0x200, but at most half the leg into it (from
/// the route's previous point, the last one for the first) and at least 0x40, so a short route,
/// such as a logistics sortie's around its base, is not passed all at once.
fn reach_radius(wps: &Waypoints, i: usize) -> f64 {
    if i < wps.tactical {
        return if wps.drop_points.contains(&i) { DROP_REACH } else { TACTICAL_REACH };
    }
    let n = wps.points.len();
    let (a, b) = (wps.points[(i + n - 1) % n], wps.points[i]);
    ((b.east - a.east).hypot(b.north - a.north) / 32.0 / 2.0).clamp(64.0, 512.0)
}

/// A waypoint is reached within its `reach_radius`. The autopilot then steers to the next one;
/// a passed waypoint selected again stays selected.
fn advance_waypoints(
    mut q: Query<(&WorldPos, &mut Aircraft), With<Player>>,
    mut wps: ResMut<Waypoints>,
    mut msg: ResMut<HudMessages>,
) {
    let Ok((pos, mut a)) = q.single_mut() else { return };
    let Some(wp) = wps.target() else { return };
    // A markpoint flown to is never passed: only the bearing to it.
    if wps.mark.is_some() {
        if a.orbit.is_none() {
            a.waypoint_bearing = waypoint_bearing(pos, wp) as f32;
        }
        return;
    }
    let (x, y) = map_units(pos);
    let (dx, dy) =
        ((wp.east / 32.0) as i64 - x as i64, (0x8000 - (wp.north / 32.0) as i32 - y) as i64);
    let reached = wps.current;
    let r = reach_radius(&wps, reached);
    if ((dx * dx + dy * dy) as f64) < r * r {
        let point_count = wps.points.len();
        if wps.passed.len() < point_count {
            wps.passed.resize(point_count, false);
        }
        if !wps.passed[reached] {
            wps.passed[reached] = true;
            msg.show(stealth_i18n::text!("hud-waypoint-reached", waypoint = reached + 1));
            if reached + 1 < point_count && !wps.manual {
                wps.current = reached + 1;
                wps.mission_current = wps.current;
            }
        }
    }
    // Orbiting for the gunner (`gunner`): the orbit's tangent, not the waypoint.
    if let Some(wp) = wps.target()
        && a.orbit.is_none()
    {
        a.waypoint_bearing = waypoint_bearing(pos, wp) as f32;
    }
}

/// Everything the HUD shows, in the sim's units.
#[derive(Debug, Clone, Default)]
pub struct HudFrame {
    /// Modern HUD: canvas pixels per unit of the tangent plane (`modern`).
    pub scale: f32,
    /// Classic HUD: the scale its zoom follows (`classic_zoom`, `Settings::classic_hud_scale`).
    pub classic_scale: f32,
    /// Modern HUD: the canvas row its field reaches down to, the combiner glass's lower edge
    /// (`modern::field`); None: the F-117A's.
    pub field_bottom: Option<f32>,
    /// Modern HUD: the canvas row of the combiner glass's upper edge: the heading tape and
    /// the readouts along the top stay under it (`modern::top_drop`); None: the F-117A's.
    pub field_top: Option<f32>,
    pub state: HudState,
    /// Airspeed, knots.
    pub knots: i32,
    /// Altitude in feet.
    pub alt: i32,
    /// Heading, pitch, roll in 16-bit binary angles; roll > 0 = right.
    pub heading: u16,
    pub pitch: i16,
    pub roll: i16,
    /// 1/16 g
    pub gees: i32,
    /// Stall speed, knots.
    pub stall_knots: i32,
    /// Climb rate, wu/s.
    pub climb: i32,
    /// Flight path marker offset << 6 (= cos(roll) * (lift - 0x200)).
    pub fpm: i32,
    pub gear_down: bool,
    /// Night mission: stall/VVI bar colour.
    pub night_mission: bool,
    /// Frame parity used for blinking.
    pub blink: bool,
    /// Bearing to the current waypoint (binary angle).
    pub waypoint_bearing: Option<u16>,
    /// Selected weapon: (count, name).
    pub weapon: Option<(u32, String)>,
    pub weapon_air_to_air: bool,
    pub gun_rounds: Option<u32>,
    pub gun_selected: bool,
    /// A turret gun's slave ("HMS" / "TGP", `Stores::gun_slave`).
    pub gun_slave: Option<&'static str>,
    pub message: Option<String>,
    /// The throttle setting (percent; past 100 the afterburner) while it is changing or the
    /// afterburner is on.
    pub throttle: Option<i32>,
    pub accel: u8,
    pub training: bool,
    /// Tracking camera selected on the right MFD: camera sight cross.
    pub camera_sight: bool,
    pub gun_lead: (i32, i32),
    pub cues: HudCues,
    /// Aircraft attitude and direction of flight (Bevy frame).
    pub orientation: Quat,
    pub path_dir: Vec3,
    pub mach: f32,
    /// Angle of attack, degrees.
    pub aoa: f32,
    /// Height above the ground, feet.
    pub radar_alt: f32,
    /// The autopilot follows the terrain ("TF" under the radar altitude).
    pub terrain_following: bool,
    /// Current waypoint: (number, km, seconds to go at the current speed) and its direction
    /// from the cockpit eye (Bevy frame, not normalised).
    pub steerpoint: Option<(usize, f32, f32)>,
    pub steerpoint_dir: Option<Vec3>,
    /// Where the targeting pod looks on the ground, from the cockpit eye (Bevy frame, not
    /// normalised), else along its sight, while it is up.
    pub tgp_dir: Option<Vec3>,
    /// Lock range of the selected weapon (km), range to the locked target (km).
    pub weapon_range_km: Option<f32>,
    pub target_range_km: Option<f32>,
    /// ILS on and a runway end ahead: the deviations from its approach (degrees): localizer
    /// (positive = right of the centreline) and glideslope (positive = above the glide path).
    pub ils: Option<(f32, f32)>,
    /// A helicopter's readouts (`modern`: torque and rotor speed instead of g and Mach, a hover
    /// drift vector instead of the flight path marker at low speed).
    pub heli: Option<HeliHud>,
    /// A V/STOL type's readouts (`modern`: the nozzle angle, and jet-borne the hover drift
    /// vector at low speed).
    pub vtol: Option<VtolHud>,
    /// The F-14's radar and missile cues (`modern`'s air-to-air symbols).
    pub tomcat: Option<TomcatHud>,
}

/// The F-14's HUD cues from its AWG-9 (`tomcat::avionics` fills them).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TomcatHud {
    /// The radar's mode as the displays name it.
    pub mode: &'static str,
    /// An ACM mode's scan against the nose (drawn on the glass).
    pub acm: Option<AcmScan>,
    /// Track while scan: the track the next Phoenix goes for (its direction from the aircraft
    /// in the world, its range in km and its number).
    pub next: Option<(Vec3, f32, u16)>,
    /// A single target track's closing speed (knots).
    pub closure: Option<f32>,
    /// Our radar missiles in flight: each one's seconds to go (negative: to its seeker coming
    /// on, positive: to impact).
    pub in_flight: Vec<f32>,
    /// The time of day (seconds), for the Zulu and arrival times.
    pub clock: f32,
    /// The altitude (thousands of feet) of the single target track's or the next shot's target.
    pub target_alt: Option<f32>,
    /// The DISPLAYS panel's steering mode: the HUD's take-off, cruise, A/A, A/G or landing
    /// picture.
    pub steer: crate::tomcat::SteerMode,
    /// The landing picture's glide slope (degrees under the horizon): the ILS's or, with the
    /// HUD's AWL knob at ACL, the carrier's.
    pub glide_deg: f32,
    /// The DISPLAYS panel's HUD DCLT switch: only the heading scale, the speed, the altitude,
    /// the horizon and the weapons' symbols.
    pub declutter: bool,
}

/// An ACM mode's scan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AcmScan {
    /// A beam along the nose of this half width (rad).
    Boresight(f32),
    /// A vertical strip of this half width from this elevation to that off the nose (rad).
    Vertical(f32, f32, f32),
    /// The wide scan ahead.
    Wide,
}

/// A V/STOL type's HUD readouts.
#[derive(Debug, Clone, Copy, Default)]
pub struct VtolHud {
    /// Nozzle angle down from aft, degrees.
    pub nozzle: f32,
    /// Speed over the ground in the aircraft's heading frame (knots, x right, y ahead).
    pub drift: Vec2,
}

/// A helicopter's HUD readouts.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeliHud {
    /// Engine torque and rotor speed, percent.
    pub torque: f32,
    pub rotor: f32,
    /// Ground speed over the ground in the aircraft's heading frame (knots, x right, y ahead).
    pub drift: Vec2,
}

#[derive(SystemParam)]
pub struct HudParams<'w, 's> {
    pub aircraft: Query<'w, 's, (&'static Aircraft, &'static WorldPos), With<Player>>,
    pub state: Res<'w, HudState>,
    pub messages: Res<'w, HudMessages>,
    pub stores: Res<'w, Stores>,
    pub waypoints: Res<'w, Waypoints>,
    pub lead: Res<'w, GunLead>,
    pub cues: Res<'w, HudCues>,
    pub tod: Res<'w, crate::palette::TimeOfDay>,
    pub time: Res<'w, Time>,
    pub cam: Option<Res<'w, crate::mfd::TrackCam>>,
    pub settings: Res<'w, crate::settings::Settings>,
    pub mfd: Option<Res<'w, crate::mfd::MfdState>>,
    pub papi: Option<Res<'w, crate::scenery::PapiSites>>,
    pub theater: Option<Res<'w, crate::world::Theater>>,
    pub anchors: Option<Res<'w, crate::cockpit3d::levers::CockpitAnchors>>,
    pub tomcat: Option<Res<'w, crate::tomcat::avionics::TomcatScene>>,
}

/// (temperature ratio, speed of sound in ft/s) at an altitude in feet (standard atmosphere).
pub(crate) fn speed_of_sound(h: f32) -> (f32, f32) {
    let theta = 1.0 - 6.875_6e-6 * h.clamp(0.0, 36089.0);
    (theta, 1116.4 * theta.sqrt())
}

/// Blink frame parity, flipping 8 times a second.
pub fn blink(time: &Time) -> bool {
    (time.elapsed_secs() * 8.0) as u32 & 1 == 1
}

impl HudParams<'_, '_> {
    pub fn frame(&self, camera_sight: bool) -> Option<HudFrame> {
        let (a, pos) = self.aircraft.single().ok()?;
        let (h, p, r) = a.euler();
        // Avionics damage also takes out the INS waypoint cue.
        let bearing = self
            .waypoints
            .target()
            .filter(|_| !a.damage.autopilot_failed)
            .map(|wp| waypoint_bearing(pos, wp));
        let bay = self.stores.bays.get(self.stores.selected).filter(|_| !self.stores.gun_selected);
        let knots = a.knots();
        let (_, sound) = speed_of_sound(a.altitude);
        let path = a.path_dir();
        let body = a.orientation.inverse() * path;
        let eye = pos.0 + (a.orientation * self.settings.cockpit_eye()).as_dvec3();
        let steer = self.waypoints.target().filter(|_| !a.damage.autopilot_failed).map(|wp| {
            let alt = self.theater.as_ref().map_or(a.ground_altitude as f64, |t| {
                t.ground_wu(wp.east, wp.north, a.ground_altitude, a.over_deck)
            });
            let d = crate::world::wu_to_bevy(wp.east, wp.north, alt) - eye;
            let km = (d.x.hypot(d.z) / 1000.0) as f32;
            // Time to go at the speed over the ground.
            let ms = a.ground_knots() * 0.5144;
            // (A markpoint flown to by its own number.)
            let n = if self.waypoints.mark.is_some() {
                self.waypoints.mark_number
            } else {
                self.waypoints.current
            };
            (
                (n, km, if ms > 1.0 { km * 1000.0 / ms } else { 0.0 }),
                d.as_vec3(),
            )
        });
        let ils =
            self.mfd.as_ref().filter(|m| m.ils).zip(self.papi.as_ref()).and_then(|(_, papi)| {
                let eye = pos.0 + (a.orientation * self.settings.cockpit_eye()).as_dvec3();
                let (site, along, lateral) =
                    crate::scenery::approach_to(&papi.0, bevy::math::DVec2::new(eye.x, -eye.z), h)?;
                let loc = lateral.atan2(along).to_degrees();
                // The height over the runway (it may stand on a hill).
                let field = self
                    .theater
                    .as_ref()
                    .map_or(0.0, |t| t.hills.ground_m(site.aim.x, site.aim.y) as f64);
                let gs = (eye.y - field).max(0.0).atan2(along).to_degrees()
                    - crate::scenery::GLIDE_PATH_DEG;
                Some((loc as f32, gs as f32))
            });
        let tomcat = self
            .tomcat
            .as_ref()
            .filter(|_| self.settings.aircraft == crate::aircraft::AircraftKind::F14)
            .and_then(|t| t.hud.clone());
        Some(HudFrame {
            ils,
            tomcat,
            scale: self.settings.hud_scale(),
            classic_scale: self.settings.classic_hud_scale(),
            field_bottom: self.anchors.as_ref().and_then(|a| a.hud_glass_bottom).and_then(|p| {
                modern::glass_row(p - self.settings.seat_offset(), self.settings.hud_scale())
            }),
            field_top: self.anchors.as_ref().and_then(|a| a.hud_glass_top).and_then(|p| {
                modern::glass_row(p - self.settings.seat_offset(), self.settings.hud_scale())
            }),
            state: self.state.clone(),
            knots: a.knots() as i32,
            alt: a.altitude.clamp(0.0, 65535.0) as i32,
            heading: to_bam(h) as i32 as u16,
            pitch: to_bam(p) as i32 as i16,
            roll: to_bam(r) as i32 as i16,
            gees: a.gees as i32,
            stall_knots: (a.stall_speed / 27.0) as i32,
            climb: a.climb_rate as i32,
            fpm: a.fpm as i32,
            gear_down: a.gear_down,
            night_mission: self.tod.night_mission,
            blink: blink(&self.time),
            waypoint_bearing: bearing,
            weapon: bay.map(|b| (b.count, b.name.clone())),
            weapon_air_to_air: bay.is_some_and(|b| b.air_to_air),
            gun_rounds: self.stores.gun_rounds,
            gun_selected: self.stores.gun_selected,
            gun_slave: self.stores.gun_slave,
            message: (self.messages.timer > 0.0).then(|| {
                let text = &self.messages.text;
                if self.settings.classic_hud { text.tr_flight() } else { text.tr() }
            }),
            throttle: self
                .messages
                .throttle
                .filter(|&t| self.messages.throttle_timer > 0.0 || t > 100.0)
                .map(|t| t.round() as i32),
            accel: self.messages.accel,
            training: self.messages.training,
            camera_sight,
            gun_lead: self
                .cues
                .gun
                .and_then(|g| g.screen)
                .map_or((self.lead.x, self.lead.y), |(x, y)| ((x - 160) << 4, (y - 52) << 4)),
            cues: self.cues.clone(),
            orientation: a.orientation,
            path_dir: path,
            mach: knots * 1.6878 / sound,
            aoa: (-body.y).atan2(-body.z).to_degrees(),
            radar_alt: if self.state.radalt_off {
                f32::MAX
            } else {
                (a.altitude - a.radar_ground.unwrap_or(0.0).max(a.ground_altitude)).max(0.0)
            },
            terrain_following: a.terrain_following(),
            steerpoint: steer.map(|s| s.0),
            steerpoint_dir: steer.map(|s| s.1),
            // Where the pod looks on the ground, else (above the horizon) along its sight.
            tgp_dir: self.mfd.as_ref().and_then(|m| {
                m.av.sight_ground().map(|p| (p - eye).as_vec3()).or(m.av.sight_direction())
            }),
            weapon_range_km: bay.filter(|b| b.range_km > 0.0).map(|b| b.range_km),
            target_range_km: self.cam.as_ref().and_then(|c| c.range_km),
            vtol: self.settings.aircraft.spec().vtol.then(|| {
                let v = path * knots;
                VtolHud {
                    nozzle: a.nozzle.to_degrees(),
                    drift: Vec2::new(
                        v.dot(Vec3::new(h.cos(), 0.0, h.sin())),
                        v.dot(Vec3::new(h.sin(), 0.0, -h.cos())),
                    ),
                }
            }),
            heli: self.settings.aircraft.spec().helicopter.then(|| {
                let v = path * knots;
                let ahead = Vec3::new(h.sin(), 0.0, -h.cos());
                let right = Vec3::new(h.cos(), 0.0, h.sin());
                HeliHud {
                    torque: a.torque() * 100.0,
                    rotor: a.rotor_speed() * 100.0,
                    drift: Vec2::new(v.dot(right), v.dot(ahead)),
                }
            }),
        })
    }
}

#[cfg(test)]
mod route_tests {
    use super::*;

    fn wps(n: usize, anchors: Vec<usize>) -> Waypoints {
        Waypoints::planned(vec![Waypoint { east: 0.0, north: 0.0 }; n], anchors)
    }

    #[test]
    fn objectives_follow_the_planned_route() {
        // The mission's own 4 points: the objective waypoints as they are.
        let w = wps(4, vec![]);
        assert_eq!([1, 2, 3].map(|k| w.for_mission_waypoint(k)), [1, 2, 3]);
        let w = wps(4, vec![0, 1, 2, 3]);
        assert_eq!([1, 2, 3].map(|k| w.for_mission_waypoint(k)), [1, 2, 3]);
        // N1 P N2 S N3 L: after the primary the planned N2, after both targets N3.
        let w = wps(6, vec![0, 1, 3, 5]);
        assert_eq!([1, 2, 3].map(|k| w.for_mission_waypoint(k)), [1, 2, 4]);
        // N1 P N2 L, no secondary: on to N2 after the primary, and no point of the secondary's.
        let w = wps(4, vec![0, 1, NO_POINT, 3]);
        assert_eq!([1, 2, 3].map(|k| w.for_mission_waypoint(k)), [1, 2, 2]);
        assert!(w.points.get(w.anchors[2]).is_none());
    }

    #[test]
    fn a_planned_route_starts_unedited_with_nothing_passed() {
        let w = wps(4, vec![]);
        assert_eq!(w.passed, [false; 4]);
        assert_eq!(w.initial.len(), 4);
        assert!(!w.editing);
        assert_eq!((w.current, w.mission_current), (0, 0));
    }

    #[test]
    fn a_short_route_is_not_passed_all_at_once() {
        // A logistics sortie: midpoint, the site twice and the base, all within a few km.
        let km = 1000.0 / crate::world::WU;
        let p = |e: f64, n: f64| Waypoint { east: e * km, north: n * km };
        let mut app = App::new();
        app.insert_resource(Waypoints::planned(
            vec![p(2.0, 2.0), p(5.0, 1.0), p(5.0, 1.0), p(0.0, 0.0)],
            vec![],
        ));
        app.init_resource::<HudMessages>();
        app.add_systems(Update, advance_waypoints);
        let at = |e: f64, n: f64| WorldPos(crate::world::wu_to_bevy(e * km, n * km, 0.0));
        let player =
            app.world_mut().spawn((Player, at(0.0, 0.0), Aircraft::new_on_runway(10000.0))).id();
        let state = |app: &App| {
            let w = app.world().resource::<Waypoints>();
            (w.current, w.passed.iter().filter(|&&p| p).count())
        };
        // On the runway at the base: nothing is reached yet.
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(state(&app), (0, 0));
        // Over the midpoint: on to the site, and no further.
        *app.world_mut().get_mut::<WorldPos>(player).unwrap() = at(2.0, 2.0);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(state(&app), (1, 1));
        // Selecting the passed midpoint again keeps it selected.
        app.world_mut().resource_mut::<Waypoints>().current = 0;
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(state(&app), (0, 1));
    }
}

#[cfg(test)]
mod recon_tests {
    use super::*;
    use stealth_sim::PhotoNeeds;

    #[test]
    fn recon_line_names_the_range_to_get_to() {
        let cue = |range_km, max_km, in_view, needs| ReconCue { range_km, max_km, in_view, needs };
        let far = cue(5.71, Some(5.69), false, PhotoNeeds::Nothing);
        assert_eq!(far.text("TGP"), "PHOTO 5.8 KM / MAX 5.6");
        let off = cue(3.0, None, false, PhotoNeeds::BayOpen);
        assert_eq!(off.text("TGP"), "PHOTO 3.0 KM / AIM AT TGT  OPEN BAY");
        let near = cue(2.0, Some(4.0), true, PhotoNeeds::CameraPage);
        assert_eq!(near.text("CAMERA"), "TARGET IN VIEW  CAMERA PAGE");
        let ready = cue(2.0, Some(4.0), true, PhotoNeeds::Nothing);
        assert_eq!(ready.text("TGP"), "TARGET IN VIEW - SHOOT");
    }
}
