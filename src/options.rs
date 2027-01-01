//! The main menu's OPTIONS window: the player's own settings, saved in the preferences with the
//! menu's other choices (`prefs.rs`), on four tabs:
//!
//! - GAME: the language, cockpit, HUD, avionics and flight model style, auto trim, the cockpit
//!   tooltips, the player labels, the VR cockpit size, Tacview and the GIF recording (in two
//!   columns).
//! - GRAPHICS: shaders, anti-aliasing, shadows, point lights, time of day.
//! - SOUND: the master, engine, effects, warning, radar warning, radio and ATC voice volumes, which radar
//!   warning tones sound, the engine low-pass inside the aircraft, the coop radio's microphone, the
//!   voice orders (their speech model's download, when to listen).
//! - CONTROLS: the key and joystick bindings (the CONTROLS dialog, `input_dialog.rs`) and head
//!   tracking.
//!
//! The realism switches and crash protection belong to each game: they stay in the single
//! mission, career and campaign setups. The in-flight menu has the same pages, but for the
//! flight model and Tacview, which take effect at the next flight (`flight_menu.rs`).

use bevy::prelude::*;
use bevy_egui::egui;
use stealth_i18n::{Language, list_name, t, t_lines};

use crate::fullscreen::{Size, WindowSize};
use crate::hotas::InputConfig;
use crate::layout::{Flow, Span, Split, screen_window};
use crate::menu::{
    AMBER, DIM, GREEN, Panel, big_button, facts, footer_rule, icon, section, slide_switch,
};
use crate::settings::{
    MIC_GAIN_RANGE, PLAYER_LABEL_SIZE_RANGE, SEAT_HEIGHT_RANGE, Settings, VR_COCKPIT_SCALE_RANGE,
    VoiceOrders,
};

#[derive(Resource, Default)]
pub struct OptionsWindow {
    pub open: bool,
    /// The VOICES dialog is open over it (`voice_dialog.rs`).
    pub voices: bool,
    speech: SpeechModel,
    tab: Tab,
    /// RESET TAB was clicked: asking first.
    confirm_reset: bool,
}

impl OptionsWindow {
    /// `--open-options <tab>`: open on that tab; `--open-voices`: the VOICES dialog
    /// (screenshots).
    pub fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        if args.iter().any(|a| a == "--open-voices") {
            return Self { open: true, voices: true, tab: Tab::Sound, ..default() };
        }
        let Some(i) = args.iter().position(|a| a == "--open-options") else {
            return Self::default();
        };
        let name = args.get(i + 1).map_or("", |s| s.as_str()).to_ascii_uppercase();
        let tab = Tab::ALL.iter().find(|(_, n, _)| *n == name).map_or(Tab::Game, |t| t.0);
        Self { open: true, tab, ..default() }
    }
}

/// The speech recognition's model on the SOUND tab (`voice_command`): its download under way,
/// DELETE pressed once, the last failure; LIST OF COMMANDS open over the window.
#[derive(Default)]
struct SpeechModel {
    #[cfg(not(target_arch = "wasm32"))]
    list: bool,
    #[cfg(not(target_arch = "wasm32"))]
    download: Option<crate::tts::download::Transfer>,
    #[cfg(not(target_arch = "wasm32"))]
    confirm: bool,
    #[cfg(not(target_arch = "wasm32"))]
    error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Game,
    Graphics,
    Sound,
    Controls,
}

impl Tab {
    /// Its title's message.
    fn title_id(self) -> &'static str {
        Tab::ALL.iter().find(|t| t.0 == self).map_or("options-tab-game", |t| t.2)
    }

    /// The tab, its `--open-options` name and its title's message.
    const ALL: [(Tab, &'static str, &'static str); 4] = [
        (Tab::Game, "GAME", "options-tab-game"),
        (Tab::Graphics, "GRAPHICS", "options-tab-graphics"),
        (Tab::Sound, "SOUND", "options-tab-sound"),
        (Tab::Controls, "CONTROLS", "options-tab-controls"),
    ];
}

type SettingsMut<'a> = ResMut<'a, Settings>;

/// The window's size, frame included. It is as high as the single mission screen, so the borders
/// show wherever that screen's do; on a smaller screen the tabs scroll.
const SIZE: egui::Vec2 = egui::vec2(572.0, 700.0);
/// LIST OF COMMANDS' window, and each of its two columns.
#[cfg(not(target_arch = "wasm32"))]
const LIST_SIZE: egui::Vec2 = egui::vec2(760.0, 700.0);
#[cfg(not(target_arch = "wasm32"))]
const LIST_CARD_WIDTH: f32 = 340.0;
/// The GAME tab's left column (the switches and the flying options).
const GAME_LEFT_WIDTH: f32 = 220.0;
/// The least width of its right column (the sliders and the recording's size).
const GAME_RIGHT_LEAST: f32 = 240.0;

