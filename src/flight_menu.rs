//! In-flight settings menu (Esc, Pause, gamepad Start or the MENU button of the left side panel):
//! a screen in front of the pilot, in the cockpit, so it works on the desktop and in VR. The
//! simulation pauses while it is open.
//!
//! The screen is a panel with cut corners in its own greens (not the flight palette): the page's
//! title in a tab at the top, the entries in framed rows (on the main page and OPTIONS with a
//! Lucide icon each), the highlighted one lit up, every page's BACK the ESC BACK button in the
//! footer.
//!
//! The main page: RESUME, SAVE MISSION, LOAD MISSION, RESTART MISSION (asked first,
//! `restart.rs`), OPTIONS, KEY GUIDE, END MISSION (set apart). SAVE MISSION
//! saves a single mission's flight as it is (`savegame.rs`) and says SAVED beside it; a loaded
//! save starts with the menu open. OPTIONS has the pages of the main menu's OPTIONS window (`options.rs`) that
//! make sense in flight: GAME (cockpit, HUD and avionics style, auto trim, tooltips, the VR cockpit
//! size), GRAPHICS (shaders, MSAA, shadows, point lights, time of day), SOUND (volumes, the radio
//! and ATC voice ones too, the engine low-pass) and CONTROLS (head tracking, the key and joystick bindings, the key guide). The
//! bindings are the main menu's dialog (`input_dialog.rs`) over the view (in VR on the menu panel
//! in front of the head), the menu's screen hidden until its DONE; it takes every key, Esc
//! included. They apply at once and are saved to the preferences when the menu closes. Esc, BACK or
//! the gamepad's B go back a page. Choose an entry with the mouse, a VR fingertip and the trigger,
//! the arrow keys / gamepad d-pad / VR thumbstick and Enter / A / X. In VR a fingertip on the
//! screen highlights an entry and the trigger presses it (a trigger pulled away from the screen and
//! the cockpit controls presses the highlighted entry).
//!
//! KEY GUIDE shows the key bindings and the mouse or VR controllers (`key_guide.rs`) on the
//! screen, scrolled with the arrow keys, the mouse wheel, the gamepad d-pad or a VR thumbstick;
//! Esc, a click or the trigger go back to the entries. A search field at its top takes the
//! typed text and keeps only the rows whose description holds it (Backspace deletes, its X or
//! Esc clears it). In VR a fingertip on the field and the trigger open a keyboard under it,
//! whose keys the fingertip and the trigger press (DONE closes it); the trigger elsewhere still
//! goes back.
//!
//! END MISSION keeps the flight paused and shows EXITING... until the debrief takes over.
//!
//! In a dynamic campaign the world goes on while the menu is open (nothing pauses), and END
//! SORTIE ends the sortie: the campaign's debrief and mission board come up in the flight. Over
//! the mission board (no sortie flown) it is the board's own way out instead, SAVE & EXIT or
//! DISCONNECT from a server, asking first as the board does.
//!
//! When the mission is over (landed, crashed, ejected, a campaign sortie's end or its landing at
//! a friendly base) the menu comes up on its MISSION OVER page, the end's title and results above
//! CONTINUE, REARM & REFUEL and END MISSION (END SORTIE): CONTINUE flies on in an intact aircraft
//! and only watches the world go on (OBSERVE) once it is lost; REARM only in an intact one. The page
//! stays up until one is chosen (Esc does not close it); `combat.rs` and the campaign carry the
//! choice out (`FlightMenu::over`, `over_choice`).

use bevy::audio::{AudioSink, AudioSinkPlayback};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::camera::{EyeCamera, View, ViewState};
use crate::canvas::{Canvas, CanvasTexture, TRANSPARENT};
use crate::cockpit3d::{
    BUTTON_PRIMARY, BUTTON_STICK_DOWN, BUTTON_STICK_LEFT, BUTTON_STICK_RIGHT, BUTTON_STICK_UP,
    CockpitRoot, Hands,
};
use crate::font::{Align, Outline, capital, stroke_has, stroke_text_at, stroke_width};
use crate::input::{Action, ActionEvent, InputBlock};
use crate::settings::{
    AppState, PLAYER_LABEL_SIZE_RANGE, SEAT_HEIGHT_RANGE, Settings, VR_COCKPIT_SCALE_RANGE,
};
use stealth_i18n::{Language, ts};

pub struct FlightMenuPlugin;

impl Plugin for FlightMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FlightMenu>()
            .add_systems(OnExit(AppState::Flight), close_on_exit)
            .add_systems(
                Update,
                (
                    toggle,
                    spawn_screen,
                    anchor_screen,
                    type_search,
                    scroll_guide,
                    navigate,
                    dialog_overlay,
                    draw,
                )
                    .chain()
                    .run_if(in_state(AppState::Flight)),
            )
            .add_systems(
                bevy_egui::EguiPrimaryContextPass,
                bindings_ui.run_if(in_state(AppState::Flight)),
            );
    }
}

/// How long SAVED (or NOT SAVED) stays beside SAVE MISSION.
pub const SAVE_NOTE_SECONDS: f32 = 2.0;

/// Menu state; `open` pauses the flight.
#[derive(Resource, Default)]
pub struct FlightMenu {
    pub open: bool,
    /// The page shown and its highlighted entry.
    page: Page,
    cursor: usize,
    /// What a press would do where the mouse or a fingertip is on the highlighted entry (its
    /// chevron then shows), None while neither is over an entry.
    pointed: Option<Press>,
    /// Settings when the menu opened (saved to the preferences on close if changed).
    opened_with: Option<Settings>,
    /// END MISSION was chosen: the menu shows EXITING... and the flight ends without the end
    /// overlay.
    pub exiting: bool,
    /// The left mouse button was up since the menu opened: only then does a click choose an
    /// entry (the click on the cockpit's MENU button that opened it must not, and the desktop
    /// overlay's cursor position is stale until it is drawn again).
    mouse_armed: bool,
    /// The key guide is shown instead of the entries, scrolled down this far (canvas pixels).
    guide: bool,
    guide_scroll: f32,
    /// The key guide's search (as typed), whether it was clicked or typed into (its caret then
    /// blinks, even while empty), whether its VR keyboard is open, what of it the mouse or a
    /// fingertip is over.
    search: String,
    focused: bool,
    keyboard: bool,
    hover: Option<Spot>,
    /// The bindings dialog is up instead of the menu's screen (until its DONE).
    bindings: bool,
    /// SAVE MISSION can save the flight now (`savegame.rs` says so every frame), was chosen,
    /// and what came of it (shown beside it for `SAVE_NOTE_SECONDS`, or until the menu closes).
    pub can_save: bool,
    pub save_request: bool,
    pub save_note: Option<&'static str>,
    /// How long `save_note` has been shown (real seconds: the flight is paused under the menu).
    pub save_note_age: f32,
    /// LOAD MISSION can replace the flight now (`savegame.rs` says so every frame), was chosen,
    /// and the list of saves is up over the menu (until its BACK).
    pub can_load: bool,
    pub load_request: bool,
    pub saves: bool,
    /// RESTART MISSION can fly the mission again from its start (`restart.rs` says so every
    /// frame), and it was confirmed.
    pub can_restart: bool,
    pub restart_request: bool,
    /// Opens the menu (pausing the flight) as soon as it can: a loaded save starts so.
    pub open_on_start: bool,
    /// Opens the menu on its OPTIONS page as soon as it can (the campaign's Ops screen asks);
    /// opened so, BACK there closes it (`options_only`).
    pub open_options: bool,
    options_only: bool,
    /// The main page: the campaign sortie's (with LEAVE AIRCRAFT) or the usual one.
    home: Page,
    /// LEAVE AIRCRAFT can hand the aircraft to the AI now (the campaign says so every frame).
    pub can_leave: bool,
    /// The seat entry: which move it makes now (the campaign, or `gunner` in a single
    /// mission, says so every frame), and it was chosen (a single mission's: `gunner` makes
    /// the move).
    pub seat: SeatChoice,
    pub seat_request: bool,
    /// The mission is over: the MISSION OVER page is up until a choice (`combat.rs` and the
    /// campaign set it, the choice clears it).
    pub over: Option<MissionOver>,
    /// What was chosen on the MISSION OVER page (END MISSION of a single mission ends it at
    /// once, `exiting`).
    pub over_choice: Option<OverChoice>,
}

/// The MISSION OVER page's content.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionOver {
    /// How the mission ended (the page's title) and its results.
    pub title: String,
    pub lines: Vec<String>,
    /// The aircraft is intact (landed): CONTINUE flies on and it can be rearmed; else CONTINUE
    /// only observes.
    pub intact: bool,
}

/// A choice of the MISSION OVER page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverChoice {
    Continue,
    Rearm,
    End,
}

/// What the seat entry of the menu does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeatChoice {
    /// Nothing (no other seat free).
    #[default]
    None,
    /// The pilot to his aircraft's gunner's console (the AI flies).
    ToGunner,
    /// Back to the pilot's seat.
    ToPilot,
    /// Up from another's gunner's console, back to operations.
    LeaveGunner,
}

impl SeatChoice {
    fn label_id(self) -> &'static str {
        match self {
            SeatChoice::None | SeatChoice::ToGunner => "fm-seat-gunner",
            SeatChoice::ToPilot => "fm-seat-pilot",
            SeatChoice::LeaveGunner => "fm-leave-seat",
        }
    }
}

impl FlightMenu {
    /// A dialog is up instead of the menu's screen (the bindings, the list of saves): the menu
    /// takes no input, and Esc goes to the dialog.
    fn overlay(&self) -> bool {
        self.bindings || self.saves
    }
}

/// The menu's pages: the main one, OPTIONS and its pages (as the main menu's OPTIONS window).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Page {
    #[default]
    Main,
    /// The main page in a campaign sortie: LEAVE AIRCRAFT, END SORTIE asks first.
    Sortie,
    /// The main page at another's gunner's console: LEAVE SEAT.
    Crew,
    /// The main page while a recording plays (`recordings`).
    Playback,
    /// END SORTIE?
    ConfirmEnd,
    /// RESTART MISSION?
    ConfirmRestart,
    /// The mission is over: CONTINUE, REARM or END (`FlightMenu::over`).
    Over,
    Options,
    Game,
    Graphics,
    Effects,
    /// The window's mode, its vertical sync and the frame rate limit.
    Display,
    Sound,
    Controls,
}

impl Page {
    /// The entries in rows, then BACK (the footer's button, `item_rects`).
    fn items(self) -> &'static [Item] {
        use Item::*;
        match self {
            Page::Main => &[
                Resume,
                SaveMission,
                LoadMission,
                Restart,
                Open(Page::Options),
                KeyGuide,
                SwitchSeat,
                EndMission,
                Back,
            ],
            Page::Sortie => &[
                Resume,
                SaveMission,
                Open(Page::Options),
                KeyGuide,
                SwitchSeat,
                LeaveAircraft,
                EndMission,
                Back,
            ],
            Page::Crew => &[Resume, Open(Page::Options), KeyGuide, SwitchSeat, Back],
            Page::Playback => &[Resume, Open(Page::Options), EndMission, Back],
            Page::ConfirmEnd => &[ConfirmEnd, Resume, Back],
            Page::ConfirmRestart => &[ConfirmRestart, Resume, Back],
            Page::Over => &[Continue, Rearm, EndMission],
            Page::Options => &[
                Open(Page::Game),
                Open(Page::Graphics),
                Open(Page::Effects),
                Open(Page::Display),
                Open(Page::Sound),
                Open(Page::Controls),
                Back,
            ],
            Page::Game => &[
                Language,
                Hud,
                Avionics,
                AutoTrim,
                KeepTimeAccel,
                Tooltips,
                KillCam,
                Atc,
                PlayerLabels,
                UnitIcons,
                LabelSize,
                SeatHeight,
                CockpitSize,
                Back,
            ],
            Page::Graphics => {
                use crate::effects::Effect as E;
                &[
                    Shaders,
                    Msaa,
                    Shadows,
                    Lighting,
                    TimeOfDay,
                    SunMoon,
                    AutoDetail,
                    SceneryDistance,
                    CityLightDistance,
                    RenderScale,
                    Clouds,
                    Effect(E::GroundDetail),
                    Effect(E::CityLights),
                    Effect(E::WorldLight),
                    Effect(E::Glass),
                    Effect(E::Water),
                    Effect(E::Ocean),
                    Effect(E::Vga),
                    Effect(E::Scanlines),
                    Effect(E::Pixelize),
                    PixelSize,
                    Effect(E::SharpHud),
                    Effect(E::SharpCockpit),
                    Effect(E::SharpGauges),
                    Effect(E::SharpSky),
                    Back,
                ]
            }
            Page::Display => &[Fullscreen, Vsync, FpsCap, Back],
            Page::Effects => {
                use crate::effects::Effect as E;
                &[
                    Effect(E::Shake),
                    Effect(E::Flashes),
                    Effect(E::Barrage),
                    Effect(E::CockpitNight),
                    Effect(E::CockpitSky),
                    Effect(E::CockpitOcclusion),
                    Effect(E::ScreenGlare),
                    Effect(E::DialGlass),
                    Effect(E::Nvg),
                    Effect(E::Snow),
                    Effect(E::Mist),
                    Effect(E::CloudShadows),
                    Effect(E::Sunbeams),
                    Effect(E::Vapour),
                    Effect(E::PolygonBlasts),
                    Effect(E::NightSky),
                    Back,
                ]
            }
            Page::Sound => &[
                Volume(Vol::Master),
                Volume(Vol::Engine),
                Volume(Vol::Effects),
                Volume(Vol::Warnings),
                Volume(Vol::Rwr),
                Volume(Vol::Radio),
                Volume(Vol::Atc),
                Volume(Vol::Music),
                Ducking,
                RwrTones,
                LowPass,
                Back,
            ],
            Page::Controls => &[
                MouseFlight,
                HeadTracking,
                TrackingMouse,
                TrackingLevel,
                TrackingZoom,
                Bindings,
                KeyGuide,
                Back,
            ],
        }
    }

    /// The page BACK and Esc go to (None: they close the menu); `home` is the main page.
    fn back(self, options_only: bool, home: Page) -> Option<Page> {
        self.parent(home).filter(|&p| !(options_only && p == home))
    }

    fn parent(self, home: Page) -> Option<Page> {
        match self {
            Page::Main | Page::Sortie | Page::Crew | Page::Playback | Page::Over => None,
            Page::Options | Page::ConfirmEnd | Page::ConfirmRestart => Some(home),
            _ => Some(Page::Options),
        }
    }

    fn title(self) -> &'static str {
        ts!(match self {
            Page::Main | Page::Sortie | Page::Crew | Page::Playback => "fm-menu",
            Page::ConfirmEnd => "fm-end-sortie-confirm",
            Page::ConfirmRestart => "fm-restart-confirm",
            Page::Over => "fm-mission-over",
            Page::Options => "options-title",
            Page::Game => "options-tab-game",
            Page::Graphics => "options-tab-graphics",
            Page::Effects => "fm-effects",
            Page::Display => "fm-display",
            Page::Sound => "options-tab-sound",
            Page::Controls => "options-tab-controls",
        })
    }
}

