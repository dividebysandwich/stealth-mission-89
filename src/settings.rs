//! Command-line settings, app states and the mission setup handed from the menu to the flight.

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    /// Theater selector and mission generator.
    #[default]
    Menu,
    /// `--viewer`: model browser.
    Viewer,
    Flight,
    /// Mission results after a flight.
    Debrief,
}

/// Ordering of the setup done when entering the flight (or viewer).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SetupSet {
    /// Makes sure a mission exists and fills `MissionSetup` from it.
    Mission,
    Palette,
    World,
    Spawn,
}

/// The world is drawn: in flight, or behind the menu (menu_scene.rs).
pub fn world_shown(
    state: Res<State<AppState>>,
    scene: Option<Res<crate::menu_scene::MenuScene>>,
) -> bool {
    *state.get() == AppState::Flight || scene.is_some()
}

pub fn configure(app: &mut App) {
    for s in [AppState::Flight, AppState::Viewer] {
        app.configure_sets(
            OnEnter(s),
            (SetupSet::Mission, SetupSet::Palette, SetupSet::World, SetupSet::Spawn).chain(),
        );
    }
}

/// The tracker zoom's fields of view (degrees, vertical) by default: centred, leaned in, leaned
/// back; and the range each may be set in.
pub const TRACKING_FOV: (f32, f32, f32) = (65.0, 30.0, 90.0);
pub const TRACKING_FOV_RANGE: std::ops::RangeInclusive<f32> = 15.0..=120.0;

/// When spoken orders are listened for, once the speech model is there (`voice_command`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum VoiceOrders {
    Off,
    /// While the voice order key is held.
    #[default]
    Key,
    /// Whenever somebody speaks (and while the key is held).
    Auto,
}

