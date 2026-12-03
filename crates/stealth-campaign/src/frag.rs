//! The players' own missions (frags), after the "add package" of the classic campaign
//! planners: a player picks a kind of mission and its target on the map (the SAM sites of a
//! SEAD, an airfield, a city, a place, a ship, a point to hold), and it goes on the board beside
//! the campaign's offers. A frag is never trimmed off the board; an offer of the campaign's for
//! the same target gives way to it. It is flown like any offer: by the players, and once by
//! the AI when nobody takes it. It closes when its target is gone (destroyed, captured,
//! photographed), and expires when nobody flew or briefed it for `FRAG_EXPIRY`.

use crate::state::*;
use crate::tuning::*;
use crate::{CampaignEvent, WorldView};
use serde::{Deserialize, Serialize};
use stealth_i18n::{Text, text};

/// The kinds of mission a player frags, in the Ops screen's order.
pub const FRAG_KINDS: [MissionKind; 7] = [
    MissionKind::Sead,
    MissionKind::Strike,
    MissionKind::Interdiction,
    MissionKind::Cas,
    MissionKind::Recon,
    MissionKind::AntiShip,
    MissionKind::Cap,
];

/// What a frag goes for: the target picked on the map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FragTarget {
    /// Enemy SAM sites and radars (SEAD): 1 to `FRAG_SITES`, within `FRAG_SPREAD` of the first.
    Sites(Vec<ObjectId>),
    /// An enemy place (recon of its airfield or city, CAS on its guns).
    Place(PlaceId),
    /// An enemy airfield (strike), city (interdiction) or ship (anti-ship).
    Object(ObjectId),
    /// A point to hold (CAP), map units.
    Point { x: i32, y: i32 },
}

/// A player's frag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frag {
    /// Its offer's id on the board.
    pub id: u32,
    pub kind: MissionKind,
    pub target: FragTarget,
    pub by: PlayerId,
    /// Its title when it was fragged (for the news once its target is gone).
    pub title: Text,
    pub posted: f64,
    /// When a flight (a player's, the AI's) or a briefing was last on it.
    pub active_at: f64,
    /// The AI flew it (it does once).
    #[serde(default)]
    pub ai_flown: bool,
}

impl Frag {
    /// A board offer goes for the same target: the frag takes its place. A SEAD frag takes the
    /// place of an offer whose SAM sites it all includes.
    pub fn matches(&self, o: &MissionOffer) -> bool {
        match (&self.target, &o.objective) {
            (FragTarget::Sites(mine), Objective::Sead { sites, .. }) => {
                self.kind == MissionKind::Sead && sites.iter().all(|s| mine.contains(s))
            }
            (FragTarget::Object(k), Objective::Strike { airfield: t, .. })
            | (FragTarget::Object(k), Objective::Interdict { object: t, .. })
            | (FragTarget::Object(k), Objective::AntiShip { ship: t }) => k == t,
            (FragTarget::Place(p), Objective::Recon { place, .. }) => {
                self.kind == MissionKind::Recon && p == place
            }
            (FragTarget::Place(p), Objective::Cas { place, .. }) => {
                self.kind == MissionKind::Cas && p == place
            }
            (FragTarget::Point { x, y }, Objective::Cap { x: cx, y: cy }) => x == cx && y == cy,
            _ => false,
        }
    }
}

impl CampaignState {
    /// The friendly side knows of a SAM site: an aircraft detected it, or its place's recon
    /// is good.
    pub fn site_known(&self, s: &Site) -> bool {
        s.spotted || s.place.and_then(|p| self.place(p)).is_some_and(|p| p.intel(self.clock))
    }

    /// The frags a player has open.
    pub fn frags_of(&self, player: PlayerId) -> impl Iterator<Item = &Frag> {
        self.frags.iter().filter(move |f| f.by == player)
    }

    /// The frag of a board offer.
    pub fn frag_for(&self, offer: u32) -> Option<&Frag> {
        self.frags.iter().find(|f| f.id == offer)
    }

