//! How badly a runway was bombed: every hit on one, the hit that closes it and those on it
//! once closed, is reported ([`SimEvent::RunwayHit`]) with the weapon that made it. The
//! campaign reckons from them how long its repair takes.
//!
//! Positions are in metres east and north.

use stealth_i18n::text;

use crate::Sim;
use crate::aaa::M_PER_MAP;
use crate::types::*;

/// The target class of a runway object (`assets/sim/units.ron`).
const RUNWAY_CLASS: i32 = 1;
/// The margin (m) round a runway a bomb still counts in: its place is known to a map unit.
const BOMB_MARGIN_M: f64 = M_PER_MAP;
/// Without the airfields' layout (the classic theaters): how near (m) a runway object a hit
/// must be.
const RUNWAY_OBJECT_M: f64 = 600.0;

impl Sim {
    /// Runway object `k` is out of action.
    pub(crate) fn runway_closed(&self, k: usize) -> bool {
        self.objects[k].flags & oflags::DESTROYED != 0
    }

    /// The runway object (closed or not; one weapon `w` can harm) of the runway a hit at `e`,
    /// `n` is on, or within `margin` of.
    pub(crate) fn runway_under(&self, w: i32, e: f64, n: f64, margin: f64) -> Option<usize> {
        // On a runway's surface: its object is the nearest runway object to the runway's
        // middle.
        let runways = self.runways();
        let (from, reach) = if runways.is_empty() {
            ((e, n), RUNWAY_OBJECT_M)
        } else {
            let r = runways.iter().find(|r| {
                let (dx, dy) = (e - r.c.0, n - r.c.1);
                let along = dx * r.axis.0 + dy * r.axis.1;
                let across = -dx * r.axis.1 + dy * r.axis.0;
                along.abs() <= r.half_len + margin && across.abs() <= r.half_width + margin
            })?;
            (r.c, r.half_len + 300.0)
        };
        (1..self.objects.len())
            .filter(|&k| self.category(k as i32) == RUNWAY_CLASS && self.compat(w, k as i32) > 0)
            .map(|k| {
                let at = crate::asw::object_metres(&self.objects[k]);
                (k, (at[0] - from.0).hypot(at[1] - from.1))
            })
            .filter(|&(_, d)| d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }

    /// A bomb of the active pilot's, weapon `w`, went off at map point `at` and destroyed
    /// object `killed` (None: nothing): reported if that closed a runway, or if it fell on one
    /// closed already. Returns the closed runway it hit once more.
    pub(crate) fn runway_bombed(
        &mut self,
        w: i32,
        at: (i32, i32),
        killed: Option<usize>,
    ) -> Option<usize> {
        let closing = killed.filter(|&k| k > 0 && self.category(k as i32) == RUNWAY_CLASS);
        let object = closing.or_else(|| {
            let e = (at.0 as f64 + 0.5) * M_PER_MAP;
            let n = ((0x8000 - at.1) as f64 - 0.5) * M_PER_MAP;
            self.runway_under(w, e, n, BOMB_MARGIN_M).filter(|&k| self.runway_closed(k))
        })?;
        self.emit(SimEvent::RunwayHit {
            object,
            weapon: w as u8,
            closing: closing.is_some(),
            craters: 0,
            mines: 0,
            by: self.credit,
        });
        closing.is_none().then_some(object)
    }

    /// The message that weapon `w` hit runway `k` (closed already).
    pub(crate) fn runway_hit_text(&self, w: i32, k: usize) -> stealth_i18n::Text {
        let long = &self.weapon_types[(w.max(0) as usize).min(self.weapon_types.len() - 1)];
        text!("sim-target-hit-by", target = self.place_name(k), weapon = long.long_name.to_string())
    }
}
