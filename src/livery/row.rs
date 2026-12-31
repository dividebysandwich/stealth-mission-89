//! The livery's choice before a flight, under the aircraft's: a dropdown of what there is for
//! it, and EDIT.

use bevy::prelude::*;
use bevy_egui::egui;
use stealth_formats::Era;
use stealth_i18n::{t, t_lines};

use super::editor::LiveryEditor;
use super::wardrobe::{Liveries, Pick, choose_place};
use crate::aircraft::AircraftKind;
use crate::menu::{AMBER, facts, icon, icon_text, section};

/// The row for aircraft `kind`. `place`: the theater and era chosen in the menu (None: those
/// flown in, on the campaign's screens).
pub fn livery_row(
    ui: &mut egui::Ui,
    liveries: &mut ResMut<Liveries>,
    editor: &mut LiveryEditor,
    kind: AircraftKind,
    place: Option<(&str, Era)>,
) {
    if let Some((theater, era)) = place {
        choose_place(liveries, theater, era);
    }
    let l = &**liveries;
    let Some(aircraft) = l.catalogue.type_of(kind.spec().model).map(str::to_string) else {
        return;
    };
    let pick = l.pick(&aircraft);
    let standard = l.standard(&aircraft).map_or("-", |e| e.name.as_str());
    let automatic = t!("livery-automatic", name = standard);
    let mut chosen = None;
    let mut edit = false;
    section(ui, t!("livery"));
    ui.horizontal(|ui| {
        // Laid out first: the dropdown takes what EDIT leaves of the line, so the row never
        // widens its column (a truncated dropdown is as wide as the room it is given).
        let label = icon_text(ui, icon::RENAME, t!("livery-edit")).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        );
        let spacing = ui.spacing();
        let edit_width = label.size().x + 2.0 * spacing.button_padding.x;
        let room = (ui.available_width() - edit_width - spacing.item_spacing.x).max(60.0);
        let line = egui::vec2(room, spacing.interact_size.y);
        let combo = ui.allocate_ui(line, |ui| {
            livery_dropdown(ui, l, &aircraft, &pick, &automatic, room.min(420.0))
        });
        let (response, picked) = combo.inner;
        chosen = picked;
        facts(response, t_lines!("livery-note"));
        edit = facts(ui.add(egui::Button::new(label)), t_lines!("livery-edit-note")).clicked();
    });
    if let Some(p) = chosen.filter(|p| *p != pick) {
        liveries.set_pick(&aircraft, p);
    }
    if edit {
        editor.start(liveries, kind);
    }
}

/// A dropdown of the liveries there are for `aircraft` (`Catalogue::type_of`), `pick` shown;
/// `automatic`: the name of what it wears by itself. The one chosen now.
pub fn livery_dropdown(
    ui: &mut egui::Ui,
    l: &Liveries,
    aircraft: &str,
    pick: &Pick,
    automatic: &str,
    width: f32,
) -> (egui::Response, Option<Pick>) {
    let own: Vec<(&String, &str)> = l
        .own
        .iter()
        .filter(|(_, p)| p.livery.aircraft == aircraft)
        .map(|(slug, p)| (slug, p.livery.name.as_str()))
        .collect();
    let shown = match pick {
        Pick::Automatic => automatic,
        Pick::Unpainted => t!("livery-unpainted"),
        Pick::Game(id) => l.catalogue.get(id).map_or("", |e| e.name.as_str()),
        Pick::Own(slug) => own.iter().find(|o| o.0 == slug).map_or("", |o| o.1),
    };
    let mut chosen = None;
    let shown = egui::ComboBox::from_id_salt("livery")
        .selected_text(shown)
        .width(width)
        .truncate()
        .show_ui(ui, |ui| {
            let mut item = |ui: &mut egui::Ui, p: Pick, name: &str| {
                if ui.selectable_label(p == *pick, name).clicked() {
                    chosen = Some(p);
                }
            };
            item(ui, Pick::Automatic, automatic);
            item(ui, Pick::Unpainted, t!("livery-unpainted"));
            if !own.is_empty() {
                ui.label(egui::RichText::new(t!("livery-yours")).small().color(AMBER));
                for (slug, name) in &own {
                    item(ui, Pick::Own((*slug).clone()), name);
                }
            }
            ui.label(egui::RichText::new(t!("livery-game")).small().color(AMBER));
            for e in l.catalogue.of(aircraft) {
                item(ui, Pick::Game(e.id.clone()), &e.name);
            }
        });
    (shown.response, chosen)
}
