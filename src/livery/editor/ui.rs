//! The editor's window: the tools at the left, the aircraft to paint on beside them.

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};
use stealth_i18n::{t, t_lines};
use stealth_livery::font::{Font, lettering};
use stealth_livery::format::{Facing, Layer, MAX_COLOURS, MAX_NAME, MAX_TEXT, Pattern, Stripe};
use stealth_livery::{Colour, Images, Insignia, Marks};

use super::super::store;
use super::super::wardrobe::{Liveries, Pick};
use super::view::{self, View};
use super::{Ask, Kit, LiveryEditor, Session, Spot, Tool, Work, insignia_of, kind_of};
use crate::aircraft::AircraftKind;
use crate::exchange;
use crate::layout::{Split, screen_filling, screen_window};
use crate::menu::{
    AMBER, BRIGHT, DIM, GREEN, Panel, big_button, facts, footer_rule, icon, icon_button, icon_text,
    section,
};
use crate::text_entry::{Charset, text_entry};

/// The tools' column, and the window width under which it stands over the picture.
const TOOLS: f32 = 330.0;
const NARROW: f32 = 760.0;

/// Paints of military aircraft: US Federal Standard 595 (its nearest for other countries').
const PAINTS: [(&str, u32); 40] = [
    ("FS 17875", 0xf2f2ec),
    ("FS 36622", 0xc3c5bd),
    ("FS 36495", 0xb4babb),
    ("FS 36440", 0xb3b2a4),
    ("FS 36375", 0x9aa3aa),
    ("FS 36320", 0x818b93),
    ("FS 36270", 0x81868a),
    ("FS 36251", 0x7a838a),
    ("FS 36231", 0x6c7377),
    ("FS 36176", 0x5e656a),
    ("FS 36118", 0x50585f),
    ("FS 36081", 0x3f4446),
    ("FS 35622", 0xb9ccd3),
    ("FS 35450", 0x86a9c0),
    ("FS 35237", 0x6b7f8f),
    ("FS 35231", 0x5583a6),
    ("FS 35164", 0x4a6075),
    ("FS 35109", 0x2d5674),
    ("FS 35042", 0x2a3441),
    ("FS 34424", 0xa3ae97),
    ("FS 34258", 0x6f8f55),
    ("FS 34227", 0x7a9478),
    ("FS 34102", 0x566440),
    ("FS 34097", 0x5a6248),
    ("FS 34092", 0x3a5145),
    ("FS 34086", 0x44473a),
    ("FS 34079", 0x3d4a38),
    ("FS 33617", 0xd8c9a0),
    ("FS 33531", 0xc9b083),
    ("FS 33446", 0xb39a72),
    ("FS 30400", 0xb58f66),
    ("FS 30219", 0x957150),
    ("FS 30140", 0x7d5b43),
    ("FS 30118", 0x6b5a42),
    ("FS 30051", 0x4f3f34),
    ("FS 33538", 0xf0ac1c),
    ("FS 32197", 0xd8602a),
    ("FS 31136", 0xa4252b),
    ("FS 15044", 0x1c3258),
    ("FS 37038", 0x1d1e20),
];

fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

fn colour32(c: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

fn title(tool: Tool) -> &'static str {
    match tool {
        Tool::Turn => t!("livery-tool-turn"),
        Tool::Brush => t!("livery-tool-brush"),
        Tool::Eraser => t!("livery-tool-eraser"),
        Tool::Stripe => t!("livery-tool-stripe"),
        Tool::Panel => t!("livery-tool-panel"),
        Tool::Fill => t!("livery-tool-fill"),
        Tool::Camo => t!("livery-tool-camo"),
        Tool::Text => t!("livery-tool-text"),
        Tool::Mark => t!("livery-tool-mark"),
        Tool::Pick => t!("livery-tool-pick"),
    }
}

fn side(f: Option<Facing>) -> &'static str {
    match f {
        None => t!("livery-everywhere"),
        Some(Facing::Up) => t!("livery-top"),
        Some(Facing::Down) => t!("livery-underside"),
        Some(Facing::Left) => t!("livery-left"),
        Some(Facing::Right) => t!("livery-right"),
        Some(Facing::Front) => t!("livery-front"),
        Some(Facing::Back) => t!("livery-back"),
    }
}

fn pattern(p: Pattern) -> &'static str {
    match p {
        Pattern::Blotch => t!("livery-pattern-blotch"),
        Pattern::Splinter => t!("livery-pattern-splinter"),
        Pattern::Digital => t!("livery-pattern-digital"),
        Pattern::Stripes => t!("livery-pattern-stripes"),
        Pattern::Bands => t!("livery-pattern-bands"),
    }
}

/// The insignia's pictures for their buttons.
#[derive(Default)]
pub struct MarkPictures(BTreeMap<String, egui::TextureHandle>);

impl MarkPictures {
    /// The player's own.
    fn own(&mut self, ctx: &egui::Context, id: &str, i: &Insignia) -> egui::TextureId {
        let texture = self.0.entry(id.into()).or_insert_with(|| {
            let px = i.pixels.iter();
            let px = px.map(|&[r, g, b, a]| egui::Color32::from_rgba_unmultiplied(r, g, b, a));
            let image = egui::ColorImage::new([i.width as usize, i.height as usize], px.collect());
            ctx.load_texture(format!("mark {id}"), image, default())
        });
        texture.id()
    }

