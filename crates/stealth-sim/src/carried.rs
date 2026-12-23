//! World objects that go with a custom mission's ground units
//! ([`stealth_mission::custom::carried`]): a mobile SAM's radar site. The object is the site to
//! everything that knows the theater's (the site loop, the warning receiver, anti-radiation
//! missiles, the AI's strikes), the ground unit is what stands and drives there (its model, its
//! blast and gun damage); they stand at the same place and one is destroyed with the other.
//! These objects are the last of the world's, and no tile object of the scenery is theirs.

use serde::{Deserialize, Serialize};

use crate::Sim;
use crate::custom::GroundRun;
use crate::types::*;

/// Ground unit `unit` (`Sim::units`) carries world object `object`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub object: u16,
    pub unit: u16,
}

impl Sim {
    /// World object `i` goes with a custom mission's ground unit (none of the theater's).
    pub fn object_carried(&self, i: usize) -> bool {
        self.placed > 0 && i < self.objects.len() && i >= self.objects.len() - self.placed
    }

    fn links(&self) -> &[Link] {
        self.custom.as_ref().map_or(&[], |r| &r.links)
    }

    /// The ground unit that carries world object `i`.
    pub fn carrier_of(&self, i: usize) -> Option<usize> {
        self.links().iter().find(|l| l.object as usize == i).map(|l| l.unit as usize)
    }

    /// The world object ground unit `k` carries.
    pub fn carried_by(&self, k: usize) -> Option<usize> {
        self.links().iter().find(|l| l.unit as usize == k).map(|l| l.object as usize)
    }

    /// Where the missiles of carried site `i` leave from (world units east, south): its vehicle.
    pub(crate) fn carried_launchers(&self, i: usize) -> Vec<[f64; 2]> {
        let Some(u) = self.carrier_of(i).and_then(|k| self.units.get(k)) else {
            return Vec::new();
        };
        let (x, y) = u.map_xy();
        vec![[x * 32.0, y * 32.0]]
    }

    /// The carried objects are nowhere until their units are placed.
    pub(crate) fn hide_carried(&mut self) {
        let first = self.objects.len() - self.placed.min(self.objects.len());
        for o in &mut self.objects[first..] {
            (o.x, o.y, o.unit_type) = (0, 0, 0);
        }
    }

    /// The units of `g` just placed take their objects, the first of them `object`.
    pub(crate) fn link_carried(&mut self, g: &GroundRun, object: u16, links: &mut Vec<Link>) {
        for (n, &unit) in g.units.iter().enumerate() {
            let link = Link { object: object + n as u16, unit };
            let (i, k) = (link.object as usize, unit as usize);
            let radar = self.campaign.as_ref().and_then(|c| c.original.get(i)).map_or(0, |o| o.0);
            let (Some(o), Some(u)) = (self.objects.get_mut(i), self.units.get(k)) else { continue };
            (o.x, o.y, o.unit_type) = (u.x, u.y, radar);
            links.push(link);
        }
    }

    /// The carried objects where their units are now, and what is destroyed of the two is.
    pub(crate) fn sync_carried(&mut self) {
        for n in 0..self.links().len() {
            let Link { object, unit } = self.links()[n];
            let (i, k) = (object as usize, unit as usize);
            let (Some(o), Some(u)) = (self.objects.get_mut(i), self.units.get_mut(k)) else {
                continue;
            };
            let down = o.flags & oflags::DESTROYED != 0;
            if down && !u.destroyed {
                u.destroyed = true;
                u.burst = 0;
            } else if u.destroyed && !down {
                if o.flags & oflags::RADAR_ID != 0 {
                    self.pl.radar_ids -= 1;
                }
                o.flags = (o.flags | oflags::DESTROYED) & !oflags::SWEPT;
                o.unit_type = 0;
            } else if !down {
                (o.x, o.y) = (u.x, u.y);
            }
        }
    }
}
