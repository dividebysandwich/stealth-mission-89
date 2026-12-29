//! The players' sorties: taking a mission, following its objective, ending it.

use crate::ai_missions::pick_blue;
use crate::flow::divertible;
use crate::record::{flight_points, settle};
use crate::state::*;
use crate::tuning::*;
use crate::{CampaignEvent, Report, WorldView};
use stealth_i18n::{Text, text};

/// The AC-130 takes a mission only with its target this far (map units) from every live enemy
/// SAM site: out of their immediate reach, where it can orbit.
/// The most hardpoints a shared loadout has.
const MAX_SHARED_STORES: usize = 32;

pub const GUNSHIP_SAM_CLEARANCE: i32 = 25 * 64;

impl CampaignState {
    /// Whether `aircraft` may fly offer `o` (else why not): its kind of mission, and for the
    /// `aircraft` flies missions of `kind` in the campaign's era: it is in service then, or
    /// none of the aircraft made for the mission is (they all stand in).
    pub fn era_flies(&self, kind: MissionKind, aircraft: Aircraft) -> bool {
        let era = self.setup.era;
        era.allows(aircraft.years()) || !kind.suited().iter().any(|a| era.allows(a.years()))
    }

    /// AC-130 its target clear of the enemy's SAM sites.
    pub fn offer_flyable(&self, o: &MissionOffer, aircraft: Aircraft) -> Result<(), Text> {
        if !o.kind.flyable_by(aircraft) {
            return Err(o.kind.not_flyable(aircraft));
        }
        if !self.setup.any_aircraft && !self.era_flies(o.kind, aircraft) {
            return Err(text!("ce-not-in-era", aircraft = aircraft.name()));
        }
        if aircraft.spectre() {
            let sam_near = self.sites.iter().any(|s| {
                s.kind == SiteKind::Sam
                    && s.alive()
                    && self.owner(s.object) == Some(Side::Red)
                    && dist(s.x - o.x, s.y - o.y) < GUNSHIP_SAM_CLEARANCE
            });
            if sam_near {
                return Err(text!("ce-ac130-sams"));
            }
        }
        Ok(())
    }

    /// The aircraft the briefing of offer `o` starts with, whatever the player flew last: as the
    /// AI's flights are fragged, by its kind and the air defences there (never a helicopter only
    /// because the target is close); not in service in the era, the one of those made for the
    /// mission that came first. The player may change it.
    pub fn fragged_aircraft(&self, o: &MissionOffer) -> Aircraft {
        let suited = o.kind.suited();
        // (A rescue is the UH-60's, though the AI's jets may cover it.)
        let pick = Some(pick_blue(o.kind, o.threat, 0, false)).filter(|a| suited.contains(a));
        let pick = pick.unwrap_or(suited[0]);
        let fits = |a: Aircraft| self.era_flies(o.kind, a) && self.offer_flyable(o, a).is_ok();
        if fits(pick) {
            return pick;
        }
        let in_service = suited.iter().copied().filter(|&a| fits(a));
        in_service.min_by_key(|a| a.years().from).unwrap_or(pick)
    }

