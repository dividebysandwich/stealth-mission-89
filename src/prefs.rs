//! This computer's settings (`config/` in the player's folder, `stealth_host::store`), and the
//! menu choices remembered between runs.

use bevy::prelude::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use stealth_mission::{MissionKind, Sky};

use crate::menu::MenuState;
use crate::settings::{
    DEFAULT_PLAYER_LABEL_SIZE, DEFAULT_VR_COCKPIT_SCALE, MIC_GAIN_RANGE, PLAYER_LABEL_SIZE_RANGE,
    SEAT_HEIGHT_RANGE, Settings, VR_COCKPIT_SCALE_RANGE, VoiceOrders,
};

/// `config/<name>` in the player's folder (`stealth_host::store`); None in the browser.
pub fn config_path(name: &str) -> Option<std::path::PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    return stealth_host::store::path(&format!("config/{name}"));
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        None
    }
}

/// Reads a saved file; None if it is missing or unreadable (logged).
pub fn load_json<T: DeserializeOwned>(name: &str) -> Option<T> {
    let text =
        stealth_host::store::read(&format!("config/{name}")).map_err(|e| warn!("{e:#}")).ok()??;
    serde_json::from_str(&text).map_err(|e| warn!("{name}: {e}; ignored")).ok()
}

pub fn save_json<T: Serialize>(name: &str, value: &T) -> anyhow::Result<()> {
    stealth_host::store::write(&format!("config/{name}"), &serde_json::to_string_pretty(value)?)
}

/// Menu choices and switches (`prefs.json`), used when the game starts into the menu.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub theater: usize,
    /// The era flown in, and aircraft of any era.
    pub era: stealth_mission::Era,
    pub any_aircraft: bool,
    pub roe: u8,
    pub kind: MissionKind,
    pub opponents: u8,
    /// Single missions: free flight (no enemy).
    pub free_flight: bool,
    /// Single missions: the enemy's air defences and fighters, a SEAD package.
    pub air_defences: stealth_mission::Amount,
    pub enemy_aircraft: stealth_mission::Amount,
    pub sead: bool,
    /// Single missions: how long the route is.
    pub length: stealth_mission::Length,
    pub friendly_fire: bool,
    pub airframe_losses: bool,
    pub ai_missions: bool,
    pub weather: Option<Sky>,
    pub cloud_cover: Option<u8>,
    pub wind: Option<stealth_mission::WindLevel>,
    pub start_hour: Option<u8>,
    pub moon: Option<u8>,
    pub no_crashes: bool,
    pub keep_time_accel: bool,
    pub auto_trim: bool,
    pub realistic_damage: bool,
    pub realistic_guidance: bool,
    pub realistic_terrain: bool,
    pub realistic_ai_flight: bool,
    /// Every flight is recorded.
    pub auto_record: bool,
    /// The main menu asks the game's site for a newer version.
    pub update_check: bool,
    /// How many AI wingmen come along on single, career and campaign missions.
    pub wingmen: u8,
    /// The old switch (one wingman), read from older files.
    #[serde(skip_serializing)]
    pub wingman: bool,
    /// Missions start on the apron (taxiing out), not lined up on the runway.
    pub apron_start: bool,
    /// An F-16 on the apron starts with its avionics off.
    #[serde(default)]
    pub cold_start: bool,
    pub tacview_real_time: bool,
    pub air_defence: bool,
    pub head_tracking: bool,
    pub mouse_flight_mode: crate::mouse_flight::MouseFlightMode,
    pub tracking_mouse_look: bool,
    pub tracking_level_view: bool,
    pub tracking_zoom: bool,
    pub tracking_fov_default: f32,
    pub tracking_fov_min: f32,
    pub tracking_fov_max: f32,
    pub modern_shading: bool,
    pub msaa: bool,
    pub shadows: bool,
    pub local_lights: bool,
    pub cloud_quality: crate::weather::CloudQuality,
    pub vr_auto_detail: bool,
    pub scenery_distance: f32,
    pub city_light_distance: f32,
    /// None in prefs saved before the render scale (not `Prefs::default`'s): LOW's if the rest
    /// is LOW, else full.
    #[serde(default)]
    pub render_scale: Option<f32>,
    pub continuous_time: bool,
    #[serde(default)]
    pub sun_moon: bool,
    pub classic_hud: bool,
    pub classic_avionics: bool,
    pub classic_flight: bool,
    pub vr_cockpit_scale: f32,
    pub aircraft: crate::aircraft::AircraftKind,
    /// The classic cockpit switch of earlier versions, read once: an F-117A flown in the classic
    /// cockpit is the Retro F-117 now.
    #[serde(skip_serializing)]
    classic_cockpit: bool,
    /// 0, 1: `vr_cockpit_scale` is relative to life size or to one size for every aircraft,
    /// 2: relative to the aircraft's own (`AircraftSpec::vr_scale`).
    #[serde(default)]
    pub vr_scale_version: u32,
    /// Multiplayer (`MenuState`).
    pub player_name: String,
    pub server_addr: String,
    pub server_name: String,
    pub host_port: u16,
    pub max_players: u8,
    /// None: on (the default before it could be chosen).
    pub list_public: Option<bool>,
    pub tooltips: bool,
    pub player_labels: bool,
    pub other_liveries: bool,
    pub unit_icons: bool,
    pub player_label_size: f32,
    pub seat_height: f32,
    pub atc: bool,
    pub voice: bool,
    pub voice_volume: f32,
    pub atc_volume: f32,
    pub mic_gain: f32,
    pub mic_device: String,
    pub voice_orders: VoiceOrders,
    pub voice_orders_english: bool,
    pub radio_in_english: bool,
    pub atc_voice: String,
    pub atc_speaker: u32,
    pub pilot_voice: String,
    pub pilot_speaker: u32,
    pub atc_vary_station: bool,
    pub master_volume: f32,
    pub engine_volume: f32,
    pub effects_volume: f32,
    pub warning_volume: f32,
    pub music_volume: f32,
    pub rwr_volume: f32,
    pub rwr_tones: crate::sound::RwrTones,
    pub engine_low_pass: bool,
    /// None: the system's.
    pub language: Option<stealth_i18n::Language>,
    pub effects: crate::effects::Effects,
    /// 0: saved before the Steam Frame's default effects (`Effects::HEAVY_EFFECTS_OFF`), 1:
    /// after, 2: after its default billboard clouds, 3: after its reflections were turned on, 4: after
    /// its default became low volumetric clouds.
    #[serde(default)]
    pub effects_version: u32,
    pub gif_scale: u8,
    pub gif_fps: u8,
    pub hmd_mode: crate::hmd::HmdMode,
    pub hud_colour: crate::cockpit3d::hud_glass::HudColour,
    pub vsync: bool,
    pub fps_cap: u16,
    pub ui_scale: f32,
    pub radio_ducking: f32,
    pub kill_cam: bool,
    pub hit_feedback: bool,
}

