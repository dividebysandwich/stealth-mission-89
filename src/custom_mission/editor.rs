//! The mission editor: the mission's theater, era, date, time and weather, the palette of units
//! to place, the map (`map.rs`) where units, routes, airfields' sides and targets are set, and
//! the card of what is selected.

use bevy_egui::egui;
use stealth_i18n::{t, t_lines};
use stealth_mission::custom::{
    Action, BaseAt, CustomMission, DEFEND_MAX, DEFEND_MIN, Issue, Owner, SamSite, Side, SnapTo,
    Start, TargetRef, Unit, UnitKind, WaitingSoldier, Waypoint, snap_to_base,
};
use stealth_mission::world::flags as F;
use stealth_mission::{Era, GameData, MissionWorld};
use stealth_sim::aaa::GroundKind;

use super::{Tables, compass, dim, map, store};
use crate::aircraft::AircraftKind;
use crate::campaign::shell;
use crate::layout::screen_window;
use crate::menu::{AMBER, BRIGHT, DIM, GREEN, Panel, big_button, facts, icon, section};

/// What the editor's window is to do next.
pub enum Outcome {
    Stay,
    Close,
    Fly(CustomMission),
}

/// What is selected (its card at the right).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Selection {
    #[default]
    None,
    Unit(u32),
    /// An object of the theater: an airfield, a SAM site, a place.
    Object(usize),
}

/// What a click on the map does.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Tool {
    /// Selects what is under it.
    #[default]
    Select,
    /// Places a unit of the palette's.
    Place(Placing),
    /// Adds waypoints to a unit's route.
    Route(u32),
    /// Picks the target of a unit's waypoint `k`.
    PickTarget(u32, usize),
}

/// A unit to place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placing {
    Aircraft(String),
    Player(AircraftKind),
    Ground(GroundKind),
    /// The soldier waiting for pickup.
    Soldier,
}

/// The palette's kinds of unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Category {
    #[default]
    Aircraft,
    Helicopters,
    Player,
    AirDefence,
    Armour,
    Ships,
    Structures,
    Rescue,
}

/// The left column's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Mission,
    Units,
}

enum Confirm {
    /// BACK with changes not saved.
    Leave,
    /// Another theater or era: the units go.
    Theater(usize, Era),
}

/// A mission being edited.
pub struct Editor {
    pub mission: CustomMission,
    /// The file it was saved to, and how it was then.
    slug: Option<String>,
    saved: Option<CustomMission>,
    pub(super) selected: Selection,
    pub(super) tool: Tool,
    side: Side,
    category: Category,
    page: Page,
    pub(super) view: map::View,
    confirm: Option<Confirm>,
    message: Option<(String, bool)>,
}

impl Editor {
    /// A new mission on Central Europe.
    pub fn blank() -> Self {
        let mut m = CustomMission {
            format: stealth_mission::custom::FORMAT,
            waiting_soldier: WaitingSoldier::default(),
            name: String::new(),
            briefing: String::new(),
            theater: "central_europe".into(),
            era: Era::Native,
            date: (1990, 6, 1),
            time: (8, 0),
            weather: Some(stealth_mission::Sky::Clear),
            cloud_cover: None,
            wind: None,
            theater_defences: false,
            bases: Vec::new(),
            sam_sites: Vec::new(),
            units: Vec::new(),
            primary: Vec::new(),
            defend: Vec::new(),
            secondary: Vec::new(),
        };
        if let Ok(data) = stealth_host::theater::game_data() {
            m = CustomMission::new(&data, 3, Era::Native);
        }
        Self::open(m, None)
    }

    pub fn open(mission: CustomMission, slug: Option<String>) -> Self {
        let saved = slug.as_ref().map(|_| mission.clone());
        Editor {
            mission,
            slug,
            saved,
            selected: Selection::None,
            tool: Tool::Select,
            side: Side::Blue,
            category: Category::Aircraft,
            page: Page::Mission,
            view: map::View::default(),
            confirm: None,
            message: None,
        }
    }

    /// The palette's page (`--custom-page units`).
    pub(super) fn show_units(&mut self) {
        self.page = Page::Units;
    }

    pub(super) fn fail(&mut self, why: String) {
        self.message = Some((why, true));
    }

    fn unsaved(&self) -> bool {
        self.saved.as_ref() != Some(&self.mission)
    }

    /// Places a unit at (x, y) (map units), selected.
    pub(super) fn place(&mut self, p: &Placing, x: i32, y: i32, tables: &Tables) {
        if self.mission.units.len() >= stealth_mission::custom::MAX_UNITS
            || *p == Placing::Soldier && self.mission.units.iter().any(Unit::is_soldier)
        {
            return;
        }
        let id = self.mission.next_id();
        let (kind, side) = match p {
            Placing::Aircraft(ty) => (UnitKind::Aircraft { ty: ty.clone(), count: 1 }, self.side),
            Placing::Player(a) => {
                (UnitKind::Player { aircraft: a.id().into(), wingmen: 0 }, Side::Blue)
            }
            Placing::Ground(k) => (UnitKind::Ground { kind: kind_id(*k), count: 1 }, self.side),
            Placing::Soldier => {
                let kind = stealth_mission::custom::RESCUE.to_string();
                (UnitKind::Ground { kind, count: 1 }, Side::Blue)
            }
        };
        let start = airborne(helicopter(&kind, tables));
        self.mission.units.push(Unit {
            id,
            side,
            x,
            y,
            heading: 0,
            kind,
            start,
            delay_min: 0,
            route: Vec::new(),
            looped: false,
        });
        if *p == Placing::Soldier {
            // His pickup is the whole mission: the targets there were are targets no more.
            let m = &mut self.mission;
            if !(m.primary.is_empty() && m.secondary.is_empty()) {
                self.message = Some((t!("cust-soldier-only-target").to_string(), false));
            }
            m.primary = vec![TargetRef::Unit(id)];
            m.secondary.clear();
            m.defend.clear();
        }
        self.selected = Selection::Unit(id);
        self.tool = Tool::Select;
    }

    /// Unit `id` becomes another type: its start, count and route as far as that has them.
    fn retype(&mut self, id: u32, kind: UnitKind, world: &MissionWorld, tables: &Tables) {
        let Some(u) = self.mission.unit_mut(id) else { return };
        let was = helicopter(&u.kind, tables);
        let base = u.as_base();
        u.kind = kind;
        let base = base.filter(|_| !u.is_farp());
        let heli = helicopter(&u.kind, tables);
        // A helicopter flies low and slow where an aeroplane could not, and the other way round.
        if heli != was && matches!(u.start, Start::Airborne { .. }) {
            u.start = airborne(heli);
        }
        if heli != was {
            u.route.iter_mut().for_each(|w| w.alt_ft = None);
        }
        // A building or a battery stands alone where it is, a ship sails alone.
        let UnitKind::Ground { kind, count } = &mut u.kind else {
            self.snap(id, world, tables);
            self.leave_base(base, world, tables);
            return;
        };
        let to = stealth_sim::custom::ground_kind(kind);
        if !to.is_some_and(|k| k.mobile() && !k.ship()) {
            *count = 1;
        }
        if !to.is_some_and(|k| k.mobile()) {
            u.route.clear();
            u.looped = false;
            if self.tool == Tool::Route(id) {
                self.tool = Tool::Select;
            }
        }
        self.snap(id, world, tables);
        self.leave_base(base, world, tables);
    }

