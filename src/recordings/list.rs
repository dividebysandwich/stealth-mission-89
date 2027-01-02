//! The RECORDINGS window (TOOLS): the recordings there are, to play and to delete.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, TryRecvError};

use bevy::prelude::*;
use bevy_egui::egui;
use stealth_i18n::{t, t_lines};

use super::acmi::{self, Progress, Recording};
use super::{Entry, clock, entries};
use crate::layout::{Split, screen_window};
use crate::menu::{AMBER, BRIGHT, DIM, GREEN, Panel, big_button, facts, icon};
use crate::mission::MissionData;

const SIZE: egui::Vec2 = egui::vec2(1200.0, 900.0);

#[derive(Resource)]
pub(crate) struct RecordingsWindow {
    pub open: bool,
    list: Vec<Entry>,
    /// The file asked about being deleted.
    confirm_delete: Option<std::path::PathBuf>,
    /// DELETE ALL was clicked, awaiting confirmation.
    confirm_delete_all: bool,
    message: Option<String>,
    reading: Option<Reading>,
    /// `--play-recording <file>`: played at once (tests, screenshots).
    asked: Option<std::path::PathBuf>,
}

/// A recording being read in.
struct Reading {
    name: String,
    size: u64,
    progress: Arc<Progress>,
    /// (Taken from this side only.)
    done: std::sync::Mutex<Receiver<Result<Recording, acmi::Error>>>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.progress.cancel.store(true, Ordering::Relaxed);
    }
}

impl Default for RecordingsWindow {
    fn default() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let asked = args
            .iter()
            .position(|a| a == "--play-recording")
            .and_then(|i| args.get(i + 1))
            .map(std::path::PathBuf::from);
        let mut w = Self {
            open: false,
            list: Vec::new(),
            confirm_delete: None,
            confirm_delete_all: false,
            message: None,
            reading: None,
            asked,
        };
        // `--open-recordings`: start with the window open (screenshots).
        if w.asked.is_some() || args.iter().any(|a| a == "--open-recordings") {
            w.show();
        }
        w
    }
}

impl RecordingsWindow {
    /// Opens it, with what there is now.
    pub(crate) fn show(&mut self) {
        self.open = true;
        self.refresh();
    }

    fn refresh(&mut self) {
        self.confirm_delete = None;
        self.confirm_delete_all = false;
        self.message = None;
        self.list = entries();
    }

    fn read(&mut self, path: std::path::PathBuf, name: String, size: u64) {
        let progress = Arc::new(Progress::default());
        let (tx, done) = std::sync::mpsc::channel();
        let theirs = progress.clone();
        let job = move || {
            let _ = tx.send(acmi::read(&path, &theirs));
        };
        match std::thread::Builder::new().name("recording".into()).spawn(job) {
            Ok(_) => {
                self.message = None;
                self.reading = Some(Reading { name, size, progress, done: done.into() });
            }
            Err(e) => self.message = Some(e.to_string()),
        }
    }

    /// The recording read in, once it is.
    fn take(&mut self) -> Option<Recording> {
        let r = self.reading.as_ref()?;
        let done = match r.done.lock() {
            Ok(rx) => rx.try_recv(),
            Err(_) => Err(TryRecvError::Disconnected),
        };
        let result = match done {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(acmi::Error::Format),
        };
        self.reading = None;
        match result {
            Ok(rec) => return Some(rec),
            Err(e) => {
                warn!("recording: {e:?}");
                self.message = Some(match e {
                    acmi::Error::Read(e) => t!("rec-error-read", error = e.to_string()),
                    acmi::Error::Format => t!("rec-error-format").to_string(),
                    acmi::Error::Theater => t!("rec-error-theater").to_string(),
                    acmi::Error::Empty => t!("rec-error-empty").to_string(),
                    acmi::Error::Cancelled => String::new(),
                });
            }
        }
        None
    }
}

/// The mission a recording without one is shown in: a flight in its theater at its hour.
fn stand_in(rec: &Recording, data: &MissionData) -> Option<stealth_mission::Mission> {
    use stealth_mission::MissionKind;
    let theater = crate::mission::theater_index(&rec.theater)?;
    let mut s = crate::mission::settings(theater, 1, MissionKind::Strike, 1, false, None, None);
    s.start_hour = rec.hour.map(|h| h as u8);
    s.free_flight = true;
    s.opponents = 0;
    (1..=16).find_map(|seed| crate::mission::generate(data, &s, seed).ok())
}

