//! Debrief screen after a flight: outcome, statistics, points, rating and the mission timeline.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use stealth_i18n::t;
use stealth_sim::score::MissionReport;

use crate::map_draw::{self, FRIENDLY_BLUE, MISSILE_RED, MapTips, MapView};
use crate::menu::{AMBER, BG, BRIGHT, DIM, GREEN, apply_terminal_style, big_button, icon, section};
use crate::mission::clean_text;
use crate::recorder::{FlightRecord, MarkKind};
use crate::settings::AppState;

pub struct DebriefPlugin;

impl Plugin for DebriefPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Debrief), record_career)
            .add_systems(EguiPrimaryContextPass, debrief_ui.run_if(in_state(AppState::Debrief)));
    }
}

/// Results of the last flight (set when the flight ends).
#[derive(Resource, Debug, Clone)]
pub struct Debrief {
    /// End overlay title (how the flight ended).
    pub title: String,
    pub report: MissionReport,
    /// Everything destroyed on the ground (for a tour of duty).
    pub damage: Option<stealth_sim::WorldDamage>,
    /// The mission flown (the flight's `ActiveMission` is gone by now).
    pub mission: Option<stealth_mission::Mission>,
    /// Career news of a tour sortie (medals, promotion, the tour).
    pub career: Vec<String>,
    /// The recorded flight (the flight map).
    pub record: FlightRecord,
}

/// The flight map's view state.
#[derive(Default)]
struct MapState {
    open: bool,
    /// Frame shown (the scrubber).
    frame: f32,
    playing: bool,
    centre: egui::Vec2,
    scale: f32,
    /// The view was fitted to the track.
    fitted: bool,
}

/// A tour sortie goes into the pilot's record when the debrief opens.
fn record_career(
    mut commands: Commands,
    flight: Option<Res<crate::career::CareerFlight>>,
    debrief: Option<ResMut<Debrief>>,
    mut menu: ResMut<crate::menu::MenuState>,
    mut career: ResMut<crate::career::CareerWindow>,
) {
    let (Some(flight), Some(mut d)) = (flight, debrief) else { return };
    commands.remove_resource::<crate::career::CareerFlight>();
    let Some(mut p) = crate::career::Pilot::load(&flight.0) else { return };
    let d = &mut *d;
    let Some(m) = d.mission.clone() else { return };
    d.career = p.record(&d.report, d.damage.as_ref(), &m);
    p.save();
    // Back in the menu: the tour's next sortie, if there is one.
    menu.career = (p.tour.is_some() && p.status == crate::career::Status::Active).then(|| p.key());
    menu.seed = rand::random();
    menu.regenerate();
    // The tour is over: back to the pilot records.
    menu.mission_screen = menu.career.is_some();
    if menu.career.is_none() {
        career.show();
    }
}

fn clock(t: i32) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}