/// The window (while open and the bindings dialog is not).
pub fn options_ui(
    ctx: &egui::Context,
    w: &mut OptionsWindow,
    settings: &mut SettingsMut,
    window: &mut WindowSize,
    head: Option<crate::headtrack::Source>,
    dialog: &mut crate::input_dialog::InputDialog,
    bindings: &InputConfig,
) {
    if !w.open || dialog.open || w.voices {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if w.speech.list {
        w.speech.list = command_list(ctx, settings.voice_orders_english);
        return;
    }
    // RESET TAB asks first (Esc answers it, not BACK).
    if w.confirm_reset {
        let title = t!("options-reset-confirm", tab = t!(w.tab.title_id()));
        let answer = crate::menu::confirm_popup(
            ctx,
            "Reset the options",
            &title,
            t!("options-reset-confirm.text"),
            (t!("options-reset"), icon::RESET),
        );
        if let Some(yes) = answer {
            w.confirm_reset = false;
            if yes {
                reset_tab(w.tab, settings.bypass_change_detection(), &defaults());
                settings.set_changed();
            }
        }
    }
    let mut back = ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !w.confirm_reset;
    Panel::new(t!("options-title")).window(screen_window(ctx, "Options", SIZE), ctx, |ui| {
        ui.horizontal(|ui| {
            for (tab, _, name) in Tab::ALL {
                ui.selectable_value(&mut w.tab, tab, egui::RichText::new(t!(name)).size(16.0));
            }
        });
        ui.separator();
        let split = Split::new(ui, "options");
        split.body(ui, |ui| {
            let (voices, speech) = (&mut w.voices, &mut w.speech);
            tab_options(ui, w.tab, settings, window, head, dialog, voices, speech, bindings)
        });
        split.footer(ui, |ui| {
            ui.add_space(4.0);
            footer_rule(ui);
            ui.label(egui::RichText::new(t!("options-footer")).small().color(DIM));
            ui.horizontal(|ui| {
                if facts(ui.add(big_button(t!("back")).icon(icon::BACK)), t_lines!("back.facts"))
                    .clicked()
                {
                    back = true;
                }
                if facts(
                    ui.add(big_button(t!("options-reset")).icon(icon::RESET)),
                    t_lines!("options-reset.facts"),
                )
                .clicked()
                {
                    w.confirm_reset = true;
                }
            });
        });
    });
    if back {
        w.open = false;
    }
}

/// The settings as a new player has them (the command line's flags kept).
fn defaults() -> Settings {
    let mut d = Settings::from_args();
    crate::prefs::Prefs::default().apply(&mut crate::menu::MenuState::default(), &mut d);
    d
}

/// A tab's settings back to `d`'s: the language, the window's mode and size, the voices and the
/// microphone stay as they are, the key bindings have their own.
fn reset_tab(tab: Tab, s: &mut Settings, d: &Settings) {
    match tab {
        Tab::Game => {
            s.classic_hud = d.classic_hud;
            s.classic_avionics = d.classic_avionics;
            s.classic_flight = d.classic_flight;
            s.auto_trim = d.auto_trim;
            s.keep_time_accel = d.keep_time_accel;
            s.tooltips = d.tooltips;
            s.kill_cam = d.kill_cam;
            s.hit_feedback = d.hit_feedback;
            s.atc = d.atc;
            s.player_labels = d.player_labels;
            s.other_liveries = d.other_liveries;
            s.unit_icons = d.unit_icons;
            s.player_label_size = d.player_label_size;
            s.seat_height = d.seat_height;
            s.vr_cockpit_scale = d.vr_cockpit_scale;
            s.auto_record = d.auto_record;
            s.update_check = d.update_check;
            s.tacview_real_time = d.tacview_real_time;
            s.gif_scale = d.gif_scale;
            s.gif_fps = d.gif_fps;
        }
        Tab::Graphics => {
            s.vsync = d.vsync;
            s.fps_cap = d.fps_cap;
            s.ui_scale = d.ui_scale;
            s.modern_shading = d.modern_shading;
            s.msaa = d.msaa;
            s.shadows = d.shadows;
            s.local_lights = d.local_lights;
            s.continuous_time = d.continuous_time;
            s.sun_moon = d.sun_moon;
            s.vr_auto_detail = d.vr_auto_detail;
            s.cloud_quality = d.cloud_quality;
            s.scenery_distance = d.scenery_distance;
            s.city_light_distance = d.city_light_distance;
            s.render_scale = d.render_scale;
            s.effects = d.effects;
        }
        Tab::Sound => {
            s.master_volume = d.master_volume;
            s.engine_volume = d.engine_volume;
            s.effects_volume = d.effects_volume;
            s.warning_volume = d.warning_volume;
            s.rwr_volume = d.rwr_volume;
            s.voice_volume = d.voice_volume;
            s.atc_volume = d.atc_volume;
            s.music_volume = d.music_volume;
            s.radio_ducking = d.radio_ducking;
            s.rwr_tones = d.rwr_tones;
            s.engine_low_pass = d.engine_low_pass;
            s.voice = d.voice;
            s.mic_gain = d.mic_gain;
            s.voice_orders = d.voice_orders;
            s.voice_orders_english = d.voice_orders_english;
            s.radio_in_english = d.radio_in_english;
        }
        Tab::Controls => {
            s.head_tracking = d.head_tracking;
            s.mouse_flight_mode = d.mouse_flight_mode;
            s.tracking_mouse_look = d.tracking_mouse_look;
            s.tracking_level_view = d.tracking_level_view;
            s.tracking_zoom = d.tracking_zoom;
            s.tracking_fov_default = d.tracking_fov_default;
            s.tracking_fov_min = d.tracking_fov_min;
            s.tracking_fov_max = d.tracking_fov_max;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn tab_options(
    ui: &mut egui::Ui,
    tab: Tab,
    settings: &mut SettingsMut,
    window: &mut WindowSize,
    head: Option<crate::headtrack::Source>,
    dialog: &mut crate::input_dialog::InputDialog,
    voices: &mut bool,
    speech: &mut SpeechModel,
    bindings: &InputConfig,
) {
    match tab {
        Tab::Game => game_options(ui, settings),
        Tab::Graphics => graphics_options(ui, settings, window),
        Tab::Sound => sound_options(ui, settings, voices, speech, bindings),
        Tab::Controls => control_options(ui, settings, head, dialog, bindings),
    }
}

/// CLASSIC / MODERN switches (the message of each name has the facts): true if one is flipped.
fn switches<const N: usize>(ui: &mut egui::Ui, list: [(&mut bool, &str); N]) -> bool {
    let mut toggled = false;
    for (modern, id) in list {
        toggled |=
            facts(slide_switch(ui, t!(id), modern), t_lines!(&format!("{id}.facts"))).changed();
    }
    toggled
}

/// The language of the menus and messages, in OPTIONS and in the in-flight menu: true if it
/// changed (it is shown from the next frame).
pub fn language_option(ui: &mut egui::Ui, settings: &mut SettingsMut) -> bool {
    section(ui, t!("options-section-language"));
    let mut lang = settings.language;
    // Alphabetical by the language's own name, accents ignored; the other scripts follow the
    // Latin one.
    let mut languages = Language::ALL;
    languages.sort_by_cached_key(|l| stealth_i18n::fold_accents(l.native_name()).to_lowercase());
    let options = languages.map(|l| (l, list_name(l), t_lines!("language.facts")));
    crate::menu::dropdown(ui, "language", &mut lang, options);
    if lang == settings.language {
        return false;
    }
    settings.language = lang;
    stealth_i18n::set_language(lang);
    true
}

fn game_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    // Two columns keep the tab as low as the others: the window is as high as the single
    // mission screen.
    let mut flow = Flow::new(ui);
    flow.card(ui, Span::Fixed(GAME_LEFT_WIDTH), |ui| {
        language_option(ui, settings);
        style_options(ui, settings);
        flying_options(ui, settings);
    });
    flow.card(ui, Span::Fill(GAME_RIGHT_LEAST), |ui| {
        vr_size_options(ui, settings);
        crate::menu::recording_options(ui, settings);
        gif_options(ui, settings);
        update_option(ui, settings);
    });
    flow.finish(ui);
}

/// Whether the main menu asks the game's site for a newer version (`update_check`).
fn update_option(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    // The browser build is the site's own version.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    section(ui, t!("options-section-updates"));
    let s = settings.bypass_change_detection();
    if facts(
        ui.checkbox(&mut s.update_check, t!("options-update-check")),
        t_lines!("options-update-check.facts"),
    )
    .changed()
    {
        settings.set_changed();
    }
}

fn style_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    section(ui, t!("options-section-classic-modern"));
    let s = settings.bypass_change_detection();
    let mut hud = !s.classic_hud;
    let (mut avionics, mut flight) = (!s.classic_avionics, !s.classic_flight);
    let toggled = switches(
        ui,
        [
            (&mut hud, "options-hud"),
            (&mut avionics, "options-avionics"),
            (&mut flight, "options-flight-model"),
        ],
    );
    let s = settings.bypass_change_detection();
    s.classic_hud = !hud;
    s.classic_avionics = !avionics;
    s.classic_flight = !flight;
    if toggled {
        settings.set_changed();
    }
}

fn flying_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    let s = settings.bypass_change_detection();
    let mut toggled = false;
    section(ui, t!("options-section-flying"));
    toggled |= facts(
        ui.checkbox(&mut s.auto_trim, t!("options-auto-trim")),
        t_lines!("options-auto-trim.facts"),
    )
    .changed();
    toggled |= facts(
        ui.checkbox(&mut s.keep_time_accel, t!("options-keep-time-accel")),
        t_lines!("options-keep-time-accel.facts"),
    )
    .changed();
    toggled |= facts(
        ui.checkbox(&mut s.tooltips, t!("options-tooltips")),
        t_lines!("options-tooltips.facts"),
    )
    .changed();
    toggled |= facts(
        ui.checkbox(&mut s.kill_cam, t!("options-kill-cam")),
        t_lines!("options-kill-cam.facts"),
    )
    .changed();
    toggled |= facts(
        ui.checkbox(&mut s.hit_feedback, t!("options-hit-feedback")),
        t_lines!("options-hit-feedback.facts"),
    )
    .changed();
    toggled |=
        facts(ui.checkbox(&mut s.atc, t!("options-atc")), t_lines!("options-atc.facts")).changed();
    toggled |= facts(
        ui.checkbox(&mut s.player_labels, t!("options-player-labels")),
        t_lines!("options-player-labels.facts"),
    )
    .changed();
    toggled |= facts(
        ui.checkbox(&mut s.other_liveries, t!("livery-others")),
        t_lines!("livery-others-note"),
    )
    .changed();
    toggled |= facts(
        ui.checkbox(&mut s.unit_icons, t!("options-unit-icons")),
        t_lines!("options-unit-icons.facts"),
    )
    .changed();
    let mut percent = s.player_label_size * 100.0;
    let range = PLAYER_LABEL_SIZE_RANGE.start() * 100.0..=PLAYER_LABEL_SIZE_RANGE.end() * 100.0;
    ui.indent("label_size", |ui| {
        let slider = egui::Slider::new(&mut percent, range).step_by(10.0).fixed_decimals(0);
        let resp = facts(
            ui.add_enabled(s.player_labels || s.unit_icons, slider.suffix("%")),
            t_lines!("options-label-size.facts"),
        );
        if resp.changed() {
            s.player_label_size = percent / 100.0;
            toggled = true;
        }
    });
    let mut cm = s.seat_height * 100.0;
    let range = SEAT_HEIGHT_RANGE.start() * 100.0..=SEAT_HEIGHT_RANGE.end() * 100.0;
    let slider = egui::Slider::new(&mut cm, range)
        .step_by(1.0)
        .fixed_decimals(0)
        .suffix(" cm")
        .text(t!("options-seat-height"));
    if facts(ui.add(slider), t_lines!("options-seat-height.facts")).changed() {
        s.seat_height = cm / 100.0;
        toggled = true;
    }
    if toggled {
        settings.set_changed();
    }
}

fn vr_size_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    let s = settings.bypass_change_detection();
    section(ui, t!("options-section-vr-size"));
    let mut percent = s.vr_cockpit_scale * 100.0;
    let range = VR_COCKPIT_SCALE_RANGE.start() * 100.0..=VR_COCKPIT_SCALE_RANGE.end() * 100.0;
    if facts(
        ui.add(egui::Slider::new(&mut percent, range).step_by(5.0).fixed_decimals(0).suffix("%")),
        t_lines!("options-vr-size.facts"),
    )
    .changed()
    {
        s.vr_cockpit_scale = percent / 100.0;
        settings.set_changed();
    }
}

