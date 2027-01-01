//! Main menu: theater selector and mission generation.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, EguiTextureHandle,
    PrimaryEguiContext, egui,
};

use stealth_mission::{Amount, Length, Mission, MissionKind, Sky};

use crate::aircraft::AircraftKind;
use crate::campaign::quick::QuickStation;
use crate::layout::{Flow, ListFit, Span, Split, screen_window};
use crate::mission::{ActiveMission, MissionData, clean_text};
use crate::settings::{AppState, MissionSetup};
use stealth_i18n::{t, t_lines};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // The menu camera owns the egui context (the flight has several cameras, e.g. the
        // tracking camera, which must not get one).
        app.add_plugins(EguiPlugin::default())
            .insert_resource(EguiGlobalSettings { auto_create_primary_context: false, ..default() })
            .init_resource::<MenuState>()
            .insert_resource(crate::input_dialog::InputDialog::from_args())
            .insert_resource(crate::options::OptionsWindow::from_args())
            // `--open-loadout`: start in the loadout editor (screenshots).
            .insert_resource(crate::loadout::LoadoutWindow::opened(
                std::env::args().any(|a| a == "--open-loadout"),
            ))
            .insert_resource(VrAvailable(vr_available()))
            .add_systems(OnEnter(AppState::Menu), spawn_menu_camera)
            .add_systems(OnExit(AppState::Menu), despawn_menu_camera)
            .add_systems(OnEnter(AppState::Debrief), spawn_menu_camera)
            .add_systems(OnExit(AppState::Debrief), despawn_menu_camera)
            // `--open-planner`: start in the mission planner (screenshots).
            .insert_resource(crate::planner::Planner::opened(
                std::env::args().any(|a| a == "--open-planner"),
            ))
            // `--open-career`: start in the career window (screenshots).
            .insert_resource(crate::career::CareerWindow::opened(
                std::env::args().any(|a| a == "--open-career"),
            ))
            // `--custom-editor [name]`: start in the custom mission editor (screenshots).
            .insert_resource(crate::custom_mission::CustomMissionWindow::from_args())
            .add_systems(
                Update,
                crate::planner::prepare_map
                    .run_if(in_state(AppState::Menu).or_else(in_state(AppState::Debrief))),
            )
            .add_systems(EguiPrimaryContextPass, menu_ui.run_if(in_state(AppState::Menu)));
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Update, crate::exchange::dropped_files)
            .add_systems(Update, crate::update_check::ask.run_if(in_state(AppState::Menu)));
        // `--export-maps <dir>`: write every theater's map picture (the master server's) and exit.
        if let Some(dir) = std::env::args().skip_while(|a| a != "--export-maps").nth(1) {
            app.insert_resource(crate::planner::MapExport::new(dir))
                .add_systems(Update, crate::planner::export_maps);
        }
    }
}

/// The classic theaters, then the newer ones (file prefix, display name).
pub use stealth_host::theater::THEATERS;

#[derive(Resource)]
pub struct MenuState {
    pub theater: usize,
    /// The era flown in (`stealth_mission::eras`; the theater's own by default).
    pub era: stealth_mission::Era,
    /// The players fly aircraft (and stores) of any era, not only the era's.
    pub any_aircraft: bool,
    /// 0 Cold War, 1 Limited War, 2 Conventional War.
    pub roe: u8,
    pub kind: MissionKind,
    pub opponents: u8,
    /// Single missions: free flight, no enemy at all (the opponents' choice beyond Elite).
    pub free_flight: bool,
    /// Single missions: a quick air defence mission at this console instead of a flight.
    pub station: Option<crate::campaign::quick::QuickStation>,
    /// Single missions: how many SAM sites and guns, and enemy fighters.
    pub air_defences: Amount,
    pub enemy_aircraft: Amount,
    /// Single missions: a SEAD package takes off ahead of the player (his wingman is
    /// `Settings::wingman`).
    pub sead: bool,
    /// Single missions: how long the route is.
    pub length: Length,
    /// A hosted coop campaign's friendly fire.
    pub friendly_fire: bool,
    /// A campaign's players' lost aircraft come out of the friendly side's.
    pub airframe_losses: bool,
    /// A campaign's AI flies the board's missions (5 minutes after they are posted).
    pub ai_missions: bool,
    /// None: rolled from the seed.
    pub weather: Option<Sky>,
    /// Coverage of the main cloud layer; None: rolled.
    pub cloud_cover: Option<u8>,
    /// None: fitting the sky.
    pub wind: Option<stealth_mission::WindLevel>,
    pub seed: u16,
    pub mission: Option<Result<Mission, String>>,
    /// The route to fly (mission planner); reset with every new mission.
    pub route: Option<crate::mission::PlannedRoute>,
    /// The stores to carry (loadout editor); reset with every new mission and aircraft.
    pub loadout: Option<crate::loadout::PlannedLoadout>,
    /// Career mode: the pilot (file key) whose tour sortie this is.
    pub career: Option<String>,
    /// Takeoff hour (0-23); None: rolled with the mission.
    pub start_hour: Option<u8>,
    /// Moon phase in eighths of its cycle (0 new, 4 full); None: the briefing date's.
    pub moon: Option<u8>,
    /// The mission screen (single mission or career sortie) instead of the main menu.
    pub mission_screen: bool,
    /// The TOOLS screen instead of the main menu.
    pub tools: bool,
    /// Multiplayer: the player's name, the last server joined ("host[:port]"), and how this
    /// game serves (name, empty: "<player>'s campaign"; port, players).
    pub player_name: String,
    pub server_addr: String,
    pub server_name: String,
    pub host_port: u16,
    pub max_players: u8,
    /// A hosted game is on the public server list.
    pub list_public: bool,
    dirty: bool,
}

impl MenuState {
    /// Career mode: the next sortie of the pilot's tour.
    pub fn start_career(&mut self, p: &crate::career::Pilot, t: &crate::career::Tour) {
        self.career = Some(p.key());
        (self.theater, self.roe, self.opponents) = (t.theater, t.roe, t.opponents);
        self.era = stealth_mission::Era::Native;
        self.seed = rand::random();
        self.dirty = true;
    }

    /// Generate a new mission next frame.
    pub fn regenerate(&mut self) {
        self.dirty = true;
    }

    /// A saved mission (`savegame.rs`) on the single mission screen: its options and number,
    /// its route and stores, as it was generated (not generated again).
    pub fn show_saved(
        &mut self,
        m: &Mission,
        seed: u16,
        route: crate::mission::PlannedRoute,
        loadout: crate::loadout::PlannedLoadout,
    ) {
        let s = &m.settings;
        (self.theater, self.roe, self.kind, self.opponents) =
            (s.theater, s.roe, s.kind, s.opponents);
        self.era = s.era;
        self.free_flight = s.free_flight;
        (self.air_defences, self.enemy_aircraft, self.sead) =
            (s.air_defences, s.enemy_aircraft, s.sead);
        self.length = s.length;
        (self.weather, self.cloud_cover, self.wind) = (s.weather, s.cloud_cover, s.wind);
        (self.start_hour, self.moon) = (s.start_hour, s.moon);
        self.seed = seed;
        self.career = None;
        self.mission = Some(Ok(m.clone()));
        self.route = Some(route);
        self.loadout = Some(loadout);
        self.dirty = false;
    }
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            theater: 3,
            era: stealth_mission::Era::Native,
            any_aircraft: false,
            roe: 1,
            kind: MissionKind::Strike,
            opponents: 1,
            free_flight: false,
            station: None,
            air_defences: Amount::Normal,
            enemy_aircraft: Amount::Normal,
            sead: false,
            length: Length::Medium,
            friendly_fire: false,
            airframe_losses: false,
            ai_missions: true,
            weather: None,
            cloud_cover: None,
            wind: None,
            seed: rand::random(),
            mission: None,
            route: None,
            loadout: None,
            career: None,
            start_hour: Some(8),
            moon: None,
            // `--open-mission`: start in the mission screen (screenshots), also where
            // `--open-planner`, `--open-loadout` and `--open-saves` return to.
            mission_screen: std::env::args().any(|a| {
                ["--open-mission", "--open-planner", "--open-loadout", "--open-saves"]
                    .contains(&a.as_str())
            }),
            // `--open-tools`: start in it (screenshots).
            tools: std::env::args().any(|a| a == "--open-tools"),
            player_name: String::new(),
            server_addr: String::new(),
            server_name: String::new(),
            host_port: stealth_net::DEFAULT_PORT,
            max_players: 8,
            list_public: true,
            dirty: true,
        }
    }
}

#[derive(Component, Clone)]
pub(crate) struct MenuCamera;

/// An OpenXR runtime is there, so "Fly in VR" can relaunch the game with `--vr`.
#[derive(Resource)]
pub struct VrAvailable(pub bool);

fn vr_available() -> bool {
    #[cfg(feature = "xr")]
    {
        let ok = crate::xr::runtime_available();
        info!("OpenXR runtime available: {ok}");
        ok
    }
    #[cfg(not(feature = "xr"))]
    {
        false
    }
}

/// Flyable aircraft.
pub(crate) const AIRCRAFT: [AircraftKind; 27] = [
    AircraftKind::F117,
    AircraftKind::F117Retro,
    AircraftKind::F16,
    AircraftKind::F22,
    AircraftKind::F35C,
    AircraftKind::Rafale,
    AircraftKind::Typhoon,
    AircraftKind::FA18E,
    AircraftKind::EA18G,
    AircraftKind::F14,
    AircraftKind::A6,
    AircraftKind::F111,
    AircraftKind::F4E,
    AircraftKind::F15E,
    AircraftKind::Tornado,
    AircraftKind::A10,
    AircraftKind::AV8B,
    AircraftKind::C5,
    AircraftKind::AC130,
    AircraftKind::UH60,
    AircraftKind::MH60R,
    AircraftKind::AH1Z,
    AircraftKind::AH64,
    AircraftKind::RAH66,
    AircraftKind::OH58,
    AircraftKind::CH47,
    // The ground vehicles.
    AircraftKind::Humvee,
];

/// The flag a relaunch into VR takes: the headset drawn as this game draws it (`--gl-vr`, glvr's
/// OpenGL renderer, or `--vr`, Bevy's). The Steam Frame (SteamOS on aarch64) takes `--gl-vr`
/// unless started with `--vr`: only glvr has its eye-tracked foveation.
fn vr_flag() -> &'static str {
    let has = |flag: &str| std::env::args().any(|a| a == flag);
    let frame = cfg!(all(feature = "glvr", target_os = "linux", target_arch = "aarch64"))
        && std::fs::read_to_string("/etc/os-release")
            .is_ok_and(|s| s.lines().any(|l| l == "ID=steamos"));
    if has("--gl-vr") || (frame && !has("--vr")) { "--gl-vr" } else { "--vr" }
}

/// Starts the game again in VR, straight into the menu's mission (OpenXR has to replace the
/// renderer at startup, so this cannot happen in the running process).
fn relaunch_in_vr(state: &MenuState, settings: &crate::settings::Settings) -> std::io::Result<()> {
    // From an AppImage, the AppImage itself: the mounted copy goes away when this process exits.
    let exe = match std::env::var_os("APPIMAGE") {
        Some(appimage) => appimage.into(),
        None => std::env::current_exe()?,
    };
    let mut cmd = std::process::Command::new(exe);
    // A quick air defence mission: its console in the theater chosen.
    if let Some(q) = state.station.filter(|_| state.career.is_none()) {
        cmd.args([vr_flag(), "--quick-station", q.name(), "--theater", THEATERS[state.theater].0])
            .args(["--roe", &state.roe.to_string(), "--opponents", &state.opponents.to_string()]);
        if let Some(h) = state.start_hour {
            cmd.args(["--start-hour", &h.to_string()]);
        }
        settings_args(&mut cmd, settings);
        return cmd.spawn().map(|_| ());
    }
    cmd.args([
        vr_flag(),
        "--mission",
        &state.seed.to_string(),
        "--theater-index",
        &state.theater.to_string(),
    ])
    .args(["--roe", &state.roe.to_string(), "--kind", &state.kind.id().to_string()])
    .args(["--opponents", &state.opponents.to_string()])
    .args(state.free_flight.then_some("--free-flight"))
    .args(["--air-defences", state.air_defences.name()])
    .args(["--enemy-aircraft", state.enemy_aircraft.name()])
    .args(state.sead.then_some("--sead"))
    .args(["--length", state.length.name()])
    .args(["--era", state.era.code()])
    .args(state.any_aircraft.then_some("--any-aircraft"))
    .args(["--weather", state.weather.map_or("random", Sky::name)]);
    if let Some(c) = state.cloud_cover {
        cmd.args(["--cloud-cover", &c.to_string()]);
    }
    if let Some(w) = state.wind {
        cmd.args(["--wind", w.name()]);
    }
    if let Some(m) = state.moon {
        cmd.args(["--moon", &m.to_string()]);
    }
    // Career sorties start at the rolled time.
    if let Some(h) = state.start_hour.filter(|_| state.career.is_none()) {
        cmd.args(["--start-hour", &h.to_string()]);
    }
    settings_args(&mut cmd, settings);
    if let Some(key) = &state.career {
        cmd.args(["--career", key]);
    }
    if let Some(lo) = &state.loadout {
        if let Some(Ok(m)) = &state.mission {
            lo.remember(m);
        }
        match crate::prefs::save_json(crate::loadout::LOADOUT_FILE, lo) {
            Ok(()) => {
                if let Some(path) = crate::prefs::config_path(crate::loadout::LOADOUT_FILE) {
                    cmd.arg("--loadout").arg(path);
                }
            }
            Err(e) => warn!("saving the loadout: {e}"),
        }
    }
    if let Some(route) = &state.route {
        match crate::prefs::save_json(crate::mission::ROUTE_FILE, route) {
            Ok(()) => {
                if let Some(path) = crate::prefs::config_path(crate::mission::ROUTE_FILE) {
                    cmd.arg("--route").arg(path);
                }
            }
            Err(e) => warn!("saving the route: {e}"),
        }
    }
    cmd.spawn().map(|_| ())
}