    pub(crate) fn take_mission(
        &mut self,
        player: PlayerId,
        offer: u32,
        base: Option<ObjectId>,
        aircraft: Aircraft,
        realistic: bool,
    ) -> Result<Vec<CampaignEvent>, Text> {
        let Some(o) = self.board.iter().find(|o| o.id == offer).cloned() else {
            return Err(text!("ce-off-board"));
        };
        self.offer_flyable(&o, aircraft)?;
        if self.sortie(player).is_some() {
            return Err(text!("ce-already-flying"));
        }
        if self.objective_met(&o.objective, &Progress::default()) {
            return Err(text!("ce-target-destroyed"));
        }
        // An airlift takes off where its cargo waits.
        let airlift = match o.objective {
            Objective::Airlift { run } => Some(run),
            _ => None,
        };
        let base = match airlift.and_then(|r| self.cargo_runs.iter().find(|c| c.id == r)) {
            Some(r) => r.from,
            // (A helicopter with no base chosen: its nearest, a forward arming and refuelling
            // point if there is one.)
            None => base
                .or_else(|| {
                    aircraft
                        .helicopter()
                        .then(|| self.nearest_player_base_for(aircraft, o.x, o.y))
                        .flatten()
                })
                .unwrap_or(o.base),
        };
        if !self.player_bases_for(aircraft).contains(&base) {
            return Err(text!("ce-not-friendly-base"));
        }
        let mut progress = Progress { heli: aircraft.cargo(), ..Progress::default() };
        let mut ev = Vec::new();
        if let Some(run) = airlift
            && self.fly_airlift(player, run, &mut ev).is_none()
        {
            return Err(text!("ce-off-board"));
        }
        if let Objective::Insertion { place } = o.objective {
            let (id, e) = self.fly_insertion(player, place, base)?;
            progress.insertion = Some(id);
            ev = e;
        }
        let (flight, position) = self.callsign_numbers(offer);
        let sortie = Sortie {
            id: self.id(),
            offer: o.clone(),
            base,
            aircraft,
            started: self.clock,
            progress,
            flight,
            position,
            crew: Vec::new(),
            realistic: realistic && aircraft == Aircraft::F117,
        };
        let from = self.site(base).map(|s| s.name.clone()).unwrap_or_default();
        self.note(text!("cl-sortie-from", title = o.title.clone(), base = from));
        self.slot_mut(player).sortie = Some(sortie.clone());
        self.leave_plans(player);
        match self.plans.iter_mut().find(|p| p.offer == offer) {
            Some(p) => p.flying.push(player),
            None => self.plans.push(MissionPlan {
                offer,
                base,
                route: Vec::new(),
                crew: Vec::new(),
                flying: vec![player],
                loadout: None,
            }),
        }
        ev.extend([CampaignEvent::SortieStarted { player, sortie }, self.plans_changed()]);
        Ok(ev)
    }

    /// A player in the air takes urgent offer `offer` instead of his mission: what he destroyed
    /// and shot down stays his, the objective is the new one's. Only before his own is
    /// achieved, and never an insertion (its helicopters take off with him).
    pub(crate) fn retask(
        &mut self,
        player: PlayerId,
        offer: u32,
    ) -> Result<Vec<CampaignEvent>, Text> {
        let Some(o) = self.board.iter().find(|o| o.id == offer).cloned() else {
            return Err(text!("ce-off-board"));
        };
        let Some(s) = self.sortie(player).cloned() else {
            return Err(text!("ce-not-flying"));
        };
        self.offer_flyable(&o, s.aircraft)?;
        if s.progress.achieved || s.offer.id == offer || !divertible(&o.objective) {
            return Err(text!("ce-no-divert"));
        }
        if self.objective_met(&o.objective, &Progress::default()) {
            return Err(text!("ce-target-destroyed"));
        }
        let p = s.progress;
        let progress = Progress {
            sites_destroyed: p.sites_destroyed,
            aaa_destroyed: p.aaa_destroyed,
            air_kills: p.air_kills,
            last: p.last,
            heli: p.heli,
            effects: p.effects,
            down: p.down,
            ..Progress::default()
        };
        let sortie = Sortie { offer: o.clone(), progress, ..s };
        self.note(text!("cl-diverted", title = o.title.clone()));
        self.slot_mut(player).sortie = Some(sortie.clone());
        self.leave_plans(player);
        match self.plans.iter_mut().find(|p| p.offer == offer) {
            Some(p) => p.flying.push(player),
            None => self.plans.push(MissionPlan {
                offer,
                base: sortie.base,
                route: Vec::new(),
                crew: Vec::new(),
                flying: vec![player],
                loadout: None,
            }),
        }
        Ok(vec![CampaignEvent::SortieRetasked { player, sortie }, self.plans_changed()])
    }