    /// Unit `id`'s start on a base again (moved, or its side changed): the nearest of its side.
    pub(super) fn snap(&mut self, id: u32, world: &MissionWorld, tables: &Tables) {
        let Some(u) = self.mission.unit(id) else { return };
        let to = match u.start {
            Start::Ground { .. } => {
                if !u.kind.is_air() {
                    return;
                }
                SnapTo::Field { farp: helicopter(&u.kind, tables) }
            }
            Start::Carrier { .. } => SnapTo::Carrier,
            Start::Airborne { .. } => return,
        };
        let found = snap_to_base(&self.mission, world, u.x, u.y, u.side, to);
        let at = found.and_then(|(b, _)| self.mission.base_at(world, b));
        let Some(u) = self.mission.unit_mut(id) else { return };
        match found {
            Some((base, other)) => {
                if let Some(at) = at {
                    (u.x, u.y) = (at.x, at.y);
                }
                u.start = match to {
                    SnapTo::Carrier => Start::Carrier { base },
                    SnapTo::Field { .. } => Start::Ground { base },
                };
                self.message = other.then(|| (t!("cust-snap-other").to_string(), true));
            }
            None => {
                u.start = Start::default();
                self.message = Some((t!("cust-snap-none").to_string(), true));
            }
        }
    }

    /// Placed base `base` is no more: what started there starts at the next one.
    fn leave_base(&mut self, base: Option<i16>, world: &MissionWorld, tables: &Tables) {
        let Some(base) = base else { return };
        let there: Vec<u32> = self
            .mission
            .units
            .iter()
            .filter(|u| u.start.base() == Some(base))
            .map(|u| u.id)
            .collect();
        for id in there {
            self.snap(id, world, tables);
        }
    }

    /// Another theater or era: a fresh mission there (its name and briefing kept).
    fn set_theater(&mut self, data: &GameData, theater: usize, era: Era) {
        let mut m = CustomMission::new(data, theater, era);
        m.name = std::mem::take(&mut self.mission.name);
        m.briefing = std::mem::take(&mut self.mission.briefing);
        m.weather = self.mission.weather;
        m.cloud_cover = self.mission.cloud_cover;
        m.wind = self.mission.wind;
        m.time = self.mission.time;
        self.mission = m;
        self.selected = Selection::None;
        self.tool = Tool::Select;
        self.view = map::View::default();
    }
}

/// A unit of this kind is a helicopter.
fn helicopter(kind: &UnitKind, tables: &Tables) -> bool {
    match kind {
        UnitKind::Aircraft { ty, .. } => tables.plane(ty).is_some_and(|p| p.helicopter),
        UnitKind::Player { aircraft, .. } => {
            AircraftKind::parse(aircraft).is_some_and(|a| a.spec().helicopter)
        }
        UnitKind::Ground { .. } => false,
    }
}

/// A new aircraft's start in the air.
fn airborne(helicopter: bool) -> Start {
    if helicopter { Start::Airborne { alt_ft: 1500, kts: 120 } } else { Start::default() }
}

/// A ground unit kind's name in the mission file (its serde name).
fn kind_id(k: GroundKind) -> String {
    let v = serde_json::to_value(k).ok();
    v.and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

/// What the palette and the cards call a ground unit kind of a side.
fn kind_label(k: GroundKind, side: Side) -> String {
    match k.battery_radar().is_some() || k.sam_site().is_some() {
        true => t!("cust-battery", system = k.name().trim_end_matches(" radar")),
        false => k.name_on(side == Side::Blue).to_string(),
    }
}

/// The aeroplanes or helicopters, a side's own types first, those of the date's years before
/// the others.
fn plane_types(tables: &Tables, helicopter: bool, side: Side, year: u16) -> Vec<&super::PlaneType> {
    let mut list: Vec<_> = tables.planes.iter().filter(|p| p.helicopter == helicopter).collect();
    list.sort_by_key(|p| {
        (p.friendly != (side == Side::Blue), !in_service(p.years, year), p.name.clone())
    });
    list
}

/// A unit's name: its type's.
pub(super) fn unit_name(u: &Unit, tables: &Tables) -> String {
    match &u.kind {
        UnitKind::Aircraft { ty, count } => {
            let name = tables.plane(ty).map_or(ty.as_str(), |p| p.name.as_str()).to_string();
            if *count > 1 { format!("{count} x {name}") } else { name }
        }
        UnitKind::Player { aircraft, .. } => {
            AircraftKind::parse(aircraft).map_or_else(|| aircraft.clone(), |a| a.name().to_string())
        }
        UnitKind::Ground { kind, count } => {
            let name = super::editor::ground_kind_name(kind);
            if *count > 1 { format!("{count} x {name}") } else { name }
        }
    }
}

/// A ground unit kind's name ("T-90") from its serde name ("T90").
pub(super) fn ground_kind_name(kind: &str) -> String {
    if kind == stealth_mission::custom::RESCUE {
        return t!("cust-soldier").to_string();
    }
    stealth_sim::custom::ground_kind(kind)
        .map_or_else(|| kind.to_string(), |k| k.name().to_string())
}

/// The name of the base a unit starts or lands at (`CustomMission::base_at`).
fn base_name(m: &CustomMission, w: &MissionWorld, b: i16) -> String {
    match m.units.iter().find(|u| u.as_base() == Some(b)) {
        Some(u) => farp_name(m, u),
        None => object_name(w, b.max(0) as usize),
    }
}

/// A placed forward arming and refuelling point's name ("FARP Alpha").
fn farp_name(m: &CustomMission, u: &Unit) -> String {
    format!("FARP {}", m.farp_name(u.id).unwrap_or_default())
}

/// What a unit is called on the map and the cards.
pub(super) fn label_of(m: &CustomMission, u: &Unit, tables: &Tables) -> String {
    if u.is_farp() { farp_name(m, u) } else { unit_name(u, tables) }
}

/// A theater object's name: its place's, else its kind's.
pub(super) fn object_name(w: &MissionWorld, i: usize) -> String {
    let Some(o) = w.objects.get(i) else { return String::new() };
    let place = w.name(o.name as i32);
    let name = if place.is_empty() { w.name(o.shape() as i32) } else { place };
    crate::mission::clean_text(name)
}

/// What a target is called on the cards.
pub(super) fn target_label(
    m: &CustomMission,
    w: &MissionWorld,
    tables: &Tables,
    t: TargetRef,
) -> String {
    match t {
        TargetRef::Unit(id) => m.unit(id).map_or_else(|| "?".into(), |u| label_of(m, u, tables)),
        TargetRef::Object(i) => object_name(w, i.max(0) as usize),
    }
}

/// The editor's window.
pub fn ui(
    ctx: &egui::Context,
    e: &mut Editor,
    data: &GameData,
    tables: &Tables,
    planner: &mut crate::planner::Planner,
    vr: bool,
) -> Outcome {
    let Some(world) = super::world_of(data, &e.mission) else { return Outcome::Close };
    let mut outcome = Outcome::Stay;
    // Escape: a tool back to selecting, else the selection off, else BACK.
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !ctx.egui_wants_keyboard_input() {
        if e.tool != Tool::Select {
            e.tool = Tool::Select;
        } else if e.selected != Selection::None {
            e.selected = Selection::None;
        } else if e.unsaved() {
            e.confirm = Some(Confirm::Leave);
        } else {
            return Outcome::Close;
        }
    }
    let issues = super::issues(&e.mission, world);
    let title = if e.mission.name.is_empty() {
        t!("cust-editor").to_string()
    } else {
        e.mission.name.clone()
    };
    let note = if e.unsaved() { t!("cust-unsaved") } else { "" };
    Panel::new(&title).note(note).window(
        screen_window(ctx, "Custom mission editor", editor_size(ctx)),
        ctx,
        |ui| {
            top_bar(ui, e, &issues, vr, &mut outcome);
            if let Some(c) = e.confirm.as_ref() {
                confirm(ui, e, c.kind(), data, &mut outcome);
            }
            let height = ui.available_height() - 34.0;
            let width = ui.available_width();
            let (left, right) = (300.0, 340.0);
            ui.horizontal_top(|ui| {
                column(ui, "cm left", left, height, |ui| match e.page {
                    Page::Mission => mission_page(ui, e, data),
                    Page::Units => palette(ui, e, tables),
                });
                let map_w =
                    (width - left - right - 4.0 * ui.spacing().item_spacing.x - 8.0).max(200.0);
                map::map(ui, e, world, tables, planner, egui::vec2(map_w, height));
                column(ui, "cm right", right, height, |ui| card(ui, e, data, world, tables));
            });
            issues_line(ui, e, world, tables, &issues);
        },
    );
    outcome
}

impl Confirm {
    fn kind(&self) -> ConfirmKind {
        match *self {
            Confirm::Leave => ConfirmKind::Leave,
            Confirm::Theater(t, era) => ConfirmKind::Theater(t, era),
        }
    }
}

#[derive(Clone, Copy)]
enum ConfirmKind {
    Leave,
    Theater(usize, Era),
}

/// The editor's size: the screen's, up to a limit.
fn editor_size(ctx: &egui::Context) -> egui::Vec2 {
    crate::layout::screen_filling(ctx).min(egui::vec2(1900.0, 1100.0))
}

/// A column `width` wide and `height` high that scrolls.
fn column(ui: &mut egui::Ui, id: &str, width: f32, height: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(width);
            ui.set_max_width(width);
            egui::ScrollArea::vertical()
                .id_salt(id)
                .max_height(height)
                .max_width(width)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width - 14.0);
                    ui.set_max_width(width - 14.0);
                    add(ui)
                });
        },
    );
}