/// The volumes of the SOUND page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Vol {
    Master,
    Engine,
    Effects,
    Warnings,
    Rwr,
    /// The coop radio's voices (and the spoken ATC), the spoken ATC's own.
    Radio,
    Atc,
    Music,
}

impl Vol {
    fn read(self, s: &Settings) -> f32 {
        match self {
            Vol::Master => s.master_volume,
            Vol::Engine => s.engine_volume,
            Vol::Effects => s.effects_volume,
            Vol::Warnings => s.warning_volume,
            Vol::Rwr => s.rwr_volume,
            Vol::Radio => s.voice_volume,
            Vol::Atc => s.atc_volume,
            Vol::Music => s.music_volume,
        }
    }

    fn get(self, s: &mut Settings) -> &mut f32 {
        match self {
            Vol::Master => &mut s.master_volume,
            Vol::Engine => &mut s.engine_volume,
            Vol::Effects => &mut s.effects_volume,
            Vol::Warnings => &mut s.warning_volume,
            Vol::Rwr => &mut s.rwr_volume,
            Vol::Radio => &mut s.voice_volume,
            Vol::Atc => &mut s.atc_volume,
            Vol::Music => &mut s.music_volume,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Resume,
    SaveMission,
    /// The list of saves over the menu: the one chosen replaces the flight.
    LoadMission,
    /// The single mission flown again from its start (asked first, `restart.rs`).
    Restart,
    /// RESTART MISSION, asked to be sure.
    ConfirmRestart,
    /// Opens a page.
    Open(Page),
    KeyGuide,
    /// A campaign sortie: the AI takes the aircraft over and flies the mission on.
    LeaveAircraft,
    /// Moves to the aircraft's other seat (the gunner's console, the pilot's), or up from
    /// another's gunner's console (`FlightMenu::seat`).
    SwitchSeat,
    EndMission,
    /// END SORTIE, asked to be sure.
    ConfirmEnd,
    /// MISSION OVER: fly on, or (the aircraft lost) observe.
    Continue,
    /// MISSION OVER: rearm and refuel the landed aircraft and fly on.
    Rearm,
    Back,
    /// The language of the menus and messages (`options::language_option`).
    Language,
    Shaders,
    Msaa,
    Shadows,
    Lighting,
    TimeOfDay,
    SunMoon,
    AutoDetail,
    SceneryDistance,
    CityLightDistance,
    RenderScale,
    /// How the clouds are drawn (`CloudQuality`).
    Clouds,
    /// The window's mode, its vertical sync and the frame rate limit (`fullscreen.rs`).
    Fullscreen,
    Vsync,
    FpsCap,
    Hud,
    Avionics,
    AutoTrim,
    KeepTimeAccel,
    Tooltips,
    /// A few seconds of what this player's weapon destroyed (`camera::KillCam`).
    KillCam,
    Atc,
    PlayerLabels,
    UnitIcons,
    LabelSize,
    SeatHeight,
    CockpitSize,
    /// The size of the pixelize look's blocks.
    PixelSize,
    /// An atmosphere effect's switch.
    Effect(crate::effects::Effect),
    Volume(Vol),
    /// How far the engine and effects go down under the radio.
    Ducking,
    /// Which radar warning tones sound.
    RwrTones,
    LowPass,
    HeadTracking,
    /// The right mouse button's look and zoom while a head tracker sends.
    MouseFlight,
    TrackingMouse,
    /// The forward cockpit view level with the horizon while a head tracker sends.
    TrackingLevel,
    TrackingZoom,
    /// The key and joystick bindings dialog (`input_dialog.rs`).
    Bindings,
}

impl Item {
    fn label(self) -> std::borrow::Cow<'static, str> {
        // The pixelize look's sub-options start with its name (PIXELIZE: PIXEL SIZE).
        let pixelize = |name: &str| format!("{}: {name}", ts!("fm-effect-pixelize")).into();
        if let Item::Effect(e) = self {
            return if e.pixel_part() { pixelize(e.menu_label()) } else { e.menu_label().into() };
        }
        if let Item::Open(p) = self {
            return p.title().into();
        }
        if self == Item::PixelSize {
            return pixelize(ts!("fm-pixel-size"));
        }
        if self == Item::Clouds {
            return ts!("options-cloud-quality").to_uppercase().into();
        }
        ts!(match self {
            Item::Resume => "fm-resume",
            Item::SaveMission => "fm-save-mission",
            Item::LoadMission => "fm-load-mission",
            Item::Restart => "fm-restart",
            Item::ConfirmRestart => "fm-restart-yes",
            Item::KeyGuide => "fm-key-guide",
            Item::EndMission => "fm-end-mission",
            Item::LeaveAircraft => "fm-leave-aircraft",
            Item::SwitchSeat => "fm-seat-gunner",
            Item::ConfirmEnd => "fm-end-sortie",
            Item::Continue => "fm-continue-flying",
            Item::Rearm => "ops-rearm",
            Item::Back => "back",
            Item::Language => "fm-language",
            Item::Shaders => "fm-shaders",
            Item::Msaa => "fm-msaa",
            Item::Shadows => "fm-shadows",
            Item::Lighting => "fm-point-lights",
            Item::TimeOfDay => "fm-time-of-day",
            Item::SunMoon => "fm-sun-moon",
            Item::AutoDetail => "fm-auto-detail",
            Item::Fullscreen => "fm-fullscreen",
            Item::Vsync => "fm-vsync",
            Item::FpsCap => "fm-fps-cap",
            Item::SceneryDistance => "options-scenery-distance",
            Item::CityLightDistance => "options-city-light-distance",
            Item::RenderScale => "fm-render-scale",
            Item::Hud => "fm-hud",
            Item::Avionics => "fm-avionics",
            Item::AutoTrim => "fm-auto-trim",
            Item::KeepTimeAccel => "fm-keep-time-accel",
            Item::Tooltips => "fm-tooltips",
            Item::KillCam => "fm-kill-cam",
            Item::Atc => "fm-atc",
            Item::PlayerLabels => "fm-player-labels",
            Item::UnitIcons => "fm-unit-icons",
            Item::LabelSize => "fm-label-size",
            Item::CockpitSize => "fm-cockpit-size",
            Item::SeatHeight => "fm-seat-height",
            Item::PixelSize => "fm-pixel-size",
            Item::Volume(Vol::Master) => "fm-volume-master",
            Item::Volume(Vol::Engine) => "fm-volume-engine",
            Item::Volume(Vol::Effects) => "fm-volume-effects",
            Item::Volume(Vol::Warnings) => "fm-volume-warnings",
            Item::Volume(Vol::Rwr) => "fm-volume-rwr",
            Item::Volume(Vol::Radio) => "fm-volume-radio",
            Item::Volume(Vol::Atc) => "fm-volume-atc",
            Item::Volume(Vol::Music) => "fm-volume-music",
            Item::RwrTones => "fm-rwr-tones",
            Item::Ducking => "fm-radio-ducking",
            Item::LowPass => "fm-low-pass",
            Item::HeadTracking => "fm-head-tracking",
            Item::MouseFlight => "fm-mouse-flight",
            Item::TrackingMouse => "fm-tracking-mouse",
            Item::TrackingLevel => "fm-tracking-level",
            Item::TrackingZoom => "fm-tracking-zoom",
            Item::Bindings => "fm-bindings",
            Item::Open(_) | Item::Effect(_) | Item::Clouds => unreachable!(),
        })
        .into()
    }

    fn value(self, s: &Settings) -> String {
        let style = |classic: bool| ts!(if classic { "classic" } else { "modern" }).to_string();
        let on = |b: bool| ts!(if b { "on" } else { "off" }).to_string();
        match self {
            Item::Language => format!("< {} >", s.language.native_name()),
            Item::Shaders => style(!s.modern_shading),
            Item::Msaa => on(s.msaa && !crate::palette::pixelized(s)),
            Item::Shadows => on(s.shadows),
            Item::Lighting => on(s.local_lights),
            Item::TimeOfDay => style(!s.continuous_time),
            Item::SunMoon => on(s.sun_moon),
            Item::AutoDetail => on(s.vr_auto_detail),
            Item::Fullscreen => on(s.fullscreen),
            Item::Vsync => on(s.vsync),
            Item::FpsCap if s.fps_cap == 0 => format!("< {} >", ts!("off")),
            Item::FpsCap => format!("< {} FPS >", s.fps_cap),
            Item::SceneryDistance => format!("< {:.0} KM >", s.scenery_distance / 1000.0),
            Item::RenderScale if crate::palette::pixelized(s) => "100 %".into(),
            Item::RenderScale => format!("< {:.0} % >", s.render_scale * 100.0),
            Item::CityLightDistance => format!("< {:.0} KM >", s.city_light_distance / 1000.0),
            Item::Clouds => format!("< {} >", s.cloud_quality.name().to_uppercase()),
            Item::Hud => style(s.classic_hud),
            Item::Avionics => style(s.classic_avionics),
            Item::AutoTrim => on(s.auto_trim),
            Item::KeepTimeAccel => on(s.keep_time_accel),
            Item::Tooltips => on(s.tooltips),
            Item::KillCam => on(s.kill_cam),
            Item::Atc => on(s.atc),
            Item::PlayerLabels => on(s.player_labels),
            Item::UnitIcons => on(s.unit_icons),
            Item::LabelSize => format!("< {:.0}% >", s.player_label_size * 100.0),
            Item::PixelSize => format!("< {} PX >", s.effects.pixel_block),
            Item::Effect(e) => on(e.get(&s.effects)),
            Item::CockpitSize => format!("< {:.0}% >", s.vr_cockpit_scale * 100.0),
            Item::SeatHeight => format!("< {:+.0} CM >", s.seat_height * 100.0),
            Item::Volume(v) => format!("< {:.0}% >", v.read(s) * 100.0),
            Item::RwrTones => format!("< {} >", s.rwr_tones.flight_name()),
            Item::Ducking => format!("< {:.0}% >", s.radio_ducking * 100.0),
            Item::LowPass => on(s.engine_low_pass),
            Item::HeadTracking => on(s.head_tracking),
            Item::MouseFlight => {
                format!("< {} >", s.mouse_flight_mode.flight_name().to_uppercase())
            }
            Item::TrackingMouse => on(s.tracking_mouse_look),
            Item::TrackingLevel => on(s.tracking_level_view),
            Item::TrackingZoom => on(s.tracking_zoom),
            // The pages get a chevron instead (`draw`).
            Item::Open(_)
            | Item::KeyGuide
            | Item::Bindings
            | Item::Resume
            | Item::SaveMission
            | Item::LoadMission
            | Item::Restart
            | Item::ConfirmRestart
            | Item::LeaveAircraft
            | Item::SwitchSeat
            | Item::EndMission
            | Item::ConfirmEnd
            | Item::Continue
            | Item::Rearm
            | Item::Back => String::new(),
        }
    }

    /// The cockpit size and the automatic scenery detail only matter in the headset, the label
    /// size only with the player labels on, the pixel size and the parts it leaves sharp only
    /// with the pixelize look on, the cockpit style only for aircraft with two cockpits, the sun and moon switch only with the
    /// classic time of day, head tracking only on the desktop, MSAA not on WebGL2 nor with the
    /// pixelize look, scanlines and pixelize not in VR; the bindings not over the campaign's Ops
    /// screen (its egui context is the one up then); SAVE MISSION while the flight can be saved,
    /// LOAD MISSION in a single mission, LEAVE AIRCRAFT while the AI can take it over (in the air).
    fn enabled(self, s: &Settings, ops: bool, menu: &FlightMenu) -> bool {
        match self {
            Item::Bindings => !ops,
            Item::SaveMission => menu.can_save,
            Item::LoadMission => menu.can_load,
            Item::Restart | Item::ConfirmRestart => menu.can_restart,
            Item::LeaveAircraft => menu.can_leave,
            Item::Rearm => menu.over.as_ref().is_some_and(|o| o.intact),
            Item::SwitchSeat => menu.seat != SeatChoice::None,
            Item::CockpitSize | Item::AutoDetail => s.vr,
            Item::KillCam | Item::MouseFlight => !s.vr,
            Item::Fullscreen | Item::FpsCap | Item::Open(Page::Display) => {
                crate::fullscreen::DISPLAY_OPTIONS && !s.vr
            }
            Item::Vsync => {
                crate::fullscreen::DISPLAY_OPTIONS
                    && !s.vr
                    && !std::env::args().any(|a| a == "--novsync")
            }
            Item::LabelSize => s.player_labels || s.unit_icons,
            Item::PixelSize => crate::palette::pixelized(s),
            Item::RenderScale => !s.vr && !crate::palette::pixelized(s),
            Item::SunMoon => !s.continuous_time,
            Item::HeadTracking => !s.vr && !cfg!(target_arch = "wasm32"),
            Item::TrackingMouse | Item::TrackingLevel | Item::TrackingZoom => {
                s.head_tracking && !s.vr && !cfg!(target_arch = "wasm32")
            }
            Item::Msaa => !crate::WEBGL2 && !crate::palette::pixelized(s),
            Item::Effect(e) if e.pixel_part() => crate::palette::pixelized(s),
            Item::Effect(e) if e.needs(s).is_some() => false,
            Item::Effect(crate::effects::Effect::Scanlines | crate::effects::Effect::Pixelize) => {
                !s.vr
            }
            _ => true,
        }
    }

    /// Left / right change it (the others only take a press).
    fn adjustable(self) -> bool {
        !matches!(
            self,
            Item::Resume
                | Item::SaveMission
                | Item::LoadMission
                | Item::Restart
                | Item::ConfirmRestart
                | Item::Open(_)
                | Item::KeyGuide
                | Item::Bindings
                | Item::LeaveAircraft
                | Item::SwitchSeat
                | Item::EndMission
                | Item::ConfirmEnd
                | Item::Continue
                | Item::Rearm
                | Item::Back
        )
    }
}

/// Screen size (metres) and its distance in front of and height relative to the eye.
const SIZE: Vec2 = Vec2::new(0.42, 0.28);
const POSITION: Vec3 = Vec3::new(0.0, -0.02, -0.52);
/// Canvas size (drawing units) and texels per unit.
const W: usize = 768;
const H: usize = 512;
const SCALE: usize = 2;
/// The panel's edge (inset from the canvas, room for its glow) and its cut corners.
const EDGE: f32 = 5.0;
const CUT: f32 = 22.0;
/// The bottom of the title's tab and how far its right side slants; the header's line steps
/// up this far towards the right, as the footer's.
const HEADER_Y: f32 = 64.0;
const SLANT: f32 = 22.0;
const STEP: f32 = 12.0;
/// The footer's line (its left part), the BACK button below it (x0, y0, x1, y1).
const FOOT_Y: f32 = 448.0;
const BACK: [f32; 4] = [W as f32 - 176.0, 456.0, W as f32 - 30.0, 490.0];
/// The rows of the entries: between these heights, at most this far apart, this far between
/// two; the space above END MISSION.
const TOP: f32 = 86.0;
const BOTTOM: f32 = 420.0;
const MAX_PITCH: f32 = 60.0;
const ROW_GAP: f32 = 5.0;
const END_GAP: f32 = 14.0;
/// Left and right ends of the rows.
const ROW_X: [f32; 2] = [24.0, W as f32 - 24.0];
/// A page with more entries than this shows them in two columns (down the left one, then the
/// right one), this far apart: twice as tall rows, larger text.
const ONE_COLUMN_ROWS: usize = 10;
const COLUMN_GAP: f32 = 16.0;
/// The key guide's area, below its search field.
const GUIDE: [f32; 4] = [24.0, 122.0, W as f32 - 24.0, FOOT_Y - 24.0];
/// The key guide's search field (x0, y0, x1, y1) and its clear button at the right end.
const SEARCH: [f32; 4] = [24.0, 80.0, W as f32 - 24.0, 110.0];
const CLEAR: [f32; 4] = [SEARCH[2] - 32.0, SEARCH[1], SEARCH[2], SEARCH[3]];
/// The search's VR keyboard: its keys' size and spacing, the top of its five rows (at the
/// bottom of the guide, above the footer).
const KEY_W: f32 = 64.0;
const KEY_H: f32 = 34.0;
const KEY_GAP: f32 = 6.0;
const KEYBOARD_TOP: f32 = GUIDE[3] - 5.0 * (KEY_H + KEY_GAP);
/// MISSION OVER: the top of its entries (the results above them).
const OVER_TOP: f32 = 250.0;
/// A VR fingertip touches the screen from this far in front of it to this far behind it
/// (metres; a finger easily passes through the plane).
const TOUCH_FRONT: f32 = 0.05;
const TOUCH_BEHIND: f32 = 0.10;

/// The menu screen's colours (its own palette, `colours`): a ramp from near black to a pale
/// mint, by percent.
pub(crate) mod ink {
    /// The colour `pct` percent up the ramp.
    pub const fn shade(pct: u8) -> u8 {
        1 + (pct as u16 * 99 / 100) as u8
    }
    pub const PANEL: u8 = shade(10);
    pub const TAB: u8 = shade(18);
    pub const ROW: u8 = shade(15);
    /// The rows' frames, the icons' separators.
    pub const FRAME: u8 = shade(34);
    /// The header's and footer's lines, the slanted marks.
    pub const LINE: u8 = shade(50);
    pub const GLOW: u8 = shade(30);
    /// The highlighted row: its fill from top to bottom, its frame's glow.
    pub const LIT_TOP: u8 = shade(56);
    pub const LIT_BOTTOM: u8 = shade(42);
    pub const LIT_GLOW: u8 = shade(46);
    pub const EDGE: u8 = shade(76);
    pub const NOTE: u8 = shade(60);
    pub const TEXT: u8 = shade(88);
    pub const LIT_TEXT: u8 = shade(97);
    pub const OFF: u8 = shade(38);
}

/// The ramp of `ink`: index 0 see-through, 1 to 100 through these colours (8-bit sRGB).
pub(crate) fn colours() -> std::sync::Arc<[u32; 256]> {
    const STOPS: [(f32, [f32; 3]); 8] = [
        (0.0, [2.0, 8.0, 6.0]),
        (0.12, [6.0, 21.0, 15.0]),
        (0.2, [10.0, 34.0, 25.0]),
        (0.35, [20.0, 90.0, 60.0]),
        (0.55, [30.0, 154.0, 90.0]),
        (0.75, [58.0, 230.0, 138.0]),
        (0.9, [116.0, 255.0, 180.0]),
        (1.0, [212.0, 255.0, 232.0]),
    ];
    let mut lut = [0u32; 256];
    for (i, v) in lut.iter_mut().enumerate().skip(1) {
        let t = ((i - 1) as f32 / 99.0).min(1.0);
        let k = STOPS.windows(2).position(|s| t <= s[1].0).unwrap_or(STOPS.len() - 2);
        let ((t0, a), (t1, b)) = (STOPS[k], STOPS[k + 1]);
        let f = (t - t0) / (t1 - t0);
        let [r, g, b] = std::array::from_fn(|c| (a[c] + (b[c] - a[c]) * f).round() as u8);
        *v = u32::from_le_bytes([r, g, b, 255]);
    }
    std::sync::Arc::new(lut)
}

#[derive(Component)]
struct MenuScreen;

fn close_on_exit(
    mut menu: ResMut<FlightMenu>,
    mut time: ResMut<Time<Virtual>>,
    mut block: ResMut<InputBlock>,
    mut dialog: ResMut<crate::input_dialog::InputDialog>,
    sinks: Query<&AudioSink>,
) {
    if menu.bindings {
        dialog.close();
    }
    menu.bindings = false;
    menu.saves = false;
    menu.load_request = false;
    menu.open = false;
    menu.opened_with = None;
    menu.exiting = false;
    menu.over = None;
    menu.over_choice = None;
    time.unpause();
    block.0 = false;
    // The sounds the menu paused play again: the radio's loudspeaker lives on into the next
    // flight (the spoken ATC), and paused it would hold every call until the menu next closed.
    for s in &sinks {
        s.play();
    }
}

/// Opens and closes the menu (Action::Menu), pausing the flight and its sounds.
#[allow(clippy::too_many_arguments)]
fn toggle(
    mut actions: MessageReader<ActionEvent>,
    mut menu: ResMut<FlightMenu>,
    settings: Res<Settings>,
    mut time: ResMut<Time<Virtual>>,
    mut block: ResMut<InputBlock>,
    mut view: ResMut<ViewState>,
    sinks: Query<&AudioSink>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    boss: Res<crate::boss_key::BossKey>,
    mut kneeboard: Option<ResMut<crate::kneeboard::Kneeboard>>,
    hands: Option<Res<Hands>>,
    mut playback: Option<ResMut<crate::recordings::Playback>>,
    combat: Option<Res<crate::combat::Combat>>,
    crash: Res<crate::own_crash::OwnCrash>,
) {
    // The right hand's menu button in VR, as Esc (the left hand's recentres the view).
    let vr_menu = settings.vr
        && hands.is_some_and(|h| h.hands[1].just_pressed(crate::cockpit3d::BUTTON_MENU));
    // Not behind the boss screen (closing the menu would resume the flight it paused).
    let presses = actions.read().filter(|a| a.0 == Action::Menu).count() + vr_menu as usize;
    let pressed = presses % 2 == 1 && !boss.showing();
    // The bindings dialog takes Esc (it cancels a capture) and every other key: only its DONE
    // closes it. The list of saves takes Esc as BACK.
    if menu.overlay() {
        return;
    }
    if menu.open_on_start {
        menu.open_on_start = false;
        let pause = campaign.is_none();
        set_open(&mut menu, true, pause, &settings, &mut time, &mut block, &sinks);
    }
    if std::mem::take(&mut menu.open_options) {
        let pause = campaign.is_none();
        set_open(&mut menu, true, pause, &settings, &mut time, &mut block, &sinks);
        go_to(&mut menu, Page::Options);
        menu.options_only = true;
    }
    // In a campaign sortie the main page has LEAVE AIRCRAFT.
    menu.home = match campaign.as_deref().map(|c| c.phase) {
        Some(crate::campaign::Phase::Sortie) => Page::Sortie,
        Some(crate::campaign::Phase::Crew { .. }) => Page::Crew,
        _ if playback.is_some() => Page::Playback,
        _ => Page::Main,
    };
    // The mission is over: MISSION OVER comes up (over any page) and stays until a choice.
    if menu.over.is_some() && !menu.exiting {
        if !(menu.open && menu.page == Page::Over) {
            let pause = campaign.is_none();
            set_open(&mut menu, true, pause, &settings, &mut time, &mut block, &sinks);
            menu.guide = false;
            menu.options_only = false;
            go_to(&mut menu, Page::Over);
            menu.cursor = 0;
            // (The aircraft lost, the view stays outside the wreck: `at_head` in VR.)
            if view.view != View::Cockpit && menu.over.as_ref().is_some_and(|o| o.intact) {
                view.view = View::Cockpit;
            }
        }
        return;
    }
    if menu.open && menu.page == Page::Over && !menu.exiting {
        // Gone without a choice here (the campaign moved on).
        let pause = campaign.is_none();
        set_open(&mut menu, false, pause, &settings, &mut time, &mut block, &sinks);
        return;
    }
    // Esc in the key guide clears its search, else goes back to the entries; on a page it goes
    // to the page before.
    if pressed && menu.open && menu.guide {
        if menu.search.is_empty() {
            menu.guide = false;
        } else {
            clear_search(&mut menu);
        }
        menu.focused = false;
    } else if pressed
        && menu.open
        && !menu.exiting
        && let Some(parent) = menu.page.back(menu.options_only, menu.home)
    {
        go_to(&mut menu, parent);
    } else if pressed
        && !menu.open
        && let Some(kb) = kneeboard.as_mut().filter(|kb| kb.overlay_shown())
    {
        // Esc puts the kneeboard shown over the view away first; the next one opens the menu.
        kb.close_overlay();
    } else if pressed
        && !menu.open
        && let Some(p) = playback.as_mut().filter(|p| p.hidden)
    {
        // A recording's: Esc brings its bar back first.
        p.hidden = false;
    } else if pressed && !menu.exiting {
        let open = !menu.open;
        let pause = campaign.is_none();
        set_open(&mut menu, open, pause, &settings, &mut time, &mut block, &sinks);
        // (The aircraft lost, the view stays outside: `at_head` in VR.)
        let lost = crash.wrecked() || combat.is_some_and(|c| c.observing);
        if menu.open && view.view != View::Cockpit && playback.is_none() && !lost {
            view.view = View::Cockpit;
        }
    }
}

fn set_open(
    menu: &mut FlightMenu,
    open: bool,
    pause: bool,
    settings: &Settings,
    time: &mut Time<Virtual>,
    block: &mut InputBlock,
    sinks: &Query<&AudioSink>,
) {
    if menu.open == open {
        return;
    }
    menu.open = open;
    menu.guide = false;
    block.0 = open;
    if open {
        menu.page = menu.home;
        menu.options_only = false;
        menu.cursor = 0;
        menu.save_note = None;
        menu.mouse_armed = false;
        menu.opened_with = Some(settings.clone());
        if pause {
            time.pause();
            for s in sinks {
                s.pause();
            }
        }
    } else {
        time.unpause();
        if pause {
            for s in sinks {
                s.play();
            }
        }
        save_options(menu, settings);
    }
}

/// The options changed since the menu opened: saved to the preferences.
pub(crate) fn save_options(menu: &mut FlightMenu, s: &Settings) {
    use crate::prefs::Prefs;
    if menu.opened_with.take().is_some_and(|before| Prefs::options(&before) != Prefs::options(s)) {
        Prefs::save_options(s);
    }
}

/// Shows a page, the first entry after BACK highlighted (on the way back the entry that opened
/// the page).
fn go_to(menu: &mut FlightMenu, page: Page) {
    let from = menu.page;
    let items = page.items();
    menu.cursor = items
        .iter()
        .position(|&i| i == Item::Open(from))
        .or_else(|| items.iter().position(|&i| i != Item::Back))
        .unwrap_or(0);
    menu.page = page;
}

/// The menu screen: in VR in front of the pilot in the cockpit (spawned again when the cockpit
/// is rebuilt, e.g. after switching its style), on the desktop a 2D overlay.
fn spawn_screen(
    mut commands: Commands,
    roots: Query<Entity, With<CockpitRoot>>,
    screens: Query<(), With<MenuScreen>>,
    settings: Res<Settings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    playback: Option<Res<crate::recordings::Playback>>,
) {
    // (A recording plays without a cockpit, on the desktop.)
    let root = roots.single().ok();
    if !screens.is_empty() || (root.is_none() && (playback.is_none() || settings.vr)) {
        return;
    }
    // See-through past the cut corners.
    let mut tex = CanvasTexture::new(Canvas::scaled(W, H, SCALE), &mut images, true);
    tex.colours = Some(colours());
    if let Some(mut img) = images.get_mut(&tex.image) {
        img.sampler = bevy::image::ImageSampler::linear();
    }
    if !settings.vr {
        // On the desktop a flat overlay in the middle of the window: in front of the eye it
        // would be cut by the camera's near plane.
        let image = ImageNode::new(tex.image.clone());
        let overlay = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                GlobalZIndex(10),
                DespawnOnExit(AppState::Flight),
            ))
            .id();
        let screen = commands
            .spawn((
                MenuScreen,
                tex,
                image,
                Node { height: vh(70), aspect_ratio: Some(W as f32 / H as f32), ..default() },
                RelativeCursorPosition::default(),
                Visibility::Hidden,
            ))
            .id();
        commands.entity(overlay).add_child(screen);
        return;
    }
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(tex.image.clone()),
        alpha_mode: AlphaMode::Mask(0.5),
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let Some(root) = root else { return };
    // Only if the cockpit still stands when the commands apply (it can be rebuilt the frame
    // this runs, e.g. when a campaign mission starts), or the screen would be left without one.
    let screen = (
        MenuScreen,
        tex,
        Mesh3d(meshes.add(Rectangle::new(SIZE.x, SIZE.y))),
        MeshMaterial3d(material),
        Transform::from_translation(POSITION),
        Visibility::Hidden,
        NotShadowCaster,
    );
    commands.entity(root).queue_silenced(move |mut root: EntityWorldMut| {
        root.with_child(screen);
    });
}

