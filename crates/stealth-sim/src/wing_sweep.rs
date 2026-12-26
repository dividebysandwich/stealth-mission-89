//! The wingmen's standing orders to attack ([`Sweep`]): "engage ground" (whatever of the enemy's
//! stands or drives round their lead), "engage air" (his aircraft) and "engage target type" (more
//! of what their lead has targeted, near it: tanks, air defences, trucks, ships, buildings,
//! aircraft of that kind). A wingman told so goes for one target after the other, the nearest
//! first and not the ones his mates (or, on "engage ground", their lead) are after, until there is nothing left in reach or nothing
//! left to attack it with; then he comes back to his station.

use serde::{Deserialize, Serialize};

use crate::aaa::GroundKind;
use crate::campaign::Role;
use crate::math::approx;
use crate::types::*;
use crate::wingman::{Wing, WingCmd, WingOrder, WingReply, wing_tag};
use crate::{AircraftKind, Sim};

/// "Engage ground" takes what is this close to the lead (map units, 20 km).
const GROUND_REACH: i32 = 0x500;
/// "Engage target type" takes ground targets this close to the lead's target (10 km).
const KIND_REACH: i32 = 0x280;
/// The lead's designated point is on a target this close to it (1 km).
const MARKED: i32 = 0x40;
/// "Engage ground" leaves the lead what is this close to the point he designates (150 m).
const LEADS_OWN: i32 = 0xA;
/// Told to engage one kind of aircraft it still fights off any other this close to its lead.
const SELF_DEFENCE: i32 = 0x100;

/// What a ground target is to "engage target type".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetKind {
    /// Tanks and infantry fighting vehicles.
    Armour,
    /// SAM sites and vehicles, guns, MANPADS teams.
    AirDefence,
    /// Trucks and other soft vehicles, missile launchers.
    Vehicle,
    Ship,
    Structure,
}

impl TargetKind {
    pub fn of(k: GroundKind) -> Self {
        if k.armour() {
            Self::Armour
        } else if k.ship() {
            Self::Ship
        } else if k.structure() {
            Self::Structure
        } else if k.supply() || k.missile_launcher() {
            Self::Vehicle
        } else {
            Self::AirDefence
        }
    }
}

/// A wingman's standing order to attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sweep {
    /// The enemy's ground targets round its lead.
    Ground,
    /// The enemy's aircraft round its lead.
    Air,
    /// Ground targets of a kind round a point (map units).
    Kind(TargetKind, (i32, i32)),
    /// Aircraft of a kind round its lead.
    AirKind(AircraftKind),
}

impl Sweep {
    /// It goes for aircraft.
    pub fn air(self) -> bool {
        matches!(self, Sweep::Air | Sweep::AirKind(_))
    }
}

/// A ground target: a ground unit, or a world object (a SAM site, a ship, a building).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prey {
    Unit(usize),
    Object(usize),
}

/// What a lead has targeted ([`Sim::lead_target`]).
type LeadAim = (Option<usize>, Option<usize>, Option<(i32, i32)>);

struct Candidate {
    prey: Prey,
    at: (i32, i32),
    /// A radar an anti-radiation missile homes on.
    radar: bool,
}

/// What a wingman sweeping the ground does next.
enum Next {
    /// Attacks this, with an anti-radiation missile (true) or its ground weapons.
    Attack(Candidate, bool),
    /// Everything in reach is being attacked: it waits what comes of it.
    Wait,
    /// Nothing there.
    Clear,
    /// Nothing left to attack it with.
    Winchester,
}

impl Sim {
    /// The kind of world object `o` (an airfield is none).
    fn object_target_kind(&self, o: usize) -> Option<TargetKind> {
        if let Some(k) = self.carrier_of(o) {
            return self.units.get(k).map(|u| TargetKind::of(u.kind));
        }
        let ob = self.objects.get(o)?;
        if ob.flags & (oflags::AIRFIELD | oflags::CARRIER) != 0 {
            None
        } else if ob.flags & oflags::SHIP != 0 {
            Some(TargetKind::Ship)
        } else if ob.unit_type != 0 {
            Some(TargetKind::AirDefence)
        } else {
            Some(TargetKind::Structure)
        }
    }