    /// Where a frag's target is (map units).
    pub fn frag_point(&self, target: &FragTarget) -> Option<(i32, i32)> {
        match *target {
            FragTarget::Sites(ref v) => self.site(*v.first()?).map(|s| (s.x, s.y)),
            FragTarget::Place(p) => self.place(p).map(|p| (p.x, p.y)),
            FragTarget::Object(k) => self.site(k).map(|s| (s.x, s.y)),
            FragTarget::Point { x, y } => Some((x, y)),
        }
    }

    /// The place nearest to a point (the name of a lone SAM site's SEAD, of a CAP).
    fn place_near(&self, x: i32, y: i32) -> Option<PlaceId> {
        (0..self.places.len())
            .min_by_key(|&k| dist(self.places[k].x - x, self.places[k].y - y))
            .map(|k| k as PlaceId)
    }

    /// Why player `player` may not frag a mission of `kind` at `target` (None: he may).
    pub fn frag_refusal(
        &self,
        player: PlayerId,
        kind: MissionKind,
        target: &FragTarget,
    ) -> Option<Text> {
        if self.outcome.is_some() {
            return Some(text!("ce-war-over"));
        }
        if !FRAG_KINDS.contains(&kind) {
            return Some(text!("ce-frag-kind"));
        }
        let era = self.setup.era;
        if !self.setup.any_aircraft && !kind.suited().iter().any(|a| era.allows(a.years())) {
            return Some(text!("ce-frag-era"));
        }
        if self.frags_of(player).count() >= FRAG_PER_PLAYER {
            return Some(text!("ce-frag-limit", max = FRAG_PER_PLAYER as i64));
        }
        let enemy = |k: ObjectId, kinds: &[SiteKind]| {
            self.site(k).is_some_and(|s| {
                kinds.contains(&s.kind) && s.alive() && self.owner(k) == Some(Side::Red)
            })
        };
        let valid = match (kind, target) {
            (MissionKind::Sead, FragTarget::Sites(v)) => {
                if v.is_empty() || v.len() > FRAG_SITES {
                    return Some(text!("ce-frag-sites", max = FRAG_SITES as i64));
                }
                if v.iter().enumerate().any(|(k, s)| v[..k].contains(s))
                    || !v.iter().all(|&s| enemy(s, &[SiteKind::Sam]))
                {
                    return Some(text!("ce-frag-target"));
                }
                if !v.iter().all(|&s| self.site(s).is_some_and(|s| self.site_known(s))) {
                    return Some(text!("ce-frag-unknown"));
                }
                let first = self.site(v[0]).map(|s| (s.x, s.y)).unwrap_or_default();
                let spread = v
                    .iter()
                    .filter_map(|&s| self.site(s))
                    .any(|s| dist(s.x - first.0, s.y - first.1) > FRAG_SPREAD);
                if spread {
                    return Some(text!("ce-frag-spread"));
                }
                true
            }
            (MissionKind::Strike, FragTarget::Object(k)) => enemy(*k, &[SiteKind::Airfield]),
            (MissionKind::Interdiction, FragTarget::Object(k)) => enemy(*k, &[SiteKind::City]),
            (MissionKind::AntiShip, FragTarget::Object(k)) => enemy(*k, &[SiteKind::Ship]),
            (MissionKind::Recon | MissionKind::Cas, FragTarget::Place(p)) => {
                self.place(*p).is_some_and(|p| p.owner == Side::Red)
            }
            (MissionKind::Cap, FragTarget::Point { .. }) => true,
            _ => false,
        };
        if !valid {
            return Some(text!("ce-frag-target"));
        }
        let (x, y) = self.frag_point(target)?;
        let reach = self
            .player_bases()
            .into_iter()
            .filter_map(|b| self.site(b))
            .any(|b| dist(b.x - x, b.y - y) <= FRAG_RANGE);
        if !reach {
            return Some(text!("ce-frag-range"));
        }
        if self.frags.iter().any(|f| f.kind == kind && f.target == *target) {
            return Some(text!("ce-frag-exists"));
        }
        None
    }