/// The GIF recording's size (with the resolution it gives) and frame rate.
fn gif_options(ui: &mut egui::Ui, settings: &mut SettingsMut) {
    // The browser build writes no files.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    section(ui, t!("options-section-gif"));
    let s = settings.bypass_change_detection();
    let before = (s.gif_scale, s.gif_fps);
    let window = ui.ctx().content_rect().size() * ui.ctx().pixels_per_point();
    let size =
        crate::gif_recorder::gif_size(UVec2::new(window.x as u32, window.y as u32), s.gif_scale);
    // The choices' notes: the message of a choice's value, where it has one.
    let noted =
        |id: String, f: &'static [&'static str]| if f.is_empty() { f } else { t_lines!(&id) };
    let scales = crate::gif_recorder::SCALES
        .map(|(v, name, f)| (v, name, noted(format!("options-gif-scale-{v}.facts"), f)));
    let rates = crate::gif_recorder::FRAME_RATES
        .map(|(v, name, f)| (v, name, noted(format!("options-gif-rate-{v}.facts"), f)));
    // The names padded to the longer (the font is monospace).
    let names = [t!("options-gif-size"), t!("options-gif-rate")];
    let pad = names.iter().map(|n| n.chars().count()).max().unwrap_or(0) + 1;
    ui.horizontal(|ui| {
        ui.label(format!("{:<pad$}", names[0]));
        ui.allocate_ui(egui::vec2(90.0, 22.0), |ui| {
            crate::menu::dropdown(ui, "gif_scale", &mut s.gif_scale, scales)
        });
        ui.colored_label(GREEN, format!("{} x {}", size.x, size.y));
    });
    ui.horizontal(|ui| {
        ui.label(format!("{:<pad$}", names[1]));
        ui.allocate_ui(egui::vec2(90.0, 22.0), |ui| {
            crate::menu::dropdown(ui, "gif_fps", &mut s.gif_fps, rates)
        });
    });
    ui.label(egui::RichText::new(t!("options-gif-hint")).small().color(DIM));
    if (s.gif_scale, s.gif_fps) != before {
        settings.set_changed();
    }
}