const VR_SCALE_VERSION: u32 = 2;
const EFFECTS_VERSION: u32 = 4;

impl Default for Prefs {
    fn default() -> Self {
        let menu = MenuState::default();
        Self {
            theater: menu.theater,
            era: menu.era,
            any_aircraft: menu.any_aircraft,
            roe: menu.roe,
            kind: menu.kind,
            opponents: menu.opponents,
            free_flight: menu.free_flight,
            air_defences: menu.air_defences,
            enemy_aircraft: menu.enemy_aircraft,
            sead: menu.sead,
            length: menu.length,
            friendly_fire: menu.friendly_fire,
            airframe_losses: menu.airframe_losses,
            ai_missions: menu.ai_missions,
            weather: menu.weather,
            cloud_cover: menu.cloud_cover,
            wind: menu.wind,
            start_hour: menu.start_hour,
            moon: menu.moon,
            no_crashes: false,
            keep_time_accel: false,
            auto_trim: true,
            realistic_damage: false,
            realistic_guidance: true,
            realistic_terrain: true,
            realistic_ai_flight: true,
            auto_record: true,
            update_check: true,
            wingmen: 0,
            wingman: false,
            apron_start: false,
            cold_start: false,
            tacview_real_time: false,
            air_defence: true,
            head_tracking: false,
            mouse_flight_mode: Default::default(),
            tracking_mouse_look: true,
            tracking_level_view: true,
            tracking_zoom: false,
            tracking_fov_default: crate::settings::TRACKING_FOV.0,
            tracking_fov_min: crate::settings::TRACKING_FOV.1,
            tracking_fov_max: crate::settings::TRACKING_FOV.2,
            // New players: modern shaders and time of day; classic shadows and lighting;
            // modern cockpit, HUD, avionics and flight model.
            modern_shading: true,
            msaa: true,
            shadows: false,
            local_lights: false,
            cloud_quality: Default::default(),
            vr_auto_detail: true,
            scenery_distance: crate::settings::DEFAULT_SCENERY_DISTANCE,
            city_light_distance: crate::settings::DEFAULT_SCENERY_DISTANCE,
            render_scale: Some(1.0),
            continuous_time: true,
            sun_moon: true,
            classic_hud: false,
            classic_avionics: false,
            classic_flight: false,
            vr_cockpit_scale: DEFAULT_VR_COCKPIT_SCALE,
            aircraft: Default::default(),
            classic_cockpit: false,
            vr_scale_version: VR_SCALE_VERSION,
            player_name: menu.player_name,
            server_addr: menu.server_addr,
            server_name: menu.server_name,
            host_port: menu.host_port,
            max_players: menu.max_players,
            list_public: Some(menu.list_public),
            tooltips: true,
            player_labels: true,
            other_liveries: true,
            unit_icons: false,
            player_label_size: DEFAULT_PLAYER_LABEL_SIZE,
            seat_height: 0.0,
            atc: true,
            voice: true,
            voice_volume: 1.0,
            atc_volume: 1.0,
            mic_gain: 1.0,
            mic_device: String::new(),
            voice_orders: VoiceOrders::default(),
            voice_orders_english: false,
            radio_in_english: false,
            atc_voice: String::new(),
            atc_speaker: 0,
            pilot_voice: String::new(),
            pilot_speaker: 0,
            atc_vary_station: true,
            master_volume: 1.0,
            engine_volume: 1.0,
            effects_volume: 1.0,
            warning_volume: 1.0,
            music_volume: 1.0,
            rwr_volume: 1.0,
            rwr_tones: Default::default(),
            engine_low_pass: true,
            language: None,
            effects: Default::default(),
            effects_version: EFFECTS_VERSION,
            gif_scale: crate::gif_recorder::DEFAULT_SCALE,
            gif_fps: crate::gif_recorder::DEFAULT_FRAME_RATE,
            hmd_mode: Default::default(),
            hud_colour: Default::default(),
            vsync: true,
            fps_cap: 0,
            ui_scale: 1.0,
            radio_ducking: crate::sound::DEFAULT_RADIO_DUCKING,
            kill_cam: false,
            hit_feedback: true,
        }
    }
}

