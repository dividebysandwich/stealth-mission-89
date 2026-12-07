//! The players' own missions (frags), after the "add package" of the classic campaign
//! planners: a player picks a kind of mission and its target on the map, and it goes on the
//! board beside the campaign's offers. A kind of mission goes for the same targets as the
//! campaign's own offers of that kind (`frag_candidates`; the parity test holds them to it):
//! the SAM sites of a SEAD, an airfield, a deep city or airfield or a strategic facility, a
//! place's guns, a battery, a TEL or an armour column, a place, a ship, a point to hold. A frag
//! is never trimmed off the board; an offer of the campaign's for the same target gives way to
//! it. It is flown like any offer: by the players, and once by the AI when nobody takes it. It
//! closes when its target is gone (destroyed, captured, photographed, a column stopped, a TEL
//! fired), and expires when nobody flew or briefed it for `FRAG_EXPIRY`.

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
    /// An enemy airfield (strike, interdiction: a deep strike), city (interdiction) or ship
    /// (anti-ship).
    Object(ObjectId),
    /// A point to hold (CAP), map units.
    Point { x: i32, y: i32 },
    /// An enemy strategic facility (interdiction): its id.
    Facility(u32),
    /// An armour column on the move (CAS): the enemy's to stop, ours to clear the way for.
    Convoy(u32),
    /// What `Objective::Battery` goes for (CAS): an enemy forward battery, an Iskander TEL on
    /// its way to fire or an Iskander launch site (their ids).
    Battery(u32),
}

/// A CAS on a battery id: what it is.
pub(crate) enum BatteryKind {
    Guns,
    Tel,
    LaunchSite,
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
            (FragTarget::Facility(f), Objective::Facility { facility, .. }) => f == facility,
            (FragTarget::Convoy(c), Objective::Armour { convoy, .. })
            | (FragTarget::Convoy(c), Objective::Support { convoy, .. }) => c == convoy,
            (FragTarget::Battery(b), Objective::Battery { battery, .. }) => b == battery,
            _ => false,
        }
    }
}

