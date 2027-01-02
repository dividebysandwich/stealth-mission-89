/// The browser build on WebGL2 (without the `webgpu` feature, docs/web.md): the shared shader
/// globals in a uniform buffer, MSAA off (the clouds can't read a multisampled depth buffer), one
/// shadow cascade.
pub const WEBGL2: bool = cfg!(all(target_arch = "wasm32", not(feature = "webgpu")));

mod aa_radar;
mod afterburner_flame;
mod aircraft;
mod aircraft_preview;
mod alarm;
mod awg9;
mod f14_scopes;
// Its mapping is tested on every platform; only the Android app reads gamepads with it.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod android_gamepad;
#[cfg(target_os = "android")]
mod android_keyboard;
mod app6;
mod asset_path;
mod asw;
mod atc;
mod autoshot;
mod avionics;
mod awacs;
mod barrage;
mod birds;
mod blast_cloud;
mod blast_deflectors;
mod bomb_run;
mod boss_key;
mod camera;
mod campaign;
mod canvas;
mod career;
mod cargo_page;
mod catapult_crew;
mod chat;
mod cockpit;
mod cockpit3d;
mod cold;
mod combat;
mod control_profiles;
mod controls_indicator;
mod crash_log;
mod crew_chatter;
mod crew_combat;
mod crew_landing;
mod crew_orders;
mod crew_takeoff;
mod crew_wso;
mod kill_calls;
mod kill_feedback;
mod csar_view;
mod custom_mission;
mod debrief;
#[cfg(not(target_arch = "wasm32"))]
mod dedicated;
mod detail_benchmark;
mod dots;
mod effects;
mod emd;
mod eng_page;
mod era;
mod exchange;
mod explosions;
mod f117;
mod f35;
mod ffb;
mod fires;
mod flashes;
mod flight;
mod flight_menu;
mod font;
mod freecam;
mod fullscreen;
mod gif_recorder;
#[cfg(all(feature = "glvr", target_os = "linux"))]
mod glvr;
mod goggles;
mod ground_fire;
mod ground_radar;
mod gunner;
mod headtrack;
mod help;
mod hmd;
mod hmd_cues;
mod hotas;
#[cfg(target_os = "linux")]
mod hotas_evdev;
mod hotas_profiles;
mod hud;
mod iff;
mod i18n;
mod ifei;
mod input;
mod input_dialog;
pub mod ins;
mod intruder;
mod jam_page;
mod jp233;
mod key_guide;
mod keyboard_layout;
mod kneeboard;
mod landing_lights;
mod layout;
mod lighting;
mod livery;
mod lightning;
mod loading;
mod loadout;
#[cfg(not(target_arch = "wasm32"))]
mod log_file;
mod lso;
mod map_draw;
mod mav_page;
mod meatball;
#[cfg(all(feature = "dev", target_os = "linux", target_env = "gnu"))]
mod memory;
mod menu;
mod menu_nav;
mod menu_scene;
mod menu_video;
mod mfd;
mod mfd_windows;
mod mission;
mod model_files;
mod models;
mod mouse_flight;
mod mpd;
mod multiplayer_menu;
mod naval;
mod net;
mod net_interp;
#[cfg(any(target_os = "linux", windows))]
mod no_gpu;
mod nvg_optics;
mod ocean;
mod options;
mod own_crash;
mod palette;
mod palette_material;
mod pallet_chute;
mod panel;
mod phantom;
mod pixelize;
mod planner;
mod player;
mod player_labels;
mod player_notices;
mod power_bus;
mod prefs;
mod profile;
mod radio_menu;
mod radio_panel;
mod radio_text;
mod rafale;
mod recon;
mod recorder;
mod recordings;
mod reference;
mod render_scale;
mod restart;
mod rockets;
mod rotor_blur;
mod rwr;
mod sam_models;
mod sar_scene;
mod savegame;
mod scenery;
mod scorch;
mod script;
mod sea;
mod settings;
mod sfw;
mod shake;
mod ship_models;
mod side_guns;
mod signs;
mod sim_render;
mod sky;
mod slam_page;
mod sling;
mod sound;
mod stage;
mod stars;
mod station;
mod stores;
mod strike_eagle;
mod sunbeams;
mod tacview;
mod tacview_real_time;
mod tacview_terrain;
mod terrain;
mod text_entry;
mod tf_page;
mod tfr;
mod tomcat;
mod tornado;
mod touch;
mod trackcam;
mod trails;
mod tts;
mod typhoon;
mod unit_icons;
#[cfg(not(target_arch = "wasm32"))]
mod update_check;
mod vapour_cone;
mod vga;
mod viewer;
mod viper;
mod voice;
mod voice_command;
#[cfg(not(target_arch = "wasm32"))]
mod voice_dialog;
#[cfg(feature = "xr")]
mod vr_menu;
mod waiting_soldier;
mod warthog;
mod water_ssr;
mod weather;
#[cfg(target_arch = "wasm32")]
mod web_loading;
#[cfg(windows)]
mod win_console;
mod wind;
mod world;
#[cfg(feature = "xr")]
mod xr;
#[cfg(feature = "xr")]
mod xr_mirror;