/// Starts the game again in VR in the multiplayer menu, which does what `args` say there (join
/// a server: `--connect`, host a campaign: `--host`). The menu's choices are saved first: the new
/// game starts with them.
pub fn relaunch_multiplayer_in_vr(
    args: &[String],
    state: &MenuState,
    settings: &crate::settings::Settings,
) -> std::io::Result<()> {
    crate::prefs::Prefs::save_if_changed(state, settings, &mut None);
    let exe = match std::env::var_os("APPIMAGE") {
        Some(appimage) => appimage.into(),
        None => std::env::current_exe()?,
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg(vr_flag()).args(args).args(["--name", &state.player_name]);
    settings_args(&mut cmd, settings);
    cmd.spawn().map(|_| ())
}

/// Starts the game again in VR, straight into a saved campaign.
pub fn relaunch_campaign_in_vr(
    name: &str,
    settings: &crate::settings::Settings,
) -> std::io::Result<()> {
    let exe = match std::env::var_os("APPIMAGE") {
        Some(appimage) => appimage.into(),
        None => std::env::current_exe()?,
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.args([vr_flag(), "--campaign", name]);
    settings_args(&mut cmd, settings);
    cmd.spawn().map(|_| ())
}

/// The settings a relaunched game takes over.
fn settings_args(cmd: &mut std::process::Command, settings: &crate::settings::Settings) {
    for (on, flag) in [
        (settings.modern_shading, "--modern"),
        (!settings.msaa, "--no-msaa"),
        (settings.shadows, "--shadows"),
        (settings.local_lights, "--local-lights"),
        (!settings.vr_auto_detail, "--no-auto-detail"),
        (settings.continuous_time, "--continuous-time"),
        (settings.sun_moon, "--sun-moon"),
        (settings.classic_hud, "--classic-hud"),
        (settings.classic_avionics, "--classic-avionics"),
        (settings.classic_flight, "--classic-flight"),
        (settings.no_crashes, "--no-crashes"),
        (settings.keep_time_accel, "--keep-time-accel"),
        (!settings.auto_trim, "--no-auto-trim"),
        (settings.realistic_damage, "--realistic-damage"),
        (!settings.realistic_guidance, "--classic-guidance"),
        (!settings.realistic_terrain, "--classic-terrain"),
        (!settings.realistic_ai_flight, "--classic-ai-flight"),
        (!settings.auto_record, "--no-recording"),
        (!settings.update_check, "--no-update-check"),
        (settings.tacview_real_time, "--tacview-real-time"),
        (settings.air_defence, "--air-defence"),
        (settings.head_tracking, "--head-tracking"),
        (settings.apron_start, "--apron-start"),
        (settings.cold_start, "--cold-start"),
        (crate::fullscreen::hidden(), "--window-hidden"),
    ] {
        if on {
            cmd.arg(flag);
        }
    }
    if settings.wingmen > 0 {
        cmd.args(["--wingmen", &settings.wingmen.to_string()]);
    }
    if settings.tacview_address != crate::tacview_real_time::DEFAULT_ADDRESS {
        cmd.args(["--tacview-address", &settings.tacview_address.to_string()]);
    }
    if let Some(p) = &settings.tacview_password {
        cmd.args(["--tacview-password", p]);
    }
    cmd.args(["--vr-cockpit-scale", &format!("{:.0}", settings.vr_cockpit_scale * 100.0)]);
    cmd.args(["--aircraft", settings.aircraft.id()]);
    cmd.args(["--render-scale", &settings.render_scale.to_string()]);
}

fn spawn_menu_camera(
    mut commands: Commands,
    state: Res<State<AppState>>,
    settings: Res<crate::settings::Settings>,
    root: Option<Res<crate::camera::XrRoot>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // In the headset: the menu on a panel in front of the player.
    #[cfg(feature = "xr")]
    if settings.vr {
        let root = root.and_then(|r| r.0);
        crate::vr_menu::spawn(
            &mut commands,
            &mut images,
            &mut meshes,
            &mut materials,
            root,
            MenuCamera,
            *state.get() == AppState::Menu,
        );
        return;
    }
    let _ = (&settings, &root, &mut images, &mut meshes, &mut materials);
    // Over the scene behind the main menu (menu_scene.rs), else on black.
    let clear_color = if *state.get() == AppState::Menu {
        ClearColorConfig::None
    } else {
        ClearColorConfig::Custom(Color::BLACK)
    };
    commands.spawn((
        Camera2d,
        // After the scaled 3D view's presenting camera (`render_scale::PRESENT_ORDER`).
        Camera { order: crate::render_scale::PRESENT_ORDER + 1, clear_color, ..default() },
        MenuCamera,
        PrimaryEguiContext,
    ));
}

fn despawn_menu_camera(mut commands: Commands, q: Query<Entity, With<MenuCamera>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

// 80s military terminal: green phosphor on black, the in-flight menu's greens
// (`flight_menu::colours`).
pub(crate) const BG: egui::Color32 = egui::Color32::from_rgb(5, 18, 13);
pub(crate) const FIELD: egui::Color32 = egui::Color32::from_rgb(9, 29, 21);
pub(crate) const HOVER: egui::Color32 = egui::Color32::from_rgb(16, 69, 47);
/// Frames of fields, buttons and groups.
pub(crate) const FRAME: egui::Color32 = egui::Color32::from_rgb(19, 84, 56);
pub(crate) const GREEN: egui::Color32 = egui::Color32::from_rgb(108, 251, 174);
pub(crate) const DIM: egui::Color32 = egui::Color32::from_rgb(27, 136, 82);
pub(crate) const BRIGHT: egui::Color32 = egui::Color32::from_rgb(183, 255, 216);
pub(crate) const AMBER: egui::Color32 = egui::Color32::from_rgb(255, 176, 0);
/// The panels' glowing edge; a lit button's fill from top to bottom.
pub(crate) const EDGE: egui::Color32 = egui::Color32::from_rgb(61, 231, 140);
pub(crate) const LIT_TOP: egui::Color32 = egui::Color32::from_rgb(31, 156, 91);
pub(crate) const LIT_BOTTOM: egui::Color32 = egui::Color32::from_rgb(23, 111, 70);

/// The VEHICLE column (the aircraft preview above the choices): narrower where that keeps it
/// beside the other columns.
pub(crate) const VEHICLE_SPAN: Span = Span::Shrink(260.0, 340.0);

const KINDS: [MissionKind; 8] = [
    MissionKind::Strike,
    MissionKind::Air,
    MissionKind::Cap,
    MissionKind::Intercept,
    MissionKind::Cas,
    MissionKind::StrikeTraining,
    MissionKind::AirTraining,
    MissionKind::DroneDefense,
];

/// The window size the screens that do not reflow (the debrief, the in-flight menu) are laid out
/// for (logical pixels, the desktop window's).
const UI_REFERENCE: egui::Vec2 = egui::vec2(1280.0, 768.0);
/// The window size the screens that reflow (`layout.rs`) are laid out for: they fit any window
/// from this size up at full scale, and zoom out only below it.
const REFLOW_REFERENCE: egui::Vec2 = egui::vec2(800.0, 600.0);
/// The furthest the menus zoom out to fit a small window (a phone on its side).
const UI_ZOOM_MIN: f32 = 0.3;

/// The player's interface size (OPTIONS > GRAPHICS, `Settings::ui_scale`), as f32 bits.
static UI_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);

/// Sets the player's interface size (1: the screens' own; up to `UI_SCALE_RANGE`'s end where
/// the window has room).
pub(crate) fn set_ui_scale(scale: f32) {
    UI_SCALE.store(scale.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

fn ui_scale() -> f32 {
    f32::from_bits(UI_SCALE.load(std::sync::atomic::Ordering::Relaxed))
}

/// The interface scale: smaller windows than `UI_REFERENCE` (small laptops, a phone or tablet
/// in the browser) zoom out to fit it, larger ones keep it, or grow to the player's interface
/// size where they have room; `--ui-zoom f` sets it instead.
pub(crate) fn apply_ui_zoom(ctx: &egui::Context) {
    apply_zoom(ctx, UI_REFERENCE);
}

/// `apply_ui_zoom` for the screens that reflow: only windows smaller than `REFLOW_REFERENCE`
/// zoom out, the others show the screen at full scale in as many columns as fit.
pub(crate) fn apply_reflow_zoom(ctx: &egui::Context) {
    apply_zoom(ctx, REFLOW_REFERENCE);
}

fn apply_zoom(ctx: &egui::Context, reference: egui::Vec2) {
    let arg = std::env::args()
        .collect::<Vec<_>>()
        .windows(2)
        .find(|w| w[0] == "--ui-zoom")
        .and_then(|w| w[1].parse::<f32>().ok());
    // The window's own size: the content rectangle is in zoomed points.
    let window = ctx.content_rect().size() * ctx.zoom_factor();
    let Some(z) = arg.or_else(|| fit_zoom(window, reference, ui_scale())) else { return };
    if (ctx.zoom_factor() - z).abs() > 0.005 {
        ctx.set_zoom_factor(z);
    }
}

/// The zoom that fits `reference` into a window this size, at most the player's interface size
/// `scale` (None before it has a size).
fn fit_zoom(window: egui::Vec2, reference: egui::Vec2, scale: f32) -> Option<f32> {
    (window.min_elem() > 0.0)
        .then(|| (window.x / reference.x).min(window.y / reference.y).min(scale).max(UI_ZOOM_MIN))
}

pub(crate) fn apply_terminal_style(style: &mut egui::Style) {
    use egui::{CornerRadius, FontFamily::Monospace, FontId, Shadow, Stroke, TextStyle};
    style.text_styles = [
        (TextStyle::Heading, FontId::new(26.0, Monospace)),
        (TextStyle::Body, FontId::new(15.0, Monospace)),
        (TextStyle::Button, FontId::new(15.0, Monospace)),
        (TextStyle::Small, FontId::new(12.0, Monospace)),
        (TextStyle::Monospace, FontId::new(15.0, Monospace)),
    ]
    .into();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.window_fill = BG;
    v.panel_fill = BG;
    v.extreme_bg_color = egui::Color32::BLACK;
    v.faint_bg_color = FIELD;
    v.window_stroke = Stroke::new(2.0, EDGE);
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.selection.bg_fill = LIT_BOTTOM;
    v.selection.stroke = Stroke::new(1.0, BRIGHT);
    for (w, bg, fg, edge) in [
        (&mut v.widgets.noninteractive, BG, GREEN, FRAME),
        (&mut v.widgets.inactive, FIELD, GREEN, FRAME),
        (&mut v.widgets.hovered, HOVER, BRIGHT, EDGE),
        (&mut v.widgets.active, LIT_BOTTOM, BRIGHT, EDGE),
        (&mut v.widgets.open, FIELD, GREEN, FRAME),
    ] {
        w.bg_fill = bg;
        w.weak_bg_fill = bg;
        w.fg_stroke = Stroke::new(1.5, fg);
        w.bg_stroke = Stroke::new(1.0, edge);
        w.corner_radius = CornerRadius::ZERO;
        w.expansion = 0.0;
    }
    style.spacing.item_spacing = egui::vec2(8.0, 5.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.interact_size.y = 24.0;
    style.spacing.icon_width = 18.0;
    style.spacing.icon_width_inner = 10.0;
}

/// Hover text: a short list of facts.
pub(crate) fn facts(resp: egui::Response, facts: &[&str]) -> egui::Response {
    resp.on_hover_ui(|ui| {
        ui.set_max_width(380.0);
        for f in facts {
            ui.label(egui::RichText::new(format!("> {f}")).size(14.0));
        }
    })
}

/// `text` in monospace, smaller if it is wider than `width` points (a translation longer than
/// the English), down to 70 % of the size: a label's truncation takes what still does not fit.
pub(crate) fn fit_monospace(ui: &egui::Ui, text: egui::RichText, width: f32) -> egui::RichText {
    let size = egui::TextStyle::Monospace.resolve(ui.style()).size;
    let font = egui::FontId::monospace(size);
    let w = ui.painter().layout_no_wrap(text.text().to_string(), font, GREEN).size().x;
    let text = text.monospace();
    if w <= width { text } else { text.size((size * width / w).max(size * 0.7)) }
}

pub(crate) fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(format!("[ {} ]", title.to_uppercase())).color(AMBER).size(14.0));
}

/// A framed group of sections under a bright title, filling the column.
pub(crate) fn group<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let r = egui::Frame::new()
        .stroke(egui::Stroke::new(1.0, FRAME))
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title.to_uppercase()).size(16.0).color(BRIGHT));
            add(ui)
        })
        .inner;
    ui.add_space(6.0);
    r
}

/// A dropdown over `options` (value, name, hover facts), the selected one's facts on the button.
/// The mouse wheel over the button steps to the previous (up) or next (down) option, as in
/// Windows.
pub(crate) fn dropdown<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut T,
    options: impl IntoIterator<Item = (T, &'static str, &'static [&'static str])> + Clone,
) {
    let (name, f) =
        options.clone().into_iter().find(|o| o.0 == *value).map_or(("", &[][..]), |o| (o.1, o.2));
    let resp = egui::ComboBox::from_id_salt(id)
        .selected_text(name)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (v, name, f) in options.clone() {
                facts(ui.selectable_value(value, v, name), f);
            }
        })
        .response;
    let notches = wheel_notches(ui, &resp);
    if notches != 0 {
        let values: Vec<T> = options.into_iter().map(|o| o.0).collect();
        if let Some(i) = values.iter().position(|v| v == value) {
            let to = i.saturating_add_signed(-notches as isize).min(values.len() - 1);
            if to != i {
                *value = values[to];
                ui.ctx().request_repaint();
            }
        }
    }
    facts(resp, f);
}

