//! The F-16's countermeasures dispenser programs (the DED's CMDS pages): each program releases
//! chaff and flares in salvos of bursts. A burst is BQ cartridges BI seconds apart; a program
//! fires SQ bursts SI seconds apart, chaff and flares together. The CMDS panel's PRGM knob
//! picks programs 1-4 and the CMS switch forward (`Action::CmdsDispense`) runs it.
//!
//! The program runs here, in the cockpit: it presses the flare and chaff buttons for the
//! cartridges as they come due, as single releases (`Action::Flare`, `Action::Chaff`), so the
//! simulation and the network see nothing new. When a count falls to its bingo, the voice says
//! so once.

use super::icp::Icp;
use crate::aircraft::AircraftKind;
use crate::input::{Action, ActionEvent};
use bevy::prelude::*;

/// A kind's part of a program: burst quantity and interval (s), salvo quantity and interval
/// (s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burst {
    pub bq: u8,
    pub bi: f32,
    pub sq: u8,
    pub si: f32,
}

impl Burst {
    const NONE: Burst = Burst { bq: 0, bi: 0.02, sq: 1, si: 0.5 };

    /// The times (s from the program's start) of its releases.
    fn times(&self) -> impl Iterator<Item = f32> + '_ {
        (0..self.sq)
            .flat_map(move |s| (0..self.bq).map(move |b| s as f32 * self.si + b as f32 * self.bi))
    }

    /// How many cartridges it releases.
    pub fn count(&self) -> u32 {
        self.bq as u32 * self.sq as u32
    }
}

/// A program: its chaff and its flares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Program {
    pub chaff: Burst,
    pub flare: Burst,
}

/// The programs the panel and the DED have.
pub const PROGRAMS: usize = 6;
/// The PRGM knob's programs.
pub const KNOB_PROGRAMS: u8 = 4;

/// The programs as loaded on the ground: 1 both, 2 chaff, 3 flares, 4 a heavy one of both; 5
/// and 6 as 1.
pub fn defaults() -> [Program; PROGRAMS] {
    let both = Program {
        chaff: Burst { bq: 2, bi: 0.1, sq: 2, si: 1.0 },
        flare: Burst { bq: 2, bi: 0.1, sq: 2, si: 1.0 },
    };
    [
        both,
        Program { chaff: Burst { bq: 4, bi: 0.25, sq: 2, si: 1.5 }, flare: Burst::NONE },
        Program { chaff: Burst::NONE, flare: Burst { bq: 4, bi: 0.25, sq: 2, si: 1.5 } },
        Program {
            chaff: Burst { bq: 2, bi: 0.1, sq: 4, si: 1.0 },
            flare: Burst { bq: 2, bi: 0.1, sq: 4, si: 1.0 },
        },
        both,
        both,
    ]
}

/// A release: chaff or a flare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cart {
    Chaff,
    Flare,
}