    /// The callsign numbers of a sortie starting on `offer`: the flight of the others flying
    /// it, else the lowest one no sortie in the air has; the lowest position free in it.
    pub(crate) fn callsign_numbers(&self, offer: u32) -> (u8, u8) {
        let flying: Vec<&Sortie> = self.players.iter().filter_map(|p| p.sortie.as_ref()).collect();
        let flight = flying
            .iter()
            .find(|s| s.offer.id == offer && s.flight > 0)
            .map(|s| s.flight)
            .unwrap_or_else(|| {
                (1..=u8::MAX).find(|&f| flying.iter().all(|s| s.flight != f)).unwrap_or(1)
            });
        let position = (1..=u8::MAX)
            .find(|&n| flying.iter().all(|s| s.flight != flight || s.position != n))
            .unwrap_or(1);
        (flight, position)
    }

    pub(crate) fn end_sortie(&mut self, player: PlayerId, end: SortieEnd) -> Vec<CampaignEvent> {
        let Some(s) = self.slot_mut(player).sortie.take() else { return Vec::new() };
        // Down waiting for the rescue helicopter, he did not wait for it (or left the game): a
        // rescue goes on the board.
        let down = s.progress.down;
        let end = match end {
            SortieEnd::Aborted | SortieEnd::Crashed | SortieEnd::Landed if down.is_some() => {
                SortieEnd::Ejected
            }
            e => e,
        };
        self.leave_plans(player);
        // An aircraft he took over from an AI flight is down or home (handed over: it flies
        // on, back with its flight).
        if end != SortieEnd::HandedOver {
            self.controlled_ended(player, end);
        }
        let mut ev = Vec::new();
        // His own insertion goes on with the wingmen (if any are left); a pilot aboard is lost
        // with the helicopter.
        if let Some(i) = s.progress.insertion {
            self.left_insertion(player, i, &mut ev);
        }
        if let Objective::Rescue { downed } = s.offer.objective
            && s.progress.aboard
            && !s.progress.delivered
        {
            self.lost_aboard(downed, &mut ev);
        }
        // His cargo run not delivered: lost with the aircraft, else back to the AI's.
        if let Objective::Airlift { .. } = s.offer.objective
            && !s.progress.delivered
        {
            let lost = matches!(
                end,
                SortieEnd::Crashed | SortieEnd::Ejected | SortieEnd::Captured | SortieEnd::Rescued
            );
            self.airlift_ended(player, lost, &mut ev);
        }
        let (insertion, raid, downed) = match s.offer.objective {
            Objective::Escort { insertion } | Objective::Intercept { insertion } => {
                (Some(insertion), None, None)
            }
            Objective::Insertion { .. } => (s.progress.insertion, None, None),
            Objective::Defend { raid } => (None, Some(raid), None),
            Objective::Rescue { downed } => (None, None, Some(downed)),
            _ => (None, None, None),
        };
        let open = insertion.and_then(|i| self.insertion(i)).is_some_and(|i| {
            matches!(i.state, InsertionState::Pending { .. } | InsertionState::Enroute)
        }) || raid.and_then(|r| self.raid(r)).is_some_and(Raid::open)
            || downed
                .and_then(|d| self.downed_pilot(d))
                .is_some_and(|d| d.state == DownedState::Waiting);
        // A player's insertion is his whatever he did once it lifted off.
        let present = s.progress.present() || s.progress.insertion.is_some();
        let result = if s.progress.achieved {
            SortieResult::Success
        } else if open && present {
            SortieResult::Pending
        } else {
            SortieResult::Failed
        };
        let record = SortieRecord {
            id: s.id,
            player,
            kind: s.offer.kind,
            title: s.offer.title.clone(),
            end,
            result,
            started: s.started,
            ended: self.clock,
            air_kills: s.progress.air_kills,
            ground_kills: (s.progress.sites_destroyed.len() + s.progress.aaa_destroyed.len())
                as u32,
            insertion,
            raid,
            downed,
            aircraft: s.aircraft,
            pilot: self.player_name(player).unwrap_or("").to_string(),
            points: flight_points(
                s.progress.air_kills,
                (s.progress.sites_destroyed.len() + s.progress.aaa_destroyed.len()) as u32,
                end,
                s.progress.bonus,
            ) + if result == SortieResult::Success { s.offer.kind.points() } else { 0 },
            bonus: s.progress.bonus,
            place: self.objective_place(&s.offer.objective),
            achieved_at: s.progress.achieved_at,
            effects: s.progress.effects.clone(),
            crew: s.crew.iter().filter_map(|&p| self.player_name(p)).map(str::to_string).collect(),
            kills: s.progress.kills.clone(),
        };
        let mut record = record;
        // Under the airframe rule his aircraft lost is one fewer of the friendly side's.
        if self.rules.is_some_and(|r| r.airframe_losses)
            && matches!(
                end,
                SortieEnd::Ejected | SortieEnd::Crashed | SortieEnd::Captured | SortieEnd::Rescued
            )
        {
            let heli = s.aircraft.helicopter();
            let f = self.forces_mut(Side::Blue);
            let pool = if heli { &mut f.helicopters } else { &mut f.fighters };
            *pool = pool.saturating_sub(1);
            let id = if heli { "cl-fx-lost-helicopter" } else { "cl-fx-lost-fighter" };
            record.effects.push(text!(id));
        }
        let verdict = match result {
            SortieResult::Success => "cl-verdict-success",
            SortieResult::Failed => "cl-verdict-failed",
            SortieResult::Pending if raid.is_some() => "cl-verdict-raid",
            SortieResult::Pending if downed.is_some() => "cl-verdict-rescue",
            SortieResult::Pending => "cl-verdict-insertion",
        };
        self.note(text!(
            "cl-sortie-ended",
            title = s.offer.title.clone(),
            end = text!(end.id()),
            verdict = text!(verdict)
        ));
        self.history.push(record.clone());
        ev.extend([CampaignEvent::SortieFinished { player, record }, self.plans_changed()]);
        match end {
            SortieEnd::Ejected => {
                if let Some((x, y)) = down.map(|d| d.0).or(s.progress.last) {
                    self.ejected(player, x, y, down.map(|d| d.1), &mut ev);
                }
            }
            SortieEnd::Rescued => self.extraction_over(player, down, true, &mut ev),
            SortieEnd::Captured => self.extraction_over(player, down, false, &mut ev),
            _ => {}
        }
        ev
    }

