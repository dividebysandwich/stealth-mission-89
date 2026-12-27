//! The bindings dialog's profile row (`control_profiles`): the profile in use, picked from a
//! list, and NEW, rename, DELETE, EXPORT and IMPORT, with the rename field, the delete question
//! and the files to import under it.

use bevy_egui::egui;
use stealth_i18n::t;

use super::InputDialog;
use crate::control_profiles::{self as profiles, Disk};
use crate::exchange;
use crate::hotas::InputConfig;
use crate::menu::{AMBER, GREEN, icon, icon_button, icon_text};

/// The profile row's state while the dialog is open.
#[derive(Default)]
pub(super) struct ProfileRow {
    /// The profiles' names, read when first shown and after a change.
    names: Option<Vec<String>>,
    /// The name being typed (the pencil).
    renaming: Option<String>,
    /// DELETE was clicked, awaiting confirmation.
    deleting: bool,
    /// The files to import from (desktop).
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    importing: Option<Vec<(String, std::path::PathBuf)>>,
    /// The JSON pasted in (Android).
    #[cfg(target_os = "android")]
    pasted: Option<String>,
    /// What the last action did, and whether it is an error.
    message: Option<(String, bool)>,
}

impl ProfileRow {
    /// Drops what is asked.
    fn cancel(&mut self) {
        self.renaming = None;
        self.deleting = false;
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            self.importing = None;
        }
        #[cfg(target_os = "android")]
        {
            self.pasted = None;
        }
    }
}

enum Act {
    Switch(String),
    New,
    Rename(String),
    Delete,
}

/// The row and what it asks, above the dialog's page.
pub(super) fn row(
    ui: &mut egui::Ui,
    dialog: &mut InputDialog,
    config: &mut InputConfig,
    vr: bool,
) {
    let row = &mut dialog.profiles;
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        row.cancel();
    }
    let names = row.names.get_or_insert_with(|| profiles::names(&Disk, config)).clone();
    let mut act = None;
    let mut import = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(t!("input-profile")).color(GREEN));
        let mut picked = config.profile.clone();
        let combo = egui::ComboBox::from_id_salt("control profile")
            .width(220.0)
            .selected_text(profiles::title(&config.profile))
            .show_ui(ui, |ui| {
                for n in &names {
                    ui.selectable_value(&mut picked, n.clone(), profiles::title(n));
                }
            });
        combo.response.on_hover_text(t!("input-profile-help"));
        if picked != config.profile {
            act = Some(Act::Switch(picked));
        }
        let button = |ui: &mut egui::Ui, i, label| ui.button(icon_text(ui, i, label));
        let rename = icon_button(ui, icon::RENAME).on_hover_text(t!("input-profile-rename"));
        if rename.clicked() {
            row.cancel();
            row.renaming = Some(profiles::title(&config.profile).to_string());
            ui.memory_mut(|m| m.request_focus(egui::Id::new(("text_entry", RENAME))));
        }
        let new = button(ui, icon::RESULTS, t!("input-profile-new"));
        if new.on_hover_text(t!("input-profile-copy")).clicked() {
            act = Some(Act::New);
        }
        ui.add_enabled_ui(names.len() > 1, |ui| {
            let delete = button(ui, icon::DELETE, t!("delete"));
            if delete.on_hover_text(t!("input-profile-delete")).clicked() {
                row.cancel();
                row.deleting = true;
            }
        });
        let export = button(ui, icon::DOWNLOAD, t!("cust-export"));
        if export.on_hover_text(t!("input-profile-export")).clicked() {
            row.message = Some(match profiles::export(config) {
                Ok(done) => (done.message(ui.ctx()), false),
                Err(e) => (format!("{e:#}"), true),
            });
        }
        let button = button(ui, icon::LOAD, t!("cust-import"));
        if button.on_hover_text(t!("input-profile-import")).clicked() {
            row.cancel();
            start_import(row);
        }
    });
    if let Some(typed) = &mut row.renaming {
        let mut done = None;
        ui.vertical(|ui| {
            let max = profiles::NAME_MAX;
            let charset = crate::text_entry::Charset::Text;
            let field = crate::text_entry::text_entry(ui, RENAME, typed, max, charset, vr, "");
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.horizontal(|ui| {
                if icon_button(ui, icon::DONE).on_hover_text(t!("ok")).clicked() || enter {
                    done = Some(true);
                }
                if icon_button(ui, icon::CANCEL).on_hover_text(t!("cancel")).clicked() {
                    done = Some(false);
                }
            });
        });
        if let Some(done) = done
            && let Some(typed) = row.renaming.take()
            && done
        {
            act = Some(Act::Rename(typed));
        }
    }
    if row.deleting {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(profiles::title(&config.profile)).color(AMBER));
            if ui.button(icon_text(ui, icon::DELETE, t!("cust-delete-confirm"))).clicked() {
                act = Some(Act::Delete);
            }
            if ui.button(icon_text(ui, icon::CANCEL, t!("cancel"))).clicked() {
                row.deleting = false;
            }
        });
    }
    if let Some(found) = import_list(ui, row) {
        import = Some(found);
    }
    // A file dropped on the window, a browser's upload.
    if let Some(found) = exchange::take_incoming().pop() {
        import = Some(found);
    }
    if let Some((text, error)) = &row.message {
        ui.label(egui::RichText::new(text).color(if *error { AMBER } else { GREEN }));
    }

    let result = match (act, import) {
        (Some(Act::Switch(name)), _) => profiles::switch(&mut Disk, config, &name),
        (Some(Act::New), _) => profiles::create(&mut Disk, config),
        (Some(Act::Rename(name)), _) => profiles::rename(&mut Disk, config, &name),
        (Some(Act::Delete), _) => profiles::delete(&mut Disk, config),
        (None, Some((file, text))) => {
            let done = text.and_then(|t| profiles::import(&mut Disk, config, &t, &file));
            let message = match &done {
                Ok(()) => (t!("cust-imported", name = config.profile.as_str()), false),
                Err(e) => (t!("cust-import-failed", error = format!("{e:#}")), true),
            };
            dialog.changed_profile(config);
            dialog.profiles.message = Some(message);
            return;
        }
        (None, None) => return,
    };
    dialog.changed_profile(config);
    dialog.profiles.message = result.err().map(|e| (format!("{e:#}"), true));
}