/// The wheel's rest (s) that ends a turn, the next one going to whatever is under the pointer.
const WHEEL_REST: f64 = 0.5;

/// The current wheel turn, shared by all dropdowns: it belongs to the dropdown under the pointer
/// when it started, or to none, so scrolling a panel past a dropdown does not change it.
#[derive(Clone, Copy, Default)]
struct WheelTurn {
    owner: Option<egui::Id>,
    /// When the turn started and when the wheel last moved (egui time, s).
    start: f64,
    last: f64,
    /// The owner's scroll not yet a whole notch (a touchpad's fine scroll).
    lines: f32,
}

/// The whole wheel notches turned over `resp` this frame (positive: up), the plain wheel only
/// (Ctrl zooms, Shift scrolls sideways). The owner swallows the scroll so the panel under it stays
/// put.
fn wheel_notches(ui: &egui::Ui, resp: &egui::Response) -> i32 {
    let ctx = ui.ctx();
    let line = ctx.options(|o| o.input_options.line_scroll_speed).max(1.0);
    let (lines, now) = ctx.input(|i| {
        let lines: f32 = i
            .events
            .iter()
            .map(|e| match e {
                egui::Event::MouseWheel { unit, delta, modifiers, .. } if modifiers.is_none() => {
                    match unit {
                        egui::MouseWheelUnit::Point => delta.y / line,
                        _ => delta.y,
                    }
                }
                _ => 0.0,
            })
            .sum();
        (lines, i.time)
    });
    let hovered = resp.hovered();
    if lines == 0.0 && !hovered {
        return 0;
    }
    let notches = ctx.data_mut(|d| {
        let turn = d.get_temp_mut_or_default::<WheelTurn>(egui::Id::new("dropdown_wheel_turn"));
        // The first dropdown to see this frame's scroll updates the turn for all of them.
        if lines != 0.0 && turn.last != now {
            if now - turn.last > WHEEL_REST {
                *turn = WheelTurn { start: now, ..Default::default() };
            }
            turn.last = now;
        }
        if !hovered {
            return None;
        }
        if turn.start == now {
            turn.owner = Some(resp.id);
        }
        (turn.owner == Some(resp.id)).then(|| {
            turn.lines += lines;
            let n = turn.lines.trunc();
            turn.lines -= n;
            n as i32
        })
    });
    match notches {
        Some(n) => {
            ctx.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
            n
        }
        None => 0,
    }
}

/// A labelled CLASSIC / MODERN slide switch; `modern` is the right position.
pub(crate) fn slide_switch(ui: &mut egui::Ui, label: &str, modern: &mut bool) -> egui::Response {
    two_way_switch(ui, label, modern, (t!("classic"), t!("modern")))
}

/// A labelled slide switch between two settings (`sides`: left, right); `right` is the right
/// position. The track is as wide as its words; a label that does not fit beside it goes above.
fn two_way_switch(
    ui: &mut egui::Ui,
    label: &str,
    modern: &mut bool,
    sides: (&str, &str),
) -> egui::Response {
    let font = egui::FontId::monospace(12.0);
    let side_font = egui::FontId::monospace(11.0);
    let label = label.to_uppercase();
    let text_width = |t: &str, f: &egui::FontId| {
        ui.painter().layout_no_wrap(t.to_string(), f.clone(), GREEN).size().x
    };
    let half =
        (text_width(sides.0, &side_font).max(text_width(sides.1, &side_font)) + 8.0).max(54.0);
    let track_width = 2.0 * half;
    let beside = text_width(&label, &font) + 8.0 + track_width;
    // One width for every switch of a column, so that their tracks line up.
    let width = ui.available_width().min(260.0);
    let height = if beside > width { 40.0 } else { 22.0 };
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    if resp.clicked() {
        *modern = !*modern;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_responsive(resp.id, *modern);
        let hovered = resp.hovered();
        let p = ui.painter();
        p.text(
            egui::pos2(rect.left(), rect.top() + 11.0),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            if hovered { BRIGHT } else { GREEN },
        );
        // The track: two halves, the knob slides over the selected one.
        let track = egui::Rect::from_min_max(
            egui::pos2(rect.right() - track_width, rect.bottom() - 22.0),
            rect.right_bottom(),
        );
        p.rect_filled(track, 0.0, FIELD);
        p.rect_stroke(
            track,
            0.0,
            egui::Stroke::new(1.0, if hovered { BRIGHT } else { DIM }),
            egui::StrokeKind::Inside,
        );
        let knob = egui::Rect::from_min_size(
            egui::pos2(track.left() + t * half, track.top()),
            egui::vec2(half, track.height()),
        )
        .shrink(2.0);
        p.rect_filled(knob, 0.0, if *modern { DIM } else { AMBER.gamma_multiply(0.55) });
        for (i, (text, on)) in [(sides.0, !*modern), (sides.1, *modern)].into_iter().enumerate() {
            let center = egui::pos2(track.left() + half * (i as f32 + 0.5), track.center().y);
            p.text(
                center,
                egui::Align2::CENTER_CENTER,
                text,
                side_font.clone(),
                if on { BRIGHT } else { DIM },
            );
        }
    }
    resp
}

pub(crate) fn big_button(text: &str) -> BigButton {
    BigButton {
        text: text.to_string(),
        min_size: egui::vec2(170.0, 50.0),
        fill: None,
        primary: false,
        icon: None,
        left: false,
    }
}

/// The icon font's family in egui (`add_icon_font`).
static ICON_FAMILY: std::sync::LazyLock<egui::FontFamily> =
    std::sync::LazyLock::new(|| egui::FontFamily::Name("lucide".into()));

pub(crate) fn icon_family() -> egui::FontFamily {
    ICON_FAMILY.clone()
}

/// Whether `ctx` has the icon font yet (`add_icon_font`): painting with it before would panic.
fn has_icon_font(ctx: &egui::Context) -> bool {
    ctx.fonts(|f| f.definitions().families.contains_key(&*ICON_FAMILY))
}

/// Gives `ctx` the in-flight menu's icon font, from its next pass on (`BigButton::icon`,
/// `icon_text`), with the fonts of the language (`crate::i18n::egui_fonts`: a font added
/// alone would be lost when the fonts of the language replace it).
pub(crate) fn add_icon_font(ctx: &egui::Context) {
    if crate::flight_menu::ICON_FONT.is_none() || has_icon_font(ctx) {
        return;
    }
    ctx.set_fonts(crate::i18n::egui_fonts(stealth_i18n::language()));
}

/// A small button's text after its icon (as `BigButton::icon`), in the text's size and colour;
/// the text alone before the icon font is added.
pub(crate) fn icon_text(
    ui: &egui::Ui,
    icon: char,
    text: impl Into<egui::RichText>,
) -> egui::WidgetText {
    let text = text.into();
    if !has_icon_font(ui.ctx()) {
        return text.into();
    }
    let mut job = egui::text::LayoutJob::default();
    job.append(&icon.to_string(), 0.0, egui::TextFormat::default());
    let font = egui::FontSelection::Style(egui::TextStyle::Button);
    text.append_to(&mut job, ui.style(), font, egui::Align::Center);
    let Some(format) = job.sections.get(1).map(|s| s.format.clone()) else { return job.into() };
    job.sections[1].leading_space = 6.0;
    job.sections[0].format = egui::TextFormat {
        font_id: egui::FontId::new(format.font_id.size, ICON_FAMILY.clone()),
        ..format
    };
    job.into()
}

/// A tiny button with an icon and no label (a pencil, a trash can); what it does goes in its
/// tooltip. Blank before the icon font is added.
pub(crate) fn icon_button(ui: &mut egui::Ui, icon: char) -> egui::Response {
    // Even a blank text in the unbound icon family would panic.
    let text = if has_icon_font(ui.ctx()) {
        egui::RichText::new(icon.to_string()).family(ICON_FAMILY.clone())
    } else {
        egui::RichText::new("")
    };
    let text = text.size(13.0);
    ui.add(egui::Button::new(text).min_size(egui::vec2(24.0, 20.0)))
}

/// Lucide icons (code points) of the menus' buttons, one per button name: the same everywhere
/// (the in-flight menu's too).
pub(crate) mod icon {
    pub(crate) const SINGLE_MISSION: char = '\u{e0ac}'; // crosshair
    pub(crate) const CAREER: char = '\u{e36f}'; // medal
    pub(crate) const CAMPAIGN: char = '\u{e110}'; // map
    pub(crate) const MULTIPLAYER: char = '\u{e1a4}'; // users
    pub(crate) const OPTIONS: char = '\u{e29a}'; // sliders-horizontal
    pub(crate) const QUIT: char = '\u{e140}'; // power
    pub(crate) const REFERENCE: char = '\u{e05f}'; // book-open
    /// TOOLS.
    pub(crate) const TOOLS: char = '\u{e1b1}'; // wrench
    /// RECORDINGS, and the bar playing one.
    pub(crate) const RECORDINGS: char = '\u{e0d0}'; // film
    pub(crate) const REWIND: char = '\u{e147}'; // rewind
    pub(crate) const FAST_FORWARD: char = '\u{e0bd}'; // fast-forward
    pub(crate) const PREVIOUS: char = '\u{e06e}'; // chevron-left
    pub(crate) const HIDE: char = '\u{e0bb}'; // eye-off
    /// LIVERY EDITOR.
    pub(crate) const LIVERIES: char = '\u{e2e7}'; // paintbrush
    /// CUSTOM MISSION: the player's own missions.
    pub(crate) const CUSTOM_MISSION: char = '\u{e1f9}'; // pencil
    /// The browser's DOWNLOAD, a voice's DOWNLOAD.
    pub(crate) const DOWNLOAD: char = '\u{e0b2}'; // download
    #[cfg(target_arch = "wasm32")]
    pub(crate) const DISCORD: char = '\u{e116}'; // message-circle
    pub(crate) const BACK: char = '\u{e048}'; // arrow-left
    /// NEW MISSION, NEW SORTIE.
    pub(crate) const NEW_MISSION: char = '\u{e2c5}'; // dices
    pub(crate) const LOAD: char = '\u{e247}'; // folder-open
    /// FLY, FLY NEXT SORTIE, TAKE OFF.
    pub(crate) const FLY: char = '\u{e3ce}'; // plane-takeoff
    /// FLY IN VR, IN VR.
    pub(crate) const VR: char = '\u{e656}'; // rectangle-goggles
    pub(crate) const DELETE: char = '\u{e18e}'; // trash-2
    pub(crate) const CANCEL: char = '\u{e1b2}'; // x
    /// START, START TOUR, PLAY.
    pub(crate) const START: char = '\u{e13c}'; // play
    pub(crate) const PAUSE: char = '\u{e12e}'; // pause
    pub(crate) const CONTINUE: char = '\u{e073}'; // chevrons-right
    pub(crate) const REARM: char = '\u{e2af}'; // fuel
    /// END SORTIE, END MISSION.
    pub(crate) const END_SORTIE: char = '\u{e10e}'; // log-out
    /// SAVE & EXIT, SAVE MISSION.
    pub(crate) const SAVE: char = '\u{e14d}'; // save
    pub(crate) const DISCONNECT: char = '\u{e45d}'; // unplug
    /// ORDER INSERTION, FLY THE UH-60.
    pub(crate) const HELICOPTER: char = '\u{e69d}'; // helicopter
    pub(crate) const ACCEPT: char = '\u{e07c}'; // circle-check
    /// CONTROL, ENTER: man an air defence station.
    pub(crate) const CONTROL: char = '\u{e497}'; // radar
    pub(crate) const SEND: char = '\u{e152}'; // send
    pub(crate) const BRIEFED: char = '\u{e086}'; // clipboard-list
    pub(crate) const RESULTS: char = '\u{e106}'; // list
    pub(crate) const FLIGHT_MAP: char = CAMPAIGN;
    /// CLEAR, CLEAR ALL.
    pub(crate) const CLEAR: char = '\u{e28f}'; // eraser
    pub(crate) const DONE: char = '\u{e06c}'; // check
    /// RESET, DEFAULTS, DEFAULT KEYS.
    pub(crate) const RESET: char = '\u{e148}'; // rotate-ccw
    /// HOST, HOST NEW, HOST A GAME.
    pub(crate) const HOST: char = '\u{e153}'; // server
    /// JOIN, CONNECT.
    pub(crate) const JOIN: char = '\u{e10d}'; // log-in
    pub(crate) const REFRESH: char = '\u{e145}'; // refresh-cw
    pub(crate) const ENLIST: char = '\u{e1a2}'; // user-plus
    /// A pilot's rename.
    pub(crate) const RENAME: char = '\u{e1f9}'; // pencil
    /// KEYS AND JOYSTICK, the in-flight menu's CONTROLS.
    pub(crate) const KEYS: char = '\u{e355}'; // joystick
    pub(crate) const PLAN_ROUTE: char = '\u{e53e}'; // route
    pub(crate) const LOADOUT: char = '\u{e2ff}'; // bomb
    // The campaign screen's rail, map controls and briefing.
    pub(crate) const MISSIONS: char = '\u{e180}'; // target
    pub(crate) const FLIGHTS: char = '\u{e1de}'; // plane
    pub(crate) const AIR_DEFENCE: char = '\u{e158}'; // shield
    pub(crate) const SUPPLY: char = '\u{e194}'; // truck
    pub(crate) const PLAYERS: char = MULTIPLAYER;
    pub(crate) const DEBRIEF: char = '\u{e04f}'; // award
    pub(crate) const LOG: char = '\u{e45f}'; // scroll-text
    pub(crate) const CHAT: char = '\u{e117}'; // message-square
    /// OPTIONS > SOUND's LIST OF COMMANDS.
    pub(crate) const INFO: char = '\u{e0f9}'; // info
    pub(crate) const LAYERS: char = '\u{e52a}'; // layers-2
    pub(crate) const ZOOM_IN: char = '\u{e13d}'; // plus
    pub(crate) const ZOOM_OUT: char = '\u{e11c}'; // minus
    pub(crate) const FIT: char = '\u{e112}'; // maximize
    pub(crate) const NEXT: char = '\u{e06f}'; // chevron-right
    pub(crate) const COLLAPSE: char = '\u{e06d}'; // chevron-down
    pub(crate) const EXPAND: char = '\u{e070}'; // chevron-up
    pub(crate) const WAR: char = CAMPAIGN;
    pub(crate) const GROUND: char = '\u{e2b4}'; // swords
    pub(crate) const WEATHER: char = '\u{e216}'; // cloud-sun
    pub(crate) const CLOCK: char = '\u{e087}'; // clock-4
    pub(crate) const MATERIEL: char = '\u{e129}'; // package
    pub(crate) const OBJECTIVE: char = '\u{e0d1}'; // flag
    pub(crate) const DEFEND: char = '\u{e1fe}'; // shield-alert
    pub(crate) const WATCH: char = '\u{e0ba}'; // eye
    pub(crate) const ADD: char = '\u{e081}'; // circle-plus
}