    /// A player joins the plan of an offer (None: leaves the plans). The plan's base stands
    /// unless nobody is planning or flying it.
    pub(crate) fn select(
        &mut self,
        player: PlayerId,
        offer: Option<u32>,
        base: ObjectId,
    ) -> Result<Vec<CampaignEvent>, Text> {
        if let Some(offer) = offer {
            if !self.board.iter().any(|o| o.id == offer) {
                return Err(text!("ce-off-board"));
            }
            if self.sortie(player).is_some() {
                return Err(text!("ce-already-flying"));
            }
            // (A plan's base may be a helicopter's: taking the mission checks the aircraft.)
            if !self.player_bases().contains(&base) && !self.farps().contains(&base) {
                return Err(text!("ce-not-friendly-base"));
            }
        }
        for p in &mut self.plans {
            p.crew.retain(|&c| c != player);
        }
        if let Some(offer) = offer {
            match self.plans.iter_mut().find(|p| p.offer == offer) {
                Some(p) => {
                    if p.crew.is_empty() && p.flying.is_empty() && p.base != base {
                        p.base = base;
                        p.route.clear();
                    }
                    p.crew.push(player);
                }
                None => self.plans.push(MissionPlan {
                    offer,
                    base,
                    route: Vec::new(),
                    crew: vec![player],
                    flying: Vec::new(),
                    loadout: None,
                }),
            }
        }
        Ok(vec![self.plans_changed()])
    }

    /// A player on a plan changes its base (which resets the route) and route; not while
    /// anyone flies it.
    pub(crate) fn edit_plan(
        &mut self,
        player: PlayerId,
        offer: u32,
        base: ObjectId,
        route: Vec<RoutePoint>,
    ) -> Result<Vec<CampaignEvent>, Text> {
        if route.len() > ROUTE_POINTS {
            return Err(text!("ce-too-many-points"));
        }
        if !self.player_bases().contains(&base) && !self.farps().contains(&base) {
            return Err(text!("ce-not-friendly-base"));
        }
        let Some(p) = self.plans.iter_mut().find(|p| p.offer == offer) else {
            return Err(text!("ce-off-board"));
        };
        if !p.crew.contains(&player) {
            return Err(text!("ce-not-planning"));
        }
        if !p.flying.is_empty() {
            return Err(text!("ce-route-locked"));
        }
        if p.base != base {
            p.base = base;
            p.route.clear();
        } else {
            p.route = route;
        }
        Ok(vec![self.plans_changed()])
    }