    fn get(&mut self, ctx: &egui::Context, marks: &Marks, id: &str) -> Option<egui::TextureId> {
        const N: usize = 48;
        if !self.0.contains_key(id) {
            let shapes = marks.0.get(id)?;
            // All of it, in the middle.
            let half = marks.half_width(id)?.max(1.0) * 1.04;
            let mut px = vec![egui::Color32::TRANSPARENT; N * N];
            for (i, px) in px.iter_mut().enumerate() {
                let at = |k: usize| ((k as f32 + 0.5) / N as f32 * 2.0 - 1.0) * half;
                let q = Vec2::new(at(i % N), -at(i / N));
                for s in shapes.iter().filter(|s| s.form.distance(q) < 0.0) {
                    *px = colour32(s.color.0);
                }
            }
            let image = egui::ColorImage::new([N, N], px);
            let texture = ctx.load_texture(format!("mark {id}"), image, default());
            self.0.insert(id.into(), texture);
        }
        self.0.get(id).map(egui::TextureHandle::id)
    }
}

/// The fonts' samples for their buttons.
#[derive(Default)]
pub struct FontPictures(Vec<egui::TextureHandle>);

impl FontPictures {
    /// Pixels of a sample, and how many times finer they are than the button's points.
    const SIZE: [usize; 2] = [208, 56];
    const FINER: f32 = 2.0;

    /// Its picture (white) and its size on the button.
    fn get(&mut self, ctx: &egui::Context, font: Font) -> (egui::TextureId, egui::Vec2) {
        let [w, h] = Self::SIZE;
        if self.0.is_empty() {
            let sample = |f: Font| {
                let l = lettering("Ab 89", f);
                // Letter heights a pixel: as large as fits.
                let grain = (l.width / w as f32).max(2.0 * l.half_height() / h as f32) * 1.06;
                let px = (0..w * h).map(|i| {
                    let x = (i % w) as f32 + 0.5 - w as f32 / 2.0;
                    let y = h as f32 / 2.0 - (i / w) as f32 - 0.5;
                    let much = l.cover(Vec2::new(x, y) * grain, grain);
                    egui::Color32::from_white_alpha((much * 255.0) as u8)
                });
                let image = egui::ColorImage::new([w, h], px.collect());
                ctx.load_texture(format!("livery font {f:?}"), image, default())
            };
            self.0 = Font::ALL.map(sample).into();
        }
        let size = egui::vec2(w as f32, h as f32) / Self::FINER;
        (self.0[font as usize].id(), size)
    }
}

/// What a button of the window asks for.
enum Act {
    Save,
    /// Back to the menu, whatever is not saved.
    Close,
    Delete,
    Export,
    StartImport,
    Import(anyhow::Result<String>),
    /// Pick an insignia's image; it was picked.
    StartPicture,
    Picture(anyhow::Result<Vec<u8>>),
    StartFrom(Pick),
}

/// The window (while open).
pub(in crate::livery) fn window(
    mut contexts: EguiContexts,
    mut editor: ResMut<LiveryEditor>,
    mut liveries: ResMut<Liveries>,
    settings: Res<crate::settings::Settings>,
    mut pictures: Local<(MarkPictures, FontPictures)>,
    // The pointer's last place on the picture while it paints.
    mut last: Local<Option<egui::Pos2>>,
) -> Result {
    editor.view.texture =
        editor.view.picture().map(|p| contexts.add_image(EguiTextureHandle::Strong(p)));
    let ctx = contexts.ctx_mut()?;
    crate::menu::apply_reflow_zoom(ctx);
    crate::menu::add_icon_font(ctx);
    if ctx.global_style().visuals.window_fill != crate::menu::BG {
        ctx.all_styles_mut(crate::menu::apply_terminal_style);
    }
    let LiveryEditor { session: Some(s), kit, view, .. } = &mut *editor else { return Ok(()) };
    let mut act = exchange::take_incoming().pop().map(|(_, text)| Act::Import(text));
    if let Some(image) = exchange::take_pictures().pop() {
        act = Some(Act::Picture(image));
    }
    let typing = ctx.egui_wants_keyboard_input();
    if !typing {
        keys(ctx, s, kit);
    }
    let mut leave = !typing && ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if s.ask.is_none() {
        s.next = None;
    }
    let heading = format!("{}  ·  {}", t!("livery-title"), s.kind.name().to_uppercase());
    let note = if s.unsaved(kit) { t!("cust-unsaved") } else { "" };
    let vr = settings.vr;
    Panel::new(&heading).note(note).window(
        // All of the screen: the menu's scene is not drawn behind it (`menu_scene::quiet`).
        screen_window(ctx, "Livery editor", screen_filling(ctx)).order(egui::Order::Foreground),
        ctx,
        |ui| {
            let split = Split::new(ui, "livery editor");
            split.body_sized(ui, |ui, height| {
                let marks = &liveries.catalogue.marks;
                if ui.available_width() < NARROW {
                    picture(ui, s, kit, view, &mut last, height * 0.55);
                    let tools_height = (height * 0.45 - 12.0).max(80.0);
                    act = tools(ui, s, kit, &liveries, marks, &mut pictures, tools_height, vr)
                        .or(act.take());
                } else {
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(TOOLS, height),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                act =
                                    tools(ui, s, kit, &liveries, marks, &mut pictures, height, vr)
                                        .or(act.take());
                            },
                        );
                        ui.separator();
                        ui.vertical(|ui| picture(ui, s, kit, view, &mut last, height));
                    });
                }
            });
            split.footer(ui, |ui| {
                footer_rule(ui);
                act = footer(ui, s, &mut leave).or(act.take());
            });
        },
    );
    if (leave || s.next.is_some()) && s.ask.is_none() {
        if s.unsaved(kit) {
            s.ask = Some(Ask::Leave);
        } else {
            act = Some(Act::Close);
        }
    }
    if let Some(act) = act
        && obey(ctx, s, kit, &mut liveries, act)
    {
        *last = None;
        match s.next.take() {
            Some(kind) => editor.start(&liveries, kind),
            None => editor.session = None,
        }
    }
    Ok(())
}