    /// The enemy's ground targets still standing within `reach` of `at`.
    fn ground_candidates(&self, at: (i32, i32), reach: i32) -> Vec<(TargetKind, Candidate)> {
        let near = |x: i32, y: i32| approx(x - at.0, y - at.1) < reach;
        // (What has a world object of its own is that.)
        let units = self.units.iter().enumerate().filter(|&(k, u)| {
            !u.destroyed && near(u.x, u.y) && !self.aaa_blue(k) && self.carried_by(k).is_none()
        });
        let units = units.map(|(k, u)| {
            let c = Candidate { prey: Prey::Unit(k), at: (u.x, u.y), radar: u.kind.emits() };
            (TargetKind::of(u.kind), c)
        });
        let objects = self.objects.iter().enumerate().skip(1).filter(|&(_, o)| {
            const NOT: i32 = oflags::FRIENDLY | oflags::NEUTRAL | oflags::DESTROYED | oflags::FARP;
            o.flags & NOT == 0 && (o.x, o.y) != (0, 0) && near(o.x, o.y)
        });
        let objects = objects.filter_map(|(i, o)| {
            let c = Candidate { prey: Prey::Object(i), at: (o.x, o.y), radar: o.unit_type != 0 };
            Some((self.object_target_kind(i)?, c))
        });
        units.chain(objects).collect()
    }

    /// World object `o` is a target of pilot `lead`'s mission.
    fn mission_object(&self, lead: u8, o: usize) -> bool {
        let targets = self.pilot_ref(lead as usize).targets;
        targets.iter().any(|t| t.mission_type == 2 && t.object == o as i32)
    }

    /// What `sweep` finds on the ground, for wingman `w`.
    fn sweep_finds(&self, w: &Wing, sweep: Sweep) -> Vec<Candidate> {
        let p = &self.pilot_ref(w.lead as usize).p;
        let all = match sweep {
            Sweep::Ground => self.ground_candidates((p.mx, p.my), GROUND_REACH),
            Sweep::Kind(_, at) => self.ground_candidates(at, KIND_REACH),
            Sweep::Air | Sweep::AirKind(_) => Vec::new(),
        };
        // (Round its lead it leaves the towns alone: of the theater's buildings only the
        // mission's targets.)
        let wanted = |(k, c): &(TargetKind, Candidate)| match (sweep, c.prey) {
            (Sweep::Kind(kind, _), _) => *k == kind,
            (_, Prey::Object(o)) => *k != TargetKind::Structure || self.mission_object(w.lead, o),
            _ => true,
        };
        all.into_iter().filter(wanted).map(|(_, c)| c).collect()
    }

    /// Another wingman of the flight is after `prey`, or a missile of the side on its way to it.
    fn prey_taken(&self, w: &Wing, prey: Prey) -> bool {
        let Some(c) = self.campaign.as_ref() else { return false };
        let shot = c.missiles.iter().any(|m| {
            m.blue
                && match prey {
                    Prey::Unit(k) => m.ground == Some(k) && m.ground_aaa,
                    Prey::Object(o) => m.ground == Some(o) && !m.ground_aaa,
                }
        });
        shot || c.flights.iter().flatten().any(|f| {
            f.wing.is_some_and(|o| (o.lead, o.slot) != (w.lead, w.slot))
                && f.strike.is_some_and(|s| match prey {
                    Prey::Unit(k) if f.strike_unit => {
                        c.cas_units.iter().any(|(t, u)| *t == f.tag && u.contains(&(k as u16)))
                    }
                    Prey::Unit(k) => f.strike_aaa && s == k as i32,
                    Prey::Object(o) => !f.strike_aaa && !f.strike_unit && s == o as i32,
                })
        })
    }