    /// The planner of a plan (the first of its crew) shares his aircraft and stores with the
    /// others on it: their briefings take them over.
    pub(crate) fn share_loadout(
        &mut self,
        player: PlayerId,
        offer: u32,
        aircraft: Aircraft,
        realistic: bool,
        stores: Vec<Option<u8>>,
    ) -> Result<Vec<CampaignEvent>, Text> {
        if stores.len() > MAX_SHARED_STORES {
            return Err(text!("ce-not-plan-lead"));
        }
        let Some(p) = self.plans.iter_mut().find(|p| p.offer == offer) else {
            return Err(text!("ce-off-board"));
        };
        if p.crew.first() != Some(&player) {
            return Err(text!("ce-not-plan-lead"));
        }
        let serial = p.loadout.as_ref().map_or(0, |l| l.serial).wrapping_add(1);
        p.loadout = Some(SharedLoadout {
            aircraft,
            realistic: realistic && aircraft == Aircraft::F117,
            stores,
            serial,
        });
        Ok(vec![self.plans_changed()])
    }

    pub(crate) fn leave_plans(&mut self, player: PlayerId) {
        for p in &mut self.plans {
            p.crew.retain(|&c| c != player);
            p.flying.retain(|&c| c != player);
        }
    }

    /// Drops the plans of offers gone from the board nobody flies. True: some went.
    pub(crate) fn prune_plans(&mut self) -> bool {
        let n = self.plans.len();
        let board = &self.board;
        self.plans.retain(|p| !p.flying.is_empty() || board.iter().any(|o| o.id == p.offer));
        self.plans.len() != n
    }

    pub(crate) fn plans_changed(&self) -> CampaignEvent {
        CampaignEvent::PlansChanged(self.plans.clone())
    }

    /// A report's effect on the sorties being flown.
    pub(crate) fn sortie_report(&mut self, r: &Report) {
        for slot in &mut self.players {
            let Some(s) = slot.sortie.as_mut() else { continue };
            let mine = |by: &Option<PlayerId>| *by == Some(slot.id);
            match (r, &s.offer.objective) {
                (Report::ObjectDestroyed { object, by }, _) if mine(by) => {
                    s.progress.sites_destroyed.push(*object);
                }
                (Report::AaaDestroyed { index, by }, _) if mine(by) => {
                    s.progress.aaa_destroyed.push(*index);
                }
                (Report::Kill { by, line }, _) if *by == slot.id => {
                    if s.progress.kills.len() < KILLS_LISTED {
                        s.progress.kills.push(line.clone());
                    }
                }
                (Report::FlightDestroyed { side: Side::Red, x, y, by, .. }, obj) if mine(by) => {
                    s.progress.air_kills += 1;
                    if let Objective::Cap { x: cx, y: cy } = obj
                        && dist(x - cx, y - cy) < CAP_RADIUS
                    {
                        s.progress.cap_kills += 1;
                        s.progress.on_station += CAP_SECONDS / CAP_KILLS as f64;
                    }
                }
                // A friendly aircraft lost there: the time on station starts again (the kills
                // there stand).
                (
                    Report::FlightDestroyed { side: Side::Blue, x, y, .. },
                    Objective::Cap { x: cx, y: cy },
                ) if dist(x - cx, y - cy) < CAP_RADIUS => {
                    s.progress.losses += 1;
                    s.progress.on_station =
                        s.progress.cap_kills as f64 * CAP_SECONDS / CAP_KILLS as f64;
                }
                (Report::SubSunk { player }, Objective::Asw { .. } | Objective::Barrier { .. })
                    if *player == slot.id =>
                {
                    s.progress.sub_sunk = true;
                }
                (Report::TroopsDropped { player }, Objective::Insertion { .. })
                    if *player == slot.id =>
                {
                    s.progress.dropped = true;
                }
                (Report::RaidBeaten { player }, Objective::FleetDefence { .. })
                    if *player == slot.id =>
                {
                    s.progress.raid_beaten = true;
                }
                (Report::PhotoTaken { player, object }, Objective::Recon { object: o, .. })
                    if *player == slot.id && object == o =>
                {
                    s.progress.photo = true;
                }
                _ => {}
            }
        }
    }