/// The name, SAVE, FLY, EXPORT and BACK.
fn top_bar(ui: &mut egui::Ui, e: &mut Editor, issues: &[Issue], vr: bool, outcome: &mut Outcome) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(t!("cust-name")).color(AMBER));
        crate::text_entry::text_field(
            ui,
            "custom_mission_name",
            &mut e.mission.name,
            store::NAME_MAX,
            crate::text_entry::Charset::Text,
            t!("cust-name.hint"),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let fly = ui
                .add_enabled(
                    issues.is_empty(),
                    big_button(t!("menu-fly")).icon(icon::FLY).primary(),
                )
                .on_disabled_hover_text(t!("cust-fly.issues"));
            if facts(fly, t_lines!("cust-fly.facts")).clicked() {
                *outcome = Outcome::Fly(e.mission.clone());
            }
            if facts(
                ui.add(big_button(t!("cust-export")).icon(icon::DOWNLOAD)),
                t_lines!("cust-export.facts"),
            )
            .clicked()
            {
                e.message = Some(match store::export(&e.mission) {
                    Ok(done) => (done.message(ui.ctx()), false),
                    Err(err) => (format!("{err:#}"), true),
                });
            }
            let named = !e.mission.name.trim().is_empty();
            let save = ui
                .add_enabled(named, big_button(t!("cust-save")).icon(icon::SAVE))
                .on_disabled_hover_text(t!("cust-save.unnamed"));
            if facts(save, t_lines!("cust-save.facts")).clicked() {
                e.mission.name = e.mission.name.trim().to_string();
                match store::save(&e.mission, e.slug.as_deref()) {
                    Ok(slug) => {
                        e.slug = Some(slug);
                        e.saved = Some(e.mission.clone());
                        e.message = Some((t!("cust-saved").to_string(), false));
                    }
                    Err(err) => e.message = Some((format!("{err:#}"), true)),
                }
            }
            if facts(ui.add(big_button(t!("back")).icon(icon::BACK)), t_lines!("back.facts"))
                .clicked()
            {
                if e.unsaved() {
                    e.confirm = Some(Confirm::Leave);
                } else {
                    *outcome = Outcome::Close;
                }
            }
        });
    });
    if vr {
        crate::text_entry::virtual_keyboard(
            ui,
            "custom_mission_name",
            crate::text_entry::field_id("custom_mission_name"),
            &mut e.mission.name,
            store::NAME_MAX,
            crate::text_entry::Charset::Text,
            false,
        );
    }
    if let Some((text, error)) = &e.message {
        ui.label(egui::RichText::new(text).color(if *error { AMBER } else { GREEN }));
    }
}

/// The question of `Confirm`, its answers.
fn confirm(
    ui: &mut egui::Ui,
    e: &mut Editor,
    c: ConfirmKind,
    data: &GameData,
    outcome: &mut Outcome,
) {
    egui::Frame::new().stroke(egui::Stroke::new(1.0, AMBER)).inner_margin(8.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            let (question, yes) = match c {
                ConfirmKind::Leave => (t!("cust-leave-unsaved"), t!("cust-leave")),
                ConfirmKind::Theater(..) => (t!("cust-theater-clears"), t!("cust-change-theater")),
            };
            ui.label(egui::RichText::new(question).color(AMBER));
            if ui.add(big_button(yes).icon(icon::DONE)).clicked() {
                match c {
                    ConfirmKind::Leave => *outcome = Outcome::Close,
                    ConfirmKind::Theater(t, era) => e.set_theater(data, t, era),
                }
                e.confirm = None;
            }
            if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
                e.confirm = None;
            }
        });
    });
}

/// The left column's pages' switch.
fn pages(ui: &mut egui::Ui, e: &mut Editor) {
    let options = [
        (Page::Mission, None, t!("cust-page-mission")),
        (Page::Units, None, t!("cust-page-units")),
    ];
    if let Some(p) = shell::segmented(ui, e.page, &options, 40.0) {
        e.page = p;
    }
    ui.add_space(4.0);
}

