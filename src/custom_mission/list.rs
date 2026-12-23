//! The CUSTOM MISSION window's list of the player's missions.

use bevy_egui::egui;
use stealth_i18n::{t, t_lines};

use super::{CustomMissionWindow, Tables, dim, editor, preflight, store};
use crate::layout::{Split, screen_window};
use crate::menu::{AMBER, BRIGHT, DIM, GREEN, Panel, big_button, facts, icon};
use crate::mission::MissionData;
use crate::settings::Settings;

/// The window's size (the editor's too).
pub(crate) const SIZE: egui::Vec2 = egui::vec2(1500.0, 950.0);

/// The window while open: the list, or the editor of a mission.
pub fn ui(
    ctx: &egui::Context,
    w: &mut CustomMissionWindow,
    data: &MissionData,
    planner: &mut crate::planner::Planner,
    settings: &Settings,
) {
    if !w.open {
        return;
    }
    let tables = w.tables.get_or_insert_with(|| std::sync::Arc::new(Tables::load(&data.0))).clone();
    // FLY clicked: the stores and the start first.
    if let Some(p) = w.preflight.as_mut() {
        match preflight::ui(ctx, p) {
            preflight::Answer::Stay => {}
            preflight::Answer::Back => w.preflight = None,
            preflight::Answer::Fly => w.fly = w.preflight.take(),
        }
        return;
    }
    // A file dropped on the window, a browser upload: imported.
    take_imports(w);
    if let Some(e) = w.editor.as_mut() {
        match editor::ui(ctx, e, &data.0, &tables, planner, settings.vr) {
            editor::Outcome::Stay => {}
            editor::Outcome::Close => {
                w.editor = None;
                w.refresh();
            }
            editor::Outcome::Fly(m) => w.prepare(m, data, settings),
        }
        return;
    }
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    Panel::new(t!("menu-custom-mission")).note(t!("cust-list-note")).window(
        screen_window(ctx, "Custom missions", SIZE),
        ctx,
        |ui| {
            let split = Split::new(ui, "custom missions");
            split.body_sized(ui, |ui, height| {
                egui::ScrollArea::vertical()
                    .id_salt("custom mission list")
                    .max_height(height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| rows(ui, w, data, settings));
            });
            split.footer(ui, |ui| {
                if let Some((text, error)) = &w.message {
                    ui.label(egui::RichText::new(text).color(if *error { AMBER } else { GREEN }));
                }
                import_list(ui, w);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if facts(
                        ui.add(big_button(t!("back")).icon(icon::BACK)),
                        t_lines!("back.facts"),
                    )
                    .clicked()
                    {
                        close = true;
                    }
                    if facts(
                        ui.add(big_button(t!("cust-new")).icon(icon::NEW_MISSION).primary()),
                        t_lines!("cust-new.facts"),
                    )
                    .clicked()
                    {
                        w.editor = Some(editor::Editor::blank());
                        w.message = None;
                    }
                    if facts(
                        ui.add(big_button(t!("cust-import")).icon(icon::LOAD)),
                        t_lines!("cust-import.facts"),
                    )
                    .clicked()
                    {
                        start_import(w);
                    }
                });
            });
        },
    );
    if close {
        w.open = false;
        w.confirm_delete = None;
        w.importing = None;
        w.message = None;
    }
}