/// The keyboard: MIRROR, UNDO and REDO, the brush's size.
fn keys(ctx: &egui::Context, s: &mut Session, kit: &mut Kit) {
    use egui::{Key, Modifiers};
    ctx.input_mut(|i| {
        let redo = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
            || i.consume_key(Modifiers::COMMAND, Key::Y);
        if redo {
            s.work.redo();
        } else if i.consume_key(Modifiers::COMMAND, Key::Z) {
            s.work.undo();
        }
        if i.consume_key(Modifiers::NONE, Key::M) {
            kit.mirror = !kit.mirror;
        }
        let bigger =
            i.key_pressed(Key::CloseBracket) as i32 - i.key_pressed(Key::OpenBracket) as i32;
        if bigger != 0 {
            kit.radius = (kit.radius * 1.25f32.powi(bigger)).clamp(BRUSH.0, BRUSH.1);
        }
    });
}

/// The brush's radius (metres).
const BRUSH: (f32, f32) = (0.02, 2.0);
/// The stripes' thickness (metres), and how far the pointer goes (pixels) to draw one from there
/// on: else it was a click.
const STRIPE: (f32, f32) = (0.02, 4.0);
const DRAWN: f32 = 6.0;

/// Does what was asked. Whether the editor closes.
fn obey(
    ctx: &egui::Context,
    s: &mut Session,
    kit: &mut Kit,
    liveries: &mut Liveries,
    act: Act,
) -> bool {
    // (Not without the camouflage shown, if that doesn't fit: the footer says so.)
    if matches!(act, Act::Save | Act::Export) && !s.work.paint_shown(kit) {
        s.ask = None;
        return false;
    }
    match act {
        Act::Close => return true,
        Act::Save => {
            let l = &mut s.work.livery;
            l.name = l.name.trim().into();
            if l.name.is_empty() {
                l.name = liveries.free_name(&s.aircraft, None);
            }
            match liveries.save_own(l, s.work.file.as_deref()) {
                Ok(slug) => {
                    s.work.keep(slug);
                    s.message = Some((t!("cust-saved").into(), false));
                    // (SAVE, asked on the way out.)
                    return s.ask.take() == Some(Ask::Leave);
                }
                Err(e) => s.message = Some((format!("{e:#}"), true)),
            }
        }
        Act::Delete => {
            if let Some(slug) = &s.work.file {
                match liveries.delete_own(&s.aircraft, slug) {
                    Ok(()) => return true,
                    Err(e) => s.message = Some((format!("{e:#}"), true)),
                }
            }
        }
        Act::Export => {
            s.message = Some(match store::export(&s.work.livery) {
                Ok(done) => (done.message(ctx), false),
                Err(e) => (format!("{e:#}"), true),
            });
        }
        Act::StartImport => start_import(s),
        Act::StartPicture => start_picture(s),
        Act::Picture(image) => match image.and_then(|data| insignia_of(&data)) {
            Ok(i) => {
                s.message = None;
                // (Ready to be painted.)
                s.work.paint_shown(kit);
                (kit.tool, kit.mark) = (Tool::Mark, i.id());
                s.work.pool.insert(i.id(), i);
            }
            Err(e) => {
                s.message = Some((t!("cust-import-failed", error = format!("{e:#}")), true));
            }
        },
        Act::Import(text) => {
            let done = text.and_then(|t| liveries.import(&t, &s.aircraft));
            s.message = Some(match done {
                Ok((l, slug)) => {
                    let kind = kind_of(&liveries.catalogue, &l.aircraft);
                    let aircraft = kind.map_or("", |k| k.name());
                    let said = t!("livery-imported", name = l.name.as_str(), aircraft = aircraft);
                    let images = l.images.clone();
                    if l.aircraft == s.aircraft && !s.unsaved(kit) {
                        let pool = std::mem::take(&mut s.work.pool);
                        s.work = Work::new(l, Some(slug));
                        s.work.pool = pool;
                    }
                    s.work.pool.extend(images);
                    (said, false)
                }
                Err(e) => (t!("cust-import-failed", error = format!("{e:#}")), true),
            });
        }
        Act::StartFrom(pick) => {
            let paint = liveries.paint_of(&s.aircraft, &pick);
            s.work.replace(paint.map_or(vec![], |p| p.livery.layers.clone()));
            kit.mark = liveries.first_mark(&s.aircraft, &s.work.livery.layers);
        }
    }
    false
}

/// IMPORT: the browser's file dialog, Android's paste field, the desktop's exports folder.
fn start_import(s: &mut Session) {
    s.message = None;
    #[cfg(target_arch = "wasm32")]
    if let Err(e) = exchange::web::upload() {
        s.message = Some((format!("{e:#}"), true));
    }
    #[cfg(target_os = "android")]
    {
        s.pasted = Some(String::new());
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let files = exchange::importable(store::EXPORTS);
        if files.is_empty() {
            let dir = exchange::export_dir(store::EXPORTS);
            let dir = dir.map_or(String::new(), |d| d.display().to_string());
            s.message = Some((t!("cust-import-none", path = dir), true));
        } else {
            s.importing = Some((files, false));
        }
    }
}

/// IMPORT IMAGE: the browser's file dialog, the desktop's insignia folder.
fn start_picture(s: &mut Session) {
    s.message = None;
    #[cfg(target_arch = "wasm32")]
    if let Err(e) = exchange::web::upload_picture() {
        s.message = Some((format!("{e:#}"), true));
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let files = exchange::pictures(store::INSIGNIA);
        if files.is_empty() {
            let dir = exchange::export_dir(store::INSIGNIA);
            if let Some(d) = &dir {
                let _ = std::fs::create_dir_all(d);
            }
            let dir = dir.map_or(String::new(), |d| d.display().to_string());
            s.message = Some((t!("livery-insignia-none", path = dir), true));
        } else {
            s.importing = Some((files, true));
        }
    }
}

