//! Single mission saves. SAVE MISSION in the in-flight menu writes the flight as it is to
//! `saves/<theater>-<time>.json` in the player's folder (`stealth_host::store`, docs/files.md):
//! the mission with the route and stores planned for it, the combat simulation, the aircraft and
//! its flight model, the waypoint and HUD modes, the time of day and the flight record. LOAD on
//! the single mission screen lists the saves; one loaded takes the menu's choices, the aircraft
//! and the realism switches it was flown with, enters the flight as the mission's own start
//! would, then puts the saved state in place of the start's, the in-flight menu open and the
//! flight paused.
//!
//! Not kept: the MFD pages, the view, the kneeboard, fires and smoke, the time acceleration, and
//! the other aircraft and missiles the flight record keeps for Tacview before the save. Career
//! sorties, campaigns and coop games are not saved here.
//!
//! The list of saves is also opened over the in-flight menu (LOAD MISSION, single missions only):
//! loading one there leaves the flight under way and flies the save on in its place. A pencil
//! beside each save's LOAD renames it (the name is kept in the save's summary).

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};
use stealth_i18n::t;
use stealth_mission::Mission;
use stealth_sim::Sim;

use crate::aircraft::AircraftKind;
use crate::combat::Combat;
use crate::flight::{Aircraft, Player};
use crate::flight_menu::FlightMenu;
use crate::hud::{HudState, Waypoints};
use crate::loadout::PlannedLoadout;
use crate::menu::{
    AMBER, BRIGHT, DIM, MenuState, THEATERS, big_button, icon, icon_button, menu_window,
};
use crate::mission::{ActiveMission, PlannedRoute, clean_text};
use crate::palette::{Palette, TimeOfDay};
use crate::recorder::FlightRecord;
use crate::settings::{AppState, MissionSetup, Settings, SetupSet};
use crate::world::WorldPos;

pub struct SaveGamePlugin;

impl Plugin for SaveGamePlugin {
    fn build(&self, app: &mut App) {
        let mut saves = SavesWindow::default();
        // `--open-saves`: start with the list of saves open (screenshots).
        if std::env::args().any(|a| a == "--open-saves") {
            saves.show();
        }
        app.insert_resource(saves)
            .add_systems(
                OnEnter(AppState::Flight),
                (
                    enter_loaded.before(SetupSet::Mission),
                    restore.after(SetupSet::Spawn).after(crate::hud::reset_hud),
                ),
            )
            .add_systems(Update, (save, open_saves).run_if(in_state(AppState::Flight)))
            .add_systems(
                bevy_egui::EguiPrimaryContextPass,
                flight_saves.run_if(in_state(AppState::Flight)),
            )
            // The list opened over the flight menu does not outlast the flight.
            .add_systems(OnExit(AppState::Flight), |mut saves: ResMut<SavesWindow>| {
                saves.open = false;
            });
    }
}

/// The store directory of the saves.
const DIR: &str = "saves";

/// The saves' format; a save of another one is listed as unreadable. A field added to anything a
/// save holds needs a serde default, not a new version (test `old_saves_still_read`).
const VERSION: u32 = 1;

/// What the list of saves shows.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub version: u32,
    /// The primary order ("STRIKE THE SS MISSILE AT LIBEREC").
    pub title: String,
    /// The theater's name ("Central Europe").
    pub theater: String,
    pub aircraft: AircraftKind,
    /// The mission clock when saved (s).
    pub mission_seconds: i32,
    /// When saved (s since the Unix epoch).
    pub saved_at: u64,
    /// The name the player gave the save (RENAME); None shows the order as the title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl Summary {
    /// What the list calls the save: its name if it was renamed, else its order.
    pub fn display_title(&self) -> &str {
        self.name.as_deref().filter(|n| !n.is_empty()).unwrap_or(&self.title)
    }
}

/// The longest name a save is given (characters).
const NAME_MAX: usize = 48;

/// The realism switches of the single mission screen the flight was flown with.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Realism {
    pub no_crashes: bool,
    pub realistic_damage: bool,
    pub realistic_guidance: bool,
    pub air_defence: bool,
    #[serde(default = "yes")]
    pub realistic_terrain: bool,
    #[serde(default = "yes")]
    pub realistic_ai_flight: bool,
}

