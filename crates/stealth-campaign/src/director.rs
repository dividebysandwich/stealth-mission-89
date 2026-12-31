//! The campaign's own decisions: the mission board, insertions, enemy patrols, raids and
//! offensives, repairs, intelligence going stale and the end of the war. Insertions are
//! written for a side: the enemy takes the friendly places the way the friendly side takes
//! its own.

use crate::state::*;
use crate::tuning::*;
use crate::{CampaignEvent, Convoy, ConvoyUnit, Report, WING_TAG, WorldView};
use stealth_i18n::{Text, text};

/// The narrow seas a submarine slips out of past a line between two friendly bases, the ASW
/// hunt of a theater without a carrier (the single missions' too).
use stealth_mission::asw::BARRIERS as ASW_BARRIERS;

impl CampaignState {
    /// A player's wingman (campaign tag `WING_TAG` + his id + its slot × 0x100) shot down:
    /// under the airframe rule one aircraft fewer of the friendly side's.
    fn wingman_lost(&mut self, tag: u32, ev: &mut Vec<CampaignEvent>) {
        if !(WING_TAG..WING_TAG + 0x400).contains(&tag) {
            return;
        }
        let player = PlayerId(((tag - WING_TAG) & 0xFF) as u8);
        let heli = self.sortie(player).is_some_and(|s| s.aircraft.helicopter());
        if self.rules.is_some_and(|r| r.airframe_losses) {
            let f = self.forces_mut(Side::Blue);
            let pool = if heli { &mut f.helicopters } else { &mut f.fighters };
            *pool = pool.saturating_sub(1);
        }
        let name = self.player_name(player).map(str::to_string).unwrap_or_default();
        ev.push(CampaignEvent::Message(text!("cl-wingman-lost", player = name)));
    }

    pub(crate) fn report(&mut self, r: &Report, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        self.sortie_report(r);
        self.console_report(r);
        self.ai_mission_report(r, ev);
        self.supply_report(r, ev);
        self.cargo_report(r, ev);
        self.cargo_plane_report(r, ev);
        self.road_report(r, ev);
        match *r {
            // A player flying a cargo run at its base: the load is delivered.
            Report::PlayerLanded { player, base } => {
                if self.airlift_landed(player, base, ev)
                    && let Some(s) = self.slot_mut(player).sortie.as_mut()
                {
                    s.progress.delivered = true;
                }
            }
            Report::ObjectDestroyed { object, by } => {
                let now = self.clock;
                self.raid_hit(object, ev);
                self.site_struck(object, by);
                if self.site(object).is_some_and(Site::alive)
                    && let Some(owner) = self.owner(object)
                {
                    self.log_war(owner.enemy(), 1);
                }
                // A city's stores and factories go with it.
                if let Some(s) = self.site(object).filter(|s| s.alive() && s.kind == SiteKind::City)
                    && let Some(side) = self.owner(s.object).filter(|&o| o != Side::Neutral)
                {
                    self.lose(side, CITY_LOSS);
                }
                // Its place is under attack: the owner's patrols guard it for a while.
                if let Some(p) = self.site(object).filter(|s| s.alive()).and_then(|s| s.place) {
                    self.places[p as usize].struck_at = Some(now);
                }
                if let Some(s) = self.site_mut(object).filter(|s| s.alive()) {
                    s.destroyed_at = Some(now);
                    s.repair_from = None;
                    s.damage = 0.0;
                    // Destroyed again soon after its repair: slower to repair each time.
                    if s.repaired_at.is_some_and(|t| now - t > REPAIR_MEMORY) {
                        s.hits = 0;
                    }
                    s.hits = s.hits.saturating_add(1);
                    let place = s.name.as_str();
                    let text = match s.kind {
                        SiteKind::Airfield => Some(text!("cl-airfield-destroyed", place = place)),
                        SiteKind::Sam => Some(text!("cl-sam-destroyed", place = place)),
                        SiteKind::Ship => Some(text!("cl-ship-sunk")),
                        _ => None,
                    };
                    if let Some(t) = text {
                        self.note(t);
                    }
                    // Its offers go from the board at once.
                    self.board_at = f64::MIN;
                }
            }
            Report::RunwayHit { object, weapon, closing, craters, mines, by } => {
                self.runway_hit(object, weapon, closing, (craters, mines), by)
            }
            Report::PilotDown { player, x, y } => self.pilot_down(player, x, y, ev),
            Report::SiteSpotted { object } => {
                if let Some(s) = self.site_mut(object).filter(|s| s.alive()) {
                    s.spotted = true;
                }
            }
            Report::AaaDestroyed { index, by } => {
                if let Some(f) = view.units.get(index as usize).and_then(|u| u.facility) {
                    self.facility_destroyed(f, by, ev);
                    return;
                }
                self.sead_hit(index, by.is_none(), ev);
                self.gun_lost(index, view);
            }
            Report::SamKill { aaa, side } => self.sam_kill(aaa, side, view, ev),
            Report::LauncherPlaced { .. }
            | Report::LauncherArrived { .. }
            | Report::LauncherLost { .. }
            | Report::MissilesAway { .. }
            | Report::MissileImpact { .. } => self.missile_report(r, ev),
            Report::FlightDestroyed { tag, .. } if tag != 0 => {
                self.missile_report(r, ev);
                self.wingman_lost(tag, ev);
                self.patrols.retain(|p| p.0 != tag);
                self.cap_report(tag, true);
                self.raider_gone(tag, ev);
                self.awacs_gone(tag, true, ev);
                let Some(k) = self.insertions.iter().position(|i| i.helicopters.contains(&tag))
                else {
                    return;
                };
                let name = self.places[self.insertions[k].place as usize].name.clone();
                let ins = &mut self.insertions[k];
                let h = ins.helicopters.iter().position(|&t| t == tag).expect("contains");
                ins.alive[h] = false;
                let left = ins.alive.iter().filter(|&&a| a).count();
                let side = ins.side;
                // A player's helicopter carries on alone.
                if ins.state == InsertionState::Enroute && left == 0 && ins.pilots.is_empty() {
                    self.insertion_failed(k, "cl-why-all-lost", ev);
                } else if ins.state == InsertionState::Enroute {
                    let id = if side == Side::Blue { "cl-heli-lost" } else { "cl-enemy-heli-down" };
                    ev.push(CampaignEvent::Message(text!(id, left = left, place = name)));
                }
            }
            Report::FlightLanded { tag, x, y } if tag != 0 => {
                self.airframe_home(tag);
                self.patrols.retain(|p| p.0 != tag);
                self.cap_report(tag, false);
                self.raider_gone(tag, ev);
                self.awacs_gone(tag, false, ev);
                if self.outcome.is_some() {
                    return;
                }
                let Some(k) = self.insertions.iter().position(|i| {
                    i.state == InsertionState::Enroute && i.helicopters.contains(&tag)
                }) else {
                    return;
                };
                let target = self.insertions[k].target;
                let Some(t) = self.site(target) else { return };
                if dist(t.x - x, t.y - y) <= CAPTURE_RADIUS {
                    self.capture(k, view, ev);
                    return;
                }
                // Down somewhere else: that one takes nobody there.
                let ins = &mut self.insertions[k];
                let h = ins.helicopters.iter().position(|&t| t == tag).expect("contains");
                ins.alive[h] = false;
                if ins.alive.iter().all(|a| !a) && ins.pilots.is_empty() {
                    self.insertion_failed(k, "cl-why-landed-short", ev);
                }
            }
            _ => {}
        }
    }

    /// Insertion `k` in the air failed (`why`: message id, for the friendly side's log).
    pub(crate) fn insertion_failed(&mut self, k: usize, why: &str, ev: &mut Vec<CampaignEvent>) {
        let ins = &mut self.insertions[k];
        ins.state = InsertionState::Failed;
        let (id, place, side) = (ins.id, ins.place, ins.side);
        let name = self.places[place as usize].name.clone();
        self.settle_insertion(id, InsertionState::Failed);
        ev.push(CampaignEvent::InsertionFailed { id, place });
        if side == Side::Blue {
            self.note(text!("cl-insertion-failed-why", place = name.as_str(), why = text!(why)));
            ev.push(CampaignEvent::Message(text!("cl-insertion-failed", place = name)));
        } else {
            let text = text!("cl-enemy-insertion-stopped", place = name);
            self.note(text.clone());
            ev.push(CampaignEvent::Message(text!("cl-exclaim", text = text)));
        }
    }

    /// Insertion `k` landed: its place changes hands.
    /// Insertion `k`'s troops are down at its place: they take it, unless its garrison still
    /// holds it (its guns and armour must be destroyed first, as for a column).
    pub(crate) fn capture(&mut self, k: usize, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        let place = self.insertions[k].place;
        if self.garrison_holds(place, view) {
            self.insertion_failed(k, "cl-why-garrison", ev);
            return;
        }
        let id = self.insertions[k].id;
        self.insertions[k].state = InsertionState::Captured;
        let side = self.insertions[k].side;
        self.settle_insertion(id, InsertionState::Captured);
        self.capture_place(place, side, ev);
    }

    /// Place `place` still has a garrison of its owner's: a gun, a MANPADS team or a vehicle
    /// alive within `GARRISON_RADIUS` of it (not a column driving through).
    pub(crate) fn garrison_holds(&self, place: PlaceId, view: &WorldView) -> bool {
        let p = &self.places[place as usize];
        let moving: Vec<u32> = self.convoys.iter().filter(|c| c.active()).map(|c| c.id).collect();
        view.units.iter().any(|u| {
            u.alive
                && u.side == p.owner
                && u.facility.is_none()
                && !moving.contains(&u.convoy)
                && dist(u.x - p.x, u.y - p.y) <= GARRISON_RADIUS
        })
    }

    /// A place changes hands (an insertion landed, or a convoy took it).
    pub(crate) fn capture_place(
        &mut self,
        place: PlaceId,
        side: Side,
        ev: &mut Vec<CampaignEvent>,
    ) {
        self.patriots_lost.retain(|&k| k != place);
        self.patriot_repairs.retain(|r| r.0 != place);
        self.log_war(side, MOMENTUM_CAPTURE);
        let facilities = self.facility_sides();
        let now = self.clock;
        let p = &mut self.places[place as usize];
        p.owner = side;
        p.captured_at = Some(now);
        p.intel_until = None;
        p.red_intel_until = None;
        // The new owner's guns at full strength; its armour out of its reserve (what that has
        // not, it replaces later).
        p.guns_lost = 0;
        p.guns_repair_at = None;
        p.armour_lost = 0;
        p.armour_repair_at = None;
        if self.armour_on() {
            let have = self.armour_reserve(side).min(GARRISON_ARMOUR as u32);
            self.take_armour(side, have);
            let p = &mut self.places[place as usize];
            p.armour_lost = GARRISON_ARMOUR - have as u8;
            p.armour_repair_at = (p.armour_lost > 0).then_some(now + REPAIR_ARMOUR);
        }
        let p = &mut self.places[place as usize];
        let airfield = p.airfield.is_some();
        let members = p.members.clone();
        let mut removed = std::mem::take(&mut p.defences);
        let name = p.name.clone();
        for &o in &members {
            if let Some(s) = self.site_mut(o) {
                s.destroyed_at = None;
                s.repair_from = None;
                s.damage = 0.0;
            }
        }
        for &o in &removed {
            if let Some(s) = self.site_mut(o) {
                s.removed = true;
            }
        }
        removed.extend(self.overrun_sites());
        // Other insertions against it are called off.
        let off: Vec<u32> = self
            .insertions
            .iter_mut()
            .filter(|i| i.place == place && matches!(i.state, InsertionState::Pending { .. }))
            .map(|i| {
                i.state = InsertionState::CalledOff;
                i.id
            })
            .collect();
        for i in off {
            self.settle_insertion(i, InsertionState::CalledOff);
        }
        // Aircraft left on a taken airfield.
        if airfield {
            self.aircraft_back(side, CAPTURED_FIGHTERS, CAPTURED_HELICOPTERS);
        }
        let text = text!(if side == Side::Blue { "cl-captured" } else { "cl-lost" }, place = name);
        self.note(text.clone());
        ev.push(CampaignEvent::Message(text!("cl-exclaim", text = text)));
        ev.push(CampaignEvent::PlaceCaptured { place, side, members, removed });
        self.facilities_captured(&facilities, ev);
    }