/// The mission's theater, era, date, time, weather and theater defences, and its briefing.
fn mission_page(ui: &mut egui::Ui, e: &mut Editor, data: &GameData) {
    pages(ui, e);
    let m = &mut e.mission;
    let theater = m.theater_index().unwrap_or(3);
    section(ui, t!("section-theater"));
    let mut pick = theater;
    egui::ComboBox::from_id_salt("cm theater")
        .selected_text(crate::era::theater_name(theater, m.era))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for i in crate::menu::THEATER_ORDER {
                ui.selectable_value(&mut pick, i, crate::era::theater_name(i, Era::Native));
            }
        });
    section(ui, t!("section-era"));
    let mut era = m.era;
    let th = &data.theaters[theater.min(data.theaters.len() - 1)];
    egui::ComboBox::from_id_salt("cm era")
        .selected_text(crate::era::name(m.era))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for e in std::iter::once(Era::Native).chain(th.periods()) {
                ui.selectable_value(&mut era, e, crate::era::name(e));
            }
        });
    if pick != theater || era != m.era {
        let era = if data.theaters[pick].offers(era) { era } else { Era::Native };
        if m.units.is_empty() && m.bases.is_empty() && m.sam_sites.is_empty() {
            e.set_theater(data, pick, era);
        } else {
            e.confirm = Some(Confirm::Theater(pick, era));
        }
        return;
    }
    section(ui, t!("cust-date"));
    ui.horizontal(|ui| {
        let (y, mo, d) = &mut m.date;
        ui.add(egui::DragValue::new(y).range(1950..=2040).prefix(format!("{} ", t!("cust-year"))));
        ui.add(egui::DragValue::new(mo).range(1..=12).prefix(format!("{} ", t!("cust-month"))));
        let days = match *mo {
            2 if y.is_multiple_of(4) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        ui.add(egui::DragValue::new(d).range(1..=days).prefix(format!("{} ", t!("cust-day"))));
        *d = (*d).min(days);
    });
    section(ui, t!("section-start-time"));
    ui.horizontal(|ui| {
        let (h, min) = &mut m.time;
        ui.add(egui::Slider::new(h, 0..=23).custom_formatter(|v, _| format!("{v:02.0} h")));
        ui.add(egui::DragValue::new(min).range(0..=59).suffix(" min"));
    });
    crate::menu::weather_options(ui, &mut m.weather, &mut m.cloud_cover, &mut m.wind);
    section(ui, t!("cust-defences"));
    facts(
        shell::switch(ui, &mut m.theater_defences, t!("cust-defences.switch")),
        t_lines!("cust-defences.facts"),
    );
    section(ui, t!("cust-briefing"));
    ui.add(
        egui::TextEdit::multiline(&mut m.briefing)
            .desired_rows(6)
            .desired_width(f32::INFINITY)
            .hint_text(egui::RichText::new(t!("cust-briefing.hint")).color(DIM)),
    );
    ui.add_space(8.0);
    dim(ui, t!("cust-help-mission"));
}

/// The units to place, by side and kind.
fn palette(ui: &mut egui::Ui, e: &mut Editor, tables: &Tables) {
    pages(ui, e);
    let sides = [(Side::Blue, None, t!("cust-blue")), (Side::Red, None, t!("cust-red"))];
    if let Some(s) = shell::segmented(ui, e.side, &sides, 40.0) {
        e.side = s;
    }
    ui.add_space(4.0);
    let categories = [
        (Category::Player, t!("cust-cat-player")),
        (Category::Aircraft, t!("cust-cat-aircraft")),
        (Category::Helicopters, t!("cust-cat-helicopters")),
        (Category::AirDefence, t!("cust-cat-air-defence")),
        (Category::Armour, t!("cust-cat-armour")),
        (Category::Ships, t!("cust-cat-ships")),
        (Category::Structures, t!("cust-cat-structures")),
        (Category::Rescue, t!("cust-cat-rescue")),
    ];
    ui.horizontal_wrapped(|ui| {
        for (c, name) in categories {
            ui.selectable_value(&mut e.category, c, egui::RichText::new(name).size(15.0));
        }
    });
    ui.separator();
    let year = e.mission.date.0;
    let item =
        |ui: &mut egui::Ui, tool: &mut Tool, p: Placing, name: &str, colour: egui::Color32| {
            let on = *tool == Tool::Place(p.clone());
            if ui.selectable_label(on, egui::RichText::new(name).color(colour)).clicked() {
                *tool = if on { Tool::Select } else { Tool::Place(p) };
            }
        };
    let colour = if e.side == Side::Blue {
        crate::map_draw::FRIENDLY_BLUE
    } else {
        crate::map_draw::MISSILE_RED
    };
    match e.category {
        Category::Player => {
            if e.mission.player().is_some() {
                dim(ui, t!("cust-player-placed"));
            }
            for a in AircraftKind::ALL {
                item(ui, &mut e.tool, Placing::Player(a), a.name(), crate::map_draw::ENGAGE_YELLOW);
            }
        }
        Category::Aircraft | Category::Helicopters => {
            let heli = e.category == Category::Helicopters;
            // The side's own types first, those of the date's years.
            let mut other = false;
            for p in plane_types(tables, heli, e.side, year) {
                let theirs = p.friendly != (e.side == Side::Blue);
                if theirs && !other {
                    other = true;
                    ui.add_space(4.0);
                    dim(ui, t!("cust-other-side-types"));
                }
                let c = if in_service(p.years, year) { colour } else { colour.gamma_multiply(0.6) };
                item(ui, &mut e.tool, Placing::Aircraft(p.id.clone()), &p.name, c);
            }
        }
        Category::Rescue => {
            if e.mission.units.iter().any(Unit::is_soldier) {
                dim(ui, t!("cust-soldier-placed"));
            }
            let friendly = crate::map_draw::FRIENDLY_BLUE;
            item(ui, &mut e.tool, Placing::Soldier, t!("cust-soldier"), friendly);
            ui.add_space(6.0);
            dim(ui, t!("cust-soldier-help"));
        }
        Category::AirDefence | Category::Armour | Category::Ships | Category::Structures => {
            let kinds = stealth_sim::custom::placeable_kinds(e.side == Side::Blue);
            for k in kinds.into_iter().filter(|k| match e.category {
                Category::Structures => k.structure(),
                Category::Armour => k.armour() || k.supply(),
                Category::Ships => k.ship(),
                _ => !k.structure() && !k.armour() && !k.supply() && !k.ship(),
            }) {
                let name = kind_label(k, e.side);
                item(ui, &mut e.tool, Placing::Ground(k), &name, colour);
            }
            if e.category == Category::AirDefence && e.side == Side::Red {
                ui.add_space(6.0);
                dim(ui, t!("cust-red-sam-sites"));
            }
        }
    }
    ui.add_space(8.0);
    dim(
        ui,
        if matches!(e.tool, Tool::Place(_)) {
            t!("cust-help-place")
        } else {
            t!("cust-help-units")
        },
    );
}