#[derive(Resource, Debug, Clone)]
pub struct Settings {
    /// Modern shading: subtle directional shading, smooth haze.
    pub modern_shading: bool,
    /// MSAA anti-aliasing, on unless `--no-msaa`.
    pub msaa: bool,
    pub initial_state: AppState,
    /// `--vr`: OpenXR headset (chosen at launch; falls back to the window without a runtime).
    pub vr: bool,
    /// Sun shadows (cockpit and world).
    pub shadows: bool,
    /// How finely the volumetric clouds are drawn (`weather::CloudQuality`).
    pub cloud_quality: crate::weather::CloudQuality,
    /// Local lights: cockpit flood/display lights, explosions, plumes, runway lights.
    pub local_lights: bool,
    /// VR: the scenery's detail follows the frame rate (`scenery::budget`), on unless
    /// `--no-auto-detail`.
    pub vr_auto_detail: bool,
    /// Distant town range (metres); farmland interpolates from 24 to 30 km with it.
    pub scenery_distance: f32,
    /// City lamps, windows and beacons, streamed independently of buildings (metres).
    pub city_light_distance: f32,
    /// `--render-scale <0.5..1>`: the 3D view drawn at this share of the window's resolution in
    /// each direction and stretched to it (`render_scale.rs`; not in VR); the menus and the
    /// interface stay sharp.
    pub render_scale: f32,
    /// `--continuous-time`: the sun and moon move with the mission clock, the palette follows
    /// the sun, moonlight sets the enemy's night sight (sky.rs); off, the classic drift.
    pub continuous_time: bool,
    /// `--sun-moon`: without continuous time of day, the sky still shows the sun by day and the
    /// moon and stars by night (sky.rs).
    pub sun_moon: bool,
    /// `--classic-avionics`: the classic MFD pages (MAP/TAC left, camera/WAY/WPN/ORD right)
    /// instead of the modern formats (HSD, HARM, targeting pod, MAP, SMS on either MFD).
    pub classic_avionics: bool,
    /// `--classic-hud`: the classic low-resolution HUD instead of the F-16 style one.
    pub classic_hud: bool,
    /// `--classic-flight`: the classic flight model instead of the modern aerodynamic one
    /// (the default for `--script` runs unless `--modern-flight` is given).
    pub classic_flight: bool,
    /// Auto trim, on unless `--no-auto-trim`: with the stick released, the trim holds the
    /// attitude (helicopters, the classic model) or takes out what damage puts out of trim.
    pub auto_trim: bool,
    /// `--no-crashes`: crash protection (auto pull-up, no ground crashes, collisions bounce).
    pub no_crashes: bool,
    /// `--keep-time-accel`: the time acceleration no longer stops when a radar detects the
    /// aircraft, a weapon is released or the aircraft is shot down; only the TIME button and
    /// Shift-Z / Shift-X change it.
    pub keep_time_accel: bool,
    /// `--realistic-damage`: realistic weapon damage instead of the classic
    /// (`stealth_sim::SimOptions::realistic_damage`).
    pub realistic_damage: bool,
    /// Realistic missile guidance (`stealth_sim::SimOptions::realistic_guidance`); off with
    /// `--classic-guidance`.
    pub realistic_guidance: bool,
    /// The AI's jets fly a flight model and defend against missiles
    /// (`stealth_sim::SimOptions::realistic_ai_flight`); off with `--classic-ai-flight`.
    pub realistic_ai_flight: bool,
    /// Rolling hills and highlands on the ground; the classic flat ground with
    /// `--classic-terrain` (`stealth_sim::SimOptions::classic_terrain`).
    pub realistic_terrain: bool,
    /// Every flight is recorded as an ACMI file (`recordings::record`); off with
    /// `--no-recording` (`--tacview`: on whatever the options say).
    pub auto_record: bool,
    /// The main menu asks the game's site for a newer version (`update_check`); off with
    /// `--no-update-check`.
    pub update_check: bool,
    /// `--wingmen <n>` (`--wingman`: 1): how many AI wingmen (0-3) come along (single, career
    /// and campaign missions).
    pub wingmen: u8,
    /// `--apron-start`: the aircraft starts on the apron and taxies out to the runway (else
    /// lined up on it; single, career and campaign missions).
    pub apron_start: bool,
    /// `--cold-start`: an aircraft with a start procedure (`AircraftKind::cold_startable`)
    /// starting on the apron has its engines, power and avionics off (`viper`, `cold`).
    pub cold_start: bool,
    /// `--tacview-real-time`: the flight is sent to Tacview while it is flown
    /// (tacview_real_time.rs).
    pub tacview_real_time: bool,
    /// `--tacview-address <ip[:port]|port>`: where the Tacview session is hosted.
    pub tacview_address: std::net::SocketAddr,
    /// `--tacview-password <text>`: the password Tacview must give to join.
    pub tacview_password: Option<String>,
    /// `--air-defence`: low-level air defences (`stealth_sim::SimOptions::air_defence`).
    pub air_defence: bool,
    /// `--head-tracking`: TrackIR-style head tracking through OpenTrack (desktop, `headtrack`).
    pub head_tracking: bool,
    /// How the mouse flies the aircraft in mouse flight.
    pub mouse_flight_mode: crate::mouse_flight::MouseFlightMode,
    /// The right mouse button still looks around and zooms in the cockpit while a head tracker
    /// sends (on by default).
    pub tracking_mouse_look: bool,
    /// The 2D forward cockpit view looks level with the horizon while a head tracker sends,
    /// without the usual tilt down to the panel (on by default, `--tracking-tilt` turns it off).
    pub tracking_level_view: bool,
    /// Leaning towards the screen narrows the cockpit view, leaning back widens it, while a
    /// head tracker sends (`--tracking-zoom`; the lean then no longer moves the eye).
    pub tracking_zoom: bool,
    /// The cockpit view's vertical field of view (degrees) with the head centred, leaned
    /// fully in and leaned fully back (`tracking_zoom`).
    pub tracking_fov_default: f32,
    pub tracking_fov_min: f32,
    pub tracking_fov_max: f32,
    /// `--vr-cockpit-scale <percent>`: size of the cockpit (and the world) in the headset,
    /// 100% = the flown aircraft's `AircraftSpec::vr_scale`.
    pub vr_cockpit_scale: f32,
    /// `--aircraft f117|f16`: the flown aircraft.
    pub aircraft: crate::aircraft::AircraftKind,
    /// Tooltips over the cockpit's parts (in-flight menu; on by default).
    pub tooltips: bool,
    /// Name labels over the other players' aircraft in multiplayer (on by default).
    pub player_labels: bool,
    /// The liveries other players painted themselves (else their aircraft wear the theater's).
    pub other_liveries: bool,
    /// Icons over the units in sight, near and far (`crate::unit_icons`; off by default).
    pub unit_icons: bool,
    /// The labels' and the icons' size (1: 100%).
    pub player_label_size: f32,
    /// `--seat-height <cm>`: how much higher (m; negative: lower) the eye sits in the cockpit than the aircraft's
    /// (`cockpit_eye`), on the desktop and in VR.
    pub seat_height: f32,
    /// In the aircraft's gunner's cockpit (the AH-64's front seat), not the pilot's: its
    /// cockpit and eye (`cockpit`, `cockpit_origin`). Set while he sits there.
    pub gunner_cockpit: bool,
    /// At the aircraft's cabin console (the MH-60R's sensor operator's): its eye.
    pub asw_console: bool,
    /// Air traffic control's radio calls (`atc.rs`; on by default).
    pub atc: bool,
    /// The coop radio (`voice`): push-to-talk on, the voices' volume (0..1), the microphone's
    /// gain and its device (empty: the default one).
    pub voice: bool,
    pub voice_volume: f32,
    /// The spoken ATC's own volume (0..1), under the radio's.
    pub atc_volume: f32,
    pub mic_gain: f32,
    pub mic_device: String,
    /// The radio calls said instead of picked (`voice_command`), and in English whatever the
    /// game's language.
    pub voice_orders: VoiceOrders,
    pub voice_orders_english: bool,
    /// The radio menu and calls on the message panel in English, as the voices say them,
    /// whatever the game's language (`radio_language`).
    pub radio_in_english: bool,
    /// The spoken ATC (`tts`): the controllers' voice and the pilot's (empty: text only) and
    /// the speaker of a multi-speaker voice; each station its own speaker of the controllers'.
    pub atc_voice: String,
    pub atc_speaker: u32,
    pub pilot_voice: String,
    pub pilot_speaker: u32,
    pub atc_vary_station: bool,
    /// Sound volumes (0..1): everything, then the engine, the other effects and the warnings
    /// (`sound::Mix`).
    pub master_volume: f32,
    pub engine_volume: f32,
    pub effects_volume: f32,
    pub warning_volume: f32,
    /// The main menu's music.
    pub music_volume: f32,
    /// The radar warning tones: their volume (a part of the warnings') and which sound.
    pub rwr_volume: f32,
    pub rwr_tones: crate::sound::RwrTones,
    /// The engine sounds muffled inside the aircraft (`sound::muffle`).
    pub engine_low_pass: bool,
    /// `--lang <code>`: the language of the menus and messages (OPTIONS; the system's by
    /// default).
    pub language: stealth_i18n::Language,
    /// The atmosphere effects' switches (`--effects`).
    pub effects: crate::effects::Effects,
    /// GIF recording (`gif_recorder`): percent of the window's size, frames per second.
    pub gif_scale: u8,
    pub gif_fps: u8,
    /// The helmet-mounted display: always on, blanked while the head looks through the HUD,
    /// or off (`Action::HmdMode`, `hmd`).
    pub hmd_mode: crate::hmd::HmdMode,
    /// The modern HUD's and the helmet display's symbology colour (`Action::HudColour`).
    pub hud_colour: crate::cockpit3d::hud_glass::HudColour,
    /// The window fills the screen (`fullscreen.rs`; kept in `window.json`, not the
    /// preferences).
    pub fullscreen: bool,
    /// Frames wait for the screen's refresh (off with `--novsync`).
    pub vsync: bool,
    /// The most frames a second (0: no limit), on the desktop outside VR.
    pub fps_cap: u16,
    /// The menus' size (`menu::apply_ui_zoom`), `UI_SCALE_RANGE`.
    pub ui_scale: f32,
    /// How far the engine and the effects go down while the radio speaks (0: not at all, 1:
    /// silent; `sound::duck_under_radio`).
    pub radio_ducking: f32,
    /// After this player's weapon destroys something, a few seconds of it (`camera::KillCam`).
    pub kill_cam: bool,
    /// The gamey kill cues: a confirmation chime, the kill list, the stick's, the VR
    /// controllers' and the gamepad's jolt (`kill_feedback`).
    pub hit_feedback: bool,
}