    /// The lone SAM sites (out of `SITE_ASSOCIATION` of every place, so no place's defences)
    /// whose nearest place the other side took: they stood on its ground and are gone with it,
    /// as its own defences are (else their side's repair crews rebuilt them there for ever).
    /// Marked removed; returns them.
    pub fn overrun_sites(&mut self) -> Vec<ObjectId> {
        let overrun: Vec<usize> = (0..self.sites.len())
            .filter(|&k| {
                let s = &self.sites[k];
                if s.kind != SiteKind::Sam || s.place.is_some() || s.removed {
                    return false;
                }
                self.places.iter().min_by_key(|p| dist(p.x - s.x, p.y - s.y)).is_some_and(|p| {
                    p.captured_at.is_some() && p.owner != s.side && p.owner != Side::Neutral
                })
            })
            .collect();
        overrun
            .into_iter()
            .map(|k| {
                let s = &mut self.sites[k];
                s.removed = true;
                s.repair_from = None;
                s.object
            })
            .collect()
    }

    /// The friendly side's insertion (a player's order, or the campaign's own).
    pub(crate) fn order_insertion(
        &mut self,
        by: Option<PlayerId>,
        place: PlaceId,
    ) -> Result<Vec<CampaignEvent>, Text> {
        self.order_insertion_for(Side::Blue, by, place)
    }

    pub(crate) fn order_insertion_for(
        &mut self,
        side: Side,
        by: Option<PlayerId>,
        place: PlaceId,
    ) -> Result<Vec<CampaignEvent>, Text> {
        let Some(p) = self.places.get(place as usize) else { return Err(text!("ce-no-place")) };
        if p.owner != side.enemy() {
            return Err(text!("ce-not-enemy", place = p.name.as_str()));
        }
        // The players order what the board offers: the places on the front.
        if by.is_some() && !self.front(side).contains(&place) {
            return Err(text!("ce-not-front", place = p.name.as_str()));
        }
        if self.active_insertion(place) {
            return Err(text!("ce-insertion-under-way", place = p.name.as_str()));
        }
        let target =
            p.airfield.or(p.members.first().copied()).ok_or_else(|| text!("ce-nothing-to-land"))?;
        let (x, y, name) = (p.x, p.y, p.name.clone());
        let from = self
            .insertion_base(side, x, y)
            .ok_or_else(|| text!("ce-no-base-in-range", place = name.as_str()))?;
        // The campaign's own orders need the helicopters and pay for the operation.
        if by.is_none() {
            if (self.forces(side).helicopters as usize) < INSERTION_HELOS {
                return Err(text!("ce-no-helicopters"));
            }
            if !self.pay(side, INSERTION_COST, Spend::Operations) {
                return Err(text!("ce-no-materiel"));
            }
        }
        let id = self.id();
        let lead = if side == Side::Blue { INSERTION_LEAD } else { ENEMY_INSERTION_LEAD };
        // (Slower to get going from a base without power.)
        let lead = lead * self.power_slow_at(from);
        self.insertions.push(Insertion {
            id,
            side,
            place,
            from,
            target,
            helicopters: Vec::new(),
            alive: Vec::new(),
            state: InsertionState::Pending { launch_at: self.clock + lead },
            scrambled: false,
            ordered_by: by,
            enroute_at: None,
            pilots: Vec::new(),
        });
        let base = self.site(from).map(|s| s.name.clone()).unwrap_or_default();
        let mins = (lead / 60.0).round() as i64;
        let id = match (side, by) {
            (Side::Blue, Some(_)) => "cl-insertion-ordered",
            (Side::Blue, None) => "cl-insertion-command",
            _ => "cl-enemy-insertion-intel",
        };
        let text = text!(id, place = name, base = base, mins = mins);
        self.note(text.clone());
        self.board_at = f64::MIN;
        Ok(vec![CampaignEvent::Message(text)])
    }

    /// A player flies an insertion at `place` in his helicopter from `base`: he joins the one
    /// under way there, else leads a new one, his wingmen lifting off with him. Returns its id.
    pub(crate) fn fly_insertion(
        &mut self,
        player: PlayerId,
        place: PlaceId,
        base: ObjectId,
    ) -> Result<(u32, Vec<CampaignEvent>), Text> {
        if let Some(i) = self.insertions.iter_mut().find(|i| {
            i.place == place
                && i.side == Side::Blue
                && matches!(i.state, InsertionState::Pending { .. } | InsertionState::Enroute)
        }) {
            i.pilots.push(player);
            return Ok((i.id, Vec::new()));
        }
        let Some(p) = self.places.get(place as usize) else { return Err(text!("ce-no-place")) };
        if p.owner != Side::Red {
            return Err(text!("ce-not-enemy", place = p.name.as_str()));
        }
        let target =
            p.airfield.or(p.members.first().copied()).ok_or_else(|| text!("ce-nothing-to-land"))?;
        let name = p.name.clone();
        let id = self.id();
        self.insertions.push(Insertion {
            id,
            side: Side::Blue,
            place,
            from: base,
            target,
            helicopters: Vec::new(),
            alive: Vec::new(),
            state: InsertionState::Pending { launch_at: self.clock },
            scrambled: false,
            ordered_by: Some(player),
            enroute_at: None,
            pilots: vec![player],
        });
        let text = text!("cl-insertion-leads", place = name, who = self.who(player));
        self.note(text.clone());
        self.board_at = f64::MIN;
        Ok((id, vec![CampaignEvent::Message(text)]))
    }

    /// A player's sortie on insertion `id` ended: it goes on with the helicopters left, fails
    /// without any.
    pub(crate) fn left_insertion(
        &mut self,
        player: PlayerId,
        id: u32,
        ev: &mut Vec<CampaignEvent>,
    ) {
        let Some(k) = self.insertions.iter().position(|i| i.id == id) else { return };
        let ins = &mut self.insertions[k];
        ins.pilots.retain(|&p| p != player);
        if ins.pilots.is_empty() && ins.alive.iter().all(|a| !a) {
            match ins.state {
                InsertionState::Enroute => self.insertion_failed(k, "cl-why-lost", ev),
                InsertionState::Pending { .. } => {
                    ins.state = InsertionState::CalledOff;
                    self.settle_insertion(id, InsertionState::CalledOff);
                }
                _ => {}
            }
        }
    }

    fn active_insertion(&self, place: PlaceId) -> bool {
        self.insertions.iter().any(|i| {
            i.place == place
                && matches!(i.state, InsertionState::Pending { .. } | InsertionState::Enroute)
        })
    }

    /// The side's helicopter bases: its bases, and the friendly side's forward arming and
    /// refuelling points.
    fn heli_bases(&self, side: Side) -> Vec<ObjectId> {
        let mut v = self.bases(side);
        if side == Side::Blue {
            v.extend(self.farps());
        }
        v
    }

    /// The side's helicopter base nearest to a point within helicopter range.
    fn insertion_base(&self, side: Side, x: i32, y: i32) -> Option<ObjectId> {
        let near = |b: &ObjectId| self.site(*b).map_or(i32::MAX, |s| dist(s.x - x, s.y - y));
        let b = self.heli_bases(side).into_iter().min_by_key(near)?;
        (near(&b) <= INSERTION_RANGE).then_some(b)
    }

    pub(crate) fn run_insertions(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        for k in 0..self.insertions.len() {
            let ins = &self.insertions[k];
            let place = &self.places[ins.place as usize];
            let side = ins.side;
            match ins.state {
                InsertionState::Pending { .. } if place.owner != side.enemy() => {
                    let id = ins.id;
                    self.insertions[k].state = InsertionState::CalledOff;
                    self.settle_insertion(id, InsertionState::CalledOff);
                }
                InsertionState::Pending { launch_at } if self.clock >= launch_at => {
                    // The base may have been lost meanwhile: fly from the nearest one.
                    let from = if self.heli_bases(side).contains(&ins.from) {
                        Some(ins.from)
                    } else {
                        self.insertion_base(side, place.x, place.y)
                    };
                    let Some(from) = from else {
                        self.insertion_called_off(k, ev);
                        continue;
                    };
                    // From the side's helicopters; a player's order always gets the reserve. A
                    // player flying it leads the rest (alone, if there are none).
                    let left = self.forces(side).helicopters as usize;
                    let flown = !ins.pilots.is_empty();
                    let mut n = left.min(INSERTION_HELOS - flown as usize);
                    if ins.ordered_by.is_some() && !flown {
                        n = n.max(RESERVE_HELICOPTERS);
                    }
                    if n == 0 && !flown {
                        self.insertion_called_off(k, ev);
                        continue;
                    }
                    let f = self.forces_mut(side);
                    f.helicopters = f.helicopters.saturating_sub(n as u32);
                    let tags: Vec<u32> = (0..n).map(|_| self.id()).collect();
                    let name = self.places[self.insertions[k].place as usize].name.clone();
                    let ins = &mut self.insertions[k];
                    ins.from = from;
                    ins.helicopters = tags.clone();
                    ins.alive = vec![true; tags.len()];
                    ins.state = InsertionState::Enroute;
                    ins.enroute_at = Some(self.clock);
                    let (id, target) = (ins.id, ins.target);
                    let (note, news) = if side == Side::Blue {
                        ("cl-helis-on-way", "cl-helis-lift-off")
                    } else {
                        ("cl-enemy-helis-on-way", "cl-enemy-helis-inbound")
                    };
                    self.note(text!(note, place = name.as_str()));
                    ev.push(CampaignEvent::Message(text!(news, place = name)));
                    ev.push(CampaignEvent::InsertionLaunched { id, side, from, target, tags });
                }
                // Still not there long after: called home.
                InsertionState::Enroute
                    if ins.enroute_at.is_some_and(|t| self.clock - t > INSERTION_TIMEOUT) =>
                {
                    let tags: Vec<u32> = ins
                        .helicopters
                        .iter()
                        .zip(&ins.alive)
                        .filter(|(_, a)| **a)
                        .map(|(&t, _)| t)
                        .collect();
                    ev.extend(tags.into_iter().map(|tag| CampaignEvent::Recall { tag }));
                    self.insertion_failed(k, "cl-why-turned-back", ev);
                }
                // Friendly airfields scramble their CAP at the enemy's helicopters on their own
                // (`friendly_cap`).
                InsertionState::Enroute if !ins.scrambled && side == Side::Blue => {
                    // The enemy sends fighters when the helicopters come near one of its bases.
                    let helos: Vec<(i32, i32)> = view
                        .flights
                        .iter()
                        .filter(|f| ins.helicopters.contains(&f.tag))
                        .map(|f| (f.x, f.y))
                        .collect();
                    let near = helos.iter().find_map(|&(x, y)| {
                        let b = self.nearest_base(Side::Red, x, y)?;
                        let s = self.site(b)?;
                        (dist(s.x - x, s.y - y) < SCRAMBLE_RANGE).then_some((b, x, y))
                    });
                    // A player escorting it keeps the enemy's fighters on the ground.
                    if near.is_some()
                        && let Some(p) = self.escort_with(ins.id)
                    {
                        let place = self.places[ins.place as usize].name.clone();
                        self.insertions[k].scrambled = true;
                        self.effect(p, text!("cl-fx-escort", place = place));
                        continue;
                    }
                    if let Some((from, x, y)) = near
                        && self.scramble_ready(from)
                        && self.forces(Side::Red).fighters > 0
                        && self.pay(Side::Red, SORTIE_COST, Spend::Operations)
                    {
                        self.insertions[k].scrambled = true;
                        self.take_fighters(Side::Red, 1);
                        let tag = self.id();
                        self.patrols.push((tag, Side::Red, self.clock));
                        let task = FighterTask::Patrol;
                        let side = Side::Red;
                        ev.push(CampaignEvent::LaunchFighters {
                            tag,
                            side,
                            from,
                            x,
                            y,
                            task,
                            escort: None,
                        });
                        ev.push(CampaignEvent::Message(text!("cl-fighters-scrambled")));
                    }
                }
                _ => {}
            }
        }
    }

    /// Insertion `k` cannot lift off (no base in reach, no helicopters left): it is not flown,
    /// and nobody stopped it.
    fn insertion_called_off(&mut self, k: usize, ev: &mut Vec<CampaignEvent>) {
        let ins = &mut self.insertions[k];
        ins.state = InsertionState::CalledOff;
        let (id, place, side) = (ins.id, ins.place, ins.side);
        self.settle_insertion(id, InsertionState::CalledOff);
        let name = self.places[place as usize].name.clone();
        let id = if side == Side::Blue {
            "cl-insertion-called-off"
        } else {
            "cl-enemy-insertion-called-off"
        };
        let text = text!(id, place = name);
        self.note(text.clone());
        self.board_at = f64::MIN;
        ev.push(CampaignEvent::Message(text));
    }