    /// The title of a frag (the campaign's own offers' titles).
    pub fn frag_title(&self, kind: MissionKind, target: &FragTarget) -> Text {
        let place_name = |p: Option<PlaceId>| {
            p.and_then(|p| self.place(p)).map_or(String::new(), |p| p.name.clone())
        };
        let site_place = |k: ObjectId| {
            let s = self.site(k);
            s.and_then(|s| s.place).or_else(|| s.and_then(|s| self.place_near(s.x, s.y)))
        };
        match (kind, target) {
            (MissionKind::Sead, FragTarget::Sites(v)) => {
                text!("cb-sead", place = place_name(v.first().and_then(|&k| site_place(k))))
            }
            (MissionKind::Strike, FragTarget::Object(k)) => {
                text!("cb-strike", place = place_name(site_place(*k)))
            }
            (MissionKind::Interdiction, FragTarget::Object(k)) => {
                text!("cb-interdiction", place = place_name(site_place(*k)))
            }
            (MissionKind::AntiShip, _) => text!("cb-anti-ship"),
            (MissionKind::Recon, FragTarget::Place(p)) => {
                text!("cb-recon", place = place_name(Some(*p)))
            }
            (MissionKind::Cas, FragTarget::Place(p)) => {
                text!("cb-cas", place = place_name(Some(*p)))
            }
            (_, FragTarget::Point { x, y }) => {
                text!("cb-cap", place = place_name(self.place_near(*x, *y)))
            }
            _ => Text::raw(kind.name()),
        }
    }

    /// A player frags a mission: it goes on the board at the next rebuild (in its id an
    /// offer of the campaign's for the same target had, so its plan stays).
    pub(crate) fn frag(
        &mut self,
        player: PlayerId,
        kind: MissionKind,
        target: FragTarget,
    ) -> Result<Vec<CampaignEvent>, Text> {
        if let Some(why) = self.frag_refusal(player, kind, &target) {
            return Err(why);
        }
        let title = self.frag_title(kind, &target);
        let now = self.clock;
        let mut f = Frag {
            id: 0,
            kind,
            target,
            by: player,
            title: title.clone(),
            posted: now,
            active_at: now,
            ai_flown: false,
        };
        f.id = match self.board.iter().find(|o| o.fragged_by.is_none() && f.matches(o)) {
            Some(o) => o.id,
            None => self.id(),
        };
        self.frags.push(f);
        let text = text!("cl-fragged", who = self.who(player), title = title);
        self.note(text.clone());
        self.board_at = f64::MIN;
        Ok(vec![CampaignEvent::Message(text)])
    }

    /// A player takes back a frag of his that nobody flies.
    pub(crate) fn cancel_frag(
        &mut self,
        player: PlayerId,
        id: u32,
    ) -> Result<Vec<CampaignEvent>, Text> {
        let Some(k) = self.frags.iter().position(|f| f.id == id) else {
            return Err(text!("ce-mission-gone"));
        };
        if self.frags[k].by != player {
            return Err(text!("ce-frag-not-yours"));
        }
        if self.frag_flown(id) {
            return Err(text!("ce-frag-flown"));
        }
        let f = self.frags.remove(k);
        self.note(text!("cl-frag-cancelled", who = self.who(player), title = f.title));
        self.board_at = f64::MIN;
        Ok(Vec::new())
    }

    /// A flight is on frag `id`: a player's, or the AI's in the air or due.
    fn frag_flown(&self, id: u32) -> bool {
        self.players.iter().any(|p| p.sortie.as_ref().is_some_and(|s| s.offer.id == id))
            || self.ai_mission_for(id).is_some_and(crate::AiMission::open)
    }

