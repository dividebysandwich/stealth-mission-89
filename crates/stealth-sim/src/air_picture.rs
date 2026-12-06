//! The friendly (blue) side's air picture on its data link: which enemy aircraft its sensors
//! hold now, and which of them it has identified as hostile. Everything the side sees starts
//! UNKNOWN.
//!
//! * Seen: an aircraft within reach of a friendly radar, or within sight of a friendly
//!   aircraft, pilot or ground unit. The radars are the friendly places' (the host's list,
//!   [`Sim::set_place_radars`]), the friendly SAM batteries', Gepards' and SAM sites', and the
//!   friendly aircraft's in the air.
//! * Identified hostile: by the SAM radars, which interrogate what they see; by the friendly
//!   fighters and AWACS (theirs); by sight; and by a pilot's interrogation (`Commands::iff`).
//!   The places' search radars only see. An identity lasts while the track does: it is lost
//!   [`TRACK_LOST`] seconds after the last sensor had it.
//!
//! Once a second, a campaign's ([`Sim::campaign`]) only; the clients get it with the slow
//! world.

use serde::{Deserialize, Serialize};

use crate::Sim;
use crate::aaa::{GroundKind, M_PER_MAP};
use crate::campaign::Role;
use crate::types::*;

/// Radar reach (map units): friendly places and SAM radars, Gepards, aircraft. As the game's
/// air picture draws them.
pub const GROUND_RADAR: i32 = 0x1400;
pub const GEPARD_RADAR: i32 = 0x400;
pub const AIR_RADAR: i32 = 0xA00;
/// What a pilot's interrogator reaches: 40 nautical miles, 60 degrees off the nose.
pub const IFF_REACH_M: f64 = 74_080.0;
pub const IFF_REACH_AZ: f64 = std::f64::consts::FRAC_PI_3;
/// Aircraft identified by sight: from an aircraft within 5 km, from the ground within 4 km, by
/// day in a clear sky (less by night and in a storm: [`Sim::visual_range`] of its 8 km).
pub const SIGHT_AIR_M: f64 = 5_000.0;
pub const SIGHT_GROUND_M: f64 = 4_000.0;
/// Seconds without a sensor before a track, and its identity, is lost.
pub const TRACK_LOST: u8 = 30;

/// The side's picture, per flight unit.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AirPicture {
    /// A sensor holds it now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen: Vec<bool>,
    /// Identified as hostile.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hostile: Vec<bool>,
    /// Seconds since a sensor last had it (the host's).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub since: Vec<u8>,
    /// The friendly places' radars (map units; the host's).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub radars: Vec<(i32, i32)>,
}

impl AirPicture {
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty() && self.hostile.is_empty() && self.radars.is_empty()
    }

    /// What the clients are sent of it: who is seen and who is identified.
    pub(crate) fn for_clients(&self) -> AirPicture {
        AirPicture { seen: self.seen.clone(), hostile: self.hostile.clone(), ..default() }
    }

    fn resize(&mut self, n: usize) {
        self.seen.resize(n, false);
        self.hostile.resize(n, false);
        self.since.resize(n, u8::MAX);
    }
}

fn default<T: Default>() -> T {
    T::default()
}