const FILE: &str = "prefs.json";

impl Prefs {
    pub fn load() -> Self {
        let mut p: Self = load_json(FILE).unwrap_or_default();
        p.migrate();
        p
    }

    /// A VR cockpit size saved before the sizes were the aircraft's own goes back to 100%; the
    /// Steam Frame's effects saved before their own defaults take those up.
    fn migrate(&mut self) {
        if std::mem::take(&mut self.classic_cockpit)
            && self.aircraft == crate::aircraft::AircraftKind::F117
        {
            self.aircraft = crate::aircraft::AircraftKind::F117Retro;
        }
        if self.vr_scale_version < VR_SCALE_VERSION {
            self.vr_cockpit_scale = DEFAULT_VR_COCKPIT_SCALE;
            self.vr_scale_version = VR_SCALE_VERSION;
        }
        if self.effects_version < 1 && crate::effects::HEAVY_EFFECTS_OFF {
            self.effects.mist = false;
            self.effects.cloud_shadows = false;
            self.effects.vapour = false;
        }
        // The Steam Frame's (and phones') own default clouds since version 2.
        if self.effects_version < 2
            && crate::effects::HEAVY_EFFECTS_OFF
            && self.cloud_quality == crate::weather::CloudQuality::Auto
        {
            self.cloud_quality = Default::default();
        }
        // The Steam Frame's billboard clouds, its default in versions 2 and 3: low volumetric.
        if (2..4).contains(&self.effects_version)
            && self.cloud_quality == crate::weather::CloudQuality::Billboard
            && crate::effects::HEAVY_EFFECTS_OFF
        {
            self.cloud_quality = Default::default();
        }
        // The reflections, on by default on the Steam Frame since version 3 (saved off as its
        // earlier default).
        if self.effects_version < 3
            && crate::effects::HEAVY_EFFECTS_OFF
            && !crate::effects::REFLECTIONS_OFF
        {
            self.effects.glass = true;
            self.effects.water = true;
        }
        self.effects_version = EFFECTS_VERSION;
    }