/// A program's releases in time order (s from its start).
fn schedule(p: &Program) -> Vec<(f32, Cart)> {
    let mut v: Vec<(f32, Cart)> = p
        .chaff
        .times()
        .map(|t| (t, Cart::Chaff))
        .chain(p.flare.times().map(|t| (t, Cart::Flare)))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// A program running: its releases still to come and the time into it; the counts last seen
/// (for the bingo calls).
#[derive(Resource, Default)]
pub struct Dispenser {
    due: Vec<(f32, Cart)>,
    t: f32,
    seen: Option<(u32, u32)>,
}

impl Dispenser {
    pub fn running(&self) -> bool {
        !self.due.is_empty()
    }

    /// Starts a program (not while one runs).
    fn start(&mut self, p: &Program) -> bool {
        if self.running() {
            return false;
        }
        self.due = schedule(p);
        self.t = 0.0;
        true
    }

    /// The releases due after `dt` more seconds: at most one of each kind a frame (the
    /// simulation takes one a tick), the rest left for the next.
    fn tick(&mut self, dt: f32) -> (bool, bool) {
        self.t += dt;
        let mut out = (false, false);
        let t = self.t;
        let mut k = 0;
        while k < self.due.len() && self.due[k].0 <= t {
            let slot = match self.due[k].1 {
                Cart::Chaff => &mut out.0,
                Cart::Flare => &mut out.1,
            };
            if *slot {
                k += 1;
                continue;
            }
            *slot = true;
            self.due.remove(k);
        }
        out
    }
}

/// Runs the programs, and calls the bingo counts.
#[allow(clippy::too_many_arguments)]
pub(super) fn dispense(
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    icp: Res<Icp>,
    cm: Res<crate::panel::Countermeasures>,
    mut actions: ParamSet<(MessageReader<ActionEvent>, MessageWriter<ActionEvent>)>,
    mut dispenser: ResMut<Dispenser>,
    mut msg: ResMut<crate::hud::HudMessages>,
    tts: Option<ResMut<crate::tts::Tts>>,
) {
    if settings.aircraft != AircraftKind::F16 {
        actions.p0().clear();
        return;
    }
    let pressed = actions.p0().read().any(|a| a.0 == Action::CmdsDispense);
    let mut say = None;
    if pressed {
        let p = icp.programs[(icp.cmds_prgm.clamp(1, KNOB_PROGRAMS) - 1) as usize];
        if dispenser.start(&p) && icp.cmds_fdbk {
            say = Some(match (p.chaff.count() > 0, p.flare.count() > 0) {
                (true, true) => "Chaff, flare.",
                (true, false) => "Chaff.",
                _ => "Flare.",
            });
        }
    }
    let (chaff, flare) = dispenser.tick(time.delta_secs());
    if chaff {
        actions.p1().write(ActionEvent(Action::Chaff));
    }
    if flare {
        actions.p1().write(ActionEvent(Action::Flare));
    }
    // A count falling to its bingo: called once.
    let now = (cm.chaff, cm.flares);
    if let Some((c0, f0)) = dispenser.seen
        && icp.cmds_bingo
    {
        if c0 > icp.chaff_bingo && now.0 <= icp.chaff_bingo {
            msg.show("CHAFF LOW");
            say = Some(if now.0 == 0 { "Chaff out." } else { "Chaff low." });
        }
        if f0 > icp.flare_bingo && now.1 <= icp.flare_bingo {
            msg.show("FLARE LOW");
            say = Some(if now.1 == 0 { "Flare out." } else { "Flare low." });
        }
    }
    dispenser.seen = Some(now);
    if let (Some(line), Some(mut tts)) = (say, tts) {
        crate::atc::speak_aircrew(&mut tts, &settings, "VMS", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program's releases come in its bursts and salvos, at most one of a kind a frame.
    #[test]
    fn programs_release_in_bursts_and_salvos() {
        let p = Program {
            chaff: Burst { bq: 2, bi: 0.1, sq: 2, si: 1.0 },
            flare: Burst { bq: 1, bi: 0.1, sq: 3, si: 0.5 },
        };
        assert_eq!((p.chaff.count(), p.flare.count()), (4, 3));
        let s = schedule(&p);
        let times: Vec<f32> = s.iter().map(|x| x.0).collect();
        assert_eq!(times, vec![0.0, 0.0, 0.1, 0.5, 1.0, 1.0, 1.1]);
        let mut d = Dispenser::default();
        assert!(d.start(&p));
        assert!(!d.start(&p), "one program at a time");
        let (mut chaff, mut flare) = (0, 0);
        for _ in 0..200 {
            let (c, f) = d.tick(1.0 / 60.0);
            chaff += c as u32;
            flare += f as u32;
        }
        assert_eq!((chaff, flare), (4, 3));
        assert!(!d.running());
        // A burst faster than the frames still releases every cartridge, a frame apart.
        let fast =
            Program { chaff: Burst { bq: 5, bi: 0.001, sq: 1, si: 1.0 }, flare: Burst::NONE };
        d.start(&fast);
        let n: u32 = (0..5).map(|_| d.tick(1.0 / 60.0).0 as u32).sum();
        assert_eq!(n, 5);
        // The defaults: 2 chaff only, 3 flares only.
        let p = defaults();
        assert_eq!((p[1].flare.count(), p[2].chaff.count()), (0, 0));
    }
}
