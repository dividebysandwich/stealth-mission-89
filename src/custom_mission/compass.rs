//! Which way things face in the mission editor: the compass rose in the map's corner, the one
//! round the selected unit (its heading's handle to drag), the one on its card.

use bevy_egui::egui;
use stealth_mission::custom::{Start, Unit, UnitKind};

use crate::menu::{BRIGHT, DIM};

/// The radius (points) of the rose round the selected unit, where its heading's handle is.
pub const RADIUS: f32 = 58.0;
/// The compass's eight points.
const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// The way of a heading (degrees clockwise from north) on the screen.
pub fn way(heading: f32) -> egui::Vec2 {
    let (s, c) = heading.to_radians().sin_cos();
    egui::vec2(s, -c)
}

/// The heading (whole degrees, 0-359) of a way on the screen; None without one.
pub fn heading_of(way: egui::Vec2) -> Option<u16> {
    (way.length_sq() > 1.0)
        .then(|| (way.x.atan2(-way.y).to_degrees().round() as i32).rem_euclid(360) as u16)
}

/// A heading as the pilot reads it: "045° NE".
pub fn label(heading: u16) -> String {
    format!("{heading:03}° {}", POINTS[((heading as usize * 2 + 45) / 90) % 8])
}

/// Which way unit `u` faces when the mission starts, and whether its author sets it: a column
/// sets off along its route, an aircraft on a base points along its runway (`runway`: the
/// theater's).
pub fn facing(u: &Unit, runway: u16) -> (u16, bool) {
    // (A forward arming and refuelling point lies one way.)
    if u.is_farp() {
        return (0, false);
    }
    match (&u.kind, u.start) {
        (UnitKind::Ground { .. }, _) => {
            let first = u
                .route
                .iter()
                .find_map(|w| heading_of(egui::vec2((w.x - u.x) as f32, (w.y - u.y) as f32)));
            first.map_or((u.heading % 360, true), |h| (h, false))
        }
        (_, Start::Airborne { .. }) => (u.heading % 360, true),
        _ => (runway, false),
    }
}

/// A compass rose round `at`: a ring with a tick every ten degrees and the four points'
/// letters, north up.
pub fn rose(p: &egui::Painter, at: egui::Pos2, r: f32, colour: egui::Color32) {
    p.circle_stroke(at, r, egui::Stroke::new(1.0, colour));
    let step = if r < 40.0 { 30 } else { 10 };
    for deg in (0..360).step_by(step) {
        let long = if deg % 90 == 0 {
            0.2
        } else if deg % 30 == 0 {
            0.13
        } else {
            0.07
        };
        let w = way(deg as f32);
        let width = if deg % 90 == 0 { 1.8 } else { 1.0 };
        p.line_segment([at + w * r, at + w * r * (1.0 - long)], egui::Stroke::new(width, colour));
    }
    for (deg, name) in [(0, "N"), (90, "E"), (180, "S"), (270, "W")] {
        let c = if deg == 0 { BRIGHT } else { colour };
        let font = egui::FontId::monospace((r * 0.24).clamp(10.0, 15.0));
        p.text(at + way(deg as f32) * r * 0.66, egui::Align2::CENTER_CENTER, name, font, c);
    }
}

/// A heading on a rose: a needle from its middle to its ring, the arrow's head on it.
pub fn needle(p: &egui::Painter, at: egui::Pos2, r: f32, heading: u16, colour: egui::Color32) {
    let w = way(heading as f32);
    let side = w.rot90();
    let tip = at + w * (r + 7.0);
    p.line_segment([at + w * 12.0_f32.min(r * 0.3), at + w * r], egui::Stroke::new(2.0, colour));
    let head = vec![tip, at + w * (r - 6.0) + side * 6.0, at + w * (r - 6.0) - side * 6.0];
    p.add(egui::Shape::convex_polygon(head, colour, egui::Stroke::NONE));
}

/// The rose of a unit's card: its heading, set by a click or a drag on it.
pub fn dial(ui: &mut egui::Ui, heading: &mut u16, editable: bool, colour: egui::Color32) {
    let sense = if editable { egui::Sense::click_and_drag() } else { egui::Sense::hover() };
    let (resp, painter) = ui.allocate_painter(egui::vec2(132.0, 132.0), sense);
    let at = resp.rect.center();
    if (resp.dragged() || resp.clicked())
        && let Some(h) = resp.interact_pointer_pos().and_then(|p| heading_of(p - at))
    {
        *heading = h;
    }
    rose(&painter, at, 56.0, DIM);
    needle(&painter, at, 56.0, *heading, if editable { colour } else { DIM });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_go_clockwise_from_north() {
        for h in [0u16, 1, 45, 90, 180, 270, 359] {
            assert_eq!(heading_of(way(h as f32) * 50.0), Some(h));
        }
        assert_eq!(heading_of(egui::vec2(10.0, 0.0)), Some(90));
        assert_eq!(
            (label(0), label(47), label(338)),
            ("000° N".into(), "047° NE".into(), "338° N".into())
        );
        assert_eq!(label(292), "292° W");
    }
}