/// VR outside the cockpit views (the cockpit, and the screen in it, is hidden there): the menu
/// screen hangs in front of the head instead.
fn at_head(settings: &Settings, view: &ViewState) -> bool {
    settings.vr
        && !matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear)
}

/// VR: the menu screen goes with the head outside the cockpit views (under the parachute after
/// an ejection the view stays on the pilot, and MISSION OVER must still be seen and chosen) and
/// back into the cockpit in them.
fn anchor_screen(
    mut commands: Commands,
    settings: Res<Settings>,
    view: Res<ViewState>,
    screens: Query<(Entity, &ChildOf), With<MenuScreen>>,
    roots: Query<Entity, With<CockpitRoot>>,
    heads: Query<Entity, With<crate::camera::HeadAnchor>>,
) {
    if !settings.vr {
        return;
    }
    let Ok((screen, parent)) = screens.single() else { return };
    let wanted = if at_head(&settings, &view) { heads.single() } else { roots.single() };
    if let Ok(wanted) = wanted
        && parent.parent() != wanted
    {
        commands.entity(wanted).add_child(screen);
    }
}

/// Canvas pixel of a point in the screen's local frame (None off the screen).
fn to_canvas(local: Vec3) -> Option<Vec2> {
    let u = local.x / SIZE.x + 0.5;
    let v = 0.5 - local.y / SIZE.y;
    ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v))
        .then(|| Vec2::new(u * W as f32, v * H as f32))
}