fn debrief_ui(
    mut contexts: EguiContexts,
    debrief: Option<Res<Debrief>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<AppState>>,
    mut planner: ResMut<crate::planner::Planner>,
    mut map: Local<MapState>,
    restart: (Res<crate::restart::LastStart>, ResMut<crate::restart::RestartRequest>),
) -> Result {
    let (last_start, mut restart) = restart;
    let Some(d) = debrief else {
        next.set(AppState::Menu);
        return Ok(());
    };
    // R: FLY AGAIN.
    let mut again =
        keys.just_pressed(KeyCode::KeyR) && last_start.available() && d.career.is_empty();
    if d.is_added() {
        *map = MapState::default();
        // Test aid: the flight map at mid-flight.
        if std::env::args().any(|a| a == "--debrief-map") {
            map.open = true;
            map.frame = d.record.last_frame() as f32 / 2.0;
        }
    }
    let r = &d.report;
    let ctx = contexts.ctx_mut()?;
    crate::menu::apply_ui_zoom(ctx);
    crate::menu::add_icon_font(ctx);
    if ctx.global_style().visuals.window_fill != BG {
        ctx.all_styles_mut(apply_terminal_style);
    }
    let screen = ctx.content_rect();
    let width = (screen.width() - 32.0).clamp(600.0, 1100.0);
    // Enter (the gamepad's A, `menu_nav`) continues unless it presses the button that has the
    // focus; Esc (B) continues.
    let unfocused = ctx.memory(|m| m.focused().is_none());
    let mut done = ctx.input(|i| {
        (i.key_pressed(egui::Key::Enter) && !i.modifiers.alt && unfocused)
            || i.key_pressed(egui::Key::Escape)
    }) && !crate::fullscreen::alt_enter(&keys);
    let window = egui::Window::new("Debrief")
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .min_width(width)
        .max_width(width);
    let note = d.mission.as_ref().map(|m| clean_text(&m.briefing.title).to_ascii_uppercase());
    crate::menu::Panel::new(t!("debrief-title")).note(note.unwrap_or_default()).window(
        window,
        ctx,
        |ui| {
            ui.label(
                egui::RichText::new(d.title.to_uppercase())
                    .size(24.0)
                    .color(if r.outcome.fatal() { AMBER } else { BRIGHT }),
            );
            if r.training {
                ui.label(egui::RichText::new(t!("debrief-training")).color(DIM));
            }
            ui.add_space(6.0);
            if map.open {
                flight_map(ui, &d, &mut planner, &mut map, width);
            } else {
                summary(ui, &d, width);
            }
            ui.add_space(6.0);
            crate::menu::footer_rule(ui);
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                done |= ui.add(big_button(t!("continue")).icon(icon::CONTINUE).primary()).clicked();
                // A single mission (not a career sortie) flown again from its start.
                if last_start.available() && d.career.is_empty() {
                    again |=
                        ui.add(big_button(t!("debrief-fly-again")).icon(icon::RESET)).clicked();
                }
                if !d.record.samples.is_empty() {
                    let (label, mark) = if map.open {
                        (t!("debrief-results"), icon::RESULTS)
                    } else {
                        (t!("debrief-flight-map"), icon::FLIGHT_MAP)
                    };
                    if ui.add(big_button(label).icon(mark)).clicked() {
                        map.open = !map.open;
                    }
                }
            });
        },
    );
    if again {
        crate::restart::fly_again(&mut restart, &mut next);
    } else if done {
        next.set(AppState::Menu);
    }
    Ok(())
}

/// The results, points and timeline columns.
fn summary(ui: &mut egui::Ui, d: &Debrief, width: f32) {
    let r = &d.report;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(width * 0.3);
            section(ui, t!("debrief-section-results"));
            let yes_no = |b: bool| {
                if b { (t!("debrief-accomplished"), GREEN) } else { (t!("debrief-failed"), AMBER) }
            };
            let mut rows = vec![(t!("debrief-primary"), yes_no(r.primary_done))];
            if r.has_secondary {
                rows.push((t!("debrief-secondary"), yes_no(r.secondary_done)));
            }
            egui::Grid::new("results").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
                for (k, (v, c)) in rows {
                    ui.label(egui::RichText::new(k).size(14.0).color(DIM));
                    ui.label(egui::RichText::new(v).size(18.0).color(c));
                    ui.end_row();
                }
                for (k, v) in [
                    (t!("debrief-aircraft"), r.air_kills.to_string()),
                    (
                        t!("debrief-drones"),
                        if r.drones_killed + r.drones_leaked > 0 {
                            t!(
                                "debrief-drones-value",
                                down = r.drones_killed,
                                through = r.drones_leaked
                            )
                        } else {
                            "-".into()
                        },
                    ),
                    (t!("debrief-ground"), r.ground_kills.to_string()),
                    (t!("debrief-weapons"), r.weapons_fired.to_string()),
                    (t!("debrief-radar-ids"), r.radar_ids.to_string()),
                    (t!("debrief-visual-ids"), r.visual_ids.to_string()),
                    (t!("debrief-hits-taken"), r.hits_taken.to_string()),
                    (t!("debrief-time"), clock(r.time)),
                ] {
                    ui.label(egui::RichText::new(k).size(14.0).color(DIM));
                    ui.label(egui::RichText::new(v).size(18.0).color(GREEN));
                    ui.end_row();
                }
            });
        });
        ui.vertical(|ui| {
            ui.set_width(width * 0.3);
            section(ui, t!("debrief-section-points"));
            egui::Grid::new("points").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
                for (what, p) in &r.points {
                    ui.label(egui::RichText::new(what.tr().to_uppercase()).size(14.0).color(DIM));
                    ui.label(egui::RichText::new(format!("{p:+}")).size(16.0).color(if *p < 0 {
                        AMBER
                    } else {
                        GREEN
                    }));
                    ui.end_row();
                }
                ui.label(egui::RichText::new(t!("debrief-difficulty")).size(14.0).color(DIM));
                ui.label(
                    egui::RichText::new(format!("x{:.2}", r.multiplier)).size(16.0).color(GREEN),
                );
                ui.end_row();
                ui.label(egui::RichText::new(t!("debrief-total")).size(16.0).color(BRIGHT));
                ui.label(egui::RichText::new(r.total.to_string()).size(24.0).color(BRIGHT));
                ui.end_row();
            });
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(crate::i18n::rating_name(&r.rating).to_uppercase())
                    .size(22.0)
                    .color(if r.total > 0 { BRIGHT } else { AMBER }),
            );
            if !d.career.is_empty() {
                section(ui, t!("career-service-record"));
                for line in &d.career {
                    ui.label(egui::RichText::new(line.to_uppercase()).color(AMBER));
                }
            }
        });
        ui.vertical(|ui| {
            section(ui, t!("debrief-section-timeline"));
            egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(
                ui,
                |ui| {
                    if r.timeline.is_empty() {
                        ui.label(egui::RichText::new(t!("debrief-no-events")).color(DIM));
                    }
                    for e in &r.timeline {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(clock(e.tick)).color(DIM));
                            ui.label(e.text.tr());
                        });
                    }
                },
            );
        });
    });
}

