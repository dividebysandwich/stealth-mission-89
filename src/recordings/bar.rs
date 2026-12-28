//! The bar at the bottom of the screen while a recording plays: its time, pause and speed, whom
//! the camera goes with, HIDE. Esc brings it back (`flight_menu::toggle`), and with the bar up
//! opens the in-flight menu.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, PrimaryEguiContext, egui};
use stealth_i18n::{t, t_lines};

use super::acmi::Kind;
use super::clock;
use super::play::{PlaySystems, Playback};
use crate::flight_menu::FlightMenu;
use crate::menu::{AMBER, BRIGHT, DIM, EDGE, FIELD, FRAME, GREEN, facts, icon, icon_button};
use crate::settings::AppState;

pub(super) struct BarPlugin;

impl Plugin for BarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (test_script, keys, overlay)
                .chain()
                .before(PlaySystems)
                .run_if(in_state(AppState::Flight))
                .run_if(resource_exists::<Playback>),
        )
        .add_systems(
            EguiPrimaryContextPass,
            bar.run_if(in_state(AppState::Flight)).run_if(resource_exists::<Playback>),
        );
    }
}

/// The arrow keys jump this far (s).
const JUMP: f64 = 10.0;

/// Space pauses, left and right jump, up and down change the speed, page up and down the
/// aircraft, C the camera; the bar up or not.
fn keys(mut p: ResMut<Playback>, keys: Res<ButtonInput<KeyCode>>, menu: Res<FlightMenu>) {
    if menu.open {
        return;
    }
    let t = p.t;
    for k in keys.get_just_pressed() {
        match k {
            KeyCode::Space => play_pause(&mut p),
            KeyCode::ArrowLeft => p.jump(t - JUMP),
            KeyCode::ArrowRight => p.jump(t + JUMP),
            KeyCode::Home => p.jump(0.0),
            KeyCode::End => {
                let end = p.rec.end;
                p.jump(end);
            }
            KeyCode::ArrowUp => p.step_speed(1),
            KeyCode::ArrowDown => p.step_speed(-1),
            KeyCode::PageUp => p.follow_next(-1),
            KeyCode::PageDown => p.follow_next(1),
            KeyCode::KeyC => {
                let free = !p.free;
                p.set_free(free);
            }
            _ => {}
        }
    }
}

/// At the end it starts again.
fn play_pause(p: &mut Playback) {
    p.playing = !p.playing;
    if p.playing && p.t >= p.rec.end {
        p.jump(0.0);
    }
}

/// `--playback-script "<seconds>:<what>[=<value>],..."`: what is done to the playback that long
/// after it starts, without a pointer or a keyboard (screenshots): seek, speed, pause, next,
/// free, hide, esc, shot=<file.png>, leave, quit.
fn test_script(
    mut commands: Commands,
    mut p: ResMut<Playback>,
    real: Res<Time<Real>>,
    (mut exit, mut next): (MessageWriter<AppExit>, ResMut<NextState<AppState>>),
    mut script: Local<Option<Vec<(f32, String)>>>,
    mut since: Local<f32>,
    mut actions: MessageWriter<crate::input::ActionEvent>,
) {
    let script = script.get_or_insert_with(|| {
        let args: Vec<String> = std::env::args().collect();
        let at = args.iter().position(|a| a == "--playback-script");
        let text = at.and_then(|i| args.get(i + 1)).cloned().unwrap_or_default();
        text.split(',')
            .filter_map(|s| s.split_once(':'))
            .filter_map(|(t, what)| Some((t.parse().ok()?, what.to_string())))
            .collect()
    });
    if script.is_empty() {
        return;
    }
    *since += real.delta_secs();
    let now = *since;
    script.retain(|(t, what)| {
        if *t > now {
            return true;
        }
        let (what, value) = what.split_once('=').unwrap_or((what, ""));
        let number = value.parse::<f64>().unwrap_or(0.0);
        info!("playback script: {what} {value} (at {:.1} s)", p.t);
        match what {
            "seek" => p.jump(number),
            "speed" => p.speed = number as f32,
            "pause" => play_pause(&mut p),
            "next" => p.follow_next(1),
            "free" => {
                let free = !p.free;
                p.set_free(free);
            }
            "hide" => p.hidden = true,
            "esc" => {
                actions.write(crate::input::ActionEvent(crate::input::Action::Menu));
            }
            "shot" => {
                use bevy::render::view::screenshot::{Screenshot, save_to_disk};
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(value.to_string()));
            }
            "leave" => next.set(AppState::Menu),
            "quit" => {
                exit.write(AppExit::Success);
            }
            _ => warn!("playback script: {what}?"),
        }
        false
    });
}

