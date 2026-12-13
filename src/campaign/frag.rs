//! Fragging a mission of the player's own on the WAR MAP (the MISSIONS pane's FRAG MISSION):
//! the targets the kind of mission may go for (the campaign's `frag_candidates`: the same kinds
//! of target as the board's own offers), ringed on the map; the one under the pointer with its
//! name; a click picks it (a SEAD's SAM sites one by one, up to `FRAG_SITES`), a CAP's point
//! anywhere. The pane lists what is picked and sends the frag.

use bevy_egui::egui;
use stealth_campaign::{CampaignState, FragTarget, MissionKind, ObjectId, tuning};
use stealth_i18n::t;
use stealth_sim::Sim;

use super::ActiveCampaign;
use super::ops::{kind_colour, kind_name};
use crate::map_draw::{MISSILE_RED, MapView};
use crate::menu::{BRIGHT, DIM};

/// A frag being put together.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FragDraft {
    pub kind: MissionKind,
    /// What is picked, as the campaign offers it: SAM sites one by one (SEAD), else one target.
    pub picked: Vec<FragTarget>,
    /// A CAP's point (map units).
    pub point: Option<(i32, i32)>,
}

impl FragDraft {
    pub fn new(kind: MissionKind) -> Self {
        Self { kind, picked: Vec::new(), point: None }
    }

    /// The frag's target (None: nothing picked yet).
    pub fn target(&self) -> Option<FragTarget> {
        match self.kind {
            MissionKind::Cap => self.point.map(|(x, y)| FragTarget::Point { x, y }),
            MissionKind::Sead if !self.picked.is_empty() => Some(FragTarget::Sites(
                self.picked
                    .iter()
                    .flat_map(|t| match t {
                        FragTarget::Sites(v) => v.clone(),
                        _ => Vec::new(),
                    })
                    .collect(),
            )),
            _ => self.picked.first().cloned(),
        }
    }

    /// A click on a target: a SEAD's site in or out of the list, the others' one target.
    fn toggle(&mut self, p: FragTarget) {
        if self.kind == MissionKind::Sead {
            if let Some(k) = self.picked.iter().position(|q| *q == p) {
                self.picked.remove(k);
            } else if self.picked.len() < tuning::FRAG_SITES {
                self.picked.push(p);
            }
        } else if self.picked.first() == Some(&p) {
            self.picked.clear();
        } else {
            self.picked = vec![p];
        }
    }
}

/// A target the kind of mission may go for: where it is, its name for the map and the list.
#[derive(Debug, Clone)]
pub(crate) struct Candidate {
    pub pick: FragTarget,
    pub x: i32,
    pub y: i32,
    pub label: String,
}

/// A point in reach of a friendly base.
fn in_reach(st: &CampaignState, x: i32, y: i32) -> bool {
    st.player_bases()
        .into_iter()
        .filter_map(|b| st.site(b))
        .any(|b| stealth_campaign::dist(b.x - x, b.y - y) <= tuning::FRAG_RANGE)
}

/// The SAM site's type ("SA-6"), and the place it guards.
fn sam_label(st: &CampaignState, sim: &Sim, k: ObjectId) -> String {
    let kind = sim.objects().get(k as usize).map_or("", |o| sim.threat_name(o.unit_type));
    let kind = if kind.is_empty() { "SAM" } else { kind };
    let place = st.site(k).and_then(|s| s.place).and_then(|p| st.place(p));
    match place {
        Some(p) => format!("{kind} · {}", p.name),
        None => kind.to_string(),
    }
}

/// A target's name: a SAM site's type and place, else the title its frag would have (the
/// board's own titles: "Strike - Drone factory near Radom").
pub(super) fn label(st: &CampaignState, sim: &Sim, kind: MissionKind, t: &FragTarget) -> String {
    match t {
        FragTarget::Sites(v) if v.len() == 1 => sam_label(st, sim, v[0]),
        _ => crate::mission::clean_text(&st.frag_title(kind, t).tr()),
    }
}