/// Where the entries of a page are (x0, y0, x1, y1): BACK the footer's button, the others in
/// rows as tall as fit (up to `MAX_PITCH` apart), in two columns on a long page
/// (`ONE_COLUMN_ROWS`), END MISSION set apart.
fn item_rects(page: Page) -> Vec<[f32; 4]> {
    let items = page.items();
    let entries = items.iter().filter(|&&i| i != Item::Back).count().max(1);
    let columns = if entries > ONE_COLUMN_ROWS { 2 } else { 1 };
    let per_column = entries.div_ceil(columns);
    let gap = if items.contains(&Item::EndMission) { END_GAP } else { 0.0 };
    let top = if page == Page::Over { OVER_TOP } else { TOP };
    let pitch = ((BOTTOM - top - gap) / per_column as f32).min(MAX_PITCH);
    let width = (ROW_X[1] - ROW_X[0] - COLUMN_GAP * (columns - 1) as f32) / columns as f32;
    let (mut y, mut n) = (top, 0);
    items
        .iter()
        .map(|item| match item {
            Item::Back => BACK,
            _ => {
                if n > 0 && n % per_column == 0 {
                    y = top;
                }
                let x0 = ROW_X[0] + (n / per_column) as f32 * (width + COLUMN_GAP);
                n += 1;
                if *item == Item::EndMission {
                    y += END_GAP;
                }
                y += pitch;
                [x0, y - pitch, x0 + width, y - ROW_GAP]
            }
        })
        .collect()
}

/// What a press on an entry does to its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    /// The entry as a whole (toggles, pages, actions): the value goes up if it has steps.
    Entry,
    /// The `<` chevron of a stepped value: one step down.
    Down,
    /// The `>` chevron of a stepped value: one step up.
    Up,
    /// A stepped value's row away from its chevrons: only selects the row.
    Away,
}

/// Where the text of a row's value is: right-aligned, this far from the row's right end.
const VALUE_INSET: f32 = 18.0;
/// How far a chevron's zone reaches around its glyph.
const CHEVRON_PAD: f32 = 16.0;

/// The size of the text of a row `h` tall.
fn row_text_size(h: f32) -> f32 {
    (h * 0.6).min(20.0)
}

/// The zones of the `<` and `>` chevrons of a stepped value (`< 3 PX >`) in the row `r`: each
/// chevron's glyph and a margin around it, the row's full height.
fn chevron_zones(value: &str, [x0, y0, x1, y1]: [f32; 4]) -> Option<([f32; 4], [f32; 4])> {
    if !value.starts_with('<') || !value.ends_with('>') {
        return None;
    }
    let size = row_text_size(y1 - y0);
    let (end, glyph) = (x1 - VALUE_INSET, stroke_width("<", size));
    let start = end - stroke_width(value, size);
    let left = [(start - CHEVRON_PAD).max(x0), y0, start + glyph + CHEVRON_PAD, y1];
    let right = [end - glyph - CHEVRON_PAD, y0, (end + CHEVRON_PAD).min(x1), y1];
    Some((left, right))
}

/// Entry of a page under a canvas pixel, and what a press there does: a stepped value (`< 3
/// PX >`) changes only on its chevrons, the other entries as a whole.
fn item_at(p: Vec2, page: Page, s: &Settings) -> Option<(usize, Press)> {
    let items = page.items();
    let rects = item_rects(page);
    let i = rects.iter().position(|&r| inside(p, r))?;
    let press = match chevron_zones(&items[i].value(s), rects[i]) {
        Some((down, _)) if inside(p, down) => Press::Down,
        Some((_, up)) if inside(p, up) => Press::Up,
        Some(_) => Press::Away,
        None => Press::Entry,
    };
    Some((i, press))
}

/// The key guide's area, above the VR keyboard while it is open.
fn guide_area(keyboard: bool) -> [f32; 4] {
    if keyboard { [GUIDE[0], GUIDE[1], GUIDE[2], KEYBOARD_TOP - 12.0] } else { GUIDE }
}

/// Whether a canvas pixel is in a rectangle (x0, y0, x1, y1).
fn inside(p: Vec2, [x0, y0, x1, y1]: [f32; 4]) -> bool {
    (x0..x1).contains(&p.x) && (y0..y1).contains(&p.y)
}

/// A key of the search's VR keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VKey {
    Char(char),
    Space,
    Delete,
    Clear,
    Done,
}

impl VKey {
    fn label(self) -> String {
        match self {
            VKey::Char(c) => c.to_string(),
            VKey::Space => ts!("fm-key-space").into(),
            VKey::Delete => ts!("fm-key-delete").into(),
            VKey::Clear => ts!("fm-key-clear").into(),
            VKey::Done => ts!("fm-key-done").into(),
        }
    }
}

/// The VR keyboard's keys and their rectangles: the main menu's character rows (staggered as
/// a keyboard's), then SPACE, DEL, CLEAR and DONE.
fn keyboard_keys() -> Vec<(VKey, [f32; 4])> {
    const STAGGER: f32 = 10.0;
    let unit = KEY_W + KEY_GAP;
    let rows = crate::text_entry::ROWS;
    let x0 = (W as f32 - (10.0 * unit - KEY_GAP) - STAGGER * (rows.len() - 1) as f32) / 2.0;
    let mut keys = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        let y = KEYBOARD_TOP + r as f32 * (KEY_H + KEY_GAP);
        for (i, ch) in row.chars().enumerate() {
            let x = x0 + r as f32 * STAGGER + i as f32 * unit;
            keys.push((VKey::Char(ch), [x, y, x + KEY_W, y + KEY_H]));
        }
    }
    let y = KEYBOARD_TOP + rows.len() as f32 * (KEY_H + KEY_GAP);
    let mut x = x0;
    for (key, units) in
        [(VKey::Space, 3.0), (VKey::Delete, 2.0), (VKey::Clear, 2.0), (VKey::Done, 3.0)]
    {
        keys.push((key, [x, y, x + units * unit - KEY_GAP, y + KEY_H]));
        x += units * unit;
    }
    keys
}

/// What of the key guide is at a canvas pixel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Spot {
    /// The search field's clear button (while there is text).
    Clear,
    Field,
    Key(VKey),
    /// Between the keys of the open keyboard.
    Keyboard,
    List,
}

fn spot_at(p: Vec2, empty: bool, keyboard: bool) -> Spot {
    if !empty && inside(p, CLEAR) {
        Spot::Clear
    } else if inside(p, SEARCH) {
        Spot::Field
    } else if keyboard && p.y >= KEYBOARD_TOP - KEY_GAP {
        keyboard_keys()
            .into_iter()
            .find(|(_, r)| inside(p, *r))
            .map_or(Spot::Keyboard, |(key, _)| Spot::Key(key))
    } else {
        Spot::List
    }
}

fn clear_search(menu: &mut FlightMenu) {
    menu.search.clear();
    menu.guide_scroll = 0.0;
}

/// Adds a character to the search, back at the top of the list (not past its longest).
fn push_search(menu: &mut FlightMenu, ch: char) {
    menu.focused = true;
    if menu.search.chars().count() < crate::key_guide::SEARCH_MAX {
        menu.search.push(ch);
        menu.guide_scroll = 0.0;
    }
}

/// Deletes the search's last character, back at the top of the list.
fn pop_search(menu: &mut FlightMenu) {
    if menu.search.pop().is_some() {
        menu.guide_scroll = 0.0;
    }
}

/// A VR keyboard key pressed.
fn press_key(menu: &mut FlightMenu, key: VKey) {
    match key {
        VKey::Char(ch) => push_search(menu, ch),
        VKey::Space => push_search(menu, ' '),
        VKey::Delete => pop_search(menu),
        VKey::Clear => clear_search(menu),
        VKey::Done => menu.keyboard = false,
    }
}

/// The keys typed in the key guide go into its search (Backspace deletes; the characters the
/// stroke font draws only, not with Alt or Ctrl, which make the menu's shortcuts, but with
/// AltGr, which types characters).
fn type_search(
    mut menu: ResMut<FlightMenu>,
    mut events: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    logical: Res<ButtonInput<Key>>,
) {
    if !menu.open || !menu.guide || menu.overlay() {
        events.clear();
        return;
    }
    let mods = [KeyCode::AltLeft, KeyCode::AltRight, KeyCode::ControlLeft, KeyCode::ControlRight];
    let shortcut = keys.any_pressed(mods) && !logical.pressed(Key::AltGraph);
    for e in events.read().filter(|e| e.state == ButtonState::Pressed) {
        if e.logical_key == Key::Backspace {
            pop_search(&mut menu);
        } else if !shortcut && let Some(t) = &e.text {
            for ch in t.chars().filter(|&ch| stroke_has(capital(ch))) {
                push_search(&mut menu, ch);
            }
        }
    }
}