/// A framed button that lights up (a green gradient, a glowing frame) under the mouse, as the
/// in-flight menu's highlighted row; a primary one (FLY, CONTINUE) is always lit.
pub(crate) struct BigButton {
    text: String,
    min_size: egui::Vec2,
    /// A flat colour of its own instead (a red DELETE).
    fill: Option<egui::Color32>,
    primary: bool,
    /// A Lucide icon before the label.
    icon: Option<char>,
    /// The icon and the label at the left instead of centred.
    left: bool,
}

/// A laid out text.
type Galley = std::sync::Arc<egui::Galley>;

/// A big button's label size, the space between its icon and its label, and (left-aligned)
/// between its left edge and its icon.
const BIG_SIZE: f32 = 22.0;
const BIG_GAP: f32 = 12.0;
const BIG_INDENT: f32 = 20.0;

impl BigButton {
    pub(crate) fn icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    pub(crate) fn min_size(mut self, size: egui::Vec2) -> Self {
        self.min_size = size;
        self
    }

    pub(crate) fn fill(mut self, fill: egui::Color32) -> Self {
        self.fill = Some(fill);
        self
    }

    pub(crate) fn primary(mut self) -> Self {
        self.primary = true;
        self
    }

    pub(crate) fn left(mut self) -> Self {
        self.left = true;
        self
    }

    /// The label and the icon laid out, and how far the label is after the icon's start.
    fn layout(&self, ctx: &egui::Context) -> (Galley, Option<Galley>, f32) {
        let layout = |text: String, font| {
            ctx.fonts_mut(|f| f.layout(text, font, egui::Color32::PLACEHOLDER, f32::INFINITY))
        };
        let galley = layout(self.text.clone(), egui::FontId::monospace(BIG_SIZE));
        // Before its font is added (the first pass) there is no icon.
        let icon = self
            .icon
            .filter(|_| has_icon_font(ctx))
            .map(|icon| layout(icon.to_string(), egui::FontId::new(BIG_SIZE, ICON_FAMILY.clone())));
        let lead = icon.as_ref().map_or(0.0, |g| g.size().x + BIG_GAP);
        (galley, icon, lead)
    }

    /// The width its icon and label need (at least `min_size`'s).
    pub(crate) fn width(&self, ctx: &egui::Context) -> f32 {
        let (galley, _, lead) = self.layout(ctx);
        let padding = ctx.global_style().spacing.button_padding.x;
        let indent = if self.left { BIG_INDENT } else { padding };
        (galley.size().x + lead + 2.0 * indent).max(self.min_size.x)
    }
}

impl egui::Widget for BigButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let (galley, icon, lead) = self.layout(ui.ctx());
        let padding = ui.spacing().button_padding;
        let size =
            egui::vec2(self.width(ui.ctx()), galley.size().y + 2.0 * padding.y).max(self.min_size);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let enabled = ui.is_enabled();
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &self.text)
        });
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        // The keyboard's or the gamepad's focus lights it as the pointer does (`menu_nav`).
        let focused = enabled && resp.has_focus();
        let hovered = enabled && (resp.hovered() || focused);
        let pressed = hovered && resp.is_pointer_button_down_on();
        if focused {
            p.rect_stroke(
                rect.expand(3.0),
                0.0,
                egui::Stroke::new(1.5, AMBER),
                egui::StrokeKind::Outside,
            );
        }
        let text = match self.fill {
            _ if !enabled => DIM,
            Some(fill) => {
                let fill =
                    if hovered { fill.lerp_to_gamma(egui::Color32::WHITE, 0.15) } else { fill };
                p.rect_filled(rect, 0.0, fill);
                let edge = if hovered { BRIGHT } else { FRAME };
                p.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                BRIGHT
            }
            None if self.primary || hovered => {
                let (top, bottom) =
                    if pressed { (LIT_BOTTOM, LIT_TOP) } else { (LIT_TOP, LIT_BOTTOM) };
                let mut mesh = egui::Mesh::default();
                for (corner, colour) in [
                    (rect.left_top(), top),
                    (rect.right_top(), top),
                    (rect.right_bottom(), bottom),
                    (rect.left_bottom(), bottom),
                ] {
                    mesh.colored_vertex(corner, colour);
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                p.add(mesh);
                let glow = EDGE.gamma_multiply(if hovered { 0.45 } else { 0.25 });
                p.rect_stroke(rect, 0.0, egui::Stroke::new(4.0, glow), egui::StrokeKind::Outside);
                p.rect_stroke(rect, 0.0, egui::Stroke::new(1.5, EDGE), egui::StrokeKind::Inside);
                BRIGHT
            }
            None => {
                p.rect_filled(rect, 0.0, FIELD);
                p.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, FRAME), egui::StrokeKind::Inside);
                GREEN
            }
        };
        // The icon then the label, centred together (or at the left).
        let left = if self.left {
            rect.left() + BIG_INDENT
        } else {
            rect.center().x - (lead + galley.size().x) / 2.0
        };
        if let Some(icon) = icon {
            let at = egui::pos2(left, rect.center().y - icon.size().y / 2.0);
            p.galley(at, icon, text);
        }
        let at = egui::pos2(left + lead, rect.center().y - galley.size().y / 2.0);
        p.galley(at, galley, text);
        resp
    }
}

/// A window drawn as a terminal panel, as the in-flight menu's screen: cut corners and a
/// glowing edge, the title in a slanted tab at the top-left (after two slanted marks), a dim
/// note at the top-right, a stepped rule under them.
pub(crate) struct Panel<'a> {
    title: &'a str,
    /// After the title, in the tab (a career sortie's tour).
    after: Option<egui::RichText>,
    note: String,
}

/// Space between a panel's edge and its contents, how far its corners are cut, how far in its
/// edge is (room for the glow, inside the window).
pub(crate) const PANEL_MARGIN: f32 = 16.0;
const PANEL_CUT: f32 = 16.0;
const PANEL_INSET: f32 = 3.0;
/// The logo's width before the title; how far the title tab reaches past the title and how far
/// its right side slants.
const PANEL_LOGO: f32 = 30.0;
const PANEL_TAB: f32 = 24.0;
const PANEL_SLANT: f32 = 18.0;

/// Where a panel's header put the logo, the right end of the title and the header's row.
type Head = (egui::Rect, f32, egui::Rect);

impl<'a> Panel<'a> {
    pub(crate) fn new(title: &'a str) -> Self {
        Self { title, after: None, note: String::new() }
    }

    pub(crate) fn after(mut self, text: egui::RichText) -> Self {
        self.after = Some(text);
        self
    }

    pub(crate) fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    /// The narrowest window whose title tab still ends before its cut corner (the title alone,
    /// without `after` or the note).
    pub(crate) fn min_width(&self, ctx: &egui::Context) -> f32 {
        let style = ctx.global_style();
        let font = egui::TextStyle::Heading.resolve(&style);
        let title = ctx.fonts_mut(|f| {
            f.layout(self.title.to_string(), font, egui::Color32::PLACEHOLDER, f32::INFINITY)
        });
        let end = PANEL_MARGIN + PANEL_LOGO + style.spacing.item_spacing.x + title.size().x;
        end + PANEL_TAB + PANEL_SLANT + PANEL_CUT + PANEL_INSET + 8.0
    }

    /// Shows `window` (its frame replaced) with the header and `add` on the panel, painted
    /// behind them at the window's size.
    pub(crate) fn window<R>(
        self,
        window: egui::Window<'_>,
        ctx: &egui::Context,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Option<egui::InnerResponse<Option<R>>> {
        let mut back = None;
        let frame = egui::Frame::new().inner_margin(PANEL_MARGIN);
        let (title, after) = (self.title, self.after);
        let r = window.frame(frame).show(ctx, |ui| {
            let shape = ui.painter().add(egui::Shape::Noop);
            back = Some((shape, header(ui, title, after)));
            add(ui)
        })?;
        // The note and the marks at the right of the window as it came out (contents wider
        // than the window's width widen it).
        if let Some((shape, head)) = back {
            let painter = ctx.layer_painter(r.response.layer_id);
            let note = painter.layout_no_wrap(self.note, egui::FontId::monospace(15.0), DIM);
            painter.set(shape, panel_shapes(r.response.rect, head, note));
        }
        Some(r)
    }
}

/// A panel's header row: the room for the logo, the title, `after` it.
fn header(ui: &mut egui::Ui, title: &str, after: Option<egui::RichText>) -> Head {
    let row = ui.horizontal(|ui| {
        let (logo, _) = ui.allocate_exact_size(egui::vec2(PANEL_LOGO, 24.0), egui::Sense::hover());
        let mut end = ui.label(egui::RichText::new(title).heading().color(BRIGHT)).rect.right();
        if let Some(after) = after {
            end = ui.label(after).rect.right();
        }
        (logo, end)
    });
    ui.add_space(12.0);
    let (logo, end) = row.inner;
    (logo, end, row.response.rect)
}

/// Two slanted bars in `rect`, leaning right (`lean` > 0) or left.
fn slashes(rect: egui::Rect, lean: f32, colour: egui::Color32) -> [egui::Shape; 2] {
    let w = rect.width() * 0.3;
    std::array::from_fn(|i| {
        let x = if lean > 0.0 { rect.left() } else { rect.left() - lean } + i as f32 * w * 1.6;
        let (b, t) = (rect.bottom(), rect.top());
        egui::Shape::convex_polygon(
            vec![
                egui::pos2(x, b),
                egui::pos2(x + w, b),
                egui::pos2(x + w + lean, t),
                egui::pos2(x + lean, t),
            ],
            colour,
            egui::Stroke::NONE,
        )
    })
}

/// A panel's background, tab, note, marks, rule and edge in the window's `rect`.
fn panel_shapes(
    rect: egui::Rect,
    (logo, end, row): Head,
    note: std::sync::Arc<egui::Galley>,
) -> egui::Shape {
    use egui::{Shape, Stroke, pos2};
    let rule = row.bottom() + 6.0;
    let marks = egui::Rect::from_min_max(
        pos2(rect.right() - PANEL_MARGIN - 30.0, row.center().y - 9.0),
        pos2(rect.right() - PANEL_MARGIN, row.center().y + 9.0),
    );
    let r = rect.shrink(PANEL_INSET);
    let k = PANEL_CUT;
    let outline = vec![
        pos2(r.left() + k, r.top()),
        pos2(r.right() - k, r.top()),
        pos2(r.right(), r.top() + k),
        pos2(r.right(), r.bottom() - k),
        pos2(r.right() - k, r.bottom()),
        pos2(r.left() + k, r.bottom()),
        pos2(r.left(), r.bottom() - k),
        pos2(r.left(), r.top() + k),
    ];
    let slant = PANEL_SLANT;
    let tab = end + PANEL_TAB + slant;
    let line = Stroke::new(1.5, DIM);
    // The rule steps up past the tab, where there is room.
    let step = (r.right() - 190.0).max(tab + 30.0);
    let rule_line = if step + 40.0 < r.right() {
        vec![
            pos2(r.left(), rule),
            pos2(step, rule),
            pos2(step + 10.0, rule - 10.0),
            pos2(r.right(), rule - 10.0),
        ]
    } else {
        vec![pos2(r.left(), rule), pos2(r.right(), rule)]
    };
    let mut shapes = vec![
        Shape::convex_polygon(outline.clone(), BG, Stroke::NONE),
        Shape::convex_polygon(
            vec![
                pos2(r.left() + k, r.top()),
                pos2(tab, r.top()),
                pos2(tab - slant, rule),
                pos2(r.left(), rule),
                pos2(r.left(), r.top() + k),
            ],
            FIELD,
            Stroke::NONE,
        ),
        Shape::line_segment([pos2(tab, r.top()), pos2(tab - slant, rule)], line),
        Shape::line(rule_line, line),
    ];
    shapes.extend(slashes(logo.shrink2(egui::vec2(0.0, 2.0)), 10.0, GREEN));
    // Each where there is room right of the tab.
    if tab + 10.0 < marks.left() {
        shapes.extend(slashes(marks, -9.0, GREEN));
    }
    let at = pos2(marks.left() - 10.0 - note.size().x, row.center().y - note.size().y / 2.0);
    if tab + 16.0 < at.x {
        shapes.push(Shape::galley(at, note, DIM));
    }
    shapes.push(Shape::closed_line(outline.clone(), Stroke::new(6.0, EDGE.gamma_multiply(0.22))));
    shapes.push(Shape::closed_line(outline, Stroke::new(2.0, EDGE)));
    Shape::Vec(shapes)
}

/// The rule above a panel's buttons, stepping up towards the right as the in-flight menu's
/// footer.
pub(crate) fn footer_rule(ui: &mut egui::Ui) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 14.0), egui::Sense::hover());
    let (y, step) = (rect.bottom() - 2.0, rect.right() - 190.0);
    ui.painter().line(
        vec![
            egui::pos2(rect.left(), y),
            egui::pos2(step, y),
            egui::pos2(step + 10.0, y - 10.0),
            egui::pos2(rect.right(), y - 10.0),
        ],
        egui::Stroke::new(1.5, DIM),
    );
}