/// The window while open. Some once a recording is to be played: it and the mission of its
/// world.
pub(crate) fn ui(
    ctx: &egui::Context,
    w: &mut RecordingsWindow,
    data: &MissionData,
    vr: bool,
) -> Option<(Recording, stealth_mission::Mission)> {
    if !w.open {
        return None;
    }
    if let Some(path) = w.asked.take() {
        let size = std::fs::metadata(&path).map_or(0, |m| m.len());
        let name = path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        w.read(path, name, size);
    }
    if let Some(mut rec) = w.take() {
        let mission = rec.mission.take().map(|m| *m).or_else(|| stand_in(&rec, data));
        match mission {
            Some(m) => {
                w.open = false;
                return Some((rec, m));
            }
            None => w.message = Some(t!("rec-error-theater").to_string()),
        }
    }
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    // Escape first cancels what DELETE ALL asks, then closes the window.
    let mut close = escape && w.reading.is_none() && !w.confirm_delete_all;
    let total: u64 = w.list.iter().map(|e| e.size).sum();
    let note = format!("{}  //  {}", w.list.len(), megabytes(total));
    Panel::new(t!("rec-title")).note(note).window(
        screen_window(ctx, "Recordings", SIZE),
        ctx,
        |ui| {
            let split = Split::new(ui, "recordings");
            split.body_sized(ui, |ui, height| {
                egui::ScrollArea::vertical()
                    .id_salt("recordings list")
                    .max_height(height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| rows(ui, w, vr));
            });
            split.footer(ui, |ui| {
                if vr {
                    ui.label(egui::RichText::new(t!("rec-not-in-vr")).color(AMBER));
                }
                if let Some(text) = w.message.as_ref().filter(|m| !m.is_empty()) {
                    ui.label(egui::RichText::new(text).color(AMBER));
                }
                folder(ui);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let back = ui.add(big_button(t!("back")).icon(icon::BACK));
                    if facts(back, t_lines!("back.facts")).clicked() {
                        close = true;
                    }
                    let button = big_button(t!("rec-delete-all")).icon(icon::DELETE);
                    let delete_all = ui.add_enabled(!w.list.is_empty(), button);
                    if facts(delete_all, t_lines!("rec-delete-all.facts")).clicked() {
                        w.confirm_delete = None;
                        w.confirm_delete_all = true;
                    }
                });
            });
        },
    );
    if w.confirm_delete_all {
        let answer = crate::campaign::confirm_delete(
            ctx,
            "Delete all the recordings",
            t!("rec-delete-all-ask"),
            &t!("rec-count", count = w.list.len()),
            escape,
        );
        match answer {
            Some(true) => {
                let error = delete_all(&w.list);
                w.refresh();
                w.message = error;
            }
            Some(false) => w.confirm_delete_all = false,
            None => {}
        }
    }
    reading(ctx, w);
    if close {
        w.open = false;
        w.reading = None;
    }
    None
}

/// Deletes the recordings of the list. One that can't be deleted doesn't keep the others: the
/// first error is returned.
fn delete_all(list: &[Entry]) -> Option<String> {
    let mut error = None;
    for e in list {
        match std::fs::remove_file(&e.path) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
                warn!("recording {}: {err}", e.path.display());
                error.get_or_insert_with(|| format!("{}: {err}", e.name));
            }
            _ => {}
        }
    }
    error
}

fn megabytes(size: u64) -> String {
    format!("{:.1} MB", size as f64 / 1e6)
}

/// The recordings, each with its buttons.
fn rows(ui: &mut egui::Ui, w: &mut RecordingsWindow, vr: bool) {
    if w.list.is_empty() {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(t!("rec-none")).color(DIM));
        return;
    }
    let (mut play, mut delete) = (None, None);
    // (Only the rows in view: there may be hundreds.)
    let height = 58.0;
    let clip = ui.clip_rect();
    for e in &w.list {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
        if !clip.intersects(rect) {
            continue;
        }
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            egui::Stroke::new(1.0, crate::menu::FRAME),
        );
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(&e.path)
                .max_rect(rect.shrink2(egui::vec2(4.0, 3.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        let ui = &mut row;
        if w.confirm_delete.as_ref() == Some(&e.path) {
            if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
                w.confirm_delete = None;
            }
            if ui.add(big_button(t!("cust-delete-confirm")).icon(icon::DELETE)).clicked() {
                delete = Some(e.path.clone());
            }
        } else {
            if facts(
                ui.add(big_button(t!("delete")).icon(icon::DELETE)),
                t_lines!("delete-permanent"),
            )
            .clicked()
            {
                w.confirm_delete = Some(e.path.clone());
            }
            let button = big_button(t!("rec-play")).icon(icon::START).primary();
            if facts(ui.add_enabled(!vr, button), t_lines!("rec-play.facts")).clicked() {
                play = Some((e.path.clone(), e.name.clone(), e.size));
            }
        }
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            let (title, line) = describe(e);
            ui.add(
                egui::Label::new(egui::RichText::new(title).size(18.0).color(BRIGHT)).truncate(),
            );
            ui.add(egui::Label::new(egui::RichText::new(line).size(14.0).color(GREEN)).truncate());
        });
    }
    if let Some((path, name, size)) = play {
        w.read(path, name, size);
    }
    if let Some(path) = delete {
        let done = std::fs::remove_file(&path);
        w.refresh();
        w.message = done.err().map(|e| e.to_string());
    }
}