/// The key guide scrolls: arrow keys (held), PgUp / PgDn, the mouse wheel, the gamepad d-pad,
/// a VR thumbstick.
fn scroll_guide(
    mut menu: ResMut<FlightMenu>,
    keys: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    gamepads: Query<&Gamepad, Without<crate::hotas::Joystick>>,
    hands: Res<Hands>,
    time: Res<Time<Real>>,
) {
    if !menu.open || !menu.guide {
        return;
    }
    let held =
        |k: KeyCode, b: GamepadButton| keys.pressed(k) || gamepads.iter().any(|g| g.pressed(b));
    let mut speed = held(KeyCode::ArrowDown, GamepadButton::DPadDown) as i8 as f32
        - held(KeyCode::ArrowUp, GamepadButton::DPadUp) as i8 as f32;
    for hand in hands.hands.iter().filter(|h| h.active && h.thumb.y.abs() > 0.15) {
        speed -= hand.thumb.y;
    }
    let area = guide_area(menu.keyboard);
    let page = area[3] - area[1] - 40.0;
    let mut d = speed * crate::key_guide::SCROLL_SPEED * time.delta_secs()
        - crate::key_guide::wheel_notches(&wheel) * crate::key_guide::WHEEL_STEP;
    if keys.just_pressed(KeyCode::PageDown) {
        d += page;
    }
    if keys.just_pressed(KeyCode::PageUp) {
        d -= page;
    }
    if d != 0.0 {
        // Kept within the list when it is drawn.
        menu.guide_scroll = (menu.guide_scroll + d).max(0.0);
    }
}

/// Keyboard, gamepad, VR thumbsticks and buttons, VR fingertips and the mouse.
#[allow(clippy::too_many_arguments)]
fn navigate(
    mut menu: ResMut<FlightMenu>,
    mut settings: ResMut<Settings>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad, Without<crate::hotas::Joystick>>,
    mut hands: ResMut<Hands>,
    (windows, mirror, view): (
        Query<&Window, With<bevy::window::PrimaryWindow>>,
        Res<crate::camera::MirrorRay>,
        Res<ViewState>,
    ),
    cams: Query<(&Camera, &GlobalTransform), With<EyeCamera>>,
    screen: Query<(&GlobalTransform, &Transform), With<MenuScreen>>,
    overlay: Query<&RelativeCursorPosition, With<MenuScreen>>,
    mut time: ResMut<Time<Virtual>>,
    mut block: ResMut<InputBlock>,
    mut actions: MessageWriter<ActionEvent>,
    sinks: Query<&AudioSink>,
    mut campaign: Option<ResMut<crate::campaign::ActiveCampaign>>,
    (mut dialog, mut next): (ResMut<crate::input_dialog::InputDialog>, ResMut<NextState<AppState>>),
) {
    if !menu.open || menu.exiting || menu.overlay() {
        return;
    }
    let ops = campaign.as_deref().is_some_and(|c| c.screen_open());
    let pause = campaign.is_none();
    if !mouse.pressed(MouseButton::Left) {
        menu.mouse_armed = true;
    }
    let click = menu.mouse_armed && mouse.just_pressed(MouseButton::Left);
    let items = menu.page.items();
    let n = items.len();
    let mut step = 0i32;
    let mut adjust = 0i32;
    let mut select = false;
    let pad = |b: GamepadButton| gamepads.iter().any(|g| g.just_pressed(b));
    if keys.just_pressed(KeyCode::ArrowUp) || pad(GamepadButton::DPadUp) {
        step -= 1;
    }
    if keys.just_pressed(KeyCode::ArrowDown) || pad(GamepadButton::DPadDown) {
        step += 1;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) || pad(GamepadButton::DPadLeft) {
        adjust -= 1;
    }
    if keys.just_pressed(KeyCode::ArrowRight) || pad(GamepadButton::DPadRight) {
        adjust += 1;
    }
    if (keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space])
        && !crate::fullscreen::alt_enter(&keys))
        || pad(GamepadButton::South)
    {
        select = true;
    }
    let back = pad(GamepadButton::East);
    // In VR outside the cockpit (under the parachute, observing) the screen hangs in front of
    // the head (`anchor_screen`): the controllers work there although they fly nothing, and
    // their fingertips (cockpit frame) touch nothing, the trigger presses.
    let at_head = at_head(&settings, &view);
    let usable = |h: &&crate::cockpit3d::Hand| h.active || at_head;
    for hand in hands.hands.iter().filter(usable) {
        if hand.just_pressed(BUTTON_STICK_UP) {
            step -= 1;
        }
        if hand.just_pressed(BUTTON_STICK_DOWN) {
            step += 1;
        }
        if hand.just_pressed(BUTTON_STICK_LEFT) {
            adjust -= 1;
        }
        if hand.just_pressed(BUTTON_STICK_RIGHT) {
            adjust += 1;
        }
        if hand.just_pressed(BUTTON_PRIMARY) {
            select = true;
        }
    }
    // Desktop overlay: the canvas pixel under the cursor (normalized: -0.5 .. 0.5 from its
    // centre).
    let pointer = overlay
        .single()
        .ok()
        .filter(|rel| rel.cursor_over())
        .and_then(|rel| rel.normalized)
        .map(|n| Vec2::new((n.x + 0.5) * W as f32, (n.y + 0.5) * H as f32));
    // The key guide: anything that presses an entry goes back to the entries, except on the
    // search: the keyboard types into it (Enter and Space stay there), a click or a fingertip
    // and the trigger on its X clear it, on the field open the VR keyboard, on a key of that
    // press it.
    if menu.guide {
        let (empty, keyboard) = (menu.search.is_empty(), menu.keyboard);
        let mut hover = pointer.map(|p| spot_at(p, empty, keyboard));
        // A click off the overlay goes back too.
        let mut pressed = click.then(|| hover.unwrap_or(Spot::List));
        let mut trigger_away = false;
        if at_head {
            trigger_away = hands.hands.iter().any(|h| h.trigger_pulled());
        } else if let Ok((_, screen_tf)) = screen.single() {
            // Fingertips are in the cockpit frame, the screen's parent.
            let local_from_cockpit = screen_tf.compute_affine().inverse();
            for hand in hands.hands.iter_mut().filter(|h| h.active) {
                let l = local_from_cockpit.transform_point3(hand.finger);
                let spot = (l.z < TOUCH_FRONT && l.z > -TOUCH_BEHIND)
                    .then(|| to_canvas(l))
                    .flatten()
                    .map(|p| spot_at(p, empty, keyboard));
                if let Some(spot) = spot {
                    let control = matches!(spot, Spot::Clear | Spot::Field | Spot::Key(_));
                    if control && menu.hover != Some(spot) {
                        hand.haptic = hand.haptic.max(0.1);
                    }
                    hover = hover.or(Some(spot));
                }
                if hand.trigger_pulled() {
                    match spot {
                        Some(spot) => {
                            hand.haptic = hand.haptic.max(0.6);
                            pressed = Some(spot);
                        }
                        None => trigger_away = true,
                    }
                }
            }
        }
        menu.hover = hover;
        let primary = pad(GamepadButton::South)
            || hands.hands.iter().any(|h| usable(&h) && h.just_pressed(BUTTON_PRIMARY));
        match pressed {
            Some(Spot::Clear) => clear_search(&mut menu),
            Some(Spot::Field) => {
                menu.focused = true;
                menu.keyboard |= settings.vr;
            }
            Some(Spot::Key(key)) => press_key(&mut menu, key),
            Some(Spot::Keyboard) => {}
            Some(Spot::List) => menu.guide = false,
            None if primary || back || trigger_away => menu.guide = false,
            None => {}
        }
        return;
    }
    if step != 0 {
        menu.cursor = (menu.cursor as i32 + step).rem_euclid(n as i32) as usize;
    }

    // Pointing: the mouse hovers and clicks, a fingertip touches and the trigger presses.
    let mut clicked: Option<(usize, Press)> = None;
    menu.pointed = None;
    if let Some(hit) = pointer.and_then(|p| item_at(p, menu.page, &settings)) {
        menu.cursor = hit.0;
        menu.pointed = Some(hit.1);
        if click {
            clicked = Some(hit);
        }
    }
    if let Ok((screen_gtf, screen_tf)) = screen.single() {
        let inv = screen_gtf.affine().inverse();
        if let Some(ray) =
            crate::camera::cursor_ray(windows.single().ok(), cams.single().ok(), &mirror)
        {
            let o = inv.transform_point3(ray.origin);
            let d = inv.transform_vector3(*ray.direction);
            if d.z.abs() > 1e-6 {
                let t = -o.z / d.z;
                if let Some(hit) = (t > 0.0)
                    .then(|| to_canvas(o + d * t))
                    .flatten()
                    .and_then(|p| item_at(p, menu.page, &settings))
                {
                    menu.cursor = hit.0;
                    menu.pointed = Some(hit.1);
                    if click {
                        clicked = Some(hit);
                    }
                }
            }
        }
        // Fingertips are in the cockpit frame, the screen's parent.
        let local_from_cockpit = screen_tf.compute_affine().inverse();
        for hand in hands.hands.iter_mut().filter(|h| h.active && !at_head) {
            let l = local_from_cockpit.transform_point3(hand.finger);
            let hit = (l.z < TOUCH_FRONT && l.z > -TOUCH_BEHIND)
                .then(|| to_canvas(l))
                .flatten()
                .and_then(|p| item_at(p, menu.page, &settings));
            if let Some(hit) = hit {
                if menu.cursor != hit.0 {
                    hand.haptic = hand.haptic.max(0.1);
                }
                menu.cursor = hit.0;
                menu.pointed = Some(hit.1);
            }
            // Away from the screen, not while the finger is on a cockpit control (the MENU
            // button that opens and closes the menu).
            if hand.trigger_pulled() && (hit.is_some() || !hand.touching) {
                hand.haptic = hand.haptic.max(0.6);
                match hit {
                    Some(hit) => clicked = Some(hit),
                    None => select = true,
                }
            }
        }
    }
    if at_head && hands.hands.iter().any(|h| h.trigger_pulled()) {
        select = true;
    }

    let (index, press) = match clicked {
        Some(hit) => (hit.0, Some(hit.1)),
        None => (menu.cursor, None),
    };
    let item = items[index.min(n - 1)];
    if !item.enabled(&settings, ops, &menu) || !(select || clicked.is_some() || adjust != 0) {
        // B / the gamepad's East button: back a page, or close the menu (not MISSION OVER).
        if back && menu.page != Page::Over {
            match menu.page.back(menu.options_only, menu.home) {
                Some(parent) => go_to(&mut menu, parent),
                None => set_open(&mut menu, false, pause, &settings, &mut time, &mut block, &sinks),
            }
        }
        return;
    }
    // Left / right only change values; they don't press the other entries.
    if adjust != 0 && clicked.is_none() && !select && !item.adjustable() {
        return;
    }
    // A stepped value's row clicked away from its chevrons only selects it.
    if press == Some(Press::Away) {
        return;
    }
    // Values step left or right: the arrows, the chevron clicked, else up.
    let dir = if adjust != 0 {
        adjust.signum()
    } else if press == Some(Press::Down) {
        -1
    } else {
        1
    } as f32;
    let mut close = false;
    let s = &mut *settings;
    match item {
        Item::Shaders => s.modern_shading = !s.modern_shading,
        Item::Msaa => s.msaa = !s.msaa,
        Item::Shadows => s.shadows = !s.shadows,
        Item::Lighting => s.local_lights = !s.local_lights,
        Item::AutoDetail => s.vr_auto_detail = !s.vr_auto_detail,
        Item::SceneryDistance | Item::CityLightDistance => {
            let distance = if item == Item::SceneryDistance {
                &mut s.scenery_distance
            } else {
                &mut s.city_light_distance
            };
            let range = crate::settings::SCENERY_DISTANCE_RANGE;
            *distance = ((*distance / 1000.0).round() * 1000.0 + dir * 1000.0)
                .clamp(*range.start(), *range.end());
        }
        Item::RenderScale => {
            let step = crate::settings::RENDER_SCALE_STEP;
            s.render_scale = crate::settings::render_scale(s.render_scale + dir * step);
        }
        Item::Clouds => {
            let all = crate::weather::CloudQuality::ALL;
            let i = all.iter().position(|&q| q == s.cloud_quality).unwrap_or(0) as isize;
            s.cloud_quality = all[(i + dir as isize).rem_euclid(all.len() as isize) as usize];
        }
        Item::TimeOfDay => s.continuous_time = !s.continuous_time,
        Item::Fullscreen => s.fullscreen = !s.fullscreen,
        Item::Vsync => s.vsync = !s.vsync,
        Item::FpsCap => {
            let caps = crate::settings::FPS_CAPS;
            let i = caps.iter().position(|&c| c == s.fps_cap).unwrap_or(0) as isize;
            s.fps_cap = caps[(i + dir as isize).rem_euclid(caps.len() as isize) as usize];
        }
        Item::SunMoon => s.sun_moon = !s.sun_moon,
        Item::Hud => s.classic_hud = !s.classic_hud,
        Item::Avionics => s.classic_avionics = !s.classic_avionics,
        Item::AutoTrim => s.auto_trim = !s.auto_trim,
        Item::KeepTimeAccel => s.keep_time_accel = !s.keep_time_accel,
        Item::Language => {
            let all = Language::ALL;
            let i = all.iter().position(|&l| l == s.language).unwrap_or(0) as isize;
            s.language = all[(i + dir as isize).rem_euclid(all.len() as isize) as usize];
            stealth_i18n::set_language(s.language);
        }
        Item::Tooltips => s.tooltips = !s.tooltips,
        Item::KillCam => s.kill_cam = !s.kill_cam,
        Item::Atc => s.atc = !s.atc,
        Item::PlayerLabels => s.player_labels = !s.player_labels,
        Item::UnitIcons => s.unit_icons = !s.unit_icons,
        Item::Effect(e) => e.toggle(&mut s.effects),
        Item::LowPass => s.engine_low_pass = !s.engine_low_pass,
        Item::RwrTones => s.rwr_tones = s.rwr_tones.step(dir as i32),
        Item::Ducking => {
            s.radio_ducking = ((s.radio_ducking * 10.0).round() + dir).clamp(0.0, 10.0) / 10.0;
        }
        Item::HeadTracking => s.head_tracking = !s.head_tracking,
        Item::MouseFlight => s.mouse_flight_mode = s.mouse_flight_mode.other(),
        Item::TrackingMouse => s.tracking_mouse_look = !s.tracking_mouse_look,
        Item::TrackingLevel => s.tracking_level_view = !s.tracking_level_view,
        Item::TrackingZoom => s.tracking_zoom = !s.tracking_zoom,
        Item::Bindings => {
            menu.bindings = true;
            dialog.open = true;
        }
        Item::SeatHeight => {
            s.seat_height = ((s.seat_height * 100.0).round() + dir)
                .clamp(SEAT_HEIGHT_RANGE.start() * 100.0, SEAT_HEIGHT_RANGE.end() * 100.0)
                / 100.0;
        }
        Item::CockpitSize => {
            s.vr_cockpit_scale = (s.vr_cockpit_scale + 0.05 * dir)
                .clamp(*VR_COCKPIT_SCALE_RANGE.start(), *VR_COCKPIT_SCALE_RANGE.end());
        }
        Item::PixelSize => {
            let blocks = crate::effects::PIXEL_BLOCKS;
            s.effects.pixel_block = s
                .effects
                .pixel_block
                .saturating_add_signed(dir as i32)
                .clamp(*blocks.start(), *blocks.end());
        }
        Item::LabelSize => {
            s.player_label_size = (s.player_label_size + 0.1 * dir)
                .clamp(*PLAYER_LABEL_SIZE_RANGE.start(), *PLAYER_LABEL_SIZE_RANGE.end());
        }
        Item::Volume(v) => {
            let v = v.get(s);
            *v = ((*v * 10.0).round() + dir).clamp(0.0, 10.0) / 10.0;
        }
        Item::Open(page) => go_to(&mut menu, page),
        Item::Back => match menu.page.back(menu.options_only, menu.home) {
            Some(parent) => go_to(&mut menu, parent),
            None => close = true,
        },
        Item::KeyGuide => {
            menu.guide = true;
            menu.focused = false;
            menu.keyboard = false;
            clear_search(&mut menu);
        }
        Item::Resume => close = true,
        Item::SaveMission => menu.save_request = true,
        Item::LoadMission => menu.load_request = true,
        Item::Restart => go_to(&mut menu, Page::ConfirmRestart),
        // Stays open (paused) until the flight is set up again.
        Item::ConfirmRestart => menu.restart_request = true,
        // MISSION OVER: a single mission ends at once (EXITING...), a campaign's sortie goes
        // to its debrief; the others are the flight's or the campaign's to carry out.
        Item::EndMission if menu.page == Page::Over => {
            menu.over = None;
            if pause {
                menu.exiting = true;
                save_options(&mut menu, s);
            } else {
                menu.over_choice = Some(OverChoice::End);
                close = true;
            }
        }
        Item::Continue | Item::Rearm => {
            menu.over = None;
            menu.over_choice =
                Some(if item == Item::Rearm { OverChoice::Rearm } else { OverChoice::Continue });
            close = true;
        }
        // On the campaign's board: its SAVE & EXIT or DISCONNECT, asking first.
        Item::EndMission if let Some(c) = campaign.as_mut().filter(|c| c.on_board()) => {
            c.ask_exit();
            close = true;
        }
        // A campaign sortie ends (asked first); the flight goes on with the campaign's board.
        Item::EndMission if menu.page == Page::Sortie => go_to(&mut menu, Page::ConfirmEnd),
        Item::EndMission | Item::ConfirmEnd if !pause => {
            actions.write(ActionEvent(Action::Quit));
            close = true;
        }
        // The other seat (in a campaign the server's say), or up from another's console.
        Item::SwitchSeat => {
            use stealth_sim::crew::{CrewCmd, Seat};
            let cmd = match menu.seat {
                SeatChoice::ToGunner => Some(CrewCmd::Seat(Seat::Gunner)),
                SeatChoice::ToPilot => Some(CrewCmd::Seat(Seat::Pilot)),
                SeatChoice::LeaveGunner => Some(CrewCmd::Leave),
                SeatChoice::None => None,
            };
            match campaign.as_mut() {
                Some(c) => c.actions.extend(cmd.map(crate::campaign::Action::Crew)),
                None => menu.seat_request = cmd.is_some(),
            }
            close = true;
        }
        // The AI flies on in his aircraft; he is back on the board.
        Item::LeaveAircraft => {
            if let Some(c) = campaign.as_mut() {
                c.actions.push(crate::campaign::Action::LeaveAircraft);
            }
            close = true;
        }
        // A recording's playback ends: back to the list of them.
        Item::EndMission if menu.page == Page::Playback => {
            menu.exiting = true;
            save_options(&mut menu, s);
            next.set(AppState::Menu);
        }
        Item::EndMission | Item::ConfirmEnd => {
            // Stays open (paused and silent) showing EXITING... until the flight ends.
            menu.exiting = true;
            save_options(&mut menu, s);
            actions.write(ActionEvent(Action::Quit));
        }
    }
    if close {
        set_open(&mut menu, false, pause, &settings, &mut time, &mut block, &sinks);
    }
}