    pub fn from_state(menu: &MenuState, s: &Settings) -> Self {
        Self {
            theater: menu.theater,
            era: menu.era,
            any_aircraft: menu.any_aircraft,
            roe: menu.roe,
            kind: menu.kind,
            opponents: menu.opponents,
            free_flight: menu.free_flight,
            air_defences: menu.air_defences,
            enemy_aircraft: menu.enemy_aircraft,
            sead: menu.sead,
            length: menu.length,
            friendly_fire: menu.friendly_fire,
            airframe_losses: menu.airframe_losses,
            ai_missions: menu.ai_missions,
            weather: menu.weather,
            cloud_cover: menu.cloud_cover,
            wind: menu.wind,
            start_hour: menu.start_hour,
            moon: menu.moon,
            no_crashes: s.no_crashes,
            keep_time_accel: s.keep_time_accel,
            auto_trim: s.auto_trim,
            realistic_damage: s.realistic_damage,
            realistic_guidance: s.realistic_guidance,
            realistic_terrain: s.realistic_terrain,
            realistic_ai_flight: s.realistic_ai_flight,
            auto_record: s.auto_record,
            update_check: s.update_check,
            wingmen: s.wingmen,
            wingman: false,
            apron_start: s.apron_start,
            cold_start: s.cold_start,
            tacview_real_time: s.tacview_real_time,
            air_defence: s.air_defence,
            head_tracking: s.head_tracking,
            mouse_flight_mode: s.mouse_flight_mode,
            tracking_mouse_look: s.tracking_mouse_look,
            tracking_level_view: s.tracking_level_view,
            tracking_zoom: s.tracking_zoom,
            tracking_fov_default: s.tracking_fov_default,
            tracking_fov_min: s.tracking_fov_min,
            tracking_fov_max: s.tracking_fov_max,
            modern_shading: s.modern_shading,
            msaa: s.msaa,
            shadows: s.shadows,
            local_lights: s.local_lights,
            cloud_quality: s.cloud_quality,
            vr_auto_detail: s.vr_auto_detail,
            scenery_distance: s.scenery_distance,
            city_light_distance: s.city_light_distance,
            render_scale: Some(s.render_scale),
            continuous_time: s.continuous_time,
            sun_moon: s.sun_moon,
            classic_hud: s.classic_hud,
            classic_avionics: s.classic_avionics,
            classic_flight: s.classic_flight,
            vr_cockpit_scale: s.vr_cockpit_scale,
            aircraft: s.aircraft,
            classic_cockpit: false,
            vr_scale_version: VR_SCALE_VERSION,
            player_name: menu.player_name.clone(),
            server_addr: menu.server_addr.clone(),
            server_name: menu.server_name.clone(),
            host_port: menu.host_port,
            max_players: menu.max_players,
            list_public: Some(menu.list_public),
            tooltips: s.tooltips,
            player_labels: s.player_labels,
            other_liveries: s.other_liveries,
            unit_icons: s.unit_icons,
            player_label_size: s.player_label_size,
            seat_height: s.seat_height,
            atc: s.atc,
            voice: s.voice,
            voice_volume: s.voice_volume,
            atc_volume: s.atc_volume,
            mic_gain: s.mic_gain,
            mic_device: s.mic_device.clone(),
            voice_orders: s.voice_orders,
            voice_orders_english: s.voice_orders_english,
            radio_in_english: s.radio_in_english,
            atc_voice: s.atc_voice.clone(),
            atc_speaker: s.atc_speaker,
            pilot_voice: s.pilot_voice.clone(),
            pilot_speaker: s.pilot_speaker,
            atc_vary_station: s.atc_vary_station,
            master_volume: s.master_volume,
            engine_volume: s.engine_volume,
            effects_volume: s.effects_volume,
            warning_volume: s.warning_volume,
            music_volume: s.music_volume,
            rwr_volume: s.rwr_volume,
            rwr_tones: s.rwr_tones,
            engine_low_pass: s.engine_low_pass,
            language: saved_language(s),
            effects: s.effects,
            effects_version: EFFECTS_VERSION,
            gif_scale: s.gif_scale,
            gif_fps: s.gif_fps,
            hmd_mode: s.hmd_mode,
            hud_colour: s.hud_colour,
            vsync: s.vsync,
            fps_cap: s.fps_cap,
            ui_scale: s.ui_scale,
            radio_ducking: s.radio_ducking,
            kill_cam: s.kill_cam,
            hit_feedback: s.hit_feedback,
        }
    }

