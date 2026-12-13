//! Ordering a Tomahawk strike on the WAR MAP (the MISSIONS pane's TOMAHAWK STRIKE, in the
//! campaigns that have a carrier group with Arleigh Burke escorts): the targets the missiles
//! may go for (the campaign's `tomahawk_candidates`: the enemy's known SAM sites, airfields,
//! ships, strategic facilities, forward batteries and launch sites, anywhere on the map) are
//! ringed; the one under the pointer shows its name; a click picks it. The pane sets how many
//! missiles and sends the order, which costs materiel.

use bevy_egui::egui;
use stealth_campaign::{CampaignState, FragTarget, MissionKind, tuning};
use stealth_i18n::t;
use stealth_sim::Sim;

use super::frag::Candidate;
use super::{Action, ActiveCampaign};
use crate::map_draw::MapView;
use crate::menu::BRIGHT;

/// A Tomahawk order being put together.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TomahawkDraft {
    pub picked: Option<FragTarget>,
    pub count: u8,
}

impl Default for TomahawkDraft {
    fn default() -> Self {
        Self { picked: None, count: 2 }
    }
}

/// A target's name: a SAM site's type and place, else the title a strike on it would have.
fn label(st: &CampaignState, sim: &Sim, t: &FragTarget) -> String {
    let kind = match t {
        FragTarget::Battery(_) => MissionKind::Cas,
        FragTarget::Object(k)
            if st.site(*k).is_some_and(|s| s.kind == stealth_campaign::SiteKind::Ship) =>
        {
            MissionKind::AntiShip
        }
        FragTarget::Object(_) => MissionKind::Strike,
        _ => MissionKind::Interdiction,
    };
    super::frag::label(st, sim, kind, t)
}

/// The targets Tomahawks may be ordered at now.
pub(crate) fn candidates(st: &CampaignState, sim: &Sim) -> Vec<Candidate> {
    let view = stealth_host::glue::campaign_view(st, sim);
    st.tomahawk_candidates(&view)
        .into_iter()
        .map(|(pick, x, y)| Candidate { label: label(st, sim, &pick), pick, x, y })
        .collect()
}

/// The picked target with its name and where it is now.
pub(crate) fn picked(st: &CampaignState, sim: &Sim, d: &TomahawkDraft) -> Option<Candidate> {
    let t = d.picked.as_ref()?;
    let (x, y) = st.frag_point(t)?;
    Some(Candidate { pick: t.clone(), x, y, label: label(st, sim, t) })
}

/// The colour of the targets' rings.
fn colour() -> egui::Color32 {
    super::ops::kind_colour(MissionKind::Strike)
}

/// The candidates on the map, the picked one lit.
pub(crate) fn draw(painter: &egui::Painter, view: &MapView, c: &ActiveCampaign, sim: &Sim) {
    let Some(d) = c.ui.tomahawk.as_ref() else { return };
    for cand in candidates(c.state(), sim) {
        let p = view.to_screen(cand.x as f32, cand.y as f32);
        if d.picked.as_ref() == Some(&cand.pick) {
            painter.circle(p, 11.0, colour().gamma_multiply(0.3), egui::Stroke::new(2.0, BRIGHT));
        } else {
            painter.circle_stroke(p, 9.0, egui::Stroke::new(1.5, colour()));
        }
    }
}