type SettingsMut<'a> = ResMut<'a, crate::settings::Settings>;

/// The order the menus list the theaters in (`THEATERS` indices, which stay as they are for
/// saves, the network and the simulation): the modern drone wars first, then the classics.
pub const THEATER_ORDER: [usize; 12] = [9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 8];

/// The theaters as a list of radio buttons (in a box that scrolls where the window is not high
/// enough for all), or a dropdown where it is too small for a few (`list`, from `Split::list`).
pub(crate) fn theater_options(
    ui: &mut egui::Ui,
    theater: &mut usize,
    era: stealth_mission::Era,
    list: ListFit,
) {
    section(ui, t!("section-theater"));
    // Only the era's theaters.
    if !crate::era::offers(*theater, era) {
        *theater = crate::era::first_theater(era);
    }
    let order = THEATER_ORDER.into_iter().filter(move |&i| crate::era::offers(i, era));
    if list.is_dropdown() {
        let options =
            order.map(|i| (i, crate::era::theater_name(i, era), crate::i18n::theater_facts(i)));
        dropdown(ui, "theater", theater, options);
        return;
    }
    list.rows(ui, |ui, first| {
        for i in order.clone() {
            let row = facts(
                ui.radio_value(theater, i, crate::era::theater_name(i, era)),
                crate::i18n::theater_facts(i),
            );
            if first && *theater == i {
                row.scroll_to_me(Some(egui::Align::Center));
            }
        }
    });
}

pub(crate) fn opponent_options(ui: &mut egui::Ui, opponents: &mut u8) {
    section(ui, t!("section-opponents"));
    let options =
        (0..4).map(|o| (o, crate::i18n::opponents_name(o), crate::i18n::opponents_facts(o)));
    dropdown(ui, "opponents", opponents, options);
}

pub(crate) fn situation_options(ui: &mut egui::Ui, roe: &mut u8) {
    section(ui, t!("section-situation"));
    let options = (0..3).map(|r| (r, crate::i18n::roe_name(r), crate::i18n::roe_facts(r)));
    dropdown(ui, "situation", roe, options);
}

fn mission_options(ui: &mut egui::Ui, state: &mut MenuState) {
    section(ui, t!("section-mission"));
    let drones =
        stealth_formats::drone_theater(THEATERS[state.theater].0) && state.era.has_drones();
    if !drones && state.kind == MissionKind::DroneDefense {
        state.kind = MissionKind::Air;
    }
    if state.station == Some(QuickStation::Drones) && !state.era.has_drones() {
        state.station = None;
    }
    // The mission kinds, then free flight (no enemy, a route over random places), then the
    // quick air defence missions.
    #[derive(Clone, Copy, PartialEq)]
    enum Choice {
        Kind(MissionKind),
        Free,
        Station(QuickStation),
    }
    let options = KINDS
        .into_iter()
        .filter(|k| *k != MissionKind::DroneDefense || drones)
        .map(|k| (Choice::Kind(k), crate::i18n::kind_name(k), crate::i18n::kind_facts(k)))
        .chain([(Choice::Free, t!("opponents-free"), crate::i18n::free_flight_facts())])
        .chain(
            QuickStation::ALL
                .into_iter()
                .filter(|&q| q != QuickStation::Drones || state.era.has_drones())
                .map(|q| (Choice::Station(q), t!(q.id()), t_lines!(&format!("{}.facts", q.id())))),
        );
    let mut choice = match (state.station, state.free_flight) {
        (Some(q), _) => Choice::Station(q),
        (None, true) => Choice::Free,
        (None, false) => Choice::Kind(state.kind),
    };
    dropdown(ui, "mission", &mut choice, options);
    state.free_flight = choice == Choice::Free;
    state.station = None;
    match choice {
        Choice::Kind(k) => state.kind = k,
        Choice::Station(q) => state.station = Some(q),
        Choice::Free => {}
    }
}

/// A single mission's air defences or enemy aircraft (`id`: the section's and the levels'
/// message ids, `section-<id>` and `<id>-<level>`).
fn amount_options(ui: &mut egui::Ui, amount: &mut Amount, id: &str) {
    section(ui, t!(&format!("section-{id}")));
    let options = Amount::ALL.into_iter().map(|a| {
        let key = format!("{id}-{}", a.name());
        (a, t!(&key), t_lines!(&format!("{key}.facts")))
    });
    dropdown(ui, id, amount, options);
}

/// A single mission's length: how far the targets are, how long the route's legs.
fn length_options(ui: &mut egui::Ui, length: &mut Length) {
    section(ui, t!("section-length"));
    let options = Length::ALL.into_iter().map(|l| {
        let key = format!("length-{}", l.name());
        (l, t!(&key), t_lines!(&format!("{key}.facts")))
    });
    dropdown(ui, "length", length, options);
}

/// START LINED UP: the aircraft starts on the runway (on), else on the apron to taxi out to it
/// (`Settings::apron_start`).
pub(crate) fn lined_up_switch(ui: &mut egui::Ui, apron: &mut bool) -> egui::Response {
    let mut lined_up = !*apron;
    let r = crate::campaign::shell::switch(ui, &mut lined_up, &t!("menu-lined-up"));
    *apron = !lined_up;
    facts(r, t_lines!("menu-lined-up.facts"))
}

/// COLD START: an aircraft on the apron starts with its engine and everything else off
/// (`Settings::cold_start`, `viper`).
pub(crate) fn cold_start_switch(ui: &mut egui::Ui, cold: &mut bool) -> egui::Response {
    let r = crate::campaign::shell::switch(ui, cold, &t!("menu-cold-start"));
    facts(r, t_lines!("menu-cold-start.facts"))
}

/// How the mission starts at an airfield: lined up on the runway or on the apron, there with an
/// aircraft that has a start procedure running or cold. In a row that wraps where the window or
/// the language leaves no room (not in the row of FLY, where they pushed its buttons into the
/// others).
fn start_options(ui: &mut egui::Ui, m: &Mission, settings: &mut SettingsMut) {
    if !crate::mission::has_apron(m, m.takeoff.object_index.max(0) as usize) {
        return;
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        lined_up_switch(ui, &mut settings.apron_start);
        if settings.apron_start && settings.aircraft.cold_startable() {
            cold_start_switch(ui, &mut settings.cold_start);
        }
    });
}

/// The most AI wingmen a player takes along (a four-ship).
pub(crate) fn max_wingmen() -> u8 {
    stealth_sim::wingman::MAX_WINGMEN
}

/// A single mission's friendly support: AI wingmen (the player's setting, also in the
/// loadout: how many under the choice), a SEAD package ahead of him, both or none.
fn support_options(ui: &mut egui::Ui, sead: &mut bool, settings: &mut SettingsMut) {
    section(ui, t!("section-support"));
    let ids = ["support-none", "support-wingman", "support-sead", "support-both"];
    let options = (0..4u8).map(|k| {
        let id = ids[k as usize];
        (k, t!(id), t_lines!(&format!("{id}.facts")))
    });
    let was = (settings.wingmen > 0) as u8 | (*sead as u8) << 1;
    let mut choice = was;
    dropdown(ui, "support", &mut choice, options);
    if choice != was {
        *sead = choice & 2 != 0;
        settings.wingmen = if choice & 1 != 0 { settings.wingmen.max(1) } else { 0 };
    }
    if settings.wingmen > 0 {
        ui.add_space(4.0);
        let mut n = settings.wingmen;
        let r = crate::campaign::shell::count_picker(
            ui,
            &mut n,
            1,
            max_wingmen(),
            &t!("loadout-wingmen"),
        );
        facts(r, t_lines!("loadout-wingmen.facts"));
        if n != settings.wingmen {
            settings.wingmen = n;
        }
    }
}

/// The moon's phase (with the time of day switch on).
pub(crate) fn moon_options(ui: &mut egui::Ui, moon: &mut Option<u8>) {
    section(ui, t!("section-moon"));
    let options =
        std::iter::once((None, t!("moon-date"), t_lines!("moon-date.facts")))
            .chain((0..8u8).map(|m| {
                (Some(m), t!(&format!("moon-{m}")), t_lines!(&format!("moon-{m}.facts")))
            }));
    dropdown(ui, "moon", moon, options);
}

fn start_time_options(ui: &mut egui::Ui, state: &mut MenuState) {
    section(ui, t!("section-start-time"));
    let mut random = state.start_hour.is_none();
    let r = facts(
        ui.checkbox(&mut random, t!("menu-start-random")),
        t_lines!("menu-start-random.facts"),
    );
    if r.changed() {
        state.start_hour = if random { None } else { Some(8) };
    }
    if let Some(h) = state.start_hour.as_mut() {
        let slider = egui::Slider::new(h, 0..=23).custom_formatter(|v, _| format!("{v:02.0}:00"));
        facts(ui.add(slider), t_lines!("menu-start-slider.facts"));
    }
}

/// The aircraft, as radio buttons (in a box that scrolls where the window is not high enough for
/// all), or a dropdown where it is too small for a few (`list`, from `Split::list`).
pub(crate) fn vehicle_options(
    ui: &mut egui::Ui,
    settings: &mut SettingsMut,
    era: stealth_mission::Era,
    any: bool,
    list: ListFit,
) {
    let s = settings.bypass_change_detection();
    let mut picked = false;
    // Only the era's aircraft (unless the players fly any).
    let flown = move || AIRCRAFT.into_iter().filter(move |&k| crate::era::flies(era, any, k));
    if !crate::era::flies(era, any, s.aircraft)
        && let Some(k) = flown().next()
    {
        s.aircraft = k;
        picked = true;
    }
    if list.is_dropdown() {
        let was = s.aircraft;
        let options = flown().map(|k| (k, k.name(), crate::i18n::aircraft_facts(k)));
        dropdown(ui, "aircraft", &mut s.aircraft, options);
        picked |= s.aircraft != was;
    } else {
        list.rows(ui, |ui, first| {
            for kind in flown() {
                let row = facts(
                    ui.radio_value(&mut s.aircraft, kind, kind.name()),
                    crate::i18n::aircraft_facts(kind),
                );
                picked |= row.changed();
                if first && s.aircraft == kind {
                    row.scroll_to_me(Some(egui::Align::Center));
                }
            }
        });
    }
    if picked {
        settings.set_changed();
    }
}

/// The realism switches with crash protection and what `extra` adds: the settings each game is
/// set up with (the player's own settings are in OPTIONS, `options.rs`).
pub(crate) fn simulation_options(
    ui: &mut egui::Ui,
    settings: &mut SettingsMut,
    note: Option<&str>,
    extra: impl FnOnce(&mut egui::Ui),
) {
    group(ui, t!("group-simulation"), |ui| {
        realism_options(ui, settings);
        crash_option(ui, settings);
        extra(ui);
        if let Some(note) = note {
            ui.label(egui::RichText::new(note).small().color(DIM));
        }
    });
}