/// The menus' size range (`Settings::ui_scale`).
pub const UI_SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.75..=2.0;
/// The frame rate limits offered (0: none).
pub const FPS_CAPS: [u16; 7] = [0, 30, 45, 60, 90, 120, 144];

/// Default VR cockpit size.
pub const DEFAULT_VR_COCKPIT_SCALE: f32 = 1.0;
/// Range of the VR cockpit size.
pub const VR_COCKPIT_SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.7..=1.5;

/// Default and range of the player labels' size.
pub const DEFAULT_PLAYER_LABEL_SIZE: f32 = 0.5;
pub const PLAYER_LABEL_SIZE_RANGE: std::ops::RangeInclusive<f32> = 0.1..=2.0;
/// The seat height's range (m, `Settings::seat_height`).
pub const SEAT_HEIGHT_RANGE: std::ops::RangeInclusive<f32> = -0.15..=0.15;
/// The coop radio microphone's gain, lowest and highest.
pub const MIC_GAIN_RANGE: (f32, f32) = (0.25, 4.0);

/// Scenery and city-light streaming distances: main's default through the extended range.
pub const DEFAULT_SCENERY_DISTANCE: f32 = 7000.0;
pub const SCENERY_DISTANCE_RANGE: std::ops::RangeInclusive<f32> = 7000.0..=30_000.0;