    /// Time on station and the objectives' state, every tick.
    pub(crate) fn track_sorties(&mut self, dt: f64, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        let mut achieved = Vec::new();
        let mut captures = Vec::new();
        let mut boarded = Vec::new();
        for k in 0..self.players.len() {
            let id = self.players[k].id;
            let Some(s) = self.players[k].sortie.as_ref() else { continue };
            let mut p = s.progress.clone();
            let me = view.players.iter().find(|p| p.id == id && p.airborne);
            if let Some(me) = me {
                p.last = Some((me.x, me.y));
            }
            // His paratroopers down in the drop zone: they take the place.
            if p.dropped {
                p.dropped = false;
                let enroute = p
                    .insertion
                    .and_then(|i| self.insertion(i))
                    .is_some_and(|i| i.state == InsertionState::Enroute);
                if enroute {
                    captures.extend(p.insertion);
                }
            }
            // The helicopter landed where it counts: the troops get out, the downed pilot
            // boards; with him aboard, landed at a friendly base he is home.
            let landed = view.players.iter().find(|p| p.id == id && p.landed);
            if p.heli {
                let zone = match s.offer.objective {
                    Objective::Insertion { .. } => p
                        .insertion
                        .and_then(|i| self.insertion(i))
                        .filter(|i| i.state == InsertionState::Enroute)
                        .and_then(|i| self.site(i.target))
                        .map(|t| (t.x, t.y, CAPTURE_RADIUS, UNLOAD_SECONDS)),
                    Objective::Rescue { downed } if !p.aboard => self
                        .downed_pilot(downed)
                        .filter(|d| d.state == DownedState::Waiting)
                        .map(|d| (d.x, d.y, BOARD_RADIUS, BOARD_SECONDS)),
                    _ => None,
                };
                match (zone, landed) {
                    (Some((x, y, r, secs)), Some(me)) if dist(me.x - x, me.y - y) <= r => {
                        p.landed_secs += dt;
                        if p.landed_secs >= secs && p.landed_secs - dt < secs {
                            match s.offer.objective {
                                Objective::Rescue { downed } => {
                                    p.aboard = true;
                                    boarded.push(downed);
                                }
                                _ => captures.extend(p.insertion),
                            }
                        }
                    }
                    _ => p.landed_secs = 0.0,
                }
                // The resupply's load goes down while it hovers low at the unit.
                if let Objective::Resupply { request } = s.offer.objective
                    && !p.delivered
                {
                    let unit = self
                        .supply_request(request)
                        .filter(|r| matches!(r.state, SupplyState::Open { .. }))
                        .map(|r| r.aaa);
                    let over = view.players.iter().find(|q| q.id == id).and_then(|q| q.hover_over);
                    if unit.is_some() && over == unit {
                        p.hover_secs += dt;
                        p.delivered = p.hover_secs >= SUPPLY_HOVER_SECONDS;
                    } else {
                        p.hover_secs = 0.0;
                    }
                }
                if p.aboard
                    && !p.delivered
                    && let Some(me) = landed
                    && self.player_bases().iter().any(|&b| {
                        self.site(b).is_some_and(|s| dist(me.x - s.x, me.y - s.y) <= HOME_RADIUS)
                    })
                {
                    p.delivered = true;
                }
            }
            // On station: over the CAP point, or over the downed pilot.
            let station = match s.offer.objective {
                Objective::Cap { x, y } => Some((x, y, CAP_RADIUS)),
                Objective::Rescue { downed } => self
                    .downed_pilot(downed)
                    .filter(|d| d.state == DownedState::Waiting)
                    .map(|d| (d.x, d.y, RESCUE_RADIUS)),
                _ => None,
            };
            p.here = false;
            if let (Some((x, y, r)), Some(me)) = (station, me)
                && dist(me.x - x, me.y - y) < r
            {
                p.on_station += dt;
                p.here = true;
            }
            if let Some(me) = me
                && self
                    .presence_points(&s.offer.objective, view)
                    .iter()
                    .any(|&(x, y)| dist(me.x - x, me.y - y) < PRESENCE_RADIUS)
            {
                p.near_secs += dt;
                p.here = true;
            }
            self.players[k].sortie.as_mut().expect("checked").progress = p;
        }
        for id in captures {
            if let Some(k) = self.insertions.iter().position(|i| i.id == id) {
                let place = self.insertions[k].place;
                if !self.garrison_holds(place, view) {
                    let name = self.places[place as usize].name.clone();
                    ev.push(CampaignEvent::Message(text!("cl-troops-out", place = name)));
                }
                self.capture(k, view, ev);
            }
        }
        for downed in boarded {
            if let Some(d) = self.downed.iter_mut().find(|d| d.id == downed) {
                d.state = DownedState::Aboard;
                let text = text!("cl-aboard", pilot = d.name.as_str());
                self.note(text.clone());
                ev.push(CampaignEvent::Message(text));
            }
        }
        for k in 0..self.players.len() {
            let id = self.players[k].id;
            let Some(s) = self.players[k].sortie.as_ref() else { continue };
            if !s.progress.achieved && self.objective_met(&s.offer.objective, &s.progress) {
                achieved.push((id, s.offer.title.clone(), s.offer.objective.clone()));
                let p = &mut self.players[k].sortie.as_mut().expect("checked").progress;
                p.achieved = true;
                p.achieved_at = Some(self.clock);
            }
        }
        for (player, title, objective) in achieved {
            if let Objective::Recon { place, .. } = objective {
                self.gain_intel(place, ev);
            }
            if let Objective::Rescue { downed } = objective {
                self.rescued(downed, ev);
            }
            if let Objective::Resupply { request } = objective {
                self.resupplied(request, Some(player), ev);
            }
            self.note(text!("cl-objective", title = title.clone()));
            ev.push(CampaignEvent::ObjectiveAchieved { player, title });
            self.package(player, ev);
        }
    }

