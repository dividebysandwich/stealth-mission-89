//! The friendly AWACS's side of the radio (the client's `radio_menu` and `awacs`): the hostile
//! aircraft it sees, for the picture and the bogey dope, and the fighters it sends a pilot who
//! asks for help.
//!
//! Help is a pair of the friendly fighters already up (the campaign's, a single mission's
//! escorts excepted) turned toward him; in a single mission without any, a pair scrambled
//! from the friendly field nearest him (twice a mission at most). They follow him as an
//! escort follows its cargo run (`campaign_hunts`, [`PILOT_QUARRY`]) and fight what comes
//! near him.

use serde::{Deserialize, Serialize};

use crate::ai_loadout::FighterTask;
use crate::campaign::{M_PER_WU, Role};
use crate::types::*;
use crate::{AircraftKind, Sim};

/// Fighters sent to pilot `k` hunt this plus `k`: they follow him.
pub const PILOT_QUARRY: u32 = 0xE5C3_0000;
/// A single mission's scrambled fighters: this plus pilot << 8 plus 1, 2...
pub const SCRAMBLE_TAG: u32 = 0xE5C4_0000;
/// Scrambles a pilot may call in a single mission.
pub const MAX_SCRAMBLES: u8 = 2;
/// Fighters sent at a time.
const PAIR: usize = 2;
/// Fighters up further away than this (metres) are not turned toward him.
const COMMIT_M: f64 = 180_000.0;

/// A hostile aircraft the AWACS sees: ground metres (x east, y north), feet, degrees from
/// north.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AwacsContact {
    pub east_m: f64,
    pub north_m: f64,
    pub alt_ft: i32,
    pub heading_deg: f64,
    pub helicopter: bool,
}

/// The AWACS's answer to a call for help.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReinforceReply {
    /// `n` fighters of aircraft type `spec` take off from base object `from`.
    Scrambling { n: u8, spec: i32, from: i32 },
    /// `n` fighters of aircraft type `spec` up `km` away turn toward him.
    Committing { n: u8, spec: i32, km: u16 },
    /// Fighters sent before are still on their way or with him.
    EnRoute,
    /// None to send.
    Unable,
}

impl Sim {
    /// The hostile aircraft in the air (no strike missiles, no parked or base traffic).
    pub fn awacs_contacts(&self) -> Vec<AwacsContact> {
        (0..self.flights.len())
            .filter(|&i| self.ai_side(i) == Some(false))
            .filter(|&i| self.campaign_flight(i).is_none_or(|f| f.role != Role::Missile))
            .map(|i| {
                let u = &self.flights[i];
                AwacsContact {
                    east_m: u.wx as f64 * M_PER_WU,
                    north_m: (0x10_0000 - u.wy) as f64 * M_PER_WU,
                    // As the altimeter reads it (altitude units are viewZ).
                    alt_ft: crate::math::true_altitude_f(u.alt as f64).round() as i32,
                    heading_deg: (u.heading as u16) as f64 * 360.0 / 65536.0,
                    helicopter: self.aircraft_kind(u.spec) == AircraftKind::Helicopter,
                }
            })
            .collect()
    }

    /// Pilot `k`'s ground position, metres (x east, y north).
    pub fn pilot_ground_m(&self, k: u8) -> (f64, f64) {
        let p = &self.pilot_ref(k as usize).p;
        (p.wx as f64 * M_PER_WU, p.wy as f64 * M_PER_WU)
    }

    /// Pilot `pilot` asks the AWACS for help: fighters sent his way, the answer also handed
    /// over with the next step ([`SimEvent::AwacsReply`]).
    pub fn request_reinforcements(&mut self, pilot: u8) -> ReinforceReply {
        let reply = self.reinforce(pilot);
        self.awacs_replies.push((pilot, reply));
        reply
    }