/// The saved missions, each with its buttons.
fn rows(ui: &mut egui::Ui, w: &mut CustomMissionWindow, data: &MissionData, settings: &Settings) {
    if w.list.is_empty() {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(t!("cust-none")).color(DIM));
        return;
    }
    let mut action = None;
    for e in &w.list {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(ui.available_width() - 640.0);
                match &e.mission {
                    Ok(m) => {
                        let name =
                            if m.name.is_empty() { t!("cust-unnamed") } else { m.name.as_str() };
                        ui.label(egui::RichText::new(name).size(18.0).color(BRIGHT));
                        let theater = crate::era::theater_name_of(&m.theater, m.era);
                        let (y, mo, d) = m.date;
                        dim(
                            ui,
                            t!(
                                "cust-row",
                                theater = theater,
                                date = format!("{y:04}-{mo:02}-{d:02}"),
                                time = format!("{:02}:{:02}", m.time.0, m.time.1),
                                units = m.units.len()
                            ),
                        );
                        let issues = super::world_of(&data.0, m).map_or(0, |w| m.validate(w).len());
                        if issues > 0 {
                            ui.label(
                                egui::RichText::new(t!("cust-row-issues", count = issues))
                                    .small()
                                    .color(AMBER),
                            );
                        }
                    }
                    Err(err) => {
                        ui.label(egui::RichText::new(&e.slug).size(18.0).color(AMBER));
                        dim(ui, t!("cust-unreadable", error = err.as_str()));
                    }
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if w.confirm_delete.as_deref() == Some(e.slug.as_str()) {
                    if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
                        action = Some(Row::CancelDelete);
                    }
                    if ui.add(big_button(t!("cust-delete-confirm")).icon(icon::DELETE)).clicked() {
                        action = Some(Row::Delete(e.slug.clone()));
                    }
                    return;
                }
                if facts(
                    ui.add(big_button(t!("delete")).icon(icon::DELETE)),
                    t_lines!("cust-delete.facts"),
                )
                .clicked()
                {
                    action = Some(Row::AskDelete(e.slug.clone()));
                }
                let Ok(m) = &e.mission else { return };
                if facts(
                    ui.add(big_button(t!("cust-export")).icon(icon::DOWNLOAD)),
                    t_lines!("cust-export.facts"),
                )
                .clicked()
                {
                    action = Some(Row::Export(m.clone()));
                }
                if facts(
                    ui.add(big_button(t!("cust-copy")).icon(icon::RESULTS)),
                    t_lines!("cust-copy.facts"),
                )
                .clicked()
                {
                    action = Some(Row::Duplicate(m.clone()));
                }
                if facts(
                    ui.add(big_button(t!("cust-edit")).icon(icon::RENAME)),
                    t_lines!("cust-edit.facts"),
                )
                .clicked()
                {
                    action = Some(Row::Edit(e.slug.clone(), m.clone()));
                }
                let flyable = super::world_of(&data.0, m).is_some_and(|w| m.validate(w).is_empty());
                let fly = ui
                    .add_enabled(flyable, big_button(t!("menu-fly")).icon(icon::FLY).primary())
                    .on_disabled_hover_text(t!("cust-fly.issues"));
                if facts(fly, t_lines!("cust-fly.facts")).clicked() {
                    action = Some(Row::Fly(m.clone()));
                }
            });
        });
        ui.separator();
    }
    match action {
        Some(Row::AskDelete(slug)) => w.confirm_delete = Some(slug),
        Some(Row::CancelDelete) => w.confirm_delete = None,
        Some(Row::Delete(slug)) => {
            w.confirm_delete = None;
            w.message = store::delete(&slug).err().map(|e| (format!("{e:#}"), true));
            w.refresh();
        }
        Some(Row::Export(m)) => {
            w.message = Some(match store::export(&m) {
                Ok(store::Exported::File(path)) => (t!("cust-exported", path = path), false),
                Ok(store::Exported::Download) => (t!("cust-downloaded").to_string(), false),
                Ok(store::Exported::Clipboard(text)) => {
                    ui.ctx().copy_text(text);
                    (t!("cust-copied").to_string(), false)
                }
                Err(e) => (format!("{e:#}"), true),
            });
        }
        Some(Row::Duplicate(mut m)) => {
            m.name = store::free_name(&m.name);
            w.message = store::save(&m, None).err().map(|e| (format!("{e:#}"), true));
            w.refresh();
        }
        Some(Row::Edit(slug, m)) => {
            w.editor = Some(editor::Editor::open(m, Some(slug)));
            w.message = None;
        }
        Some(Row::Fly(m)) => w.prepare(m, data, settings),
        None => {}
    }
}