fn yes() -> bool {
    true
}

/// A saved flight.
#[derive(Serialize, Deserialize)]
pub struct SavedFlight {
    pub summary: Summary,
    /// The single mission screen's mission number (`MenuState::seed`).
    pub seed: u16,
    pub realism: Realism,
    pub mission: Mission,
    pub route: PlannedRoute,
    pub loadout: PlannedLoadout,
    pub sim: Sim,
    pub aircraft: Aircraft,
    pub position: DVec3,
    /// The waypoint flown to and the one the mission logic chose last.
    pub waypoint: (usize, usize),
    /// Passed route points; absent in older version-1 saves.
    #[serde(default)]
    pub passed_waypoints: Vec<bool>,
    /// Waypoint positions (east, north) as moved on the WAY page; absent in older saves.
    #[serde(default)]
    pub waypoint_positions: Vec<(f64, f64)>,
    pub hud: HudState,
    /// `TimeOfDay::saved`.
    pub time_of_day: (u32, f32),
    pub record: FlightRecord,
}

/// The start of a save's file, read for the list.
#[derive(Deserialize)]
struct Head {
    summary: Summary,
}

/// A save loaded on the single mission screen, put in place when the flight starts.
#[derive(Resource)]
pub struct RestoreFlight(Option<Box<SavedFlight>>);

fn key(name: &str) -> String {
    let safe: String =
        name.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    format!("{DIR}/{safe}.json")
}