use bevy::prelude::*;

use settings::{MissionSetup, Settings};

/// `--gl-vr`: Bevy without its renderer and window; glvr draws and paces the frames.
#[cfg(all(feature = "glvr", target_os = "linux"))]
fn add_gl_vr(app: &mut App, plugins: bevy::app::PluginGroupBuilder, fovea: String) {
    app.add_plugins(
        plugins
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::WgpuSettings {
                    backends: None,
                    ..default()
                }
                .into(),
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>(),
    )
    // Despawning an entity synced to the render world (cameras, lights) records it for the
    // render world, which isn't there: without the record keeping that panics. (The records
    // are never taken, about 24 bytes for each entity spawned.)
    .add_plugins(bevy::render::sync_world::SyncWorldPlugin)
    .add_plugins((glvr::GlVrPlugin(fovea), vr_menu::VrMenuPlugin));
}

#[cfg(all(feature = "xr", not(all(feature = "glvr", target_os = "linux"))))]
fn add_gl_vr(app: &mut App, plugins: bevy::app::PluginGroupBuilder, _: String) {
    app.add_plugins(plugins);
}

/// `LogPlugin::custom_layer`: the log file (`log_file`) and, when profiling, the span timer.
fn log_layers(app: &mut App) -> Option<bevy::log::BoxedLayer> {
    #[cfg(not(target_arch = "wasm32"))]
    let file = log_file::layer();
    #[cfg(target_arch = "wasm32")]
    let file = None;
    let layers: Vec<_> = [profile::log_layer(app), file].into_iter().flatten().collect();
    (!layers.is_empty()).then(|| Box::new(layers) as bevy::log::BoxedLayer)
}