    /// The frags' offers now (their targets as they are), the frags whose target is gone or
    /// that expired closed.
    pub(crate) fn frag_offers(&mut self, view: &WorldView) -> Vec<MissionOffer> {
        let now = self.clock;
        let mut offers = Vec::new();
        let mut closed: Vec<(usize, bool)> = Vec::new();
        for k in 0..self.frags.len() {
            let f = self.frags[k].clone();
            let briefed = self.plan(f.id).is_some_and(|p| !p.crew.is_empty());
            if self.frag_flown(f.id) || briefed {
                self.frags[k].active_at = now;
            }
            let Some(o) = self.frag_offer(&f, view) else {
                closed.push((k, true));
                continue;
            };
            if now - self.frags[k].active_at > FRAG_EXPIRY {
                closed.push((k, false));
                continue;
            }
            offers.push(o);
        }
        for &(k, done) in closed.iter().rev() {
            let f = self.frags.remove(k);
            let id = if done { "cl-frag-done" } else { "cl-frag-expired" };
            self.note(text!(id, title = f.title));
        }
        offers
    }

    /// A frag's offer now (None: its target is gone).
    fn frag_offer(&self, f: &Frag, view: &WorldView) -> Option<MissionOffer> {
        let alive = |k: ObjectId| self.site(k).is_some_and(Site::alive);
        let enemy_place = |p: PlaceId| self.place(p).filter(|p| p.owner == Side::Red);
        let (objective, x, y, threat) = match (f.kind, &f.target) {
            (MissionKind::Sead, FragTarget::Sites(v)) => {
                let sites: Vec<ObjectId> = v
                    .iter()
                    .copied()
                    .filter(|&k| alive(k) && self.owner(k) == Some(Side::Red))
                    .collect();
                let first = self.site(*sites.first()?)?;
                let (x, y) = (first.x, first.y);
                let place = first.place.or_else(|| self.place_near(x, y))?;
                let guns = self.guns_within(view, x, y, Side::Red, AAA_RANGE).count() as i32;
                let threat = sites.len() as i32 * SAM_THREAT + guns;
                (Objective::Sead { place, sites }, x, y, threat)
            }
            (MissionKind::Strike | MissionKind::Interdiction, FragTarget::Object(k)) => {
                let s = self.site(*k).filter(|s| s.alive())?;
                let place = s.place?;
                enemy_place(place)?;
                let threat = self.threat_of(place, Some(view));
                let objective = if f.kind == MissionKind::Strike {
                    Objective::Strike { place, airfield: *k }
                } else {
                    Objective::Interdict { place, object: *k }
                };
                (objective, s.x, s.y, threat)
            }
            (MissionKind::AntiShip, FragTarget::Object(k)) => {
                let s = self.site(*k).filter(|s| s.alive() && s.side == Side::Red)?;
                (Objective::AntiShip { ship: *k }, s.x, s.y, 0)
            }
            (MissionKind::Recon, FragTarget::Place(p)) => {
                let pl = enemy_place(*p)?;
                // Photographed since it was fragged: its intel runs from then.
                if pl.intel_until.is_some_and(|t| t > f.posted + INTEL_SECONDS) {
                    return None;
                }
                let object = pl.airfield.or(pl.members.first().copied())?;
                let threat = self.threat_of(*p, Some(view));
                (Objective::Recon { place: *p, object }, pl.x, pl.y, threat)
            }
            (MissionKind::Cas, FragTarget::Place(p)) => {
                let pl = enemy_place(*p)?;
                let aaa: Vec<u32> =
                    self.guns_within(view, pl.x, pl.y, Side::Red, AAA_RANGE).collect();
                if aaa.is_empty() {
                    return None;
                }
                let threat = self.threat_of(*p, Some(view));
                (Objective::Cas { place: *p, aaa }, pl.x, pl.y, threat)
            }
            (MissionKind::Cap, FragTarget::Point { x, y }) => {
                (Objective::Cap { x: *x, y: *y }, *x, *y, 0)
            }
            _ => return None,
        };
        let base = self.nearest_player_base(x, y)?;
        Some(MissionOffer {
            id: f.id,
            kind: f.kind,
            title: self.frag_title(f.kind, &f.target),
            objective,
            x,
            y,
            base,
            threat,
            posted: f.posted,
            fragged_by: Some(f.by),
        })
    }
}