/// The desktop's list of files to import, Android's paste field.
fn import_list(ui: &mut egui::Ui, s: &mut Session) -> Option<Act> {
    let mut act = None;
    let mut done = false;
    if let Some(text) = s.pasted.as_mut() {
        ui.label(egui::RichText::new(t!("livery-paste")).color(DIM));
        ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(f32::INFINITY));
        if ui.button(icon_text(ui, icon::DONE, t!("cust-import"))).clicked() {
            act = Some(Act::Import(Ok(std::mem::take(text))));
            done = true;
        }
    } else if let Some((files, pictures)) = &s.importing {
        ui.label(egui::RichText::new(t!("cust-import-pick")).color(DIM));
        egui::ScrollArea::vertical().id_salt("livery imports").max_height(120.0).show(ui, |ui| {
            for (name, path) in files {
                let name = egui::RichText::new(name).color(GREEN);
                if ui.selectable_label(false, name).clicked() {
                    act = Some(if *pictures {
                        Act::Picture(exchange::read_picture(path))
                    } else {
                        Act::Import(std::fs::read_to_string(path).map_err(Into::into))
                    });
                    done = true;
                }
            }
        });
    } else {
        return None;
    }
    if ui.button(icon_text(ui, icon::CANCEL, t!("cancel"))).clicked() || done {
        (s.pasted, s.importing) = (None, None);
    }
    act
}

/// The messages and questions, and the window's buttons.
fn footer(ui: &mut egui::Ui, s: &mut Session, leave: &mut bool) -> Option<Act> {
    let mut act = import_list(ui, s);
    if s.work.full {
        ui.label(egui::RichText::new(t!("livery-full")).color(AMBER));
    } else if let Some((text, error)) = &s.message {
        ui.label(egui::RichText::new(text).color(if *error { AMBER } else { GREEN }));
    }
    let button = |ui: &mut egui::Ui, icon, text: &str| ui.add(big_button(text).icon(icon));
    if let Some(ask) = s.ask {
        let (question, go) = match ask {
            Ask::Leave => (t!("livery-leave-unsaved"), t!("cust-leave")),
            Ask::Delete => (t!("livery-delete-ask"), t!("cust-delete-confirm")),
        };
        ui.label(egui::RichText::new(question).color(AMBER));
        ui.horizontal_wrapped(|ui| {
            if button(ui, icon::CANCEL, t!("cancel")).clicked() {
                (s.ask, s.next) = (None, None);
            }
            if ask == Ask::Leave && button(ui, icon::SAVE, t!("cust-save")).clicked() {
                act = Some(Act::Save);
            }
            let icon = if ask == Ask::Leave { icon::BACK } else { icon::DELETE };
            if button(ui, icon, go).clicked() {
                act = Some(if ask == Ask::Leave { Act::Close } else { Act::Delete });
            }
        });
        return act;
    }
    ui.horizontal_wrapped(|ui| {
        *leave |= facts(button(ui, icon::BACK, t!("back")), t_lines!("back.facts")).clicked();
        let save = ui.add(big_button(t!("cust-save")).icon(icon::SAVE).primary());
        if facts(save, t_lines!("livery-save-note")).clicked() {
            act = Some(Act::Save);
        }
        let export = button(ui, icon::DOWNLOAD, t!("cust-export"));
        if facts(export, t_lines!("livery-export-note")).clicked() {
            act = Some(Act::Export);
        }
        let import = button(ui, icon::LOAD, t!("cust-import"));
        if facts(import, t_lines!("livery-import-note")).clicked() {
            act = Some(Act::StartImport);
        }
        if s.work.file.is_some() && button(ui, icon::DELETE, t!("cust-delete")).clicked() {
            s.ask = Some(Ask::Delete);
        }
    });
    act
}

/// The column of tools.
#[allow(clippy::too_many_arguments)]
fn tools(
    ui: &mut egui::Ui,
    s: &mut Session,
    kit: &mut Kit,
    liveries: &Liveries,
    marks: &Marks,
    pictures: &mut (MarkPictures, FontPictures),
    height: f32,
    vr: bool,
) -> Option<Act> {
    let mut act = None;
    let area = egui::ScrollArea::vertical().id_salt("livery tools").auto_shrink([false, false]);
    area.max_height(height).show(ui, |ui| {
        ui.set_width((ui.available_width() - 14.0).max(160.0));
        aircraft(ui, s, liveries);
        let name = &mut s.work.livery.name;
        text_entry(ui, "livery name", name, MAX_NAME, Charset::Text, vr, t!("cust-name"));
        act = start_from(ui, s, liveries);
        ui.horizontal(|ui| {
            let work = &mut s.work;
            let undo = egui::Button::new(icon_text(ui, icon::RESET, t!("livery-undo")));
            if ui.add_enabled(work.can_undo(), undo).clicked() {
                work.undo();
            }
            let redo = egui::Button::new(icon_text(ui, icon::REFRESH, t!("livery-redo")));
            if ui.add_enabled(work.can_redo(), redo).clicked() {
                work.redo();
            }
        });
        let mirror = ui.checkbox(&mut kit.mirror, t!("livery-mirror"));
        facts(mirror, t_lines!("livery-mirror-note"));
        section(ui, t!("livery-tools"));
        ui.horizontal_wrapped(|ui| {
            for tool in Tool::ALL {
                if ui.selectable_label(kit.tool == tool, title(tool)).clicked() && kit.tool != tool
                {
                    if tool == Tool::Pick {
                        kit.before = kit.tool;
                    }
                    kit.tool = tool;
                }
            }
        });
        ui.add_space(6.0);
        act = options(ui, s, kit, marks, pictures, vr).or(act.take());
    });
    act
}

/// The aircraft that is painted: another one asks about changes that aren't saved.
fn aircraft(ui: &mut egui::Ui, s: &mut Session, liveries: &Liveries) {
    egui::ComboBox::from_id_salt("livery aircraft")
        .selected_text(s.kind.name())
        .width(ui.available_width())
        .height(500.0)
        .show_ui(ui, |ui| {
            for kind in AircraftKind::ALL {
                if liveries.catalogue.type_of(kind.spec().model).is_some()
                    && ui.selectable_label(kind == s.kind, kind.name()).clicked()
                    && kind != s.kind
                {
                    // (Not over a question still open.)
                    s.ask = None;
                    s.next = Some(kind);
                }
            }
        });
}