    pub(crate) fn objective_met(&self, o: &Objective, p: &Progress) -> bool {
        let share = |total: usize, done: usize| {
            total > 0 && done as f32 >= (total as f32 * SUPPRESS_SHARE).ceil()
        };
        match o {
            Objective::Recon { .. } => p.photo,
            Objective::Sead { sites, .. } => {
                let done =
                    sites.iter().filter(|&&s| !self.site(s).is_some_and(Site::alive)).count();
                share(sites.len(), done)
            }
            Objective::Cas { aaa, .. }
            | Objective::Battery { aaa, .. }
            | Objective::Armour { aaa, .. } => {
                share(aaa.len(), aaa.iter().filter(|a| p.aaa_destroyed.contains(a)).count())
            }
            // Or the column took the place with him there.
            Objective::Support { aaa, place, .. } => {
                share(aaa.len(), aaa.iter().filter(|a| p.aaa_destroyed.contains(a)).count())
                    || p.present() && self.places[*place as usize].owner == Side::Blue
            }
            Objective::Strike { airfield, .. } => !self.site(*airfield).is_some_and(Site::alive),
            Objective::AntiShip { ship } => !self.site(*ship).is_some_and(Site::alive),
            Objective::Asw { .. } | Objective::Barrier { .. } => p.sub_sunk,
            Objective::FleetDefence { .. } => p.raid_beaten,
            Objective::Cap { .. } => p.on_station >= CAP_SECONDS,
            Objective::Escort { insertion } => {
                p.present()
                    && self
                        .insertion(*insertion)
                        .is_some_and(|i| i.state == InsertionState::Captured)
            }
            Objective::Insertion { .. } => p
                .insertion
                .and_then(|i| self.insertion(i))
                .is_some_and(|i| i.state == InsertionState::Captured),
            Objective::Intercept { insertion } => {
                p.present()
                    && self.insertion(*insertion).is_some_and(|i| i.state == InsertionState::Failed)
            }
            Objective::Defend { raid } => {
                p.present() && self.raid(*raid).is_some_and(|r| r.state == RaidState::Repelled)
            }
            Objective::Interdict { object, .. } => !self.site(*object).is_some_and(Site::alive),
            Objective::Facility { facility, .. } => {
                !self.facility(*facility).is_some_and(crate::Facility::alive)
            }
            Objective::Awacs { tag } => self.awacs_down.contains(tag),
            Objective::Cargo { tag } => self.cargo_lost.contains(tag),
            Objective::Rescue { .. } if p.heli => p.delivered,
            Objective::Resupply { .. }
            | Objective::Logistics { .. }
            | Objective::Airlift { .. } => p.delivered,
            Objective::Rescue { downed } => {
                p.on_station >= RESCUE_SECONDS
                    || p.present()
                        && self
                            .downed_pilot(*downed)
                            .is_some_and(|d| d.state == DownedState::Rescued)
            }
        }
    }