    /// `prey` is what the lead has locked or designated himself (`lead_target`): his to attack.
    fn prey_of_lead(&self, prey: &Candidate, lead: LeadAim) -> bool {
        let (_, object, point) = lead;
        match prey.prey {
            Prey::Object(o) if object == Some(o) => true,
            _ => point.is_some_and(|p| approx(prey.at.0 - p.0, prey.at.1 - p.1) < LEADS_OWN),
        }
    }

    /// The next ground target of flight unit `i`, wingman `w`, whose lead aims at `lead`.
    fn sweep_next(&self, i: usize, w: &Wing, sweep: Sweep, lead: LeadAim) -> Next {
        let found = self.sweep_finds(w, sweep);
        if found.is_empty() {
            return Next::Clear;
        }
        let harm = |c: &Candidate| c.radar && w.harms > 0;
        let u = &self.flights[i];
        let mut able = false;
        let best = found
            .into_iter()
            .filter(|c| harm(c) || w.ground > 0)
            .inspect(|_| able = true)
            .filter(|c| !self.prey_taken(w, c.prey))
            .filter(|c| sweep != Sweep::Ground || !self.prey_of_lead(c, lead))
            .min_by_key(|c| approx(c.at.0 - u.x, c.at.1 - u.y));
        match best {
            Some(c) => {
                let harm = harm(&c);
                Next::Attack(c, harm)
            }
            None if able => Next::Wait,
            None => Next::Winchester,
        }
    }

    /// Wingman `w` (flight unit `i`) with a standing order for ground targets: it sets off for
    /// the next (true), or, with nothing left to do, drops the order.
    pub(crate) fn sweep_ground(&mut self, i: usize, w: &mut Wing) -> bool {
        let Some(sweep) = w.sweep.filter(|s| !s.air()) else { return false };
        let lead = self.lead_target(w.lead);
        match self.sweep_next(i, w, sweep, lead) {
            Next::Attack(c, harm) => {
                w.order = if harm { WingOrder::Sams } else { WingOrder::Engage };
                self.attack_prey(i, &c, harm, w.order);
                true
            }
            Next::Wait => false,
            Next::Clear | Next::Winchester => {
                w.sweep = None;
                false
            }
        }
    }

    fn attack_prey(&mut self, i: usize, c: &Candidate, harm: bool, order: WingOrder) {
        match c.prey {
            Prey::Object(o) => self.wing_strike(i, Some(o), c.at, order),
            Prey::Unit(_) => self.wing_strike(i, None, c.at, order),
        }
        let Some(cs) = self.campaign.as_mut() else { return };
        let Some(Some(f)) = cs.flights.get_mut(i) else { return };
        match c.prey {
            Prey::Object(_) => {}
            Prey::Unit(k)
                if harm || TargetKind::of(self.units[k].kind) == TargetKind::Structure =>
            {
                f.strike = Some(k as i32);
                f.strike_aaa = true;
                f.strike_unit = false;
                if let Some(w) = f.wing.as_mut().filter(|_| !harm) {
                    w.shot = w.ground_shot(true);
                }
            }
            Prey::Unit(k) => cs.cas_units.push((f.tag, vec![k as u16])),
        }
    }

    /// The ground unit wingman flight `i` was sent after (none: it attacks a point or object).
    pub(crate) fn wing_unit(&self, i: usize) -> Option<usize> {
        let c = self.campaign.as_ref()?;
        let f = c.flights.get(i)?.as_ref()?;
        let s = f.strike?;
        if f.strike_aaa {
            return Some(s as usize);
        }
        let listed = c.cas_units.iter().find(|(t, _)| *t == f.tag).filter(|_| f.strike_unit);
        listed.and_then(|(_, u)| u.first()).map(|&k| k as usize)
    }