/// The camera with the bar's egui context.
#[derive(Component)]
struct BarCamera;

/// The context comes and goes with the bar: the in-flight menu's dialogs have their own.
#[allow(clippy::type_complexity)]
fn overlay(
    mut commands: Commands,
    mut p: ResMut<Playback>,
    menu: Res<FlightMenu>,
    tagged: Query<Entity, With<BarCamera>>,
    mut cams: Query<&mut Msaa, With<BarCamera>>,
    (eye, presenter): (
        Query<&Msaa, (With<crate::camera::EyeCamera>, Without<BarCamera>)>,
        Query<&Msaa, (With<crate::render_scale::Presenter>, Without<BarCamera>)>,
    ),
) {
    let want = !p.hidden && !menu.open;
    // As the 3D view's (`campaign::ops::overlay`).
    let msaa = crate::render_scale::overlay_msaa(presenter.iter().next(), eye.iter().next());
    for mut m in &mut cams {
        if *m != msaa {
            *m = msaa;
        }
    }
    if want == !tagged.is_empty() {
        return;
    }
    if want {
        commands.spawn((
            Camera2d,
            Camera { order: 50, clear_color: ClearColorConfig::None, ..default() },
            msaa,
            BarCamera,
            PrimaryEguiContext,
            DespawnOnExit(AppState::Flight),
        ));
    } else {
        for e in &tagged {
            commands.entity(e).try_despawn();
        }
        p.pointer_taken = false;
    }
}

fn bar(
    mut contexts: EguiContexts,
    mut p: ResMut<Playback>,
    menu: Res<FlightMenu>,
    cams: Query<(), With<BarCamera>>,
) {
    if p.hidden || menu.open || cams.is_empty() {
        return;
    }
    // The context comes up a frame after its camera.
    let Ok(ctx) = contexts.ctx_mut() else { return };
    crate::menu::apply_reflow_zoom(ctx);
    crate::menu::add_icon_font(ctx);
    if ctx.global_style().visuals.window_fill != crate::menu::BG {
        ctx.all_styles_mut(crate::menu::apply_terminal_style);
    }
    let width = ctx.content_rect().width();
    egui::Area::new(egui::Id::new("playback bar"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -10.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::menu::BG.gamma_multiply(0.9))
                .stroke(egui::Stroke::new(1.5, EDGE))
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(width - 24.0 - 28.0);
                    timeline(ui, &mut p);
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| controls(ui, &mut p));
                });
        });
    p.pointer_taken = ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui();
    // The keys are the playback's: a button clicked does not keep them.
    ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
}