/// The targets `kind` may go for now, as the campaign has them (in reach of a friendly base).
pub(crate) fn candidates(st: &CampaignState, sim: &Sim, kind: MissionKind) -> Vec<Candidate> {
    // (Its strategic facilities' buildings tagged: else they are no target, and count as guns.)
    let view = stealth_host::glue::campaign_view(st, sim);
    st.frag_candidates(kind, &view)
        .into_iter()
        .map(|(pick, x, y)| Candidate { label: label(st, sim, kind, &pick), pick, x, y })
        .collect()
}

/// The picked targets with their names and where they are now (the pane's list).
pub(crate) fn picked(st: &CampaignState, sim: &Sim, d: &FragDraft) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = d
        .picked
        .iter()
        .filter_map(|t| {
            let (x, y) = st.frag_point(t)?;
            Some(Candidate { pick: t.clone(), x, y, label: label(st, sim, d.kind, t) })
        })
        .collect();
    if let Some((x, y)) = d.point {
        let pick = FragTarget::Point { x, y };
        out.push(Candidate { label: label(st, sim, MissionKind::Cap, &pick), pick, x, y });
    }
    out
}

/// Removes a picked target (the pane's ✕).
pub(crate) fn unpick(c: &mut ActiveCampaign, k: usize) {
    if let Some(d) = c.ui.frag.as_mut() {
        if d.kind == MissionKind::Cap {
            d.point = None;
        } else if k < d.picked.len() {
            d.picked.remove(k);
        }
    }
}

/// The candidates on the map, the picked ones lit (a SEAD's numbered, with the room its other
/// sites must be in).
pub(crate) fn draw(painter: &egui::Painter, view: &MapView, c: &ActiveCampaign, sim: &Sim) {
    let Some(d) = c.ui.frag.as_ref() else { return };
    let st = c.state();
    let colour = kind_colour(d.kind);
    let at = |x: i32, y: i32| view.to_screen(x as f32, y as f32);
    let first = d.picked.first().and_then(|t| st.frag_point(t));
    if d.kind == MissionKind::Sead
        && let Some((x, y)) = first
    {
        let r = tuning::FRAG_SPREAD as f32 / view.scale;
        painter.circle_stroke(at(x, y), r, egui::Stroke::new(1.0, colour.gamma_multiply(0.5)));
    }
    for cand in candidates(st, sim, d.kind) {
        let p = at(cand.x, cand.y);
        let n = d.picked.iter().position(|q| *q == cand.pick);
        let far = d.kind == MissionKind::Sead
            && n.is_none()
            && first.is_some_and(|(x, y)| {
                stealth_campaign::dist(cand.x - x, cand.y - y) > tuning::FRAG_SPREAD
            });
        let ink = if far { colour.gamma_multiply(0.35) } else { colour };
        match n {
            Some(n) => {
                painter.circle(p, 11.0, colour.gamma_multiply(0.3), egui::Stroke::new(2.0, BRIGHT));
                if d.kind == MissionKind::Sead {
                    painter.text(
                        p,
                        egui::Align2::CENTER_CENTER,
                        (n + 1).to_string(),
                        egui::FontId::monospace(12.0),
                        BRIGHT,
                    );
                }
            }
            None => {
                painter.circle_stroke(p, 9.0, egui::Stroke::new(1.5, ink));
            }
        }
    }
    if let Some((x, y)) = d.point {
        let r = (tuning::CAP_RADIUS as f32 / view.scale).max(10.0);
        painter.circle(at(x, y), r, colour.gamma_multiply(0.12), egui::Stroke::new(2.0, colour));
    }
}

