//! Quick air defence missions (the single missions' Patriot, Gepard and drone command center):
//! a campaign of its own, never saved, whose enemy attacks the friendly place the player's
//! console defends at once and again whenever the last attack is over.

use crate::CampaignEvent;
use crate::state::*;
use crate::tuning::*;
use stealth_i18n::text;

/// How the enemy attacks a quick mission's place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickAttack {
    /// Strike aircraft (with their escort) on its airfield.
    Raid,
    /// A wave of attack drones (the drone theaters' Gerans).
    Drones,
    /// Helicopters landing troops.
    Insertion,
}

/// The friendly place a quick mission defends: the airfield nearest an enemy base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuickFront {
    pub place: PlaceId,
    /// Where its airfield (else the place) stands, and the enemy base nearest it (map units).
    pub at: (i32, i32),
    pub enemy: (i32, i32),
}

/// A quick mission's attack takes off this soon (s).
pub const QUICK_LEAD: f64 = 30.0;

impl CampaignState {
    /// The friendly place a quick mission defends (None: the enemy has no base).
    pub fn quick_front(&self) -> Option<QuickFront> {
        self.places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.owner == Side::Blue)
            .filter_map(|(k, p)| {
                let field = p.airfield.and_then(|a| self.site(a)).filter(|s| s.alive());
                let at = field.map_or((p.x, p.y), |s| (s.x, s.y));
                let base = self.site(self.nearest_base(Side::Red, at.0, at.1)?)?;
                let d = dist(base.x - at.0, base.y - at.1);
                // An airfield first: the raids' target.
                Some((
                    field.is_none(),
                    d,
                    QuickFront { place: k as PlaceId, at, enemy: (base.x, base.y) },
                ))
            })
            .min_by_key(|&(no_field, d, _)| (no_field, d))
            .map(|(.., f)| f)
    }

    /// The enemy attacks friendly place `place` now, as `how` says, unless such an attack on it
    /// is under way; aircraft and drones take off within `QUICK_LEAD`. False if it cannot (no
    /// base, no drones, no helicopters).
    pub fn quick_attack(
        &mut self,
        place: PlaceId,
        how: QuickAttack,
        ev: &mut Vec<CampaignEvent>,
    ) -> bool {
        let Some(p) = self.places.get(place as usize) else { return false };
        let (x, y, name) = (p.x, p.y, p.name.clone());
        let target = p.airfield.or(p.members.first().copied());
        let now = self.clock;
        let soon = now + QUICK_LEAD;
        match how {
            QuickAttack::Raid | QuickAttack::Drones => {
                let drones = how == QuickAttack::Drones;
                if self.raids.iter().any(|r| r.open() && r.place == place && r.drones == drones) {
                    return true;
                }
                let Some(target) = target else { return false };
                let from = if drones {
                    let half = (DRONE_WAVE as u32).div_ceil(2);
                    self.bases(Side::Red)
                        .into_iter()
                        .filter(|&b| self.available(b, crate::Munition::Geran) >= half)
                        .filter_map(|b| self.site(b).map(|s| (b, dist(s.x - x, s.y - y))))
                        .min_by_key(|b| b.1)
                        .map(|b| b.0)
                } else {
                    self.nearest_base(Side::Red, x, y)
                };
                let Some(from) = from else { return false };
                // (Paid for when it can be: a quick mission's enemy goes anyway.)
                self.pay(Side::Red, if drones { DRONE_COST } else { RAID_COST }, Spend::Operations);
                let id = self.id();
                self.raids.push(Raid {
                    id,
                    due: Vec::new(),
                    side: Side::Red,
                    place,
                    target,
                    from,
                    aircraft: Vec::new(),
                    alive: Vec::new(),
                    state: RaidState::Pending { launch_at: soon },
                    ended: None,
                    escorted: drones,
                    drones,
                    enroute_at: None,
                    sam: None,
                    feint: false,
                });
                let text = if drones {
                    text!("cl-drones-intel", target = self.target_name(target), mins = 1)
                } else {
                    text!("cl-raid-intel", place = name, mins = 1)
                };
                self.note(text.clone());
                self.board_at = f64::MIN;
                ev.push(CampaignEvent::Message(text));
                true
            }
            QuickAttack::Insertion => {
                if self.insertions.iter().any(|i| {
                    i.place == place
                        && matches!(
                            i.state,
                            InsertionState::Pending { .. } | InsertionState::Enroute
                        )
                }) {
                    return true;
                }
                // (At the campaign's own lead: the helicopters are slow to load.)
                match self.order_insertion_for(Side::Red, None, place) {
                    Ok(e) => {
                        ev.extend(e);
                        true
                    }
                    Err(_) => false,
                }
            }
        }
    }
}