/// The time: a bar to click and drag along, with what was lost on both sides marked.
fn timeline(ui: &mut egui::Ui, p: &mut Playback) {
    let size = egui::vec2(ui.available_width(), 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let end = p.rec.end.max(1e-3);
    let track = rect.shrink2(egui::vec2(7.0, 6.0));
    let x_of = |t: f64| track.left() + (t / end) as f32 * track.width();
    let t_of = |x: f32| ((x - track.left()) / track.width()).clamp(0.0, 1.0) as f64 * end;
    if (resp.is_pointer_button_down_on() || resp.dragged())
        && let Some(at) = resp.interact_pointer_pos()
        && (t_of(at.x) - p.t).abs() > 1e-6
    {
        p.jump(t_of(at.x));
    }
    let painter = ui.painter();
    painter.rect_filled(track, 0.0, FIELD);
    let shown = p.seek.unwrap_or(p.t);
    let done = egui::Rect::from_min_max(track.min, egui::pos2(x_of(shown), track.bottom()));
    painter.rect_filled(done, 0.0, DIM);
    painter.rect_stroke(track, 0.0, egui::Stroke::new(1.0, FRAME), egui::StrokeKind::Outside);
    for &(t, blue) in &p.losses {
        let colour = if blue { egui::Color32::from_rgb(90, 170, 255) } else { AMBER };
        painter.vline(x_of(t), rect.y_range(), egui::Stroke::new(1.5, colour));
    }
    let knob = egui::Rect::from_center_size(
        egui::pos2(x_of(shown), rect.center().y),
        egui::vec2(8.0, rect.height()),
    );
    painter.rect_filled(knob, 0.0, if resp.hovered() || resp.dragged() { BRIGHT } else { GREEN });
    if let Some(at) = resp.hover_pos() {
        resp.on_hover_text_at_pointer(clock(t_of(at.x)));
    }
}

fn controls(ui: &mut egui::Ui, p: &mut Playback) {
    let small = |text: String| egui::RichText::new(text).size(15.0);
    let (glyph, tip) = if p.playing {
        (icon::PAUSE, t_lines!("rec-bar.pause"))
    } else {
        (icon::START, t_lines!("rec-bar.play"))
    };
    if facts(icon_button(ui, icon::REWIND), t_lines!("rec-bar.back")).clicked() {
        let t = p.t - JUMP;
        p.jump(t);
    }
    if facts(icon_button(ui, glyph), tip).clicked() {
        play_pause(p);
    }
    if facts(icon_button(ui, icon::FAST_FORWARD), t_lines!("rec-bar.forward")).clicked() {
        let t = p.t + JUMP;
        p.jump(t);
    }
    let time = format!("{} / {}", clock(p.seek.unwrap_or(p.t)), clock(p.rec.end));
    ui.label(small(time).color(BRIGHT));
    ui.separator();
    ui.label(small(t!("rec-speed").to_string()).color(DIM));
    for speed in super::play::SPEEDS.into_iter().chain([super::play::FASTEST]) {
        let text = if speed == 0.25 {
            "x\u{bc}".to_string()
        } else if speed == 0.5 {
            "x\u{bd}".to_string()
        } else {
            format!("x{speed:.0}")
        };
        if ui.selectable_label(p.speed == speed, small(text)).clicked() {
            p.speed = speed;
        }
    }
    ui.separator();
    if facts(icon_button(ui, icon::PREVIOUS), t_lines!("rec-bar.previous")).clicked() {
        p.follow_next(-1);
    }
    if facts(icon_button(ui, icon::NEXT), t_lines!("rec-bar.next")).clicked() {
        p.follow_next(1);
    }
    let mut free = p.free;
    if facts(ui.checkbox(&mut free, t!("rec-free-camera")), t_lines!("rec-free-camera.facts"))
        .changed()
    {
        p.set_free(free);
    }
    ui.separator();
    // HIDE at the right end, whom the camera goes with in what is left between.
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let hide = crate::menu::icon_text(ui, icon::HIDE, t!("rec-hide"));
        if facts(ui.button(hide), t_lines!("rec-hide.facts")).clicked() {
            p.hidden = true;
        }
        if let Some((who, blue)) = followed(p) {
            let colour = if blue { GREEN } else { AMBER };
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(small(who).color(colour)).truncate());
            });
        }
    });
}

/// Whom the camera goes with, how high (ft) and how fast (kt); of his side.
fn followed(p: &Playback) -> Option<(String, bool)> {
    let o = p.object()?;
    let mut text = o.name.clone();
    let who = if o.pilot.is_empty() { &o.call_sign } else { &o.pilot };
    if !who.is_empty() {
        text = format!("{text} ({who})");
    }
    if o.there(p.t) {
        let (at, _, vel) = o.pose(p.t);
        let ft = o.altitude(at.y);
        let knots = vel.x.hypot(vel.z) / 0.514_444;
        text = format!("{text}  {ft:.0} ft  {knots:.0} kt");
    } else if matches!(o.kind, Kind::Pilot | Kind::Aircraft) {
        text = format!("{text}  {}", t!("rec-gone"));
    }
    Some((text, o.blue))
}