/// The selection's card.
fn card(ui: &mut egui::Ui, e: &mut Editor, data: &GameData, world: &MissionWorld, tables: &Tables) {
    match e.selected {
        Selection::None => {
            ui.label(egui::RichText::new(t!("cust-nothing-selected")).color(BRIGHT));
            dim(ui, t!("cust-help-select"));
            targets_summary(ui, e, world, tables);
        }
        Selection::Object(i) => object_card(ui, e, world, tables, i),
        Selection::Unit(id) => {
            aground(ui, e, data, id);
            unit_card(ui, e, world, tables, id);
        }
    }
}

/// Says so where ship `id` or its route is on land, or what belongs on land in the water.
fn aground(ui: &mut egui::Ui, e: &Editor, data: &GameData, id: u32) {
    let Some(u) = e.mission.unit(id) else { return };
    let UnitKind::Ground { kind, .. } = &u.kind else { return };
    let theater = e.mission.theater_index().and_then(|t| data.theaters.get(t));
    let Some(theater) = theater else { return };
    let ship = match stealth_sim::custom::ground_kind(kind) {
        Some(k) => k.ship(),
        None if u.is_soldier() => false,
        None => return,
    };
    let way = u.route.iter().map(|w| (w.x, w.y));
    let wrong = if ship {
        std::iter::once((u.x, u.y)).chain(way).any(|(x, y)| !theater.is_water(x, y))
    } else {
        theater.is_water(u.x, u.y)
    };
    if wrong {
        let why = if ship { t!("cust-ship-aground") } else { t!("cust-in-water") };
        ui.label(egui::RichText::new(why).color(crate::map_draw::ENGAGE_YELLOW));
    }
}

/// The primary and secondary targets, listed.
fn targets_summary(ui: &mut egui::Ui, e: &Editor, world: &MissionWorld, tables: &Tables) {
    for (title, list) in [
        (t!("cust-primary"), &e.mission.primary),
        (t!("cust-secondary-optional"), &e.mission.secondary),
    ] {
        section(ui, title);
        if list.is_empty() {
            dim(ui, t!("cust-briefing-none"));
        }
        for &t in list {
            let name = target_label(&e.mission, world, tables, t);
            let line = match e.mission.defended(t) {
                Some(minutes) => t!("cust-defend-row", target = name, minutes = minutes).into(),
                None => name,
            };
            ui.label(egui::RichText::new(line).color(GREEN));
        }
    }
}

/// Target `t` belongs to the player's side (or to nobody): one to defend rather than destroy.
fn friendly(m: &CustomMission, world: &MissionWorld, t: TargetRef) -> bool {
    match t {
        TargetRef::Unit(id) => m.unit(id).is_some_and(|u| u.side == Side::Blue),
        TargetRef::Object(i) => m.owner(world, i.max(0) as usize) != Owner::Red,
    }
}

/// PRIMARY / SECONDARY switches of a target, and whether it is to be defended (what is on the
/// player's side is, unless its author says otherwise).
fn target_switches(ui: &mut egui::Ui, m: &mut CustomMission, world: &MissionWorld, t: TargetRef) {
    let friendly = friendly(m, world, t);
    let was = m.primary.contains(&t) || m.secondary.contains(&t);
    section(ui, t!("cust-target"));
    // (One that is a target already keeps its switches, to be taken off.)
    if !was && m.units.iter().any(Unit::is_soldier) {
        dim(ui, t!("cust-soldier-only-target"));
        return;
    }
    for (primary, label) in [(true, t!("cust-primary")), (false, t!("cust-secondary-optional"))] {
        let list = if primary { &mut m.primary } else { &mut m.secondary };
        let mut on = list.contains(&t);
        if shell::switch(ui, &mut on, label).clicked() {
            list.retain(|x| *x != t);
            if on {
                list.push(t);
                // A target is one or the other.
                let other = if primary { &mut m.secondary } else { &mut m.primary };
                other.retain(|x| *x != t);
            }
        }
    }
    let target = m.primary.contains(&t) || m.secondary.contains(&t);
    if target && !was && friendly {
        m.set_defended(t, Some(DEFEND_MIN));
    } else if !target {
        m.set_defended(t, None);
    }
    let minutes = m.defended(t);
    if !target || !friendly && minutes.is_none() {
        return;
    }
    let mut on = minutes.is_some();
    let switch = shell::switch(ui, &mut on, t!("cust-defend"));
    if switch.clicked() {
        m.set_defended(t, on.then_some(DEFEND_MIN));
    }
    facts(switch, t_lines!("cust-defend.facts"));
    if let Some(mut minutes) = m.defended(t)
        && ui.add(egui::DragValue::new(&mut minutes).range(1..=DEFEND_MAX).suffix(" min")).changed()
    {
        m.set_defended(t, Some(minutes));
    }
}

/// An airfield's side, a SAM site's radar, a place as a target.
fn object_card(ui: &mut egui::Ui, e: &mut Editor, world: &MissionWorld, tables: &Tables, i: usize) {
    let Some(o) = world.objects.get(i).copied() else { return };
    ui.label(egui::RichText::new(object_name(world, i)).size(20.0).color(BRIGHT));
    let base = stealth_mission::custom::is_base(o.flags);
    let site = stealth_mission::custom::site_slots(world).contains(&i);
    let kind = if o.flags & F::CARRIER != 0 {
        t!("mt-carrier")
    } else if o.flags & F::FARP != 0 {
        t!("mt-farp")
    } else if base {
        t!("mt-airfield")
    } else if site {
        t!("cust-sam-site")
    } else {
        t!("cust-place")
    };
    dim(ui, kind);
    if base {
        section(ui, t!("cust-owner"));
        let owner = e.mission.owner(world, i);
        let options = [
            (Owner::Blue, None, t!("cust-blue")),
            (Owner::Red, None, t!("cust-red")),
            (Owner::Neutral, None, t!("mt-neutral")),
        ];
        if let Some(o) = shell::segmented(ui, owner, &options, 40.0) {
            e.mission.set_owner(world, i, o);
        }
    }
    if site {
        section(ui, t!("cust-sam-radar"));
        let stock = (o.unit_type > 0).then_some(o.unit_type);
        let chosen =
            e.mission.sam_sites.iter().find(|s| s.object as usize == i).map(|s| s.radar.clone());
        let current = match (&chosen, stock) {
            (Some(r), _) => tables.radar_name(r),
            (None, Some(_)) if e.mission.theater_defences => t!("cust-site-theater").to_string(),
            _ => t!("cust-site-off").to_string(),
        };
        let mut pick: Option<Option<String>> = None;
        egui::ComboBox::from_id_salt("cm site radar")
            .selected_text(current)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                if ui.selectable_label(chosen.is_none(), t!("cust-site-off")).clicked() {
                    pick = Some(None);
                }
                for r in &tables.radars {
                    if ui.selectable_label(chosen.as_deref() == Some(&r.id), &r.name).clicked() {
                        pick = Some(Some(r.id.clone()));
                    }
                }
            });
        if let Some(p) = pick {
            e.mission.sam_sites.retain(|s| s.object as usize != i);
            if let Some(radar) = p {
                e.mission.sam_sites.push(SamSite { object: i as i16, radar });
            }
        }
        dim(ui, t!("cust-site-help"));
    }
    target_switches(ui, &mut e.mission, world, TargetRef::Object(i as i16));
}