pub fn run() {
    // `--gl-vr`: the headset drawn with glvr's OpenGL renderer. Foveation is asked for first,
    // before any thread starts.
    #[cfg(all(feature = "glvr", target_os = "linux"))]
    let gl_vr = std::env::args().any(|a| a == "--gl-vr").then(glvr::before_start);
    #[cfg(not(all(feature = "glvr", target_os = "linux")))]
    let gl_vr: Option<String> = None;
    // `--dedicated`: the coop server, in the console it was started from.
    #[cfg(not(target_arch = "wasm32"))]
    dedicated::run_if_asked();
    // `--help`: the command line options.
    help::run_if_asked();
    // `--export-tacview-terrain`: the theaters' ground for Tacview.
    #[cfg(not(target_arch = "wasm32"))]
    tacview_terrain::export_if_asked();
    // No GPU: a window that says so, not Bevy's panic. glvr draws with OpenGL.
    #[cfg(any(target_os = "linux", windows))]
    if gl_vr.is_none() {
        no_gpu::exit_if_missing();
    }
    // The log file; started from a launcher, the standard output and error go there too.
    #[cfg(windows)]
    let launched = win_console::leave_explorer_console();
    #[cfg(not(any(windows, target_arch = "wasm32")))]
    let launched = log_file::asked_to_redirect();
    #[cfg(not(target_arch = "wasm32"))]
    log_file::start(launched);
    let mut settings = Settings::from_args();
    // The game in VR (its VR tuning, the hands) with glvr's session instead of Bevy's.
    settings.vr |= gl_vr.is_some();
    // Started into the menu (also in VR): the menu choices and switches from the last run.
    let mut menu_state = menu::MenuState::default();
    if settings.initial_state == settings::AppState::Menu {
        prefs::Prefs::load().apply(&mut menu_state, &mut settings);
        if !settings.vr {
            detail_benchmark::first_settings(&mut settings);
        }
        // A menu video at its best (not saved: `menu_video::asked` keeps the prefs as they are).
        if menu_video::asked() {
            detail_benchmark::Preset::Ultra.apply(&mut settings);
        }
    } else if settings::language_arg().is_none()
        && let Some(l) = prefs::Prefs::load().language
    {
        settings.language = l;
    }
    stealth_i18n::set_language(settings.language);
    let mut app = App::new();
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "Stealth Mission 89".into(),
                // Wayland app id / X11 class, matching packaging/linux/stealth-mission-89.desktop.
                name: Some("stealth-mission-89".into()),
                // Fullscreen unless the player chose a window (Alt Enter / F11).
                mode: fullscreen::start_mode(),
                visible: !fullscreen::hidden(),
                // `--window-size WxH` (screenshots; `--menu-video` and `--window-hidden`
                // 1920x1080). Otherwise 1280x768: the single mission screen needs about 760
                // logical pixels (Bevy's 1280x720 cut its bottom). A size chosen in OPTIONS
                // follows once the monitor is known (`fullscreen::WindowSize`).
                resolution: menu_video::window_size().map_or_else(
                    || bevy::window::WindowResolution::new(1280, 768),
                    |(w, h)| bevy::window::WindowResolution::new(w, h),
                ),
                // A menu video's window keeps its size (a tiling window manager floats it).
                resizable: !menu_video::asked(),
                // --novsync: uncapped frame rate (performance measurements).
                present_mode: if std::env::args().any(|a| a == "--novsync") {
                    bevy::window::PresentMode::AutoNoVsync
                } else {
                    bevy::window::PresentMode::AutoVsync
                },
                // The browser build: the page's canvas, filling it; the page passes the keys
                // (F1, Tab...) and right clicks (mouse look) to the game.
                #[cfg(target_arch = "wasm32")]
                canvas: Some("#sm89".into()),
                #[cfg(target_arch = "wasm32")]
                fit_canvas_to_parent: true,
                #[cfg(target_arch = "wasm32")]
                prevent_default_event_handling: true,
                ..default()
            }),
            // Closing the game's window quits it, the MFD panels' windows (`mfd_windows`) or not.
            exit_condition: bevy::window::ExitCondition::OnPrimaryClosed,
            ..default()
        })
        // The browser build fetches the assets from the page's server, which has no `.meta`
        // files (asking for each would log a 404 per asset); the APK has none either.
        .set(AssetPlugin {
            #[cfg(any(target_arch = "wasm32", target_os = "android"))]
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        })
        // A menu video's frames are drawn with every pipeline (nothing missing while its
        // shader compiles).
        .set(bevy::render::RenderPlugin {
            synchronous_pipeline_compilation: menu_video::asked(),
            ..default()
        })
        .set(bevy::log::LogPlugin {
            filter: format!("{}{}", bevy::log::DEFAULT_FILTER, profile::log_filter()),
            custom_layer: log_layers,
            #[cfg(not(target_arch = "wasm32"))]
            fmt_layer: log_file::console_layer,
            ..default()
        });
    // --vr: OpenXR replaces the render plugin (the window stays for the menu / mirror).
    #[cfg(feature = "xr")]
    if let Some(fovea) = gl_vr {
        add_gl_vr(&mut app, plugins, fovea);
    } else if settings.vr {
        app.add_plugins(xr::plugins(plugins)).add_plugins((
            xr::XrPlugin,
            xr_mirror::XrMirrorPlugin,
            vr_menu::VrMenuPlugin,
        ));
    } else {
        app.add_plugins(plugins);
    }
    #[cfg(not(feature = "xr"))]
    {
        if settings.vr {
            warn!("built without the `xr` feature: --vr ignored");
        }
        app.add_plugins(plugins);
    }
    // The MFD panels' own screens: on the desktop, not in VR.
    if fullscreen::DISPLAY_OPTIONS && !settings.vr {
        app.add_plugins(mfd_windows::MfdWindowsPlugin);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = log_file::path() {
        info!("log file: {}", path.display());
    }
    app.add_plugins(crash_log::CrashLogPlugin);
    // The render world's pipeline count, and the desktop's loading screen over a flight's start.
    app.add_plugins(loading::LoadingPlugin);
    // The browser's loading screen until the menu's first scene is up.
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(web_loading::WebLoadingPlugin);
    app.insert_state(settings.initial_state)
        .insert_resource(settings.clone())
        .insert_resource(menu_state)
        .insert_resource(MissionSetup::from_args())
        .insert_resource(flight::SimTables::load())
        .add_plugins(i18n::I18nPlugin)
        .add_plugins(settings::configure)
        .add_plugins((
            palette::PalettePlugin,
            models::ModelsPlugin,
            dots::DotsPlugin,
            canvas::CanvasPlugin,
            boss_key::BossKeyPlugin,
            fullscreen::FullscreenPlugin,
            gif_recorder::GifRecorderPlugin,
            menu_video::MenuVideoPlugin,
        ))
        .add_plugins((
            menu::MenuPlugin,
            menu_scene::MenuScenePlugin,
            aircraft_preview::AircraftPreviewPlugin,
            reference::ReferencePlugin,
            debrief::DebriefPlugin,
            viewer::ViewerPlugin,
        ))
        .add_plugins((
            world::WorldPlugin,
            freecam::FreeCamPlugin,
            headtrack::HeadTrackPlugin,
            input::InputPlugin,
            keyboard_layout::KeyboardLayoutPlugin,
            cockpit::CockpitPlugin,
            flight::FlightPlugin,
            camera::CameraPlugin,
            player::PlayerPlugin,
            script::ScriptPlugin,
            sound::SoundPlugin,
        ))
        .add_plugins(iff::IffPlugin)
        .add_plugins((
            hud::HudPlugin,
            hmd::HmdPlugin,
            mfd::MfdPlugin,
            avionics::AvionicsPlugin,
            ground_radar::GroundRadarPlugin,
            aa_radar::AaRadarPlugin,
            awg9::Awg9Plugin,
            panel::PanelPlugin,
            intruder::IntruderPlugin,
            tomcat::TomcatPlugin,
            phantom::PhantomPlugin,
            (strike_eagle::StrikeEaglePlugin, viper::ViperPlugin),
            (ifei::IfeiPlugin, power_bus::PowerBusPlugin, cold::ColdPlugin),
            f35::F35Plugin,
            tornado::TornadoPlugin,
        ))
        .add_plugins(rafale::RafalePlugin)
        .add_plugins(typhoon::TyphoonPlugin)
        .add_plugins((
            combat::CombatPlugin,
            sim_render::SimRenderPlugin,
            side_guns::SideGunsPlugin,
            stores::StoresPlugin,
            trackcam::TrackCamPlugin,
            trails::TrailsPlugin,
            rotor_blur::RotorBlurPlugin,
            water_ssr::WaterSsrPlugin,
            afterburner_flame::AfterburnerFlamePlugin,
            landing_lights::LandingLightsPlugin,
            explosions::ExplosionsPlugin,
            flight_menu::FlightMenuPlugin,
            kneeboard::KneeboardPlugin,
            recon::ReconPlugin,
            tacview_real_time::TacviewRealTimePlugin,
        ))
        .add_plugins(recordings::RecordingsPlugin)
        .add_plugins(f117::F117Plugin)
        .add_plugins(livery::LiveryPlugin)
        .add_plugins(birds::BirdsPlugin)
        // The atmosphere effects (effects.rs).
        .add_plugins((
            shake::ShakePlugin,
            ffb::FfbPlugin,
            flashes::FlashesPlugin,
            barrage::BarragePlugin,
            goggles::GogglesPlugin,
            nvg_optics::NvgOpticsPlugin,
            sunbeams::SunbeamsPlugin,
            vapour_cone::VapourConePlugin,
            vga::VgaPlugin,
            pixelize::PixelizePlugin,
        ))
        .add_plugins(render_scale::RenderScalePlugin)
        .add_plugins((
            sky::SkyPlugin,
            stars::StarsPlugin,
            lighting::LightingPlugin,
            cockpit3d::Cockpit3dPlugin,
            scenery::SceneryPlugin,
            sling::SlingPlugin,
            weather::WeatherPlugin,
            wind::WindPlugin,
            sea::SeaPlugin,
            catapult_crew::CatapultCrewPlugin,
            ocean::OceanPlugin,
            station::StationPlugin,
            gunner::GunnerPlugin,
            asw::AswPlugin,
            naval::NavalPlugin,
        ))
        .add_plugins((
            radio_menu::RadioMenuPlugin,
            radio_panel::RadioPanelPlugin,
            crew_chatter::CrewChatterPlugin,
            crew_orders::CrewOrdersPlugin,
            crew_wso::CrewWsoPlugin,
            kill_calls::KillCallsPlugin,
            kill_feedback::KillFeedbackPlugin,
            own_crash::OwnCrashPlugin,
            bomb_run::BombRunPlugin,
            crew_landing::CrewLandingPlugin,
            crew_takeoff::CrewTakeoffPlugin,
            crew_combat::CrewCombatPlugin,
            blast_deflectors::BlastDeflectorPlugin,
        ))
        .add_plugins((
            fires::FiresPlugin,
            terrain::TerrainPlugin,
            csar_view::CsarViewPlugin,
            stage::StagePlugin,
            campaign::CampaignPlugin,
            net::NetPlugin,
            (signs::SignsPlugin, player_labels::PlayerLabelsPlugin, unit_icons::UnitIconsPlugin),
            (
                player_notices::PlayerNoticesPlugin,
                controls_indicator::ControlsIndicatorPlugin,
                mouse_flight::MouseFlightPlugin,
            ),
            chat::ChatPlugin,
            multiplayer_menu::MultiplayerMenuPlugin,
            savegame::SaveGamePlugin,
            atc::AtcPlugin,
            lso::LsoPlugin,
            meatball::MeatballPlugin,
            voice::VoicePlugin,
        ))
        .add_plugins((tts::TtsPlugin, restart::RestartPlugin, menu_nav::MenuNavPlugin))
        // The browser's first visit: graphics detail for its frame rate.
        .add_plugins(detail_benchmark::DetailBenchmarkPlugin);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(voice_dialog::VoiceDialogPlugin);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(voice_command::VoiceCommandPlugin);
    if touch::enabled(&settings) {
        app.add_plugins(touch::TouchPlugin);
    }
    #[cfg(target_os = "android")]
    app.add_plugins((
        android_gamepad::AndroidGamepadPlugin,
        android_keyboard::AndroidKeyboardPlugin,
    ));
    mission::from_args(&mut app);
    custom_mission::launch::from_args(&mut app);
    campaign::from_args(&mut app);
    savegame::from_args(&mut app);
    if let Some(scale) = std::env::args()
        .collect::<Vec<_>>()
        .windows(2)
        .find(|w| w[0] == "--time-scale")
        .and_then(|w| w[1].parse::<f32>().ok())
    {
        app.add_systems(Startup, move |mut t: ResMut<Time<Virtual>>| {
            t.set_max_delta(std::time::Duration::from_secs(1));
            t.set_relative_speed(scale);
        });
    }
    if std::env::args().any(|a| a == "--diag") {
        app.add_plugins((
            bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
            bevy::diagnostic::EntityCountDiagnosticsPlugin::default(),
            bevy::diagnostic::LogDiagnosticsPlugin::default(),
        ));
    }
    // SM89_PROFILE: timings in the log (see profile.rs).
    if let Some(p) = profile::config() {
        app.add_plugins(profile::ProfilePlugin(p));
    }
    #[cfg(all(feature = "dev", target_os = "linux", target_env = "gnu"))]
    app.add_plugins(memory::MemoryPlugin);
    if let Some(every) = profile::assets_interval() {
        app.add_plugins(profile::AssetsLogPlugin(every));
    }
    if let Some(shot) = autoshot::from_args() {
        app.add_plugins(shot);
    }
    app.run();
}