/// The window's size, from a list: greyed out in fullscreen.
fn window_size_option(ui: &mut egui::Ui, fullscreen: bool, window: &mut WindowSize) {
    let name = |size: Size| match size {
        Size::Pixels(w, h) => format!("{w} x {h}"),
        Size::Maximum => t!("options-window-size-maximum").to_string(),
    };
    ui.add_enabled_ui(!fullscreen, |ui| {
        ui.label(t!("options-window-size"));
        let mut size = window.current();
        let combo = egui::ComboBox::from_id_salt("window_size")
            .selected_text(name(size))
            .width(130.0)
            // (All of them, without scrolling.)
            .height(400.0)
            .show_ui(ui, |ui| {
                // (F11 while the list is open.)
                if fullscreen {
                    return ui.close();
                }
                for choice in window.choices() {
                    ui.selectable_value(&mut size, choice, name(choice));
                }
            });
        facts(combo.response, t_lines!("options-window-size.facts"))
            .on_disabled_hover_text(t!("options-window-size-forced"));
        if size != window.current() {
            window.chosen = Some(size);
        }
    });
}

/// The window: fullscreen or its size, vertical sync, the frame rate limit (the desktop's), and
/// the menus' size: true if a setting changed.
fn display_options(ui: &mut egui::Ui, s: &mut Settings, window: &mut WindowSize) -> bool {
    section(ui, t!("options-section-display"));
    let mut toggled = false;
    if crate::fullscreen::DISPLAY_OPTIONS {
        ui.horizontal(|ui| {
            toggled |= facts(
                ui.checkbox(&mut s.fullscreen, t!("options-fullscreen")),
                t_lines!("options-fullscreen.facts"),
            )
            .changed();
            ui.add_space(16.0);
            window_size_option(ui, s.fullscreen, window);
        });
        let forced = std::env::args().any(|a| a == "--novsync");
        let check = ui.add_enabled(!forced, egui::Checkbox::new(&mut s.vsync, t!("options-vsync")));
        toggled |= facts(check, t_lines!("options-vsync.facts")).changed();
        let name = |cap: u16| {
            if cap == 0 { t!("options-fps-cap-off").to_string() } else { format!("{cap} fps") }
        };
        ui.horizontal(|ui| {
            ui.label(t!("options-fps-cap"));
            let before = s.fps_cap;
            let combo = egui::ComboBox::from_id_salt("fps_cap")
                .selected_text(name(s.fps_cap))
                .width(110.0)
                .show_ui(ui, |ui| {
                    for cap in crate::settings::FPS_CAPS {
                        ui.selectable_value(&mut s.fps_cap, cap, name(cap));
                    }
                });
            let resp = if s.vr {
                combo.response.on_hover_text(t!("options-fps-cap-vr"))
            } else {
                facts(combo.response, t_lines!("options-fps-cap.facts"))
            };
            let _ = resp;
            toggled |= s.fps_cap != before;
        });
    }
    let range = crate::settings::UI_SCALE_RANGE;
    let mut percent = s.ui_scale * 100.0;
    let slider = egui::Slider::new(&mut percent, range.start() * 100.0..=range.end() * 100.0)
        .step_by(5.0)
        .fixed_decimals(0)
        .suffix("%")
        .text(t!("options-ui-scale"));
    // Applied once the slider is let go: the window would shrink under the pointer.
    let resp = facts(ui.add(slider), t_lines!("options-ui-scale.facts"));
    if resp.changed() {
        s.ui_scale = percent / 100.0;
    }
    if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
        toggled = true;
    }
    toggled
}

/// The detail presets (the one the settings are lit, CUSTOM else) and DETECT: true if one was
/// chosen.
fn preset_options(ui: &mut egui::Ui, s: &mut Settings) -> bool {
    use crate::detail_benchmark::Preset;
    let now = Preset::of(s);
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(t!("options-preset"));
        for p in Preset::ALL {
            let button = egui::Button::selectable(now == Some(p), t!(p.name_id()));
            if facts(ui.add(button), t_lines!(&format!("{}.facts", p.name_id()))).clicked() {
                chosen = Some(p);
            }
        }
        if now.is_none() {
            ui.label(egui::RichText::new(t!("options-preset-custom")).color(DIM));
        }
        // On the desktop: the benchmark stepping down from HIGH, behind its screen.
        if crate::fullscreen::DISPLAY_OPTIONS
            && !s.vr
            && facts(
                ui.button(crate::menu::icon_text(ui, icon::REFRESH, t!("options-detect"))),
                t_lines!("options-detect.facts"),
            )
            .clicked()
        {
            crate::detail_benchmark::request();
        }
    });
    if let Some(p) = chosen {
        p.apply(s);
    }
    chosen.is_some()
}