fn crash_option(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    let s = settings.bypass_change_detection();
    if facts(
        ui.checkbox(&mut s.no_crashes, t!("menu-crash-protection")),
        t_lines!("menu-crash-protection.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
}

/// The recordings of the flights and Tacview's real-time telemetry.
pub(crate) fn recording_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    // The browser build writes no files and cannot listen for Tacview.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    section(ui, t!("rec-title"));
    let s = settings.bypass_change_detection();
    if facts(
        ui.checkbox(&mut s.auto_record, t!("menu-auto-record")),
        t_lines!("menu-auto-record.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
    section(ui, t!("section-tacview"));
    let s = settings.bypass_change_detection();
    if facts(
        ui.checkbox(&mut s.tacview_real_time, t!("menu-tacview-real-time")),
        t_lines!("menu-tacview-real-time.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
}

pub(crate) fn realism_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    section(ui, t!("section-realism"));
    let s = settings.bypass_change_detection();
    if facts(
        two_way_switch(
            ui,
            t!("menu-damage"),
            &mut s.realistic_damage,
            (t!("switch-game"), t!("switch-real")),
        ),
        t_lines!("menu-damage.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
    let s = settings.bypass_change_detection();
    if facts(
        two_way_switch(
            ui,
            t!("menu-guidance"),
            &mut s.realistic_guidance,
            (t!("classic"), t!("switch-real")),
        ),
        t_lines!("menu-guidance.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
    let s = settings.bypass_change_detection();
    if facts(
        two_way_switch(
            ui,
            t!("menu-ai-flight"),
            &mut s.realistic_ai_flight,
            (t!("classic"), t!("switch-real")),
        ),
        t_lines!("menu-ai-flight.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
    let s = settings.bypass_change_detection();
    if facts(
        two_way_switch(
            ui,
            t!("menu-terrain"),
            &mut s.realistic_terrain,
            (t!("classic"), t!("switch-real")),
        ),
        t_lines!("menu-terrain.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
    let s = settings.bypass_change_detection();
    if facts(
        two_way_switch(
            ui,
            t!("menu-air-defence"),
            &mut s.air_defence,
            (t!("classic"), t!("switch-real")),
        ),
        t_lines!("menu-air-defence.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
}

pub(crate) fn weather_options(
    ui: &mut egui::Ui,
    weather: &mut Option<Sky>,
    cloud_cover: &mut Option<u8>,
    wind: &mut Option<stealth_mission::WindLevel>,
) {
    section(ui, t!("section-weather"));
    let options = std::iter::once((None, t!("sky-random"), t_lines!("sky-random.facts"))).chain(
        Sky::ALL
            .into_iter()
            .map(|sky| (Some(sky), crate::i18n::sky_name(sky), crate::i18n::sky_facts(sky))),
    );
    dropdown(ui, "weather", weather, options);
    // Coverage of the main layer (cumulus, or stratus for overcast and storms).
    let mut auto = cloud_cover.is_none();
    let r =
        facts(ui.checkbox(&mut auto, t!("menu-random-cover")), t_lines!("menu-random-cover.facts"));
    if r.changed() {
        *cloud_cover = if auto { None } else { Some(50) };
    }
    if let Some(c) = cloud_cover.as_mut() {
        facts(
            ui.add(egui::Slider::new(c, 0..=100).suffix("%")),
            t_lines!("menu-cover-slider.facts"),
        );
    }
    // The wind: random fits the sky (storms blow hardest).
    use stealth_mission::WindLevel;
    ui.label(t!("menu-wind"));
    let options = std::iter::once((None, t!("wind-random"), t_lines!("wind-random.facts"))).chain(
        WindLevel::ALL.into_iter().map(|w| {
            let id = format!("wind-{}", w.name().to_lowercase());
            (Some(w), stealth_i18n::tr(&id), stealth_i18n::tr_lines(&format!("{id}.facts")))
        }),
    );
    dropdown(ui, "wind", wind, options);
}

/// The download page beside the game's page, as an absolute address (egui opens no relative one).
#[cfg(target_arch = "wasm32")]
fn download_url() -> String {
    let location = web_sys::window().map(|w| w.location());
    let origin = location.as_ref().and_then(|l| l.origin().ok()).unwrap_or_default();
    let path = location.as_ref().and_then(|l| l.pathname().ok()).unwrap_or_default();
    format!("{origin}{}download.html", &path[..path.rfind('/').map_or(0, |i| i + 1)])
}

/// The game's Discord server (also on the browser build's first screen, web/index.html).
#[cfg(target_arch = "wasm32")]
const DISCORD_URL: &str = "https://discord.gg/pzhVUNaxh4";

/// A full-screen-width menu window in the terminal style.
pub(crate) fn menu_window(ctx: &egui::Context, id: &str, width: f32) -> egui::Window<'static> {
    egui::Window::new(id.to_string())
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .min_width(width)
        .max_width(width)
        .frame(egui::Frame::window(&ctx.global_style()).inner_margin(16.0))
}

/// The single mission screen's size, frame included: wide and high enough for its three columns
/// of options beside the summary (the conditions with the cloud cover's slider above the
/// simulation's switches are the highest), smaller where the screen is.
const MISSION_SIZE: egui::Vec2 = egui::vec2(1432.0, 900.0);
/// The least width of the summary (it fills the row beside the columns, or has one of its own).
const SUMMARY_LEAST: f32 = 300.0;
/// The width of the single mission screen's buttons on the left (BACK to OPTIONS), and the least
/// for those on the right (FLY IN VR, FLY).
const MISSION_BUTTONS: f32 = 560.0;
const FLY_BUTTONS: f32 = 430.0;

/// The main menu's distance from the screen's left edge.
const MAIN_MARGIN: f32 = 40.0;

/// What the main menu has beside its scrolling buttons: the header, QUIT and the version.
const MAIN_RESERVED: f32 = 150.0;

/// Width of the menu's wide windows.
pub(crate) fn wide_width(ctx: &egui::Context) -> f32 {
    (ctx.content_rect().width() - 32.0).clamp(600.0, 1400.0)
}

/// TOOLS: what is not a game to play. (The editor and the windows opened from it come back to
/// it.)
fn tools_screen(
    ctx: &egui::Context,
    state: &mut MenuState,
    reference: &mut crate::reference::ReferenceWindow,
    recordings: &mut crate::recordings::RecordingsWindow,
    (liveries, livery_editor): (
        &mut ResMut<crate::livery::Liveries>,
        &mut crate::livery::LiveryEditor,
    ),
    settings: &crate::settings::Settings,
) {
    // The browser build keeps no files.
    let files = !cfg!(target_arch = "wasm32");
    let mut labels = vec![
        (t!("livery-title"), icon::LIVERIES),
        (t!("menu-reference"), icon::REFERENCE),
        (t!("back"), icon::BACK),
    ];
    if files {
        labels.push((t!("rec-title"), icon::RECORDINGS));
    }
    let width = labels
        .iter()
        .map(|&(text, i)| big_button(text).icon(i).left().width(ctx))
        .fold(0.0, f32::max);
    let wide = |text: &str| big_button(text).left().min_size(egui::vec2(width, 50.0));
    let panel = Panel::new(t!("menu-tools"));
    let mut window = menu_window(ctx, "Tools", (width + 60.0).max(panel.min_width(ctx)));
    // Where the main menu was.
    if !settings.vr {
        window = window.anchor(egui::Align2::LEFT_CENTER, egui::vec2(MAIN_MARGIN, 0.0));
    }
    let mut back = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    panel.window(window, ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if facts(
                ui.add(wide(t!("livery-title")).icon(icon::LIVERIES)),
                t_lines!("livery-edit-note"),
            )
            .clicked()
            {
                // (Automatic: as in the theater chosen last.)
                crate::livery::choose_place(liveries, THEATERS[state.theater].0, state.era);
                livery_editor.show(liveries, settings.aircraft);
            }
            if facts(
                ui.add(wide(t!("menu-reference")).icon(icon::REFERENCE)),
                t_lines!("menu-reference.facts"),
            )
            .clicked()
            {
                reference.open = true;
            }
            if files
                && facts(
                    ui.add(wide(t!("rec-title")).icon(icon::RECORDINGS)),
                    t_lines!("rec-title.facts"),
                )
                .clicked()
            {
                recordings.show();
            }
            ui.add_space(10.0);
            if facts(ui.add(wide(t!("back")).icon(icon::BACK)), t_lines!("back.facts")).clicked() {
                back = true;
            }
        });
    });
    if back {
        state.tools = false;
    }
}

/// The top level: what to play.
#[allow(clippy::too_many_arguments)]
fn main_screen(
    ctx: &egui::Context,
    state: &mut MenuState,
    options: &mut crate::options::OptionsWindow,
    career: &mut crate::career::CareerWindow,
    campaign: &mut crate::campaign::CampaignWindow,
    multiplayer: &mut crate::multiplayer_menu::MultiplayerWindow,
    custom: &mut crate::custom_mission::CustomMissionWindow,
    settings: &crate::settings::Settings,
) {
    let vr = settings.vr;
    // Every button as wide as the longest label needs, its icon and label at the left.
    let mut labels = vec![
        (t!("menu-single-mission"), icon::SINGLE_MISSION),
        (t!("menu-custom-mission"), icon::CUSTOM_MISSION),
        (t!("menu-career"), icon::CAREER),
        (t!("menu-campaign"), icon::CAMPAIGN),
        (t!("menu-multiplayer"), icon::MULTIPLAYER),
        (t!("menu-tools"), icon::TOOLS),
        (t!("menu-options"), icon::OPTIONS),
    ];
    #[cfg(target_arch = "wasm32")]
    labels.extend([(t!("menu-download"), icon::DOWNLOAD), (t!("menu-discord"), icon::DISCORD)]);
    #[cfg(not(target_arch = "wasm32"))]
    labels.push((t!("menu-quit"), icon::QUIT));
    let width = labels
        .iter()
        .map(|&(text, i)| big_button(text).icon(i).left().width(ctx))
        .fold(0.0, f32::max);
    let wide = |text: &str| big_button(text).left().min_size(egui::vec2(width, 50.0));
    let panel = Panel::new(t!("menu-title"));
    let window_width = (width + 60.0).max(panel.min_width(ctx));
    // At the left, leaving the scene behind it (menu_scene.rs) in view; centred on the
    // headset's panel.
    let mut window = menu_window(ctx, "Stealth Mission 89", window_width);
    if !vr {
        window = window.anchor(egui::Align2::LEFT_CENTER, egui::vec2(MAIN_MARGIN, 0.0));
    }
    panel.window(window, ctx, |ui| {
        // The buttons scroll where the screen is lower than they are; QUIT and the version stay.
        crate::layout::fit_scroll(ui, "main menu", MAIN_RESERVED, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(t!("menu-subtitle")).color(DIM));
                ui.add_space(10.0);
                if facts(
                    ui.add(wide(t!("menu-single-mission")).icon(icon::SINGLE_MISSION)),
                    t_lines!("menu-single-mission.facts"),
                )
                .clicked()
                {
                    // Leaves career mode; the same mission again if the options are the same.
                    state.career = None;
                    state.dirty = true;
                    state.mission_screen = true;
                }
                if facts(
                    ui.add(wide(t!("menu-custom-mission")).icon(icon::CUSTOM_MISSION)),
                    t_lines!("menu-custom-mission.facts"),
                )
                .clicked()
                {
                    custom.show();
                }
                if facts(
                    ui.add(wide(t!("menu-career")).icon(icon::CAREER)),
                    t_lines!("menu-career.facts"),
                )
                .clicked()
                {
                    career.show();
                }
                if facts(
                    ui.add(wide(t!("menu-campaign")).icon(icon::CAMPAIGN)),
                    t_lines!("menu-campaign.facts"),
                )
                .clicked()
                {
                    campaign.show();
                }
                // Browsers only join, through the master server's relay (docs/web.md).
                let how = if cfg!(target_arch = "wasm32") {
                    t!("menu-multiplayer.join")
                } else {
                    t!("menu-multiplayer.host")
                };
                if facts(
                    ui.add(wide(t!("menu-multiplayer")).icon(icon::MULTIPLAYER)),
                    &[t!("menu-multiplayer.facts"), how],
                )
                .clicked()
                {
                    multiplayer.show();
                }
                if facts(
                    ui.add(wide(t!("menu-tools")).icon(icon::TOOLS)),
                    t_lines!("menu-tools.facts"),
                )
                .clicked()
                {
                    state.tools = true;
                }
                if facts(
                    ui.add(wide(t!("menu-options")).icon(icon::OPTIONS)),
                    t_lines!("menu-options.facts"),
                )
                .clicked()
                {
                    options.open = true;
                }
                // The browser build: the desktop game is a download (web/download.html).
                #[cfg(target_arch = "wasm32")]
                if facts(
                    ui.add(wide(t!("menu-download")).icon(icon::DOWNLOAD)),
                    t_lines!("menu-download.facts"),
                )
                .clicked()
                {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(download_url()));
                }
                #[cfg(target_arch = "wasm32")]
                if facts(
                    ui.add(wide(t!("menu-discord")).icon(icon::DISCORD)),
                    t_lines!("menu-discord.facts"),
                )
                .clicked()
                {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(DISCORD_URL));
                }
            });
        });
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            // In the browser the tab is closed instead.
            if !cfg!(target_arch = "wasm32")
                && facts(
                    ui.add(wide(t!("menu-quit")).icon(icon::QUIT)),
                    t_lines!("menu-quit.facts"),
                )
                .clicked()
            {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(QUIT_ASKED), true));
            }
            ui.add_space(6.0);
            // In the browser: which build runs (docs/web.md).
            let renderer = match (cfg!(target_arch = "wasm32"), crate::WEBGL2) {
                (false, _) => "",
                (true, false) => " · WEBGPU",
                (true, true) => " · WEBGL2",
            };
            ui.label(
                egui::RichText::new(format!(
                    "{}{renderer}",
                    t!("menu-version", version = env!("CARGO_PKG_VERSION"))
                ))
                .size(11.0)
                .color(DIM),
            );
            // A newer version on the game's site (`update_check`): a click opens its downloads.
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(version) =
                crate::update_check::newer().filter(|_| settings.update_check)
            {
                let text = egui::RichText::new(t!("menu-new-version", version = version))
                    .size(13.0)
                    .color(AMBER);
                let notice = ui.add(egui::Label::new(text).sense(egui::Sense::click()));
                if facts(notice, t_lines!("menu-new-version.facts"))
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(crate::update_check::DOWNLOAD_URL));
                }
            }
        });
    });
}

/// QUIT was clicked: the game asks first (egui's memory).
const QUIT_ASKED: &str = "quit asked";

/// QUIT THE GAME? over the main menu, once QUIT was clicked.
fn confirm_quit(ctx: &egui::Context, exit: &mut MessageWriter<AppExit>) {
    let id = egui::Id::new(QUIT_ASKED);
    if !ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let answer = confirm_popup(
        ctx,
        "Quit the game",
        t!("menu-quit-confirm"),
        t!("menu-quit-confirm.text"),
        (t!("menu-quit"), icon::QUIT),
    );
    match answer {
        Some(true) => {
            exit.write(AppExit::Success);
        }
        Some(false) => ctx.data_mut(|d| d.remove::<bool>(id)),
        None => {}
    }
}

