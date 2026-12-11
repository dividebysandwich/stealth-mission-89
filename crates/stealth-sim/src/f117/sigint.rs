//! The F-117's fictional bay-mounted SIGINT pod. DLIR identifies the collection target;
//! the pod accumulates time on it independently of the laser and weapon guidance.

use serde::{Deserialize, Serialize};

use crate::{Sim, types::*};
use stealth_i18n::text;

/// Slant range in map units (64 per displayed kilometre), and seconds of valid collection.
/// Green, regular, veteran, elite. Kept together so the pass envelope and dwell agree.
pub fn envelope(difficulty: u8) -> (f64, f64) {
    match difficulty {
        0 => (15.0 * 64.0, 20.0),
        1 => (12.5 * 64.0, 30.0),
        2 => (10.0 * 64.0, 40.0),
        _ => (8.0 * 64.0, 60.0),
    }
}

/// The optical system's current DLIR track, including its interruption reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Track {
    None,
    Masked,
    Memory,
    Object(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Off,
    BayClosed,
    TrackRequired,
    Masked,
    Memory,
    TargetRequired,
    OutOfRange,
    Obscured,
    Collecting,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cue {
    pub status: Status,
    pub percent: u8,
}

/// Per-pilot collection state. Each objective keeps its own progress through interruptions.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Collector {
    on: bool,
    seconds: [f64; 2],
    objects: [Option<i32>; 2],
    last: Option<usize>,
}

impl Collector {
    pub(crate) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Sim {
    /// Selected pod's display cue and received strength (1.0 is the collection-range
    /// threshold). No usable DLIR signal yields None; collection itself does not depend on
    /// the display or the selected store. This is read-only and consumes no simulation RNG.
    pub fn sigint_display(&self) -> Option<(Cue, Option<f32>)> {
        if self.selected_spec() != -1 || self.selected_weapon().1 <= 0 {
            return None;
        }
        let cue = self.pl.targeting.sigint?;
        let signal = match cue.status {
            Status::Collecting | Status::Complete | Status::OutOfRange => {
                self.valid_gnd().map(|g| {
                    let (limit, _) = envelope(self.diff as u8);
                    (limit / self.sigint_slant_range(&self.objects[g]).max(1.0)) as f32
                })
            }
            _ => None,
        };
        Some((cue, signal))
    }

    /// Returns true when this input uses SIGINT instead of the legacy camera.
    pub(crate) fn update_sigint(&mut self, ps: &PlayerState) -> bool {
        self.pl.targeting.sigint = None;
        let Some(track) = ps.sigint else { return false };
        self.pl.targeting.photo = None;
        self.pl.pflags &= !pflags::CAMERA_VIEW;
        if !self.camera_aboard() {
            self.pl.sigint = Collector::default();
            return true;
        }
        for k in 0..2 {
            let t = self.pl.targets[k];
            let object = (t.mission_type == 1).then_some(t.object);
            if self.pl.sigint.objects[k] != object {
                self.pl.sigint.objects[k] = object;
                self.pl.sigint.seconds[k] = 0.0;
                if self.pl.sigint.last == Some(k) {
                    self.pl.sigint.last = None;
                }
            }
        }
        // Fire is a press, but guard a held/repeated input as well.
        if self.selected_spec() == -1 && ps.cmd.fire && !self.pl.prev_fire && self.pl.eject == 0 {
            self.pl.sigint.on = !self.pl.sigint.on;
            self.msg(text!(if self.pl.sigint.on { "sim-sigint-on" } else { "sim-sigint-off" }));
        }
        let lock = self.pl.gnd_lock;
        let slot = (0..2).find(|&k| self.pl.sigint.objects[k] == Some(lock));
        if let Some(k) = slot {
            self.pl.sigint.last = Some(k);
        }
        let mut status = if !self.pl.sigint.on {
            Status::Off
        } else if self.pl.pflags & pflags::BAY_OPEN == 0 || !self.pl.bay_req {
            Status::BayClosed
        } else {
            match track {
                Track::Masked => Status::Masked,
                Track::Memory => Status::Memory,
                Track::Object(o) if i32::from(o) == lock && self.pl.eject == 0 => {
                    self.sigint_target_status(slot)
                }
                _ => Status::TrackRequired,
            }
        };
        let (_, required) = envelope(self.diff as u8);
        if status == Status::Collecting {
            let k = slot.expect("collection has a recon objective");
            let seconds = &mut self.pl.sigint.seconds[k];
            *seconds = (*seconds + 1.0 / self.fs as f64).min(required);
            if *seconds >= required - 1e-9 {
                *seconds = required;
                if self.mark_target_reached(k) {
                    self.msg(text!("sim-sigint-complete"));
                    // Report objective completion in the debrief, without inventing a photo.
                    self.log_event(if k == 0 { 0x8B } else { 0x4B }, lock);
                }
                status = Status::Complete;
            }
        }
        let percent = self
            .pl
            .sigint
            .last
            .map_or(0, |k| (100.0 * self.pl.sigint.seconds[k] / required + 1e-9).floor() as u8);
        self.pl.targeting.sigint = Some(Cue { status, percent });
        true
    }

    fn sigint_target_status(&self, slot: Option<usize>) -> Status {
        let Some(k) = slot else { return Status::TargetRequired };
        let t = self.pl.targets[k];
        let Some(o) = self.objects.get(t.object as usize) else { return Status::TargetRequired };
        if o.flags & oflags::DESTROYED != 0 {
            return Status::TargetRequired;
        }
        if self.pl.pflags & (pflags::PRIMARY_DONE >> k) != 0 {
            return Status::Complete;
        }
        let (limit, _) = envelope(self.diff as u8);
        if self.sigint_slant_range(o) >= limit {
            return Status::OutOfRange;
        }
        if !self.player_sees(o.x, o.y, 0) {
            return Status::Obscured;
        }
        Status::Collecting
    }

    // Shared by collection and the scope: true altitude, without the legacy high-altitude
    // compression or the aircraft's nose-pointing error. The player view also survives a
    // host snapshot (which omits last_input).
    fn sigint_slant_range(&self, o: &GroundObject) -> f64 {
        let dx = crate::math::s16(o.x - self.pl.p.mx) as f64;
        let dy = crate::math::s16(o.y - self.pl.p.my) as f64;
        let dz = (self.pl.p.alt - self.hill_alt(o.x, o.y)) as f64 / 32.0;
        dx.hypot(dy).hypot(dz)
    }
}
