//! Starting on the apron: a pilot who does not start lined up on the runway parks on a free
//! apron spot of his base (the scenery's, `assets/theaters/<code>.parking`), facing the
//! runway, and taxies out; his wingmen park on the spots next to him and taxi out behind him
//! ([`crate::wing_ground`]).
//!
//! The base traffic keeps the two spots nearest the base object ([`TRAFFIC_SPOTS`]): the
//! pilots take the next ones, and theirs only when no other is free.

use crate::types::*;
use crate::{Parking, Sim};

/// World units per metre.
const WU_PER_M: f64 = 32.0 / crate::aaa::M_PER_MAP;
/// A base's apron spots are this close to its object (m).
const BASE_REACH_M: f64 = 4000.0;
/// Another aircraft this close to a spot (m) takes it.
const SPOT_TAKEN_M: f64 = 20.0;
/// The base traffic parks on this many spots of a base, the nearest its object.
pub(crate) const TRAFFIC_SPOTS: usize = 2;
/// A wingman parks on a spot this close to its lead (m).
const WING_REACH_M: f64 = 600.0;
/// Room a C-5 needs round its spot (m, its span and a little).
const GALAXY_ROOM_M: f64 = 72.0;
/// A pilot this close to an apron spot (m) is on the apron.
const ON_SPOT_M: f64 = 15.0;

/// A heading (BAM, clockwise from north) from a direction (east, north).
pub fn heading_of(dir: (f64, f64)) -> i32 {
    (dir.0.atan2(dir.1) / std::f64::consts::TAU * 65536.0).round() as i32 & 0xFFFF
}

/// A spot of the client's list (`Sim::set_parking`: world x, y south) in metres east, north.
pub(crate) fn spot_metres(x: i32, y: i32) -> (f64, f64) {
    let m = crate::aaa::M_PER_MAP / 32.0;
    (x as f64 * m, (0x10_0000 - y) as f64 * m)
}

impl Sim {
    /// The theater's apron parking spots (metres east, north).
    pub fn parking_spots(&self) -> &[Parking] {
        self.tiles.as_ref().map_or(&[], |t| &t.parking)
    }

    /// Base object `b`'s apron spots, the nearest its object first (none at a carrier or a
    /// forward arming and refuelling point).
    pub(crate) fn base_spots(&self, b: usize) -> Vec<Parking> {
        let Some(o) = self.objects.get(b) else { return Vec::new() };
        if o.flags & (oflags::CARRIER | oflags::FARP) != 0 {
            return Vec::new();
        }
        let m = crate::aaa::M_PER_MAP;
        let (e, n) = (o.x as f64 * m, (0x8000 - o.y) as f64 * m);
        let d = |p: &Parking| (p.at.0 - e).hypot(p.at.1 - n);
        let mut spots: Vec<Parking> =
            self.parking_spots().iter().copied().filter(|p| d(p) < BASE_REACH_M).collect();
        spots.sort_by(|a, b| d(a).total_cmp(&d(b)));
        spots
    }

    /// Another aircraft stands on (or near) the spot at `at` (m east, north): a pilot on the
    /// ground (not pilot `me`), an AI aircraft (not one of flight units `units`).
    pub(crate) fn spot_taken(&self, at: (f64, f64), me: Option<u8>, units: &[usize]) -> bool {
        self.spot_crowded(at, me, units, SPOT_TAKEN_M)
    }

    /// [`Sim::spot_taken`] for an aircraft that needs `room` m clear round it (a big one's span).
    pub(crate) fn spot_crowded(
        &self,
        at: (f64, f64),
        me: Option<u8>,
        units: &[usize],
        room: f64,
    ) -> bool {
        let m = crate::aaa::M_PER_MAP / 32.0;
        let room = room.max(SPOT_TAKEN_M);
        let near = |e: f64, n: f64| (e - at.0).hypot(n - at.1) < room;
        let pilots = (0..self.pilot_count()).map(|k| self.pilot_ref(k)).any(|p| {
            Some(p.id) != me
                && !p.absent
                && p.on_ground
                && near(p.p.wx as f64 * m, p.p.wy as f64 * m)
        });
        pilots
            || self.flights.iter().enumerate().any(|(k, f)| {
                !units.contains(&k)
                    && f.flags & fflags::EXISTS != 0
                    && near(f.wx as f64 * m, (0x10_0000 - f.wy) as f64 * m)
            })
    }

    /// Pilot `id`'s start on base object `b`'s apron: on its first free spot past the base
    /// traffic's, facing the runway. None at a carrier, a forward arming and refuelling point,
    /// or a base without a free spot.
    pub fn apron_start_at(&self, b: usize, id: u8) -> Option<PlayerState> {
        let spots = self.base_spots(b);
        // A C-5 keeps its wings clear of the next spots'.
        let pilot = self.pilot_ref(id as usize);
        let room = if pilot.id == id && pilot.galaxy { GALAXY_ROOM_M } else { SPOT_TAKEN_M };
        let past = spots.iter().skip(TRAFFIC_SPOTS);
        let s = past
            .chain(spots.iter().take(TRAFFIC_SPOTS))
            .find(|s| !self.spot_crowded(s.at, Some(id), &[], room))?;
        Some(PlayerState {
            x: (s.at.0 * WU_PER_M).round() as i32,
            y: (s.at.1 * WU_PER_M).round() as i32,
            heading: heading_of(s.dir) as u16,
            ..self.start_state_at(b)
        })
    }

    /// Pilot `lead` stands on an apron spot (on the ground): the spot.
    pub(crate) fn lead_on_spot(&self, lead: u8) -> Option<Parking> {
        let pilot = self.pilot_ref(lead as usize);
        if !pilot.on_ground {
            return None;
        }
        let m = crate::aaa::M_PER_MAP / 32.0;
        let (e, n) = (pilot.p.wx as f64 * m, pilot.p.wy as f64 * m);
        self.parking_spots().iter().copied().find(|p| (p.at.0 - e).hypot(p.at.1 - n) < ON_SPOT_M)
    }

    /// The free apron spot nearest pilot `lead`, for a wingman `room` m wide (its span): not one
    /// of the base traffic's at base `home` (theirs only when no other is free).
    pub(crate) fn wing_spot(&self, lead: u8, home: usize, room: f64) -> Option<Parking> {
        let pilot = self.pilot_ref(lead as usize);
        let m = crate::aaa::M_PER_MAP / 32.0;
        let (e, n) = (pilot.p.wx as f64 * m, pilot.p.wy as f64 * m);
        let d = |p: &Parking| (p.at.0 - e).hypot(p.at.1 - n);
        let traffic: Vec<Parking> = self.base_spots(home).into_iter().take(TRAFFIC_SPOTS).collect();
        let free: Vec<Parking> = self
            .parking_spots()
            .iter()
            .copied()
            .filter(|p| d(p) < WING_REACH_M && !self.spot_crowded(p.at, None, &[], room))
            .collect();
        let nearest = |ok: &dyn Fn(&Parking) -> bool| {
            free.iter().copied().filter(|p| ok(p)).min_by(|a, b| d(a).total_cmp(&d(b)))
        };
        nearest(&|p| !traffic.contains(p)).or_else(|| nearest(&|_| true))
    }
}