    /// Switches turned on by command-line flags stay on.
    pub fn apply(&self, menu: &mut MenuState, s: &mut Settings) {
        menu.theater = self.theater.min(crate::menu::THEATERS.len() - 1);
        (menu.era, menu.any_aircraft) = (self.era, self.any_aircraft);
        menu.roe = self.roe.min(2);
        menu.kind = self.kind;
        menu.opponents = self.opponents.min(3);
        menu.free_flight = self.free_flight;
        (menu.air_defences, menu.enemy_aircraft, menu.sead) =
            (self.air_defences, self.enemy_aircraft, self.sead);
        menu.length = self.length;
        menu.friendly_fire = self.friendly_fire;
        menu.airframe_losses = self.airframe_losses;
        menu.ai_missions = self.ai_missions;
        menu.weather = self.weather;
        menu.cloud_cover = self.cloud_cover.map(|c| c.min(100));
        menu.wind = self.wind;
        menu.start_hour = self.start_hour.map(|h| h.min(23));
        menu.moon = self.moon.map(|m| m % 8);
        menu.player_name = self.player_name.clone();
        menu.server_addr = self.server_addr.clone();
        menu.server_name = self.server_name.clone();
        menu.list_public = self.list_public.unwrap_or(true);
        if self.host_port != 0 {
            menu.host_port = self.host_port;
        }
        if self.max_players != 0 {
            menu.max_players = self.max_players.min(stealth_net::protocol::MAX_PLAYERS as u8);
        }
        s.no_crashes |= self.no_crashes;
        s.keep_time_accel |= self.keep_time_accel;
        // On by default: a command-line flag turning it off stays off.
        s.auto_trim &= self.auto_trim;
        s.realistic_guidance &= self.realistic_guidance;
        s.realistic_terrain &= self.realistic_terrain;
        s.realistic_ai_flight &= self.realistic_ai_flight;
        s.realistic_damage |= self.realistic_damage;
        // (`--tacview` records whatever they say.)
        s.auto_record &= self.auto_record || std::env::args().any(|a| a == "--tacview");
        s.update_check &= self.update_check;
        s.wingmen = s.wingmen.max(self.wingmen).max(self.wingman as u8);
        s.apron_start |= self.apron_start;
        s.cold_start |= self.cold_start;
        s.tacview_real_time |= self.tacview_real_time;
        s.air_defence |= self.air_defence;
        s.head_tracking |= self.head_tracking;
        s.mouse_flight_mode = self.mouse_flight_mode;
        s.tracking_mouse_look = self.tracking_mouse_look;
        s.tracking_level_view &= self.tracking_level_view;
        s.tracking_zoom |= self.tracking_zoom;
        (s.tracking_fov_default, s.tracking_fov_min, s.tracking_fov_max) =
            (self.tracking_fov_default, self.tracking_fov_min, self.tracking_fov_max);
        s.modern_shading |= self.modern_shading;
        s.msaa &= self.msaa;
        s.shadows |= self.shadows;
        s.local_lights |= self.local_lights;
        if !std::env::args().any(|a| a == "--clouds") {
            s.cloud_quality = self.cloud_quality;
        }
        s.vr_auto_detail &= self.vr_auto_detail;
        let distances = crate::settings::SCENERY_DISTANCE_RANGE;
        s.scenery_distance = self.scenery_distance.clamp(*distances.start(), *distances.end());
        s.city_light_distance =
            self.city_light_distance.clamp(*distances.start(), *distances.end());
        s.continuous_time |= self.continuous_time;
        s.sun_moon |= self.sun_moon;
        s.classic_hud |= self.classic_hud;
        s.classic_avionics |= self.classic_avionics;
        s.classic_flight |= self.classic_flight;
        s.tooltips = self.tooltips;
        s.player_labels = self.player_labels;
        s.other_liveries = self.other_liveries;
        s.unit_icons |= self.unit_icons;
        s.atc = self.atc;
        s.voice = self.voice;
        s.voice_volume = self.voice_volume.clamp(0.0, 1.0);
        s.atc_volume = self.atc_volume.clamp(0.0, 1.0);
        s.mic_gain = self.mic_gain.clamp(MIC_GAIN_RANGE.0, MIC_GAIN_RANGE.1);
        s.mic_device = self.mic_device.clone();
        s.voice_orders = self.voice_orders;
        s.voice_orders_english = self.voice_orders_english;
        s.radio_in_english = self.radio_in_english;
        s.atc_voice = self.atc_voice.clone();
        s.atc_speaker = self.atc_speaker;
        s.pilot_voice = self.pilot_voice.clone();
        s.pilot_speaker = self.pilot_speaker;
        s.atc_vary_station = self.atc_vary_station;
        s.player_label_size = self
            .player_label_size
            .clamp(*PLAYER_LABEL_SIZE_RANGE.start(), *PLAYER_LABEL_SIZE_RANGE.end());
        if !std::env::args().any(|a| a == "--seat-height") {
            s.seat_height =
                self.seat_height.clamp(*SEAT_HEIGHT_RANGE.start(), *SEAT_HEIGHT_RANGE.end());
        }
        let volume = |v: f32| v.clamp(0.0, 1.0);
        s.master_volume = volume(self.master_volume);
        s.engine_volume = volume(self.engine_volume);
        s.effects_volume = volume(self.effects_volume);
        s.warning_volume = volume(self.warning_volume);
        s.music_volume = volume(self.music_volume);
        s.rwr_volume = volume(self.rwr_volume);
        s.rwr_tones = self.rwr_tones;
        s.engine_low_pass = self.engine_low_pass;
        if let Some(l) = self.language
            && crate::settings::language_arg().is_none()
        {
            s.language = l;
        }
        s.gif_scale = self.gif_scale.clamp(1, 100);
        s.gif_fps = self.gif_fps.clamp(1, 50);
        s.hmd_mode = self.hmd_mode;
        s.hud_colour = self.hud_colour;
        // --novsync stays off.
        s.vsync &= self.vsync;
        if !std::env::args().any(|a| a == "--fps-cap") {
            s.fps_cap =
                if crate::settings::FPS_CAPS.contains(&self.fps_cap) { self.fps_cap } else { 0 };
        }
        let scales = crate::settings::UI_SCALE_RANGE;
        s.ui_scale = self.ui_scale.clamp(*scales.start(), *scales.end());
        s.radio_ducking = self.radio_ducking.clamp(0.0, 1.0);
        s.kill_cam |= self.kill_cam;
        s.hit_feedback &= self.hit_feedback;
        if !std::env::args().any(|a| a == "--effects") {
            s.effects = self.effects;
        }
        if !std::env::args().any(|a| a == "--aircraft") {
            s.aircraft = self.aircraft;
        }
        if !std::env::args().any(|a| a == "--vr-cockpit-scale") {
            s.vr_cockpit_scale = self
                .vr_cockpit_scale
                .clamp(*VR_COCKPIT_SCALE_RANGE.start(), *VR_COCKPIT_SCALE_RANGE.end());
        }
        // Last: a player on LOW from before the render scale gets LOW's.
        if !std::env::args().any(|a| a == "--render-scale") {
            s.render_scale = match self.render_scale {
                Some(r) => crate::settings::render_scale(r),
                None => crate::detail_benchmark::Preset::older_render_scale(s),
            };
        }
    }