fn graphics_options(ui: &mut egui::Ui, settings: &mut SettingsMut, window: &mut WindowSize) {
    let s = settings.bypass_change_detection();
    let mut toggled = display_options(ui, s, window);
    section(ui, t!("options-section-rendering"));
    toggled |= preset_options(ui, s);
    toggled |= switches(
        ui,
        [
            (&mut s.modern_shading, "options-shaders"),
            (&mut s.shadows, "options-shadows"),
            (&mut s.local_lights, "options-point-lights"),
            (&mut s.continuous_time, "options-time-of-day"),
        ],
    );
    if !crate::WEBGL2 {
        // Off while the pixelize look is on (Retro).
        let forced = crate::palette::pixelized(s);
        let mut msaa = s.msaa && !forced;
        let check = ui.add_enabled(!forced, egui::Checkbox::new(&mut msaa, t!("options-msaa")));
        let check = if forced {
            check.on_disabled_hover_text(t!("options-msaa-forced"))
        } else {
            facts(check, t_lines!("options-msaa.facts"))
        };
        if check.changed() {
            s.msaa = msaa;
            toggled = true;
        }
    }
    if !crate::WEBGL2 {
        toggled |= facts(
            ui.checkbox(&mut s.vr_auto_detail, t!("options-auto-detail")),
            t_lines!("options-auto-detail.facts"),
        )
        .changed();
    }
    let clouds = s.cloud_quality;
    ui.horizontal(|ui| {
        ui.label(t!("options-cloud-quality"));
        ui.allocate_ui(egui::vec2(140.0, 22.0), |ui| {
            crate::menu::dropdown(
                ui,
                "cloud_quality",
                &mut s.cloud_quality,
                crate::weather::CloudQuality::ALL.map(|q| (q, q.name(), q.facts())),
            )
        });
    });
    toggled |= s.cloud_quality != clouds;
    for (distance, id) in [
        (&mut s.scenery_distance, "options-scenery-distance"),
        (&mut s.city_light_distance, "options-city-light-distance"),
    ] {
        let range = crate::settings::SCENERY_DISTANCE_RANGE;
        let mut km = *distance / 1000.0;
        let slider = egui::Slider::new(&mut km, range.start() / 1000.0..=range.end() / 1000.0)
            .step_by(1.0)
            .fixed_decimals(0)
            .suffix(" km")
            .text(t!(id));
        if facts(ui.add(slider), t_lines!(&format!("{id}.facts"))).changed() {
            *distance = km * 1000.0;
            toggled = true;
        }
    }
    // The 3D view's resolution (not in VR; off with the pixelize look).
    if !s.vr {
        let forced = crate::palette::pixelized(s);
        let range = crate::settings::RENDER_SCALE_RANGE;
        let step = crate::settings::RENDER_SCALE_STEP;
        let mut percent = if forced { 100.0 } else { s.render_scale * 100.0 };
        let slider = egui::Slider::new(&mut percent, range.start() * 100.0..=range.end() * 100.0)
            .step_by((step * 100.0) as f64)
            .fixed_decimals(0)
            .suffix(" %")
            .text(t!("options-render-scale"));
        let slider = ui.add_enabled(!forced, slider);
        let slider = if forced {
            slider.on_disabled_hover_text(t!("options-render-scale-forced"))
        } else {
            facts(slider, t_lines!("options-render-scale.facts"))
        };
        if slider.changed() {
            s.render_scale = crate::settings::render_scale(percent / 100.0);
            toggled = true;
        }
    }
    // The classic time of day can still show the sun and the moon.
    if !s.continuous_time {
        ui.indent("sun_moon", |ui| {
            toggled |= facts(
                ui.checkbox(&mut s.sun_moon, t!("options-sun-moon")),
                t_lines!("options-sun-moon.facts"),
            )
            .changed();
        });
    }
    for (title, retro) in
        [(t!("options-section-effects"), false), (t!("options-section-retro"), true)]
    {
        section(ui, title);
        // Two columns: the effects are many; one where a label would not fit its column.
        let column = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        let font = egui::TextStyle::Body.resolve(ui.style());
        let box_width = ui.spacing().icon_width + ui.spacing().icon_spacing;
        let widest = crate::effects::Effect::ALL
            .into_iter()
            .filter(|e| e.retro() == retro && !e.pixel_part())
            .map(|e| {
                let label = ui.painter().layout_no_wrap(
                    e.label().to_string(),
                    font.clone(),
                    egui::Color32::WHITE,
                );
                // Pixelize has its slider beside it.
                let slider = if e == crate::effects::Effect::Pixelize { 150.0 } else { 0.0 };
                box_width + label.size().x + slider + 2.0 * ui.spacing().item_spacing.x
            })
            .fold(0.0, f32::max);
        let columns = if widest > column { 1 } else { 2 };
        let column = if columns == 1 { ui.available_width() } else { column };
        egui::Grid::new(title).num_columns(columns).min_col_width(column).show(ui, |ui| {
            let list = crate::effects::Effect::ALL
                .into_iter()
                .filter(|e| e.retro() == retro && !e.pixel_part());
            for (i, e) in list.enumerate() {
                let mut on = e.get(&s.effects);
                let needs = e.needs(s);
                ui.horizontal(|ui| {
                    let check =
                        ui.add_enabled(needs.is_none(), egui::Checkbox::new(&mut on, e.label()));
                    let check = match needs {
                        None => facts(check, e.facts()),
                        Some(hint) => check.on_disabled_hover_text(hint),
                    };
                    if check.changed() {
                        e.set(&mut s.effects, on);
                        toggled = true;
                    }
                    // Pixelize: the size of its blocks, beside it.
                    if e == crate::effects::Effect::Pixelize {
                        let blocks = crate::effects::PIXEL_BLOCKS;
                        let slider = egui::Slider::new(&mut s.effects.pixel_block, blocks)
                            .integer()
                            .suffix(" px");
                        let resp = facts(
                            ui.add_enabled(on && !s.vr, slider),
                            t_lines!("options-pixel-block.facts"),
                        );
                        toggled |= resp.changed();
                    }
                });
                if i % columns == columns - 1 {
                    ui.end_row();
                }
            }
        });
        // The parts pixelize leaves sharp: one a line under it, indented, and only with it on.
        if retro {
            ui.indent("pixelize_sharp", |ui| {
                let usable = s.effects.pixelize && !s.vr;
                for e in crate::effects::Effect::ALL.into_iter().filter(|e| e.pixel_part()) {
                    let mut on = e.get(&s.effects);
                    let check = ui.add_enabled(usable, egui::Checkbox::new(&mut on, e.label()));
                    let check = if usable {
                        facts(check, e.facts())
                    } else {
                        check.on_disabled_hover_text(t!("options-needs-pixelize"))
                    };
                    if check.changed() {
                        e.set(&mut s.effects, on);
                        toggled = true;
                    }
                }
            });
        }
    }
    if toggled {
        settings.set_changed();
    }
}

