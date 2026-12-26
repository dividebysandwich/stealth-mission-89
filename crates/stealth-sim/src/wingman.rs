//! The player's AI wingmen (up to [`MAX_WINGMEN`]): aircraft of his own type that take off with
//! him in a stagger (or join him once he is up) and fly formation on him (a V, or in trail), defends him and itself against the enemy's
//! aircraft and (with anti-radiation missiles: HARMs, Shrikes, Sidearms) the SAM sites that fire
//! at them, and takes his radio calls: engage my target, engage SAMs (the site firing at them,
//! else the best radar ahead), cover me, rejoin, RTB, go trail / spread, and the standing orders
//! to engage ground, air or a type of target ([`crate::wing_sweep`]).
//!
//! It is one of the campaign's AI flights (in a single mission too, hosted by the campaign's
//! bookkeeping as an escort is, [`Sim::launch_escorts`]), with a [`Wing`] that says whose
//! wingman it is and what it was told. Its missiles come from its lead's air-to-air stores, its
//! anti-radiation shots from his anti-radiation missiles and its attacks on the ground from his
//! other stores.
//!
//! Close to its station it keeps it as a formation pilot does: on the station point, moving
//! with its lead ([`Sim::keep_station`]); farther off (joining up, after a fight) it flies there
//! as the AI flies anywhere. Attacking, or defending against a missile it has seen, it leaves
//! its station and flies as the AI does.
//!
//! On the ground it attacks as its lead would, with what he carries ([`Shot`]): one weapon a
//! run at one target, a missile from a few km, a bomb over it; then it flies out of the fight and
//! comes round for the next.
//!
//! Each wingman has its place in the flight ([`Wing::slot`]: 0 is "Two"): its station in the V
//! (Two on the right, Three on the left, Four right and further out), its place in the stagger
//! on the runway and its turn on the catapults. Radio calls go to the whole flight.

use serde::{Deserialize, Serialize};
use stealth_i18n::text;

use crate::ai_loadout::{AIM9, AIM120, AiLoadout, Seeker, Store};
use crate::ai_missions::AiTask;
use crate::campaign::Role;
use crate::math::{approx, s16};
use crate::types::*;
use crate::wing_sweep::Sweep;
use crate::{AircraftKind, ENEMY_SLOTS, Sim};

/// Campaign tag of pilot `k`'s wingman in slot `n`: this plus `k` plus `n` × 0x100
/// ([`wing_tag`]).
pub const WING_TAG: u32 = 0xE5C1_0000;
/// The most wingmen a pilot takes along (a four-ship).
pub const MAX_WINGMEN: u8 = 3;

/// The campaign tag of pilot `lead`'s wingman in slot `slot`.
pub fn wing_tag(lead: u8, slot: u8) -> u32 {
    WING_TAG + lead as u32 + ((slot as u32) << 8)
}

/// World units per metre.
const WU_PER_M: f64 = 32.0 / crate::aaa::M_PER_MAP;
/// Station off the lead (m: right, back) of the first wingman in the V (each further one this
/// much further out on its side) and in trail (each further one this much further back): a
/// jet's and a helicopter's.
const SPREAD_JET: (f64, f64) = (400.0, 250.0);
const TRAIL_JET: (f64, f64) = (0.0, 1200.0);
const SPREAD_HELI: (f64, f64) = (120.0, 60.0);
const TRAIL_HELI: (f64, f64) = (0.0, 300.0);
/// Within this (m) of its station it keeps it as a formation pilot does (jet, helicopter).
const SNAP_JET: f64 = 1500.0;
const SNAP_HELI: f64 = 250.0;
/// How fast it closes on its station there (1/s), at most this part of its lead's speed and
/// this much more (m/s: a jet, a helicopter).
const STATION_GAIN: f64 = 0.8;
const CLOSE_MAX: f64 = 0.15;
const CLOSE_MIN: f64 = 10.0;
const CLOSE_MIN_HELI: f64 = 15.0;
/// A helicopter wingman farther off flies for where its station will be this long (s, at
/// most) on, this much faster than its lead per wu off it (1/s), up to this part over its own
/// top speed or its lead's (it catches up with a lead faster than the AI's helicopters fly).
const HELI_LEAD_S: f64 = 20.0;
const HELI_CLOSE_GAIN: f64 = 0.05;
const HELI_DASH: f64 = 1.25;
/// It holds its lead's height over the ground, at least this high (altitude units) over the
/// ground under it and these far ahead (m), climbing and sinking at most this fast (units/s).
const HELI_MIN_AGL: i32 = 40;
const HELI_LOOK: [f64; 3] = [0.0, 150.0, 400.0];
const HELI_CLIMB: f64 = 40.0;
/// A helicopter wingman goes for an enemy aircraft only this close to it (map units, unless
/// told to engage it), and only with missiles to fire at it.
pub(crate) const HELI_AIR_REACH: i32 = 0x100;
/// It joins up from this far (m) behind its station (inside [`SNAP_JET`]), once its lead is
/// this high (ft over the ground: a jet, a helicopter).
const JOIN_BACK: f64 = 1200.0;
const JOIN_JET_FT: i32 = 300;
const JOIN_HELI_FT: i32 = 40;
/// The enemy aircraft it goes for round its lead (map units): defending him in formation,
/// covering him, and the target it was told to engage.
const DEFEND_BUBBLE: i32 = 0x200;
const COVER_BUBBLE: i32 = 0x500;
pub(crate) const ENGAGE_BUBBLE: i32 = 0x900;
/// How far (map units) from its lead an enemy SAM site may be for it to go for it.
const SAM_REACH: i32 = 0x800;
/// "Engage SAMs" takes a site this far either side of its lead's heading (BAM, 75°).
const AHEAD: i32 = 0x3555;
/// Map units added to a site's distance when weighing it (sites much closer than this count as
/// about as close), ~6 km.
const SAM_NEAR: i32 = 0x180;
/// Its lead down this long (s): it goes home.
const LEAD_DOWN_SECS: i32 = 20;
/// Attacks it makes with each station of rockets or unguided bombs (at most): several a run.
const SHOTS_PER_STATION: u8 = 2;
/// Seconds from one attack on the ground to the next at least: a jet flies out of the fight
/// and turns back in, a helicopter goes back to its lead's side.
const REATTACK_S: i32 = 25;
const REATTACK_HELI_S: i32 = 8;
/// Where a jet flies to between two attacks: this far from its target (map units, 8 km), this
/// far round it from where it fired (rad): off to the side, after a bomb on past the target.
const EGRESS: f64 = 512.0;
const EGRESS_TURN: f64 = 1.2;
const EGRESS_TURN_BOMB: f64 = 2.4;
/// The heights (viewZ) a jet attacks the ground from: its lead's, between these.
const ATTACK_ALT: (i32, i32) = (crate::campaign::STRIKE_ALT, 5000);
/// A jet under the realistic flight model within this of its lead's heading (rad) flies onto
/// its station and keeps it ([`Formation`]).
const FORM_HEADING: f64 = 1.0;
/// The ground ahead a jet in formation looks at (m) and stays this high over (altitude units).
const FORM_LOOK: [f64; 4] = [0.0, 300.0, 800.0, 1500.0];
const FORM_MIN_AGL: i32 = 80;