    /// Where an interceptor meets an enemy insertion: half way along the helicopters' track.
    pub fn intercept_point(&self, ins: &Insertion) -> (i32, i32) {
        match (self.site(ins.from), self.site(ins.target)) {
            (Some(a), Some(b)) => ((a.x + b.x) / 2, (a.y + b.y) / 2),
            _ => {
                let p = &self.places[ins.place as usize];
                (p.x, p.y)
            }
        }
    }

    /// An insertion's timing for the briefings: when the helicopters lift off, or when they
    /// are due at their goal.
    pub fn insertion_status(&self, id: u32) -> Option<Text> {
        let ins = self.insertion(id)?;
        let (from, to) = (self.site(ins.from)?, self.site(ins.target)?);
        let flight = dist(from.x - to.x, from.y - to.y) as f64 / HELO_SPEED;
        let mins = |s: f64| (s.max(0.0) / 60.0).ceil() as i64;
        let to_name = self.places[ins.place as usize].name.as_str();
        match ins.state {
            InsertionState::Pending { launch_at } => Some(text!(
                "cl-status-pending",
                base = from.name.as_str(),
                mins = mins(launch_at - self.clock),
                flight = mins(flight),
                place = to_name
            )),
            InsertionState::Enroute => {
                let left = ins.enroute_at.map_or(flight, |t| flight - (self.clock - t));
                Some(text!(
                    "cl-status-enroute",
                    base = from.name.as_str(),
                    place = to_name,
                    mins = mins(left)
                ))
            }
            _ => None,
        }
    }

    /// The repair crews a side has: more with more intact cities.
    pub fn repair_crews(&self, side: Side) -> usize {
        let (_, cities) = self.producers(side);
        (REPAIR_CREWS + cities / REPAIR_CITIES_PER_CREW).min(REPAIR_CREWS_MAX)
    }

    /// Free repair crews go to work on the destroyed sites nearest the front.
    fn assign_repair_crews(&mut self) {
        let now = self.clock;
        let waiting = |s: &Site| s.destroyed_at.is_some() && !s.removed && s.repair_from.is_none();
        if !self.sites.iter().any(waiting) {
            return;
        }
        let owner = |s: &Site| match (s.kind, s.place) {
            (SiteKind::City | SiteKind::Airfield | SiteKind::Farp, Some(p)) => {
                self.places[p as usize].owner
            }
            _ => s.side,
        };
        let owners: Vec<Side> = self.sites.iter().map(owner).collect();
        for side in [Side::Blue, Side::Red, Side::Neutral] {
            let mine: Vec<usize> = (0..self.sites.len()).filter(|&k| owners[k] == side).collect();
            let busy = mine
                .iter()
                .filter(|&&k| {
                    let s = &self.sites[k];
                    s.repair_from.is_some() && s.destroyed_at.is_some() && !s.removed
                })
                .count();
            let crews = if side == Side::Neutral { usize::MAX } else { self.repair_crews(side) };
            let free = crews.saturating_sub(busy);
            if free == 0 {
                continue;
            }
            let enemy: Vec<(i32, i32)> = self
                .places
                .iter()
                .filter(|p| p.owner != side && p.owner != Side::Neutral)
                .map(|p| (p.x, p.y))
                .collect();
            let mut todo: Vec<(usize, i32)> = mine
                .into_iter()
                .filter(|&k| waiting(&self.sites[k]))
                .map(|k| {
                    let s = &self.sites[k];
                    let d = enemy.iter().map(|&(x, y)| dist(x - s.x, y - s.y)).min();
                    (k, d.unwrap_or(i32::MAX))
                })
                .collect();
            todo.sort_by_key(|t| (t.1, t.0));
            for (k, _) in todo.into_iter().take(free) {
                self.sites[k].repair_from = Some(now);
            }
        }
    }