/// Track colour by detection margin: green well clear, amber close, red detected.
fn margin_colour(margin: i32) -> egui::Color32 {
    if margin > 0 {
        MISSILE_RED
    } else if margin > -30 {
        AMBER
    } else {
        GREEN
    }
}

/// The flight on the theater map: the track coloured by radar exposure, the sites that tracked
/// the player and the events, with a time scrubber.
fn flight_map(
    ui: &mut egui::Ui,
    d: &Debrief,
    planner: &mut crate::planner::Planner,
    map: &mut MapState,
    width: f32,
) {
    let rec = &d.record;
    let last = rec.last_frame();
    let fs = crate::recorder::FS as f32;
    if map.playing {
        map.frame += ui.input(|i| i.stable_dt) * fs * 20.0;
        if map.frame >= last as f32 {
            map.frame = last as f32;
            map.playing = false;
        }
        ui.ctx().request_repaint();
    }
    let cursor = map.frame as u32;
    let side = 270.0;
    let size = egui::vec2(width - side - 12.0, 470.0);
    ui.horizontal_top(|ui| {
        let (resp, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
        let rect = resp.rect;
        if !map.fitted || map.scale <= 0.0 {
            let (mut lo, mut hi) = (egui::vec2(f32::MAX, f32::MAX), egui::vec2(f32::MIN, f32::MIN));
            for s in &rec.samples {
                let (x, y) = s.map();
                lo = lo.min(egui::vec2(x, y));
                hi = hi.max(egui::vec2(x, y));
            }
            (map.centre, map.scale) = MapView::fit(rect, lo, hi);
            map.fitted = true;
        }
        let view = MapView { rect, centre: map.centre, scale: map.scale };
        let painter = painter.with_clip_rect(rect);
        // (Without the mission, no theater: the note that the map is being prepared.)
        let theater = d.mission.as_ref().map(|m| m.theater_code.to_ascii_lowercase());
        planner.draw_map(&painter, &view, theater.as_deref().unwrap_or_default());
        let mut tips = MapTips::default();
        if let Some(m) = &d.mission {
            map_draw::landmark_tips(&view, m, &mut tips);
            map_draw::airfields(&painter, &view, m, &mut tips);
        }
        // Sites that tracked the player at some time; the ones tracking him now bright.
        let now = |i: usize| rec.spans.iter().any(|s| s.site == i && s.covers(cursor));
        let mut shown: Vec<usize> = rec.spans.iter().map(|s| s.site).collect();
        shown.sort_unstable();
        shown.dedup();
        let here = rec.at(cursor).copied();
        for &i in &shown {
            let Some(site) = rec.sites.get(i) else { continue };
            let c = view.to_screen(site.x, site.y);
            let alpha = if now(i) { 1.0 } else { 0.45 };
            painter.extend(map_draw::missile_circle(c, site.lock / view.scale, alpha));
            map_draw::site(&painter, &view, c, &site.kind, alpha, 1.0);
            let tip = tips.add(c, t!("planner-layer-sams"), &site.kind, MISSILE_RED);
            tip.symbol(|p, c| map_draw::site_symbol(p, c, 1.0));
            if !site.place.is_empty() {
                tip.line(t!("mt-near", place = clean_text(&site.place)));
            }
            if site.lock > 0.0 {
                tip.line(t!("mt-missile-range", km = format!("{:.0}", site.lock / 64.0)));
            }
            tip.line(if now(i) { t!("mt-tracking-now") } else { t!("mt-tracked-you") });
            if now(i)
                && let Some(s) = here
            {
                let (x, y) = s.map();
                painter.line_segment(
                    [c, view.to_screen(x, y)],
                    egui::Stroke::new(1.0, MISSILE_RED.gamma_multiply(0.7)),
                );
            }
        }
        // The track, one point a second, coloured by the worst margin of that second; dim
        // after the scrubber.
        let mut runs: Vec<(egui::Color32, Vec<egui::Pos2>)> = Vec::new();
        for chunk in rec.samples.chunks(crate::recorder::FS as usize) {
            let s = chunk.last().unwrap();
            let worst = chunk.iter().map(|s| s.margin).max().unwrap_or(-100);
            let alpha = if s.frame <= cursor { 1.0 } else { 0.3 };
            let colour = margin_colour(worst).gamma_multiply(alpha);
            let (x, y) = s.map();
            let p = view.to_screen(x, y);
            match runs.last_mut() {
                Some((c, pts)) if *c == colour => pts.push(p),
                Some((_, pts)) => {
                    let joint = *pts.last().unwrap();
                    runs.push((colour, vec![joint, p]));
                }
                None => runs.push((colour, vec![p])),
            }
        }
        for (c, pts) in runs {
            painter.add(egui::Shape::line(pts, egui::Stroke::new(2.5, c)));
        }
        for m in rec.marks.iter().filter(|m| m.frame <= cursor) {
            let p = view.to_screen(m.x, m.y);
            mark(&painter, p, m.kind);
            let (kind, name) = mark_name(d, m.kind);
            let what = m.kind;
            tips.add(p, kind, name, BRIGHT)
                .line(format!("At {}", clock((m.frame / crate::recorder::FS) as i32)))
                .symbol(move |p, c| mark(p, c, what));
        }
        if let Some(s) = here {
            let (x, y) = s.map();
            let p = view.to_screen(x, y);
            aircraft(&painter, p, s.heading);
            let heading = s.heading;
            tips.add(p, t!("pic-you"), "", BRIGHT)
                .line(format!("{} ft, {} kt", s.alt, s.knots))
                .line(t!("mt-at", time = clock((cursor / crate::recorder::FS) as i32)))
                .symbol(move |p, c| aircraft(p, c, heading));
        }
        view.pan_zoom(ui, &resp, &mut map.centre, &mut map.scale);
        tips.show(&resp, None);

        ui.vertical(|ui| {
            ui.set_width(side);
            section(ui, t!("debrief-section-exposure"));
            let e = rec.exposure();
            let row = |ui: &mut egui::Ui, k: &str, v: String, c: egui::Color32| {
                ui.label(egui::RichText::new(k).size(13.0).color(DIM));
                ui.label(egui::RichText::new(v).size(15.0).color(c));
                ui.end_row();
            };
            egui::Grid::new("exposure").num_columns(2).spacing([12.0, 3.0]).show(ui, |ui| {
                let c = if e.tracked_s > 0.0 { AMBER } else { GREEN };
                row(ui, t!("debrief-tracked"), clock(e.tracked_s as i32), c);
                let closest = format!("{:+}", e.peak_margin);
                row(ui, t!("debrief-closest"), closest, margin_colour(e.peak_margin));
                if let Some((i, t)) = e.worst
                    && let Some(site) = rec.sites.get(i)
                {
                    let worst = format!("{} {}", site.kind, clock(t as i32));
                    row(ui, t!("debrief-worst"), worst, AMBER);
                    ui.label("");
                    ui.label(egui::RichText::new(clean_text(&site.place)).small().color(DIM));
                    ui.end_row();
                }
            });
            section(ui, &t!("debrief-at", time = clock((cursor / crate::recorder::FS) as i32)));
            if let Some(s) = here {
                egui::Grid::new("at").num_columns(2).spacing([12.0, 3.0]).show(ui, |ui| {
                    row(ui, t!("debrief-altitude"), format!("{} ft", s.alt), GREEN);
                    row(ui, t!("debrief-speed"), format!("{} kt", s.knots), GREEN);
                    row(ui, "EMV", s.emv.to_string(), GREEN);
                    row(
                        ui,
                        t!("debrief-margin"),
                        format!("{:+}", s.margin),
                        margin_colour(s.margin),
                    );
                    if let Some(site) = s.site.and_then(|i| rec.sites.get(i)) {
                        row(ui, t!("debrief-strongest"), site.kind.clone(), DIM);
                    }
                });
                let tracking: Vec<&str> = shown
                    .iter()
                    .filter(|&&i| now(i))
                    .filter_map(|&i| rec.sites.get(i).map(|s| s.kind.as_str()))
                    .collect();
                if !tracking.is_empty() {
                    ui.label(
                        egui::RichText::new(t!("debrief-tracked-by", sites = tracking.join(", ")))
                            .color(MISSILE_RED),
                    );
                }
            }
            section(ui, t!("debrief-section-map"));
            map_draw::symbology_switch(ui);
            map_draw::legend(ui, t!("debrief-legend-safe"), |p, c| {
                p.line_segment(
                    [c - egui::vec2(7.0, 0.0), c + egui::vec2(7.0, 0.0)],
                    egui::Stroke::new(2.5, GREEN),
                );
            });
            map_draw::legend(ui, t!("debrief-legend-close"), |p, c| {
                p.line_segment(
                    [c - egui::vec2(7.0, 0.0), c + egui::vec2(7.0, 0.0)],
                    egui::Stroke::new(2.5, AMBER),
                );
            });
            map_draw::legend(ui, t!("debrief-legend-detectable"), |p, c| {
                p.line_segment(
                    [c - egui::vec2(7.0, 0.0), c + egui::vec2(7.0, 0.0)],
                    egui::Stroke::new(2.5, MISSILE_RED),
                );
            });
            map_draw::legend(ui, t!("debrief-legend-tracked"), |p, c| {
                mark(p, c - egui::vec2(4.0, 0.0), MarkKind::Tracked(0));
                mark(p, c + egui::vec2(5.0, 0.0), MarkKind::Launch { site: None, spec: 0 });
            });
            map_draw::legend(ui, t!("debrief-legend-hit"), |p, c| {
                mark(p, c - egui::vec2(4.0, 0.0), MarkKind::Hit);
                mark(p, c + egui::vec2(5.0, 0.0), MarkKind::AirKill { spec: 0 });
            });
        });
    });
    ui.horizontal(|ui| {
        let (label, mark) = if map.playing {
            (t!("debrief-pause"), icon::PAUSE)
        } else {
            (t!("debrief-play"), icon::START)
        };
        if ui.add(big_button(label).icon(mark)).clicked() {
            if map.frame >= last as f32 {
                map.frame = 0.0;
            }
            map.playing = !map.playing;
        }
        ui.spacing_mut().slider_width = ui.available_width() - 80.0;
        let slider = egui::Slider::new(&mut map.frame, 0.0..=last.max(1) as f32)
            .show_value(false)
            .clamping(egui::SliderClamping::Always);
        if ui.add(slider).dragged() {
            map.playing = false;
        }
        ui.label(egui::RichText::new(clock((map.frame / fs) as i32)).color(BRIGHT));
    });
}

/// What an event on the flight map is, and what it concerns (a site, a target, or nothing).
fn mark_name(d: &Debrief, kind: MarkKind) -> (&'static str, String) {
    let site = |i: usize| d.record.sites.get(i).map_or(String::new(), |s| s.kind.clone());
    match kind {
        MarkKind::Tracked(i) => (t!("mt-mark-tracked"), site(i)),
        MarkKind::Launch { site: by, .. } => {
            (t!("mt-mark-launch"), by.map(site).unwrap_or_default())
        }
        MarkKind::Hit => (t!("mt-mark-hit"), String::new()),
        MarkKind::AirKill { .. } => (t!("mt-mark-air-kill"), String::new()),
        MarkKind::GroundKill { object } => {
            let name = match site(object) {
                s if !s.is_empty() => s,
                _ => d.mission.as_ref().map_or(String::new(), |m| map_draw::object_name(m, object)),
            };
            (t!("mt-mark-ground-kill"), name)
        }
        MarkKind::AaaKill(_) => (t!("mt-mark-aaa-kill"), String::new()),
        MarkKind::Photo => (t!("mt-mark-photo"), String::new()),
        MarkKind::Objective { primary } => {
            let t = d.mission.as_ref().map(|m| if primary { &m.primary } else { &m.secondary });
            let name = t.map_or(String::new(), |t| {
                clean_text(if t.place_name.is_empty() { &t.shape_name } else { &t.place_name })
            });
            (if primary { t!("mt-mark-primary") } else { t!("mt-mark-secondary") }, name)
        }
        MarkKind::Ejected => (t!("mt-mark-ejected"), String::new()),
    }
}

/// An event symbol on the flight map.
fn mark(painter: &egui::Painter, p: egui::Pos2, kind: MarkKind) {
    let stroke = |c| egui::Stroke::new(1.8, c);
    match kind {
        MarkKind::Tracked(_) => {
            let pts = vec![
                p + egui::vec2(0.0, -4.0),
                p + egui::vec2(4.0, 0.0),
                p + egui::vec2(0.0, 4.0),
                p + egui::vec2(-4.0, 0.0),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke(AMBER)));
        }
        MarkKind::Launch { .. } => {
            let pts = vec![
                p + egui::vec2(0.0, -5.0),
                p + egui::vec2(4.5, 3.5),
                p + egui::vec2(-4.5, 3.5),
            ];
            painter.add(egui::Shape::convex_polygon(pts, MISSILE_RED, egui::Stroke::NONE));
        }
        MarkKind::Hit => {
            painter.line_segment(
                [p + egui::vec2(-4.0, -4.0), p + egui::vec2(4.0, 4.0)],
                stroke(MISSILE_RED),
            );
            painter.line_segment(
                [p + egui::vec2(-4.0, 4.0), p + egui::vec2(4.0, -4.0)],
                stroke(MISSILE_RED),
            );
        }
        MarkKind::AirKill { .. } | MarkKind::GroundKill { .. } | MarkKind::AaaKill(_) => {
            painter
                .line_segment([p + egui::vec2(-5.0, 0.0), p + egui::vec2(5.0, 0.0)], stroke(GREEN));
            painter
                .line_segment([p + egui::vec2(0.0, -5.0), p + egui::vec2(0.0, 5.0)], stroke(GREEN));
        }
        MarkKind::Photo => {
            painter.circle_stroke(p, 4.0, stroke(FRIENDLY_BLUE));
        }
        MarkKind::Objective { .. } => {
            painter.circle_stroke(p, 6.0, stroke(egui::Color32::from_rgb(255, 255, 80)));
        }
        MarkKind::Ejected => {
            painter.circle_filled(p, 4.0, BRIGHT);
        }
    }
}

/// The player's aircraft at the scrubber: a triangle along the `heading` (16-bit angle; APP-6:
/// a friendly fixed wing air track).
fn aircraft(painter: &egui::Painter, p: egui::Pos2, heading: i32) {
    let a = heading as u16 as f32 / 65536.0 * std::f32::consts::TAU;
    if map_draw::app6() {
        use crate::app6::{Affiliation, Dimension, Icon, Symbol};
        Symbol::new(Affiliation::Friend, Dimension::Air, Icon::FixedWing)
            .heading(a)
            .draw(painter, p, 1.0, 1.0);
        return;
    }
    // Heading 0 north (up on the map), clockwise.
    let fwd = egui::vec2(a.sin(), -a.cos());
    let right = egui::vec2(-fwd.y, fwd.x);
    let pts = vec![p + fwd * 9.0, p - fwd * 6.0 + right * 6.0, p - fwd * 6.0 - right * 6.0];
    painter.add(egui::Shape::convex_polygon(
        pts,
        BRIGHT,
        egui::Stroke::new(1.0, egui::Color32::BLACK),
    ));
}