    /// Enemy aircraft `j`, `d` map units from wingman `w`'s lead, is one it goes for.
    pub(crate) fn wing_takes(&self, w: &Wing, j: usize, d: i32) -> bool {
        match w.sweep {
            Some(Sweep::AirKind(k)) => {
                d < SELF_DEFENCE || self.aircraft_kind(self.flights[j].spec) == k
            }
            _ => true,
        }
    }

    /// An enemy aircraft of wingman `w`'s standing order `sweep` is in reach of its lead.
    pub(crate) fn sweep_air_left(&self, w: &Wing, sweep: Sweep) -> bool {
        let p = &self.pilot_ref(w.lead as usize).p;
        (0..self.flights.len()).any(|j| {
            let u = &self.flights[j];
            approx(u.x - p.mx, u.y - p.my) < crate::wingman::ENGAGE_BUBBLE
                && self.wing_enemy(j)
                && match sweep {
                    Sweep::AirKind(k) => self.aircraft_kind(u.spec) == k,
                    _ => true,
                }
        })
    }

    /// The standing order of a radio call to pilot `lead`'s wingman; for "engage target type"
    /// what the lead has locked or designated decides (None: nothing).
    fn sweep_for(&mut self, lead: u8, cmd: WingCmd) -> Option<Sweep> {
        match cmd {
            WingCmd::Ground => return Some(Sweep::Ground),
            WingCmd::Air => return Some(Sweep::Air),
            _ => {}
        }
        let (air, ground, point) = self.lead_target(lead);
        if let Some(j) = air {
            return Some(Sweep::AirKind(self.aircraft_kind(self.flights[j].spec)));
        }
        // (His last target just destroyed still says what kind he is after.)
        if let Some(o) = ground.filter(|&o| self.objects[o].flags & oflags::FRIENDLY == 0)
            && let Some(kind) = self.object_target_kind(o)
        {
            return Some(Sweep::Kind(kind, (self.objects[o].x, self.objects[o].y)));
        }
        let at = point?;
        self.ground_candidates(at, MARKED)
            .into_iter()
            .min_by_key(|(_, c)| approx(c.at.0 - at.0, c.at.1 - at.1))
            .map(|(kind, c)| Sweep::Kind(kind, c.at))
    }

    /// "Engage ground", "engage air", "engage target type" to flight unit `i`.
    pub(crate) fn wing_sweep(&mut self, lead: u8, i: usize, cmd: WingCmd, w: &Wing) -> WingReply {
        let Some(sweep) = self.sweep_for(lead, cmd) else { return WingReply::NoTarget };
        if sweep.air() {
            let (missiles, spec) =
                (self.campaign_flight(i).map_or(0, |f| f.loadout.missiles()), self.flights[i].spec);
            if missiles == 0 && !self.ai_has_gun(spec) {
                return WingReply::NoMissiles;
            }
            if !self.sweep_air_left(w, sweep) {
                return WingReply::NoTarget;
            }
        } else {
            let aim = self.lead_target(lead);
            match self.sweep_next(i, w, sweep, aim) {
                Next::Clear => return WingReply::NoTarget,
                Next::Winchester => return WingReply::Winchester,
                Next::Attack(..) | Next::Wait => {}
            }
        }
        // What it was doing it drops; it sets off with the next frame.
        self.wing_rejoin(i);
        if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
            f.role = Role::Fighter;
            if let Some(fw) = f.wing.as_mut() {
                fw.sweep = Some(sweep);
            }
        }
        WingReply::Engaging
    }

    /// Forget the ground units wingman flight `i` was sent after.
    pub(crate) fn drop_wing_units(&mut self, i: usize) {
        if let Some(c) = self.campaign.as_mut()
            && let Some(w) = c.flights[i].and_then(|f| f.wing)
        {
            let tag = wing_tag(w.lead, w.slot);
            c.cas_units.retain(|(t, _)| *t != tag);
        }
    }
}