/// The camera (desktop) or the VR panel carrying the egui context of the bindings dialog and of
/// the list of saves.
#[derive(Component, Clone)]
struct DialogOverlay;

/// Puts up the egui context while the bindings dialog or the list of saves is open (as the
/// campaign's Ops screen does, `campaign::ops::overlay`); their DONE and BACK go back to the
/// menu.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn dialog_overlay(
    mut commands: Commands,
    mut menu: ResMut<FlightMenu>,
    dialog: Res<crate::input_dialog::InputDialog>,
    tagged: Query<Entity, With<DialogOverlay>>,
    mut cams: Query<&mut Msaa, With<DialogOverlay>>,
    (eye, presenter): (
        Query<&Msaa, (With<EyeCamera>, Without<DialogOverlay>)>,
        Query<&Msaa, (With<crate::render_scale::Presenter>, Without<DialogOverlay>)>,
    ),
    settings: Res<Settings>,
    root: Option<Res<crate::camera::XrRoot>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if menu.bindings && !dialog.open {
        menu.bindings = false;
    }
    let want = menu.open && menu.overlay();
    // The overlay draws into the 3D view's picture (or the scaled view's presenter's) only with
    // the same anti-aliasing.
    let msaa = crate::render_scale::overlay_msaa(presenter.iter().next(), eye.iter().next());
    for mut m in &mut cams {
        if *m != msaa {
            *m = msaa;
        }
    }
    if want == !tagged.is_empty() {
        return;
    }
    if !want {
        for e in &tagged {
            commands.entity(e).try_despawn();
        }
        #[cfg(feature = "xr")]
        commands.remove_resource::<crate::vr_menu::WorldPanel>();
        return;
    }
    #[cfg(feature = "xr")]
    if settings.vr {
        let root = root.and_then(|r| r.0);
        crate::vr_menu::spawn(
            &mut commands,
            &mut images,
            &mut meshes,
            &mut materials,
            root,
            DialogOverlay,
            false,
        );
        commands.insert_resource(crate::vr_menu::WorldPanel);
        return;
    }
    let _ = (&settings, &root, &mut images, &mut meshes, &mut materials);
    commands.spawn((
        Camera2d,
        Camera { order: 50, clear_color: ClearColorConfig::None, ..default() },
        msaa,
        DialogOverlay,
        bevy_egui::PrimaryEguiContext,
    ));
}

/// The bindings dialog in flight.
fn bindings_ui(
    mut contexts: bevy_egui::EguiContexts,
    menu: Res<FlightMenu>,
    mut dialog: ResMut<crate::input_dialog::InputDialog>,
    mut config: ResMut<crate::hotas::InputConfig>,
    hotas: Res<crate::hotas::Hotas>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    mut panel_screens: crate::mfd_windows::PanelScreens,
) -> Result {
    if !menu.bindings {
        return Ok(());
    }
    // The overlay's context comes up a frame after the dialog opens.
    let Ok(ctx) = contexts.ctx_mut() else { return Ok(()) };
    crate::menu::apply_ui_zoom(ctx);
    crate::menu::add_icon_font(ctx);
    if ctx.global_style().visuals.window_fill != crate::menu::BG {
        ctx.all_styles_mut(crate::menu::apply_terminal_style);
    }
    let config = config.bypass_change_detection();
    crate::input_dialog::show(
        ctx,
        &mut dialog,
        config,
        &hotas,
        &keys,
        settings.vr,
        &mut panel_screens,
    );
    Ok(())
}

fn draw(
    mut menu: ResMut<FlightMenu>,
    settings: Res<Settings>,
    mut q: Query<(&mut CanvasTexture, &mut Visibility), With<MenuScreen>>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    config: Res<crate::hotas::InputConfig>,
    time: Res<Time<Real>>,
) {
    let Ok((mut tex, mut vis)) = q.single_mut() else { return };
    let shown = menu.open && !menu.overlay();
    vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    if !shown {
        return;
    }
    let ops = campaign.as_deref().is_some_and(|c| c.screen_open());
    // Over the campaign's board END MISSION is its way out (SAVE & EXIT or DISCONNECT).
    let board = campaign.as_deref().filter(|c| c.on_board());
    let c = &mut tex.canvas;
    c.clear(TRANSPARENT);
    // The key on the footer's BACK (in VR an arrow).
    let key = if settings.vr { "<" } else { "ESC" };
    let main_title = if campaign.is_some() { ts!("fm-menu") } else { ts!("fm-pause") };
    if menu.exiting {
        draw_frame(c, "", main_title, "", None);
        let mid = (TOP + BOTTOM) / 2.0;
        stroke_text_at(
            c,
            W as f32 / 2.0,
            mid,
            ts!("fm-exiting"),
            36.0,
            4.0,
            ink::TEXT,
            Align::Centre,
        );
        tex.dirty = true;
        return;
    }
    if menu.guide {
        let hint = ts!(match (settings.vr, menu.keyboard) {
            (true, false) => "fm-hint-vr",
            (true, true) => "fm-hint-vr-keyboard",
            (false, _) => "fm-hint-desktop",
        });
        draw_frame(c, "", ts!("fm-key-guide"), hint, Some((key, false)));
        let area = guide_area(menu.keyboard);
        let caret = crate::key_guide::caret_shown(time.elapsed_secs_f64());
        let focused = menu.focused || menu.keyboard;
        draw_search(c, &menu.search, focused, caret, menu.hover == Some(Spot::Clear));
        if menu.keyboard {
            draw_keyboard(c, menu.hover);
        }
        let lines =
            crate::key_guide::filter(crate::key_guide::lines(&config, settings.vr), &menu.search);
        if lines.is_empty() {
            let mid = (area[1] + area[3]) / 2.0;
            stroke_text_at(
                c,
                W as f32 / 2.0,
                mid,
                ts!("fm-no-match"),
                18.0,
                2.4,
                ink::OFF,
                Align::Centre,
            );
        }
        let style = crate::key_guide::Style {
            size: 0.72,
            heading: ink::LIT_TEXT,
            bar: ink::TAB,
            keys: ink::TEXT,
            text: ink::shade(74),
            dim: ink::OFF,
        };
        let mut scroll = menu.guide_scroll;
        crate::key_guide::draw(c, &lines, area, &mut scroll, &style);
        menu.guide_scroll = scroll;
        tex.dirty = true;
        return;
    }
    let over_title = menu.over.as_ref().map(|o| o.title.to_uppercase());
    let (crumb, title) = match menu.page {
        Page::Main | Page::Sortie | Page::Playback => ("", main_title),
        Page::Over => ("", over_title.as_deref().unwrap_or(menu.page.title())),
        Page::ConfirmEnd | Page::ConfirmRestart => ("", menu.page.title()),
        Page::Options => ("", ts!("options-title")),
        page => (ts!("fm-crumb-options"), page.title()),
    };
    // What only the main menu's OPTIONS change (not in the middle of a flight).
    let note = match menu.page {
        Page::Main | Page::Sortie if campaign.is_some() => ts!("fm-game-in-progress"),
        Page::ConfirmEnd => ts!("fm-end-sortie-confirm.text"),
        Page::ConfirmRestart => ts!("fm-restart-confirm.text"),
        Page::Over if menu.over.as_ref().is_some_and(|o| !o.intact) => ts!("fm-over-lost"),
        Page::Game => ts!("fm-game-note"),
        _ => "",
    };
    let items = menu.page.items();
    let back_lit = items.get(menu.cursor) == Some(&Item::Back);
    // MISSION OVER has no BACK (a choice has to be made), its results above the entries.
    let back = (menu.page != Page::Over).then_some((key, back_lit));
    draw_frame(c, crumb, title, note, back);
    let intact = menu.over.as_ref().is_none_or(|o| o.intact);
    if let Some(o) = menu.over.as_ref().filter(|_| menu.page == Page::Over) {
        let pitch = ((OVER_TOP - TOP - 12.0) / o.lines.len().max(1) as f32).min(30.0);
        for (i, l) in o.lines.iter().enumerate() {
            let y = TOP + pitch * (i as f32 + 0.5);
            let size = fit(l, 20.0, ROW_X[1] - ROW_X[0] - 40.0);
            stroke_text_at(c, W as f32 / 2.0, y, l, size, 2.6, ink::TEXT, Align::Centre);
        }
    }
    // The main page's entries and the pages of OPTIONS have an icon; the ones that open
    // another screen (a page, the key guide, the bindings dialog) also have a chevron.
    let icons = matches!(
        menu.page,
        Page::Main
            | Page::Sortie
            | Page::Playback
            | Page::ConfirmEnd
            | Page::ConfirmRestart
            | Page::Options
            | Page::Over
    );
    for (i, (item, r)) in items.iter().zip(item_rects(menu.page)).enumerate() {
        if *item == Item::Back {
            continue;
        }
        let [x0, y0, x1, y1] = r;
        let (h, mid) = (y1 - y0, (y0 + y1) / 2.0);
        let lit = i == menu.cursor;
        draw_row(c, r, lit);
        let col = if !item.enabled(&settings, ops, &menu) {
            ink::OFF
        } else if lit {
            ink::LIT_TEXT
        } else {
            ink::TEXT
        };
        let mut x = x0 + 20.0;
        if icons {
            let cell = (h * 1.3).round();
            let line = if lit { ink::LIT_GLOW } else { ink::FRAME };
            c.stroke(Vec2::new(x0 + cell, y0 + 1.0), Vec2::new(x0 + cell, y1 - 1.0), 1.2, line);
            let glyph = match item {
                Item::EndMission if let Some(b) = board => Some(b.exit_icon()),
                Item::Continue if !intact => Some(crate::menu::icon::WATCH),
                _ => icon(*item),
            };
            draw_icon(c, glyph, Vec2::new(x0 + cell / 2.0, mid), h * 0.3, col);
            x = x0 + cell + 26.0;
        }
        let size = row_text_size(h);
        let pen = size * 0.14;
        let label: std::borrow::Cow<str> = match item {
            Item::EndMission if let Some(b) = board => ts!(b.exit_id()).into(),
            Item::EndMission if campaign.is_some() => ts!("fm-end-sortie").into(),
            Item::EndMission if menu.page == Page::Playback => ts!("fm-end-playback").into(),
            Item::SwitchSeat => ts!(menu.seat.label_id()).into(),
            Item::Continue if !intact => ts!("fm-observe").into(),
            _ => item.label(),
        };
        let label = &*label;
        let mut right = x1 - VALUE_INSET;
        if matches!(item, Item::Open(_) | Item::KeyGuide | Item::Bindings | Item::LoadMission) {
            let (tip, s) = (Vec2::new(x1 - 24.0, mid), (h * 0.17).min(10.0));
            let arms = [tip + Vec2::new(-0.65 * s, -s), tip, tip + Vec2::new(-0.65 * s, s)];
            c.polyline(&arms, pen.max(1.8), col);
            right = x1 - 48.0;
        }
        let v = match item {
            Item::SaveMission => menu.save_note.unwrap_or_default().to_string(),
            _ => item.value(&settings),
        };
        // The label smaller where it and the value would not fit the row.
        let value_w = if v.is_empty() { 0.0 } else { stroke_width(&v, size) + 24.0 };
        let label_size = fit(label, size, right - value_w - x);
        stroke_text_at(c, x, mid, label, label_size, pen, col, Align::Left);
        if chevron_zones(&v, r).is_some() {
            // The chevron under the pointer is dark on the lit row; the value is drawn in three
            // runs (each returns where the next one starts).
            let on = lit && item.enabled(&settings, ops, &menu);
            let under = |p: Press| on && menu.pointed == Some(p);
            let (left, rest) =
                (if under(Press::Down) { ink::TAB } else { col }, &v[1..v.len() - 1]);
            let ends = if under(Press::Up) { ink::TAB } else { col };
            let x = right - stroke_width(&v, size);
            let x = stroke_text_at(c, x, mid, "<", size, pen, left, Align::Left);
            let x = stroke_text_at(c, x, mid, rest, size, pen, col, Align::Left);
            stroke_text_at(c, x, mid, ">", size, pen, ends, Align::Left);
        } else if !v.is_empty() {
            stroke_text_at(c, right, mid, &v, size, pen, col, Align::Right);
        }
    }
    tex.dirty = true;
}