fn sound_options(
    ui: &mut egui::Ui,
    settings: &mut SettingsMut,
    voices: &mut bool,
    speech: &mut SpeechModel,
    bindings: &InputConfig,
) {
    section(ui, t!("options-section-volume"));
    let s = settings.bypass_change_detection();
    let mut changed = false;
    let volumes = [
        (&mut s.master_volume, "options-volume-master"),
        (&mut s.engine_volume, "options-volume-engine"),
        (&mut s.effects_volume, "options-volume-effects"),
        (&mut s.warning_volume, "options-volume-warnings"),
        (&mut s.rwr_volume, "options-volume-rwr"),
        (&mut s.voice_volume, "options-volume-radio"),
        (&mut s.atc_volume, "options-volume-atc"),
        (&mut s.music_volume, "options-volume-music"),
        (&mut s.radio_ducking, "options-radio-ducking"),
    ];
    // The names padded to the longest (the font is monospace).
    let pad = volumes.iter().map(|(_, id)| t!(id).chars().count()).max().unwrap_or(0) + 1;
    for (v, id) in volumes {
        let mut percent = (*v * 100.0).round();
        let f = t_lines!(&format!("{id}.facts"));
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = 220.0;
            ui.label(format!("{:<pad$}", t!(id).to_uppercase()));
            let slider = egui::Slider::new(&mut percent, 0.0..=100.0)
                .step_by(5.0)
                .fixed_decimals(0)
                .suffix("%");
            if facts(ui.add(slider), f).changed() {
                *v = percent / 100.0;
                changed = true;
            }
        });
    }
    section(ui, t!("options-section-rwr-tones"));
    let tones = s.rwr_tones;
    ui.scope(|ui| {
        ui.set_width(220.0);
        crate::menu::dropdown(
            ui,
            "rwr_tones",
            &mut s.rwr_tones,
            crate::sound::RwrTones::ALL.map(|t| (t, t.name(), t.facts())),
        );
    });
    changed |= s.rwr_tones != tones;
    section(ui, t!("options-section-cockpit"));
    changed |= facts(
        ui.checkbox(&mut s.engine_low_pass, t!("options-low-pass")),
        t_lines!("options-low-pass.facts"),
    )
    .changed();
    section(ui, t!("options-section-atc"));
    atc_voices(ui, s, voices);
    changed |= facts(
        ui.checkbox(&mut s.radio_in_english, t!("options-radio-english")),
        t_lines!("options-radio-english.facts"),
    )
    .changed();
    section(ui, t!("options-section-radio"));
    changed |= facts(
        ui.checkbox(&mut s.voice, t!("options-push-to-talk")),
        t_lines!("options-push-to-talk.facts"),
    )
    .changed();
    // The voice orders use the same microphone.
    let mic = s.voice || (cfg!(not(target_arch = "wasm32")) && s.voice_orders != VoiceOrders::Off);
    ui.add_enabled_ui(mic, |ui| {
        let mut percent = (s.mic_gain * 100.0).round();
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = 220.0;
            ui.label(format!("{:<9}", t!("options-mic-gain")));
            let range = MIC_GAIN_RANGE.0 * 100.0..=MIC_GAIN_RANGE.1 * 100.0;
            let slider =
                egui::Slider::new(&mut percent, range).step_by(5.0).fixed_decimals(0).suffix("%");
            if facts(ui.add(slider), t_lines!("options-mic-gain.facts")).changed() {
                s.mic_gain = percent / 100.0;
                changed = true;
            }
        });
        let devices = mic_devices();
        if !devices.is_empty() {
            let shown = if s.mic_device.is_empty() {
                t!("options-mic-default")
            } else {
                s.mic_device.as_str()
            };
            let before = s.mic_device.clone();
            egui::ComboBox::from_id_salt("mic_device").width(220.0).selected_text(shown).show_ui(
                ui,
                |ui| {
                    ui.selectable_value(
                        &mut s.mic_device,
                        String::new(),
                        t!("options-mic-default"),
                    );
                    for d in devices {
                        ui.selectable_value(&mut s.mic_device, d.clone(), d.as_str());
                    }
                },
            );
            changed |= s.mic_device != before;
        }
    });
    changed |= voice_orders(ui, s, speech, bindings);
    if changed {
        settings.set_changed();
    }
}

/// The radio calls said instead of picked: the model to download, when to listen.
#[cfg(not(target_arch = "wasm32"))]
fn voice_orders(
    ui: &mut egui::Ui,
    s: &mut Settings,
    speech: &mut SpeechModel,
    bindings: &InputConfig,
) -> bool {
    use crate::hotas::ButtonTarget;
    use crate::input::Action;
    use crate::menu::icon_text;
    use crate::tts::download::State;
    use crate::voice_command::model;
    section(ui, t!("vo-section"));
    ui.label(egui::RichText::new(t!("vo-privacy")).color(DIM));
    if let Some(d) = &speech.download {
        let state = d.state();
        if state != State::Running {
            speech.error = match state {
                State::Failed(e) => Some(t!("vo-failed", error = e.as_str())),
                _ => None,
            };
            speech.download = None;
        }
    }
    if let Some(d) = &speech.download {
        let part = d.done() as f32 / d.total.max(1) as f32;
        ui.label(t!("vo-downloading"));
        ui.add(egui::ProgressBar::new(part).desired_width(300.0).show_percentage());
        if ui.button(icon_text(ui, icon::CANCEL, t!("cancel"))).clicked() {
            d.cancel();
        }
        ui.ctx().request_repaint();
    } else if model::installed() {
        ui.horizontal(|ui| {
            ui.label(t!("vo-installed"));
            if !speech.confirm {
                let delete = ui.button(icon_text(ui, icon::DELETE, t!("delete")));
                speech.confirm = facts(delete, t_lines!("vo-delete.facts")).clicked();
                return;
            }
            if ui.button(icon_text(ui, icon::CANCEL, t!("vd-keep"))).clicked() {
                speech.confirm = false;
            }
            let sure = egui::Button::new(icon_text(ui, icon::DELETE, t!("delete")))
                .fill(egui::Color32::from_rgb(110, 20, 20));
            if ui.add(sure).clicked() {
                speech.confirm = false;
                speech.error = model::delete().err().map(|e| e.to_string());
            }
        });
    } else {
        let size = format!("{:.0}", model::size() as f64 / 1e6);
        let button = big_button(&t!("vo-download", size = size.as_str()))
            .icon(icon::DOWNLOAD)
            .min_size(egui::vec2(300.0, 44.0));
        if facts(ui.add(button), t_lines!("vo-download.facts")).clicked() {
            speech.error = None;
            speech.download = model::download();
        }
    }
    if let Some(error) = &speech.error {
        ui.label(egui::RichText::new(error).color(DIM));
    }
    let before = (s.voice_orders, s.voice_orders_english);
    ui.horizontal(|ui| {
        let modes = [
            (VoiceOrders::Off, "vo-mode-off"),
            (VoiceOrders::Key, "vo-mode-key"),
            (VoiceOrders::Auto, "vo-mode-auto"),
        ];
        // The push-to-talk's facts name the keys bound to it now.
        let keys: Vec<String> = bindings
            .keys_for(ButtonTarget::Action(Action::VoiceCommand))
            .map(|m| crate::input::key_label(m.mods, m.key))
            .collect();
        let key = if keys.is_empty() { t!("kg-unbound").to_string() } else { keys.join(", ") };
        for (mode, id) in modes {
            let about = t!(&format!("{id}.facts"), key = key.as_str());
            facts(
                ui.selectable_value(&mut s.voice_orders, mode, t!(id)),
                &about.lines().collect::<Vec<_>>(),
            );
        }
    });
    ui.add_enabled_ui(s.voice_orders != VoiceOrders::Off, |ui| {
        facts(
            ui.checkbox(&mut s.voice_orders_english, t!("vo-english")),
            t_lines!("vo-english.facts"),
        );
    });
    let list = ui.button(icon_text(ui, icon::INFO, t!("vo-list")));
    if facts(list, t_lines!("vo-list.facts")).clicked() {
        speech.list = true;
    }
    before != (s.voice_orders, s.voice_orders_english)
}