/// START FROM: the game's liveries, the player's others, a blank one.
fn start_from(ui: &mut egui::Ui, s: &Session, liveries: &Liveries) -> Option<Act> {
    let mut act = None;
    egui::ComboBox::from_id_salt("livery start")
        .selected_text(t!("livery-start-from"))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            let mut item = |ui: &mut egui::Ui, pick: Pick, name: &str| {
                if ui.selectable_label(false, name).clicked() {
                    act = Some(Act::StartFrom(pick));
                }
            };
            item(ui, Pick::Unpainted, t!("livery-unpainted"));
            for (slug, p) in &liveries.own {
                if p.livery.aircraft == s.aircraft && s.work.file.as_ref() != Some(slug) {
                    item(ui, Pick::Own(slug.clone()), &p.livery.name);
                }
            }
            for e in liveries.catalogue.of(&s.aircraft) {
                item(ui, Pick::Game(e.id.clone()), &e.name);
            }
        });
    act
}

fn slider(
    ui: &mut egui::Ui,
    v: &mut f32,
    range: (f32, f32),
    text: &str,
    unit: &str,
) -> egui::Response {
    let s = egui::Slider::new(v, range.0..=range.1).text(text).suffix(unit);
    let s = if unit == " m" { s.logarithmic(true).max_decimals(2) } else { s.max_decimals(0) };
    ui.add(s)
}

/// A button with a picture, `on` if it is the one chosen.
fn chosen(image: egui::Image<'_>, on: bool) -> egui::Button<'_> {
    let edge = if on { BRIGHT } else { crate::menu::FRAME };
    egui::Button::image(image).stroke(egui::Stroke::new(if on { 2.0 } else { 1.0 }, edge))
}

/// The chosen tool's own settings.
fn options(
    ui: &mut egui::Ui,
    s: &mut Session,
    kit: &mut Kit,
    marks: &Marks,
    pictures: &mut (MarkPictures, FontPictures),
    vr: bool,
) -> Option<Act> {
    let mut act = None;
    ui.spacing_mut().slider_width = (ui.available_width() - 190.0).max(60.0);
    match kit.tool {
        Tool::Brush | Tool::Eraser => {
            slider(ui, &mut kit.radius, BRUSH, t!("livery-size"), " m");
            let smooth = slider(ui, &mut kit.smooth, (0.0, 100.0), t!("livery-smooth"), "%");
            facts(smooth, t_lines!("livery-smooth-note"));
        }
        Tool::Stripe => {
            slider(ui, &mut kit.stripe_width, STRIPE, t!("livery-thickness"), " m");
            slider(ui, &mut kit.stripe_angle, (-90.0, 90.0), t!("livery-angle"), "°");
            let way = |ui: &mut egui::Ui, on, text: &str| ui.radio(on, text);
            let projected = way(ui, !kit.stripe_hull, t!("livery-stripe-projected"));
            if facts(projected, t_lines!("livery-stripe-projected-note")).clicked() {
                kit.stripe_hull = false;
            }
            let hull = way(ui, kit.stripe_hull, t!("livery-stripe-hull"));
            if facts(hull, t_lines!("livery-stripe-hull-note")).clicked() {
                kit.stripe_hull = true;
            }
            ui.label(egui::RichText::new(t!("livery-stripe-hint")).small().color(DIM));
        }
        Tool::Fill | Tool::Camo => {
            egui::ComboBox::from_id_salt("livery side")
                .selected_text(side(kit.facing))
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    use Facing::{Back, Down, Front, Left, Right, Up};
                    for f in [None, Some(Up), Some(Down), Some(Left), Some(Right)]
                        .into_iter()
                        .chain([Some(Front), Some(Back)])
                    {
                        ui.selectable_value(&mut kit.facing, f, side(f));
                    }
                });
        }
        Tool::Text => {
            let hint = t!("livery-text-hint");
            text_entry(ui, "livery text", &mut kit.text, MAX_TEXT, Charset::Text, vr, hint);
            slider(ui, &mut kit.text_height, (0.05, 4.0), t!("livery-size"), " m");
            slider(ui, &mut kit.turn, (-180.0, 180.0), t!("livery-turned"), "°");
            section(ui, t!("livery-font"));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                for font in Font::ALL {
                    let sample = egui::Image::new(pictures.1.get(ui.ctx(), font)).tint(GREEN);
                    if ui.add(chosen(sample, kit.font == font)).clicked() {
                        kit.font = font;
                    }
                }
            });
        }
        Tool::Mark => {
            slider(ui, &mut kit.mark_size, (0.05, 5.0), t!("livery-size"), " m");
            slider(ui, &mut kit.turn, (-180.0, 180.0), t!("livery-turned"), "°");
            // (On Android a file is out of reach: only those of an imported livery.)
            if !cfg!(target_os = "android") {
                let import = big_button(t!("livery-insignia-import")).icon(icon::LOAD);
                if facts(ui.add(import), t_lines!("livery-insignia-note")).clicked() {
                    act = Some(Act::StartPicture);
                }
            }
            own_marks(ui, kit, &s.work.pool, &mut pictures.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                for id in marks.0.keys() {
                    let Some(tex) = pictures.0.get(ui.ctx(), marks, id) else { continue };
                    let image = egui::Image::new((tex, egui::vec2(36.0, 36.0)));
                    if ui.add(chosen(image, kit.mark == *id)).clicked() {
                        kit.mark = id.clone();
                    }
                }
            });
        }
        Tool::Turn | Tool::Panel | Tool::Pick => {}
    }
    if kit.tool == Tool::Camo {
        camo_options(ui, kit);
    }
    if matches!(kit.tool, Tool::Fill | Tool::Camo) {
        let paint = ui.add(big_button(t!("livery-paint")).icon(icon::DONE));
        if paint.clicked() {
            if kit.tool == Tool::Camo {
                s.work.paint_shown(kit);
            } else if let Some(l) = kit.coat() {
                s.work.paint(l);
            }
        }
    }
    let coloured = [Tool::Brush, Tool::Stripe, Tool::Panel, Tool::Fill, Tool::Text, Tool::Pick];
    if coloured.contains(&kit.tool) {
        section(ui, t!("livery-colour"));
        swatches(ui, &mut kit.colour);
    }
    act
}