    pub(crate) fn repairs(&mut self, ev: &mut Vec<CampaignEvent>) {
        let now = self.clock;
        // Done, and paid for by the owner (the neutrals' are free).
        let due: Vec<(usize, SiteKind)> = self
            .sites
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.removed && s.destroyed_at.is_some())
            .filter(|(_, s)| {
                let time = s.repair_time() * self.power_slow_at(s.object);
                s.repair_from.is_some_and(|at| now - at >= time)
            })
            .map(|(k, s)| (k, s.kind))
            .collect();
        let mut done = Vec::new();
        for (k, kind) in due {
            let cost = match kind {
                SiteKind::Airfield => REPAIR_COST_AIRFIELD * self.sites[k].runway_damage(),
                SiteKind::Sam => REPAIR_COST_SAM,
                SiteKind::City | SiteKind::Farp => REPAIR_COST_CITY,
                SiteKind::Ship | SiteKind::Carrier => REPAIR_COST_SHIP,
            };
            let side = self.owner(self.sites[k].object).unwrap_or(Side::Neutral);
            if side != Side::Neutral && !self.pay(side, cost, Spend::Repairs) {
                continue;
            }
            let s = &mut self.sites[k];
            s.destroyed_at = None;
            s.repair_from = None;
            s.damage = 0.0;
            s.repaired_at = Some(now);
            done.push((s.object, s.kind, s.name.clone()));
        }
        // The crews done (and new ruins) go on to the next.
        self.assign_repair_crews();
        for (object, kind, name) in done {
            if matches!(kind, SiteKind::Airfield | SiteKind::Sam) {
                let id =
                    if kind == SiteKind::Sam { "cl-sam-repaired" } else { "cl-airfield-repaired" };
                self.note(text!(id, place = name));
            }
            ev.push(CampaignEvent::Repaired { object });
        }
        self.repair_patriots(ev);
        let relief: Vec<f64> = self.places.iter().map(|p| self.repair_relief(p.owner)).collect();
        for k in 0..self.places.len() {
            let p = &self.places[k];
            if p.guns_lost == 0 || !p.guns_repair_at.is_some_and(|t| now >= t) {
                continue;
            }
            if !self.pay(p.owner, GUN_COST, Spend::Repairs) {
                continue;
            }
            let slow = self.power_slow(self.places[k].owner, self.places[k].x, self.places[k].y);
            let p = &mut self.places[k];
            p.guns_lost -= 1;
            p.guns_repair_at = (p.guns_lost > 0).then_some(now + REPAIR_GUN * slow / relief[k]);
            ev.push(CampaignEvent::GunRepaired { place: k as PlaceId });
        }
        for k in 0..self.places.len() {
            let p = &self.places[k];
            if p.armour_lost == 0 || !p.armour_repair_at.is_some_and(|t| now >= t) {
                continue;
            }
            // A vehicle from the reserve (none there: a look again in a while).
            let owner = p.owner;
            if self.armour_on() && self.armour_reserve(owner) == 0 {
                self.places[k].armour_repair_at = Some(now + ARMOUR_WAIT);
                continue;
            }
            if !self.pay(owner, ARMOUR_COST, Spend::Repairs) {
                continue;
            }
            self.take_armour(owner, 1);
            let slow = self.power_slow(owner, self.places[k].x, self.places[k].y);
            let p = &mut self.places[k];
            p.armour_lost -= 1;
            p.armour_repair_at =
                (p.armour_lost > 0).then_some(now + REPAIR_ARMOUR * slow / relief[k]);
            ev.push(CampaignEvent::ArmourRepaired { place: k as PlaceId });
        }
    }

    /// The enemy's SAM sites up by the place they defend (a lone one: the enemy's place
    /// nearest it), for the SEAD offers: those of the front's places, and the
    /// `SEAD_OFFERS_KEPT` others nearest the friendly places (the belt the friendly flights
    /// cross, deeper or standing alone).
    pub(crate) fn sead_targets(&self, front: &[PlaceId]) -> Vec<(PlaceId, Vec<ObjectId>)> {
        let mut groups: Vec<(PlaceId, Vec<ObjectId>)> = Vec::new();
        for s in self.sites.iter().filter(|s| s.kind == SiteKind::Sam && s.alive()) {
            let Some(place) = self.sam_place(s) else { continue };
            match groups.iter_mut().find(|g| g.0 == place) {
                Some(g) => g.1.push(s.object),
                None => groups.push((place, vec![s.object])),
            }
        }
        let (mut on_front, mut rest): (Vec<_>, Vec<_>) =
            groups.into_iter().partition(|g| front.contains(&g.0));
        rest.sort_by_cached_key(|g| self.sam_reach(&g.1));
        rest.truncate(SEAD_OFFERS_KEPT);
        on_front.extend(rest);
        on_front
    }

    /// The enemy place an enemy SAM site's SEAD offer goes with: the place it defends, a lone
    /// one's the enemy's place nearest it (None: a friendly site, or no enemy place left).
    pub(crate) fn sam_place(&self, s: &Site) -> Option<PlaceId> {
        if self.owner(s.object) != Some(Side::Red) {
            return None;
        }
        s.place.or_else(|| {
            (0..self.places.len())
                .filter(|&k| self.places[k].owner == Side::Red)
                .min_by_key(|&k| dist(self.places[k].x - s.x, self.places[k].y - s.y))
                .map(|k| k as PlaceId)
        })
    }

    /// A SEAD offer on SAM sites of a place: its title, objective, where and how dangerous.
    fn sead_offer(
        &self,
        view: &WorldView,
        (place, sites): &(PlaceId, Vec<ObjectId>),
    ) -> Option<(Text, Objective, i32, i32, i32)> {
        let s = self.site(*sites.first()?)?;
        let threat = self.threat_of(*place, Some(view)).max(sites.len() as i32 * SAM_THREAT);
        let name = self.places[*place as usize].name.as_str();
        let objective = Objective::Sead { place: *place, sites: sites.clone() };
        Some((text!("cb-sead", place = name), objective, s.x, s.y, threat))
    }

    /// How close the nearest of these SAM sites stands to a friendly place (map units).
    pub(crate) fn sam_reach(&self, sites: &[ObjectId]) -> i32 {
        sites
            .iter()
            .filter_map(|&k| self.site(k))
            .flat_map(|s| {
                self.places
                    .iter()
                    .filter(|p| p.owner == Side::Blue)
                    .map(move |p| dist(p.x - s.x, p.y - s.y))
            })
            .min()
            .unwrap_or(i32::MAX)
    }

    /// How long the friendly Patriot battery of `place` takes to be back in action.
    fn patriot_repair_time(&self, place: PlaceId) -> f64 {
        let p = &self.places[place as usize];
        PATRIOT_REPAIR * self.power_slow(Side::Blue, p.x, p.y) / self.repair_relief(Side::Blue)
    }

    /// The friendly Patriot batteries the enemy destroyed are back in action once their
    /// repair is done and paid for (the enemy repairs its SAM sites too). One lost in an older
    /// save gets its repair under way.
    fn repair_patriots(&mut self, ev: &mut Vec<CampaignEvent>) {
        let now = self.clock;
        for place in self.patriots_lost.clone() {
            if self.patriot_repairs.iter().any(|r| r.0 == place) {
                continue;
            }
            let p = &self.places[place as usize];
            let (x, y) = self
                .patriot_spots()
                .into_iter()
                .find(|s| s.0 == place)
                .map_or((p.x, p.y), |s| (s.1, s.2));
            let due = now + self.patriot_repair_time(place);
            self.patriot_repairs.push((place, x, y, due));
        }
        let mut k = 0;
        while k < self.patriot_repairs.len() {
            let (place, x, y, due) = self.patriot_repairs[k];
            if now < due || !self.pay(Side::Blue, PATRIOT_REPAIR_COST, Spend::Repairs) {
                k += 1;
                continue;
            }
            self.patriot_repairs.remove(k);
            self.patriots_lost.retain(|&p| p != place);
            let name = self.places[place as usize].name.clone();
            self.note(text!("cl-sam-battery-restored", place = name));
            ev.push(CampaignEvent::BatteryRestored { place, x, y });
        }
    }

    /// A gun or MANPADS team (AAA unit `index`) destroyed: one less at its place until it is
    /// replaced.
    fn gun_lost(&mut self, index: u32, view: &WorldView) {
        let Some(a) = view.units.get(index as usize) else { return };
        self.air_attacked(a, view);
        // A convoy's losses are its own (`run_convoys`).
        if a.convoy != 0 {
            return;
        }
        // A Patriot battery's are no garrison's: its radar lost, the battery is gone for good.
        if a.side == Side::Blue
            && let Some(&(place, x, y)) = self
                .patriot_spots()
                .iter()
                .find(|&&(_, x, y)| dist(x - a.x, y - a.y) <= PATRIOT_SPREAD)
        {
            if (a.x, a.y) == (x, y) && !self.patriots_lost.contains(&place) {
                self.patriots_lost.push(place);
                let due = self.clock + self.patriot_repair_time(place);
                self.patriot_repairs.push((place, x, y, due));
            }
            return;
        }
        let near = self
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.owner == a.side)
            .map(|(k, p)| (k, dist(p.x - a.x, p.y - a.y)))
            .filter(|&(_, d)| d <= AAA_RANGE)
            .min_by_key(|&(_, d)| d);
        if let Some((k, _)) = near {
            let relief = self.repair_relief(a.side);
            let p = &mut self.places[k];
            if a.vehicle.is_some() {
                p.armour_lost = p.armour_lost.saturating_add(1);
                p.armour_repair_at = Some(self.clock + REPAIR_ARMOUR / relief);
            } else {
                p.guns_lost = p.guns_lost.saturating_add(1);
                p.guns_repair_at = Some(self.clock + REPAIR_GUN / relief);
            }
        }
    }

    /// Unit `a` was destroyed: with an enemy aircraft close by, its side's place near it is
    /// under air attack.
    fn air_attacked(&mut self, a: &crate::GroundView, view: &WorldView) {
        let side = a.side;
        let from_air = view
            .flights
            .iter()
            .any(|f| f.side == side.enemy() && dist(f.x - a.x, f.y - a.y) <= AIR_ATTACK_RANGE);
        if !from_air || side == Side::Neutral {
            return;
        }
        let now = self.clock;
        let Some(p) = self
            .places
            .iter_mut()
            .filter(|p| p.owner == side && dist(p.x - a.x, p.y - a.y) <= AIR_ATTACK_PLACE)
            .min_by_key(|p| dist(p.x - a.x, p.y - a.y))
        else {
            return;
        };
        if p.air_struck_at.is_none_or(|t| now - t > PRESSURE_MEMORY) {
            p.air_hits = 0;
        }
        p.air_hits = p.air_hits.saturating_add(1);
        p.air_struck_at = Some(now);
    }

    pub(crate) fn expire_intel(&mut self, ev: &mut Vec<CampaignEvent>) {
        let now = self.clock;
        for (k, p) in self.places.iter_mut().enumerate() {
            if p.intel_until.is_some_and(|t| t <= now) {
                p.intel_until = None;
                let objects = p.members.iter().chain(&p.defences).copied().collect();
                ev.push(CampaignEvent::IntelExpired { place: k as PlaceId, objects });
            }
        }
    }

    /// Enemy patrols up at once at most: more in a hotter war, more for more players.
    pub(crate) fn patrol_cap(&self) -> usize {
        PATROLS + self.setup.roe as usize + self.crew_extra(CREW_PATROLS)
    }

    /// Enemy patrols take off now and then from live airfields near the front.
    pub(crate) fn enemy_air(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        // Fighters the simulation no longer has (shot down unreported, landed, lost on load).
        let now = self.clock;
        self.patrols
            .retain(|&(tag, _, at)| now - at < 30.0 || view.flights.iter().any(|f| f.tag == tag));
        let max = self.patrol_cap();
        let red = self.patrols.iter().filter(|p| p.1 == Side::Red).count();
        // With its AWACS up the enemy sees more and sends patrols twice as often, at the
        // players.
        let awacs = self.awacs.as_ref().filter(|a| a.side == Side::Red).map(|a| (a.x, a.y));
        let every = self.paced(if awacs.is_some() { PATROL_EVERY / 2.0 } else { PATROL_EVERY });
        // (Fewer without its headquarters.)
        let every = if self.hq_slow(Side::Red) > 1.0 { every * HQ_PATROL_SLOW } else { every };
        if now - self.patrol_at < every || red >= max {
            return;
        }
        self.patrol_at = now;
        let front = self.front(Side::Blue);
        // The enemy bases nearest the front.
        let mut bases: Vec<(ObjectId, i32)> = self
            .bases(Side::Red)
            .into_iter()
            .filter_map(|b| {
                let s = self.site(b)?;
                let d = self.blue_places().map(|p| dist(p.x - s.x, p.y - s.y)).min()?;
                Some((b, d))
            })
            .collect();
        bases.sort_by_key(|b| b.1);
        bases.truncate(3);
        if bases.is_empty() {
            return;
        }
        let from = bases[self.rng.below(bases.len() as i32) as usize].0;
        // Vectored by the AWACS at the players nearest it in turn (each patrol up goes for the
        // next, so several flights each meet some), else towards an insertion or a raid in the
        // air, else a friendly place near the front.
        let vectored = awacs.and_then(|(ax, ay)| {
            let mut up: Vec<(i32, i32)> =
                view.players.iter().filter(|p| p.airborne).map(|p| (p.x, p.y)).collect();
            up.sort_by_key(|&(x, y)| (dist(x - ax, y - ay), x, y));
            up.get(red % up.len().max(1)).copied()
        });
        let goal = vectored.or_else(|| {
            self.insertions
                .iter()
                .filter(|i| i.state == InsertionState::Enroute)
                .find_map(|i| self.site(i.target).map(|s| (s.x, s.y)))
                .or_else(|| {
                    self.raids
                        .iter()
                        .filter(|r| r.state == RaidState::Enroute)
                        .find_map(|r| self.raid_point(r))
                })
                // Over the place of its own struck last, while it is fresh.
                .or_else(|| {
                    self.places
                        .iter()
                        .filter(|p| p.owner == Side::Red)
                        .filter_map(|p| {
                            p.struck_at.filter(|&t| now - t < PRESSURE_MEMORY).map(|t| (t, p))
                        })
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .map(|(_, p)| (p.x, p.y))
                })
                .or_else(|| {
                    let p = front.first()?;
                    let (px, py) = (self.places[*p as usize].x, self.places[*p as usize].y);
                    self.blue_places().min_by_key(|b| dist(b.x - px, b.y - py)).map(|b| (b.x, b.y))
                })
        });
        let Some((x, y)) = goal else { return };
        // The fighters a raid needs stay home.
        if (self.forces(Side::Red).fighters as usize) <= RAID_AIRCRAFT + RAID_ESCORTS
            || !self.pay(Side::Red, SORTIE_COST, Spend::Operations)
        {
            return;
        }
        self.take_fighters(Side::Red, 1);
        let tag = self.id();
        self.patrols.push((tag, Side::Red, now));
        let task = FighterTask::Patrol;
        ev.push(CampaignEvent::LaunchFighters {
            tag,
            side: Side::Red,
            from,
            x,
            y,
            task,
            escort: None,
        });
    }

    /// Keeps where the enemy's aircraft were `AIR_TRACK_SECONDS` ago.
    fn track_air(&mut self, view: &WorldView) {
        let now = self.clock;
        let red = |tag: u32| view.flights.iter().find(|f| f.side == Side::Red && f.tag == tag);
        self.air_tracks.retain(|t| red(t.tag).is_some());
        for t in &mut self.air_tracks {
            if let Some(f) = red(t.tag).filter(|_| now - t.last.2 >= AIR_TRACK_SECONDS) {
                t.was = t.last;
                t.last = (f.x, f.y, now);
            }
        }
        for f in view.flights.iter().filter(|f| f.side == Side::Red && f.tag != 0) {
            if !self.air_tracks.iter().any(|t| t.tag == f.tag) {
                let at = (f.x, f.y, now);
                self.air_tracks.push(AirTrack { tag: f.tag, was: at, last: at });
            }
        }
    }

    /// The enemy's jets on their way to a friendly place at (`px`, `py`): where they are and how
    /// far off, none unless one is close or several come.
    fn inbound(&self, px: i32, py: i32, view: &WorldView) -> Vec<(i32, i32, i32)> {
        let coming: Vec<(i32, i32, i32)> = view
            .flights
            .iter()
            .filter(|f| f.side == Side::Red)
            .map(|f| (f, dist(f.x - px, f.y - py)))
            .filter(|&(f, d)| {
                d <= AI_CAP_WARN_SEVERAL
                    && self.air_tracks.iter().find(|t| t.tag == f.tag).is_some_and(|t| {
                        let secs = self.clock - t.was.2;
                        let way = dist(f.x - t.was.0, f.y - t.was.1) as f64;
                        let nearer = dist(t.was.0 - px, t.was.1 - py) - d;
                        secs >= AIR_TRACK_SECONDS
                            && way >= AIR_TRACK_SPEED * secs
                            && nearer as f64 >= AIR_TRACK_CLOSING * way
                    })
            })
            .map(|(f, d)| (f.x, f.y, d))
            .collect();
        let near = coming.iter().any(|t| t.2 <= AI_CAP_WARN);
        if near || coming.len() >= AI_CAP_SEVERAL { coming } else { Vec::new() }
    }

    /// A friendly airfield with enemy aircraft close to it, or to a friendly place whose units
    /// they are killing, or on their way to one (`inbound`), scrambles a CAP of one or two
    /// fighters (two against two or more); none while its CAP flies, nor for a while after one
    /// of its fighters was shot down.
    pub(crate) fn friendly_cap(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        let now = self.clock;
        // Fighters gone from the air without landing: shot down (the simulation reports that a
        // frame later).
        let gone: Vec<u32> = self
            .caps
            .iter()
            .filter(|c| now - c.launched >= 30.0)
            .flat_map(|c| c.tags.iter().copied())
            .filter(|&t| !view.flights.iter().any(|f| f.tag == t))
            .collect();
        for tag in gone {
            self.cap_report(tag, true);
        }
        self.cap_lockout.retain(|l| l.1 > now);
        self.track_air(view);
        // What the CAPs guard: each airfield itself, and the places whose units enemy aircraft
        // are killing (from the nearest airfield in reach).
        let bases = self.bases(Side::Blue);
        // (With the enemy's aircraft it is against: where they are and how far off.)
        type Guard = (ObjectId, i32, i32, Vec<(i32, i32, i32)>);
        let close = |gx: i32, gy: i32| -> Vec<(i32, i32, i32)> {
            view.flights
                .iter()
                .filter(|f| f.side == Side::Red)
                .map(|f| (f.x, f.y, dist(f.x - gx, f.y - gy)))
                .filter(|t| t.2 <= AI_CAP_TRIGGER)
                .collect()
        };
        let mut guard: Vec<Guard> = bases
            .iter()
            .filter_map(|&b| self.site(b).map(|s| (b, s.x, s.y, close(s.x, s.y))))
            .collect();
        for p in self.places.iter().filter(|p| p.owner == Side::Blue) {
            if p.air_struck_at.is_none_or(|t| now - t > PRESSURE_MEMORY) {
                continue;
            }
            let nearest = bases
                .iter()
                .filter_map(|&b| self.site(b).map(|s| (b, dist(s.x - p.x, s.y - p.y))))
                .filter(|&(_, d)| d <= AI_CAP_REACH)
                .min_by_key(|&(_, d)| d);
            if let Some((b, _)) = nearest {
                guard.push((b, p.x, p.y, close(p.x, p.y)));
            }
        }
        // And the places enemy jets are on their way to: the airfields in reach, the nearest
        // first, send as many as come between them.
        let mut called: Vec<ObjectId> = Vec::new();
        for p in self.places.iter().filter(|p| p.owner == Side::Blue) {
            let coming = self.inbound(p.x, p.y, view);
            if coming.is_empty() {
                continue;
            }
            let mut near: Vec<(i32, ObjectId)> = bases
                .iter()
                .filter_map(|&b| self.site(b).map(|s| (dist(s.x - p.x, s.y - p.y), b)))
                .filter(|&(d, _)| d <= AI_CAP_REACH)
                .collect();
            near.sort_unstable();
            let up: usize = self
                .caps
                .iter()
                .filter(|c| near.iter().any(|n| n.1 == c.base))
                .map(|c| c.tags.len())
                .sum();
            // (Two for each airfield another place on their way called already.)
            let up = up + 2 * near.iter().filter(|n| called.contains(&n.1)).count();
            let spare = (self.blue.fighters as usize).saturating_sub(AI_CAP_SPARE);
            let short = coming.len().min(AI_CAP_MOST).saturating_sub(up).min(spare);
            let free = near.iter().filter(|n| {
                !called.contains(&n.1)
                    && !self.caps.iter().any(|c| c.base == n.1)
                    && !self.cap_lockout.iter().any(|l| l.0 == n.1)
            });
            let sent: Vec<ObjectId> = free.take(short.div_ceil(2)).map(|n| n.1).collect();
            called.extend(&sent);
            for b in sent {
                guard.push((b, p.x, p.y, coming.clone()));
            }
        }
        for (base, gx, gy, threats) in guard {
            if self.caps.iter().any(|c| c.base == base)
                || self.cap_lockout.iter().any(|l| l.0 == base)
            {
                continue;
            }
            let Some(name) = self.site(base).map(|s| s.name.clone()) else { continue };
            let Some(&(tx, ty, d)) = threats.iter().min_by_key(|t| t.2) else { continue };
            if !self.scramble_ready(base) {
                continue;
            }
            let n = if threats.len() >= 2 { 2 } else { 1 };
            // As many as the airfields have left and the materiel pays for.
            let n = n.min(self.blue.fighters as usize);
            if n == 0 || !self.pay(Side::Blue, SORTIE_COST * n as f64, Spend::Operations) {
                continue;
            }
            self.take_fighters(Side::Blue, n as u32);
            // The orbit: out from what it guards towards the threat.
            let r = AI_CAP_STATION.min(d);
            let d = d.max(1);
            let (x, y) = (gx + (tx - gx) * r / d, gy + (ty - gy) * r / d);
            let tags: Vec<u32> = (0..n).map(|_| self.id()).collect();
            for &tag in &tags {
                let task = FighterTask::Cap;
                ev.push(CampaignEvent::LaunchFighters {
                    tag,
                    side: Side::Blue,
                    from: base,
                    x,
                    y,
                    task,
                    escort: None,
                });
            }
            self.caps.push(CapFlight { base, tags, launched: now });
            self.note(text!("cl-cap-scrambled", base = name));
        }
    }

    /// A CAP fighter shot down (`lost`) or landed. A loss keeps its airfield from sending
    /// another CAP for a while.
    fn cap_report(&mut self, tag: u32, lost: bool) {
        let Some(k) = self.caps.iter().position(|c| c.tags.contains(&tag)) else { return };
        let base = self.caps[k].base;
        self.caps[k].tags.retain(|&t| t != tag);
        if self.caps[k].tags.is_empty() {
            self.caps.remove(k);
        }
        if lost {
            self.cap_lockout.retain(|l| l.0 != base);
            self.cap_lockout.push((base, self.clock + AI_CAP_RESPAWN));
        }
    }

    /// Friendly airfields with a Patriot battery, and where each stands: those well behind
    /// the front (else the rearmost one), nearest the front first.
    pub fn patriot_sites(&self) -> Vec<(PlaceId, i32, i32)> {
        let mut all = self.patriot_spots();
        all.retain(|s| !self.patriots_lost.contains(&s.0));
        all
    }

    /// Where the Patriot batteries stand or stood (those the enemy destroyed too).
    fn patriot_spots(&self) -> Vec<(PlaceId, i32, i32)> {
        // In the eras before the Patriot, the I-Hawk's batteries stand there (`Sim::fielder`).
        if !self.fields(Side::Blue, DefenceKind::Patriot) {
            return Vec::new();
        }
        let mut all: Vec<(PlaceId, i32)> = self
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.owner == Side::Blue && p.airfield.is_some())
            .map(|(k, p)| {
                let d = self
                    .places
                    .iter()
                    .filter(|q| q.owner == Side::Red)
                    .map(|q| dist(q.x - p.x, q.y - p.y))
                    .min()
                    .unwrap_or(i32::MAX);
                (k as PlaceId, d)
            })
            .collect();
        all.sort_by_key(|a| a.1);
        let max = PATRIOT_BATTERIES + self.setup.roe as usize;
        let mut rear: Vec<PlaceId> =
            all.iter().filter(|a| a.1 >= PATRIOT_REAR).take(max).map(|a| a.0).collect();
        if rear.is_empty() {
            rear.extend(all.last().map(|a| a.0));
        }
        rear.into_iter()
            .map(|k| {
                let p = &self.places[k as usize];
                // Off the airfield at an angle of its own (the golden angle per place), turned
                // on round until the battery and its launchers stand on land (a coastal base).
                let a0 = k as f64 * 2.399_963;
                let r = (PATRIOT_OFFSET + (k as i32 * 37) % (PATRIOT_OFFSET / 2)) as f64;
                let at = |a: f64, r: f64| (p.x + (a.sin() * r) as i32, p.y - (a.cos() * r) as i32);
                let dry = |(x, y): (i32, i32)| {
                    (0..9).all(|j| {
                        let (dx, dy) = if j == 0 {
                            (0, 0)
                        } else {
                            let t = j as f64 * std::f64::consts::FRAC_PI_4;
                            (
                                (t.sin() * PATRIOT_SPREAD as f64) as i32,
                                (t.cos() * PATRIOT_SPREAD as f64) as i32,
                            )
                        };
                        self.terrain.is_water(x + dx, y + dy) != Some(true)
                    })
                };
                let spot = [r, r * 0.5]
                    .into_iter()
                    .flat_map(|r| {
                        (0..16).map(move |s| (a0 + s as f64 * std::f64::consts::PI / 8.0, r))
                    })
                    .map(|(a, r)| at(a, r))
                    .find(|&s| dry(s))
                    .unwrap_or_else(|| at(a0, r));
                (k, spot.0, spot.1)
            })
            .collect()
    }

    /// The campaign sends an insertion of its own when a front place is (nearly) undefended.
    pub(crate) fn auto_insertion(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        // A place that just changed hands: its new guns are not in the view yet.
        if ev.iter().any(|e| matches!(e, CampaignEvent::PlaceCaptured { .. })) {
            return;
        }
        // Guns count too: helicopters landing among them do not get through.
        if (self.blue.helicopters as usize) < INSERTION_HELOS || self.blue.materiel < INSERTION_COST
        {
            return;
        }
        if self.operation_insertion(view, ev) {
            return;
        }
        if self.clock - self.auto_insert_at < AUTO_INSERT_EVERY * self.hq_slow(Side::Blue) {
            return;
        }
        let candidate = self.front(Side::Blue).into_iter().find(|&p| {
            let q = &self.places[p as usize];
            !self.active_insertion(p)
                && !self.garrison_holds(p, view)
                && self.threat_of(p, Some(view)) <= AUTO_INSERT_THREAT
                && self.insertion_base(Side::Blue, q.x, q.y).is_some()
        });
        let Some(place) = candidate else { return };
        if let Ok(e) = self.order_insertion(None, place) {
            self.auto_insert_at = self.clock;
            ev.extend(e);
        }
    }

    /// A prepared operation (SEAD, recon and strike done) sends its insertion in at once.
    fn operation_insertion(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) -> bool {
        let front = self.front(Side::Blue);
        let ready = front.iter().copied().find(|&p| {
            let q = &self.places[p as usize];
            self.operation_on(p, &front).is_some_and(|o| o.ready())
                && !self.active_insertion(p)
                && !self.garrison_holds(p, view)
                && self.failed_lately(Side::Blue, p) == 0
                && self.threat_of(p, Some(view)) <= OPERATION_THREAT
                && self.insertion_base(Side::Blue, q.x, q.y).is_some()
        });
        let Some(place) = ready else { return false };
        let Ok(e) = self.order_insertion(None, place) else { return false };
        self.auto_insert_at = self.clock;
        ev.extend(e);
        let text = text!("cl-operation-go", place = self.places[place as usize].name.as_str());
        self.note(text.clone());
        ev.push(CampaignEvent::Message(text));
        true
    }

    /// The enemy's offensive: now and then an insertion against the weakest friendly place
    /// on its front, and a raid on a friendly airfield near it (paced by its skill).
    pub(crate) fn enemy_offensive(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        let skill = (self.setup.opponents as usize).min(3);
        let now = self.clock;
        let insert_every = self.offensive_paced(ENEMY_INSERT_EVERY[skill]);
        if now - self.enemy_insert_at >= insert_every {
            self.credit_cap_cover();
            // One of the weakest places for what it is worth (an airfield and a city weigh
            // against its defences), those it failed at lately weighed stronger.
            let mut weak: Vec<(PlaceId, i32)> = self
                .front(Side::Red)
                .into_iter()
                .filter(|&p| {
                    let p = &self.places[p as usize];
                    self.insertion_base(Side::Red, p.x, p.y).is_some()
                })
                .filter(|&p| !self.active_insertion(p))
                // Its garrison gone: troops landing among the guns and armour take nothing.
                .filter(|&p| !self.garrison_holds(p, view))
                .filter(|&p| !self.capped(p))
                .map(|p| {
                    let cost = self.threat_of(p, Some(view)) + SAM_THREAT * self.failed_at(p);
                    (p, cost - self.place_value(p))
                })
                .collect();
            weak.sort_by_key(|w| w.1);
            weak.truncate(ENEMY_TARGET_CHOICE);
            let target =
                (!weak.is_empty()).then(|| weak[self.rng.below(weak.len() as i32) as usize].0);
            match target.map(|p| self.order_insertion_for(Side::Red, None, p)) {
                Some(Ok(e)) => {
                    self.enemy_insert_at = now;
                    ev.extend(e);
                }
                // Nothing in reach now: another look in a minute.
                _ => self.enemy_insert_at = now - insert_every + 60.0,
            }
        }
        let raid_every = self.offensive_paced(RAID_EVERY[skill]);
        if now - self.raid_at >= raid_every {
            self.credit_cap_cover();
            let ready = self.forces(Side::Red).fighters as usize >= RAID_AIRCRAFT + RAID_ESCORTS
                && self.forces(Side::Red).materiel >= RAID_COST;
            // Now and then it goes for a site the players built instead of an airfield.
            let site = if ready && self.rng.below(SITE_RAID_ONE_IN) == 0 {
                self.site_raid_target(view)
            } else {
                None
            };
            if let Some((place, from, sam)) = site {
                self.pay(Side::Red, RAID_COST, Spend::Operations);
                self.raid_at = now;
                self.order_raid(place, 0, from, Some(sam), false, ev);
                return;
            }
            // With the AI flying the boards, the enemy's strikes are the ones of its board.
            let target =
                if self.ai_missions_on() { self.red_strike_due() } else { self.raid_target() };
            match target.filter(|_| ready) {
                Some((place, target, from)) => {
                    self.pay(Side::Red, RAID_COST, Spend::Operations);
                    self.raid_at = now;
                    self.order_raid(place, target, from, None, false, ev);
                    // A feint at another airfield now and then: it turns back on the way.
                    let more = self.forces(Side::Red).fighters as usize
                        >= 2 * (RAID_AIRCRAFT + RAID_ESCORTS)
                        && self.forces(Side::Red).materiel >= RAID_COST;
                    if more
                        && self.rng.below(FEINT_ONE_IN) == 0
                        && let Some((place, target, from)) = self.raid_target()
                    {
                        self.pay(Side::Red, RAID_COST, Spend::Operations);
                        self.order_raid(place, target, from, None, true, ev);
                    }
                }
                None => self.raid_at = now - raid_every + 60.0,
            }
        }
    }

    /// An enemy raid on airfield `target` of friendly place `place` from base `from` (or, with
    /// `sam`, on that air defence unit), a feint or not: the friendly side hears of it.
    fn order_raid(
        &mut self,
        place: PlaceId,
        target: ObjectId,
        from: ObjectId,
        sam: Option<SamTarget>,
        feint: bool,
        ev: &mut Vec<CampaignEvent>,
    ) {
        let now = self.clock;
        let id = self.id();
        let lead = RAID_LEAD * self.power_slow_at(from);
        self.raids.push(Raid {
            id,
            due: Vec::new(),
            side: Side::Red,
            place,
            target,
            from,
            aircraft: Vec::new(),
            alive: Vec::new(),
            state: RaidState::Pending { launch_at: now + lead },
            ended: None,
            escorted: false,
            drones: false,
            enroute_at: None,
            sam,
            feint,
        });
        let name = self.places[place as usize].name.clone();
        let mins = (lead / 60.0).round() as i64;
        let site = sam.and_then(|s| s.site).and_then(|d| self.deployment(d));
        let text = match site {
            Some(d) => text!("cl-infra-intel", site = d.label(), mins = mins),
            None => text!("cl-raid-intel", place = name, mins = mins),
        };
        self.note(text.clone());
        self.board_at = f64::MIN;
        ev.push(CampaignEvent::Message(text));
    }

    /// A site the players built for an enemy raid: its unit standing, an enemy base in reach,
    /// no raid on it yet (the friendly place nearest it, the base, the unit).
    fn site_raid_target(&self, view: &WorldView) -> Option<(PlaceId, ObjectId, SamTarget)> {
        self.deployments.iter().filter(|d| d.built && d.side() == Side::Blue).find_map(|d| {
            let (x, y) = d.unit_at();
            let aaa = view
                .units
                .iter()
                .position(|u| u.alive && u.side == Side::Blue && (u.x, u.y) == (x, y))?
                as u32;
            if self.raids.iter().any(|r| r.open() && r.sam.is_some_and(|s| s.aaa == aaa)) {
                return None;
            }
            let from = self.nearest_base(Side::Red, x, y)?;
            let b = self.site(from)?;
            if dist(b.x - x, b.y - y) > RAID_RANGE {
                return None;
            }
            let place = self
                .places
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == Side::Blue)
                .min_by_key(|(_, p)| dist(p.x - x, p.y - y))?
                .0 as PlaceId;
            Some((place, from, SamTarget { aaa, x, y, site: Some(d.id) }))
        })
    }

    /// What taking place `place` is worth to the enemy: its intact airfield (one base fewer for
    /// the friendly side) and its intact cities (their income).
    pub(crate) fn place_value(&self, place: PlaceId) -> i32 {
        let p = &self.places[place as usize];
        let alive = |o: ObjectId| self.site(o).is_some_and(Site::alive);
        let airfield = p.airfield.is_some_and(alive) as i32 * AIRFIELD_VALUE;
        let cities = p
            .members
            .iter()
            .filter(|&&o| self.site(o).is_some_and(|s| s.kind == SiteKind::City && s.alive()))
            .count() as i32;
        airfield + cities * CITY_VALUE
    }

    /// The enemy's insertions at a place that failed lately.
    fn failed_at(&self, place: PlaceId) -> i32 {
        self.failed_lately(Side::Red, place)
    }

    /// A side's insertions at a place that failed lately.
    fn failed_lately(&self, side: Side, place: PlaceId) -> i32 {
        let now = self.clock;
        self.insertions
            .iter()
            .filter(|i| i.side == side && i.place == place)
            .filter(|i| i.state == InsertionState::Failed)
            .filter(|i| i.enroute_at.is_some_and(|t| now - t < FAILED_MEMORY))
            .count() as i32
    }

    /// The friendly airfield the enemy raids next: an intact one in reach of an enemy base
    /// and not raided yet, one of the two nearest the enemy (place, airfield, enemy base).
    fn raid_target(&mut self) -> Option<(PlaceId, ObjectId, ObjectId)> {
        let mut all: Vec<(PlaceId, ObjectId, ObjectId, i32)> = self
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.owner == Side::Blue)
            .filter_map(|(k, p)| {
                let a = p.airfield.filter(|&a| self.site(a).is_some_and(Site::alive))?;
                if self.raids.iter().any(|r| r.open() && r.bombs(a)) || self.capped(k as PlaceId) {
                    return None;
                }
                let from = self.nearest_base(Side::Red, p.x, p.y)?;
                let s = self.site(from)?;
                let d = dist(s.x - p.x, s.y - p.y);
                (d <= RAID_RANGE).then_some((k as PlaceId, a, from, d))
            })
            .collect();
        all.sort_by_key(|a| a.3);
        all.truncate(2);
        if all.is_empty() {
            return None;
        }
        let (place, target, from, _) = all[self.rng.below(all.len() as i32) as usize];
        Some((place, target, from))
    }

    /// The raids' take-off, and the ones that cannot go any more.
    pub(crate) fn run_raids(&mut self, view: &WorldView, ev: &mut Vec<CampaignEvent>) {
        let now = self.clock;
        for k in 0..self.raids.len() {
            let r = &self.raids[k];
            // Still not there long after (a feint: soon after take-off): called home, the raid
            // turned back.
            let turn = if r.feint { FEINT_TURN } else { RAID_TIMEOUT };
            if r.state == RaidState::Enroute && r.enroute_at.is_some_and(|t| now - t > turn) {
                let tags: Vec<u32> =
                    r.aircraft.iter().zip(&r.alive).filter(|(_, a)| **a).map(|(&t, _)| t).collect();
                let text = text!(
                    "cl-raid-turned-back",
                    raid = text!(raid_name(r)),
                    place = self.places[r.place as usize].name.as_str()
                );
                ev.extend(tags.into_iter().map(|tag| CampaignEvent::Recall { tag }));
                self.end_raid(k, RaidState::Repelled);
                self.note(text);
                continue;
            }
            let RaidState::Pending { launch_at } = r.state else { continue };
            let (id, side, target, base, escorted) = (r.id, r.side, r.target, r.from, r.escorted);
            let (drones, sam, what) = (r.drones, r.sam, raid_name(r));
            let name = self.places[r.place as usize].name.clone();
            let mut radar = None;
            let gone = match sam {
                // The battery's radar destroyed already (or taken over), found where it stands
                // (a reloaded simulation numbers its units anew).
                Some(s) => {
                    let alive = |u: &crate::GroundView| {
                        u.alive && u.side == side.enemy() && (u.x, u.y) == (s.x, s.y)
                    };
                    let unit = match view.units.get(s.aaa as usize) {
                        Some(u) if alive(u) => Some(s.aaa),
                        _ => view.units.iter().position(alive).map(|i| i as u32),
                    };
                    radar = unit;
                    unit.is_none()
                }
                None => {
                    self.owner(target) != Some(side.enemy())
                        || !self.site(target).is_some_and(Site::alive)
                }
            };
            let point = self.raid_point(r);
            if gone {
                self.end_raid(k, RaidState::CalledOff);
                continue;
            }
            let mut sam = sam;
            if let (Some(aaa), Some(t)) = (radar, sam.as_mut()) {
                t.aaa = aaa;
                self.raids[k].sam = Some(*t);
            }
            // The escort goes first, to patrol over the target.
            if !escorted && now >= launch_at - RAID_ESCORT_LEAD && self.bases(side).contains(&base)
            {
                let from = base;
                self.raids[k].escorted = true;
                let (x, y) = point.unwrap_or((0, 0));
                let extra = if side == Side::Red { self.crew_extra(CREW_ESCORTS) } else { 0 };
                let n = (RAID_ESCORTS + extra).min(self.forces(side).fighters as usize);
                self.take_fighters(side, n as u32);
                for _ in 0..n {
                    let tag = self.id();
                    self.patrols.push((tag, side, now));
                    let task = FighterTask::Patrol;
                    ev.push(CampaignEvent::LaunchFighters {
                        tag,
                        side,
                        from,
                        x,
                        y,
                        task,
                        escort: None,
                    });
                }
            }
            if now < launch_at {
                continue;
            }
            let range = if drones { DRONE_RANGE } else { RAID_RANGE };
            let from = if self.bases(side).contains(&base) {
                Some(base)
            } else {
                let (x, y) = point.expect("target is a site");
                self.nearest_base(side, x, y)
                    .filter(|&b| self.site(b).is_some_and(|s| dist(s.x - x, s.y - y) <= range))
            };
            let Some(from) = from else {
                self.end_raid(k, RaidState::CalledOff);
                continue;
            };
            // Drones are no fighters (they come out of the base's stock of Gerans); strike
            // aircraft come out of the side's.
            let n = if drones {
                self.draw(from, crate::Munition::Geran, DRONE_WAVE as u32) as usize
            } else {
                RAID_AIRCRAFT
            };
            if n == 0 {
                self.end_raid(k, RaidState::CalledOff);
                continue;
            }
            if !drones && !self.take_fighters(side, n as u32) {
                self.end_raid(k, RaidState::CalledOff);
                continue;
            }
            let tags: Vec<u32> = (0..n).map(|_| self.id()).collect();
            // With the AI flying the boards strike aircraft take off one at a time
            // (`run_raid_takeoffs`); drones together.
            let staggered = !drones && self.ai_missions_on();
            let due = if staggered { self.take_runway(side, n) } else { Vec::new() };
            let r = &mut self.raids[k];
            r.from = from;
            r.aircraft = tags.clone();
            r.alive = vec![true; tags.len()];
            r.due = due;
            r.state = RaidState::Enroute;
            r.enroute_at = Some(now);
            let text = text!("cl-raid-on-way", raid = text!(what), place = name.as_str());
            self.note(text.clone());
            ev.push(CampaignEvent::Message(if side == Side::Blue {
                text
            } else {
                text!("cl-raid-inbound", raid = text!(what), place = name)
            }));
            if !staggered {
                let sam = sam.map(|s| s.aaa);
                ev.push(CampaignEvent::RaidLaunched { id, side, from, target, tags, drones, sam });
            }
        }
        self.run_raid_takeoffs(ev);
        self.raids.retain(|r| r.ended.is_none_or(|t| now - t < RAID_KEEP));
    }

    /// The raids' strike aircraft whose turn it is take off.
    fn run_raid_takeoffs(&mut self, ev: &mut Vec<CampaignEvent>) {
        let now = self.clock;
        for r in self.raids.iter_mut().filter(|r| r.state == RaidState::Enroute) {
            let up: Vec<u32> = (0..r.aircraft.len())
                .filter(|&k| r.due.get(k).copied().flatten().is_some_and(|t| now >= t))
                .map(|k| r.aircraft[k])
                .collect();
            if up.is_empty() {
                continue;
            }
            for d in r.due.iter_mut().filter(|d| d.is_some_and(|t| now >= t)) {
                *d = None;
            }
            ev.push(CampaignEvent::RaidLaunched {
                id: r.id,
                side: r.side,
                from: r.from,
                target: r.target,
                tags: up,
                drones: false,
                sam: r.sam.map(|s| s.aaa),
            });
        }
    }

    pub(crate) fn end_raid(&mut self, k: usize, state: RaidState) {
        let r = &mut self.raids[k];
        r.state = state;
        r.ended = Some(self.clock);
        let id = r.id;
        self.settle_raid(id, state == RaidState::Repelled);
    }

    /// A world object was destroyed: the raid on it (if one is under way) hit.
    fn raid_hit(&mut self, object: ObjectId, ev: &mut Vec<CampaignEvent>) {
        let Some(k) =
            self.raids.iter().position(|r| r.state == RaidState::Enroute && r.bombs(object))
        else {
            return;
        };
        let r = &self.raids[k];
        let what = raid_name(r);
        let target = self.target_name(r.target);
        self.end_raid(k, RaidState::Hit);
        let text = text!("cl-raid-hit", raid = text!(what), target = target);
        self.note(text.clone());
        ev.push(CampaignEvent::Message(text!("cl-exclaim", text = text)));
    }

    /// A raid's target for the news: "the Rhein-Main airfield", "the city of Kiev".
    pub(crate) fn target_name(&self, object: ObjectId) -> Text {
        let Some(s) = self.site(object) else { return text!("cl-target-generic") };
        let place = s.name.as_str();
        match s.kind {
            SiteKind::Airfield => text!("cl-target-airfield", place = place),
            SiteKind::City => text!("cl-target-city", place = place),
            SiteKind::Sam => text!("cl-target-sam", place = place),
            _ => Text::raw(place),
        }
    }

    /// A strike aircraft shot down or landed: once none flies on to the target, the raid is
    /// repelled.
    fn raider_gone(&mut self, tag: u32, ev: &mut Vec<CampaignEvent>) {
        let Some(k) = self.raids.iter().position(|r| r.aircraft.contains(&tag)) else { return };
        let r = &mut self.raids[k];
        let h = r.aircraft.iter().position(|&t| t == tag).expect("contains");
        r.alive[h] = false;
        if r.state == RaidState::Enroute && r.alive.iter().all(|a| !a) {
            let name = self.places[r.place as usize].name.clone();
            let text = match (r.side, r.drones) {
                (Side::Blue, _) => {
                    text!("cl-raid-missed", raid = text!(raid_name(r)), place = name)
                }
                (_, true) => text!("cl-drones-stopped", place = name),
                _ => text!("cl-raid-repelled", place = name),
            };
            self.end_raid(k, RaidState::Repelled);
            self.note(text.clone());
            ev.push(CampaignEvent::Message(text!("cl-exclaim", text = text)));
        }
    }

    /// The war is won when the enemy holds no airfield (no place, on a theater where it had
    /// none), lost when the friendly side holds no airfield and no carrier. True: over now.
    pub(crate) fn check_outcome(&mut self, ev: &mut Vec<CampaignEvent>) -> bool {
        let had_airfields =
            self.sites.iter().any(|s| s.kind == SiteKind::Airfield && s.side == Side::Red);
        let red = self
            .places
            .iter()
            .any(|p| p.owner == Side::Red && (p.airfield.is_some() || !had_airfields));
        let blue = self.places.iter().any(|p| p.owner == Side::Blue && p.airfield.is_some())
            || self.sites.iter().any(|s| {
                s.kind == SiteKind::Carrier
                    && s.side == Side::Blue
                    && !s.removed
                    && s.destroyed_at.is_none()
            });
        let winner = match (red, blue) {
            (false, _) => Side::Blue,
            (true, false) => Side::Red,
            _ => return false,
        };
        self.outcome = Some(Outcome { winner, at: self.clock });
        self.board.clear();
        let text = text!(if winner == Side::Blue { "cl-victory" } else { "cl-defeat" });
        self.note(text.clone());
        ev.push(CampaignEvent::BoardChanged);
        if self.prune_plans() {
            ev.push(self.plans_changed());
        }
        ev.push(CampaignEvent::Message(text));
        ev.push(CampaignEvent::Ended { winner });
        true
    }

    fn blue_places(&self) -> impl Iterator<Item = &Place> {
        self.places.iter().filter(|p| p.owner == Side::Blue)
    }

    /// Enemy places off the front with something to strike, within deep-strike range of a
    /// player base, nearest first.
    fn deep_targets(&self, front: &[PlaceId]) -> Vec<PlaceId> {
        let bases: Vec<(i32, i32)> = self
            .player_bases()
            .into_iter()
            .filter_map(|b| self.site(b).map(|s| (s.x, s.y)))
            .collect();
        let mut all: Vec<(PlaceId, i32)> = self
            .places
            .iter()
            .enumerate()
            .filter(|(k, p)| p.owner == Side::Red && !front.contains(&(*k as PlaceId)))
            .filter(|(_, p)| {
                p.members.iter().any(|&m| {
                    self.site(m).is_some_and(|s| {
                        s.alive() && matches!(s.kind, SiteKind::City | SiteKind::Airfield)
                    })
                })
            })
            .filter_map(|(k, p)| {
                let d = bases.iter().map(|&(x, y)| dist(p.x - x, p.y - y)).min()?;
                (d <= DEEP_RANGE).then_some((k as PlaceId, d))
            })
            .collect();
        all.sort_by_key(|a| a.1);
        all.into_iter().take(DEEP_TARGETS).map(|a| a.0).collect()
    }

    /// The enemy places nearest the attacking side's (within the front range; else the
    /// nearest one), nearest first.
    pub fn front(&self, side: Side) -> Vec<PlaceId> {
        let mut all: Vec<(PlaceId, i32)> = self
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.owner == side.enemy())
            .filter_map(|(k, p)| {
                let d = self
                    .places
                    .iter()
                    .filter(|q| q.owner == side)
                    .map(|q| dist(q.x - p.x, q.y - p.y))
                    .min()?;
                Some((k as PlaceId, d))
            })
            .collect();
        all.sort_by_key(|a| a.1);
        let near: Vec<PlaceId> =
            all.iter().filter(|a| a.1 <= FRONT_RANGE).take(FRONT_PLACES).map(|a| a.0).collect();
        if near.is_empty() { all.first().map(|a| vec![a.0]).unwrap_or_default() } else { near }
    }

    /// Live SAM sites (weighted) and guns defending a place (view: the guns; None counts none).
    pub fn threat_of(&self, place: PlaceId, view: Option<&WorldView>) -> i32 {
        let Some(p) = self.place(place) else { return 0 };
        let sams =
            p.defences.iter().filter(|&&d| self.site(d).is_some_and(Site::alive)).count() as i32;
        let guns = view.map_or(0, |v| self.guns_near(v, p.x, p.y, p.owner).len() as i32);
        sams * SAM_THREAT + guns
    }

    /// Live guns of a side near a point (AAA unit indices).
    fn guns_near(&self, view: &WorldView, x: i32, y: i32, side: Side) -> Vec<u32> {
        self.guns_within(view, x, y, side, AAA_RANGE).collect()
    }

    /// Live guns of a side within `r` of a point (AAA unit indices).
    pub(crate) fn guns_within<'v>(
        &self,
        view: &'v WorldView,
        x: i32,
        y: i32,
        side: Side,
        r: i32,
    ) -> impl Iterator<Item = u32> + 'v {
        view.units
            .iter()
            .enumerate()
            .filter(move |(_, a)| {
                a.alive && a.side == side && a.facility.is_none() && dist(a.x - x, a.y - y) <= r
            })
            .map(|(k, _)| k as u32)
    }

    /// Rebuild the mission board; true if it changed. Offers keep their id while they stay.
    pub(crate) fn rebuild_board(&mut self, view: &WorldView) -> bool {
        let side = Side::Blue;
        let mut offers: Vec<MissionOffer> = Vec::new();
        let now = self.clock;
        let mut add = |c: &mut CampaignState, kind, title: Text, objective, x, y, threat| {
            // An airlift is flown from the cargo run's production base.
            let base = match &objective {
                Objective::Airlift { run } => {
                    c.cargo_runs.iter().find(|r| r.id == *run).map(|r| r.from)
                }
                _ => c.nearest_player_base(x, y),
            };
            let Some(base) = base else { return };
            let key = objective_key(&objective);
            // (A frag's offer keeps the frag's id: not this one's.)
            let (id, posted) = match c
                .board
                .iter()
                .find(|o| o.fragged_by.is_none() && objective_key(&o.objective) == key)
            {
                Some(o) => (o.id, o.posted),
                None => (c.id(), now),
            };
            offers.push(MissionOffer {
                id,
                kind,
                title,
                objective,
                x,
                y,
                base,
                threat,
                posted,
                fragged_by: None,
            });
        };
        // The enemy's attacks first: they do not wait.
        for ins in self.insertions.clone() {
            if ins.side != side.enemy()
                || !matches!(ins.state, InsertionState::Pending { .. } | InsertionState::Enroute)
            {
                continue;
            }
            let name = self.places[ins.place as usize].name.clone();
            let (x, y) = self.intercept_point(&ins);
            add(
                self,
                MissionKind::Intercept,
                text!("cb-intercept", place = name),
                Objective::Intercept { insertion: ins.id },
                x,
                y,
                0,
            );
        }
        for r in self.raids.clone() {
            if r.side != side.enemy() || !r.open() {
                continue;
            }
            let p = &self.places[r.place as usize];
            let (x, y, name) = (p.x, p.y, p.name.clone());
            let (x, y) = r.sam.map_or((x, y), |s| (s.x, s.y));
            add(
                self,
                MissionKind::Defend,
                if r.drones {
                    text!("cb-drone-defense", place = name)
                } else if let Some(d) = r.sam.and_then(|s| s.site).and_then(|d| self.deployment(d))
                {
                    text!("cb-defend-site", site = d.label())
                } else if r.sam.is_some() {
                    text!("cb-defend-sam", place = name)
                } else {
                    text!("cb-defend", place = name)
                },
                Objective::Defend { raid: r.id },
                x,
                y,
                0,
            );
        }
        // The enemy's AWACS while it is up.
        if let Some(a) = self.awacs.clone().filter(|a| a.side == side.enemy()) {
            add(
                self,
                MissionKind::Awacs,
                text!("cb-awacs"),
                Objective::Awacs { tag: a.tag },
                a.x,
                a.y,
                0,
            );
        }
        // The enemy's cargo flights, scheduled or in the air.
        for (title, objective, x, y, threat) in self.cargo_offers(side) {
            add(self, MissionKind::Intercept, title, objective, x, y, threat);
        }
        // Its own cargo flights waiting at the production base, for the cargo jet.
        for (title, objective, x, y, threat) in self.airlift_offers(side) {
            add(self, MissionKind::Airlift, title, objective, x, y, threat);
        }
        // Pilots down behind the lines.
        for d in self.downed.clone() {
            if d.state != DownedState::Waiting {
                continue;
            }
            add(
                self,
                MissionKind::Csar,
                text!("cb-rescue", place = d.name.as_str()),
                Objective::Rescue { downed: d.id },
                d.x,
                d.y,
                0,
            );
        }
        // Air defence units waiting for a new stockpile.
        for (title, objective, x, y) in self.supply_offers() {
            add(self, MissionKind::Resupply, title, objective, x, y, 0);
        }
        // The enemy's TELs out to fire.
        for (title, objective, x, y) in self.tel_hunts() {
            add(self, MissionKind::Cas, title, objective, x, y, 1);
        }
        // The cargo of the new air defence sites.
        for (title, objective, x, y) in self.logistics_offers() {
            add(self, MissionKind::Logistics, title, objective, x, y, 0);
        }
        let front = self.front(side);
        let sead = self.sead_targets(&front);
        for &pid in &front {
            let p = self.places[pid as usize].clone();
            let threat = self.threat_of(pid, Some(view));
            let (x, y, name) = (p.x, p.y, p.name.clone());
            if !p.intel(now) {
                let object = p.airfield.or(p.members.first().copied()).unwrap_or(0);
                add(
                    self,
                    MissionKind::Recon,
                    text!("cb-recon", place = name.as_str()),
                    Objective::Recon { place: pid, object },
                    x,
                    y,
                    threat,
                );
            }
            if let Some((title, o, sx, sy, threat)) =
                sead.iter().find(|g| g.0 == pid).and_then(|g| self.sead_offer(view, g))
            {
                add(self, MissionKind::Sead, title, o, sx, sy, threat);
            }
            let aaa = self.guns_near(view, x, y, p.owner);
            if !aaa.is_empty() {
                add(
                    self,
                    MissionKind::Cas,
                    text!("cb-cas", place = name.as_str()),
                    Objective::Cas { place: pid, aaa },
                    x,
                    y,
                    threat,
                );
            }
            if let Some(a) = p.airfield.filter(|&a| self.site(a).is_some_and(Site::alive)) {
                add(
                    self,
                    MissionKind::Strike,
                    text!("cb-strike", place = name.as_str()),
                    Objective::Strike { place: pid, airfield: a },
                    x,
                    y,
                    threat,
                );
            }
            if !self.active_insertion(pid) && self.insertion_base(side, x, y).is_some() {
                add(
                    self,
                    MissionKind::Insertion,
                    text!("cb-insertion", place = name.as_str()),
                    Objective::Insertion { place: pid },
                    x,
                    y,
                    threat,
                );
            }
        }
        // Deep strikes on the enemy's rear: its cities (the materiel it fights with), else its
        // airfields.
        for pid in self.deep_targets(&front) {
            let p = self.places[pid as usize].clone();
            let threat = self.threat_of(pid, Some(view));
            let city = p
                .members
                .iter()
                .copied()
                .find(|&m| self.site(m).is_some_and(|s| s.kind == SiteKind::City && s.alive()));
            let airfield = p.airfield.filter(|&a| self.site(a).is_some_and(Site::alive));
            if let Some(object) = city {
                add(
                    self,
                    MissionKind::Interdiction,
                    text!("cb-interdiction", place = p.name.as_str()),
                    Objective::Interdict { place: pid, object },
                    p.x,
                    p.y,
                    threat,
                );
            } else if let Some(a) = airfield {
                add(
                    self,
                    MissionKind::Interdiction,
                    text!("cb-deep-strike", place = p.name.as_str()),
                    Objective::Strike { place: pid, airfield: a },
                    p.x,
                    p.y,
                    threat,
                );
            }
        }
        // The enemy's forward batteries, once their guns stand.
        for b in self.batteries.clone() {
            let aaa: Vec<u32> =
                self.guns_within(view, b.x, b.y, side.enemy(), BATTERY_RADIUS).collect();
            if aaa.is_empty() {
                continue;
            }
            let threat = aaa.len() as i32;
            add(
                self,
                MissionKind::Cas,
                text!("cb-cas-battery", place = b.name.as_str()),
                Objective::Battery { battery: b.id, aaa },
                b.x,
                b.y,
                threat,
            );
        }
        // The enemy's strategic facilities.
        for (title, objective, x, y, threat) in self.facility_offers(side, view) {
            add(self, MissionKind::Interdiction, title, objective, x, y, threat);
        }
        // The armour columns: the enemy's to stop, ours to clear the way for.
        let moving: Vec<u32> = self.convoys.iter().filter(|v| v.active()).map(|v| v.id).collect();
        for v in self.convoys.clone().into_iter().filter(Convoy::active) {
            let p = &self.places[v.place as usize];
            let (name, px, py) = (p.name.clone(), p.x, p.y);
            if v.side == side.enemy() {
                let aaa: Vec<u32> = (0..view.units.len() as u32)
                    .filter(|&k| {
                        let u = &view.units[k as usize];
                        u.convoy == v.id && u.alive
                    })
                    .collect();
                if aaa.is_empty() {
                    continue;
                }
                let threat = v.units.iter().filter(|&&u| u == ConvoyUnit::Escort).count() as i32;
                add(
                    self,
                    MissionKind::Cas,
                    text!("cb-cas-armour", place = name.as_str()),
                    Objective::Armour { convoy: v.id, aaa },
                    v.at.0,
                    v.at.1,
                    threat,
                );
            } else {
                let aaa: Vec<u32> = (0..view.units.len() as u32)
                    .filter(|&k| {
                        let u = &view.units[k as usize];
                        u.alive
                            && u.side == v.side.enemy()
                            && u.facility.is_none()
                            && !moving.contains(&u.convoy)
                            && dist(u.x - px, u.y - py) <= GARRISON_RADIUS
                    })
                    .collect();
                if aaa.is_empty() {
                    continue;
                }
                let threat = aaa.len() as i32;
                add(
                    self,
                    MissionKind::Cas,
                    text!("cb-cas-support", place = name.as_str()),
                    Objective::Support { convoy: v.id, place: v.place, aaa },
                    px,
                    py,
                    threat,
                );
            }
        }
        // Escorts for the insertions under way.
        for ins in self.insertions.clone() {
            if ins.side != side
                || !matches!(ins.state, InsertionState::Pending { .. } | InsertionState::Enroute)
            {
                continue;
            }
            let p = &self.places[ins.place as usize];
            let (x, y, name) = (p.x, p.y, p.name.clone());
            let threat = self.threat_of(ins.place, Some(view));
            add(
                self,
                MissionKind::Escort,
                text!("cb-escort", place = name),
                Objective::Escort { insertion: ins.id },
                x,
                y,
                threat,
            );
        }
        // Enemy ships near friendly places.
        let mut ships: Vec<(ObjectId, i32, i32, i32)> = self
            .sites
            .iter()
            .filter(|s| s.kind == SiteKind::Ship && s.side == side.enemy() && s.alive())
            .filter_map(|s| {
                let d = self.blue_places().map(|p| dist(p.x - s.x, p.y - s.y)).min()?;
                (d <= SHIP_RANGE).then_some((s.object, s.x, s.y, d))
            })
            .collect();
        ships.sort_by_key(|s| s.3);
        for &(ship, x, y, _) in ships.iter().take(2) {
            add(
                self,
                MissionKind::AntiShip,
                text!("cb-anti-ship"),
                Objective::AntiShip { ship },
                x,
                y,
                0,
            );
        }
        // A submarine reported closing on a friendly carrier group: the Seahawks' hunt.
        let carriers: Vec<(ObjectId, i32, i32)> = self
            .sites
            .iter()
            .filter(|s| s.kind == SiteKind::Carrier && s.side == side && s.alive())
            .map(|s| (s.object, s.x, s.y))
            .collect();
        for &(carrier, x, y) in carriers.iter().take(1) {
            add(self, MissionKind::Asw, text!("cb-asw"), Objective::Asw { carrier }, x, y, 0);
            // Attack boats reported racing in at it: the gunships' work (its own Phalanx
            // mounts stop only so many).
            let o = Objective::FleetDefence { carrier };
            add(self, MissionKind::FleetDefence, text!("cb-fleet-defence"), o, x, y, 0);
        }
        // Without a carrier, a narrow sea's: a submarine slipping out past the line between
        // two friendly bases on its shores.
        if carriers.is_empty() {
            for &(code, a, b) in ASW_BARRIERS {
                if self.setup.theater_code != code {
                    continue;
                }
                let base = |n: &str| {
                    self.sites
                        .iter()
                        .find(|s| s.kind == SiteKind::Airfield && s.name == n && s.alive())
                        .filter(|s| self.owner(s.object) == Some(side))
                        .map(|s| (s.object, s.x, s.y))
                };
                let (Some(a), Some(b)) = (base(a), base(b)) else { continue };
                let title = text!(
                    "cb-asw-barrier",
                    a = self.site(a.0).map_or(String::new(), |s| s.name.clone()),
                    b = self.site(b.0).map_or(String::new(), |s| s.name.clone())
                );
                let objective = Objective::Barrier { a: a.0, b: b.0 };
                add(self, MissionKind::Asw, title, objective, (a.1 + b.1) / 2, (a.2 + b.2) / 2, 0);
            }
        }
        // CAP: where enemy fighters are near friendly places or insertions, else over the
        // friendly place nearest the front.
        let mut guarded: Vec<(i32, i32, Text)> = self
            .blue_places()
            .map(|p| (p.x, p.y, Text::raw(p.name.clone())))
            .chain(
                self.insertions.iter().filter(|i| i.state == InsertionState::Enroute).filter_map(
                    |i| {
                        let s = self.site(i.target)?;
                        Some((s.x, s.y, text!("cb-insertion-of", place = s.name.as_str())))
                    },
                ),
            )
            .collect();
        let threatened: Vec<(i32, i32, Text)> = guarded
            .iter()
            .filter(|g| {
                view.flights
                    .iter()
                    .any(|f| f.side == side.enemy() && dist(f.x - g.0, f.y - g.1) < CAP_TRIGGER)
            })
            .cloned()
            .collect();
        let caps = if threatened.is_empty() {
            front
                .first()
                .map(|&f| {
                    let (fx, fy) = (self.places[f as usize].x, self.places[f as usize].y);
                    guarded.sort_by_key(|g| dist(g.0 - fx, g.1 - fy));
                    guarded.into_iter().take(1).collect()
                })
                .unwrap_or_default()
        } else {
            threatened.into_iter().take(2).collect::<Vec<_>>()
        };
        for (x, y, name) in caps {
            add(
                self,
                MissionKind::Cap,
                text!("cb-cap", place = name),
                Objective::Cap { x, y },
                x,
                y,
                0,
            );
        }
        // SEAD on the SAM sites nearest the friendly places off the front (deeper, or
        // standing alone; the front's are offered with its places).
        for g in sead.iter().filter(|g| !front.contains(&g.0)) {
            if let Some((title, o, sx, sy, threat)) = self.sead_offer(view, g) {
                add(self, MissionKind::Sead, title, o, sx, sy, threat);
            }
        }
        // Only what the era's aircraft fly (an anti-submarine hunt needs the Seahawk).
        let era = self.setup.era;
        if !self.setup.any_aircraft {
            offers.retain(|o| o.kind.suited().iter().any(|a| era.allows(a.years())));
        }
        // Too many: the urgent ones stay, the front's furthest places go first.
        let board_size = self.board_size();
        if offers.len() > board_size {
            // The SEAD on the SAM sites nearest the friendly places stays with the urgent ones
            // (the AI flies only what is on the board).
            let mut sead: Vec<(i32, usize)> = (0..offers.len())
                .filter_map(|k| match &offers[k].objective {
                    Objective::Sead { sites, .. } => Some((self.sam_reach(sites), k)),
                    _ => None,
                })
                .collect();
            sead.sort_unstable();
            sead.truncate(SEAD_OFFERS_KEPT);
            let rank = |k: usize| match offers[k].kind {
                _ if sead.iter().any(|s| s.1 == k) => 2,
                // Near the bases for the helicopters, when nothing else is.
                _ if matches!(offers[k].objective, Objective::Battery { .. }) => 2,
                // An enemy column on its way, our own one in a fight.
                _ if matches!(offers[k].objective, Objective::Armour { .. }) => 0,
                _ if matches!(offers[k].objective, Objective::Support { .. }) => 1,
                MissionKind::Intercept
                | MissionKind::Defend
                | MissionKind::Csar
                | MissionKind::Awacs
                | MissionKind::Resupply => 0,
                MissionKind::Escort | MissionKind::Logistics | MissionKind::Airlift => 1,
                // The carrier group's only hunt, for the only aircraft that flies it.
                MissionKind::Asw => 1,
                // The carrier group's own defence against the attack boats.
                MissionKind::FleetDefence => 2,
                MissionKind::Interdiction => 2,
                MissionKind::Cap | MissionKind::AntiShip => 3,
                _ => 4 + front_index(&front, &offers[k].objective),
            };
            let mut keep: Vec<usize> = (0..offers.len()).collect();
            keep.sort_by_key(|&k| rank(k));
            keep.truncate(board_size);
            keep.sort_unstable();
            offers = keep.into_iter().map(|k| offers[k].clone()).collect();
        }
        // The players' frags on top, never trimmed: one the campaign posted as well goes
        // (the frag takes its place).
        let frags = self.frag_offers(view);
        offers.retain(|o| !self.frags.iter().any(|f| f.matches(o)));
        offers.extend(frags);
        // A resupply or a load of cargo is flown from the nearest airfield.
        for o in offers
            .iter_mut()
            .filter(|o| matches!(o.kind, MissionKind::Resupply | MissionKind::Logistics))
        {
            if let Some(b) = self.supply_base(o.x, o.y) {
                o.base = b;
            }
        }
        let changed = offers != self.board;
        self.board = offers;
        changed
    }
}