    fn reinforce(&mut self, pilot: u8) -> ReinforceReply {
        let quarry = PILOT_QUARRY + pilot as u32;
        let p = self.pilot_ref(pilot as usize);
        if p.id != pilot || p.absent {
            return ReinforceReply::Unable;
        }
        let (px, py) = self.pilot_ground_m(pilot);
        let Some(c) = self.campaign.as_ref() else { return self.scramble_help(pilot, quarry) };
        let up = |i: usize| {
            let u = &self.flights[i];
            u.flags & (fflags::EXISTS | fflags::AIRBORNE) == fflags::EXISTS | fflags::AIRBORNE
                && u.flags & fflags::DESTROYED == 0
        };
        if c.flights
            .iter()
            .enumerate()
            .any(|(i, f)| f.is_some_and(|f| f.hunt == Some(quarry)) && up(i))
        {
            return ReinforceReply::EnRoute;
        }
        let mut free: Vec<(f64, usize)> = c
            .flights
            .iter()
            .enumerate()
            .filter(|&(i, f)| {
                f.is_some_and(|f| {
                    f.blue && f.role == Role::Fighter && f.wing.is_none() && f.hunt.is_none()
                }) && up(i)
                    && !self.is_traffic(i)
            })
            .map(|(i, _)| {
                let u = &self.flights[i];
                let (e, n) = (u.wx as f64 * M_PER_WU, (0x10_0000 - u.wy) as f64 * M_PER_WU);
                ((e - px).hypot(n - py), i)
            })
            .filter(|&(d, _)| d < COMMIT_M)
            .collect();
        free.sort_by(|a, b| a.0.total_cmp(&b.0));
        free.truncate(PAIR);
        let Some(&(d, first)) = free.first() else { return self.scramble_help(pilot, quarry) };
        let spec = self.flights[first].spec;
        let c = self.campaign.as_mut().expect("campaign");
        for &(_, i) in &free {
            if let Some(f) = c.flights[i].as_mut() {
                f.hunt = Some(quarry);
                f.task = FighterTask::Patrol;
                f.quiet = 0;
            }
        }
        ReinforceReply::Committing {
            n: free.len() as u8,
            spec,
            km: (d / 1000.0).round().min(u16::MAX as f64) as u16,
        }
    }

    /// A single mission: a pair takes off from the friendly field (or carrier) nearest the
    /// pilot to join him. A campaign's host keeps its own aircraft: none.
    fn scramble_help(&mut self, pilot: u8, quarry: u32) -> ReinforceReply {
        if self.opts.campaign {
            return ReinforceReply::Unable;
        }
        let k = pilot as usize;
        let done = self.scrambles.get(k).copied().unwrap_or(0);
        if done >= MAX_SCRAMBLES {
            return ReinforceReply::Unable;
        }
        let (px, py) = self.pilot_ground_m(pilot);
        let base = (0..self.objects.len())
            .filter(|&i| {
                let o = &self.objects[i];
                o.flags & (oflags::AIRFIELD | oflags::CARRIER) != 0
                    && o.flags & oflags::FRIENDLY != 0
                    && o.flags & (oflags::DESTROYED | oflags::DISABLED) == 0
            })
            .map(|i| {
                let o = &self.objects[i];
                let (e, n) = Sim::map_to_world(o.x, o.y);
                ((e as f64 * M_PER_WU - px).hypot(n as f64 * M_PER_WU - py), i)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|b| b.1)
            .or_else(|| usize::try_from(self.pilot_ref(k).targets[0].base).ok())
            .filter(|&b| b < self.objects.len());
        let Some(base) = base else { return ReinforceReply::Unable };
        if self.campaign.is_none() {
            self.campaign = Some(Box::new(self.campaign_state([0; 4], 0)));
        }
        let o = self.objects[base];
        let mut spec = -1;
        for n in 0..PAIR as u32 {
            let tag = SCRAMBLE_TAG + ((pilot as u32) << 8) + done as u32 * PAIR as u32 + n + 1;
            let i = self.spawn_fighter(base, o.x, o.y, tag, true, FighterTask::Patrol);
            // Fuel for the rest of the mission.
            self.flights[i].timer = 0x7FFF;
            self.set_hunt(tag, quarry);
            spec = self.flights[i].spec;
        }
        if self.scrambles.len() <= k {
            self.scrambles.resize(k + 1, 0);
        }
        self.scrambles[k] = done + 1;
        ReinforceReply::Scrambling { n: PAIR as u8, spec, from: base as i32 }
    }
}