/// The player's own insignia.
fn own_marks(ui: &mut egui::Ui, kit: &mut Kit, own: &Images, pictures: &mut MarkPictures) {
    if own.is_empty() {
        return;
    }
    section(ui, t!("livery-yours"));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        for (id, i) in own {
            let size = egui::vec2(i.width as f32, i.height as f32);
            let size = size * (36.0 / size.max_elem());
            let image = egui::Image::new((pictures.own(ui.ctx(), id, i), size));
            let button = chosen(image, kit.mark == *id).min_size(egui::vec2(44.0, 44.0));
            if ui.add(button).clicked() {
                kit.mark = id.clone();
            }
        }
    });
    section(ui, t!("livery-game"));
}

/// The paints, and a free choice.
fn swatches(ui: &mut egui::Ui, colour: &mut [u8; 3]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size = egui::vec2(90.0, 28.0);
        ui.color_edit_button_srgb(colour);
        ui.label(egui::RichText::new(Colour(*colour).to_string()).monospace().color(DIM));
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
        for (name, c) in PAINTS {
            let c = rgb(c);
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
            ui.painter().rect_filled(rect, 0.0, colour32(c));
            let edge = if *colour == c { BRIGHT } else { crate::menu::FRAME };
            let edge = egui::Stroke::new(if *colour == c { 2.0 } else { 1.0 }, edge);
            ui.painter().rect_stroke(rect, 0.0, edge, egui::StrokeKind::Inside);
            if resp.on_hover_text(name).clicked() {
                *colour = c;
            }
        }
    });
}

fn camo_options(ui: &mut egui::Ui, kit: &mut Kit) {
    let c = &mut kit.camo;
    ui.horizontal_wrapped(|ui| {
        use Pattern::{Bands, Blotch, Digital, Splinter, Stripes};
        for p in [Blotch, Splinter, Digital, Stripes, Bands] {
            ui.selectable_value(&mut c.pattern, p, pattern(p));
        }
    });
    slider(ui, &mut c.scale, (0.3, 12.0), t!("livery-size"), " m");
    let mut cover = c.cover * 100.0;
    slider(ui, &mut cover, (5.0, 95.0), t!("livery-cover"), "%");
    c.cover = (cover / 100.0 * 1000.0).round() / 1000.0;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size = egui::vec2(34.0, 28.0);
        for col in &mut c.colors {
            ui.color_edit_button_srgb(&mut col.0);
        }
        if c.colors.len() < MAX_COLOURS && icon_button(ui, icon::ZOOM_IN).clicked() {
            c.colors.push(Colour(kit.colour));
        }
        if c.colors.len() > 1 && icon_button(ui, icon::ZOOM_OUT).clicked() {
            c.colors.pop();
        }
    });
    if ui.button(icon_text(ui, icon::NEW_MISSION, t!("livery-another"))).clicked() {
        c.seed = c.seed.wrapping_add(1);
    }
}