/// What flies a raid, for the news (message id).
fn raid_name(r: &Raid) -> &'static str {
    match (r.side, r.drones) {
        (Side::Blue, _) => "cl-raid-ai-sead",
        (_, true) => "cl-raid-drones",
        _ if r.sam.is_some() => "cl-raid-sead",
        _ => "cl-raid-strike",
    }
}

/// Where an offer's place is on the front (nearest first; past the end: not on it).
fn front_index(front: &[PlaceId], o: &Objective) -> usize {
    let place = match *o {
        Objective::Recon { place, .. }
        | Objective::Sead { place, .. }
        | Objective::Cas { place, .. }
        | Objective::Strike { place, .. }
        | Objective::Support { place, .. }
        | Objective::Insertion { place } => place,
        _ => return front.len(),
    };
    front.iter().position(|&p| p == place).unwrap_or(front.len())
}

/// What identifies an offer across rebuilds.
fn objective_key(o: &Objective) -> (u8, i64) {
    match *o {
        Objective::Recon { place, .. } => (0, place as i64),
        Objective::Sead { place, .. } => (1, place as i64),
        Objective::Cas { place, .. } => (2, place as i64),
        Objective::Strike { place, .. } => (3, place as i64),
        Objective::AntiShip { ship } => (4, ship as i64),
        // CAP points snap to a 20 km grid.
        Objective::Cap { x, y } => (5, ((x / 0x500) as i64) << 16 | (y / 0x500) as i64),
        Objective::Escort { insertion } => (6, insertion as i64),
        Objective::Insertion { place } => (7, place as i64),
        Objective::Intercept { insertion } => (8, insertion as i64),
        Objective::Defend { raid } => (9, raid as i64),
        Objective::Interdict { object, .. } => (10, object as i64),
        Objective::Rescue { downed } => (11, downed as i64),
        Objective::Awacs { tag } => (12, tag as i64),
        Objective::Battery { battery, .. } => (13, battery as i64),
        Objective::Resupply { request } => (14, request as i64),
        Objective::Logistics { site, leg } => (15, (site as i64) << 8 | leg as i64),
        Objective::Armour { convoy, .. } => (16, convoy as i64),
        Objective::Support { convoy, .. } => (17, convoy as i64),
        Objective::Cargo { tag } => (18, tag as i64),
        Objective::Airlift { run } => (19, run as i64),
        Objective::Asw { carrier } => (20, carrier as i64),
        Objective::Barrier { a, b } => (21, (a as i64) << 16 | b as i64),
        Objective::FleetDefence { carrier } => (22, carrier as i64),
        Objective::Facility { facility, .. } => (23, facility as i64),
    }
}