/// What the wingman was told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WingOrder {
    /// On its station, fighting off what comes at its lead.
    #[default]
    Formation,
    /// Its lead's target (an aircraft, a ground object or point).
    Engage,
    /// An enemy SAM site with an anti-radiation missile.
    Sams,
    /// Ranges wider round its lead after the enemy's aircraft.
    Cover,
    /// Home to land.
    Rtb,
    /// After the enemy's aircraft within reach of its lead ([`Sweep`]).
    Air,
    /// Between two attacks of its standing order on the ground: flying out, to turn in again.
    Egress,
}

/// What a wingman attacks the ground with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Shot {
    /// An anti-radiation missile ([`Wing::arm`]).
    #[default]
    Arm,
    /// A missile (or rockets) from a few km.
    Missile,
    /// A laser-guided bomb, an unguided one: dropped over the target.
    Guided,
    Bomb,
}

/// Where a jet's station is and how it moves (wu, wu/s: east, south, up).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Formation {
    pub at: [f64; 3],
    pub vel: [f64; 3],
}

/// Where its station is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Form {
    /// Abeam on the right, a little back.
    #[default]
    Spread,
    /// Behind.
    Trail,
}

/// Where the wingman is with its lead: up with him, or on the ground and in the circuit with
/// him ([`crate::wing_ground`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WingPhase {
    /// In the air: formation, its orders.
    #[default]
    Air,
    /// On a carrier's catapult, launched after its lead.
    Catapult,
    /// On the runway with its lead, rolling and lifting off with him.
    Takeoff,
    /// Landing with him: beside him, or behind him on his track.
    Landing,
    /// Stopped after the landing.
    Parked,
    /// On the apron with its lead (started there), taxiing out behind him.
    Taxi,
}

impl WingPhase {
    /// It flies its lead's track ([`crate::wing_ground`]), not as the AI flies.
    pub fn on_track(self) -> bool {
        matches!(
            self,
            WingPhase::Takeoff | WingPhase::Landing | WingPhase::Parked | WingPhase::Taxi
        )
    }
}

/// A wingman's record (its [`crate::campaign::CampaignFlight`]'s).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Wing {
    /// Its lead (pilot id).
    pub lead: u8,
    pub order: WingOrder,
    pub form: Form,
    /// Anti-radiation missiles and ground attacks left.
    pub harms: u8,
    pub ground: u8,
    /// Of the ground attacks, those with laser-guided and with unguided bombs (the others are
    /// missiles).
    #[serde(default)]
    pub guided: u8,
    #[serde(default)]
    pub bombs: u8,
    /// What its attack is made with, and the frames until it makes the next.
    #[serde(default)]
    pub shot: Shot,
    #[serde(default)]
    pub wait: i32,
    /// The missile (type) of its anti-radiation shots: its lead's HARMs, Shrikes or Sidearms (0:
    /// a HARM, as before there were others).
    #[serde(default)]
    pub arm: i32,
    /// The aircraft it was told to engage (flight unit).
    pub air: Option<u16>,
    /// Frames its lead has been on the ground (or out of the world).
    pub lead_down: i32,
    #[serde(default)]
    pub phase: WingPhase,
    /// Its place in the flight (0: "Two", 1: "Three", 2: "Four").
    #[serde(default)]
    pub slot: u8,
    /// Its standing order to attack one target after the other.
    #[serde(default)]
    pub sweep: Option<Sweep>,
}

impl Wing {
    /// What it attacks a target on the ground with: a building with a bomb, anything else with
    /// a missile, as long as it has them.
    pub(crate) fn ground_shot(&self, building: bool) -> Shot {
        let missile = self.ground > self.guided + self.bombs;
        match (missile, self.guided > 0, self.bombs > 0) {
            (true, false, false) => Shot::Missile,
            (true, ..) if !building => Shot::Missile,
            (_, true, _) => Shot::Guided,
            (_, _, true) => Shot::Bomb,
            _ => Shot::Missile,
        }
    }

    /// Its attack made: the weapon is gone.
    fn used(&mut self) {
        match self.shot {
            Shot::Arm => self.harms = self.harms.saturating_sub(1),
            shot => {
                self.ground = self.ground.saturating_sub(1);
                match shot {
                    Shot::Guided => self.guided = self.guided.saturating_sub(1),
                    Shot::Bomb => self.bombs = self.bombs.saturating_sub(1),
                    _ => {}
                }
            }
        }
    }
}

/// A wingman waiting for its lead (on the ground: it starts beside him; in the air: it joins
/// him once he is up).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PendingWing {
    pub lead: u8,
    /// Its place in the flight ([`Wing::slot`]).
    #[serde(default)]
    pub slot: u8,
    /// Its AI aircraft type and home base (object index).
    pub spec: i32,
    pub home: i32,
    /// Its stores (weapon type, rounds per station; none: its lead's when it joins).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stores: Vec<(i32, i32)>,
}

/// A radio call to the wingman.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WingCmd {
    Engage,
    Sams,
    Cover,
    Rejoin,
    Rtb,
    Trail,
    Spread,
    /// The enemy's ground targets round the lead, one after the other.
    Ground,
    /// The enemy's aircraft round him.
    Air,
    /// More of what he has targeted (tanks, air defences, ships, aircraft of a kind).
    Type,
}

impl WingCmd {
    pub const ALL: [WingCmd; 10] = [
        WingCmd::Engage,
        WingCmd::Sams,
        WingCmd::Cover,
        WingCmd::Rejoin,
        WingCmd::Rtb,
        WingCmd::Trail,
        WingCmd::Spread,
        WingCmd::Ground,
        WingCmd::Air,
        WingCmd::Type,
    ];
}

/// The wingman's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WingReply {
    /// Doing it.
    Copy,
    /// Going for the target.
    Engaging,
    /// Nothing locked to engage.
    NoTarget,
    /// No anti-radiation missile left, or no SAM site in reach.
    NoHarm,
    NoSam,
    /// Nothing left to attack the ground with.
    Winchester,
    /// Nothing left to attack aircraft with.
    NoMissiles,
    /// No wingman (not up yet, or gone).
    NoWingman,
}

impl WingReply {
    /// The reply's message id (sim.ftl).
    pub fn id(self) -> &'static str {
        match self {
            WingReply::Copy => "wing-reply-copy",
            WingReply::Engaging => "wing-reply-engaging",
            WingReply::NoTarget => "wing-reply-no-target",
            WingReply::NoHarm => "wing-reply-no-harm",
            WingReply::NoSam => "wing-reply-no-sam",
            WingReply::Winchester => "wing-reply-winchester",
            WingReply::NoMissiles => "wing-reply-no-missiles",
            WingReply::NoWingman => "wing-reply-none",
        }
    }
}

/// The lead's position for station keeping: wu east, wu south, viewZ, heading, speed (wu/s).
#[derive(Debug, Clone, Copy)]
struct Lead {
    wx: f64,
    wy: f64,
    alt: i32,
    heading: i32,
    pitch: i32,
    roll: i32,
    speed: f64,
}