/// The glyph height (at most `h`) that fits `s` in `width` pixels.
pub(crate) fn fit(s: &str, h: f32, width: f32) -> f32 {
    let w = crate::font::stroke_width(s, h);
    if w <= width { h } else { h * width / w }
}

/// The panel's outline `inset` units inside its edge, its corners cut.
fn outline(inset: f32) -> [Vec2; 8] {
    let (l, t) = (EDGE + inset, EDGE + inset);
    let (r, b) = (W as f32 - EDGE - inset, H as f32 - EDGE - inset);
    let k = CUT - inset * 0.41;
    [(l + k, t), (r - k, t), (r, t + k), (r, b - k), (r - k, b), (l + k, b), (l, b - k), (l, t + k)]
        .map(|(x, y)| Vec2::new(x, y))
}

/// A convex polygon, filled.
pub(crate) fn fill_poly(c: &mut Canvas, pts: &[Vec2], col: u8) {
    for i in 1..pts.len().saturating_sub(1) {
        c.triangle([pts[0], pts[i], pts[i + 1]], col);
    }
}

/// A slanted bar from its bottom-left corner: `w` wide, `h` tall, its top `lean` to the right
/// (to the left if negative).
pub(crate) fn slash(c: &mut Canvas, at: Vec2, w: f32, h: f32, lean: f32, col: u8) {
    let quad = [Vec2::ZERO, Vec2::new(w, 0.0), Vec2::new(w + lean, -h), Vec2::new(lean, -h)];
    fill_poly(c, &quad.map(|p| at + p), col);
}

/// A rectangle filled from `top` at its top to `bottom` at its bottom (palette ramp indices).
pub(crate) fn fill_gradient(c: &mut Canvas, [x0, y0, x1, y1]: [f32; 4], top: u8, bottom: u8) {
    let (ya, yb) = (y0.round() as i32, y1.round() as i32);
    let (xa, w) = (x0.round() as i32, (x1 - x0).round() as i32);
    for y in ya..yb {
        let t = (y - ya) as f32 / (yb - ya - 1).max(1) as f32;
        c.fill_rect(xa, y, w, 1, (top as f32 + (bottom as f32 - top as f32) * t).round() as u8);
    }
}

/// The panel: its frame and glow, the title in the tab at the top-left (after `crumb`, small),
/// the game's name at the top-right, `note` and the BACK button (its key, whether it is
/// highlighted) in the footer.
fn draw_frame(c: &mut Canvas, crumb: &str, title: &str, note: &str, back: Option<(&str, bool)>) {
    const TITLE: f32 = 28.0;
    const CRUMB: f32 = 14.0;
    let panel = outline(0.0);
    fill_poly(c, &panel, ink::PANEL);
    let tx = 76.0;
    let crumb_w = if crumb.is_empty() { 0.0 } else { stroke_width(crumb, CRUMB) + 16.0 };
    // The title's tab ends short of the game's name at the top right.
    const NAME: &str = "STEALTH MISSION 89";
    let name_x = W as f32 - 72.0 - stroke_width(NAME, 11.0);
    let room = name_x - 12.0 - SLANT - 34.0 - tx - crumb_w;
    let title_size = fit(title, TITLE, room.min(520.0 - crumb_w));
    let tab = tx + crumb_w + stroke_width(title, title_size) + 34.0 + SLANT;
    let tab_shape = [
        Vec2::new(EDGE + CUT, EDGE),
        Vec2::new(tab, EDGE),
        Vec2::new(tab - SLANT, HEADER_Y),
        Vec2::new(EDGE, HEADER_Y),
        Vec2::new(EDGE, EDGE + CUT),
    ];
    fill_poly(c, &tab_shape, ink::TAB);
    c.stroke(tab_shape[1], tab_shape[2], 1.6, ink::LINE);
    let step = W as f32 - 200.0;
    c.polyline(
        &[
            Vec2::new(EDGE, HEADER_Y),
            Vec2::new(step, HEADER_Y),
            Vec2::new(step + STEP, HEADER_Y - STEP),
            Vec2::new(W as f32 - EDGE, HEADER_Y - STEP),
        ],
        1.6,
        ink::LINE,
    );
    for i in 0..2 {
        slash(c, Vec2::new(24.0 + 16.0 * i as f32, 50.0), 9.0, 28.0, 12.0, ink::TEXT);
    }
    let mid = (EDGE + HEADER_Y) / 2.0 + 1.0;
    if !crumb.is_empty() {
        let y = mid + (TITLE - CRUMB) / 2.0;
        stroke_text_at(c, tx, y, crumb, CRUMB, 1.8, ink::NOTE, Align::Left);
    }
    stroke_text_at(c, tx + crumb_w, mid, title, title_size, 3.4, ink::LIT_TEXT, Align::Left);
    stroke_text_at(c, W as f32 - 72.0, 26.0, NAME, 11.0, 1.6, ink::TEXT, Align::Right);
    for i in 0..2 {
        slash(c, Vec2::new(W as f32 - 48.0 + 14.0 * i as f32, 36.0), 9.0, 22.0, -12.0, ink::TEXT);
    }

    let step = W as f32 - 210.0;
    c.polyline(
        &[
            Vec2::new(22.0, FOOT_Y),
            Vec2::new(step, FOOT_Y),
            Vec2::new(step + STEP, FOOT_Y - STEP),
            Vec2::new(W as f32 - 22.0, FOOT_Y - STEP),
        ],
        1.6,
        ink::LINE,
    );
    for i in 0..3 {
        slash(c, Vec2::new(24.0 + 14.0 * i as f32, 492.0), 8.0, 18.0, 10.0, ink::LINE);
    }
    let note_size = fit(note, 11.0, BACK[0] - 110.0);
    stroke_text_at(c, 90.0, 483.0, note, note_size, 1.6, ink::NOTE, Align::Left);
    if let Some((key, lit)) = back {
        let [x0, y0, x1, y1] = BACK;
        if lit {
            draw_row(c, BACK, true);
        }
        let col = if lit { ink::LIT_TEXT } else { ink::TEXT };
        let mid = (y0 + y1) / 2.0;
        let (k0, k1) = (x0 + 6.0, x0 + 56.0);
        c.frame(Vec2::new(k0, y0 + 4.0), Vec2::new(k1, y1 - 4.0), 1.6, col);
        stroke_text_at(c, (k0 + k1) / 2.0, mid, key, 13.0, 1.8, col, Align::Centre);
        let back = ts!("back");
        let size = fit(back, 17.0, x1 - k1 - 22.0);
        stroke_text_at(c, k1 + 14.0, mid, back, size, 2.3, col, Align::Left);
    }

    let mut edge = panel.to_vec();
    edge.push(panel[0]);
    c.polyline(&edge, 6.0, ink::GLOW);
    c.polyline(&edge, 2.4, ink::EDGE);
}

/// An entry's framed row, lit up (a gradient, a glowing frame) while highlighted.
pub(crate) fn draw_row(c: &mut Canvas, r: [f32; 4], lit: bool) {
    let [x0, y0, x1, y1] = r;
    let (a, b) = (Vec2::new(x0, y0), Vec2::new(x1, y1));
    if lit {
        fill_gradient(c, r, ink::LIT_TOP, ink::LIT_BOTTOM);
        c.frame(a, b, 5.0, ink::shade(24));
        c.frame(a, b, 3.0, ink::LIT_GLOW);
        c.frame(a, b, 1.6, ink::EDGE);
    } else {
        fill_gradient(c, r, ink::ROW, ink::ROW);
        c.frame(a, b, 1.2, ink::FRAME);
    }
}

/// The menus' icons: Lucide's font (`assets/fonts/lucide.ttf`, ISC licence, beside it), also
/// the egui menus' (`crate::menu::add_icon_font`).
pub(crate) static ICON_FONT: std::sync::LazyLock<Option<&'static [u8]>> =
    std::sync::LazyLock::new(|| {
        let bytes = crate::asset_path::read("fonts/lucide.ttf")
            .map_err(|e| warn!("menu icons: {e:#}"))
            .ok()?;
        Some(Box::leak(bytes.into_boxed_slice()))
    });

/// Its glyph outlines, for this menu's canvas.
static ICONS: std::sync::LazyLock<Option<ttf_parser::Face<'static>>> =
    std::sync::LazyLock::new(|| ttf_parser::Face::parse((*ICON_FONT)?, 0).ok());

/// The Lucide icon (its code point) of an entry of the main page or of OPTIONS, those of the
/// menus' buttons of the same name (`crate::menu::icon`).
fn icon(item: Item) -> Option<char> {
    use crate::menu::icon;
    Some(match item {
        Item::Resume => '\u{e13c}', // play
        Item::SaveMission => icon::SAVE,
        Item::LoadMission => icon::LOAD,
        Item::Restart | Item::ConfirmRestart => icon::RESET,
        Item::Open(Page::Options) => icon::OPTIONS,
        Item::KeyGuide => '\u{e05f}', // book-open
        Item::EndMission | Item::ConfirmEnd => icon::END_SORTIE,
        Item::Continue => icon::FLY,
        Item::Rearm => icon::REARM,
        Item::LeaveAircraft => icon::KEYS,
        Item::SwitchSeat => '\u{e1de}',           // plane
        Item::Open(Page::Game) => '\u{e1de}',     // plane
        Item::Open(Page::Graphics) => '\u{e11d}', // monitor
        Item::Open(Page::Effects) => '\u{e412}',  // sparkles
        Item::Open(Page::Display) => icon::FIT,
        Item::Open(Page::Sound) => '\u{e1ab}', // volume-2
        Item::Open(Page::Controls) => icon::KEYS,
        _ => return None,
    })
}