/// The render scale's range and its steps (`Settings::render_scale`).
pub const RENDER_SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.5..=1.0;
pub const RENDER_SCALE_STEP: f32 = 0.05;

/// A render scale within its range, on a step.
pub fn render_scale(r: f32) -> f32 {
    let r = if r.is_finite() { r } else { 1.0 };
    ((r / RENDER_SCALE_STEP).round() * RENDER_SCALE_STEP)
        .clamp(*RENDER_SCALE_RANGE.start(), *RENDER_SCALE_RANGE.end())
}

/// What the next flight looks like (filled by the menu or command-line flags).
#[derive(Resource, Debug, Clone)]
pub struct MissionSetup {
    /// Theater id (lower case, e.g. "central_europe").
    pub theater: String,
    pub night: bool,
    /// Time-of-day seed n (palette starts 2n steps along).
    pub tod_seed: u8,
    /// World name of the takeoff base (None = first airbase).
    pub start_base: Option<String>,
    /// Exact start position from a generated mission (else the base is used).
    pub start: Option<StartPose>,
    /// Debug free camera instead of the aircraft.
    pub freecam: bool,
    /// Sky of the flight's mission (None: rolled from the mission seed).
    pub weather: Option<stealth_mission::Sky>,
    /// Its kind of sky (None: one fitting the place and time).
    pub regime: Option<stealth_mission::Regime>,
    /// Coverage of the weather's main cloud layer (None: rolled).
    pub cloud_cover: Option<u8>,
    /// Wind strength (None: one fitting the sky).
    pub wind: Option<stealth_mission::WindLevel>,
}

/// Aircraft start position and heading (world units, radians clockwise from north).
#[derive(Debug, Clone, Copy)]
pub struct StartPose {
    pub east_wu: f64,
    pub north_wu: f64,
    pub heading: f32,
    pub carrier: bool,
    /// On a carrier: the catapult it starts on (`PlayerState::catapult`; 0 none).
    pub catapult: u8,
    /// In the air (a custom mission's start): altitude (feet) and speed (knots).
    pub airborne: Option<(f32, f32)>,
}

/// `--weather random|clear|scattered|broken|overcast|storm` (default random).
pub fn weather_arg(args: &[String]) -> Option<stealth_mission::Sky> {
    get(args, "--weather").and_then(|s| stealth_mission::Sky::parse(&s))
}

/// `--weather <kind of sky>`: one of a preset's kinds (`stealth_mission::Regime`).
pub fn regime_arg(args: &[String]) -> Option<stealth_mission::Regime> {
    get(args, "--weather").and_then(|s| stealth_mission::Regime::parse(&s))
}

/// `--wind random|calm|light|moderate|strong|gale` (default random: fitting the sky).
pub fn wind_arg(args: &[String]) -> Option<stealth_mission::WindLevel> {
    get(args, "--wind").and_then(|s| stealth_mission::WindLevel::parse(&s))
}

/// `--cloud-cover <percent>`: coverage of the main cloud layer.
pub fn cover_arg(args: &[String]) -> Option<u8> {
    get(args, "--cloud-cover").and_then(|s| s.parse::<u8>().ok()).map(|c| c.min(100))
}

/// `--lang <code>`.
pub fn language_arg() -> Option<stealth_i18n::Language> {
    get(&args(), "--lang").and_then(|s| stealth_i18n::Language::parse(&s))
}

/// The system's language if the game has it, else English. The browser build starts in English
/// and offers the browser's language (`i18n::language_offer`).
pub fn system_language() -> stealth_i18n::Language {
    #[cfg(not(target_arch = "wasm32"))]
    return sys_locale::get_locale()
        .and_then(|l| stealth_i18n::Language::parse(&l))
        .unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    stealth_i18n::Language::default()
}

/// The browser's language if the game has it and it is not English.
#[cfg(target_arch = "wasm32")]
pub fn browser_language() -> Option<stealth_i18n::Language> {
    use stealth_i18n::Language;
    let locale = web_sys::window()?.navigator().language()?;
    Language::parse(&locale).filter(|&l| l != Language::En && l != Language::Pseudo)
}