/// The station (m: right of the lead, behind him) of the wingman in slot `slot` in form `form`:
/// in the V Two on the right, Three on the left, Four right again further out and back; in
/// trail one behind the other.
fn station_off(form: Form, heli: bool, slot: u8) -> (f64, f64) {
    let (right, aft) = match (form, heli) {
        (Form::Spread, false) => SPREAD_JET,
        (Form::Trail, false) => TRAIL_JET,
        (Form::Spread, true) => SPREAD_HELI,
        (Form::Trail, true) => TRAIL_HELI,
    };
    match form {
        Form::Spread => {
            let rank = (slot / 2 + 1) as f64;
            let side = if slot % 2 == 0 { 1.0 } else { -1.0 };
            (side * rank * right, rank * aft)
        }
        Form::Trail => (right, (slot + 1) as f64 * aft),
    }
}

/// What a wingman carries for its lead's stores (weapon type, rounds per station): its
/// air-to-air missiles, and in a [`Wing`] its anti-radiation missiles (their missile type the
/// farthest reaching of them) and its attacks on the ground: one with each missile or guided
/// bomb, [`SHOTS_PER_STATION`] with rockets and unguided bombs.
fn wing_stores(sim: &Sim, bays: &[(i32, i32)]) -> (AiLoadout, Wing) {
    let (mut radar, mut ir, mut stingers) = (0, 0, 0);
    let (mut harms, mut ground, mut guided, mut bombs, mut arm) = (0u8, 0u8, 0u8, 0u8, 0);
    for &(w, n) in bays.iter().filter(|b| b.0 >= 0 && b.1 > 0) {
        match w {
            // The Rafale's MICAs, the Typhoon's Meteors and ASRAAMs: flown as the AMRAAM and the
            // Sidewinder.
            1 | MICA_EM_WEAPON | METEOR_WEAPON => radar += n,
            0 | MICA_IR_WEAPON | ASRAAM_WEAPON => ir += n,
            21 => stingers += n,
            HARM_WEAPON | SHRIKE_WEAPON | SIDEARM_WEAPON | ALARM_WEAPON => {
                harms = harms.saturating_add(n as u8);
                let spec = sim.weapon_types.get(w as usize).map_or(0, |t| t.spec as i32);
                if arm == 0 || sim.missile(spec).lock_range > sim.missile(arm).lock_range {
                    arm = spec;
                }
            }
            // The camera, tanks, cargo, paratroopers, decoys and jammers attack nothing.
            16 | 17 | 18 | 27 | 28 | 29 => {}
            _ => {
                let spec = sim.weapon_types.get(w as usize).map_or(0, |t| t.spec as i32);
                let few = SHOTS_PER_STATION.min(n as u8);
                let shots = if crate::rockets::rocket_weapon(w) {
                    few
                } else if spec == 0 {
                    0
                } else {
                    match sim.missile(spec).class {
                        4..=6 => n as u8,
                        28 => {
                            guided = guided.saturating_add(n as u8);
                            n as u8
                        }
                        _ => {
                            bombs = bombs.saturating_add(few);
                            few
                        }
                    }
                };
                ground = ground.saturating_add(shots);
            }
        }
    }
    let mut l = AiLoadout::default();
    l.stores[0] = Store { missile: AIM120, count: radar, seeker: Seeker::Radar };
    l.stores[1] = Store { missile: AIM9, count: ir, seeker: Seeker::Ir };
    l.stores[2] = Store { missile: STINGER_SPEC, count: stingers, seeker: Seeker::Ir };
    (l, Wing { harms, ground, guided, bombs, arm, ..Default::default() })
}

impl Sim {
    /// Pilot `lead` takes a wingman of AI aircraft type `spec`: on the runway with him (it
    /// takes off with him), else it joins him once he is up.
    pub fn request_wingman(&mut self, lead: u8, spec: i32) {
        self.request_wingmen(lead, spec, 1);
    }

    /// Pilot `lead` takes `n` wingmen (at most [`MAX_WINGMEN`]) of AI aircraft type `spec`
    /// with his stores, in place of any still waiting for him.
    pub fn request_wingmen(&mut self, lead: u8, spec: i32, n: u8) {
        self.pending_wing.retain(|p| p.lead != lead);
        for slot in 0..n.min(MAX_WINGMEN) {
            self.request_wingman_with(lead, spec, slot, Vec::new());
        }
    }

    /// Pilot `lead` takes a wingman of AI aircraft type `spec` in slot `slot` of his flight
    /// ([`Wing::slot`]) with its own stores (weapon type, rounds per station: what its base
    /// had for it; none: his).
    pub fn request_wingman_with(&mut self, lead: u8, spec: i32, slot: u8, stores: Vec<(i32, i32)>) {
        if self.campaign.is_none() {
            self.campaign = Some(Box::new(self.campaign_state([0; 4], 0)));
        }
        let slot = slot.min(MAX_WINGMEN - 1);
        self.pending_wing.retain(|p| p.lead != lead || p.slot != slot);
        let home = self.pilot_ref(lead as usize).targets[0].base;
        self.pending_wing.push(PendingWing { lead, slot, spec, home, stores });
        self.pending_wing.sort_by_key(|p| (p.lead, p.slot));
    }

    /// The flight unit of pilot `lead`'s first wingman (alive; the lowest slot).
    pub fn wingman_of(&self, lead: u8) -> Option<usize> {
        self.wingmen_of(lead).first().copied()
    }