    /// Where the pilot has to be for an objective that depends on others (helicopters, raiders,
    /// a downed pilot) while it goes on; empty when it does not, or is over.
    fn presence_points(&self, o: &Objective, view: &WorldView) -> Vec<(i32, i32)> {
        let flying = |tags: &[u32]| -> Vec<(i32, i32)> {
            view.flights.iter().filter(|f| tags.contains(&f.tag)).map(|f| (f.x, f.y)).collect()
        };
        let at = |k: ObjectId| self.site(k).map(|s| (s.x, s.y));
        match *o {
            Objective::Escort { insertion } | Objective::Intercept { insertion } => {
                let Some(i) = self.insertion(insertion).filter(|i| {
                    matches!(i.state, InsertionState::Pending { .. } | InsertionState::Enroute)
                }) else {
                    return Vec::new();
                };
                let mut v = flying(&i.helicopters);
                v.extend(at(i.target));
                if matches!(o, Objective::Intercept { .. }) {
                    v.push(self.intercept_point(i));
                } else {
                    v.extend(at(i.from));
                }
                v
            }
            Objective::Defend { raid } => {
                let Some(r) = self.raid(raid).filter(|r| r.open()) else { return Vec::new() };
                let mut v = flying(&r.aircraft);
                v.extend(self.raid_point(r));
                v
            }
            Objective::Rescue { downed } => self
                .downed_pilot(downed)
                .filter(|d| d.state == DownedState::Waiting)
                .map(|d| vec![(d.x, d.y)])
                .unwrap_or_default(),
            Objective::Cargo { tag } => {
                let Some(r) = self.cargo_run(tag) else { return Vec::new() };
                let mut v = flying(&[tag]);
                v.push(self.cargo_point(r));
                v
            }
            _ => Vec::new(),
        }
    }

    /// An insertion is over (captured, failed or called off): settles the escorts and
    /// intercepts against it that already ended their sortie.
    pub(crate) fn settle_insertion(&mut self, insertion: u32, state: InsertionState) {
        for r in &mut self.history {
            if r.insertion == Some(insertion) && r.result == SortieResult::Pending {
                let won = match r.kind {
                    MissionKind::Intercept => state == InsertionState::Failed,
                    _ => state == InsertionState::Captured,
                };
                settle(r, won);
            }
        }
    }

    /// A raid is over: settles the airfield defences against it that already ended.
    pub(crate) fn settle_raid(&mut self, raid: u32, repelled: bool) {
        for r in &mut self.history {
            if r.raid == Some(raid) {
                settle(r, repelled);
            }
        }
    }

    /// Recon intelligence on a place: its cities, airfields and defences.
    pub(crate) fn gain_intel(&mut self, place: PlaceId, ev: &mut Vec<CampaignEvent>) {
        let until = self.clock + INTEL_SECONDS;
        let Some(p) = self.places.get_mut(place as usize) else { return };
        p.intel_until = Some(until);
        let objects: Vec<ObjectId> = p.members.iter().chain(&p.defences).copied().collect();
        let name = p.name.clone();
        for &o in &objects {
            if let Some(s) = self.site_mut(o) {
                s.spotted = true;
            }
        }
        self.note(text!("cl-recon", place = name));
        ev.push(CampaignEvent::IntelGained { place, objects });
    }
}