fn args() -> Vec<String> {
    std::env::args().collect()
}

fn get(args: &[String], f: &str) -> Option<String> {
    args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned()
}

/// The F-14 pilot's 2D camera off the seat's eye (`Settings::desk_view`): its lean forward to
/// the narrow combiner and its drop (metres), and its tilt down (radians, on top of the
/// cockpit view's own) that brings the top of the panel under the HUD into the picture.
const F14_DESK_VIEW: DeskView = DeskView { lean: 0.20, drop: 0.05, pitch: 0.21 };
/// The F-14 RIO's: tilted down to his whole panel, the TID and the panels under it.
const F14_RIO_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.47 };

/// The Tornado pilot's: tilted down a little, the HUD still whole under the windscreen's arch
/// and the head-down display in the picture.
const TORNADO_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.17 };
/// The Tornado's weapon systems officer's: tilted down to his displays.
const TORNADO_WSO_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.36 };

/// The F-111 pilot's: tilted down a little to his instruments, the HUD still whole.
const F111_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.17 };
/// The F-111's weapon systems officer's: tilted down to his displays.
const F111_WSO_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.36 };

/// The F-4E pilot's: a little forward to the gunsight's small combiner on the glare shield, not
/// down (the caged reticle's ring stays whole over the sight's head), tilted down to the radar
/// scope and the flight instruments.
const F4E_DESK_VIEW: DeskView = DeskView { lean: 0.10, drop: 0.0, pitch: 0.22 };
/// The F-4E's weapon systems officer's: tilted down to his radar scope and instruments.
const F4E_WSO_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.36 };

/// The F-15E's weapon systems officer's: tilted down to his four displays and the standby row
/// under them, the arch and the pilot's headbox still in the picture.
const F15E_WSO_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.36 };
/// The F-15E pilot's: tilted down to the whole panel, the lower MPCD's bottom buttons above
/// the stick, the HUD over it. Only 2 cm under the design eye: the HUD's symbols are collimated
/// and the combiner glass is a window onto them, so from lower down its lower edge rises over
/// the flight path marker on an approach and the glare shield hides the symbology's lower half.
const F15E_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.02, pitch: 0.15 };

/// The F-117A pilot's in the modern cockpit: well forward to its small combiner, tilted down
/// to keep the displays and the flight instruments in the picture.
const F117_DESK_VIEW: DeskView = DeskView { lean: 0.36, drop: 0.0, pitch: 0.21 };

/// The Typhoon pilot's: tilted down a little more than the default, the centre MHDD's bottom
/// keys over the stick, the HUD still in the picture.
const TYPHOON_DESK_VIEW: DeskView = DeskView { lean: 0.0, drop: 0.0, pitch: 0.06 };
/// How much smaller the classic HUD is drawn on the combiners it would hang over
/// (`classic_hud_scale`).
const TYPHOON_CLASSIC_HUD_FIT: f32 = 1.3;
const F16_CLASSIC_HUD_FIT: f32 = 1.2;
const AH64_CLASSIC_HUD_FIT: f32 = 1.3;
const CH47_CLASSIC_HUD_FIT: f32 = 1.3;
const F15E_CLASSIC_HUD_FIT: f32 = 1.2;
/// In VR the eye is at the design eye, higher than the 2D camera (`F15E_DESK_VIEW`).
const F15E_VR_CLASSIC_HUD_FIT: f32 = 1.45;

/// Where an aircraft's 2D camera sits and looks relative to the seat's eye.
#[derive(Clone, Copy, Default)]
struct DeskView {
    lean: f32,
    drop: f32,
    pitch: f32,
}

impl Settings {
    /// The language the radio's menu and calls are written in.
    pub fn radio_language(&self) -> stealth_i18n::Language {
        if self.radio_in_english { stealth_i18n::Language::En } else { stealth_i18n::language() }
    }

    /// The cockpit flown: the aircraft's, or the gunner's seat.
    pub fn cockpit(&self) -> (crate::cockpit3d::layout::PanelStyle, &'static str) {
        match self.gunner_seat() {
            Some(g) => (g.style, g.model),
            None => self.aircraft.spec().cockpit,
        }
    }