/// A question over the menu, answered with `yes` (its label and icon; Enter too) or CANCEL
/// (Esc too): Some(true), Some(false), None while it waits.
pub(crate) fn confirm_popup(
    ctx: &egui::Context,
    name: &str,
    title: &str,
    text: &str,
    (yes, yes_icon): (&str, char),
) -> Option<bool> {
    let (enter, escape) =
        ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
    let mut answer = if escape {
        Some(false)
    } else if enter {
        Some(true)
    } else {
        None
    };
    let window = egui::Window::new(name)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .order(egui::Order::Foreground);
    Panel::new(title).window(window, ctx, |ui| {
        ui.label(egui::RichText::new(text).color(BRIGHT));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(big_button(yes).icon(yes_icon).primary()).clicked() {
                answer = Some(true);
            }
            if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
                answer = Some(false);
            }
        });
    });
    answer
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn menu_ui(
    mut commands: Commands,
    mut contexts: EguiContexts,
    mut state: ResMut<MenuState>,
    data: Option<Res<MissionData>>,
    tables: Res<crate::flight::SimTables>,
    mut setup: ResMut<MissionSetup>,
    mut settings: ResMut<crate::settings::Settings>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    (vr, head, mut panel_screens): (
        Res<VrAvailable>,
        Res<crate::headtrack::HeadTrack>,
        crate::mfd_windows::PanelScreens,
    ),
    mut dialog: ResMut<crate::input_dialog::InputDialog>,
    mut input_config: ResMut<crate::hotas::InputConfig>,
    hotas: Res<crate::hotas::Hotas>,
    keys: Res<ButtonInput<KeyCode>>,
    (mut saved, mut worded_in): (
        Local<Option<crate::prefs::Prefs>>,
        Local<Option<stealth_i18n::Language>>,
    ),
    windows: (
        ResMut<crate::planner::Planner>,
        ResMut<crate::career::CareerWindow>,
        ResMut<crate::loadout::LoadoutWindow>,
        ResMut<crate::campaign::CampaignWindow>,
        ResMut<crate::multiplayer_menu::MultiplayerWindow>,
        (ResMut<crate::options::OptionsWindow>, ResMut<crate::fullscreen::WindowSize>),
        ResMut<crate::savegame::SavesWindow>,
        ResMut<crate::aircraft_preview::AircraftPreview>,
        (ResMut<crate::reference::ReferenceWindow>, ResMut<crate::recordings::RecordingsWindow>),
        ResMut<crate::custom_mission::CustomMissionWindow>,
        ResMut<crate::livery::Liveries>,
        ResMut<crate::livery::LiveryEditor>,
    ),
) -> Result {
    let (
        mut planner,
        mut career,
        mut loadout,
        mut campaign,
        mut multiplayer,
        (mut options, mut window_size),
        mut saves,
        mut preview,
        (mut reference, mut recordings),
        mut custom,
        mut liveries,
        mut livery_editor,
    ) = windows;
    // The livery editor is in place of the screen it was opened from.
    if livery_editor.open() {
        return Ok(());
    }
    // Generator data is loaded on first use.
    let Some(data) = data else {
        match MissionData::load() {
            Ok(d) => commands.insert_resource(d),
            Err(e) => state.mission = Some(Err(e.to_string())),
        }
        return Ok(());
    };
    // The briefing is worded when the mission is generated: again (the same mission) in
    // another language.
    if worded_in.replace(settings.language).is_some_and(|l| l != settings.language) {
        state.dirty = true;
    }
    if state.dirty {
        state.dirty = false;
        // The mission's options before: other options (its era, length, defences) give the
        // same seed other targets and stores.
        let before =
            state.mission.as_ref().and_then(|m| m.as_ref().ok()).map(|m| m.settings.clone());
        let pilot = state.career.as_deref().and_then(crate::career::Pilot::load);
        if let Some(p) = pilot {
            // Career: the tour's next sortie, on targets that still stand.
            match crate::career::next_sortie(&data, &p, &state, settings.aircraft) {
                Some((seed, m)) => {
                    state.seed = seed;
                    state.kind = m.settings.kind;
                    state.mission = Some(Ok(m));
                }
                None => state.mission = Some(Err(t!("menu-no-targets").into())),
            }
        } else {
            state.career = None;
            let mut mission_settings = crate::mission::settings(
                state.theater,
                state.roe,
                state.kind,
                state.opponents,
                settings.aircraft.lockheed(),
                state.weather,
                state.cloud_cover,
            );
            mission_settings.start_hour = state.start_hour;
            mission_settings.moon = state.moon;
            mission_settings.era = state.era;
            mission_settings.any_aircraft = state.any_aircraft;
            mission_settings.wind = state.wind;
            mission_settings.length = state.length;
            if state.free_flight {
                mission_settings.free_flight = true;
                mission_settings.opponents = 0;
            } else {
                mission_settings.air_defences = state.air_defences;
                mission_settings.enemy_aircraft = state.enemy_aircraft;
                mission_settings.sead = state.sead;
            }
            crate::mission::settings_for(&mut mission_settings, settings.aircraft);
            let aircraft = settings.aircraft;
            state.mission = Some(
                crate::mission::generate(&data, &mission_settings, state.seed)
                    .map(|mut m| {
                        crate::mission::for_aircraft(&mut m, &data.0, aircraft);
                        m
                    })
                    .map_err(|e| format!("{e:#}")),
            );
        }
        state.route = state
            .mission
            .as_ref()
            .and_then(|m| m.as_ref().ok())
            .map(crate::mission::PlannedRoute::of);
        // The stores planned for the mission before fit this one only if it is the same
        // mission: a photograph needs the camera, another era its own weapons.
        let after = state.mission.as_ref().and_then(|m| m.as_ref().ok()).map(|m| &m.settings);
        if before.as_ref() != after {
            state.loadout = None;
        }
    }
    // The briefed stores, on the aircraft flown.
    if let Some(Ok(m)) = &state.mission
        && !state.loadout.as_ref().is_some_and(|l| l.fits(m, settings.aircraft))
    {
        state.loadout = Some(crate::loadout::PlannedLoadout::remembered(m, settings.aircraft));
    }

    // The aircraft preview's picture, once there is one.
    preview.texture =
        preview.image().map(|image| contexts.add_image(EguiTextureHandle::Strong(image)));
    reference.texture =
        reference.image().map(|image| contexts.add_image(EguiTextureHandle::Strong(image)));
    let ctx = contexts.ctx_mut()?;
    apply_reflow_zoom(ctx);
    add_icon_font(ctx);
    // Both themes, so the system light/dark preference does not matter.
    if ctx.global_style().visuals.window_fill != BG {
        ctx.all_styles_mut(apply_terminal_style);
    }
    let before = (
        (state.theater, state.era),
        state.roe,
        state.kind,
        state.opponents,
        state.free_flight,
        state.weather,
        state.cloud_cover,
        state.wind,
        state.start_hour,
        state.moon,
        (state.air_defences, state.enemy_aircraft, state.sead, state.length),
    );
    let realistic_before = settings.aircraft.lockheed();
    // One window at a time: the open dialog replaces the screen it was opened from.
    let dialogs = dialog.open
        || options.open
        || career.open
        || campaign.open
        || multiplayer.open
        || reference.open
        || recordings.open
        || custom.open;
    if !state.mission_screen && !dialogs && state.tools {
        tools_screen(
            ctx,
            &mut state,
            &mut reference,
            &mut recordings,
            (&mut liveries, &mut livery_editor),
            &settings,
        );
    } else if !state.mission_screen && !dialogs {
        main_screen(
            ctx,
            &mut state,
            &mut options,
            &mut career,
            &mut campaign,
            &mut multiplayer,
            &mut custom,
            &settings,
        );
        confirm_quit(ctx, &mut exit);
    }
    if state.mission_screen && !dialogs && !planner.open && !loadout.open && !saves.open {
        // Career sorties take their options from the career window.
        let career_mode = state.career.is_some();
        let mut back = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut panel = Panel::new(if career_mode {
            t!("menu-career-sortie")
        } else {
            t!("menu-single-mission")
        })
        .note(t!("menu-msn", seed = format!("{:05}", state.seed)));
        if let Some(p) = state.career.as_deref().and_then(crate::career::Pilot::load)
            && let Some(t) = &p.tour
        {
            let line = t!(
                "menu-tour-sortie",
                pilot = p.title().to_uppercase(),
                sortie = t.sortie + 1,
                length = t.length
            );
            panel = panel.after(egui::RichText::new(format!("  {line}")).color(AMBER));
        }
        panel.window(screen_window(ctx, "Single mission", MISSION_SIZE), ctx, |ui| {
            let split = Split::new(ui, "single mission");
            // A career has no options here, so no lists to measure.
            let lists =
                (!career_mode).then(|| (split.list(ui, "theaters"), split.list(ui, "aircraft")));
            split.body(ui, |ui| {
                let mut flow = Flow::new(ui);
                if let Some((theaters, aircraft_list)) = lists {
                    // Options: three narrow columns, under each other where the window is narrow.
                    let mission = flow.card(ui, Span::Fixed(210.0), |ui| {
                        group(ui, t!("group-mission"), |ui| {
                            let s = &mut *state;
                            crate::era::era_options(ui, &mut s.era, Some(&mut s.any_aircraft));
                            theater_options(ui, &mut s.theater, s.era, theaters);
                            situation_options(ui, &mut state.roe);
                            let state = &mut *state;
                            // A free flight has no enemy to choose.
                            ui.add_enabled_ui(!state.free_flight, |ui| {
                                opponent_options(ui, &mut state.opponents);
                            });
                            mission_options(ui, state);
                            ui.add_enabled_ui(state.station.is_none(), |ui| {
                                length_options(ui, &mut state.length);
                            });
                            // (A quick air defence mission has none of these.)
                            let flight = state.station.is_none();
                            ui.add_enabled_ui(!state.free_flight && flight, |ui| {
                                amount_options(ui, &mut state.air_defences, "air-defences");
                                amount_options(ui, &mut state.enemy_aircraft, "enemy-aircraft");
                            });
                            ui.add_enabled_ui(flight, |ui| {
                                support_options(ui, &mut state.sead, &mut settings);
                            });
                        });
                    });
                    split.lists(ui, theaters, mission);
                    flow.card(ui, Span::Fixed(220.0), |ui| {
                        group(ui, t!("group-conditions"), |ui| {
                            let state = &mut *state;
                            // A quick air defence mission's war has its own weather.
                            let flight = state.station.is_none();
                            ui.add_enabled_ui(flight, |ui| {
                                weather_options(
                                    ui,
                                    &mut state.weather,
                                    &mut state.cloud_cover,
                                    &mut state.wind,
                                );
                            });
                            start_time_options(ui, state);
                            ui.add_enabled_ui(flight, |ui| moon_options(ui, &mut state.moon));
                        });
                        simulation_options(ui, &mut settings, None, |_| {});
                    });
                    let vehicle = flow.card(ui, VEHICLE_SPAN, |ui| {
                        group(ui, t!("group-vehicle"), |ui| {
                            crate::aircraft_preview::show(ui, &mut preview);
                            let was = settings.aircraft;
                            vehicle_options(
                                ui,
                                &mut settings,
                                state.era,
                                state.any_aircraft,
                                aircraft_list,
                            );
                            crate::livery::livery_row(
                                ui,
                                &mut liveries,
                                &mut livery_editor,
                                settings.aircraft,
                                Some((THEATERS[state.theater].0, state.era)),
                            );
                            // A troop helicopter flies the same seed's targets as insertions,
                            // the cargo jet as an airdrop and a delivery; helicopters fly
                            // short missions.
                            let lift = settings.aircraft.airlifter() != was.airlifter();
                            let (now, was) = (settings.aircraft.spec(), was.spec());
                            if now.transport() != was.transport()
                                || now.helicopter != was.helicopter
                                || lift
                            {
                                state.regenerate();
                            }
                        });
                    });
                    split.lists(ui, aircraft_list, vehicle);
                }
                flow.card(ui, Span::Fill(SUMMARY_LEAST), |ui| {
                    // Mission summary in big type, the full briefing below in small type.
                    // What is left beside the option columns, less the frame margins and border.
                    let summary_width = (ui.available_width() - 22.0).max(300.0);
                    egui::Frame::new().stroke(egui::Stroke::new(1.0, DIM)).inner_margin(10.0).show(
                        ui,
                        |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(summary_width);
                                match &state.mission {
                                    _ if let Some(q) = state.station => station_summary(ui, q),
                                    Some(Ok(m)) => {
                                        mission_summary(ui, &state, m);
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            let plan = ui.button(icon_text(
                                                ui,
                                                icon::PLAN_ROUTE,
                                                egui::RichText::new(t!("menu-plan-route"))
                                                    .size(16.0),
                                            ));
                                            if facts(plan, t_lines!("menu-plan-route.facts"))
                                                .clicked()
                                            {
                                                planner.open = true;
                                            }
                                            let arm = ui.button(icon_text(
                                                ui,
                                                icon::LOADOUT,
                                                egui::RichText::new(t!("menu-loadout")).size(16.0),
                                            ));
                                            if facts(arm, t_lines!("menu-loadout.facts")).clicked()
                                            {
                                                loadout.open = true;
                                            }
                                        });
                                        start_options(ui, m, &mut settings);
                                    }
                                    Some(Err(e)) => {
                                        ui.colored_label(AMBER, e);
                                    }
                                    None => {
                                        ui.label(t!("menu-generating"));
                                    }
                                }
                            });
                        },
                    );
                });
                flow.finish(ui);
            });
            split.footer(ui, |ui| {
                ui.add_space(6.0);
                footer_rule(ui);
                ui.add_space(8.0);
                let mut flow = Flow::new(ui);
                flow.card(ui, Span::Fixed(MISSION_BUTTONS), |ui| {
                    ui.horizontal(|ui| {
                        let to = if career_mode {
                            t!("menu-back-records")
                        } else {
                            t!("menu-back-main")
                        };
                        if facts(ui.add(big_button(t!("back")).icon(icon::BACK)), &[to]).clicked() {
                            back = true;
                        }
                        let new = if career_mode {
                            t!("menu-new-sortie")
                        } else {
                            t!("menu-new-mission")
                        };
                        if facts(
                            ui.add(big_button(new).icon(icon::NEW_MISSION)),
                            t_lines!("menu-new-mission.facts"),
                        )
                        .clicked()
                        {
                            state.seed = rand::random();
                            state.dirty = true;
                        }
                        if !career_mode
                            && facts(
                                ui.add(big_button(t!("menu-load")).icon(icon::LOAD)),
                                t_lines!("menu-load.facts"),
                            )
                            .clicked()
                        {
                            saves.show();
                        }
                        if facts(
                            ui.add(big_button(t!("menu-options")).icon(icon::OPTIONS)),
                            &[t!("menu-options.short")],
                        )
                        .clicked()
                        {
                            options.open = true;
                        }
                    });
                });
                flow.card(ui, Span::Fill(FLY_BUTTONS), |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let station = state.station.filter(|_| !career_mode);
                            let can_fly = matches!(state.mission, Some(Ok(_))) || station.is_some();
                            let (label, about) = match station {
                                Some(q) => (t!("cm-start"), t_lines!(&format!("{}.facts", q.id()))),
                                None => (t!("menu-fly"), t_lines!("menu-fly.facts")),
                            };
                            let fly = ui
                                .add_enabled(can_fly, big_button(label).icon(icon::FLY).primary());
                            let fly = facts(fly, about).clicked();
                            // A quick air defence mission: a campaign of its own at the console.
                            if fly && let Some(q) = station {
                                let code = THEATERS[state.theater].0;
                                let c = crate::campaign::quick::campaign(
                                    q,
                                    code,
                                    state.roe,
                                    state.opponents,
                                    state.start_hour,
                                    &settings,
                                    &data,
                                );
                                match c {
                                    Ok(c) => {
                                        crate::campaign::start(
                                            &mut commands,
                                            c,
                                            &mut setup,
                                            &tables.start_dir,
                                        );
                                        next.set(AppState::Flight);
                                    }
                                    Err(e) => state.mission = Some(Err(format!("{e:#}"))),
                                }
                            } else if fly && let Some(Ok(m)) = &state.mission {
                                *setup = crate::mission::setup_from_mission(m, &tables.start_dir);
                                commands.insert_resource(ActiveMission(m.clone()));
                                commands.insert_resource(
                                    state
                                        .route
                                        .clone()
                                        .unwrap_or_else(|| crate::mission::PlannedRoute::of(m)),
                                );
                                let loadout = state.loadout.clone().unwrap_or_else(|| {
                                    crate::loadout::PlannedLoadout::remembered(m, settings.aircraft)
                                });
                                // The next missions of this kind on this aircraft start with
                                // these stores.
                                loadout.remember(m);
                                commands.insert_resource(loadout);
                                match &state.career {
                                    Some(key) => commands
                                        .insert_resource(crate::career::CareerFlight(key.clone())),
                                    None => {
                                        commands.remove_resource::<crate::career::CareerFlight>()
                                    }
                                }
                                next.set(AppState::Flight);
                            }
                            // Already in VR: "Fly" flies in the headset. No VR in the browser
                            // or on Android.
                            if !settings.vr
                                && !cfg!(any(target_arch = "wasm32", target_os = "android"))
                            {
                                let vr_button = ui
                                    .add_enabled(
                                        can_fly && vr.0,
                                        big_button(t!("menu-fly-vr")).icon(icon::VR),
                                    )
                                    .on_disabled_hover_text(if vr.0 {
                                        t!("menu-fly-vr.no-mission")
                                    } else {
                                        t!("menu-fly-vr.no-runtime")
                                    });
                                if facts(vr_button, t_lines!("menu-fly-vr.facts")).clicked() {
                                    match relaunch_in_vr(&state, &settings) {
                                        Ok(()) => {
                                            exit.write(AppExit::Success);
                                        }
                                        Err(e) => {
                                            state.mission = Some(Err(t!(
                                                "menu-vr-failed",
                                                error = e.to_string()
                                            )))
                                        }
                                    }
                                }
                            }
                        });
                    });
                });
                flow.finish(ui);
            });
        });
        if back {
            state.mission_screen = false;
            if career_mode {
                career.show();
            }
        }
    }
    crate::input_dialog::show(
        ctx,
        &mut dialog,
        input_config.bypass_change_detection(),
        &hotas,
        &keys,
        settings.vr,
        &mut panel_screens,
    );
    crate::planner::planner_ui(ctx, &mut planner, &mut state, settings.aircraft);
    let aircraft = settings.aircraft;
    crate::loadout::loadout_ui(ctx, &mut loadout, &mut state, aircraft, &mut settings.wingmen);
    let loaded = crate::savegame::saves_ui(ctx, &mut saves, settings.vr);
    if before
        != (
            (state.theater, state.era),
            state.roe,
            state.kind,
            state.opponents,
            state.free_flight,
            state.weather,
            state.cloud_cover,
            state.wind,
            state.start_hour,
            state.moon,
            (state.air_defences, state.enemy_aircraft, state.sead, state.length),
        )
    {
        // Changing the mission's options leaves career mode.
        state.dirty = true;
        state.career = None;
    } else if realistic_before != settings.aircraft.lockheed() {
        // The F-117A and the Retro F-117: the same mission with or without the real one's
        // limits.
        state.dirty = true;
    }
    // A save loaded: its mission and choices, not a new mission from them.
    if let Some(save) = loaded {
        crate::savegame::fly(
            &mut commands,
            save,
            &mut state,
            &mut settings,
            &mut setup,
            &tables.start_dir,
        );
        next.set(AppState::Flight);
    }
    crate::career::career_ui(
        ctx,
        &mut career,
        &mut state,
        &mut settings,
        &mut options,
        &mut preview,
        (&mut liveries, &mut livery_editor),
    );
    crate::options::options_ui(
        ctx,
        &mut options,
        &mut settings,
        &mut window_size,
        head.source,
        &mut dialog,
        &input_config,
    );
    crate::reference::reference_ui(ctx, &mut reference, &liveries);
    if recordings.open {
        state.tools = true;
        if let Some((rec, mission)) =
            crate::recordings::ui(ctx, &mut recordings, &data, settings.vr)
        {
            let start_dir = &tables.start_dir;
            crate::recordings::start(&mut commands, &mut setup, start_dir, &mut next, rec, mission);
        }
    }
    crate::custom_mission::ui(
        ctx,
        &mut custom,
        &data,
        &mut planner,
        &settings,
        (&mut liveries, &mut livery_editor),
    );
    // A custom mission to fly (its stores and start chosen: `preflight`).
    if let Some(p) = custom.fly.take() {
        let dir = &tables.start_dir;
        crate::custom_mission::launch::fly(&mut commands, p, &mut settings, &mut setup, dir);
        next.set(AppState::Flight);
    }
    // (A menu video's ULTRA preset is not the player's.)
    if !crate::menu_video::asked() {
        crate::prefs::Prefs::save_if_changed(&state, &settings, &mut saved);
    }
    Ok(())
}