enum Row {
    AskDelete(String),
    CancelDelete,
    Delete(String),
    Export(stealth_mission::custom::CustomMission),
    Duplicate(stealth_mission::custom::CustomMission),
    Edit(String, stealth_mission::custom::CustomMission),
    Fly(stealth_mission::custom::CustomMission),
}

/// IMPORT: the browser's file dialog, Android's paste field, the desktop's exports folder.
fn start_import(w: &mut CustomMissionWindow) {
    w.message = None;
    #[cfg(target_arch = "wasm32")]
    if let Err(e) = store::web::upload() {
        w.message = Some((format!("{e:#}"), true));
    }
    #[cfg(target_os = "android")]
    {
        w.pasted = Some(String::new());
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let files = store::importable();
        if files.is_empty() {
            let dir = store::export_dir().map_or(String::new(), |d| d.display().to_string());
            w.message = Some((t!("cust-import-none", path = dir), true));
        } else {
            w.importing = Some(files);
        }
    }
}

/// The desktop's list of files to import, Android's paste field.
fn import_list(ui: &mut egui::Ui, w: &mut CustomMissionWindow) {
    if let Some(text) = w.pasted.as_mut() {
        dim(ui, t!("cust-paste"));
        ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(f32::INFINITY));
        ui.horizontal(|ui| {
            if ui.add(big_button(t!("cust-import")).icon(icon::DONE)).clicked() {
                let text = w.pasted.take().unwrap_or_default();
                w.message = Some(imported(store::import(&text)));
                w.refresh();
            } else if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
                w.pasted = None;
            }
        });
    }
    let Some(files) = w.importing.as_ref() else { return };
    dim(ui, t!("cust-import-pick"));
    let mut pick = None;
    let mut cancel = false;
    egui::ScrollArea::vertical().id_salt("custom imports").max_height(160.0).show(ui, |ui| {
        for (name, path) in files {
            if ui.selectable_label(false, egui::RichText::new(name).color(GREEN)).clicked() {
                pick = Some(path.clone());
            }
        }
    });
    if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
        cancel = true;
    }
    if let Some(path) = pick {
        w.importing = None;
        w.message = Some(imported(
            std::fs::read_to_string(&path)
                .map_err(anyhow::Error::from)
                .and_then(|t| store::import(&t)),
        ));
        w.refresh();
    } else if cancel {
        w.importing = None;
    }
}

fn imported(r: anyhow::Result<String>) -> (String, bool) {
    match r {
        Ok(name) => (t!("cust-imported", name = name), false),
        Err(e) => (t!("cust-import-failed", error = format!("{e:#}")), true),
    }
}

/// A file dropped on the game's window (desktop) or uploaded (browser): imported.
fn take_imports(w: &mut CustomMissionWindow) {
    #[cfg(target_arch = "wasm32")]
    if let Some(text) = store::web::take_upload() {
        w.message = Some(imported(store::import(&text)));
        w.refresh();
    }
    #[cfg(not(target_arch = "wasm32"))]
    for path in std::mem::take(&mut *DROPPED.lock().unwrap()) {
        w.message = Some(imported(
            std::fs::read_to_string(&path)
                .map_err(anyhow::Error::from)
                .and_then(|t| store::import(&t)),
        ));
        w.refresh();
    }
}

/// Files dropped on the window since the last frame (`dropped_files`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static DROPPED: std::sync::Mutex<Vec<std::path::PathBuf>> =
    std::sync::Mutex::new(Vec::new());

/// Bevy's file drops: the JSON files kept for the custom mission window (while it is open).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn dropped_files(
    mut events: bevy::prelude::MessageReader<bevy::window::FileDragAndDrop>,
    w: bevy::prelude::Res<CustomMissionWindow>,
) {
    for e in events.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = e
            && w.open
            && path_buf.extension().is_some_and(|x| x.eq_ignore_ascii_case("json"))
        {
            DROPPED.lock().unwrap().push(path_buf.clone());
        }
    }
}