/// The icon of an entry of the main page or of OPTIONS centred on `o`, the font's em `2 r`
/// wide (the same stroke for every icon), its edges blended into the colour under it (the
/// menu's colours are a ramp).
fn draw_icon(c: &mut Canvas, glyph: Option<char>, o: Vec2, r: f32, col: u8) {
    let Some(face) = ICONS.as_ref() else { return };
    let Some(id) = glyph.and_then(|ch| face.glyph_index(ch)) else { return };
    let mut outline = Outline::default();
    let Some(b) = face.outline_glyph(id, &mut outline) else { return };
    let k = 2.0 * r / face.units_per_em() as f32;
    let mid = Vec2::new((b.x_min + b.x_max) as f32, (b.y_min + b.y_max) as f32) / 2.0;
    // Font units point up.
    let contours: Vec<Vec<Vec2>> = outline
        .0
        .into_iter()
        .map(|c| c.into_iter().map(|p| o + (p - mid) * Vec2::new(k, -k)).collect())
        .collect();
    c.fill_contours(&contours, |under, share| {
        (under as f32 + (col as f32 - under as f32) * share).round() as u8
    });
}

/// The search's VR keyboard, the key under the fingertip lit up.
fn draw_keyboard(c: &mut Canvas, hover: Option<Spot>) {
    for (key, [x0, y0, x1, y1]) in keyboard_keys() {
        let (x, y, w, h) = (x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32);
        let lit = hover == Some(Spot::Key(key));
        c.fill_rect(x, y, w, h, if lit { ink::LIT_BOTTOM } else { ink::ROW });
        c.rect(x, y, w, h, if key == VKey::Done || lit { ink::EDGE } else { ink::FRAME });
        let centre = Vec2::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let col = if lit { ink::LIT_TEXT } else { ink::TEXT };
        stroke_text_at(c, centre.x, centre.y, &key.label(), 14.0, 2.0, col, Align::Centre);
    }
}

/// The key guide's search field: a magnifier, the text and its `_` caret while `caret` (a hint
/// while empty), the clear button's X while there is text (lit up under the mouse or a
/// fingertip).
fn draw_search(c: &mut Canvas, text: &str, focused: bool, caret: bool, clear_hover: bool) {
    let [x0, y0, x1, y1] = SEARCH;
    let mid = (y0 + y1) / 2.0;
    let col = if text.is_empty() { ink::NOTE } else { ink::TEXT };
    let (x, y, w, h) = (x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32);
    c.fill_rect(x, y, w, h, ink::ROW);
    c.rect(x, y, w, h, if text.is_empty() { ink::FRAME } else { ink::EDGE });
    let lens = Vec2::new(x0 + 15.0, mid - 2.0);
    c.ring(lens, 6.0, 2.0, col);
    c.stroke(lens + Vec2::splat(4.5), lens + Vec2::splat(9.5), 2.4, col);
    let tx = x0 + 34.0;
    // Once clicked or typed into, the hint makes way for the caret.
    if text.is_empty() {
        if !focused {
            stroke_text_at(c, tx, mid, ts!("fm-type-to-search"), 14.0, 2.0, ink::NOTE, Align::Left);
        } else if caret {
            stroke_text_at(c, tx, mid, "_", 14.0, 2.0, ink::TEXT, Align::Left);
        }
        return;
    }
    let end = stroke_text_at(c, tx, mid, text, 14.0, 2.0, ink::TEXT, Align::Left);
    if caret {
        stroke_text_at(c, end, mid, "_", 14.0, 2.0, ink::TEXT, Align::Left);
    }
    let [bx0, by0, bx1, by1] = CLEAR;
    if clear_hover {
        c.fill_rect(
            bx0 as i32 + 3,
            by0 as i32 + 3,
            (bx1 - bx0) as i32 - 6,
            (by1 - by0) as i32 - 6,
            ink::LIT_BOTTOM,
        );
    }
    let (cx, r) = ((bx0 + bx1) / 2.0, 6.0);
    c.stroke(Vec2::new(cx - r, mid - r), Vec2::new(cx + r, mid + r), 2.4, ink::LIT_TEXT);
    c.stroke(Vec2::new(cx - r, mid + r), Vec2::new(cx + r, mid - r), 2.4, ink::LIT_TEXT);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In VR the right controller's menu button opens the flight menu and closes it again; the
    /// left one (recentring) and the desktop leave it alone.
    #[test]
    fn the_right_menu_button_opens_the_menu_in_vr() {
        use crate::cockpit3d::BUTTON_MENU;
        let mut app = App::new();
        let mut settings = Settings::from_args();
        settings.vr = true;
        app.insert_resource(settings)
            .init_resource::<FlightMenu>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<InputBlock>()
            .init_resource::<ViewState>()
            .init_resource::<crate::boss_key::BossKey>()
            .init_resource::<crate::own_crash::OwnCrash>()
            .init_resource::<Hands>()
            .add_message::<ActionEvent>()
            .add_systems(Update, toggle);
        let press = |app: &mut App, hand: usize| {
            let mut hands = app.world_mut().resource_mut::<Hands>();
            hands.hands[hand].buttons = BUTTON_MENU;
            app.update();
            let mut hands = app.world_mut().resource_mut::<Hands>();
            hands.hands[hand].prev_buttons = BUTTON_MENU;
            hands.hands[hand].buttons = 0;
            app.update();
            app.world_mut().resource_mut::<Hands>().hands[hand].prev_buttons = 0;
            app.world().resource::<FlightMenu>().open
        };
        assert!(!press(&mut app, 0), "the left hand opened it");
        assert!(press(&mut app, 1), "not opened");
        assert!(app.world().resource::<InputBlock>().0);
        assert!(!press(&mut app, 1), "not closed");
        app.world_mut().resource_mut::<Settings>().vr = false;
        assert!(!press(&mut app, 1), "opened on the desktop");
    }

    /// The VR keyboard fits under the search's list, its keys apart, each found at its middle;
    /// the field's X only counts while there is text.
    #[test]
    fn keyboard_layout() {
        let keys = keyboard_keys();
        assert_eq!(keys.len(), 44);
        for (i, &(key, r)) in keys.iter().enumerate() {
            assert!(r[0] >= 8.0 && r[2] <= W as f32 - 8.0, "{key:?}");
            assert!(r[1] >= guide_area(true)[3] && r[3] <= GUIDE[3], "{key:?}");
            assert!(
                keys[i + 1..].iter().all(|&(_, o)| {
                    o[0] >= r[2] || o[2] <= r[0] || o[1] >= r[3] || o[3] <= r[1]
                })
            );
            let middle = Vec2::new((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
            assert_eq!(spot_at(middle, true, true), Spot::Key(key));
            assert_eq!(spot_at(middle, true, false), Spot::List);
        }
        let x = Vec2::new((CLEAR[0] + CLEAR[2]) / 2.0, (CLEAR[1] + CLEAR[3]) / 2.0);
        assert_eq!(spot_at(x, false, false), Spot::Clear);
        assert_eq!(spot_at(x, true, false), Spot::Field);
        let gap = Vec2::new(keys[0].1[2] + KEY_GAP / 2.0, keys[0].1[1] + 1.0);
        assert_eq!(spot_at(gap, true, true), Spot::Keyboard);
    }

    /// In a campaign sortie the main page has LEAVE AIRCRAFT (only while the AI can take the
    /// aircraft), and END SORTIE asks first: that page goes back to the sortie's main page, as
    /// OPTIONS does.
    #[test]
    fn a_campaign_sortie_asks_before_it_ends() {
        let items = Page::Sortie.items();
        let leave = items.iter().position(|&i| i == Item::LeaveAircraft).unwrap();
        assert_eq!(items[leave + 1], Item::EndMission);
        assert_eq!(items[leave - 1], Item::SwitchSeat);
        assert!(!Page::Crew.items().contains(&Item::EndMission));
        assert_eq!(item_rects(Page::Crew).len(), Page::Crew.items().len());
        assert!(!Page::Main.items().contains(&Item::LeaveAircraft));
        assert_eq!(Page::ConfirmEnd.items()[0], Item::ConfirmEnd);
        assert_eq!(Page::ConfirmRestart.items()[0], Item::ConfirmRestart);
        assert_eq!(Page::ConfirmRestart.back(false, Page::Main), Some(Page::Main));
        assert!(!Page::Sortie.items().contains(&Item::Restart));
        assert!(!Item::Restart.enabled(&Settings::from_args(), false, &FlightMenu::default()));
        assert_eq!(Page::ConfirmEnd.back(false, Page::Sortie), Some(Page::Sortie));
        assert_eq!(Page::Options.back(false, Page::Sortie), Some(Page::Sortie));
        assert_eq!(Page::Options.back(true, Page::Sortie), None);
        assert_eq!(Page::Sortie.back(false, Page::Sortie), None);
        assert_eq!(item_rects(Page::Sortie).len(), items.len());
        let s = Settings::from_args();
        let mut menu = FlightMenu::default();
        assert!(!Item::LeaveAircraft.enabled(&s, false, &menu));
        menu.can_leave = true;
        assert!(Item::LeaveAircraft.enabled(&s, false, &menu));
        assert!(!Item::SwitchSeat.enabled(&s, false, &menu));
        menu.seat = SeatChoice::ToGunner;
        assert!(Item::SwitchSeat.enabled(&s, false, &menu));
    }

    /// Long pages (GRAPHICS, EFFECTS) show their entries in two columns, down the left one
    /// first; short ones in one. No two entries overlap, all stay inside the panel above the
    /// footer.
    #[test]
    fn long_pages_have_two_columns() {
        let pages = [
            Page::Main,
            Page::Sortie,
            Page::Crew,
            Page::Over,
            Page::Options,
            Page::Game,
            Page::Graphics,
            Page::Effects,
            Page::Display,
            Page::Sound,
            Page::Controls,
        ];
        for page in pages {
            let items = page.items();
            let rects: Vec<[f32; 4]> = item_rects(page)
                .into_iter()
                .zip(items)
                .filter(|(_, i)| **i != Item::Back)
                .map(|(r, _)| r)
                .collect();
            let two = rects.len() > ONE_COLUMN_ROWS;
            assert_eq!(rects.iter().any(|r| r[0] > W as f32 / 2.0), two, "{page:?}");
            for (i, a) in rects.iter().enumerate() {
                assert!(a[0] >= ROW_X[0] && a[2] <= ROW_X[1] && a[1] >= TOP.min(OVER_TOP));
                assert!(a[3] <= BOTTOM, "{page:?}");
                for b in &rects[i + 1..] {
                    let apart = a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
                    assert!(apart, "{page:?}: {a:?} {b:?}");
                }
            }
            // Down the left column first.
            if two {
                let half = rects.len().div_ceil(2);
                assert!(rects[..half].iter().all(|r| r[2] < W as f32 / 2.0));
                assert!(rects[half..].iter().all(|r| r[0] > W as f32 / 2.0));
                assert_eq!(rects[0][1], rects[half][1]);
            }
        }
        assert!(Page::Graphics.items().len() > ONE_COLUMN_ROWS + 1);
        assert!(Page::Effects.items().len() > ONE_COLUMN_ROWS + 1);
    }

    /// A stepped value changes only on its chevrons, whatever the half of the row they are in;
    /// the other entries take a press anywhere on their row.
    #[test]
    fn chevrons_are_the_buttons() {
        let s = Settings::from_args();
        let items = Page::Graphics.items();
        let rects = item_rects(Page::Graphics);
        let at = |item: Item, x: f32| {
            let i = items.iter().position(|&o| o == item).unwrap();
            let [_, y0, _, y1] = rects[i];
            item_at(Vec2::new(x, (y0 + y1) / 2.0), Page::Graphics, &s).map(|h| h.1)
        };
        for item in
            [Item::PixelSize, Item::SceneryDistance, Item::CityLightDistance, Item::RenderScale]
        {
            let r = rects[items.iter().position(|&o| o == item).unwrap()];
            let (down, up) = chevron_zones(&item.value(&s), r).unwrap();
            // Both chevrons are in the right half of the row, the `<` still steps down.
            assert!(down[0] > (r[0] + r[2]) / 2.0 && down[2] <= up[0]);
            let mid = |z: [f32; 4]| (z[0] + z[2]) / 2.0;
            assert_eq!(at(item, mid(down)), Some(Press::Down));
            assert_eq!(at(item, mid(up)), Some(Press::Up));
            assert_eq!(at(item, r[0] + 40.0), Some(Press::Away));
            assert_eq!(at(item, (down[2] + up[0]) / 2.0), Some(Press::Away));
            for x in [r[0] + 40.0, mid(down), mid(up)] {
                assert_eq!(at(Item::Shaders, x), Some(Press::Entry));
            }
            assert!(up[2] <= r[2] && down[0] >= r[0]);
        }
    }

    /// Every icon the menus write (`'\u{eXXX}'` here and in `crate::menu`) is in the cut-down
    /// Lucide font (`tools/subset_lucide.py`).
    #[test]
    fn icons_in_font() {
        let face = ICONS.as_ref().expect("assets/fonts/lucide.ttf");
        let mut icons = 0;
        for source in [include_str!("menu.rs"), include_str!("flight_menu.rs")] {
            for (i, _) in source.match_indices("\\u{") {
                let hex = &source[i + 3..];
                let Some(end) = hex.find('}') else { continue };
                let Ok(code) = u32::from_str_radix(&hex[..end], 16) else { continue };
                if (0xe000..=0xf8ff).contains(&code) {
                    let c = char::from_u32(code).unwrap();
                    assert!(face.glyph_index(c).is_some(), "U+{code:04X} not in lucide.ttf");
                    icons += 1;
                }
            }
        }
        assert!(icons > 40);
    }
}