/// A unit's card: its kind, side, count, start, delay, target switches and route.
fn unit_card(ui: &mut egui::Ui, e: &mut Editor, world: &MissionWorld, tables: &Tables, id: u32) {
    let Some(u) = e.mission.unit(id).cloned() else {
        e.selected = Selection::None;
        return;
    };
    ui.label(egui::RichText::new(label_of(&e.mission, &u, tables)).size(20.0).color(BRIGHT));
    let player = u.kind.is_player();
    if player {
        dim(ui, t!("cust-player-unit"));
    }
    if u.is_soldier() {
        soldier_card(ui, e, world, tables, id);
        return;
    }
    // Side (the enemy's SAM systems are the enemy's only).
    let ground = match &u.kind {
        UnitKind::Ground { kind, .. } => stealth_sim::custom::ground_kind(kind),
        _ => None,
    };
    let sam = ground.is_some_and(|k| k.radar_sam() || k.sam_site().is_some());
    if !player && !sam {
        section(ui, t!("cust-side"));
        let sides = [(Side::Blue, None, t!("cust-blue")), (Side::Red, None, t!("cust-red"))];
        if let Some(s) = shell::segmented(ui, u.side, &sides, 40.0) {
            if let Some(u) = e.mission.unit_mut(id) {
                u.side = s;
            }
            e.snap(id, world, tables);
        }
    }
    // Kind and count.
    type_box(ui, e, world, tables, id);
    if let Some(m) = e.mission.unit_mut(id) {
        match &mut m.kind {
            UnitKind::Aircraft { count, .. } => {
                shell::count_picker(
                    ui,
                    count,
                    1,
                    stealth_mission::custom::MAX_COUNT,
                    t!("cust-count"),
                );
            }
            UnitKind::Player { wingmen, .. } => {
                shell::count_picker(ui, wingmen, 0, 3, t!("cust-wingmen"));
            }
            UnitKind::Ground { kind, count } => {
                let ground = stealth_sim::custom::ground_kind(kind);
                if ground.is_some_and(|k| k.mobile() && !k.ship()) {
                    // (A number field: eight cells would not fit the card.)
                    ui.horizontal(|ui| {
                        let max = stealth_mission::custom::MAX_VEHICLES;
                        ui.add(egui::DragValue::new(count).range(1..=max));
                        ui.label(egui::RichText::new(t!("cust-vehicles")).color(BRIGHT));
                    });
                }
            }
        }
    }
    let Some(u) = e.mission.unit(id).cloned() else { return };
    // Start.
    if u.kind.is_air() {
        section(ui, t!("cust-start"));
        let now = match u.start {
            Start::Airborne { .. } => 0,
            Start::Ground { .. } => 1,
            Start::Carrier { .. } => 2,
        };
        let options = [
            (0, None, t!("cust-start-air")),
            (1, None, t!("cust-start-ground")),
            (2, None, t!("cust-start-carrier")),
        ];
        if let Some(k) = shell::segmented(ui, now, &options, 40.0) {
            if let Some(u) = e.mission.unit_mut(id) {
                u.start = match k {
                    0 => Start::default(),
                    1 => Start::Ground { base: -1 },
                    _ => Start::Carrier { base: -1 },
                };
            }
            e.snap(id, world, tables);
        }
        if let Some(b) = e.mission.unit(id).and_then(|u| u.start.base()) {
            dim(ui, t!("cust-starts-at", base = base_name(&e.mission, world, b)));
        }
        if let Some(u) = e.mission.unit_mut(id) {
            match &mut u.start {
                Start::Airborne { alt_ft, kts } => {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(alt_ft)
                                .range(100..=50000)
                                .speed(100)
                                .suffix(" ft"),
                        );
                        ui.add(egui::DragValue::new(kts).range(60..=1200).speed(5).suffix(" kt"));
                    });
                }
                Start::Ground { .. } | Start::Carrier { .. } => {}
            }
        }
    }
    // (A forward point lies one way, from the start on.)
    if !u.is_farp() {
        heading_box(ui, e, tables, id);
    }
    if let Some(u) = e.mission.unit_mut(id).filter(|u| !u.is_farp()) {
        section(ui, t!("cust-delay"));
        ui.add(egui::DragValue::new(&mut u.delay_min).range(0..=600).suffix(" min"));
    }
    if !player {
        target_switches(ui, &mut e.mission, world, TargetRef::Unit(id));
    }
    route_card(ui, e, world, tables, id);
    delete_button(ui, e, world, tables, id);
}

/// The waiting soldier's card: how he waits and which way he faces, nothing else is his to set.
fn soldier_card(ui: &mut egui::Ui, e: &mut Editor, world: &MissionWorld, tables: &Tables, id: u32) {
    dim(ui, t!("cust-soldier-help"));
    section(ui, t!("cust-waiting-soldier"));
    for (pose, label) in [
        (WaitingSoldier::Lookout, t!("cust-soldier-lookout")),
        (WaitingSoldier::Kneeling, t!("cust-soldier-kneeling")),
        (WaitingSoldier::Waving, t!("cust-soldier-waving")),
    ] {
        ui.selectable_value(&mut e.mission.waiting_soldier, pose, label);
    }
    heading_box(ui, e, tables, id);
    delete_button(ui, e, world, tables, id);
}

/// Takes unit `id` out of the mission.
fn delete_button(
    ui: &mut egui::Ui,
    e: &mut Editor,
    world: &MissionWorld,
    tables: &Tables,
    id: u32,
) {
    ui.add_space(10.0);
    if ui.add(big_button(t!("cust-delete-unit")).icon(icon::DELETE)).clicked() {
        let base = e.mission.unit(id).and_then(Unit::as_base);
        e.mission.remove_unit(id);
        e.leave_base(base, world, tables);
        e.selected = Selection::None;
        e.tool = Tool::Select;
    }
}

/// Which way a unit faces: a compass to turn it on and the number.
fn heading_box(ui: &mut egui::Ui, e: &mut Editor, tables: &Tables, id: u32) {
    let runway = tables.runway(e.mission.theater_index());
    let Some(u) = e.mission.unit_mut(id) else { return };
    let (mut heading, editable) = compass::facing(u, runway);
    let was = heading;
    section(ui, t!("cust-heading"));
    ui.horizontal(|ui| {
        compass::dial(ui, &mut heading, editable, map::unit_colour(u));
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(compass::label(heading)).size(18.0).color(BRIGHT));
            if editable {
                ui.add(egui::DragValue::new(&mut heading).range(0..=359).suffix("°"));
            }
        });
    });
    if editable && heading != was {
        u.heading = heading;
    }
}

