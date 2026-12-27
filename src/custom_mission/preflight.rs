//! Before a custom mission is flown: what it is about, the stores its aircraft takes and how it
//! starts on an airfield (lined up on the runway or on the apron, there running or cold), as the
//! single mission screen offers them.

use bevy::prelude::ResMut;
use bevy_egui::egui;
use stealth_i18n::{t, t_lines};
use stealth_mission::Mission;
use stealth_mission::custom::CustomMission;

use super::launch;
use crate::layout::{Split, screen_window};
use crate::loadout::{LOADOUT_SIZE, LoadoutWindow, PlannedLoadout, editor, needs_equipment};
use crate::menu::{AMBER, BRIGHT, DIM, GREEN, Panel, big_button, facts, icon};
use crate::mission::{MissionData, clean_text};
use crate::settings::Settings;

/// A custom mission about to be flown.
pub struct Preflight {
    pub mission: CustomMission,
    /// The mission it is flown as (its briefing, what its stores fit).
    pub flown: Mission,
    pub loadout: PlannedLoadout,
    /// On the apron (not lined up on the runway), and there with everything off
    /// (`Settings::apron_start`, `Settings::cold_start`).
    pub apron_start: bool,
    pub cold_start: bool,
    window: LoadoutWindow,
}

/// What the player did with it.
pub enum Answer {
    Stay,
    Back,
    Fly,
}

impl Preflight {
    pub fn new(
        mission: CustomMission,
        data: &MissionData,
        settings: &Settings,
    ) -> anyhow::Result<Self> {
        let flown = launch::mission(&mission, data)?;
        let (aircraft, _) = launch::player_aircraft(&mission);
        Ok(Self {
            loadout: PlannedLoadout::remembered(&flown, aircraft),
            mission,
            flown,
            apron_start: settings.apron_start,
            cold_start: settings.cold_start,
            window: LoadoutWindow::default(),
        })
    }

    /// It starts on an airfield with an apron (not in the air, on a carrier or at a FARP).
    fn on_airfield(&self) -> bool {
        let m = &self.flown;
        m.custom.as_ref().is_none_or(|c| c.airborne.is_none())
            && crate::mission::has_apron(m, m.takeoff.object_index.max(0) as usize)
    }
}

/// The screen.
pub fn ui(
    ctx: &egui::Context,
    p: &mut Preflight,
    (liveries, livery_editor): (
        &mut ResMut<crate::livery::Liveries>,
        &mut crate::livery::LiveryEditor,
    ),
) -> Answer {
    let mut answer = Answer::Stay;
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return Answer::Back;
    }
    let aircraft = p.loadout.aircraft;
    let title = clean_text(&p.flown.briefing.title);
    Panel::new(&title).note(aircraft.name().to_ascii_uppercase()).window(
        screen_window(ctx, "Custom mission preflight", LOADOUT_SIZE),
        ctx,
        |ui| {
            let split = Split::new(ui, "custom preflight");
            split.body_sized(ui, |ui, room| {
                let top = ui.cursor().top();
                briefing(ui, &p.flown);
                if p.on_airfield() {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 20.0;
                        crate::menu::lined_up_switch(ui, &mut p.apron_start);
                        if p.apron_start && aircraft.cold_startable() {
                            crate::menu::cold_start_switch(ui, &mut p.cold_start);
                        }
                    });
                }
                let m = &p.mission;
                let place = Some((m.theater.as_str(), m.era));
                crate::livery::livery_row(ui, liveries, livery_editor, aircraft, place);
                ui.add_space(8.0);
                let left = (room - (ui.cursor().top() - top)).max(240.0);
                editor(ui, &mut p.window, &mut p.loadout, &p.flown, left, &|_| None);
            });
            split.footer(ui, |ui| {
                crate::menu::footer_rule(ui);
                if p.loadout.is_own(&p.flown) && !needs_equipment(&p.flown) {
                    ui.label(egui::RichText::new(t!("loadout-own")).small().color(DIM));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if facts(
                        ui.add(big_button(t!("back")).icon(icon::BACK)),
                        t_lines!("back.facts"),
                    )
                    .clicked()
                    {
                        answer = Answer::Back;
                    }
                    if facts(
                        ui.add(big_button(t!("loadout-briefed")).icon(icon::BRIEFED)),
                        t_lines!("loadout-briefed.facts"),
                    )
                    .clicked()
                    {
                        p.loadout = PlannedLoadout::of(&p.flown, aircraft);
                    }
                    if facts(
                        ui.add(big_button(t!("loadout-clear")).icon(icon::CLEAR)),
                        t_lines!("loadout-clear.facts"),
                    )
                    .clicked()
                    {
                        p.loadout.stores.iter_mut().for_each(|s| *s = None);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if facts(
                            ui.add(big_button(t!("menu-fly")).icon(icon::FLY).primary()),
                            t_lines!("cust-fly.facts"),
                        )
                        .clicked()
                        {
                            answer = Answer::Fly;
                        }
                    });
                });
            });
        },
    );
    answer
}

/// What the mission is about, briefly: its text, targets and bases.
fn briefing(ui: &mut egui::Ui, m: &Mission) {
    let b = &m.briefing;
    if !b.primary_summary.trim().is_empty() {
        egui::ScrollArea::vertical().id_salt("preflight briefing").max_height(90.0).show(
            ui,
            |ui| {
                ui.label(egui::RichText::new(clean_text(&b.primary_summary)).color(BRIGHT));
            },
        );
    }
    for (text, colour) in [
        (&b.primary_objective, AMBER),
        (&b.secondary_objective, GREEN),
        (&b.depart_line, DIM),
        (&b.weather_line, DIM),
    ] {
        if !text.trim().is_empty() {
            ui.label(egui::RichText::new(clean_text(text)).small().color(colour));
        }
    }
}