/// LIST OF COMMANDS: every line that can be said, in the language listened for. False once
/// closed.
#[cfg(not(target_arch = "wasm32"))]
fn command_list(ctx: &egui::Context, english: bool) -> bool {
    use crate::voice_command::{listed, spoken_language};
    let lang = spoken_language(stealth_i18n::language(), english);
    let mut open = !ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let window = screen_window(ctx, "Voice commands", LIST_SIZE);
    Panel::new(t!("vo-list")).window(window, ctx, |ui| {
        let split = Split::new(ui, "voice commands");
        split.body(ui, |ui| {
            ui.label(t!("vo-list-intro"));
            let language = t!("vo-list-language", language = lang.native_name());
            ui.label(egui::RichText::new(language).color(DIM));
            let mut flow = Flow::new(ui);
            for group in listed(lang) {
                flow.card(ui, Span::Fixed(LIST_CARD_WIDTH), |ui| {
                    section(ui, t!(group.title));
                    // (A cockpit command is said alone.)
                    if !group.callers.is_empty() {
                        let names = group.callers.join(" / ");
                        let callers = t!("vo-list-callers", names = names.as_str());
                        ui.label(egui::RichText::new(callers).color(DIM));
                    }
                    for line in &group.lines {
                        ui.label(line);
                    }
                });
            }
            flow.finish(ui);
        });
        split.footer(ui, |ui| {
            ui.add_space(6.0);
            if facts(ui.add(big_button(t!("back")).icon(icon::BACK)), t_lines!("back.facts"))
                .clicked()
            {
                open = false;
            }
        });
    });
    open
}

/// The browser build recognizes no speech.
#[cfg(target_arch = "wasm32")]
fn voice_orders(
    _ui: &mut egui::Ui,
    _s: &mut Settings,
    _speech: &mut SpeechModel,
    _bindings: &InputConfig,
) -> bool {
    false
}

/// The spoken ATC's voices, and the button to the VOICES dialog.
#[cfg(not(target_arch = "wasm32"))]
fn atc_voices(ui: &mut egui::Ui, s: &Settings, voices: &mut bool) {
    let name = |n: &str| {
        if n.is_empty() { t!("options-voice-text-only").to_string() } else { n.to_string() }
    };
    ui.label(
        egui::RichText::new(t!(
            "options-voices-line",
            controllers = name(&s.atc_voice),
            pilot = name(&s.pilot_voice)
        ))
        .color(DIM),
    );
    if facts(
        ui.add(
            big_button(t!("options-voices")).icon(icon::DOWNLOAD).min_size(egui::vec2(300.0, 44.0)),
        ),
        t_lines!("options-voices.facts"),
    )
    .clicked()
    {
        *voices = true;
    }
}

/// The browser build: the calls are text.
#[cfg(target_arch = "wasm32")]
fn atc_voices(ui: &mut egui::Ui, _s: &Settings, _voices: &mut bool) {
    ui.label(egui::RichText::new(t!("options-voices-web")).color(DIM));
}

/// The microphones (looked up once: it takes a moment).
fn mic_devices() -> &'static [String] {
    static DEVICES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    DEVICES.get_or_init(crate::voice::devices)
}

/// What an action is bound to: its keys as the keyboard layout prints them ("Alt+," for QWERTY's
/// Alt+M on AZERTY), its mouse buttons and the player's joystick buttons.
fn bound_to(bindings: &InputConfig, action: crate::input::Action) -> String {
    let target = crate::hotas::ButtonTarget::Action(action);
    let keys = bindings.keys_for(target).map(|m| m.label());
    let mouse = bindings.mouse_for(target).map(|b| b.label());
    let buttons = bindings.buttons.iter().filter(|m| m.target == target).map(|m| m.label());
    let all: Vec<String> = keys.chain(mouse).chain(buttons).collect();
    if all.is_empty() {
        // (The key guide's text: `_` is its font's space.)
        return t!("kg-unbound").replace('_', " ");
    }
    all.join("  /  ")
}

fn control_options(
    ui: &mut egui::Ui,
    settings: &mut SettingsMut,
    head: Option<crate::headtrack::Source>,
    dialog: &mut crate::input_dialog::InputDialog,
    bindings: &InputConfig,
) {
    section(ui, t!("options-section-bindings"));
    if facts(
        ui.add(
            big_button(t!("options-keys-joystick"))
                .icon(icon::KEYS)
                .min_size(egui::vec2(300.0, 44.0)),
        ),
        t_lines!("options-keys-joystick.facts"),
    )
    .clicked()
    {
        dialog.open = true;
        dialog.panels = false;
    }
    // The player's own MFD panels: their screens and bezel buttons.
    if facts(
        ui.add(
            big_button(t!("options-mfd-panels")).icon(icon::KEYS).min_size(egui::vec2(300.0, 44.0)),
        ),
        t_lines!("options-mfd-panels.facts"),
    )
    .clicked()
    {
        dialog.open = true;
        dialog.panels = true;
    }
    if !settings.vr {
        section(ui, t!("options-section-mouse-flight"));
        let s = settings.bypass_change_detection();
        ui.horizontal(|ui| {
            for mode in crate::mouse_flight::MouseFlightMode::ALL {
                facts(
                    ui.selectable_value(&mut s.mouse_flight_mode, mode, mode.name()),
                    mode.facts(),
                );
            }
        });
        // What switches it on: nothing else here tells, and its key's name depends on the layout.
        let action = crate::input::Action::MouseFlight;
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(crate::hotas::action_name(action)).color(DIM));
            ui.label(bound_to(bindings, action));
        });
    }
    // The browser build hears no tracking program.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    section(ui, t!("options-section-head-tracking"));
    // Read every frame by `headtrack`: no change detection needed.
    let s = settings.bypass_change_detection();
    facts(
        ui.add_enabled(
            !s.vr,
            egui::Checkbox::new(&mut s.head_tracking, t!("options-head-tracking")),
        ),
        t_lines!("options-head-tracking.facts"),
    );
    facts(
        ui.add_enabled(
            s.head_tracking && !s.vr,
            egui::Checkbox::new(&mut s.tracking_mouse_look, t!("options-tracking-mouse")),
        ),
        t_lines!("options-tracking-mouse.facts"),
    );
    facts(
        ui.add_enabled(
            s.head_tracking && !s.vr,
            egui::Checkbox::new(&mut s.tracking_level_view, t!("options-tracking-level")),
        ),
        t_lines!("options-tracking-level.facts"),
    );
    facts(
        ui.add_enabled(
            s.head_tracking && !s.vr,
            egui::Checkbox::new(&mut s.tracking_zoom, t!("options-tracking-zoom")),
        ),
        t_lines!("options-tracking-zoom.facts"),
    );
    // The fields of view the lean zooms between (kept in order: in <= centred <= back).
    let on = s.head_tracking && !s.vr && s.tracking_zoom;
    let fov = |ui: &mut egui::Ui, v: &mut f32, label: &str| {
        let slider = egui::Slider::new(v, crate::settings::TRACKING_FOV_RANGE)
            .step_by(1.0)
            .fixed_decimals(0)
            .suffix("°")
            .text(label);
        ui.add_enabled(on, slider).changed()
    };
    ui.indent("tracking_fov", |ui| {
        if fov(ui, &mut s.tracking_fov_default, t!("options-tracking-fov-default")) {
            s.tracking_fov_min = s.tracking_fov_min.min(s.tracking_fov_default);
            s.tracking_fov_max = s.tracking_fov_max.max(s.tracking_fov_default);
        }
        if fov(ui, &mut s.tracking_fov_min, t!("options-tracking-fov-min")) {
            s.tracking_fov_default = s.tracking_fov_default.max(s.tracking_fov_min);
            s.tracking_fov_max = s.tracking_fov_max.max(s.tracking_fov_min);
        }
        if fov(ui, &mut s.tracking_fov_max, t!("options-tracking-fov-max")) {
            s.tracking_fov_default = s.tracking_fov_default.min(s.tracking_fov_max);
            s.tracking_fov_min = s.tracking_fov_min.min(s.tracking_fov_max);
        }
    });
    if s.head_tracking && !s.vr {
        match head {
            Some(src) => ui.colored_label(GREEN, t!("options-tracking", source = src.name())),
            None => ui.colored_label(AMBER, t!("options-no-tracker")),
        };
    }
}

