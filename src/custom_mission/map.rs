//! The mission editor's map: the theater's picture with its airfields, SAM sites and places,
//! the units and their routes, and the targets. A click selects, places a unit, adds a
//! waypoint or picks a target (the editor's tool); a drag moves a unit or a waypoint, or pans
//! the map; the wheel and the buttons zoom.

use bevy_egui::egui;
use stealth_i18n::t;
use stealth_mission::MissionWorld;
use stealth_mission::custom::{
    Action, Owner, Side, Start, TargetRef, Unit, UnitKind, bases, site_slots,
};
use stealth_mission::world::flags as F;

use super::editor::{Editor, Selection, Tool, waypoint_at};
use super::{Tables, compass};
use crate::app6::Affiliation;
use crate::campaign::shell;
use crate::map_draw::{self, ENGAGE_YELLOW, FRIENDLY_BLUE, MISSILE_RED, MapView};
use crate::menu::{AMBER, BRIGHT, DIM, GREEN};

/// The map's view: centre (map units), map units per point, and the theater it was fitted to.
#[derive(Debug, Clone, Default)]
pub struct View {
    centre: egui::Vec2,
    scale: f32,
    fitted: Option<String>,
    /// What is being dragged, and its offset from the pointer.
    drag: Option<(Grab, egui::Vec2)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Grab {
    Unit(u32),
    Waypoint(u32, usize),
    /// The handle of the selected unit's heading.
    Heading(u32),
}

/// What a point on the map hits.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Unit(u32),
    Waypoint(u32, usize),
    Heading(u32),
    Object(usize),
}

fn side_colour(side: Side) -> egui::Color32 {
    match side {
        Side::Blue => FRIENDLY_BLUE,
        Side::Red => MISSILE_RED,
    }
}

/// A unit's colour: its side's, the player's yellow.
pub(super) fn unit_colour(u: &Unit) -> egui::Color32 {
    if u.kind.is_player() { ENGAGE_YELLOW } else { side_colour(u.side) }
}

fn owner_affiliation(o: Owner) -> Affiliation {
    match o {
        Owner::Blue => Affiliation::Friend,
        Owner::Red => Affiliation::Hostile,
        Owner::Neutral => Affiliation::Neutral,
    }
}