/// A recording's title (its theater and game) and the line under it.
fn describe(e: &Entry) -> (String, String) {
    let length = e.seconds.map_or("--:--".to_string(), clock);
    let size = megabytes(e.size);
    let Some(n) = &e.named else {
        return (e.name.clone(), format!("{length}  \u{b7}  {size}"));
    };
    let theater = crate::menu::THEATERS
        .iter()
        .position(|t| t.0 == n.theater)
        .map_or(n.theater.clone(), |i| crate::i18n::theater_name(i).to_string());
    let title = match n.game {
        Some(g) => format!("{theater}  \u{b7}  {}", g.label()),
        None => theater,
    };
    let [y, mo, d, h, mi, _] = n.started;
    let date = format!("{y:04}-{mo:02}-{d:02}  {h:02}:{mi:02}");
    (title, format!("{date}  \u{b7}  {length}  \u{b7}  {size}"))
}

/// Where they are, and a button to open it.
fn folder(ui: &mut egui::Ui) {
    let Some(dir) = crate::tacview::folder() else { return };
    ui.horizontal(|ui| {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        if ui.small_button(crate::menu::icon_text(ui, icon::LOAD, t!("vd-open"))).clicked() {
            let _ = std::fs::create_dir_all(&dir);
            let opener = if cfg!(windows) {
                "explorer"
            } else if cfg!(target_os = "macos") {
                "open"
            } else {
                "xdg-open"
            };
            if let Err(e) = std::process::Command::new(opener).arg(&dir).spawn() {
                warn!("{opener} {}: {e}", dir.display());
            }
        }
        let text = egui::RichText::new(dir.display().to_string()).small().color(DIM);
        ui.add(egui::Label::new(text).truncate());
    });
}

/// How far a recording is read, over the window, with CANCEL (Esc too).
fn reading(ctx: &egui::Context, w: &mut RecordingsWindow) {
    let Some(r) = &w.reading else { return };
    let part = r.progress.done.load(Ordering::Relaxed) as f32 / r.size.max(1) as f32;
    let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    egui::Modal::new(egui::Id::new("recording read")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.label(egui::RichText::new(t!("rec-reading")).color(BRIGHT));
        ui.add(egui::Label::new(egui::RichText::new(&r.name).small().color(DIM)).truncate());
        ui.add_space(6.0);
        ui.add(egui::ProgressBar::new(part.min(1.0)));
        ui.add_space(6.0);
        if ui.add(big_button(t!("cancel")).icon(icon::CANCEL)).clicked() {
            cancel = true;
        }
    });
    if cancel {
        w.reading = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_all_goes_on_past_one_it_cannot_delete() {
        let dir = std::env::temp_dir().join(format!("sm89-delete-all-{}", std::process::id()));
        // A folder in a recording's place: no file to delete.
        std::fs::create_dir_all(dir.join("b.acmi")).unwrap();
        for name in ["a.acmi", "c.acmi", "kept.txt"] {
            std::fs::write(dir.join(name), "x").unwrap();
        }
        let entry = |name: &str| Entry {
            path: dir.join(name),
            name: name.into(),
            named: None,
            size: 1,
            seconds: None,
            modified: std::time::UNIX_EPOCH,
        };
        // (One gone since the list was read is no error.)
        let error = delete_all(&["a.acmi", "b.acmi", "gone.acmi", "c.acmi"].map(entry));
        assert!(error.is_some_and(|e| e.starts_with("b.acmi: ")));
        assert!(!dir.join("a.acmi").exists() && !dir.join("c.acmi").exists());
        assert!(dir.join("kept.txt").exists());
        assert_eq!(delete_all(&[entry("gone.acmi")]), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