fn now() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The saves, the latest first: (name, its summary; None if this game can't read it).
fn list() -> Vec<(String, Option<Summary>)> {
    let mut found: Vec<(f64, String, Option<Summary>)> = stealth_host::store::list(DIR)
        .into_iter()
        .filter_map(|(file, modified)| {
            let name = file.strip_suffix(".json")?.to_string();
            let summary = stealth_host::store::read(&key(&name))
                .ok()
                .flatten()
                .and_then(|t| serde_json::from_str::<Head>(&t).ok())
                .map(|h| h.summary)
                .filter(|s| s.version == VERSION);
            // By when it was saved, not by when its file was written: a renamed save keeps its
            // place.
            let when = summary.as_ref().map_or(modified, |s| s.saved_at as f64);
            Some((when, name, summary))
        })
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().map(|(_, n, s)| (n, s)).collect()
}

fn read(name: &str) -> anyhow::Result<SavedFlight> {
    let key = key(name);
    let text =
        stealth_host::store::read(&key)?.ok_or_else(|| anyhow::anyhow!("the save is gone"))?;
    from_text(&text)
}

/// A save's file, brought up to this version of the game.
fn from_text(text: &str) -> anyhow::Result<SavedFlight> {
    let mut save: SavedFlight = serde_json::from_str(text)?;
    anyhow::ensure!(save.summary.version == VERSION, "a save of another version of the game");
    // Saved before the theater was drawn at its true size: nothing in it is where it was.
    let code = &save.mission.theater_code;
    anyhow::ensure!(
        save.mission.world.span == stealth_formats::theater_span(code),
        "{}",
        t!("saves-old-map")
    );
    // Saved before the Retro F-117: an F-117A without the real one's limits is that.
    if save.summary.aircraft == AircraftKind::F117
        && save.mission.settings.plane != stealth_mission::Plane::Lockheed
    {
        save.summary.aircraft = AircraftKind::F117Retro;
        save.loadout.aircraft = AircraftKind::F117Retro;
    }
    Ok(save)
}

/// Gives a save a name (an empty one gives back the order as its title). The save is written
/// again whole; a save of another version is left as it is.
fn rename(name: &str, new: &str) -> anyhow::Result<()> {
    let mut save = read(name)?;
    let new = new.trim();
    let new: Option<String> = (!new.is_empty()).then(|| new.chars().take(NAME_MAX).collect());
    if save.summary.name == new {
        return Ok(());
    }
    save.summary.name = new;
    let text = serde_json::to_string(&save)?;
    stealth_host::store::write(&key(name), &text)
}

/// "2026-10-25 14:03 UTC".
fn saved_at(secs: u64) -> String {
    let (y, m, d) = crate::tacview::civil_from_days((secs / 86_400) as i64);
    let s = secs % 86_400;
    format!("{y}-{m:02}-{d:02} {:02}:{:02} UTC", s / 3600, s % 3600 / 60)
}

/// Every frame in flight: whether SAVE MISSION can save now (a single mission under way: not a
/// career sortie, a campaign or a coop game, the pilot still in the aircraft), and the save when
/// it was chosen.
#[allow(clippy::too_many_arguments)]
fn save(
    mut menu: ResMut<FlightMenu>,
    combat: Option<Res<Combat>>,
    player: Query<(&Aircraft, &WorldPos), With<Player>>,
    mission: Option<Res<ActiveMission>>,
    flown: (Option<Res<PlannedRoute>>, Option<Res<PlannedLoadout>>),
    cockpit: (Res<Waypoints>, Res<HudState>, Res<TimeOfDay>),
    settings: Res<Settings>,
    state: Res<MenuState>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    link: Option<Res<crate::net::NetLink>>,
    career: Option<Res<crate::career::CareerFlight>>,
    real: Res<Time<Real>>,
) {
    // SAVED goes away after a moment (real time: the flight is paused under the menu).
    if menu.save_note.is_some() {
        menu.save_note_age += real.delta_secs();
        if menu.save_note_age >= crate::flight_menu::SAVE_NOTE_SECONDS {
            menu.save_note = None;
        }
    }
    let single = campaign.is_none() && link.is_none() && career.is_none();
    // LOAD MISSION replaces the flight: a single mission's only (a campaign sortie, a coop game
    // or a career sortie is not left so).
    let can_load = single && !menu.exiting;
    if menu.can_load != can_load {
        menu.can_load = can_load;
    }
    let (Some(c), Some(m), Ok((a, pos))) = (combat, mission, player.single()) else {
        if menu.can_save {
            menu.can_save = false;
        }
        return;
    };
    let flying = c.end.is_none()
        && c.sim.mission_end().is_none()
        && c.sim.chute().is_none()
        && a.ended.is_none();
    let can_save = single && flying && !menu.exiting;
    if menu.can_save != can_save {
        menu.can_save = can_save;
    }
    if !menu.save_request {
        return;
    }
    menu.save_request = false;
    if !can_save {
        return;
    }
    let m = &m.0;
    let (wps, hud, tod) = cockpit;
    let (route, loadout) = flown;
    let saved = SavedFlight {
        summary: Summary {
            version: VERSION,
            title: clean_text(&m.orders.primary),
            theater: THEATERS
                .get(m.settings.theater)
                .map_or(m.theater_name.as_str(), |t| t.1)
                .to_string(),
            aircraft: settings.aircraft,
            mission_seconds: c.sim.mission_tick(),
            saved_at: now(),
            name: None,
        },
        seed: state.seed,
        realism: Realism {
            no_crashes: settings.no_crashes,
            realistic_damage: settings.realistic_damage,
            realistic_guidance: settings.realistic_guidance,
            air_defence: settings.air_defence,
            realistic_terrain: settings.realistic_terrain,
            realistic_ai_flight: settings.realistic_ai_flight,
        },
        route: route.filter(|r| r.fits(m)).map_or_else(|| PlannedRoute::of(m), |r| r.clone()),
        loadout: loadout
            .filter(|l| l.fits(m, settings.aircraft))
            .map_or_else(|| PlannedLoadout::of(m, settings.aircraft), |l| l.clone()),
        mission: m.clone(),
        sim: c.sim.clone(),
        aircraft: a.clone(),
        position: pos.0,
        waypoint: (wps.current, wps.mission_current),
        passed_waypoints: wps.passed.clone(),
        waypoint_positions: wps.points.iter().map(|p| (p.east, p.north)).collect(),
        hud: hud.clone(),
        time_of_day: tod.saved(),
        record: c.record.clone(),
    };
    let name = format!("{}-{}", m.theater_code.to_ascii_lowercase(), saved.summary.saved_at);
    let written = serde_json::to_string(&saved).map_err(anyhow::Error::from).and_then(|text| {
        stealth_host::store::write(&key(&name), &text)?;
        Ok(text.len())
    });
    menu.save_note_age = 0.0;
    menu.save_note = Some(match written {
        Ok(bytes) => {
            info!("mission saved: {name} ({} kB)", bytes / 1024);
            stealth_i18n::tf!("fm-saved")
        }
        Err(e) => {
            warn!("saving the mission: {e:#}");
            stealth_i18n::tf!("fm-not-saved")
        }
    });
}

/// OnEnter(Flight), once the flight is set up from the save's mission: the saved state in place
/// of the start's, the menu open.
#[allow(clippy::too_many_arguments)]
fn restore(
    mut commands: Commands,
    pending: Option<ResMut<RestoreFlight>>,
    combat: Option<ResMut<Combat>>,
    mut player: Query<(&mut Aircraft, &mut WorldPos), With<Player>>,
    mut wps: ResMut<Waypoints>,
    mut hud: ResMut<HudState>,
    mut tod: ResMut<TimeOfDay>,
    palette: Option<ResMut<Palette>>,
    mut menu: ResMut<FlightMenu>,
) {
    let Some(save) = pending.and_then(|mut p| p.0.take()) else { return };
    commands.remove_resource::<RestoreFlight>();
    let save = *save;
    let Some(mut combat) = combat else {
        warn!("no combat simulation: the save is not restored");
        return;
    };
    combat.restore(save.sim, save.record);
    if let Ok((mut a, mut pos)) = player.single_mut() {
        *a = save.aircraft;
        pos.0 = save.position;
    }
    let point_count = wps.points.len();
    let last = point_count.saturating_sub(1);
    (wps.current, wps.mission_current) = (save.waypoint.0.min(last), save.waypoint.1.min(last));
    wps.passed = save.passed_waypoints;
    wps.passed.resize(point_count, false);
    if save.waypoint_positions.len() == point_count {
        for (p, &(east, north)) in wps.points.iter_mut().zip(&save.waypoint_positions) {
            *p = crate::hud::Waypoint { east, north };
        }
    }
    *hud = save.hud;
    if let Some(mut palette) = palette {
        tod.restore(&mut palette, save.time_of_day);
    }
    menu.open_on_start = true;
}

/// Flies a save on: the single mission screen takes its mission and choices, the aircraft and the
/// realism switches it was flown with; the rest is put in place when the flight starts.
pub fn fly(
    commands: &mut Commands,
    save: SavedFlight,
    state: &mut MenuState,
    settings: &mut Settings,
    setup: &mut MissionSetup,
    start_dir: &[i16],
) {
    let m = &save.mission;
    state.show_saved(m, save.seed, save.route.clone(), save.loadout.clone());
    settings.aircraft = save.summary.aircraft;
    let r = save.realism;
    settings.no_crashes = r.no_crashes;
    settings.realistic_damage = r.realistic_damage;
    settings.realistic_guidance = r.realistic_guidance;
    settings.air_defence = r.air_defence;
    settings.realistic_terrain = r.realistic_terrain;
    settings.realistic_ai_flight = r.realistic_ai_flight;
    *setup = crate::mission::setup_from_mission(m, start_dir);
    commands.insert_resource(ActiveMission(m.clone()));
    commands.insert_resource(save.route.clone());
    commands.insert_resource(save.loadout.clone());
    commands.remove_resource::<crate::career::CareerFlight>();
    commands.insert_resource(RestoreFlight(Some(Box::new(save))));
}

/// LOAD MISSION chosen in the in-flight menu: opens the list of saves over it (the egui pass
/// below only runs once the menu's overlay camera exists, which this asks for), and notes when
/// the list was closed.
fn open_saves(mut menu: ResMut<FlightMenu>, mut saves: ResMut<SavesWindow>) {
    if menu.open && std::mem::take(&mut menu.load_request) {
        saves.show();
        menu.saves = true;
    } else if menu.saves && !saves.open {
        menu.saves = false;
    }
}

/// The list of saves over the in-flight menu (its egui context is the overlay's,
/// `flight_menu::dialog_overlay`); one loaded replaces the flight, which is left as the single
/// mission screen's LOAD would start it (the menu open and the flight paused).
fn flight_saves(
    mut contexts: bevy_egui::EguiContexts,
    mut commands: Commands,
    mut menu: ResMut<FlightMenu>,
    mut saves: ResMut<SavesWindow>,
    settings: Res<Settings>,
    mut next: ResMut<NextState<AppState>>,
) -> Result {
    if !menu.saves {
        return Ok(());
    }
    // The overlay's context comes up a frame after the list opens.
    let Ok(ctx) = contexts.ctx_mut() else { return Ok(()) };
    crate::menu::apply_ui_zoom(ctx);
    crate::menu::add_icon_font(ctx);
    if ctx.global_style().visuals.window_fill != crate::menu::BG {
        ctx.all_styles_mut(crate::menu::apply_terminal_style);
    }
    if let Some(save) = saves_ui(ctx, &mut saves, settings.vr) {
        commands.insert_resource(LoadInFlight(Some(Box::new(save))));
        // The flight is left without the menu closing: its options are kept as it would.
        crate::flight_menu::save_options(&mut menu, &settings);
        // The same state again: the flight is torn down and set up from the save.
        next.set(AppState::Flight);
        menu.saves = false;
    }
    Ok(())
}

/// A save loaded over the flight, taken up when the flight is set up again.
#[derive(Resource)]
struct LoadInFlight(Option<Box<SavedFlight>>);

/// OnEnter(Flight), before the mission is looked for: a save loaded in flight is made the
/// mission to fly (the flight's teardown removed the mission of the one left, so this can't be
/// done before the state changes).
fn enter_loaded(
    mut commands: Commands,
    pending: Option<ResMut<LoadInFlight>>,
    mut state: ResMut<MenuState>,
    mut settings: ResMut<Settings>,
    mut setup: ResMut<MissionSetup>,
    tables: Res<crate::flight::SimTables>,
) {
    let Some(save) = pending.and_then(|mut p| p.0.take()) else { return };
    commands.remove_resource::<LoadInFlight>();
    fly(&mut commands, *save, &mut state, &mut settings, &mut setup, &tables.start_dir);
}

/// `--load <save>`: straight into a save's flight (its name: the file name without `.json`).
pub fn from_args(app: &mut App) {
    let Some(name) = std::env::args().skip_while(|a| a != "--load").nth(1) else { return };
    app.add_systems(
        Startup,
        move |mut commands: Commands,
              mut state: ResMut<MenuState>,
              mut settings: ResMut<Settings>,
              mut setup: ResMut<MissionSetup>,
              tables: Res<crate::flight::SimTables>,
              mut next: ResMut<NextState<AppState>>| match read(&name) {
            Ok(save) => {
                fly(&mut commands, save, &mut state, &mut settings, &mut setup, &tables.start_dir);
                next.set(AppState::Flight);
            }
            Err(e) => warn!("--load {name}: {e:#}"),
        },
    );
}

/// The single mission screen's list of saves (LOAD).
#[derive(Resource, Default)]
pub struct SavesWindow {
    pub open: bool,
    /// Read when the window opens: (name, summary; None if unreadable).
    saves: Vec<(String, Option<Summary>)>,
    error: Option<String>,
    /// The save whose DELETE was clicked: (name, label), awaiting confirmation.
    confirm_delete: Option<(String, String)>,
    /// DELETE ALL was clicked, awaiting confirmation.
    confirm_delete_all: bool,
    /// The save being renamed (its name) and the name typed so far.
    renaming: Option<(String, String)>,
}

impl SavesWindow {
    pub fn show(&mut self) {
        self.open = true;
        self.saves = list();
        self.error = None;
        self.confirm_delete = None;
        self.confirm_delete_all = false;
        self.renaming = None;
    }
}

/// The list of saves: LOAD returns the save to fly, DELETE and DELETE ALL ask first.
pub fn saves_ui(ctx: &egui::Context, w: &mut SavesWindow, vr: bool) -> Option<SavedFlight> {
    if !w.open {
        return None;
    }
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let asking = w.confirm_delete.is_some() || w.confirm_delete_all;
    // Escape first cancels what is asked, a rename, then closes the window.
    let mut close = escape && !asking && w.renaming.take().is_none();
    let mut load = None;
    let mut renamed = None;
    let width = crate::menu::wide_width(ctx).min(900.0);
    let window = menu_window(ctx, "Saved missions", width);
    crate::menu::Panel::new(t!("saves-title")).note(t!("saves-note")).window(window, ctx, |ui| {
        if w.saves.is_empty() {
            ui.label(egui::RichText::new(t!("saves-none")).color(DIM));
        }
        egui::ScrollArea::vertical()
            .id_salt("mission_saves")
            .max_height(crate::campaign::SAVES_HEIGHT * 1.5)
            .show(ui, |ui| {
                for (name, summary) in &w.saves {
                    if let Some((_, typed)) = w.renaming.as_mut().filter(|(n, _)| n == name) {
                        let hint = summary.as_ref().map_or("", |s| s.title.as_str());
                        ui.vertical(|ui| {
                            let field = crate::text_entry::text_entry(
                                ui,
                                "rename_save",
                                typed,
                                NAME_MAX,
                                crate::text_entry::Charset::Text,
                                vr,
                                hint,
                            );
                            let enter =
                                field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            ui.horizontal(|ui| {
                                if icon_button(ui, icon::DONE).on_hover_text(t!("ok")).clicked()
                                    || enter
                                {
                                    renamed = Some(true);
                                }
                                if icon_button(ui, icon::CANCEL)
                                    .on_hover_text(t!("cancel"))
                                    .clicked()
                                {
                                    renamed = Some(false);
                                }
                            });
                        });
                        ui.separator();
                        continue;
                    }
                    ui.horizontal(|ui| {
                        let label = match summary {
                            Some(s) => {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(s.display_title()).color(BRIGHT));
                                    let small = |ui: &mut egui::Ui, text: String| {
                                        ui.label(egui::RichText::new(text).small().color(DIM));
                                    };
                                    let time = format!(
                                        "{}:{:02}",
                                        s.mission_seconds / 60,
                                        s.mission_seconds % 60
                                    );
                                    small(
                                        ui,
                                        t!(
                                            "saves-line",
                                            theater = s.theater.as_str(),
                                            aircraft = s.aircraft.name(),
                                            time = time
                                        ),
                                    );
                                    small(ui, t!("saves-saved-at", date = saved_at(s.saved_at)));
                                });
                                format!("{}, {}", s.theater, s.display_title())
                            }
                            None => {
                                ui.label(egui::RichText::new(t!("saves-unreadable")).color(AMBER));
                                name.clone()
                            }
                        };
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(big_button(t!("delete")).icon(icon::DELETE))
                                .on_hover_text(t!("saves-delete.facts"))
                                .clicked()
                            {
                                w.confirm_delete = Some((name.clone(), label));
                            }
                            if let Some(s) = summary {
                                let load_button =
                                    ui.add(big_button(t!("menu-load")).icon(icon::LOAD));
                                if load_button.clicked() {
                                    load = Some(name.clone());
                                }
                                // Added last, so the leftmost: the pencil, left of LOAD, in a cell
                                // as tall as LOAD's (so at the same height) with the pencil at its
                                // top: the pencils line up with the LOADs' top edge, on every row.
                                // Right-aligned in the cell (the button is wider than it), so the
                                // gap to LOAD is the usual one, as between LOAD and DELETE.
                                let cell = egui::vec2(24.0, load_button.rect.height());
                                let top = egui::Layout::top_down(egui::Align::Max);
                                let rename = ui
                                    .allocate_ui_with_layout(cell, top, |ui| {
                                        icon_button(ui, icon::RENAME)
                                            .on_hover_text(t!("saves-rename.facts"))
                                    })
                                    .inner;
                                if rename.clicked() {
                                    let typed = s.name.clone().unwrap_or_default();
                                    w.renaming = Some((name.clone(), typed));
                                    ui.memory_mut(|m| {
                                        m.request_focus(egui::Id::new((
                                            "text_entry",
                                            "rename_save",
                                        )))
                                    });
                                }
                            }
                        });
                    });
                    ui.separator();
                }
            });
        if let Some(e) = &w.error {
            ui.colored_label(AMBER, e);
        }
        crate::menu::footer_rule(ui);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .add(big_button(t!("back")).icon(icon::BACK))
                .on_hover_text(t!("saves-back.facts"))
                .clicked()
            {
                close = true;
            }
            if ui
                .add_enabled(
                    !w.saves.is_empty(),
                    big_button(t!("saves-delete-all")).icon(icon::DELETE),
                )
                .on_hover_text(t!("saves-delete-all.facts"))
                .clicked()
            {
                w.confirm_delete_all = true;
            }
        });
    });
    match renamed {
        Some(true) => {
            if let Some((name, typed)) = w.renaming.take() {
                if let Err(e) = rename(&name, &typed) {
                    w.error = Some(t!("saves-not-renamed", error = format!("{e:#}")));
                }
                w.saves = list();
            }
        }
        Some(false) => w.renaming = None,
        None => {}
    }
    if w.confirm_delete_all {
        let count = w.saves.len();
        let label = t!("saves-count", count = count);
        let answer = crate::campaign::confirm_delete(
            ctx,
            "Delete all the saves",
            t!("delete-all-saves"),
            &label,
            escape,
        );
        if answer == Some(true) {
            for (name, _) in &w.saves {
                if let Err(e) = stealth_host::store::remove(&key(name)) {
                    w.error = Some(t!("cm-save-undeletable", error = format!("{e:#}")));
                    break;
                }
            }
            w.saves = list();
        }
        if answer.is_some() {
            w.confirm_delete_all = false;
        }
    }
    if let Some((name, label)) = w.confirm_delete.clone() {
        let answer = crate::campaign::delete_popup(ctx, "save", &label, escape);
        if answer == Some(true) {
            if let Err(e) = stealth_host::store::remove(&key(&name)) {
                w.error = Some(t!("cm-save-undeletable", error = format!("{e:#}")));
            }
            w.saves = list();
        }
        if answer.is_some() {
            w.confirm_delete = None;
        }
    }
    if close {
        w.open = false;
    }
    let save = match read(&load?) {
        Ok(s) => s,
        Err(e) => {
            w.error = Some(t!("cm-save-unreadable", error = format!("{e:#}")));
            return None;
        }
    };
    w.open = false;
    Some(save)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> SavedFlight {
        let data = crate::mission::MissionData::load().expect("mission data");
        let s = crate::mission::settings(
            3,
            1,
            stealth_mission::MissionKind::Strike,
            1,
            false,
            None,
            None,
        );
        let m = crate::mission::generate(&data, &s, 7).unwrap();
        let tables = stealth_host::theater::sim_tables().expect("sim tables");
        let sim = Sim::with_options(&tables, &m, default());
        let mut aircraft = Aircraft::new_on_runway(9000.0);
        aircraft.orientation = Aircraft::from_euler(1.0, 0.1, -0.3);
        aircraft.velocity = 450.0 * 27.0;
        aircraft.gear_down = false;
        let mut record = FlightRecord::default();
        for _ in 0..4 {
            record.sample(&sim);
        }
        let route = PlannedRoute::of(&m);
        SavedFlight {
            summary: Summary {
                version: VERSION,
                title: clean_text(&m.orders.primary),
                theater: THEATERS[3].1.into(),
                aircraft: AircraftKind::F16,
                mission_seconds: 754,
                saved_at: 1_792_937_000,
                name: None,
            },
            seed: 7,
            realism: Realism {
                no_crashes: false,
                realistic_damage: true,
                realistic_guidance: true,
                air_defence: true,
                realistic_terrain: true,
                realistic_ai_flight: true,
            },
            passed_waypoints: vec![false; route.points.len()],
            waypoint_positions: Vec::new(),
            route,
            loadout: PlannedLoadout::of(&m, AircraftKind::F16),
            mission: m,
            sim,
            aircraft,
            position: DVec3::new(1234.5, 600.25, -98765.125),
            waypoint: (2, 1),
            hud: HudState { declutter: 2, ccrp: true, ..default() },
            time_of_day: (300, 0.5),
            record,
        }
    }

    /// A save reads back as written (the list reads its summary alone), without the record's
    /// contacts.
    #[test]
    fn a_save_reads_back() {
        let save = saved();
        assert!(!save.record.contacts.is_empty());
        let text = serde_json::to_string(&save).unwrap();
        let back: SavedFlight = serde_json::from_str(&text).unwrap();
        assert!(back.record.contacts.is_empty());
        assert_eq!(back.record.samples.len(), 4);
        assert_eq!(serde_json::to_string(&back).unwrap(), text);
        assert_eq!(back.mission, save.mission);
        assert_eq!(back.position, save.position);
        assert_eq!(back.aircraft.orientation, save.aircraft.orientation);
        let head: Head = serde_json::from_str(&text).unwrap();
        assert_eq!(head.summary.title, save.summary.title);
        assert_eq!(head.summary.aircraft, AircraftKind::F16);
    }

    /// A renamed save is titled by its name, read back by the list; one without a name (every
    /// save made before the rename) keeps its order as the title and its file as it was.
    #[test]
    fn a_renamed_save_is_titled_by_its_name() {
        let mut save = saved();
        assert_eq!(save.summary.display_title(), save.summary.title);
        let plain = serde_json::to_string(&save).unwrap();
        assert!(!serde_json::to_string(&save.summary).unwrap().contains("name"));
        save.summary.name = Some("My bridge".into());
        let text = serde_json::to_string(&save).unwrap();
        let head: Head = serde_json::from_str(&text).unwrap();
        assert_eq!(head.summary.display_title(), "My bridge");
        assert_eq!(head.summary.title, save.summary.title);
        let old: Head = serde_json::from_str(&plain).unwrap();
        assert_eq!(old.summary.name, None);
        save.summary.name = Some(String::new());
        assert_eq!(save.summary.display_title(), save.summary.title);
    }

    /// Saves written by the games of 2026-10-30 (0.8.0) and 2026-12-07 (90 s into a strike) still
    /// read: whatever a save holds got since then has a default. One from before the theater
    /// grew says so.
    #[test]
    fn old_saves_still_read() {
        let october = include_str!("../tests/saves/2026-10-30.json");
        let december = include_str!("../tests/saves/2026-12-07.json");
        for old in [october, december] {
            let save = from_text(old).expect("the old save");
            assert_eq!(save.mission.theater_code.to_ascii_lowercase(), "central_europe");
            assert!(!save.sim.objects().is_empty() && !save.record.samples.is_empty());
            // It flies on with this game's aircraft and weapons.
            let tables = stealth_host::theater::sim_tables().expect("sim tables");
            let fresh = Sim::with_options(&tables, &save.mission, save.sim.opts.clone());
            let mut sim = save.sim;
            assert!(sim.aircraft_types.len() < fresh.aircraft_types.len());
            sim.keep_relief_of(&fresh);
            sim.keep_tables_of(&fresh);
            assert_eq!(sim.aircraft_types.len(), fresh.aircraft_types.len());
            let idle = stealth_sim::types::PlayerState { fuel: 9000, ..default() };
            for _ in 0..15 * 60 {
                sim.step(&idle, 15);
            }
            let code = |c: &str| format!("\"theater_code\":\"{c}\"");
            let small = old.replace(&code("central_europe"), &code("ukraine"));
            assert_ne!(small, old);
            let error = from_text(&small).err().expect("a save on the old map").to_string();
            assert_eq!(error, t!("saves-old-map"));
        }
    }

    #[test]
    fn saved_at_reads_as_a_date() {
        assert_eq!(saved_at(0), "1970-01-01 00:00 UTC");
        assert_eq!(saved_at(1_792_937_000), "2026-10-25 14:03 UTC");
    }
}