/// Metres (east, north, up) of a flight unit.
fn flight_m(u: &FlightUnit) -> [f64; 3] {
    crate::campaign::flight_metres(u)
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// A flight unit in the air (not destroyed, moving).
fn airborne(u: &FlightUnit) -> bool {
    u.flags & (fflags::EXISTS | fflags::AIRBORNE) == fflags::EXISTS | fflags::AIRBORNE
        && u.flags & fflags::DESTROYED == 0
        && u.speed != 0
}

/// A sensor of the side: where (map units, metres) and what it does.
struct Eye {
    x: i32,
    y: i32,
    /// Radar reach (map units; 0: none).
    reach: i32,
    /// Its radar interrogates what it sees.
    asks: bool,
    /// Sight (metres; 0: none) from `at` (its viewZ `z`).
    sight: f64,
    at: [f64; 3],
    z: i32,
}

impl Sim {
    /// The friendly side's air picture (a campaign's).
    pub fn air_picture(&self) -> Option<&AirPicture> {
        self.campaign.as_ref().map(|c| &c.air).filter(|a| !a.seen.is_empty())
    }

    /// Flight unit `i` is on the friendly side's picture now.
    pub fn air_seen(&self, i: usize) -> bool {
        self.air_picture().is_some_and(|a| a.seen.get(i).copied().unwrap_or(false))
    }

    /// The friendly side has identified flight unit `i` as hostile.
    pub fn air_hostile(&self, i: usize) -> bool {
        self.air_picture().is_some_and(|a| a.hostile.get(i).copied().unwrap_or(false))
    }

    /// The friendly places' radars (map units): the host keeps them as places change hands.
    pub fn set_place_radars(&mut self, radars: Vec<(i32, i32)>) {
        if let Some(c) = self.campaign.as_mut() {
            c.air.radars = radars;
        }
    }

    /// The side's sensors.
    fn blue_eyes(&self) -> Vec<Eye> {
        let mut eyes = Vec::new();
        let Some(c) = self.campaign.as_ref() else { return eyes };
        let radar = |x, y, reach, asks| Eye { x, y, reach, asks, sight: 0.0, at: [0.0; 3], z: 0 };
        eyes.extend(c.air.radars.iter().map(|&(x, y)| radar(x, y, GROUND_RADAR, false)));
        for (k, u) in self.units.iter().enumerate() {
            if u.destroyed || !self.aaa_blue(k) {
                continue;
            }
            let reach = match u.kind {
                GroundKind::PatriotRadar | GroundKind::NasamsRadar | GroundKind::HawkRadar => {
                    GROUND_RADAR
                }
                GroundKind::Gepard | GroundKind::M163 => GEPARD_RADAR,
                _ => 0,
            };
            let at = u.metres();
            let sight = SIGHT_GROUND_M;
            eyes.push(Eye { x: u.x, y: u.y, reach, asks: reach > 0, sight, at, z: 0 });
        }
        let n = self.ground_unit_count().min(self.objects.len());
        for (i, o) in self.objects.iter().enumerate().take(n).skip(3) {
            if o.unit_type > 0
                && o.flags & oflags::FRIENDLY != 0
                && o.flags & oflags::DESTROYED == 0
                && (o.x, o.y) != (0, 0)
                && !self.object_is_ship(i)
            {
                eyes.push(radar(o.x, o.y, GROUND_RADAR, true));
            }
        }
        for (i, u) in self.flights.iter().enumerate() {
            if !airborne(u) || !self.friendly_unit(i, u.spec) {
                continue;
            }
            let role = c.flights.get(i).copied().flatten().map(|f| f.role);
            let (reach, asks) = match role {
                Some(Role::Awacs) => (GROUND_RADAR, true),
                Some(Role::Fighter) => (AIR_RADAR, true),
                _ => (AIR_RADAR, false),
            };
            let (at, z) = (flight_m(u), u.alt);
            eyes.push(Eye { x: u.x, y: u.y, reach, asks, sight: SIGHT_AIR_M, at, z });
        }
        for k in self.present() {
            let p = self.pilot_ref(k);
            if p.on_ground || p.eject != 0 {
                continue;
            }
            let v = p.p;
            let (at, z, sight) = (pilot_m(&v), v.view_z, SIGHT_AIR_M);
            eyes.push(Eye { x: v.mx, y: v.my, reach: 0, asks: false, sight, at, z });
        }
        eyes
    }

    /// Who the side sees and knows now (once a second).
    pub(crate) fn air_look(&mut self) {
        if self.campaign.is_none() {
            return;
        }
        let mut eyes = self.blue_eyes();
        let light = self.visual_range().clamp(0, 8) as f64 / 8.0;
        for e in &mut eyes {
            e.sight *= light;
        }
        let n = self.flights.len();
        let mut found = vec![(false, false); n];
        for (i, u) in self.flights.iter().enumerate() {
            if !airborne(u) || self.friendly_unit(i, u.spec) {
                continue;
            }
            let at = flight_m(u);
            for e in &eyes {
                let radar = e.reach > 0 && map_dist(u.x - e.x, u.y - e.y) < e.reach;
                let sight = e.sight > 0.0
                    && dist(at, e.at) < e.sight
                    && self.sees((e.x, e.y, e.z), (u.x, u.y, u.alt));
                let f = &mut found[i];
                f.0 |= radar || sight;
                f.1 |= radar && e.asks || sight;
                if f.1 {
                    break;
                }
            }
        }
        let flights: Vec<bool> = self.flights.iter().map(airborne).collect();
        let Some(c) = self.campaign.as_mut() else { return };
        let a = &mut c.air;
        a.resize(n);
        for i in 0..n {
            let (seen, known) = found[i];
            if !flights[i] {
                (a.seen[i], a.hostile[i], a.since[i]) = (false, false, u8::MAX);
                continue;
            }
            a.seen[i] = seen;
            a.since[i] = if seen { 0 } else { a.since[i].saturating_add(1) };
            a.hostile[i] = known || a.hostile[i] && a.since[i] < TRACK_LOST;
        }
    }

    /// The active pilot interrogated the aircraft ahead of him (`Commands::iff`): the hostile
    /// ones within the interrogator's reach are identified, and held on the picture.
    pub(crate) fn air_interrogate(&mut self) {
        if self.campaign.is_none() || self.pl.on_ground || self.pl.eject != 0 {
            return;
        }
        let me = pilot_m(&self.pl.p);
        let heading = self.pl.p.heading as f64 / 65536.0 * std::f64::consts::TAU;
        let answered: Vec<usize> = self
            .flights
            .iter()
            .enumerate()
            .filter(|(i, u)| airborne(u) && !self.friendly_unit(*i, u.spec))
            .filter(|(_, u)| {
                let at = flight_m(u);
                let (de, dn) = (at[0] - me[0], at[1] - me[1]);
                let off = (de.atan2(dn) - heading + std::f64::consts::PI)
                    .rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                de.hypot(dn) <= IFF_REACH_M && off.abs() <= IFF_REACH_AZ
            })
            .map(|(i, _)| i)
            .collect();
        let n = self.flights.len();
        let Some(c) = self.campaign.as_mut() else { return };
        c.air.resize(n);
        for i in answered {
            c.air.seen[i] = true;
            c.air.hostile[i] = true;
            c.air.since[i] = 0;
        }
    }
}

/// Map units between two points (as `stealth_campaign::dist` measures them).
fn map_dist(dx: i32, dy: i32) -> i32 {
    (dx as f64).hypot(dy as f64) as i32
}

/// Metres (east, north, up) of a pilot's aircraft.
fn pilot_m(v: &crate::PlayerView) -> [f64; 3] {
    [v.mx as f64 * M_PER_MAP, (0x8000 - v.my) as f64 * M_PER_MAP, v.alt as f64 * 0.3048]
}