    /// Takes the OPTIONS menus' settings (the per-user ones: game, graphics, sound and head
    /// tracking) from `s`.
    fn copy_options(&mut self, s: &Settings) {
        self.modern_shading = s.modern_shading;
        self.msaa = s.msaa;
        self.shadows = s.shadows;
        self.local_lights = s.local_lights;
        self.cloud_quality = s.cloud_quality;
        self.vr_auto_detail = s.vr_auto_detail;
        self.scenery_distance = s.scenery_distance;
        self.city_light_distance = s.city_light_distance;
        self.render_scale = Some(s.render_scale);
        self.continuous_time = s.continuous_time;
        self.sun_moon = s.sun_moon;
        self.classic_hud = s.classic_hud;
        self.classic_avionics = s.classic_avionics;
        self.classic_flight = s.classic_flight;
        self.keep_time_accel = s.keep_time_accel;
        self.auto_trim = s.auto_trim;
        self.tooltips = s.tooltips;
        self.player_labels = s.player_labels;
        self.other_liveries = s.other_liveries;
        self.unit_icons = s.unit_icons;
        self.player_label_size = s.player_label_size;
        self.seat_height = s.seat_height;
        self.atc = s.atc;
        self.voice = s.voice;
        self.voice_volume = s.voice_volume;
        self.atc_volume = s.atc_volume;
        self.mic_gain = s.mic_gain;
        self.mic_device = s.mic_device.clone();
        self.voice_orders = s.voice_orders;
        self.voice_orders_english = s.voice_orders_english;
        self.radio_in_english = s.radio_in_english;
        self.atc_voice = s.atc_voice.clone();
        self.atc_speaker = s.atc_speaker;
        self.pilot_voice = s.pilot_voice.clone();
        self.pilot_speaker = s.pilot_speaker;
        self.atc_vary_station = s.atc_vary_station;
        self.vr_cockpit_scale = s.vr_cockpit_scale;
        self.auto_record = s.auto_record;
        self.update_check = s.update_check;
        self.wingmen = s.wingmen;
        self.wingman = false;
        self.apron_start = s.apron_start;
        self.cold_start = s.cold_start;
        self.tacview_real_time = s.tacview_real_time;
        self.head_tracking = s.head_tracking;
        self.mouse_flight_mode = s.mouse_flight_mode;
        self.tracking_mouse_look = s.tracking_mouse_look;
        self.tracking_level_view = s.tracking_level_view;
        self.tracking_zoom = s.tracking_zoom;
        (self.tracking_fov_default, self.tracking_fov_min, self.tracking_fov_max) =
            (s.tracking_fov_default, s.tracking_fov_min, s.tracking_fov_max);
        self.master_volume = s.master_volume;
        self.engine_volume = s.engine_volume;
        self.effects_volume = s.effects_volume;
        self.warning_volume = s.warning_volume;
        self.music_volume = s.music_volume;
        self.rwr_volume = s.rwr_volume;
        self.rwr_tones = s.rwr_tones;
        self.engine_low_pass = s.engine_low_pass;
        self.language = saved_language(s);
        self.effects = s.effects;
        self.gif_scale = s.gif_scale;
        self.gif_fps = s.gif_fps;
        self.hmd_mode = s.hmd_mode;
        self.hud_colour = s.hud_colour;
        self.vsync = s.vsync;
        self.fps_cap = s.fps_cap;
        self.ui_scale = s.ui_scale;
        self.radio_ducking = s.radio_ducking;
        self.kill_cam = s.kill_cam;
        self.hit_feedback = s.hit_feedback;
    }