/// A quick air defence mission's summary: the console and what it is about.
fn station_summary(ui: &mut egui::Ui, q: QuickStation) {
    section(ui, t!("section-mission-summary"));
    ui.label(egui::RichText::new(t!(q.id())).size(20.0).color(BRIGHT));
    ui.add_space(6.0);
    for line in t_lines!(&format!("{}.facts", q.id())) {
        ui.label(egui::RichText::new(*line).color(GREEN));
    }
}

fn mission_summary(ui: &mut egui::Ui, state: &MenuState, m: &Mission) {
    let b = &m.briefing;
    section(ui, t!("section-mission-summary"));
    ui.label(egui::RichText::new(clean_text(&b.title)).size(20.0).color(BRIGHT));
    ui.add_space(4.0);
    let w = &m.weather;
    let rows = [
        (t!("summary-theater"), crate::i18n::theater_name(state.theater).to_string(), GREEN),
        (t!("summary-situation"), crate::i18n::roe_name(state.roe).to_string(), GREEN),
        (
            t!("summary-mission"),
            if m.settings.free_flight {
                t!("opponents-free").to_string()
            } else {
                crate::i18n::kind_name(state.kind).to_string()
            },
            GREEN,
        ),
        (
            t!("summary-opponents"),
            if m.settings.free_flight {
                "\u{2014}".to_string()
            } else {
                crate::i18n::opponents_name(state.opponents).to_string()
            },
            GREEN,
        ),
        (
            t!("summary-time"),
            t!(
                "summary-time-value",
                daytime = crate::i18n::daytime(m.night),
                depart = m.time.depart.to_string()
            ),
            GREEN,
        ),
        (
            t!("summary-weather"),
            t!("summary-weather-value", sky = crate::i18n::sky_name(w.sky), vis = w.vis_km),
            if w.sky == Sky::Storm { AMBER } else { GREEN },
        ),
        (t!("summary-fuel"), t!("summary-fuel-value", fuel = m.fuel_lbs), GREEN),
    ];
    egui::Grid::new("summary").num_columns(2).spacing([18.0, 4.0]).show(ui, |ui| {
        for (key, value, color) in rows {
            ui.label(egui::RichText::new(key).size(14.0).color(DIM));
            ui.label(egui::RichText::new(value.to_uppercase()).size(20.0).color(color));
            ui.end_row();
        }
    });
    section(ui, t!("section-briefing"));
    // As much of it as the window's height leaves under the summary (230 in the least window
    // that shows the columns whole).
    let high = (crate::layout::fitted(ui.ctx(), MISSION_SIZE).y - 530.0).max(230.0);
    egui::ScrollArea::vertical().max_height(high).auto_shrink([false, true]).show(ui, |ui| {
        let small = |ui: &mut egui::Ui, s: &str| {
            if !s.trim().is_empty() {
                ui.label(egui::RichText::new(clean_text(s)).small());
            }
        };
        for l in [
            &b.primary_objective,
            &b.secondary_objective,
            &b.depart_line,
            &b.land_line,
            &b.weather_line,
            &b.wind_line,
        ] {
            small(ui, l);
        }
        match &state.loadout {
            Some(lo) => small(ui, &t!("summary-armament", stores = lo.summary())),
            None => small(
                ui,
                &t!(
                    "summary-armament",
                    stores =
                        b.armament.iter().map(|a| clean_text(a)).collect::<Vec<_>>().join(", ")
                ),
            ),
        }
        ui.add_space(4.0);
        ui.label(egui::RichText::new(t!("summary-intelligence")).small().color(AMBER));
        for l in [&b.primary_summary, &b.secondary_summary, &b.roe_text] {
            small(ui, l);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theater is listed once, Ukraine, the Gulf of Finland and the Suwalki Gap first.
    #[test]
    fn theater_order_lists_each_once() {
        let mut seen = THEATER_ORDER.to_vec();
        seen.sort_unstable();
        assert_eq!(seen, (0..THEATERS.len()).collect::<Vec<_>>());
        let first: Vec<&str> = THEATER_ORDER[..3].iter().map(|&i| THEATERS[i].0).collect();
        assert_eq!(first, ["ukraine", "gulf_of_finland", "suwalki"]);
    }

    /// The desktop window and larger keep the full size; a phone on its side zooms out to fit
    /// its height, never below the floor.
    #[test]
    fn zoom_fits_the_window() {
        assert_eq!(fit_zoom(egui::vec2(1920.0, 1080.0), UI_REFERENCE, 1.0), Some(1.0));
        assert_eq!(fit_zoom(UI_REFERENCE, UI_REFERENCE, 1.0), Some(1.0));
        let phone = fit_zoom(egui::vec2(844.0, 390.0), UI_REFERENCE, 1.0).unwrap();
        assert!((phone - 390.0 / 768.0).abs() < 1e-4);
        assert_eq!(fit_zoom(egui::vec2(300.0, 200.0), UI_REFERENCE, 1.0), Some(UI_ZOOM_MIN));
        assert_eq!(fit_zoom(egui::Vec2::ZERO, UI_REFERENCE, 1.0), None);
        // A larger interface where the window has room for it, never past what fits.
        assert_eq!(fit_zoom(egui::vec2(2560.0, 1536.0), UI_REFERENCE, 1.5), Some(1.5));
        assert_eq!(fit_zoom(egui::vec2(1920.0, 1152.0), UI_REFERENCE, 2.0), Some(1.5));
        assert_eq!(fit_zoom(egui::vec2(1920.0, 1080.0), UI_REFERENCE, 0.75), Some(0.75));
    }

    /// The screens that reflow keep the full scale down to 800 x 600 and zoom out below it.
    #[test]
    fn reflow_zoom_starts_below_the_small_window() {
        assert_eq!(fit_zoom(egui::vec2(1024.0, 600.0), REFLOW_REFERENCE, 1.0), Some(1.0));
        assert_eq!(fit_zoom(REFLOW_REFERENCE, REFLOW_REFERENCE, 1.0), Some(1.0));
        let phone = fit_zoom(egui::vec2(844.0, 390.0), REFLOW_REFERENCE, 1.0).unwrap();
        assert!((phone - 390.0 / 600.0).abs() < 1e-4);
    }
}