impl CampaignState {
    /// The friendly side knows of a SAM site: an aircraft detected it, its place's recon is
    /// good, or a SEAD offer of the board's goes for it.
    pub fn site_known(&self, s: &Site) -> bool {
        s.spotted
            || s.place.and_then(|p| self.place(p)).is_some_and(|p| p.intel(self.clock))
            || self.board.iter().any(|o| {
                matches!(&o.objective, Objective::Sead { sites, .. } if sites.contains(&s.object))
            })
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
            FragTarget::Facility(f) => self.facility(f).map(|f| (f.x, f.y)),
            FragTarget::Convoy(c) => {
                let v = self.convoys.iter().find(|v| v.id == c)?;
                // Ours: where its way is to be cleared (the board's support offer).
                if v.side == Side::Red {
                    Some(v.at)
                } else {
                    self.place(v.place).map(|p| (p.x, p.y))
                }
            }
            FragTarget::Battery(b) => self.battery_of(b).map(|(_, x, y, _)| (x, y)),
        }
    }

    /// A battery id (`Objective::Battery`): what it is, where, and its title. An enemy forward
    /// battery; an Iskander TEL driving to its firing point or setting up there; an Iskander
    /// launch site built and seen (as `tel_hunts`).
    pub(crate) fn battery_of(&self, id: u32) -> Option<(BatteryKind, i32, i32, Text)> {
        if let Some(b) = self.batteries.iter().find(|b| b.id == id) {
            return Some((
                BatteryKind::Guns,
                b.x,
                b.y,
                text!("cb-cas-battery", place = b.name.as_str()),
            ));
        }
        if let Some(s) = self.missile_strikes.iter().find(|s| s.id == id) {
            let moving = matches!(
                s.state,
                crate::missile_strikes::StrikeState::Moving
                    | crate::missile_strikes::StrikeState::Preparing { .. }
            );
            if s.side != Side::Red || !s.tel() || !moving || s.unit.is_none() {
                return None;
            }
            let (x, y) = s.firing;
            return Some((
                BatteryKind::Tel,
                x,
                y,
                text!("cb-tel-hunt", place = self.near_name(x, y)),
            ));
        }
        let d = self.deployments.iter().find(|d| d.id == id)?;
        if d.side() != Side::Red || !d.built || !d.seen || d.unit.is_none() {
            return None;
        }
        let (x, y) = d.unit_at();
        Some((BatteryKind::LaunchSite, x, y, text!("cb-iskander-site", place = d.name.as_str())))
    }

    /// An enemy facility the board would post: standing, not just rebuilt (`FACILITY_GRACE`).
    pub(crate) fn facility_open(&self, id: u32) -> bool {
        let now = self.clock;
        self.facility(id).is_some_and(|f| {
            f.alive()
                && self.facility_side(f) == Side::Red
                && f.restored_at.is_none_or(|t| now - t >= FACILITY_GRACE)
        })
    }

    /// Whether `t` is in reach of a friendly base (`FRAG_RANGE`).
    fn frag_in_reach(&self, t: &FragTarget) -> bool {
        let Some((x, y)) = self.frag_point(t) else { return false };
        self.player_bases()
            .into_iter()
            .filter_map(|b| self.site(b))
            .any(|b| dist(b.x - x, b.y - y) <= FRAG_RANGE)
    }

    /// The targets a frag of `kind` may go for now, with where they are: the same kinds of
    /// target as the board's own offers of that kind, in reach of a friendly base (a SEAD's
    /// SAM sites one by one, the known ones; none for a CAP, which holds any point).
    pub fn frag_candidates(
        &self,
        kind: MissionKind,
        view: &WorldView,
    ) -> Vec<(FragTarget, i32, i32)> {
        self.frag_targets(kind, view)
            .into_iter()
            .filter(|t| self.frag_in_reach(t))
            .filter_map(|t| self.frag_point(&t).map(|(x, y)| (t, x, y)))
            .collect()
    }

    /// The targets of [`CampaignState::frag_candidates`], in reach of a base or not.
    pub(crate) fn frag_targets(&self, kind: MissionKind, view: &WorldView) -> Vec<FragTarget> {
        let enemy_sites = |what: SiteKind| {
            self.sites
                .iter()
                .filter(move |s| s.kind == what && s.alive())
                .filter(|s| self.owner(s.object) == Some(Side::Red))
        };
        let mut out: Vec<FragTarget> = Vec::new();
        match kind {
            MissionKind::Sead => out.extend(
                enemy_sites(SiteKind::Sam)
                    .filter(|s| self.site_known(s))
                    .map(|s| FragTarget::Sites(vec![s.object])),
            ),
            MissionKind::Strike => {
                out.extend(enemy_sites(SiteKind::Airfield).map(|s| FragTarget::Object(s.object)))
            }
            MissionKind::Interdiction => {
                out.extend(enemy_sites(SiteKind::City).map(|s| FragTarget::Object(s.object)));
                out.extend(enemy_sites(SiteKind::Airfield).map(|s| FragTarget::Object(s.object)));
                out.extend(
                    self.facilities
                        .iter()
                        .filter(|f| self.facility_open(f.id))
                        .filter(|f| view.units.iter().any(|u| u.facility == Some(f.id) && u.alive))
                        .map(|f| FragTarget::Facility(f.id)),
                );
            }
            MissionKind::AntiShip => {
                out.extend(enemy_sites(SiteKind::Ship).map(|s| FragTarget::Object(s.object)))
            }
            MissionKind::Recon => out.extend(
                (0..self.places.len())
                    .filter(|&k| self.places[k].owner == Side::Red)
                    .map(|k| FragTarget::Place(k as PlaceId)),
            ),
            MissionKind::Cas => {
                let ids = (0..self.places.len()).map(|k| FragTarget::Place(k as PlaceId));
                let batteries = self.batteries.iter().map(|b| b.id);
                let strikes = self.missile_strikes.iter().map(|s| s.id);
                let sites = self.deployments.iter().map(|d| d.id);
                let convoys = self.convoys.iter().map(|v| FragTarget::Convoy(v.id));
                out.extend(
                    ids.chain(batteries.chain(strikes).chain(sites).map(FragTarget::Battery))
                        .chain(convoys)
                        .filter(|t| self.cas_objective(t, view).is_some()),
                );
            }
            _ => {}
        }
        out
    }

    /// A CAS frag's objective now, as the board's offer on the same target would be, with
    /// where it is and its threat (None: nothing there to hit).
    fn cas_objective(
        &self,
        t: &FragTarget,
        view: &WorldView,
    ) -> Option<(Objective, i32, i32, i32)> {
        match *t {
            FragTarget::Place(p) => {
                let pl = self.place(p).filter(|p| p.owner == Side::Red)?;
                let aaa: Vec<u32> =
                    self.guns_within(view, pl.x, pl.y, Side::Red, AAA_RANGE).collect();
                if aaa.is_empty() {
                    return None;
                }
                let threat = self.threat_of(p, Some(view));
                Some((Objective::Cas { place: p, aaa }, pl.x, pl.y, threat))
            }
            FragTarget::Battery(b) => {
                let (what, x, y, _) = self.battery_of(b)?;
                let aaa: Vec<u32> = match what {
                    BatteryKind::Guns => {
                        self.guns_within(view, x, y, Side::Red, BATTERY_RADIUS).collect()
                    }
                    BatteryKind::Tel => {
                        self.missile_strikes.iter().find(|s| s.id == b)?.unit.into_iter().collect()
                    }
                    BatteryKind::LaunchSite => {
                        self.deployments.iter().find(|d| d.id == b)?.unit.into_iter().collect()
                    }
                };
                if aaa.is_empty() {
                    return None;
                }
                let threat = if matches!(what, BatteryKind::Guns) { aaa.len() as i32 } else { 1 };
                Some((Objective::Battery { battery: b, aaa }, x, y, threat))
            }
            FragTarget::Convoy(c) => {
                let v = self.convoys.iter().find(|v| v.id == c).filter(|v| v.active())?;
                if v.side == Side::Red {
                    // The column's own vehicles.
                    let aaa: Vec<u32> = (0..view.units.len() as u32)
                        .filter(|&k| {
                            let u = &view.units[k as usize];
                            u.convoy == v.id && u.alive
                        })
                        .collect();
                    if aaa.is_empty() {
                        return None;
                    }
                    let threat =
                        v.units.iter().filter(|&&u| u == crate::convoy::ConvoyUnit::Escort).count()
                            as i32;
                    Some((Objective::Armour { convoy: v.id, aaa }, v.at.0, v.at.1, threat))
                } else {
                    // Ours: the enemy's guns standing at the place it drives to (not those of
                    // a column on the move).
                    let p = self.place(v.place)?;
                    let moving: Vec<u32> =
                        self.convoys.iter().filter(|v| v.active()).map(|v| v.id).collect();
                    let aaa: Vec<u32> = (0..view.units.len() as u32)
                        .filter(|&k| {
                            let u = &view.units[k as usize];
                            u.alive
                                && u.side == Side::Red
                                && u.facility.is_none()
                                && !moving.contains(&u.convoy)
                                && dist(u.x - p.x, u.y - p.y) <= GARRISON_RADIUS
                        })
                        .collect();
                    if aaa.is_empty() {
                        return None;
                    }
                    let threat = aaa.len() as i32;
                    let objective = Objective::Support { convoy: v.id, place: v.place, aaa };
                    Some((objective, p.x, p.y, threat))
                }
            }
            _ => None,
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
            // A deep city, or a deep strike on an airfield.
            (MissionKind::Interdiction, FragTarget::Object(k)) => {
                enemy(*k, &[SiteKind::City, SiteKind::Airfield])
            }
            (MissionKind::Interdiction, FragTarget::Facility(f)) => self.facility_open(*f),
            (MissionKind::AntiShip, FragTarget::Object(k)) => enemy(*k, &[SiteKind::Ship]),
            (MissionKind::Recon | MissionKind::Cas, FragTarget::Place(p)) => {
                self.place(*p).is_some_and(|p| p.owner == Side::Red)
            }
            // (Whether its guns or vehicles still stand: at the board's rebuild, which sees
            // the simulation.)
            (MissionKind::Cas, FragTarget::Battery(b)) => self.battery_of(*b).is_some(),
            (MissionKind::Cas, FragTarget::Convoy(c)) => {
                self.convoys.iter().any(|v| v.id == *c && v.active())
            }
            (MissionKind::Cap, FragTarget::Point { .. }) => true,
            _ => false,
        };
        if !valid {
            return Some(text!("ce-frag-target"));
        }
        if !self.frag_in_reach(target) {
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
                let place = place_name(site_place(*k));
                if self.site(*k).is_some_and(|s| s.kind == SiteKind::Airfield) {
                    text!("cb-deep-strike", place = place)
                } else {
                    text!("cb-interdiction", place = place)
                }
            }
            (_, FragTarget::Facility(f)) => {
                let Some(f) = self.facility(*f) else { return Text::raw(kind.name()) };
                text!("cb-facility", what = text!(f.kind.name_id()), place = place_name(f.place))
            }
            (_, FragTarget::Battery(b)) => {
                self.battery_of(*b).map_or(Text::raw(kind.name()), |(_, _, _, t)| t)
            }
            (_, FragTarget::Convoy(c)) => match self.convoys.iter().find(|v| v.id == *c) {
                Some(v) if v.side == Side::Red => {
                    text!("cb-cas-armour", place = place_name(Some(v.place)))
                }
                Some(v) => text!("cb-cas-support", place = place_name(Some(v.place))),
                None => Text::raw(kind.name()),
            },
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
                // An airfield: a strike (a deep strike under interdiction, as the board's).
                let objective = if s.kind == SiteKind::Airfield {
                    Objective::Strike { place, airfield: *k }
                } else {
                    Objective::Interdict { place, object: *k }
                };
                (objective, s.x, s.y, threat)
            }
            (MissionKind::Interdiction, FragTarget::Facility(id)) => {
                let fac = self.facility(*id).filter(|f| f.alive())?;
                if self.facility_side(fac) != Side::Red {
                    return None;
                }
                // Its building in the simulation, and the SAM sites about it (as
                // `facility_offers`).
                let k = view.units.iter().position(|u| u.facility == Some(*id) && u.alive)?;
                let sams = self
                    .sites
                    .iter()
                    .filter(|s| s.kind == SiteKind::Sam && s.alive())
                    .filter(|s| self.owner(s.object) == Some(Side::Red))
                    .filter(|s| dist(s.x - fac.x, s.y - fac.y) <= SITE_ASSOCIATION)
                    .count() as i32;
                let objective = Objective::Facility { facility: *id, aaa: vec![k as u32] };
                (objective, fac.x, fac.y, sams * SAM_THREAT)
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
            (MissionKind::Cas, t) => self.cas_objective(t, view)?,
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