/// The aircraft: painted on with the left button, turned with the right one, moved with the
/// middle one, nearer and further with the wheel; the views' buttons under it.
fn picture(
    ui: &mut egui::Ui,
    s: &mut Session,
    kit: &mut Kit,
    view: &mut View,
    last: &mut Option<egui::Pos2>,
    height: f32,
) {
    let below = 2.0 * (ui.spacing().interact_size.y.max(24.0) + ui.spacing().item_spacing.y) + 8.0;
    let aspect = view::W as f32 / view::H as f32;
    let width = ui.available_width().min((height - below).max(80.0) * aspect);
    let size = egui::vec2(width, width / aspect);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::drag());
    if let Some(tex) = view.texture {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        ui.painter().image(tex, rect, uv, egui::Color32::WHITE);
    }
    let share = |p: egui::Pos2| (p - rect.min) / rect.size();
    if let (Some(body), Some(frame)) = (s.body.clone(), view.frame) {
        let pointer = ui.input(|i| i.pointer.interact_pos()).filter(|p| rect.contains(*p));
        let held = |b| ui.input(|i| i.pointer.button_down(b));
        let on = resp.is_pointer_button_down_on() || resp.dragged();
        let turning = on
            && (held(egui::PointerButton::Secondary)
                || kit.tool == Tool::Turn && held(egui::PointerButton::Primary));
        let moving = on && held(egui::PointerButton::Middle);
        if turning {
            view.look.turn(resp.drag_delta());
        } else if moving {
            view.look.pan(&frame, resp.drag_delta() / rect.height());
        }
        let at = pointer.filter(|_| resp.hovered() || on);
        let under = at.and_then(|p| view.spot(&body, share(p)));
        if resp.hovered() {
            let scroll = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta).y);
            let factor = (scroll * 0.004).exp() * ui.input(|i| i.zoom_delta());
            if factor != 1.0 {
                let (was, seen) = (view.look.zoom, s.way.start().and_then(|_| view.seen(&body)));
                view.look.zoom_by(factor, &frame, under.map(|u| u.0.at));
                // (A stroke being painted stays as it is on the aircraft.)
                if let Some(seen) = seen {
                    s.way.zoom_by(view.look.zoom / was, |p| {
                        let at = view.look.project(&frame, seen.point(share(p)));
                        at.map_or(p, |at| rect.min + at * rect.size())
                    });
                }
            }
        }
        let down = on && held(egui::PointerButton::Primary) && !turning && !moving;
        // The press itself, for the tools that work once a click.
        let pressed = down && last.is_none();
        let mut stripe = None;
        match kit.tool {
            Tool::Brush | Tool::Eraser => {
                // (Not with the click that took a colour, which gave the brush back.)
                let painting = pressed || down && s.way.start().is_some();
                if painting && let Some(to) = pointer {
                    brush(s, kit, view, &frame, rect, to);
                } else if !down {
                    s.work.end_stroke();
                    s.way = default();
                }
                if let Some((spot, _)) = under {
                    ring(ui, view, &frame, rect, spot, kit.radius);
                }
            }
            Tool::Stripe => {
                let to = if down { ui.input(|i| i.pointer.interact_pos()) } else { at };
                if pressed {
                    s.stripe = to.map(share);
                }
                let from = s.stripe.filter(|_| down);
                stripe = to.map(|to| {
                    let from = from.unwrap_or(share(to));
                    let drawn = ((share(to) - from) * rect.size()).length() > DRAWN;
                    // As thick as set on the surface where it begins, or ends.
                    let depth = [from, share(to)].into_iter().find_map(|p| view.spot(&body, p));
                    let depth = depth.map_or(frame.centre, |(spot, _)| spot.at);
                    let to = drawn.then_some(share(to));
                    kit.stripe(&view.look, &frame, from, to, depth)
                });
                if !down
                    && s.stripe.take().is_some()
                    && !turning
                    && !moving
                    && let Some(l) = s.ghost.take()
                {
                    s.work.paint(l);
                }
                if let Some(Layer::Stripe(l)) = &stripe {
                    edges(ui, view, &frame, rect, l);
                }
            }
            Tool::Pick => {
                if pressed && let Some((spot, face)) = under {
                    if let Some(c) = view.colour_at(&body, spot.at, face) {
                        kit.colour = c.0;
                    }
                    kit.tool = kit.before;
                }
            }
            _ => {
                if pressed
                    && let Some((spot, _)) = under
                    && let Some(l) = kit.layer_at(spot)
                {
                    s.work.paint(l);
                }
            }
        }
        // What a click would paint shows under the pointer; the camouflage chosen all over.
        s.ghost = match kit.tool {
            Tool::Text | Tool::Mark if !down => under.and_then(|(spot, _)| kit.layer_at(spot)),
            Tool::Camo => kit.coat(),
            Tool::Stripe if !turning && !moving => stripe,
            _ => None,
        };
        *last = if down { pointer.or(*last) } else { None };
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "...",
            egui::FontId::monospace(30.0),
            BRIGHT,
        );
    }
    ui.ctx().request_repaint();
    ui.horizontal_wrapped(|ui| {
        let sides = [
            (Facing::Left, -90.0, 0.0),
            (Facing::Right, 90.0, 0.0),
            (Facing::Up, 0.0, 90.0),
            (Facing::Down, 0.0, -90.0),
            (Facing::Front, 180.0, 0.0),
            (Facing::Back, 0.0, 0.0),
        ];
        for (f, yaw, pitch) in sides {
            if ui.button(side(Some(f))).clicked() {
                view.look.from_side(yaw, pitch);
                if let (Some(frame), Some(body)) = (&view.frame, &s.body) {
                    view.look.fit(frame, body);
                }
            }
        }
        if let Some(frame) = view.frame {
            if icon_button(ui, icon::ZOOM_OUT).clicked() {
                view.look.zoom_by(1.0 / 1.4, &frame, None);
            }
            if icon_button(ui, icon::ZOOM_IN).clicked() {
                view.look.zoom_by(1.4, &frame, None);
            }
        }
    });
    ui.label(egui::RichText::new(t!("livery-hint")).small().color(DIM));
}

/// The brush along the pointer's way, on to `to`.
fn brush(
    s: &mut Session,
    kit: &Kit,
    view: &View,
    frame: &view::Frame,
    rect: egui::Rect,
    to: egui::Pos2,
) {
    let start = s.way.start();
    let Some(places) = s.way.go(to, kit.smooth) else { return };
    let Some(body) = s.body.clone() else { return };
    let Some(seen) = view.seen(&body) else { return };
    let find = |p: egui::Pos2| seen.spot((p - rect.min) / rect.size());
    let mut last: Option<Spot> = start.and_then(find);
    let color = (kit.tool == Tool::Brush).then_some(Colour(kit.colour));
    let mut loose = Vec::new();
    for (k, p) in places.at.into_iter().enumerate() {
        let Some(spot) = find(p) else {
            last = None;
            continue;
        };
        // Beyond an edge, or from the background: apart from the stroke so far.
        let step = places.step / rect.height();
        let near = view.look.metres(frame, spot.at) * step * 8.0 + kit.radius;
        let apart = last.is_none_or(|l| l.at.distance(spot.at) > near);
        if k < places.settled {
            s.work.stroke(spot, color, kit.radius, kit.mirror, apart);
        } else {
            loose.push((spot, apart));
        }
        last = Some(spot);
    }
    s.work.loose(loose, color, kit.radius, kit.mirror);
}

/// The edges of the stripe being drawn, before the aircraft is painted with it.
fn edges(ui: &egui::Ui, view: &View, frame: &view::Frame, rect: egui::Rect, s: &Stripe) {
    let (mut a, mut b) = (Vec3::from(s.from), Vec3::from(s.to));
    let along = (b - a).normalize_or_zero();
    let side = (Vec3::from(s.eye) - a).cross(along).normalize_or_zero() * s.width / 2.0;
    if s.whole {
        (a, b) = (a - along * 100.0, a + along * 100.0);
    }
    let points = [a + side, b + side, b - side, a - side]
        .map(|p| view.look.project(frame, p).map(|p| rect.min + p * rect.size()));
    let [Some(p), Some(q), Some(r), Some(t)] = points else { return };
    let painter = ui.painter().with_clip_rect(rect);
    for (width, c) in [(3.0, egui::Color32::from_black_alpha(120)), (1.0, egui::Color32::WHITE)] {
        painter.add(egui::Shape::closed_line(vec![p, q, r, t], egui::Stroke::new(width, c)));
    }
}