#[cfg(test)]
mod reset_tests {
    use super::*;

    /// RESET TAB puts back only its own tab's settings.
    #[test]
    fn a_tab_resets_only_its_settings() {
        let d = defaults();
        let mut s = d.clone();
        s.shadows = !d.shadows;
        s.fps_cap = 60;
        s.engine_volume = 0.2;
        s.classic_hud = !d.classic_hud;
        reset_tab(Tab::Graphics, &mut s, &d);
        assert_eq!((s.shadows, s.fps_cap), (d.shadows, d.fps_cap));
        assert_eq!(s.engine_volume, 0.2);
        assert_eq!(s.classic_hud, !d.classic_hud);
        reset_tab(Tab::Sound, &mut s, &d);
        reset_tab(Tab::Game, &mut s, &d);
        assert_eq!(s.engine_volume, d.engine_volume);
        assert_eq!(s.classic_hud, d.classic_hud);
    }
}

#[cfg(test)]
mod bound_to_tests {
    use super::*;
    use crate::hotas::{ButtonTarget, MouseInput, Source};
    use crate::input::{Action, Mods, key_label};

    /// The keys as the layout prints them, then the mouse and joystick buttons, as bound now.
    #[test]
    fn an_action_tells_what_it_is_bound_to() {
        let action = Action::MouseFlight;
        let target = ButtonTarget::Action(action);
        let mut config = InputConfig::default();
        let key = key_label(Mods::Alt, KeyCode::KeyM);
        assert_eq!(bound_to(&config, action), key);
        config.bind_mouse(target, MouseInput::Middle);
        config.bind_button(target, "stick".into(), Source::Button(3));
        let (mouse, button) = (MouseInput::Middle.label(), Source::Button(3).label());
        assert_eq!(bound_to(&config, action), format!("{key}  /  {mouse}  /  {button}"));
        config.keys.clear();
        config.mouse.clear();
        config.buttons.clear();
        let unbound = bound_to(&config, action);
        assert!(!unbound.is_empty() && !unbound.contains('_'));
    }
}

#[cfg(test)]
mod window_size_tests {
    use super::*;

    /// The window's size option alone, under a simulated mouse.
    struct Page {
        ctx: egui::Context,
        fullscreen: bool,
        window: WindowSize,
        /// The texts drawn in the last frame, and where.
        texts: Vec<(String, egui::Pos2)>,
    }

    impl Page {
        fn new(fullscreen: bool) -> Self {
            // (A monitor with room for all the sizes, the menus' own rows.)
            let window = WindowSize::on_monitor((1500, 800), (5120, 2880));
            let ctx = egui::Context::default();
            ctx.all_styles_mut(crate::menu::apply_terminal_style);
            let mut page = Self { ctx, fullscreen, window, texts: vec![] };
            page.frame(vec![]);
            page
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            fn read(shape: &egui::Shape, texts: &mut Vec<(String, egui::Pos2)>) {
                match shape {
                    egui::Shape::Text(t) => {
                        texts.push((t.galley.text().into(), t.visual_bounding_rect().center()));
                    }
                    egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| read(s, texts)),
                    _ => {}
                }
            }
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 700.0));
            let input = egui::RawInput { screen_rect: Some(screen), events, ..default() };
            let Self { ctx, fullscreen, window, texts } = self;
            let mut out = ctx.run_ui(input, |ui| {
                ui.horizontal(|ui| window_size_option(ui, *fullscreen, window));
            });
            out.textures_delta.clear();
            texts.clear();
            out.shapes.iter().for_each(|s| read(&s.shape, texts));
        }

        fn shows(&self, text: &str) -> bool {
            self.texts.iter().any(|t| t.0 == text)
        }

        fn click(&mut self, text: &str) {
            let pos = self.texts.iter().find(|t| t.0 == text).expect("the text is shown").1;
            let button = egui::PointerButton::Primary;
            for pressed in [true, false] {
                let press =
                    egui::Event::PointerButton { pos, button, pressed, modifiers: default() };
                self.frame(vec![egui::Event::PointerMoved(pos), press]);
            }
            // (The list opens or closes, then it is measured and drawn.)
            (0..3).for_each(|_| self.frame(vec![]));
        }
    }

    /// The window's own size shows, even one that is not in the list; the list shows all of its
    /// sizes without scrolling, and a click takes one.
    #[test]
    fn a_size_is_chosen_from_the_list() {
        let mut page = Page::new(false);
        assert!(page.shows("1500 x 800") && !page.shows("1600 x 900"));
        page.click("1500 x 800");
        assert!(page.shows("1024 x 768") && page.shows("Maximum"));
        assert_eq!(page.window.chosen, None);
        page.click("1600 x 900");
        assert_eq!(page.window.chosen, Some(Size::Pixels(1600, 900)));
        page.click("1500 x 800");
        page.click("Maximum");
        assert_eq!(page.window.chosen, Some(Size::Maximum));
    }

    /// In fullscreen the list doesn't open, and one that was open closes.
    #[test]
    fn no_size_is_chosen_in_fullscreen() {
        let mut page = Page::new(true);
        page.click("1500 x 800");
        assert!(page.shows("1500 x 800") && !page.shows("1600 x 900"));
        assert_eq!(page.window.chosen, None);
        page.fullscreen = false;
        page.frame(vec![]);
        page.click("1500 x 800");
        assert!(page.shows("1600 x 900"));
        page.fullscreen = true;
        (0..3).for_each(|_| page.frame(vec![]));
        assert!(!page.shows("1600 x 900"));
    }
}