/// A unit's type, to choose another: the player's aircraft, an AI aircraft's, a ground unit's.
fn type_box(ui: &mut egui::Ui, e: &mut Editor, world: &MissionWorld, tables: &Tables, id: u32) {
    let Some(u) = e.mission.unit(id).cloned() else { return };
    let year = e.mission.date.0;
    let (title, now) = match &u.kind {
        UnitKind::Aircraft { ty, .. } => {
            (t!("cust-type"), tables.plane(ty).map_or_else(|| ty.clone(), |p| p.name.clone()))
        }
        UnitKind::Player { aircraft, .. } => (
            t!("cust-aircraft"),
            AircraftKind::parse(aircraft).unwrap_or_default().name().to_string(),
        ),
        UnitKind::Ground { kind, .. } => (
            t!("cust-type"),
            stealth_sim::custom::ground_kind(kind)
                .map_or_else(|| kind.clone(), |k| kind_label(k, u.side)),
        ),
    };
    section(ui, title);
    let mut pick = None;
    egui::ComboBox::from_id_salt(("cm type", id))
        .selected_text(now)
        .width(ui.available_width())
        .height(420.0)
        .show_ui(ui, |ui| match &u.kind {
            UnitKind::Aircraft { ty, count } => {
                for heli in [false, true] {
                    for p in plane_types(tables, heli, u.side, year) {
                        let own = p.friendly == (u.side == Side::Blue) && in_service(p.years, year);
                        let colour = if own { GREEN } else { DIM };
                        let name = egui::RichText::new(&p.name).color(colour);
                        if ui.selectable_label(*ty == p.id, name).clicked() {
                            pick = Some(UnitKind::Aircraft { ty: p.id.clone(), count: *count });
                        }
                    }
                    if !heli {
                        ui.separator();
                    }
                }
            }
            UnitKind::Player { aircraft, wingmen } => {
                let current = AircraftKind::parse(aircraft).unwrap_or_default();
                for k in AircraftKind::ALL {
                    if ui.selectable_label(k == current, k.name()).clicked() {
                        pick =
                            Some(UnitKind::Player { aircraft: k.id().into(), wingmen: *wingmen });
                    }
                }
            }
            UnitKind::Ground { kind, count } => {
                for k in stealth_sim::custom::placeable_kinds(u.side == Side::Blue) {
                    let id = kind_id(k);
                    if ui.selectable_label(*kind == id, kind_label(k, u.side)).clicked() {
                        pick = Some(UnitKind::Ground { kind: id, count: *count });
                    }
                }
            }
        });
    if let Some(kind) = pick.filter(|k| *k != u.kind) {
        e.retype(id, kind, world, tables);
    }
}

/// A unit's route: its waypoints with their actions, ADD WAYPOINTS, LOOP.
fn route_card(ui: &mut egui::Ui, e: &mut Editor, world: &MissionWorld, tables: &Tables, id: u32) {
    let Some(u) = e.mission.unit(id).cloned() else { return };
    // A building stands; a missile battery too.
    if let UnitKind::Ground { kind, .. } = &u.kind
        && !stealth_sim::custom::ground_kind(kind).is_some_and(|k| k.mobile())
    {
        return;
    }
    section(ui, t!("cust-route"));
    let air = u.kind.is_air();
    let adding = e.tool == Tool::Route(id);
    let label = if adding { t!("cust-adding-waypoints") } else { t!("cust-add-waypoints") };
    if facts(
        shell::button(ui, Some(icon::PLAN_ROUTE), label, adding, 40.0, None),
        t_lines!("cust-add-waypoints.facts"),
    )
    .clicked()
    {
        e.tool = if adding { Tool::Select } else { Tool::Route(id) };
    }
    if !u.kind.is_player()
        && let Some(m) = e.mission.unit_mut(id)
    {
        let mut looped = m.looped;
        if facts(shell::switch(ui, &mut looped, t!("cust-loop")), t_lines!("cust-loop.facts"))
            .clicked()
        {
            m.looped = looped;
        }
    }
    let heli = helicopter(&u.kind, tables);
    // The bases it may land at, and their names.
    let bases: Vec<(i16, BaseAt)> = e
        .mission
        .bases(world)
        .into_iter()
        .filter_map(|b| Some((b, e.mission.base_at(world, b)?)))
        .collect();
    let names: Vec<(i16, String)> =
        bases.iter().map(|&(b, _)| (b, base_name(&e.mission, world, b))).collect();
    let mut remove = None;
    let mut pick = None;
    let kinds: &[&str] = if air { &Action::KINDS } else { &["continue", "hold"] };
    for k in 0..u.route.len() {
        let target = match u.route[k].action {
            Action::Attack(t) => Some(target_label(&e.mission, world, tables, t)),
            _ => None,
        };
        let Some(w) = e.mission.unit_mut(id).and_then(|u| u.route.get_mut(k)) else { break };
        egui::Frame::new()
            .stroke(egui::Stroke::new(1.0, crate::menu::FRAME))
            .inner_margin(4.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{}", k + 1)).color(AMBER).monospace());
                    let mut kind = w.action.kind();
                    egui::ComboBox::from_id_salt(("cm action", id, k))
                        .selected_text(t!(&format!("cust-action-{}", kind.replace('_', "-"))))
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for &a in kinds {
                                ui.selectable_value(
                                    &mut kind,
                                    a,
                                    t!(&format!("cust-action-{}", a.replace('_', "-"))),
                                );
                            }
                        });
                    if kind != w.action.kind() {
                        w.action = match kind {
                            "attack" => Action::Attack(TargetRef::Unit(u32::MAX)),
                            "cap" => Action::Cap { minutes: 20, radius_km: 40 },
                            "armed_recon" => Action::ArmedRecon { minutes: 15, radius_km: 20 },
                            "sead" => Action::Sead { minutes: 20, radius_km: 60 },
                            "hold" => Action::Hold { minutes: 5 },
                            "land" => {
                                // (No aeroplane lands at the helicopters' forward points.)
                                let base = bases
                                    .iter()
                                    .filter(|b| heli || b.1.flags & F::FARP == 0)
                                    .min_by_key(|(_, o)| {
                                        ((o.x - w.x) as i64).pow(2) + ((o.y - w.y) as i64).pow(2)
                                    })
                                    .copied();
                                if let Some((_, at)) = base {
                                    (w.x, w.y) = (at.x, at.y);
                                }
                                Action::Land { base: base.map_or(-1, |b| b.0) }
                            }
                            _ => Action::Continue,
                        };
                        if matches!(w.action, Action::Attack(_)) {
                            pick = Some(k);
                        }
                    }
                    if ui.small_button("x").on_hover_text(t!("cust-remove-waypoint")).clicked() {
                        remove = Some(k);
                    }
                });
                match &mut w.action {
                    Action::Cap { minutes, radius_km }
                    | Action::ArmedRecon { minutes, radius_km }
                    | Action::Sead { minutes, radius_km } => {
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(minutes).range(1..=600).suffix(" min"));
                            ui.add(egui::DragValue::new(radius_km).range(1..=160).suffix(" km"));
                        });
                    }
                    Action::Hold { minutes } => {
                        ui.add(egui::DragValue::new(minutes).range(1..=600).suffix(" min"));
                    }
                    Action::Attack(_) => {
                        ui.horizontal(|ui| {
                            let name = target
                                .clone()
                                .filter(|s| s != "?")
                                .unwrap_or_else(|| t!("cust-no-target").into());
                            ui.label(egui::RichText::new(name).color(GREEN));
                            if ui.small_button(t!("cust-pick")).clicked() {
                                pick = Some(k);
                            }
                        });
                    }
                    Action::Land { base } => {
                        let name = names.iter().find(|n| n.0 == *base).map(|n| n.1.clone());
                        dim(ui, t!("cust-lands-at", base = name.unwrap_or_else(|| "?".into())));
                    }
                    Action::Continue => {}
                }
                if air {
                    ui.horizontal(|ui| {
                        let mut set = w.alt_ft.is_some();
                        if ui.checkbox(&mut set, t!("cust-altitude")).changed() {
                            w.alt_ft = set.then_some(10000);
                        }
                        if let Some(alt) = w.alt_ft.as_mut() {
                            ui.add(
                                egui::DragValue::new(alt)
                                    .range(100..=50000)
                                    .speed(100)
                                    .suffix(" ft"),
                            );
                        }
                    });
                }
            });
    }
    if let Some(k) = remove
        && let Some(u) = e.mission.unit_mut(id)
    {
        u.route.remove(k);
        if u.route.len() < 2 {
            u.looped = false;
        }
    }
    if let Some(k) = pick {
        e.tool = Tool::PickTarget(id, k);
    }
    if matches!(e.tool, Tool::PickTarget(t, _) if t == id) {
        ui.label(egui::RichText::new(t!("cust-help-pick")).color(AMBER));
    }
}