/// While an order is put together: the target under the pointer with its name, and a click
/// picks it. Right click or Escape stops. True if it took the map's click.
pub(crate) fn pointer(
    ui: &egui::Ui,
    painter: &egui::Painter,
    view: &MapView,
    resp: &egui::Response,
    c: &mut ActiveCampaign,
    sim: &Sim,
) -> bool {
    if c.ui.tomahawk.is_none() {
        return false;
    }
    if resp.secondary_clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        c.ui.tomahawk = None;
        return true;
    }
    let Some(pos) = resp.hover_pos() else { return false };
    let near = candidates(c.state(), sim)
        .into_iter()
        .map(|cand| (view.to_screen(cand.x as f32, cand.y as f32).distance(pos), cand))
        .filter(|(d, _)| *d < 14.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, cand)| cand);
    let text = near.as_ref().map_or_else(|| t!("tk-hint").to_string(), |cand| cand.label.clone());
    painter.text(
        pos + egui::vec2(14.0, -14.0),
        egui::Align2::LEFT_BOTTOM,
        text,
        egui::FontId::monospace(12.0),
        BRIGHT,
    );
    let Some(cand) = near else { return false };
    painter.circle_stroke(
        view.to_screen(cand.x as f32, cand.y as f32),
        14.0,
        egui::Stroke::new(2.0, BRIGHT),
    );
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        if let Some(d) = c.ui.tomahawk.as_mut() {
            d.picked = if d.picked.as_ref() == Some(&cand.pick) { None } else { Some(cand.pick) };
        }
        c.ui.error = None;
    }
    resp.clicked()
}

/// Whether `d` can go: the campaign's refusal (None: it can), or what is missing.
pub(crate) fn refusal(c: &ActiveCampaign, d: &TomahawkDraft) -> Option<String> {
    match c.state().tomahawk_refusal(d.picked.as_ref(), d.count) {
        Some(why) => Some(why.tr()),
        None if d.picked.is_none() => Some(t!("tk-hint").to_string()),
        None => None,
    }
}

/// What the order costs (materiel).
pub(crate) fn cost(d: &TomahawkDraft) -> f64 {
    d.count as f64 * tuning::TOMAHAWK_COST
}

/// The Tomahawks this player ordered leave their ship: the unit view opens on the first one
/// (from the side, so the ship and the climb are in the picture) and follows it to its target.
/// Only on the Ops screen, where the view lives: a launch during a flight is not shown later.
pub(super) fn watch_launch(
    mut c: bevy::prelude::ResMut<ActiveCampaign>,
    combat: Option<bevy::prelude::Res<crate::combat::Combat>>,
    mut view: bevy::prelude::ResMut<super::UnitView>,
) {
    use stealth_campaign::missile_strikes::{StrikeMissile, StrikeState};
    let Some(combat) = combat else { return };
    let sim = &combat.sim;
    let open = c.screen_open() && !c.exit;
    let away: Vec<(u32, usize, i32, String)> = c
        .state()
        .missile_strikes
        .iter()
        .filter(|s| s.missile == StrikeMissile::Tomahawk)
        .filter(|s| matches!(s.state, StrikeState::Inbound { .. }))
        .filter(|s| s.ordered.as_ref().is_some_and(|o| o.by == c.me))
        .filter(|s| !c.ui.tomahawks_shown.contains(&s.id))
        // Its first missile, once that is up (a client gets the unit after the strike's state).
        .filter_map(|s| {
            let unit = sim.flight_of_tag(s.tag() + 1)?;
            let spec = sim.flights().get(unit)?.spec;
            // (The window's title has room for the missile's name only.)
            Some((s.id, unit, spec, sim.aircraft_name(spec)))
        })
        .collect();
    for (id, index, spec, title) in away {
        c.ui.tomahawks_shown.push(id);
        if open {
            view.watch_launch(super::unit_view::UnitRef::Flight { index, spec }, title);
        }
    }
}

/// Test aid: `--campaign-tomahawk [n]` orders n (2) Tomahawks once, at the first target the
/// campaign offers (an enemy SAM site it knows of, else an airfield); `--campaign-tomahawk
/// panel` opens the MISSIONS pane's order with that target picked instead.
pub(super) fn test_aid(c: &mut ActiveCampaign, sim: &Sim) {
    let mut args = std::env::args().skip_while(|a| a != "--campaign-tomahawk");
    if args.next().is_none() || std::mem::replace(&mut c.ui.test_tomahawk, true) {
        return;
    }
    let arg = args.next().unwrap_or_default();
    let Some(cand) = candidates(c.state(), sim).into_iter().next() else { return };
    if arg == "panel" {
        c.ui.tomahawk = Some(TomahawkDraft { picked: Some(cand.pick), count: 3 });
    } else {
        let count = arg.parse().unwrap_or(2);
        c.actions.push(Action::OrderTomahawks { target: cand.pick, count });
    }
}