/// While a frag is put together: the target under the pointer with its name (or why not), and
/// a click picks it. Right click or Escape stops fragging. True if it took the map's click.
pub(crate) fn pointer(
    ui: &egui::Ui,
    painter: &egui::Painter,
    view: &MapView,
    resp: &egui::Response,
    c: &mut ActiveCampaign,
    sim: &Sim,
) -> bool {
    let Some(d) = c.ui.frag.clone() else { return false };
    if resp.secondary_clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        c.ui.frag = None;
        return true;
    }
    let Some(pos) = resp.hover_pos() else { return false };
    let st = c.state();
    let label = |text: String, ok: bool| {
        painter.text(
            pos + egui::vec2(14.0, -14.0),
            egui::Align2::LEFT_BOTTOM,
            text,
            egui::FontId::monospace(12.0),
            if ok { BRIGHT } else { MISSILE_RED },
        );
    };
    if d.kind == MissionKind::Cap {
        let m = view.to_map(pos);
        let (x, y) = (m.x.round() as i32, m.y.round() as i32);
        let ok = in_reach(st, x, y);
        let text = if ok {
            st.frag_title(MissionKind::Cap, &FragTarget::Point { x, y }).tr()
        } else {
            t!("ce-frag-range").to_string()
        };
        label(text, ok);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        if resp.clicked() && ok {
            if let Some(f) = c.ui.frag.as_mut() {
                f.point = Some((x, y));
            }
            c.ui.error = None;
        }
        return resp.clicked();
    }
    let near = candidates(st, sim, d.kind)
        .into_iter()
        .map(|cand| (view.to_screen(cand.x as f32, cand.y as f32).distance(pos), cand))
        .filter(|(dd, _)| *dd < 14.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, cand)| cand);
    let Some(cand) = near else {
        label(format!("{} · {}", kind_name(d.kind), hint(d.kind)), true);
        return false;
    };
    painter.circle_stroke(
        view.to_screen(cand.x as f32, cand.y as f32),
        14.0,
        egui::Stroke::new(2.0, BRIGHT),
    );
    // A SEAD site too far from the first one picked, or one more than a frag takes.
    let picked = d.picked.contains(&cand.pick);
    let sead = d.kind == MissionKind::Sead && !picked;
    let first = d.picked.first().and_then(|t| st.frag_point(t));
    let why = if sead && d.picked.len() >= tuning::FRAG_SITES {
        Some(t!("ce-frag-sites", max = tuning::FRAG_SITES as i64).to_string())
    } else if sead
        && first.is_some_and(|(x, y)| {
            stealth_campaign::dist(cand.x - x, cand.y - y) > tuning::FRAG_SPREAD
        })
    {
        Some(t!("ce-frag-spread").to_string())
    } else {
        None
    };
    label(why.clone().unwrap_or(cand.label.clone()), why.is_none());
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    if resp.clicked() && why.is_none() {
        if let Some(f) = c.ui.frag.as_mut() {
            f.toggle(cand.pick.clone());
        }
        c.ui.error = None;
    }
    resp.clicked()
}

/// What to click on the map for a kind of mission.
pub(crate) fn hint(kind: MissionKind) -> String {
    match kind {
        MissionKind::Sead => t!("fr-hint-sead", max = tuning::FRAG_SITES as i64).to_string(),
        MissionKind::Strike => t!("fr-hint-strike").to_string(),
        MissionKind::Interdiction => t!("fr-hint-interdiction").to_string(),
        MissionKind::Cas => t!("fr-hint-cas").to_string(),
        MissionKind::Recon => t!("fr-hint-recon").to_string(),
        MissionKind::AntiShip => t!("fr-hint-anti-ship").to_string(),
        _ => t!("fr-hint-cap").to_string(),
    }
}

/// Whether `d` can go: the campaign's refusal of its target (None: it can), or what is
/// missing.
pub(crate) fn refusal(c: &ActiveCampaign, d: &FragDraft) -> Option<String> {
    match d.target() {
        None => Some(hint(d.kind)),
        Some(target) => c.state().frag_refusal(c.me, d.kind, &target).map(|t| t.tr()),
    }
}

/// DIM text for the pane: how many frags this player has open.
pub(crate) fn open_line(c: &ActiveCampaign) -> (String, egui::Color32) {
    let n = c.state().frags_of(c.me).count();
    let max = tuning::FRAG_PER_PLAYER;
    (t!("fr-open", count = n as i64, max = max as i64).to_string(), DIM)
}
