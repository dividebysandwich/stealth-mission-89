//! What an aircraft's cannon rounds do on the ground: a round that strikes a vehicle, a gun, a
//! launcher, a parked aircraft or a boat wears it down by its punch against the target's
//! toughness, so a soft truck takes a few 20 mm hits and an infantry fighting vehicle many.
//! Buildings, runways and other structures take nothing from gun rounds, tanks only from the
//! A-10's 30 mm and the Apache's (armour piercing or dual purpose rounds).
//!
//! Wear is counted in points (100 destroys the target): toughness / punch hits (both in 20 mm
//! hits, rounded up) destroy a target.

use serde::{Deserialize, Serialize};

use crate::Sim;
use crate::aaa::GroundKind;
use crate::pilot::Pilot;
use crate::tiles::TileHit;
use crate::types::SimEvent;

/// Wear that destroys a target.
pub(crate) const DESTROYED: i32 = 100;
/// A round coming down on a target (in the hit test's reach) strikes it once in so many.
pub(crate) const STRIKE_ODDS: i32 = 3;

/// A pilot's cannon round's punch, in 20 mm rounds: the M3P's .50 cal, the M61's and the
/// M197's 20 mm, the Mauser's 27 mm and the GAU-12's 25 mm, the M230's 30 mm and the GAU-8's.
pub(crate) fn punch(p: &Pilot) -> f64 {
    if p.a10 {
        2.6
    } else if p.apache {
        1.6
    } else if p.tornado || p.harrier {
        1.3
    } else if p.kiowa {
        0.5
    } else {
        1.0
    }
}

/// The AC-130's 40 mm shell's punch on an object.
pub(crate) const BOFORS_PUNCH: f64 = 2.5;

/// The pilot's cannon kills tanks: the A-10's and the Apache's.
pub(crate) fn anti_armour(p: &Pilot) -> bool {
    p.a10 || p.apache
}

/// How many 20 mm hits a ground unit of `kind` takes (None: gun rounds do nothing to it).
pub(crate) fn unit_toughness(kind: GroundKind, anti_armour: bool) -> Option<f64> {
    use GroundKind::*;
    Some(match kind {
        k if k.structure() || k.ship() => return None,
        k if k.tank() && !anti_armour => return None,
        k if k.tank() => 10.0,
        // The armoured personnel carriers' thinner armour.
        k if k.apc() => 6.0,
        k if k.carrier() => 8.0,
        Zsu | Gepard | Zsu572 | M163 | Chaparral | Sa9 | Sa13 | Sa8 | Sa15 => 6.0,
        Manpads => 2.0,
        CivTruck | ArmyTruck | Technical | Usv => 3.0,
        _ => 4.0,
    })
}

/// How many 20 mm hits an object of weapon category `cat` (`TARGET_CLASSES`) takes, for the
/// ones gun rounds destroy at all ([`Sim::gun_effect`]).
pub(crate) fn object_toughness(cat: i32) -> f64 {
    match cat {
        // Aircraft parked in the open.
        2 => 3.0,
        // Small ships.
        12 => 12.0,
        // Armour.
        14 => 10.0,
        // Launchers, radars.
        _ => 4.0,
    }
}

/// The wear one hit does: enough that toughness / punch hits (rounded up) destroy the target.
pub(crate) fn wear(punch: f64, toughness: f64) -> i32 {
    let hits = (toughness / punch).ceil().max(1.0) as i32;
    (DESTROYED + hits - 1) / hits
}

/// An object gun rounds wear down: a world object, or a tile object where it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct WornObject {
    object: i32,
    /// The tile object (level, index, column, row) for the scratch object 0.
    tile: Option<(u8, u16, i32, i32)>,
}

impl WornObject {
    pub(crate) fn new(object: i32, tile: Option<TileHit>) -> Self {
        let tile =
            (object == 0).then_some(tile).flatten().map(|t| (t.level, t.index, t.col, t.row));
        WornObject { object, tile }
    }
}

impl Sim {
    /// Pilot `id`, if in the sim.
    pub(crate) fn pilot_by_id(&self, id: u8) -> Option<&Pilot> {
        (0..self.pilot_count()).map(|k| self.pilot_ref(k)).find(|p| p.id == id)
    }

    /// A round of `punch` strikes object `o` (the active pilot's tile object 0): its wear;
    /// true when that destroys it.
    pub(crate) fn wear_object(&mut self, o: i32, punch: f64) -> bool {
        let at = WornObject::new(o, self.pl.last_tile);
        let hit = wear(punch, object_toughness(self.category(o)));
        let k = match self.object_wear.iter().position(|(w, _)| *w == at) {
            Some(k) => k,
            None => {
                self.object_wear.push((at, 0));
                self.object_wear.len() - 1
            }
        };
        let total = self.object_wear[k].1 as i32 + hit;
        if total >= DESTROYED {
            self.object_wear.swap_remove(k);
            true
        } else {
            self.object_wear[k].1 = total as u8;
            false
        }
    }

    /// Test aid: a gun round of the active pilot's lands at map point `at` (the other events
    /// of the frame dropped): what it does to the units there ([`Self::aaa_damage`]).
    pub fn drop_gun_round(&mut self, at: (f64, f64)) {
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(crate::rng::Rng::new(0x0C4A_77E5));
        }
        self.events.clear();
        self.event_pilot.clear();
        self.event_credit.clear();
        self.credit = Some(self.pl.id);
        let f = (32 * crate::types::ROUND_FINE) as f64;
        self.emit(SimEvent::RoundImpact {
            x: (at.0 * f) as i32,
            y: (at.1 * f) as i32,
            heavy: false,
        });
        self.credit = None;
        self.aaa_damage();
    }

    /// A gun round or a side gun shell wears ground unit `k` down by `hit`: true when that
    /// destroys it (its wear starts over for the unit that takes the slot next).
    pub(crate) fn wear_unit(&mut self, k: usize, hit: i32) -> bool {
        if self.gun_wear.len() < self.units.len() {
            self.gun_wear.resize(self.units.len(), 0);
        }
        let total = self.gun_wear[k] as i32 + hit;
        if total >= DESTROYED {
            self.gun_wear[k] = 0;
            true
        } else {
            self.gun_wear[k] = total as u8;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hits that destroy a target.
    fn hits(punch: f64, toughness: f64) -> i32 {
        (DESTROYED + wear(punch, toughness) - 1) / wear(punch, toughness)
    }

    #[test]
    fn softer_targets_and_bigger_rounds_take_fewer_hits() {
        let t = |k| unit_toughness(k, false).unwrap();
        assert_eq!(hits(1.0, t(GroundKind::ArmyTruck)), 3);
        assert_eq!(hits(1.0, t(GroundKind::Bmp2)), 8);
        assert_eq!(hits(0.5, t(GroundKind::Bmp2)), 15);
        assert_eq!(hits(2.6, t(GroundKind::Bmp2)), 4);
        assert!(hits(1.0, t(GroundKind::Manpads)) >= 2);
        let tank = unit_toughness(GroundKind::T90, true).unwrap();
        assert_eq!(hits(2.6, tank), 4);
        assert_eq!(hits(1.6, tank), 7);
        assert_eq!(unit_toughness(GroundKind::T90, false), None);
        assert_eq!(unit_toughness(GroundKind::AmmoDepot, true), None);
    }
}