/// A type of these service years flies in `year`.
fn in_service(y: stealth_formats::Years, year: u16) -> bool {
    year >= y.from && y.to.is_none_or(|t| year <= t)
}

/// What keeps the mission from flying, under the map.
fn issues_line(
    ui: &mut egui::Ui,
    e: &Editor,
    world: &MissionWorld,
    tables: &Tables,
    issues: &[Issue],
) {
    ui.horizontal_wrapped(|ui| {
        if issues.is_empty() {
            ui.label(egui::RichText::new(t!("cust-ready")).color(GREEN));
            return;
        }
        ui.label(egui::RichText::new(t!("cust-issues")).color(AMBER));
        for i in issues {
            let text = match i {
                Issue::NoPlayer => t!("cust-issue-no-player").to_string(),
                Issue::TwoPlayers => t!("cust-issue-two-players").to_string(),
                Issue::NoPrimary => t!("cust-issue-no-primary").to_string(),
                Issue::MissingTarget(_) => t!("cust-issue-missing-target").to_string(),
                Issue::NoBase(id) | Issue::EnemyBase(id) => {
                    let name =
                        e.mission.unit(*id).map_or_else(String::new, |u| unit_name(u, tables));
                    let id = if matches!(i, Issue::NoBase(_)) {
                        "cust-issue-no-base"
                    } else {
                        "cust-issue-enemy-base"
                    };
                    t!(id, unit = name)
                }
                Issue::PlayerLoop => t!("cust-issue-player-loop").to_string(),
                Issue::Theater => t!("cust-issue-theater").to_string(),
                Issue::TwoSoldiers => t!("cust-issue-two-soldiers").to_string(),
                Issue::SoldierNotOnlyTarget => t!("cust-issue-soldier-target").to_string(),
                Issue::SoldierSettings(_) => t!("cust-issue-soldier-settings").to_string(),
                Issue::SoldierNoHelicopter => t!("cust-issue-soldier-helicopter").to_string(),
            };
            ui.label(egui::RichText::new(format!("• {text}")).color(AMBER));
        }
        let _ = world;
    });
}

/// A waypoint for a click at map point (x, y) on a route: an aircraft's at an airfield there
/// lands at it when it is the last.
pub(super) fn waypoint_at(x: i32, y: i32) -> Waypoint {
    Waypoint::at(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The soldier comes as the only objective, once, and a mission with him is flyable with a
    /// helicopter only.
    #[test]
    fn a_placed_soldier_is_the_only_objective() {
        let data = stealth_host::theater::game_data().expect("mission data");
        let tables = Tables::load(&data);
        let mut e = Editor::blank();
        let world = super::super::world_of(&data, &e.mission).expect("a theater").clone();
        e.place(&Placing::Player(AircraftKind::parse("uh60").unwrap()), 9000, 9000, &tables);
        e.place(&Placing::Ground(GroundKind::T72), 9100, 9100, &tables);
        e.mission.primary = vec![TargetRef::Unit(2)];
        e.place(&Placing::Soldier, 9000, 9002, &tables);
        e.place(&Placing::Soldier, 9000, 9004, &tables);
        assert_eq!(e.mission.units.len(), 3);
        assert_eq!(e.mission.primary, [TargetRef::Unit(3)]);
        assert_eq!(super::super::issues(&e.mission, &world), []);
        e.mission.units[0].kind = UnitKind::Player { aircraft: "f117".into(), wingmen: 0 };
        e.mission.secondary = vec![TargetRef::Unit(2)];
        e.mission.units[2].delay_min = 5;
        assert_eq!(
            super::super::issues(&e.mission, &world),
            [Issue::SoldierNotOnlyTarget, Issue::SoldierSettings(3), Issue::SoldierNoHelicopter]
        );
    }

    /// Another type keeps what it can of a placed unit: a helicopter starts low and slow and
    /// snaps to its own bases, a building loses the route and the column of the tanks it was.
    #[test]
    fn a_placed_unit_becomes_another_type() {
        let data = stealth_host::theater::game_data().expect("mission data");
        let tables = Tables::load(&data);
        let mut e = Editor::blank();
        let world = super::super::world_of(&data, &e.mission).expect("a theater").clone();
        let plane = tables.planes.iter().find(|p| !p.helicopter).unwrap().id.clone();
        let heli = tables.planes.iter().find(|p| p.helicopter).unwrap().id.clone();
        e.place(&Placing::Aircraft(plane.clone()), 9000, 9000, &tables);
        e.retype(1, UnitKind::Aircraft { ty: heli, count: 2 }, &world, &tables);
        assert_eq!(e.mission.units[0].start, Start::Airborne { alt_ft: 1500, kts: 120 });
        e.retype(1, UnitKind::Aircraft { ty: plane, count: 2 }, &world, &tables);
        assert_eq!(e.mission.units[0].start, Start::default());

        e.place(&Placing::Ground(GroundKind::T72), 9100, 9100, &tables);
        let u = e.mission.unit_mut(2).unwrap();
        (u.route, u.looped) = (vec![waypoint_at(9200, 9200), waypoint_at(9300, 9200)], true);
        e.retype(2, UnitKind::Ground { kind: "T90".into(), count: 4 }, &world, &tables);
        assert_eq!(e.mission.units[1].route.len(), 2);
        e.retype(2, UnitKind::Ground { kind: "FuelDepot".into(), count: 4 }, &world, &tables);
        let u = &e.mission.units[1];
        assert_eq!(u.kind, UnitKind::Ground { kind: "FuelDepot".into(), count: 1 });
        assert!(u.route.is_empty() && !u.looped);
    }
}