    /// The gunner's cockpit he sits in (`gunner_cockpit`, if the aircraft has one).
    pub fn gunner_seat(&self) -> Option<&'static crate::aircraft::CrewSeat> {
        self.aircraft.spec().gunner_seat.as_ref().filter(|_| self.gunner_cockpit)
    }

    /// The MFDs are the high-resolution ones (every cockpit but the classic one, which has them
    /// too with the modern avionics).
    pub fn hires_displays(&self) -> bool {
        self.cockpit().0 != crate::cockpit3d::layout::PanelStyle::Classic || !self.classic_avionics
    }

    /// Modern HUD scale (canvas pixels per unit of the tangent plane) of the aircraft, on the
    /// screen or in VR; the classic cockpit's large combiner (the F-117A's) has the modern
    /// HUD's own.
    pub fn hud_scale(&self) -> f32 {
        let spec = self.aircraft.spec();
        let (hud, vr) = if self.cockpit().0 == crate::cockpit3d::layout::PanelStyle::Classic {
            (crate::hud::modern::SCALE, 2.0 * crate::hud::modern::SCALE)
        } else {
            (spec.hud_scale, spec.vr_hud_scale)
        };
        if self.vr { vr } else { hud }
    }

    /// The classic HUD's scale (`hud::classic_zoom`): the modern HUD's, shrunk further on a
    /// combiner too small for the classic HUD's wide layout. The Typhoon's glass narrows
    /// towards its top, where the classic HUD's g readout and corners were cut off. The F-16's
    /// frame covered the ends of the weapon line and the tapes, and the AH-64's and the CH-47's
    /// glass ends above the weapon and gun lines (on the screen only: in VR their HUDs are drawn
    /// small enough). The F-15E's frame covered the heading tape.
    pub fn classic_hud_scale(&self) -> f32 {
        use crate::cockpit3d::layout::PanelStyle;
        let fit = match self.cockpit().0 {
            PanelStyle::Typhoon => TYPHOON_CLASSIC_HUD_FIT,
            PanelStyle::F16 => F16_CLASSIC_HUD_FIT,
            PanelStyle::Ah64 if !self.vr => AH64_CLASSIC_HUD_FIT,
            PanelStyle::Ch47 if !self.vr => CH47_CLASSIC_HUD_FIT,
            PanelStyle::F15e if self.vr => F15E_VR_CLASSIC_HUD_FIT,
            PanelStyle::F15e => F15E_CLASSIC_HUD_FIT,
            _ => 1.0,
        };
        self.hud_scale() * fit
    }

    /// The HUD glass canvas's scale: the classic HUD's or the modern HUD's, as chosen.
    pub fn hud_glass_scale(&self) -> f32 {
        if self.classic_hud { self.classic_hud_scale() } else { self.hud_scale() }
    }

    /// The eye point and cockpit in the aircraft frame: the design eye point, in VR raised to
    /// the aircraft's `vr_eye_height` above the ground as seen through the rig scale.
    pub fn cockpit_eye(&self) -> Vec3 {
        self.cockpit_origin() + self.seat_offset()
    }

    /// Where the cockpit is built round (aircraft frame): the eye before the seat height
    /// (`seat_offset`) moves it.
    pub fn cockpit_origin(&self) -> Vec3 {
        let spec = self.aircraft.spec();
        let mut eye = self.gunner_seat().map_or(spec.eye, |g| g.eye);
        if self.asw_console
            && let Some(c) = spec.console.as_ref()
        {
            eye = c.eye;
        }
        if self.vr
            && let Some(h) = spec.vr_eye_height
        {
            eye.y = eye.y.max(h / self.vr_rig_scale(false));
        }
        eye
    }

    /// The eye's move up from the cockpit origin for the seat height (aircraft frame).
    pub fn seat_offset(&self) -> Vec3 {
        let desk = self.desk_view();
        Vec3::Y * (self.seat_height - desk.drop) + Vec3::NEG_Z * desk.lean
    }

    /// The 2D forward cockpit view's extra tilt down (radians, negative is down).
    pub fn desk_pitch(&self) -> f32 {
        -self.desk_view().pitch
    }

    /// The 2D camera off the seat's eye: the F-14's pilot leans in to his narrow combiner so
    /// its symbols read at the screen's size, and looks down a little to the instruments.
    /// Its RIO looks down at his panel. The F-117A's pilot leans in to the modern cockpit's
    /// small combiner likewise (`AircraftSpec::hud_scale` is the symbols' size from there).
    fn desk_view(&self) -> DeskView {
        use crate::aircraft::AircraftKind;
        if self.vr || self.asw_console {
            return DeskView::default();
        }
        match self.aircraft {
            AircraftKind::F14 if self.gunner_seat().is_some() => F14_RIO_DESK_VIEW,
            AircraftKind::F14 => F14_DESK_VIEW,
            AircraftKind::Tornado if self.gunner_seat().is_some() => TORNADO_WSO_DESK_VIEW,
            AircraftKind::Tornado => TORNADO_DESK_VIEW,
            AircraftKind::F111 if self.gunner_seat().is_some() => F111_WSO_DESK_VIEW,
            AircraftKind::F111 => F111_DESK_VIEW,
            AircraftKind::F4E if self.gunner_seat().is_some() => F4E_WSO_DESK_VIEW,
            AircraftKind::F4E => F4E_DESK_VIEW,
            AircraftKind::F15E if self.gunner_seat().is_some() => F15E_WSO_DESK_VIEW,
            AircraftKind::F15E => F15E_DESK_VIEW,
            AircraftKind::F117 => F117_DESK_VIEW,
            AircraftKind::Typhoon => TYPHOON_DESK_VIEW,
            _ => DeskView::default(),
        }
    }

    /// Scale of the VR rig (the head offset) for the chosen cockpit size: the aircraft's, or at
    /// an air defence console (a room built life size) relative to life size.
    pub fn vr_rig_scale(&self, console: bool) -> f32 {
        let at_100 = if console { 1.0 } else { self.aircraft.spec().vr_scale };
        self.vr_cockpit_scale * at_100
    }

    /// Scale of the VR hand offsets: as the rig's, in the units of the cockpit frame
    /// (`AircraftSpec::cockpit_model_scale`, `cockpit3d::CONSOLE_MODEL_SCALE`).
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub fn vr_hand_scale(&self, console: bool) -> f32 {
        let model = if console {
            crate::cockpit3d::CONSOLE_MODEL_SCALE
        } else {
            self.aircraft.spec().cockpit_model_scale()
        };
        self.vr_rig_scale(console) / model
    }

    pub fn from_args() -> Self {
        let a = args();
        let has = |f: &str| a.iter().any(|x| x == f);
        let initial_state = if has("--viewer") {
            AppState::Viewer
        } else if has("--connect") || has("--host") || has("--load") {
            // Multiplayer test runs and saves go through the menu (`--theater` and `--script`
            // with them).
            AppState::Menu
        } else if has("--fly") || has("--freecam") || has("--theater") || has("--script") {
            AppState::Flight
        } else {
            AppState::Menu
        };
        let vr = has("--vr");
        Self {
            modern_shading: has("--modern"),
            msaa: !has("--no-msaa"),
            initial_state,
            vr,
            shadows: has("--shadows"),
            local_lights: has("--local-lights"),
            cloud_quality: get(&a, "--clouds")
                .and_then(|n| crate::weather::CloudQuality::parse(&n))
                .unwrap_or_default(),
            vr_auto_detail: !has("--no-auto-detail"),
            scenery_distance: DEFAULT_SCENERY_DISTANCE,
            city_light_distance: DEFAULT_SCENERY_DISTANCE,
            render_scale: get(&a, "--render-scale")
                .and_then(|r| r.parse().ok())
                .map_or(1.0, render_scale),
            continuous_time: has("--continuous-time"),
            sun_moon: has("--sun-moon"),
            classic_hud: has("--classic-hud"),
            classic_avionics: has("--classic-avionics"),
            classic_flight: has("--classic-flight") || (has("--script") && !has("--modern-flight")),
            auto_trim: !has("--no-auto-trim"),
            no_crashes: has("--no-crashes"),
            keep_time_accel: has("--keep-time-accel"),
            realistic_damage: has("--realistic-damage"),
            realistic_guidance: !has("--classic-guidance"),
            realistic_ai_flight: !has("--classic-ai-flight"),
            realistic_terrain: !has("--classic-terrain"),
            auto_record: has("--tacview") || !has("--no-recording"),
            update_check: !has("--no-update-check"),
            wingmen: get(&a, "--wingmen")
                .and_then(|n| n.parse::<u8>().ok())
                .unwrap_or(has("--wingman") as u8)
                .min(stealth_sim::wingman::MAX_WINGMEN),
            apron_start: has("--apron-start"),
            cold_start: has("--cold-start"),
            tacview_real_time: has("--tacview-real-time"),
            tacview_address: get(&a, "--tacview-address")
                .and_then(|s| crate::tacview_real_time::parse_address(&s))
                .unwrap_or(crate::tacview_real_time::DEFAULT_ADDRESS),
            tacview_password: get(&a, "--tacview-password").filter(|p| !p.is_empty()),
            air_defence: has("--air-defence"),
            head_tracking: has("--head-tracking"),
            mouse_flight_mode: default(),
            tracking_mouse_look: true,
            tracking_level_view: !has("--tracking-tilt"),
            tracking_zoom: has("--tracking-zoom"),
            tracking_fov_default: TRACKING_FOV.0,
            tracking_fov_min: TRACKING_FOV.1,
            tracking_fov_max: TRACKING_FOV.2,
            vr_cockpit_scale: get(&a, "--vr-cockpit-scale")
                .and_then(|s| s.parse::<f32>().ok())
                .map_or(DEFAULT_VR_COCKPIT_SCALE, |p| {
                    (p / 100.0)
                        .clamp(*VR_COCKPIT_SCALE_RANGE.start(), *VR_COCKPIT_SCALE_RANGE.end())
                }),
            aircraft: get(&a, "--aircraft")
                .and_then(|s| crate::aircraft::AircraftKind::parse(&s))
                .unwrap_or_default(),
            tooltips: true,
            player_labels: true,
            other_liveries: true,
            unit_icons: a.iter().any(|x| x == "--unit-icons"),
            player_label_size: DEFAULT_PLAYER_LABEL_SIZE,
            gunner_cockpit: false,
            asw_console: false,
            seat_height: get(&a, "--seat-height")
                .and_then(|s| s.parse::<f32>().ok())
                .map_or(0.0, |cm| {
                    (cm / 100.0).clamp(*SEAT_HEIGHT_RANGE.start(), *SEAT_HEIGHT_RANGE.end())
                }),
            atc: true,
            voice: true,
            voice_volume: 1.0,
            atc_volume: 1.0,
            mic_gain: 1.0,
            mic_device: String::new(),
            voice_orders: VoiceOrders::default(),
            voice_orders_english: false,
            radio_in_english: false,
            // `--atc-voice`/`--pilot-voice <name>[:speaker]` (test runs, which skip the prefs).
            atc_voice: voice_arg(&a, "--atc-voice").0,
            atc_speaker: voice_arg(&a, "--atc-voice").1,
            pilot_voice: voice_arg(&a, "--pilot-voice").0,
            pilot_speaker: voice_arg(&a, "--pilot-voice").1,
            atc_vary_station: true,
            master_volume: 1.0,
            engine_volume: 1.0,
            effects_volume: 1.0,
            warning_volume: 1.0,
            music_volume: 1.0,
            rwr_volume: 1.0,
            rwr_tones: Default::default(),
            engine_low_pass: true,
            language: language_arg().unwrap_or_else(system_language),
            effects: get(&a, "--effects")
                .map_or_else(Default::default, |l| crate::effects::Effects::parse(&l)),
            gif_scale: crate::gif_recorder::DEFAULT_SCALE,
            gif_fps: crate::gif_recorder::DEFAULT_FRAME_RATE,
            hmd_mode: Default::default(),
            hud_colour: Default::default(),
            fullscreen: crate::fullscreen::starts_fullscreen(),
            vsync: !has("--novsync"),
            fps_cap: get(&a, "--fps-cap").and_then(|c| c.parse().ok()).unwrap_or(0),
            ui_scale: 1.0,
            radio_ducking: crate::sound::DEFAULT_RADIO_DUCKING,
            kill_cam: a.iter().any(|x| x == "--kill-cam"),
            hit_feedback: !has("--no-hit-feedback"),
        }
    }
}

/// `<flag> <voice>[:<speaker>]`: the voice's name and speaker.
fn voice_arg(a: &[String], flag: &str) -> (String, u32) {
    let v = get(a, flag).unwrap_or_default();
    match v.split_once(':') {
        Some((name, n)) => (name.to_string(), n.parse().unwrap_or(0)),
        None => (v, 0),
    }
}

impl MissionSetup {
    pub fn from_args() -> Self {
        let a = args();
        Self {
            theater: get(&a, "--theater")
                .unwrap_or_else(|| "central_europe".into())
                .to_ascii_lowercase(),
            night: a.iter().any(|x| x == "--night"),
            tod_seed: get(&a, "--tod-seed").and_then(|s| s.parse().ok()).unwrap_or(6),
            start_base: get(&a, "--base"),
            start: None,
            freecam: a.iter().any(|x| x == "--freecam"),
            weather: weather_arg(&a),
            regime: regime_arg(&a),
            cloud_cover: cover_arg(&a),
            wind: wind_arg(&a),
        }
    }
}