/// The brush's size on the surface under the pointer.
fn ring(
    ui: &egui::Ui,
    view: &View,
    frame: &view::Frame,
    rect: egui::Rect,
    spot: Spot,
    radius: f32,
) {
    let (a, b) = spot.normal.any_orthonormal_pair();
    let points: Vec<egui::Pos2> = (0..=36)
        .filter_map(|k| {
            let (s, c) = (k as f32 / 36.0 * std::f32::consts::TAU).sin_cos();
            let p = view.look.project(frame, spot.at + (a * c + b * s) * radius)?;
            Some(rect.min + p * rect.size())
        })
        .collect();
    let painter = ui.painter().with_clip_rect(rect);
    painter.line(points.clone(), egui::Stroke::new(3.0, egui::Color32::from_black_alpha(120)));
    painter.line(points, egui::Stroke::new(1.0, egui::Color32::WHITE));
}

#[cfg(test)]
mod tests {
    use stealth_livery::Livery;
    use stealth_livery::format::Layer;

    use super::super::tests::{off, wing};
    use super::*;

    /// The picture of a wing seen from above, and the mouse on it.
    struct Easel {
        ctx: egui::Context,
        s: Session,
        kit: Kit,
        view: View,
        last: Option<egui::Pos2>,
    }

    impl Easel {
        fn new(kit: Kit) -> Self {
            let body = wing();
            let mut view = View::default();
            view.frame = Some(view::Frame::of(&body));
            view.look.from_side(0.0, 90.0);
            let s = Session {
                kind: AircraftKind::ALL[0],
                aircraft: String::new(),
                work: Work::new(Livery::new("Test", "f16", vec![]), None),
                way: default(),
                ghost: None,
                stripe: None,
                body: Some(body),
                ask: None,
                next: None,
                message: None,
                importing: None,
                pasted: None,
            };
            let mut easel = Self { ctx: default(), s, kit, view, last: None };
            // (A frame for egui to know where the picture is.)
            easel.frame(vec![]);
            easel
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 700.0));
            let input = egui::RawInput { screen_rect: Some(screen), events, ..default() };
            let Self { ctx, s, kit, view, last } = self;
            let mut out = ctx.run_ui(input, |ui| picture(ui, s, kit, view, last, 600.0));
            out.textures_delta.clear();
        }

        /// The mouse goes to a point, its left button goes down or up there.
        fn mouse(&mut self, x: f32, y: f32, pressed: Option<bool>) {
            let (pos, button) = (egui::pos2(x, y), egui::PointerButton::Primary);
            let press =
                |pressed| egui::Event::PointerButton { pos, button, pressed, modifiers: default() };
            let go = std::iter::once(egui::Event::PointerMoved(pos));
            self.frame(go.chain(pressed.map(press)).collect());
        }

        /// The points of the one layer there is.
        fn points(layers: &[Layer]) -> Vec<[f32; 3]> {
            let [Layer::Brush(s)] = layers else { panic!("{layers:?}") };
            s.points.clone()
        }
    }

    /// The click that takes a colour gives the brush back, but isn't one of the brush's.
    #[test]
    fn taking_a_colour_paints_nothing() {
        let mut e = Easel::new(Kit { tool: Tool::Pick, ..default() });
        e.mouse(400.0, 250.0, Some(true));
        assert_eq!(e.kit.tool, Tool::Brush);
        e.mouse(410.0, 250.0, None);
        assert!(!e.s.work.stroking());
        e.mouse(410.0, 250.0, Some(false));
        assert!(e.s.work.livery.layers.is_empty());
        // The next one is.
        e.mouse(410.0, 250.0, Some(true));
        e.mouse(410.0, 250.0, Some(false));
        assert_eq!(Easel::points(&e.s.work.livery.layers).len(), 1);
    }

    #[test]
    fn smoothed_all_the_way_a_shaky_stroke_is_a_straight_line() {
        let mut e = Easel::new(Kit { smooth: 100.0, ..default() });
        e.mouse(250.0, 200.0, Some(true));
        for k in 1..=20 {
            let k = k as f32;
            e.mouse(250.0 + k * 10.0, 200.0 + k * 5.0 + 9.0 * (k * 1.3).sin(), None);
        }
        let shown = e.s.work.live();
        e.mouse(450.0, 300.0, Some(false));
        assert_eq!(e.s.work.livery.layers, shown);
        assert_eq!(Easel::points(&shown).len(), 2, "its ends");
    }

    /// Zoomed under the brush, a stroke stays as it is on the aircraft, its loose end too.
    #[test]
    fn a_zoom_does_not_move_the_stroke() {
        let mut e = Easel::new(Kit { smooth: 80.0, ..default() });
        e.mouse(250.0, 250.0, Some(true));
        for k in 1..=30 {
            let (sin, cos) = (k as f32 / 30.0 * std::f32::consts::PI).sin_cos();
            e.mouse(350.0 - 100.0 * cos, 250.0 - 100.0 * sin, None);
        }
        let before = Easel::points(&e.s.work.live());
        assert!(before.len() > 4, "a curve");
        e.frame(vec![egui::Event::Zoom(1.5)]);
        let after = Easel::points(&e.s.work.live());
        assert_eq!(e.view.look.zoom, 1.5);
        let worst = after.iter().map(|p| off(*p, &before)).fold(0.0, f32::max);
        assert!(worst < 0.02, "{worst} m");
        assert_eq!(after[0], before[0]);
        assert!(off(before[before.len() - 1], &after[after.len() - 2..]) < 0.02, "to the pointer");
    }
}