/// The rename field's name.
const RENAME: &str = "rename_control_profile";

impl InputDialog {
    /// Another profile is in use (already saved): what was asked, being bound or could be
    /// undone was the last one's.
    fn changed_profile(&mut self, config: &InputConfig) {
        self.profiles = ProfileRow::default();
        self.capture = None;
        self.assign = None;
        self.icp_assign = None;
        self.undo = None;
        self.status = None;
        self.saved = Some(config.clone());
    }
}

/// IMPORT: the browser's file dialog, Android's paste field, the desktop's exports folder.
fn start_import(row: &mut ProfileRow) {
    row.message = None;
    #[cfg(target_arch = "wasm32")]
    if let Err(e) = exchange::web::upload() {
        row.message = Some((format!("{e:#}"), true));
    }
    #[cfg(target_os = "android")]
    {
        row.pasted = Some(String::new());
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let files = exchange::importable(profiles::EXPORTS);
        if files.is_empty() {
            let dir = exchange::export_dir(profiles::EXPORTS);
            let dir = dir.map_or(String::new(), |d| d.display().to_string());
            row.message = Some((t!("cust-import-none", path = dir), true));
        } else {
            row.importing = Some(files);
        }
    }
}

/// A file's name and its text.
type Incoming = (String, anyhow::Result<String>);

/// The desktop's list of files to import; the one picked.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn import_list(ui: &mut egui::Ui, row: &mut ProfileRow) -> Option<Incoming> {
    let files = row.importing.as_ref()?;
    ui.label(egui::RichText::new(t!("cust-import-pick")).color(crate::menu::DIM));
    let mut pick = None;
    egui::ScrollArea::vertical().id_salt("control imports").max_height(120.0).show(ui, |ui| {
        for (name, path) in files {
            if ui.selectable_label(false, egui::RichText::new(name).color(GREEN)).clicked() {
                pick = Some(path.clone());
            }
        }
    });
    let cancel = ui.button(icon_text(ui, icon::CANCEL, t!("cancel"))).clicked();
    if cancel || pick.is_some() {
        row.importing = None;
    }
    pick.map(|p| (exchange::stem(&p), std::fs::read_to_string(&p).map_err(Into::into)))
}

/// Android's paste field; the text pasted.
#[cfg(target_os = "android")]
fn import_list(ui: &mut egui::Ui, row: &mut ProfileRow) -> Option<Incoming> {
    let text = row.pasted.as_mut()?;
    ui.label(egui::RichText::new(t!("input-profile-paste")).color(crate::menu::DIM));
    ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(f32::INFINITY));
    let (mut done, mut cancel) = (false, false);
    ui.horizontal(|ui| {
        done = ui.button(icon_text(ui, icon::DONE, t!("cust-import"))).clicked();
        cancel = ui.button(icon_text(ui, icon::CANCEL, t!("cancel"))).clicked();
    });
    if !done && !cancel {
        return None;
    }
    let text = row.pasted.take()?;
    done.then(|| (String::new(), Ok(text)))
}

/// The browser's file dialog brings the file (`exchange::take_incoming`).
#[cfg(target_arch = "wasm32")]
fn import_list(_: &mut egui::Ui, _: &mut ProfileRow) -> Option<Incoming> {
    None
}