    /// The flight units of pilot `lead`'s wingmen (alive), by their slots.
    pub fn wingmen_of(&self, lead: u8) -> Vec<usize> {
        let Some(c) = self.campaign.as_ref() else { return Vec::new() };
        let mut v: Vec<(u8, usize)> = c
            .flights
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                f.and_then(|f| f.wing).filter(|w| w.lead == lead).map(|w| (w.slot, i))
            })
            .collect();
        v.sort();
        v.into_iter().map(|(_, i)| i).collect()
    }

    /// The flight unit of pilot `lead`'s wingman in slot `slot` (alive).
    pub(crate) fn wingman_in(&self, lead: u8, slot: u8) -> Option<usize> {
        let c = self.campaign.as_ref()?;
        c.flights.iter().position(|f| {
            f.is_some_and(|f| f.wing.is_some_and(|w| w.lead == lead && w.slot == slot))
        })
    }

    /// Pilot `lead`'s wingman's record.
    pub fn wing(&self, lead: u8) -> Option<Wing> {
        let i = self.wingman_of(lead)?;
        self.campaign.as_ref()?.flights[i]?.wing
    }

    /// Pilot `lead` still waits for his wingman to join him.
    pub fn wingman_pending(&self, lead: u8) -> bool {
        self.pending_wing.iter().any(|p| p.lead == lead)
    }

    fn lead(&self, k: u8) -> Lead {
        let p = &self.pilot_ref(k as usize).p;
        Lead {
            wx: p.wx as f64,
            wy: (0x10_0000 - p.wy) as f64,
            alt: p.view_z,
            heading: p.heading,
            pitch: p.pitch,
            roll: p.roll,
            speed: p.velocity as f64 / 16.0,
        }
    }

    /// The station (wu east, wu south, viewZ) of aircraft type `spec` in slot `slot` and form
    /// `form` on `l`, `back` m further behind.
    fn station(&self, l: &Lead, form: Form, spec: i32, slot: u8, back: f64) -> (f64, f64, i32) {
        let heli = self.aircraft_kind(spec) == AircraftKind::Helicopter;
        let (right, aft) = station_off(form, heli, slot);
        let h = (l.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        // Forward is east sin h, south -cos h; right is east cos h, south sin h.
        let (fe, fs) = (h.sin(), -h.cos());
        let (re, rs) = (h.cos(), h.sin());
        let aft = (aft + back) * WU_PER_M;
        let right = right * WU_PER_M;
        (l.wx + re * right - fe * aft, l.wy + rs * right - fs * aft, l.alt)
    }

    /// The lead on the runway: the wingman starts beside him. In the air and high enough: the
    /// wingman joins him.
    fn join_wingmen(&mut self) {
        let mut k = 0;
        while k < self.pending_wing.len() {
            let p = self.pending_wing[k].clone();
            let pilot = self.pilot_ref(p.lead as usize);
            if pilot.id != p.lead || pilot.absent || pilot.eject != 0 {
                k += 1;
                continue;
            }
            if pilot.on_ground {
                if self.spawn_wingman_on_ground(&p) {
                    self.pending_wing.remove(k);
                } else {
                    k += 1;
                }
                continue;
            }
            let heli = self.aircraft_kind(p.spec) == AircraftKind::Helicopter;
            let high = if heli { JOIN_HELI_FT } else { JOIN_JET_FT };
            if pilot.on_ground || pilot.p.height < high {
                k += 1;
                continue;
            }
            self.pending_wing.remove(k);
            let l = self.lead(p.lead);
            let at = self.station(&l, Form::Spread, p.spec, p.slot, JOIN_BACK);
            self.spawn_wingman_at(p, Some(at));
        }
    }

    /// Wingman `p` joins its lead at `at` (wu east, south, viewZ; none: where he is, for its
    /// place on the ground to be set).
    pub(crate) fn spawn_wingman_at(
        &mut self,
        p: PendingWing,
        at: Option<(f64, f64, i32)>,
    ) -> usize {
        let l = self.lead(p.lead);
        let (wx, wy, alt) = at.unwrap_or((l.wx, l.wy, l.alt));
        let t = self.ac_type(p.spec).clone();
        let i = self.campaign_slot();
        let (wx, wy) = (wx.round() as i32, wy.round() as i32);
        let heli = t.kind == AircraftKind::Helicopter;
        let speed = l.speed.round() as i32;
        let mut u = FlightUnit {
            spec: p.spec,
            wx,
            wy,
            x: (wx >> 5),
            y: (wy >> 5),
            alt: alt.max(20),
            heading: s16(l.heading),
            speed: speed.max(if heli { 1 } else { t.max_speed as i32 / 2 }),
            flags: fflags::EXISTS | fflags::AIRBORNE,
            wp: p.home,
            // Fuel for the whole mission (as an escort's): the longest the timer runs.
            timer: 0x7FFF,
            ..Default::default()
        };
        let bays = if p.stores.is_empty() {
            self.pilot_ref(p.lead as usize).bays.clone()
        } else {
            p.stores.clone()
        };
        let (loadout, wing) = wing_stores(self, &bays);
        let tag = wing_tag(p.lead, p.slot);
        let mut f =
            self.mission_flight(p.spec, AiTask::Patrol(u.x, u.y), tag, true, p.home as usize);
        f.loadout = loadout;
        let slot = p.slot;
        f.wing = Some(Wing { lead: p.lead, slot, ..wing });
        u.missile = f.classic_missile();
        self.flights[i] = u;
        if self.ai_flight.len() > i {
            self.ai_flight[i] = Default::default();
        }
        self.campaign.as_mut().expect("campaign").flights[i] = Some(f);
        if at.is_some() {
            let back = self.pl.id as usize;
            self.activate(p.lead as usize);
            self.msg(match slot {
                0 => text!("wing-joined"),
                1 => text!("wing-joined-3"),
                _ => text!("wing-joined-4"),
            });
            self.activate(back);
        }
        i
    }

    /// Test aid: an enemy air-to-air missile (an AMRAAM's kinematics) fired at flight unit `i`
    /// from `ahead` m in front of it, at its height.
    pub fn test_missile_at_flight(&mut self, i: usize, ahead: f64) {
        if self.campaign.is_none() {
            return;
        }
        let u = self.flights[i];
        let at = crate::campaign::flight_metres(&u);
        let fwd = crate::campaign::direction(u.heading, 0);
        let from = [at[0] + fwd[0] * ahead, at[1] + fwd[1] * ahead, at[2]];
        let dir = [-fwd[0], -fwd[1], 0.0];
        let m = self.ai_missile(AIM120, from, dir, i, false);
        self.campaign.as_mut().expect("campaign").launch(m);
    }

    /// Flight unit `i` is defending against a missile it has seen coming (cranking, beaming,
    /// or about to): it leaves its station to do it.
    pub fn wing_defending(&self, i: usize) -> bool {
        self.ai_flight.get(i).is_some_and(|a| {
            a.evade.phase != crate::ai_flight::Phase::None || (a.evade.noticed && a.evade.lost == 0)
        })
    }

    /// Where the wingman's lead wants the enemy's aircraft engaged (around his position: map
    /// units, radius), and the aircraft he told it to engage (for target selection).
    pub(crate) fn wing_bubble(&self, w: &Wing) -> ((i32, i32), i32, Option<usize>) {
        let p = &self.pilot_ref(w.lead as usize).p;
        let r = match w.order {
            WingOrder::Formation | WingOrder::Egress => DEFEND_BUBBLE,
            WingOrder::Cover => COVER_BUBBLE,
            WingOrder::Engage | WingOrder::Air => ENGAGE_BUBBLE,
            WingOrder::Sams | WingOrder::Rtb => DEFEND_BUBBLE / 2,
        };
        let air = w.air.map(usize::from).filter(|&j| self.wing_enemy(j));
        ((p.mx, p.my), r, air)
    }

    /// Flight unit `j` is the enemy's, alive and in the air.
    pub(crate) fn wing_enemy(&self, j: usize) -> bool {
        self.flights.get(j).is_some_and(|u| {
            u.flags & fflags::DESTROYED == 0 && u.flags & fflags::AIRBORNE != 0 && u.alt > 0
        }) && self.ai_side(j) == Some(false)
    }

    /// The station point a wingman in formation flies to (map units) and its altitude (viewZ).
    pub(crate) fn wing_goal(&self, i: usize) -> Option<(i32, i32, i32)> {
        let f = self.campaign.as_ref()?.flights.get(i)?.as_ref()?;
        let w = f.wing?;
        if f.target.is_some() {
            return None;
        }
        self.wing_goal_of(i, &w)
    }

    fn wing_goal_of(&self, i: usize, w: &Wing) -> Option<(i32, i32, i32)> {
        if !matches!(w.order, WingOrder::Formation | WingOrder::Cover | WingOrder::Air) {
            return None;
        }
        if self.wing_defending(i) {
            return None;
        }
        let l = self.lead(w.lead);
        // A little ahead of the station, so it flies along with its lead.
        let (x, y, z) = self.station(&l, w.form, self.flights[i].spec, w.slot, -300.0);
        Some(((x as i32) >> 5, (y as i32) >> 5, z))
    }

    /// The speed (wu/s) a wingman flying to its station holds: its lead's, more when behind.
    pub(crate) fn wing_speed(&self, i: usize, u: &FlightUnit) -> Option<f64> {
        let f = self.campaign.as_ref()?.flights.get(i)?.as_ref()?;
        let w = f.wing?;
        if !matches!(w.order, WingOrder::Formation | WingOrder::Cover | WingOrder::Air)
            || f.target.is_some()
            || self.wing_defending(i)
        {
            return None;
        }
        let l = self.lead(w.lead);
        let (x, y, _) = self.station(&l, w.form, u.spec, w.slot, 0.0);
        let h = (l.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        // Behind its station (along the lead's track): faster, ahead: slower.
        let behind = (x - u.wx as f64) * h.sin() - (y - u.wy as f64) * h.cos();
        let v = l.speed.max(1.0);
        Some((v + behind * 0.2).clamp(v * 0.7, v * 1.6))
    }

    /// The station a jet wingman under the realistic flight model flies onto and keeps by
    /// itself: in formation, close to it and on about its lead's heading (else it flies there
    /// as the AI does).
    pub(crate) fn wing_formation(&self, i: usize, u: &FlightUnit) -> Option<Formation> {
        let f = self.campaign.as_ref()?.flights.get(i)?.as_ref()?;
        let w = f.wing?;
        if !matches!(w.order, WingOrder::Formation | WingOrder::Cover | WingOrder::Air)
            || w.phase != WingPhase::Air
            || f.role != Role::Fighter
            || f.target.is_some()
            || u.flags & fflags::RTB != 0
            || self.aircraft_kind(u.spec) == AircraftKind::Helicopter
        {
            return None;
        }
        let l = self.lead(w.lead);
        let (x, y, z) = self.station(&l, w.form, u.spec, w.slot, 0.0);
        let snap = (SNAP_JET * WU_PER_M).max((x - l.wx).hypot(y - l.wy));
        let off = crate::ai_flight::rad(s16(l.heading - u.heading)).abs();
        if (x - u.wx as f64).hypot(y - u.wy as f64) > snap || off > FORM_HEADING {
            return None;
        }
        // Its lead's height, clear of the ground ahead.
        let hu = crate::ai_flight::rad(u.heading);
        let ground = FORM_LOOK.iter().map(|m| {
            let d = m / crate::aaa::M_PER_MAP;
            self.ground_z(u.x + (hu.sin() * d) as i32, u.y - (hu.cos() * d) as i32)
        });
        let floor = ground.max().unwrap_or(0) + FORM_MIN_AGL;
        // (Its height is a compressed one high up, `math::view_z`, and so its climb.)
        let squeeze = match l.alt {
            ..0x2000 => 1.0,
            0x2000..0x3000 => 0.5,
            _ => 0.25,
        };
        let climb = self.pilot_ref(w.lead as usize).p.climb as f64;
        let climb = climb.clamp(-l.speed, l.speed);
        let flat = (l.speed * l.speed - climb * climb).max(0.0).sqrt();
        let h = crate::ai_flight::rad(l.heading);
        let up = if z < floor { 0.0 } else { climb * squeeze };
        Some(Formation {
            at: [x, y, z.max(floor) as f64],
            vel: [flat * h.sin(), -flat * h.cos(), up],
        })
    }

    /// The height (viewZ) a jet wingman attacks the ground from (and turns back in at): about
    /// its lead's. None: it attacks nothing there.
    pub(crate) fn wing_attack_alt(&self, i: usize, u: &FlightUnit) -> Option<i32> {
        let f = self.campaign_flight(i)?;
        let w = f.wing?;
        let attacks = f.role == Role::Strike && f.strike.is_some() || w.order == WingOrder::Egress;
        if !attacks || self.aircraft_kind(u.spec) == AircraftKind::Helicopter {
            return None;
        }
        let z = self.lead(w.lead).alt.clamp(ATTACK_ALT.0, ATTACK_ALT.1);
        Some(z.max(self.ground_ahead(u) + ATTACK_ALT.0))
    }

    /// A wingman in formation close to its station keeps it (the classic AI's jets and the
    /// helicopters; the others fly it, [`Sim::wing_formation`]): it moves with its lead onto the
    /// station point, on his heading and attitude.
    fn keep_station(&mut self, i: usize, w: &Wing) {
        let mut u = self.flights[i];
        if u.flags & fflags::TAKEOFF != 0 {
            return;
        }
        let heli = self.aircraft_kind(u.spec) == AircraftKind::Helicopter;
        if !heli && self.ai_physics(i, &u) {
            self.flights[i].flags &= !fflags::RTB;
            return;
        }
        let l = self.lead(w.lead);
        let (x, y, z) = self.station(&l, w.form, u.spec, w.slot, 0.0);
        // Out to its station's distance from its lead (far back in trail, it slides along
        // the column to its place).
        let snap =
            (if heli { SNAP_HELI } else { SNAP_JET } * WU_PER_M).max((x - l.wx).hypot(y - l.wy));
        let (dx, dy) = (x - u.wx as f64, y - u.wy as f64);
        if dx.hypot(dy) > snap {
            return;
        }
        // A helicopter holds its lead's height over the ground under it.
        let z = if heli { self.heli_wing_alt(&u, w) } else { z };
        let dt = 1.0 / self.fs.max(1) as f64;
        let k = (STATION_GAIN * dt).min(1.0);
        let h = (l.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        // Where it was before the AI moved it this frame (along its own heading at its speed;
        // a helicopter close to its station the AI leaves where it is), then where its lead's
        // motion takes the station this frame, and onto it.
        let hu = (u.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        let own = if heli { 0.0 } else { u.speed as f64 * dt };
        let (px, py) = (u.wx as f64 - hu.sin() * own, u.wy as f64 + hu.cos() * own);
        let (dx, dy) = (x - px, y - py);
        let mv = l.speed * dt;
        // Closing at most a fraction of its lead's speed (from beside him after the take-off,
        // out to its station).
        let close = if heli { CLOSE_MIN_HELI } else { CLOSE_MIN };
        let most = (l.speed * CLOSE_MAX + close * WU_PER_M) * dt;
        let c = (dx.hypot(dy) * k).max(1e-9);
        let k = k * (most / c).min(1.0);
        let nx = px + h.sin() * mv + dx * k;
        let ny = py - h.cos() * mv + dy * k;
        u.wx = nx.round() as i32;
        u.wy = ny.round() as i32;
        u.x = u.wx >> 5;
        u.y = u.wy >> 5;
        u.alt += if heli {
            let climb = HELI_CLIMB * dt;
            ((z - u.alt) as f64 * (k * 4.0).min(1.0)).clamp(-climb, climb).round() as i32
        } else {
            ((z - u.alt) as f64 * k).round() as i32
        };
        let turn = s16(l.heading - u.heading);
        u.heading = s16(u.heading + (turn as f64 * (k * 4.0).min(1.0)).round() as i32);
        u.pitch = l.pitch;
        u.bank = l.roll;
        u.speed = (l.speed.round() as i32).max(1);
        u.flags |= fflags::AIRBORNE;
        u.flags &= !fflags::RTB;
        self.flights[i] = u;
    }

    /// The height (viewZ) a helicopter wingman `u` flies at: its lead's over the ground, at
    /// least [`HELI_MIN_AGL`] over the ground under it and just ahead.
    fn heli_wing_alt(&self, u: &FlightUnit, w: &Wing) -> i32 {
        let p = &self.pilot_ref(w.lead as usize).p;
        let agl = (p.view_z - self.ground_z(p.mx, p.my)).max(0);
        let h = (u.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        let ahead = HELI_LOOK
            .iter()
            .map(|&m| {
                let d = m / crate::aaa::M_PER_MAP;
                self.ground_z(
                    u.x + (h.sin() * d).round() as i32,
                    u.y - (h.cos() * d).round() as i32,
                )
            })
            .max()
            .unwrap_or(0);
        (self.ground_z(u.x, u.y) + agl).max(ahead + HELI_MIN_AGL)
    }

    /// Flight unit `i` is a helicopter wingman flying formation on its lead (up, no enemy
    /// aircraft to go for, no strike).
    pub(crate) fn heli_wing_flies(&self, i: usize) -> bool {
        let Some(f) = self.campaign.as_ref().and_then(|c| c.flights.get(i).copied().flatten())
        else {
            return false;
        };
        let Some(w) = f.wing else { return false };
        let u = &self.flights[i];
        w.phase == WingPhase::Air
            && matches!(w.order, WingOrder::Formation | WingOrder::Cover | WingOrder::Air)
            && f.role == Role::Fighter
            && f.target.is_none()
            && u.flags & fflags::TAKEOFF == 0
            && self.aircraft_kind(u.spec) == AircraftKind::Helicopter
    }

    /// One frame of helicopter wingman `i` in formation: far from its station it flies for
    /// where the station will be, faster than its lead, low over the ground as he is; close to
    /// it [`Sim::keep_station`] keeps it there.
    pub(crate) fn fly_wing_helo(&mut self, i: usize) {
        let Some(w) = self.campaign.as_ref().and_then(|c| c.flights[i]).and_then(|f| f.wing) else {
            return;
        };
        let mut u = self.flights[i];
        let max = self.ac_type(u.spec).max_speed as f64;
        let dt = 1.0 / self.fs.max(1) as f64;
        let l = self.lead(w.lead);
        let (sx, sy, _) = self.station(&l, w.form, u.spec, w.slot, 0.0);
        let (dx, dy) = (sx - u.wx as f64, sy - u.wy as f64);
        let d = dx.hypot(dy);
        u.flags |= fflags::AIRBORNE;
        u.flags &= !fflags::RTB;
        if d <= SNAP_HELI * WU_PER_M {
            self.flights[i] = u;
            return;
        }
        // For where the station will be by the time it gets there (lead pursuit).
        let hl = (l.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        let vmax = max.max(l.speed) * HELI_DASH;
        let ahead = (d / vmax.max(1.0)).min(HELI_LEAD_S);
        let (ax, ay) = (dx + hl.sin() * l.speed * ahead, dy - hl.cos() * l.speed * ahead);
        let want = (l.speed + d * HELI_CLOSE_GAIN).clamp(1.0, vmax);
        let acc = max / 6.0 * dt;
        let speed = u.speed as f64 + (want - u.speed as f64).clamp(-acc, acc);
        u.speed = (speed.round() as i32).max(1);
        let brg = s16((ax.atan2(-ay) / std::f64::consts::TAU * 65536.0).round() as i32);
        let most = (0x2000 as f64 * dt).round() as i32;
        let turn = s16(brg - u.heading).clamp(-most, most);
        u.heading = s16(u.heading + turn);
        let h = (u.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
        let mv = u.speed as f64 * dt;
        u.wx = (u.wx as f64 + h.sin() * mv).round() as i32;
        u.wy = (u.wy as f64 - h.cos() * mv).round() as i32;
        u.x = u.wx >> 5;
        u.y = u.wy >> 5;
        let climb = HELI_CLIMB * dt;
        let z = self.heli_wing_alt(&u, &w);
        u.alt += ((z - u.alt) as f64).clamp(-climb, climb).round() as i32;
        // Nose down with speed, banked into its turns.
        u.pitch = -(u.speed * 0x600 / (max as i32).max(1)).min(0x900);
        u.bank = (s16(brg - u.heading) * 2).clamp(-0x1800, 0x1800) * (u.speed > 20) as i32;
        self.flights[i] = u;
    }

    /// The enemy SAM site nearest pilot `lead` that has a missile in the air at him or at
    /// flight unit `wing` (object index).
    fn sam_firing_at(&self, lead: u8, _wing: usize) -> Option<usize> {
        (0..ENEMY_SLOTS)
            .filter(|&s| self.proj[s].ttl != 0 && self.proj[s].launcher > 2)
            .filter(|&s| self.proj_pilot[s] == lead || self.proj[s].target_pilot == Some(lead))
            .map(|s| self.proj[s].launcher as usize)
            .find(|&o| self.enemy_site(o))
    }

    /// Object `o` is an enemy SAM site still standing.
    fn enemy_site(&self, o: usize) -> bool {
        self.objects.get(o).is_some_and(|ob| {
            ob.unit_type != 0
                && ob.flags & (oflags::FRIENDLY | oflags::DESTROYED | oflags::AIRFIELD) == 0
        })
    }

    /// The enemy SAM site ahead of pilot `lead` (within `AHEAD` of his heading) and within
    /// reach (object index; none of `skip`) most worth an anti-radiation missile: the most valuable radar (how
    /// far it sees) for how far off it is, a radar on the air before one that is off.
    fn sam_ahead(&self, lead: u8, skip: &[usize]) -> Option<usize> {
        let p = &self.pilot_ref(lead as usize).p;
        (1..self.objects.len())
            .filter(|&o| self.enemy_site(o) && !skip.contains(&o))
            .filter_map(|o| {
                let ob = &self.objects[o];
                let (dx, dy) = (s16(ob.x - p.mx), s16(ob.y - p.my));
                let d = approx(dx, dy);
                let off = s16(crate::math::bearing(dx, s16(-dy)) - p.heading).abs();
                if d >= SAM_REACH || off > AHEAD {
                    return None;
                }
                let value = self.threat_type(ob.unit_type).map_or(1, |t| t.lethality.max(1));
                let worth = value as i64 * 0x10000 / (d + SAM_NEAR) as i64;
                Some((o, ob.alert > 0, worth))
            })
            .max_by_key(|&(o, on, worth)| (on, worth, std::cmp::Reverse(o)))
            .map(|(o, _, _)| o)
    }

    /// The wingman of flight unit `i` goes for object `o` (a SAM site with a HARM on
    /// [`WingOrder::Sams`], else with its ground weapons), or the enemy's vehicles at point
    /// `at` (map units).
    pub(crate) fn wing_strike(
        &mut self,
        i: usize,
        o: Option<usize>,
        at: (i32, i32),
        order: WingOrder,
    ) {
        self.drop_wing_units(i);
        let building = o.and_then(|o| self.objects.get(o)).is_some_and(|ob| {
            ob.unit_type == 0 && ob.flags & (oflags::SHIP | oflags::CARRIER) == 0
        });
        let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) else { return };
        f.role = Role::Strike;
        f.target = None;
        f.goal = at;
        match o {
            Some(o) => {
                f.strike = Some(o as i32);
                f.strike_unit = false;
            }
            None => {
                f.strike = Some(0);
                f.strike_unit = true;
                f.passes = 1;
                f.pass_wait = 0;
            }
        }
        f.strike_aaa = false;
        f.iron = false;
        if let Some(w) = f.wing.as_mut() {
            w.order = order;
            w.air = None;
            w.shot = if order == WingOrder::Sams { Shot::Arm } else { w.ground_shot(building) };
        }
        self.flights[i].flags &= !fflags::RTB;
    }

    /// Back to its lead's side, its strike and standing order (if any) called off.
    pub(crate) fn wing_rejoin(&mut self, i: usize) {
        self.drop_wing_units(i);
        let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) else { return };
        f.role = Role::Fighter;
        f.strike = None;
        f.strike_unit = false;
        f.strike_aaa = false;
        f.iron = false;
        f.target = None;
        if let Some(w) = f.wing.as_mut() {
            w.order = WingOrder::Formation;
            w.air = None;
            w.sweep = None;
        }
        self.flights[i].flags &= !fflags::RTB;
    }

    /// One frame of the wingmen: joining up, keeping station, their orders done and the
    /// stores they used.
    pub(crate) fn update_wingmen(&mut self) {
        if self.campaign.is_none() {
            return;
        }
        self.join_wingmen();
        let wings: Vec<(usize, Wing)> = self
            .campaign
            .as_ref()
            .map(|c| {
                c.flights
                    .iter()
                    .enumerate()
                    .filter_map(|(i, f)| Some((i, f.as_ref()?.wing?)))
                    .collect()
            })
            .unwrap_or_default();
        let fs = self.fs.max(1);
        for (i, mut w) in wings {
            let u = self.flights[i];
            if u.flags & fflags::DESTROYED != 0 || u.flags & fflags::EXISTS == 0 {
                continue;
            }
            // Its lead down or gone a while: home (on the ground with him: once he is gone).
            let pilot = self.pilot_ref(w.lead as usize);
            let away = pilot.id != w.lead || pilot.absent || pilot.eject != 0;
            let with_him = w.phase != WingPhase::Air;
            w.lead_down = if away || (pilot.on_ground && !with_him) { w.lead_down + 1 } else { 0 };
            if w.lead_down > LEAD_DOWN_SECS * fs && w.order != WingOrder::Rtb {
                let low = u.alt <= self.ground_z(u.x, u.y) + 20;
                let down =
                    matches!(w.phase, WingPhase::Takeoff | WingPhase::Parked | WingPhase::Taxi)
                        || (w.phase == WingPhase::Landing && low)
                        || (w.phase == WingPhase::Catapult && u.flags & fflags::TAKEOFF != 0);
                if down {
                    // Never up, or down with him: it stays down.
                    self.wing_landed(i);
                    continue;
                }
                if w.phase != WingPhase::Air {
                    self.leave_track(i, WingPhase::Air);
                    w.phase = WingPhase::Air;
                }
                w.order = WingOrder::Rtb;
                w.sweep = None;
                self.wing_rejoin(i);
                self.recall_flight(wing_tag(w.lead, w.slot));
            }
            if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
                f.wing = Some(w);
            }
            // With its lead on the ground and in the circuit.
            match w.phase {
                WingPhase::Takeoff | WingPhase::Landing | WingPhase::Parked | WingPhase::Taxi => {
                    self.fly_track(i);
                    continue;
                }
                WingPhase::Catapult => {
                    if u.flags & fflags::TAKEOFF == 0 {
                        w.phase = WingPhase::Air;
                    } else {
                        continue;
                    }
                }
                WingPhase::Air => {
                    if self.wing_lands(i, &w) {
                        continue;
                    }
                }
            }
            let f = self.campaign.as_ref().and_then(|c| c.flights[i]).expect("wingman");
            w.wait = (w.wait - 1).max(0);
            match w.order {
                WingOrder::Rtb => {
                    self.flights[i].flags |= fflags::RTB;
                }
                WingOrder::Engage | WingOrder::Sams if f.role == Role::Strike => {
                    // Its shot away (or the target gone): it uses up a store and comes back.
                    let unit = self.wing_unit(i).and_then(|k| self.units.get(k)).copied();
                    let gone = f.strike.is_some_and(|o| match unit {
                        Some(u) => u.destroyed,
                        None => !f.strike_unit && o > 0 && !self.enemy_target_object(o as usize),
                    });
                    if f.strike.is_none() || gone {
                        self.wing_rejoin(i);
                        w.order = WingOrder::Formation;
                        w.air = None;
                        if f.strike.is_none() {
                            w.used();
                            self.wing_egress(i, &mut w, f.goal);
                        }
                    } else {
                        self.flights[i].flags &= !fflags::RTB;
                        // A vehicle on the move: its run in follows it.
                        if let Some(u) = unit
                            && let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i])
                        {
                            f.goal = (u.x, u.y);
                        }
                    }
                }
                WingOrder::Egress => {
                    // Out of the fight long enough: in on the next target, else back.
                    let defending = f.target.is_some() || self.wing_defending(i);
                    if w.sweep.is_none() || w.wait == 0 && !defending {
                        w.order = WingOrder::Formation;
                        self.sweep_ground(i, &mut w);
                    }
                }
                WingOrder::Engage if w.air.is_some() => {
                    let j = w.air.map(usize::from).filter(|&j| self.wing_enemy(j));
                    if j.is_none() {
                        w.order = WingOrder::Formation;
                        w.air = None;
                    }
                    if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
                        f.target = j;
                    }
                }
                _ => {
                    // In formation: a SAM site firing at its lead or at it gets a HARM.
                    if w.order == WingOrder::Engage {
                        w.order = WingOrder::Formation;
                    }
                    let look = self.frame % fs == 0;
                    if let Some(sweep) = w.sweep.filter(|s| s.air()) {
                        w.order = WingOrder::Air;
                        if look && !self.sweep_air_left(&w, sweep) {
                            w.sweep = None;
                            w.order = WingOrder::Formation;
                        }
                    }
                    let free = f.target.is_none() && !self.wing_defending(i);
                    if w.harms > 0
                        && let Some(o) = self.sam_firing_at(w.lead, i)
                    {
                        let at = (self.objects[o].x, self.objects[o].y);
                        self.wing_strike(i, Some(o), at, WingOrder::Sams);
                        w.order = WingOrder::Sams;
                    } else if free && !(look && w.wait == 0 && self.sweep_ground(i, &mut w)) {
                        // Attacking or defending, it leaves its station.
                        self.keep_station(i, &w);
                    }
                }
            }
            // In formation: its goal the station (the AI flies there when it is far off).
            let goal = self.wing_goal_of(i, &w);
            if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
                if let Some(g) = goal.filter(|_| f.target.is_none() && f.role == Role::Fighter) {
                    f.goal = (g.0, g.1);
                }
                // (What it attacks with was picked as it set off: `wing_strike`.)
                let shot = f.wing.map_or(w.shot, |now| now.shot);
                f.wing = Some(Wing { shot, ..w });
            }
        }
    }

    /// Wingman `w` (flight unit `i`) has just attacked at `at` (map units): with more to attack
    /// on its standing order it waits a while, a jet flying out of the fight to turn in again.
    fn wing_egress(&mut self, i: usize, w: &mut Wing, at: (i32, i32)) {
        if w.sweep.is_none_or(|s| s.air()) {
            return;
        }
        let fs = self.fs.max(1);
        let u = self.flights[i];
        if self.aircraft_kind(u.spec) == AircraftKind::Helicopter {
            w.wait = REATTACK_HELI_S * fs;
            return;
        }
        w.wait = REATTACK_S * fs;
        w.order = WingOrder::Egress;
        let turn = match w.shot {
            Shot::Guided | Shot::Bomb => EGRESS_TURN_BOMB,
            _ => EGRESS_TURN,
        };
        let (dx, dy) = ((u.x - at.0) as f64, (u.y - at.1) as f64);
        let d = dx.hypot(dy).max(1.0);
        // (Two and Three part to opposite sides.)
        let (s, c) = (if w.slot % 2 == 0 { turn } else { -turn }).sin_cos();
        let out = ((dx * c - dy * s) / d * EGRESS, (dx * s + dy * c) / d * EGRESS);
        if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
            f.goal = (at.0 + out.0 as i32, at.1 + out.1 as i32);
        }
    }

    /// Object `o` is the enemy's and still standing (a target for the wingman).
    fn enemy_target_object(&self, o: usize) -> bool {
        self.objects.get(o).is_some_and(|ob| ob.flags & (oflags::FRIENDLY | oflags::DESTROYED) == 0)
    }

    /// Pilot `lead`'s radio call to his wingmen: each does it, and the flight answers him
    /// ([`SimEvent::WingReply`]): "engaging" when any of them goes for a target, else the
    /// first wingman's answer.
    pub fn wing_command(&mut self, lead: u8, cmd: WingCmd) -> WingReply {
        let mut reply = WingReply::NoWingman;
        for (k, i) in self.wingmen_of(lead).into_iter().enumerate() {
            let r = self.wing_order(lead, i, cmd);
            if k == 0 || r == WingReply::Engaging {
                reply = r;
            }
        }
        self.wing_replies.push((lead, reply));
        reply
    }

    /// The SAM sites pilot `lead`'s wingmen other than flight unit `i` are going for.
    fn sams_taken(&self, lead: u8, i: usize) -> Vec<usize> {
        let Some(c) = self.campaign.as_ref() else { return Vec::new() };
        self.wingmen_of(lead)
            .into_iter()
            .filter(|&j| j != i)
            .filter_map(|j| c.flights[j])
            .filter(|f| f.wing.is_some_and(|w| w.order == WingOrder::Sams))
            .filter_map(|f| f.strike.filter(|&o| o > 0 && !f.strike_unit))
            .map(|o| o as usize)
            .collect()
    }

    fn wing_order(&mut self, lead: u8, i: usize, cmd: WingCmd) -> WingReply {
        let Some(w) = self.campaign.as_ref().and_then(|c| c.flights[i]).and_then(|f| f.wing) else {
            return WingReply::NoWingman;
        };
        let set = |sim: &mut Sim, f: &dyn Fn(&mut Wing)| {
            if let Some(Some(cf)) = sim.campaign.as_mut().map(|c| &mut c.flights[i])
                && let Some(w) = cf.wing.as_mut()
            {
                f(w);
            }
        };
        match cmd {
            WingCmd::Spread | WingCmd::Trail => {
                let form = if cmd == WingCmd::Spread { Form::Spread } else { Form::Trail };
                set(self, &|w| w.form = form);
                WingReply::Copy
            }
            WingCmd::Rejoin => {
                self.wing_rejoin(i);
                WingReply::Copy
            }
            WingCmd::Cover => {
                self.wing_rejoin(i);
                set(self, &|w| w.order = WingOrder::Cover);
                WingReply::Copy
            }
            WingCmd::Rtb => {
                self.wing_rejoin(i);
                set(self, &|w| w.order = WingOrder::Rtb);
                self.recall_flight(wing_tag(lead, w.slot));
                WingReply::Copy
            }
            WingCmd::Sams => {
                if w.harms == 0 {
                    return WingReply::NoHarm;
                }
                // A site the others are not going for yet, else the same.
                let taken = self.sams_taken(lead, i);
                let Some(o) = self
                    .sam_firing_at(lead, i)
                    .filter(|o| !taken.contains(o))
                    .or_else(|| self.sam_ahead(lead, &taken))
                    .or_else(|| self.sam_firing_at(lead, i))
                    .or_else(|| self.sam_ahead(lead, &[]))
                else {
                    return WingReply::NoSam;
                };
                let at = (self.objects[o].x, self.objects[o].y);
                self.wing_strike(i, Some(o), at, WingOrder::Sams);
                WingReply::Engaging
            }
            WingCmd::Engage => self.wing_engage(lead, i, &w),
            WingCmd::Ground | WingCmd::Air | WingCmd::Type => self.wing_sweep(lead, i, cmd, &w),
        }
    }

    /// What pilot `lead` has targeted: the enemy aircraft locked, the world object locked, the
    /// point he designates (his weapons' or his pod's; map units).
    pub(crate) fn lead_target(
        &mut self,
        lead: u8,
    ) -> (Option<usize>, Option<usize>, Option<(i32, i32)>) {
        let back = self.pl.id as usize;
        self.activate(lead as usize);
        let air = Some(self.pl.air_lock)
            .filter(|&j| j >= 0 && self.wing_enemy(j as usize))
            .map(|j| j as usize);
        let ground = self.valid_gnd().filter(|&o| o > 0);
        let point = self.pl.spi.or_else(|| self.pl.last_input.pod.and_then(|p| p.ground));
        self.activate(back);
        (air, ground, point)
    }

    /// "Engage my target": the lead's air lock, else his ground lock or designated point.
    fn wing_engage(&mut self, lead: u8, i: usize, w: &Wing) -> WingReply {
        let (air, ground, point) = self.lead_target(lead);
        // A helicopter without air-to-air missiles leaves the air lock to its lead.
        let missiles = self.campaign.as_ref().and_then(|c| c.flights[i]).map(|f| f.loadout);
        let heli = self.aircraft_kind(self.flights[i].spec) == AircraftKind::Helicopter;
        let air_ok = !heli || missiles.is_some_and(|l| l.missiles() > 0);
        if let Some(j) = air.filter(|_| air_ok) {
            self.wing_rejoin(i);
            if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
                f.target = Some(j);
                if let Some(fw) = f.wing.as_mut() {
                    fw.order = WingOrder::Engage;
                    fw.air = Some(j as u16);
                }
            }
            return WingReply::Engaging;
        }
        if w.ground == 0 {
            return if ground.is_some() || point.is_some() {
                WingReply::Winchester
            } else {
                WingReply::NoTarget
            };
        }
        if let Some(o) = ground.filter(|&o| self.enemy_target_object(o)) {
            let at = (self.objects[o].x, self.objects[o].y);
            self.wing_strike(i, Some(o), at, WingOrder::Engage);
            return WingReply::Engaging;
        }
        if let Some(at) = point {
            self.wing_strike(i, None, at, WingOrder::Engage);
            return WingReply::Engaging;
        }
        WingReply::NoTarget
    }
}