/// The map, `size` big.
pub fn map(
    ui: &mut egui::Ui,
    e: &mut Editor,
    world: &MissionWorld,
    tables: &Tables,
    planner: &mut crate::planner::Planner,
    size: egui::Vec2,
) {
    let (resp, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
    let rect = resp.rect;
    painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
    let m = &e.mission;
    let theater = m.theater.to_ascii_lowercase();
    // Fitted to the theater (its units, if any) on first showing; egui's first frame is huge.
    if e.view.fitted.as_deref() != Some(theater.as_str()) && rect.width() < 8000.0 {
        let span = stealth_formats::theater_span(&theater);
        let (mut lo, mut hi) =
            (egui::vec2(0.0, span.top() as f32), egui::vec2(span.side() as f32, 0x8000 as f32));
        if !m.units.is_empty() {
            lo = egui::vec2(f32::MAX, f32::MAX);
            hi = egui::vec2(f32::MIN, f32::MIN);
            for u in &m.units {
                let p = egui::vec2(u.x as f32, u.y as f32);
                lo = lo.min(p - egui::Vec2::splat(1500.0));
                hi = hi.max(p + egui::Vec2::splat(1500.0));
            }
        }
        let (c, s) = MapView::fit(rect, lo, hi);
        e.view.centre = c;
        e.view.scale = s.min(64.0) / 1.4;
        e.view.fitted = Some(theater.clone());
    }
    let view = MapView { rect, centre: e.view.centre, scale: e.view.scale.max(1.0) };
    let painter = painter.with_clip_rect(rect);
    crate::world::with_span(stealth_formats::theater_span(&theater), || {
        planner.draw_map(&painter, &view, &theater);
    });
    let at = |x: i32, y: i32| view.to_screen(x as f32, y as f32);
    let runway = tables.runway(m.theater_index());
    let base_list = bases(world);
    let sites = site_slots(world);
    // Named places (targets that may be picked): beyond the SAM sites, not bases.
    let places: Vec<usize> = (world.ground_unit_count as usize..world.objects.len())
        .filter(|&i| {
            let o = &world.objects[i];
            !stealth_mission::custom::is_base(o.flags)
                && o.flags & (F::SHIP | F::CARRIER) == 0
                && (o.x, o.y) != (0, 0)
                && !world.name(o.name as i32).is_empty()
        })
        .collect();
    // What a point hits, by priority (the selected unit's waypoints, units, the theater's
    // objects), as things stand before the input.
    let mut spots: Vec<(Hit, egui::Pos2, f32, u8)> = Vec::new();
    if let Selection::Unit(id) = e.selected
        && let Some(u) = m.unit(id)
    {
        for (k, w) in u.route.iter().enumerate() {
            spots.push((Hit::Waypoint(id, k), at(w.x, w.y), 10.0, 0));
        }
        if let (h, true) = compass::facing(u, runway) {
            let p = at(u.x, u.y) + compass::way(h as f32) * compass::RADIUS;
            spots.push((Hit::Heading(id), p, 11.0, 0));
        }
    }
    for u in &m.units {
        spots.push((Hit::Unit(u.id), at(u.x, u.y), 12.0, 1));
    }
    for &i in base_list.iter().chain(&sites).chain(&places) {
        spots.push((Hit::Object(i), at(world.objects[i].x, world.objects[i].y), 10.0, 2));
    }
    let hit = |pos: egui::Pos2| -> Option<Hit> {
        spots
            .iter()
            .map(|&(h, p, r, rank)| (h, p.distance(pos), r, rank))
            .filter(|&(_, d, r, _)| d < r)
            .min_by(|a, b| (a.3, a.1).partial_cmp(&(b.3, b.1)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(h, ..)| h)
    };
    let unit_at = |id: u32| m.unit(id).map(|u| at(u.x, u.y));
    let waypoint_at_screen =
        |id: u32, k: usize| m.unit(id).and_then(|u| u.route.get(k)).map(|w| at(w.x, w.y));
    let (units_pos, wps_pos): (Vec<(u32, egui::Pos2)>, Vec<((u32, usize), egui::Pos2)>) = (
        m.units.iter().filter_map(|u| unit_at(u.id).map(|p| (u.id, p))).collect(),
        m.units
            .iter()
            .flat_map(|u| (0..u.route.len()).map(move |k| (u.id, k)))
            .filter_map(|(id, k)| waypoint_at_screen(id, k).map(|p| ((id, k), p)))
            .collect(),
    );
    if let Some(pos) = resp.hover_pos() {
        let cursor = match (&e.tool, hit(pos)) {
            (Tool::Place(_) | Tool::Route(_), _) => egui::CursorIcon::Crosshair,
            (Tool::PickTarget(..), Some(_)) => egui::CursorIcon::PointingHand,
            (_, Some(Hit::Unit(_) | Hit::Waypoint(..) | Hit::Heading(_))) => egui::CursorIcon::Grab,
            (_, Some(Hit::Object(_))) => egui::CursorIcon::PointingHand,
            _ => egui::CursorIcon::Default,
        };
        ui.ctx().set_cursor_icon(cursor);
    }
    if resp.drag_started()
        && e.tool == Tool::Select
        && let Some(pos) = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos())
    {
        e.view.drag = match hit(pos) {
            Some(Hit::Unit(id)) => {
                units_pos.iter().find(|u| u.0 == id).map(|u| (Grab::Unit(id), u.1 - pos))
            }
            Some(Hit::Waypoint(id, k)) => {
                wps_pos.iter().find(|w| w.0 == (id, k)).map(|w| (Grab::Waypoint(id, k), w.1 - pos))
            }
            Some(Hit::Heading(id)) => Some((Grab::Heading(id), egui::Vec2::ZERO)),
            _ => None,
        };
        if let Some((Grab::Unit(id) | Grab::Waypoint(id, _), _)) = e.view.drag {
            e.selected = Selection::Unit(id);
        }
    }
    let span = stealth_formats::theater_span(&theater);
    match e.view.drag {
        Some((grab, offset)) => {
            if resp.dragged()
                && let Some(pos) = resp.interact_pointer_pos()
            {
                let p = view.to_map(pos + offset);
                let (x, y) = span.clamp(p.x as i32, p.y as i32, 0x40);
                match grab {
                    Grab::Unit(id) => {
                        e.mission.move_unit(id, x, y);
                    }
                    Grab::Heading(id) => {
                        let centre = units_pos.iter().find(|u| u.0 == id).map(|u| u.1);
                        if let Some(h) = centre.and_then(|c| compass::heading_of(pos - c))
                            && let Some(u) = e.mission.unit_mut(id)
                        {
                            u.heading = h;
                        }
                    }
                    Grab::Waypoint(id, k) => {
                        if let Some(w) = e.mission.unit_mut(id).and_then(|u| u.route.get_mut(k)) {
                            (w.x, w.y) = (x, y);
                        }
                    }
                }
            }
        }
        None => view.pan_zoom(ui, &resp, &mut e.view.centre, &mut e.view.scale),
    }
    if resp.drag_stopped() {
        // A unit starting on a base takes the base nearest where it was dropped.
        if let Some((Grab::Unit(id), _)) = e.view.drag.take() {
            e.snap(id, world, tables);
        }
    }
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let p = view.to_map(pos);
        let (x, y) = span.clamp(p.x as i32, p.y as i32, 0x40);
        match e.tool.clone() {
            Tool::Place(placing) => {
                e.place(&placing, x, y, tables);
                if let Selection::Unit(id) = e.selected {
                    e.snap(id, world, tables);
                }
            }
            Tool::Route(id) => {
                if let Some(u) = e.mission.unit_mut(id)
                    && u.route.len() < stealth_mission::custom::MAX_WAYPOINTS
                {
                    u.route.push(waypoint_at(x, y));
                }
            }
            Tool::PickTarget(id, k) => {
                let target = match hit(pos) {
                    Some(Hit::Unit(t)) if t != id => e
                        .mission
                        .unit(t)
                        .filter(|u| !u.kind.is_player() && !u.is_soldier())
                        .map(|_| TargetRef::Unit(t)),
                    Some(Hit::Object(i)) => Some(TargetRef::Object(i as i16)),
                    _ => None,
                };
                if let Some(t) = target
                    && let Some(w) = e.mission.unit_mut(id).and_then(|u| u.route.get_mut(k))
                {
                    w.action = Action::Attack(t);
                    e.tool = Tool::Select;
                }
            }
            Tool::Select => {
                e.selected = match hit(pos) {
                    Some(Hit::Unit(id) | Hit::Waypoint(id, _) | Hit::Heading(id)) => {
                        Selection::Unit(id)
                    }
                    Some(Hit::Object(i)) => Selection::Object(i),
                    None => Selection::None,
                };
            }
        }
    }
    // A right click on a waypoint takes it away (the card's x does it too).
    if resp.secondary_clicked()
        && let Some(pos) = resp.interact_pointer_pos()
        && let Some(Hit::Waypoint(id, k)) = hit(pos)
        && let Some(u) = e.mission.unit_mut(id)
    {
        u.route.remove(k);
        if u.route.len() < 2 {
            u.looped = false;
        }
    }

    // Drawing, as things are now.
    let m = &e.mission;
    let site_on = |i: usize| {
        m.sam_sites.iter().any(|s| s.object as usize == i)
            || m.theater_defences && world.objects[i].unit_type > 0
    };
    let mut tips = map_draw::MapTips::default();
    // The theater's places (dim), SAM sites, airfields.
    for &i in &places {
        let o = world.objects[i];
        let p = at(o.x, o.y);
        painter.circle_stroke(p, 3.0, egui::Stroke::new(1.0, DIM.gamma_multiply(0.7)));
        tips.add(p, t!("cust-place"), super::editor::object_name(world, i), DIM);
    }
    for &i in &sites {
        let o = world.objects[i];
        let p = at(o.x, o.y);
        let on = site_on(i);
        let alpha = if on { 1.0 } else { 0.35 };
        let name = m
            .sam_sites
            .iter()
            .find(|s| s.object as usize == i)
            .map(|s| tables.radar_name(&s.radar))
            .unwrap_or_else(|| {
                if on {
                    t!("cust-site-theater").to_string()
                } else {
                    t!("cust-site-off").to_string()
                }
            });
        // (A site switched off: its symbol alone, dim.)
        map_draw::site(&painter, &view, p, if on { name.as_str() } else { "" }, alpha, 1.0);
        tips.add(p, t!("cust-sam-site"), name, if on { MISSILE_RED } else { DIM });
    }
    for &i in &base_list {
        let o = world.objects[i];
        let p = at(o.x, o.y);
        let owner = owner_affiliation(m.owner(world, i));
        map_draw::place_symbol(&painter, p, owner, true, true);
        let (side, colour) = map_draw::side(owner);
        let kind = if o.flags & F::CARRIER != 0 {
            t!("mt-carrier")
        } else if o.flags & F::FARP != 0 {
            t!("mt-farp")
        } else {
            t!("mt-airfield")
        };
        tips.add(p, kind, super::editor::object_name(world, i), colour).line(side);
        if e.view.scale < 24.0 {
            painter.text(
                p + egui::vec2(8.0, 6.0),
                egui::Align2::LEFT_TOP,
                super::editor::object_name(world, i),
                egui::FontId::proportional(11.0),
                colour.gamma_multiply(0.8),
            );
        }
    }
    // The routes (the selected unit's bright, a looped one's closing leg dashed).
    for u in &m.units {
        let selected = e.selected == Selection::Unit(u.id);
        if u.route.is_empty() {
            continue;
        }
        let colour = unit_colour(u);
        let colour = if selected { colour } else { colour.gamma_multiply(0.45) };
        let mut pts = vec![at(u.x, u.y)];
        pts.extend(u.route.iter().map(|w| at(w.x, w.y)));
        painter.add(egui::Shape::line(
            pts.clone(),
            egui::Stroke::new(if selected { 2.0 } else { 1.2 }, colour),
        ));
        if u.looped && pts.len() > 2 {
            painter.extend(map_draw::dashed_line(
                &[*pts.last().unwrap(), pts[1]],
                egui::Stroke::new(1.2, colour),
                5.0,
                4.0,
            ));
        }
        for (k, w) in u.route.iter().enumerate() {
            let p = at(w.x, w.y);
            painter.circle(
                p,
                if selected { 6.0 } else { 4.0 },
                egui::Color32::BLACK.gamma_multiply(0.6),
                egui::Stroke::new(1.5, colour),
            );
            if selected {
                let tag = match w.action {
                    Action::Continue => String::new(),
                    a => format!(" {}", t!(&format!("cust-action-{}", a.kind().replace('_', "-")))),
                };
                painter.text(
                    p + egui::vec2(8.0, -8.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("{}{tag}", k + 1),
                    egui::FontId::monospace(12.0),
                    colour,
                );
                // A CAP's, an armed reconnaissance's and a SEAD flight's reach.
                if let Some(r) = w.action.radius_km() {
                    let r = r as f32 * stealth_mission::custom::MAP_PER_KM as f32 / view.scale;
                    painter.circle_stroke(p, r, egui::Stroke::new(1.0, colour.gamma_multiply(0.5)));
                }
                if let Action::Attack(t) = w.action
                    && let Some(tp) = target_pos(e, world, &view, t)
                {
                    painter.extend(map_draw::dashed_line(
                        &[p, tp],
                        egui::Stroke::new(1.0, AMBER),
                        3.0,
                        3.0,
                    ));
                }
            }
        }
    }
    // The units.
    for u in &m.units {
        let p = at(u.x, u.y);
        let selected = e.selected == Selection::Unit(u.id);
        let colour = unit_colour(u);
        let (heading, editable) = compass::facing(u, runway);
        if selected && !u.is_farp() {
            // Its compass, the heading's handle on the ring.
            let r = compass::RADIUS;
            painter.circle_filled(p, r, egui::Color32::BLACK.gamma_multiply(0.35));
            compass::rose(&painter, p, r, GREEN.gamma_multiply(0.8));
            let needle = if editable { BRIGHT } else { DIM };
            compass::needle(&painter, p, r, heading, needle);
            painter.text(
                p + egui::vec2(0.0, r + 10.0),
                egui::Align2::CENTER_TOP,
                compass::label(heading),
                egui::FontId::monospace(13.0),
                BRIGHT,
            );
        }
        unit_symbol(&painter, p, u, heading, colour);
        if selected {
            painter.circle_stroke(p, 13.0, egui::Stroke::new(1.5, BRIGHT));
        }
        let name = super::editor::label_of(m, u, tables);
        if e.view.scale < 32.0 || selected {
            painter.text(
                p + egui::vec2(if selected { compass::RADIUS + 14.0 } else { 11.0 }, 0.0),
                egui::Align2::LEFT_CENTER,
                &name,
                egui::FontId::proportional(12.0),
                colour,
            );
        }
        let side = if u.side == Side::Blue { t!("cust-blue") } else { t!("cust-red") };
        tips.add(p, name, side, colour).line(format!(
            "{} {}",
            t!("cust-heading"),
            compass::label(heading)
        ));
    }
    // The targets: rings, the primary's yellow, the secondary's amber.
    for (list, colour) in [(&m.primary, ENGAGE_YELLOW), (&m.secondary, AMBER)] {
        for &t in list.iter() {
            if let Some(p) = target_pos(e, world, &view, t) {
                painter.circle_stroke(p, 16.0, egui::Stroke::new(2.0, colour));
                painter.circle_stroke(p, 19.0, egui::Stroke::new(1.0, colour.gamma_multiply(0.5)));
            }
        }
    }
    if let Selection::Object(i) = e.selected
        && let Some(o) = world.objects.get(i)
    {
        painter.circle_stroke(at(o.x, o.y), 12.0, egui::Stroke::new(1.5, BRIGHT));
    }
    tips.show(&resp, None);
    // North, whatever is selected.
    let corner = rect.left_top() + egui::vec2(46.0, 46.0);
    painter.circle_filled(corner, 34.0, egui::Color32::BLACK.gamma_multiply(0.5));
    compass::rose(&painter, corner, 34.0, GREEN);
    // The tool's hint at the top and the zoom buttons at the right.
    let hint = match &e.tool {
        Tool::Select => None,
        Tool::Place(_) => Some(t!("cust-help-place")),
        Tool::Route(_) => Some(t!("cust-help-route")),
        Tool::PickTarget(..) => Some(t!("cust-help-pick")),
    };
    if let Some(h) = hint {
        painter.text(
            rect.center_top() + egui::vec2(0.0, 12.0),
            egui::Align2::CENTER_TOP,
            h,
            egui::FontId::proportional(15.0),
            AMBER,
        );
    }
    let buttons = egui::Rect::from_min_size(
        rect.right_top() + egui::vec2(-shell::SQUARE - 8.0, 8.0),
        egui::vec2(shell::SQUARE, 3.0 * shell::SQUARE + 8.0),
    );
    // (A child of its own: a scope would take its room in the row beside the map.)
    let mut child = ui.new_child(
        egui::UiBuilder::new().max_rect(buttons).layout(egui::Layout::top_down(egui::Align::Min)),
    );
    {
        let ui = &mut child;
        if shell::square_button(ui, crate::menu::icon::ZOOM_IN, t!("cust-zoom-in")).clicked() {
            e.view.scale = (e.view.scale / 1.5).max(1.0);
        }
        if shell::square_button(ui, crate::menu::icon::ZOOM_OUT, t!("cust-zoom-out")).clicked() {
            e.view.scale = (e.view.scale * 1.5).min(64.0);
        }
        if shell::square_button(ui, crate::menu::icon::CAMPAIGN, t!("cust-zoom-fit")).clicked() {
            e.view.fitted = None;
        }
    }
}

/// Where a target is on the screen.
fn target_pos(
    e: &Editor,
    world: &MissionWorld,
    view: &MapView,
    t: TargetRef,
) -> Option<egui::Pos2> {
    let (x, y) = match t {
        TargetRef::Unit(id) => e.mission.unit(id).map(|u| (u.x, u.y))?,
        TargetRef::Object(i) => world.objects.get(i.max(0) as usize).map(|o| (o.x, o.y))?,
    };
    Some(view.to_screen(x as f32, y as f32))
}

/// A unit's symbol: an aircraft a chevron (filled in the air) pointing the way it flies, a
/// ground unit a square (a building a cross in it) with a line the way it faces, in its side's
/// colour.
fn unit_symbol(p: &egui::Painter, at: egui::Pos2, u: &Unit, heading: u16, colour: egui::Color32) {
    let stroke = egui::Stroke::new(1.8, colour);
    let ahead = compass::way(heading as f32);
    let airborne = matches!(u.start, Start::Airborne { .. });
    match &u.kind {
        UnitKind::Aircraft { .. } | UnitKind::Player { .. } => {
            let pts = vec![
                at + ahead * 8.0,
                at + ahead.rot90() * 7.0 - ahead * 6.0,
                at - ahead * 2.0,
                at - ahead.rot90() * 7.0 - ahead * 6.0,
            ];
            let fill = if airborne {
                colour.gamma_multiply(0.6)
            } else {
                egui::Color32::BLACK.gamma_multiply(0.6)
            };
            p.add(egui::Shape::convex_polygon(pts, fill, stroke));
        }
        UnitKind::Ground { kind, .. } => {
            // (A forward point always lies the same way.)
            if !u.is_farp() {
                p.line_segment([at, at + ahead * 15.0], stroke);
            }
            let r = egui::Rect::from_center_size(at, egui::vec2(12.0, 9.0));
            p.rect(
                r,
                0.0,
                egui::Color32::BLACK.gamma_multiply(0.6),
                stroke,
                egui::StrokeKind::Middle,
            );
            let k = stealth_sim::custom::ground_kind(kind);
            if u.is_farp() {
                // A helicopter pad's H.
                let (dx, dy) = (egui::vec2(3.0, 0.0), egui::vec2(0.0, 3.0));
                p.line_segment([at - dx - dy, at - dx + dy], stroke);
                p.line_segment([at + dx - dy, at + dx + dy], stroke);
                p.line_segment([at - dx, at + dx], stroke);
            } else if u.is_soldier() {
                // A man: head, arms, legs.
                let neck = at + egui::vec2(0.0, -1.0);
                p.circle_stroke(at + egui::vec2(0.0, -3.0), 1.5, stroke);
                p.line_segment([neck, at + egui::vec2(0.0, 1.5)], stroke);
                p.line_segment([at + egui::vec2(-3.0, 0.0), at + egui::vec2(3.0, 0.0)], stroke);
                p.line_segment([at + egui::vec2(0.0, 1.5), at + egui::vec2(-2.5, 4.0)], stroke);
                p.line_segment([at + egui::vec2(0.0, 1.5), at + egui::vec2(2.5, 4.0)], stroke);
            } else if k.is_some_and(|k| k.structure()) {
                p.line_segment([r.left_top(), r.right_bottom()], stroke);
                p.line_segment([r.right_top(), r.left_bottom()], stroke);
            } else if k.is_some_and(|k| k.ship()) {
                // A hull's outline.
                let keel = at + egui::vec2(0.0, 3.0);
                p.line_segment([r.left_center(), keel], stroke);
                p.line_segment([keel, r.right_center()], stroke);
            } else if k.is_some_and(|k| k.armour()) {
                p.circle_stroke(at, 3.0, stroke);
            } else {
                p.line_segment([r.left_bottom(), at + egui::vec2(0.0, -4.5)], stroke);
                p.line_segment([at + egui::vec2(0.0, -4.5), r.right_bottom()], stroke);
            }
        }
    }
}
