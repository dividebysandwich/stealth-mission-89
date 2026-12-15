//! The pilot roster: every pilot's scores over all the campaigns a game or a server has run,
//! kept in a file of its own beside the saves, so a campaign that is won, lost or started
//! afresh takes nobody's points away.
//!
//! The roster keeps each campaign's tally under the campaign's uid. Recording a campaign
//! again replaces its tally (a save every minute never counts a sortie twice, a campaign
//! loaded again goes on with its own), and a pilot's totals are the sum of his tallies.

use serde::{Deserialize, Serialize};

use crate::record::PilotRecord;
use crate::state::{CampaignState, Side};

/// A pilot's totals: over one campaign (a [`CampaignTally`]'s) or all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RosterPilot {
    pub name: String,
    /// Campaigns he flew a sortie or scored a kill in.
    pub campaigns: u32,
    pub sorties: u32,
    pub achieved: u32,
    pub air_kills: u32,
    pub ground_kills: u32,
    pub points: i64,
    /// The most points of one sortie.
    pub best: i32,
    /// When his record last grew (seconds since the Unix epoch; 0: unknown).
    pub last_flown: u64,
}

impl RosterPilot {
    fn of(p: &PilotRecord) -> Self {
        let active = p.sorties > 0 || p.air_kills + p.ground_kills > 0;
        Self {
            name: p.name.clone(),
            campaigns: active as u32,
            sorties: p.sorties as u32,
            achieved: p.achieved as u32,
            air_kills: p.air_kills,
            ground_kills: p.ground_kills,
            points: p.points as i64,
            best: p.best,
            last_flown: 0,
        }
    }

    /// The same scores (when he flew aside).
    fn same_scores(&self, o: &Self) -> bool {
        (self.sorties, self.achieved, self.air_kills, self.ground_kills, self.points, self.best)
            == (o.sorties, o.achieved, o.air_kills, o.ground_kills, o.points, o.best)
    }

    /// Flew or scored at all.
    pub fn active(&self) -> bool {
        self.sorties > 0 || self.points != 0 || self.air_kills + self.ground_kills > 0
    }

    fn add(&mut self, o: &Self) {
        self.campaigns += o.campaigns;
        self.sorties += o.sorties;
        self.achieved += o.achieved;
        self.air_kills += o.air_kills;
        self.ground_kills += o.ground_kills;
        self.points += o.points;
        self.best = self.best.max(o.best);
        self.last_flown = self.last_flown.max(o.last_flown);
    }
}

/// One campaign's part of the roster.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CampaignTally {
    /// The campaign's [`CampaignState::roster_uid`].
    pub uid: u64,
    pub theater: String,
    /// When it was first and last recorded (seconds since the Unix epoch).
    pub started: u64,
    pub updated: u64,
    /// Who won it (None while it goes on).
    pub winner: Option<Side>,
    pub pilots: Vec<RosterPilot>,
}

/// Every campaign's tally of the pilots who flew or scored in it (the file
/// `stealth_host::roster` keeps).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PilotRoster {
    pub campaigns: Vec<CampaignTally>,
}

impl PilotRoster {
    /// Records campaign `state` as it is at `now` (seconds since the Unix epoch): its tally
    /// takes the place of the one recorded before. False if nothing changed.
    pub fn record(&mut self, state: &CampaignState, now: u64) -> bool {
        let uid = state.roster_uid();
        let k = match self.campaigns.iter().position(|c| c.uid == uid) {
            Some(k) => k,
            None => {
                self.campaigns.push(CampaignTally {
                    uid,
                    theater: state.setup.theater_code.to_ascii_lowercase(),
                    started: now,
                    updated: now,
                    winner: None,
                    pilots: Vec::new(),
                });
                self.campaigns.len() - 1
            }
        };
        let old = &self.campaigns[k];
        // The pilots who flew or scored (not those who only joined, nor a new campaign's
        // unnamed first slot).
        let pilots: Vec<RosterPilot> = state
            .pilot_records()
            .iter()
            .map(RosterPilot::of)
            .filter(RosterPilot::active)
            .map(|mut r| {
                let before = old.pilots.iter().find(|o| o.name.eq_ignore_ascii_case(&r.name));
                r.last_flown = match before {
                    Some(o) if o.same_scores(&r) => o.last_flown,
                    _ => now,
                };
                r
            })
            .collect();
        let winner = state.outcome.map(|o| o.winner);
        if pilots == old.pilots && winner == old.winner {
            return false;
        }
        let c = &mut self.campaigns[k];
        c.pilots = pilots;
        c.winner = winner;
        c.updated = now;
        true
    }

    /// Every pilot's totals over the campaigns (but campaign `except`'s), the most points
    /// first.
    pub fn totals(&self, except: Option<u64>) -> Vec<RosterPilot> {
        let mut all = Vec::new();
        for c in self.campaigns.iter().filter(|c| Some(c.uid) != except) {
            for p in &c.pilots {
                merge(&mut all, p);
            }
        }
        sort(&mut all);
        all
    }

    /// The pilots, and the campaigns they flew in.
    pub fn counts(&self) -> (usize, usize) {
        (self.totals(None).len(), self.campaigns.len())
    }
}

fn merge(all: &mut Vec<RosterPilot>, p: &RosterPilot) {
    match all.iter_mut().find(|a| a.name.eq_ignore_ascii_case(&p.name)) {
        Some(a) => a.add(p),
        None => all.push(p.clone()),
    }
}

/// The most points first, then the most objectives achieved, then by name.
fn sort(all: &mut [RosterPilot]) {
    all.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then(b.achieved.cmp(&a.achieved))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// Every pilot's all-time totals: `earlier`'s (the roster's other campaigns,
/// [`PilotRoster::totals`]) with campaign `state`'s as they are now, the most points first.
pub fn all_time(earlier: &[RosterPilot], state: &CampaignState) -> Vec<RosterPilot> {
    let mut all = earlier.to_vec();
    for p in state.pilot_records().iter().map(RosterPilot::of).filter(RosterPilot::active) {
        merge(&mut all, &p);
    }
    sort(&mut all);
    all
}

impl CampaignState {
    /// The campaign's identity in the pilot roster: its `uid`, or for one saved before it had
    /// one, a hash of its setup (the same on every load).
    pub fn roster_uid(&self) -> u64 {
        if self.uid != 0 {
            return self.uid;
        }
        let s = &self.setup;
        let text = format!(
            "{}|{}|{:?}|{}|{}|{}|{}|{}|{}",
            s.theater,
            s.theater_code.to_ascii_lowercase(),
            s.era,
            s.seed,
            s.roe,
            s.opponents,
            s.sky_ratio.to_bits(),
            s.start_hour.to_bits(),
            s.any_aircraft,
        );
        fnv(text.as_bytes()).max(1)
    }
}

/// A fresh campaign's uid: from the clock (`nanos` since the Unix epoch) and its seed, never 0.
pub fn new_uid(nanos: u128, seed: u32) -> u64 {
    let mut bytes = nanos.to_le_bytes().to_vec();
    bytes.extend(seed.to_le_bytes());
    fnv(&bytes).max(1)
}

/// FNV-1a, 64 bit.
fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h
}