    /// The OPTIONS menus' settings of `s`, to compare.
    pub fn options(s: &Settings) -> Self {
        let mut p = Self::default();
        p.copy_options(s);
        p
    }

    /// Saves the OPTIONS menus' settings (in-flight menu), keeping the rest of the file.
    pub fn save_options(s: &Settings) {
        let mut p = Self::load();
        p.copy_options(s);
        if let Err(e) = save_json(FILE, &p) {
            warn!("saving the preferences: {e}");
        }
    }

    /// Writes the file if anything changed since the last save.
    pub fn save_if_changed(menu: &MenuState, s: &Settings, last: &mut Option<Prefs>) {
        let now = Self::from_state(menu, s);
        if last.as_ref() == Some(&now) {
            return;
        }
        if let Err(e) = save_json(FILE, &now) {
            warn!("saving {FILE}: {e}");
        }
        *last = Some(now);
    }
}

/// The language to remember: not the pseudo-language of `--lang pseudo`.
fn saved_language(s: &Settings) -> Option<stealth_i18n::Language> {
    (s.language != stealth_i18n::Language::Pseudo).then_some(s.language)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_vr_cockpit_size_is_reset() {
        for old in
            [r#"{"vr_cockpit_scale": 0.7}"#, r#"{"vr_cockpit_scale": 1.25, "vr_scale_version": 1}"#]
        {
            let mut p: Prefs = serde_json::from_str(old).unwrap();
            p.migrate();
            assert!((p.vr_cockpit_scale - 1.0).abs() < 1e-6);
        }
        let mut p: Prefs =
            serde_json::from_str(r#"{"vr_cockpit_scale": 0.9, "vr_scale_version": 2}"#).unwrap();
        p.migrate();
        assert!((p.vr_cockpit_scale - 0.9).abs() < 1e-6);
        let mut q: Prefs = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        q.migrate();
        assert!((q.vr_cockpit_scale - 0.9).abs() < 1e-6, "kept through a save");
        assert_eq!(Prefs::default().vr_scale_version, VR_SCALE_VERSION);
    }

    /// The OPTIONS settings go through the preferences; an old file gets full volumes and the
    /// engine low-pass.
    #[test]
    fn options_round_trip() {
        let mut s = Settings::from_args();
        s.engine_volume = 0.4;
        s.engine_low_pass = false;
        s.rwr_volume = 0.5;
        s.rwr_tones = crate::sound::RwrTones::Detect;
        s.classic_hud = true;
        s.scenery_distance = 18_000.0;
        s.city_light_distance = 30_000.0;
        let p: Prefs =
            serde_json::from_str(&serde_json::to_string(&Prefs::options(&s)).unwrap()).unwrap();
        let mut back = Settings::from_args();
        p.apply(&mut MenuState::default(), &mut back);
        assert_eq!(Prefs::options(&back), Prefs::options(&s));
        let old: Prefs = serde_json::from_str("{}").unwrap();
        assert_eq!((old.master_volume, old.engine_low_pass), (1.0, true));
        assert_eq!((old.rwr_volume, old.rwr_tones), (1.0, crate::sound::RwrTones::All));
        assert_eq!((old.scenery_distance, old.city_light_distance), (7000.0, 7000.0));
    }

    #[test]
    fn scenery_distances_are_clamped_when_loaded() {
        let p: Prefs =
            serde_json::from_str(r#"{"scenery_distance": 1000000, "city_light_distance": -1}"#)
                .unwrap();
        let mut s = Settings::from_args();
        p.apply(&mut MenuState::default(), &mut s);
        assert_eq!((s.scenery_distance, s.city_light_distance), (30_000.0, 7000.0));
    }

    /// Preferences from before the render scale: a player on LOW gets LOW's, the others the
    /// full resolution; a saved one is kept (on a step, in range).
    #[test]
    fn render_scale_of_older_prefs() {
        use crate::detail_benchmark::{LOW_RENDER_SCALE, Preset};
        assert_eq!(serde_json::from_str::<Prefs>("{}").unwrap().render_scale, None);
        assert_eq!(Prefs::default().render_scale, Some(1.0));
        for (preset, want) in [(Preset::Low, LOW_RENDER_SCALE), (Preset::High, 1.0)] {
            let mut was = Settings::from_args();
            preset.apply(&mut was);
            let mut p = Prefs::default();
            p.copy_options(&was);
            p.render_scale = None;
            let mut s = Settings::from_args();
            p.apply(&mut MenuState::default(), &mut s);
            assert_eq!(s.render_scale, want, "{preset:?}");
            assert_eq!(Preset::of(&s), Some(preset));
        }
        let p: Prefs = serde_json::from_str(r#"{"render_scale": 0.12}"#).unwrap();
        let mut s = Settings::from_args();
        p.apply(&mut MenuState::default(), &mut s);
        assert_eq!(s.render_scale, 0.5);
    }

    #[test]
    fn tooltips_default_to_on() {
        let p: Prefs = serde_json::from_str("{}").unwrap();
        assert!(p.tooltips && p.player_labels && p.player_label_size == DEFAULT_PLAYER_LABEL_SIZE);
        let p: Prefs = serde_json::from_str(r#"{"tooltips": false}"#).unwrap();
        assert!(!p.tooltips);
    }
}
