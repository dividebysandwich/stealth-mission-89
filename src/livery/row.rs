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
    let own: Vec<(&String, &str)> = l
        .own
        .iter()
        .filter(|(_, p)| p.livery.aircraft == aircraft)
        .map(|(slug, p)| (slug, p.livery.name.as_str()))
        .collect();
    let shown = match &pick {
        Pick::Automatic => automatic.as_str(),
        Pick::Unpainted => t!("livery-unpainted"),
        Pick::Game(id) => l.catalogue.get(id).map_or("", |e| e.name.as_str()),
        Pick::Own(slug) => own.iter().find(|o| o.0 == slug).map_or("", |o| o.1),
    };
    let mut chosen = None;
    let mut edit = false;
    section(ui, t!("livery"));
    ui.horizontal(|ui| {
        let label = icon_text(ui, icon::RENAME, t!("livery-edit"));
        let button = egui::Button::new(label);
        let width = (ui.available_width() - 110.0).clamp(120.0, 420.0);
        let combo = egui::ComboBox::from_id_salt("livery")
            .selected_text(shown)
            .width(width)
            .truncate()
            .show_ui(ui, |ui| {
                let mut item = |ui: &mut egui::Ui, p: Pick, name: &str| {
                    if ui.selectable_label(p == pick, name).clicked() {
                        chosen = Some(p);
                    }
                };
                item(ui, Pick::Automatic, &automatic);
                item(ui, Pick::Unpainted, t!("livery-unpainted"));
                if !own.is_empty() {
                    ui.label(egui::RichText::new(t!("livery-yours")).small().color(AMBER));
                    for (slug, name) in &own {
                        item(ui, Pick::Own((*slug).clone()), name);
                    }
                }
                ui.label(egui::RichText::new(t!("livery-game")).small().color(AMBER));
                for e in l.catalogue.of(&aircraft) {
                    item(ui, Pick::Game(e.id.clone()), &e.name);
                }
            });
        facts(combo.response, t_lines!("livery-note"));
        edit = facts(ui.add(button), t_lines!("livery-edit-note")).clicked();
    });
    if let Some(p) = chosen.filter(|p| *p != pick) {
        liveries.set_pick(&aircraft, p);
    }
    if edit {
        editor.start(liveries, kind);
    }
}
