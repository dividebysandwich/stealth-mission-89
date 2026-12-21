//! An inertial navigation system: its alignment on the ground and the error its position
//! gathers in flight. The F-16's (`viper`), and the other jets' with their own times
//! (`AlignSpec`) and their knobs' positions put as the F-16's knob's (`InsKnob`).
//!
//! Alignment (the AVIONICS POWER panel's INS knob):
//! - NORM aligns in about 8 minutes, STOR HDG (from the heading stored on the last flight) in
//!   about 90 seconds but drifts faster afterwards. The status number counts down: 99 while it
//!   starts, 90 with the altitude, 79 with a heading, 70 when it could navigate (RDY steady),
//!   then the error multiple 60 .. 20, 10 when fully aligned (RDY flashing); 6 with the GPS.
//! - On NORM the position on the INS page must be entered or confirmed (ENTR) within two
//!   minutes, else the alignment is degraded. A wrong position entered stays as an error.
//! - The knob passes NORM between STOR HDG and NAV: an alignment that could navigate (or
//!   does) is kept until the knob has stayed on NORM for five seconds (`NORM_HOLD_SECS`);
//!   only then does the NORM alignment start over, those seconds counted.
//! - Moving the aircraft interrupts it; the knob back to OFF starts it again.
//! - NAV (or CAL) from status 70 on navigates; before that the INS gives no navigation. ATT
//!   is attitude only. INFLT ALIGN aligns again in the air once the GPS has its position.
//!
//! In flight the position error grows as a random walk, faster the worse the alignment (about
//! 0.8 nm an hour aligned fully). The GPS (a mission from 1994 on, its receiver powered and
//! ready) holds it to some 15 m. A FIX over a steerpoint (or with a sensor on it) takes the
//! error out but for the miss; A-CAL the altitude's.

pub use crate::viper::power::InsKnob;
use bevy::math::DVec2;

/// Seconds a NORM alignment takes to status 10, a stored heading one (the F-16's).
pub const NORM_SECS: f32 = 480.0;
pub const STOR_HDG_SECS: f32 = 90.0;

/// A type's alignment: how long its full (NORM) and its fast (stored heading, carrier, ...)
/// alignments take, how much faster the fast one drifts, whether the position must be
/// entered or confirmed during the full one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlignSpec {
    pub norm_secs: f32,
    pub fast_secs: f32,
    pub fast_drift: f32,
    pub confirm: bool,
}

impl AlignSpec {
    pub const F16: Self =
        Self { norm_secs: NORM_SECS, fast_secs: STOR_HDG_SECS, fast_drift: 2.5, confirm: true };
}
/// Seconds to enter or confirm the position on a NORM alignment.
pub const CONFIRM_SECS: f32 = 120.0;
/// Seconds the knob must stay on NORM before it throws a usable alignment away.
pub const NORM_HOLD_SECS: f32 = 5.0;
/// The error's growth fully aligned (m/s: 0.8 nm an hour).
const DRIFT_RATE: f32 = 0.8 * 1852.0 / 3600.0;
/// The error the GPS holds it to (m), and how fast it brings it there (s).
const GPS_ERROR: f64 = 15.0;
const GPS_TIME: f32 = 10.0;
/// Seconds an in-flight alignment takes with the GPS.
const INFLIGHT_SECS: f32 = 60.0;
/// The altitude error's growth (ft/s at quality 1).
const ALT_DRIFT: f32 = 50.0 / 3600.0;

/// The alignment's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Norm,
    StorHdg,
    Inflight,
}

/// The INS's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ins {
    /// The alignment under way (the knob on NORM, STOR HDG or INFLT ALIGN), its seconds.
    pub align: Option<Align>,
    pub elapsed: f32,
    /// The last alignment's status number (99 .. 10), kept when the knob leaves it.
    pub status: u8,
    /// The position was entered or confirmed in time.
    pub confirmed: bool,
    /// The aircraft moved while it aligned: stopped until it starts again.
    pub interrupted: bool,
    /// Where the knob last took effect (NORM only once held there, `NORM_HOLD_SECS`), the
    /// seconds it has been held on NORM meanwhile, and the position confirmed in them.
    knob: InsKnob,
    held: f32,
    held_confirmed: bool,
    /// Navigating (NAV or CAL with a usable alignment): its drift's multiple of the full
    /// alignment's.
    pub nav: Option<f32>,
    /// The position error (m east, north: where the INS thinks it is less where it is) and the
    /// altitude's (ft).
    pub error: DVec2,
    pub alt_error: f32,
    /// The random walk's heading (rad).
    walk: f32,
    /// A random state for the walk.
    seed: u32,
    /// The type's times.
    pub spec: AlignSpec,
}

impl Default for Ins {
    fn default() -> Self {
        Self::aligned()
    }
}

impl Ins {
    /// Aligned and navigating, as handed over running.
    pub fn aligned() -> Self {
        Self {
            align: None,
            elapsed: NORM_SECS,
            status: 10,
            confirmed: true,
            interrupted: false,
            knob: InsKnob::Nav,
            held: 0.0,
            held_confirmed: false,
            nav: Some(1.0),
            error: DVec2::ZERO,
            alt_error: 0.0,
            walk: 0.7,
            seed: 0x9e37_79b9,
            spec: AlignSpec::F16,
        }
    }

    /// Off and never aligned, a type's (the cold start).
    pub fn off_with(spec: AlignSpec) -> Self {
        Self { spec, ..Self::off() }
    }

    /// Aligned and navigating, a type's.
    pub fn aligned_with(spec: AlignSpec) -> Self {
        Self { spec, ..Self::aligned() }
    }

    /// Off, never aligned (the cold start).
    pub fn off() -> Self {
        Self {
            elapsed: 0.0,
            status: 99,
            confirmed: false,
            knob: InsKnob::Off,
            nav: None,
            ..Self::aligned()
        }
    }

    /// The position entered or confirmed (ENTR), also for a NORM alignment about to start.
    pub fn confirm(&mut self) {
        self.confirmed = true;
        self.held_confirmed = self.held > 0.0;
    }

    /// An alignment a new one would throw away: navigating, or another kind that could.
    fn usable(&self) -> bool {
        self.nav.is_some()
            || self.align.is_some_and(|k| k != Align::Norm)
                && self.ready().is_some()
                && !self.interrupted
    }

    /// It navigates (the steerpoints can be flown to).
    pub fn navigates(&self) -> bool {
        self.nav.is_some()
    }

    /// RDY: steady from status 70, flashing at 10 and below.
    pub fn ready(&self) -> Option<bool> {
        (self.status <= 70).then_some(self.status <= 10)
    }

    /// The status number of an alignment `t` seconds in.
    fn status_at(&self, kind: Align, t: f32, degraded: bool) -> u8 {
        let total = match kind {
            Align::Norm => self.spec.norm_secs,
            Align::StorHdg => self.spec.fast_secs,
            Align::Inflight => INFLIGHT_SECS,
        };
        // The first steps' share of the whole (99, 90, 79, 70), then 60 down to 10.
        let f = t / total;
        let s: u8 = if f < 0.02 {
            99
        } else if f < 0.08 {
            90
        } else if f < 0.19 {
            79
        } else if f < 0.25 {
            70
        } else if f >= 1.0 {
            10
        } else {
            60 - 10 * ((f - 0.25) / 0.75 * 5.0) as u8
        };
        // A degraded alignment stops short.
        if degraded { s.max(30) } else { s }
    }

    /// The drift's multiple of a full alignment's for the status reached.
    fn quality(&self, kind: Align) -> f32 {
        let base = self.status.max(10) as f32 / 10.0;
        let kind = match kind {
            Align::Norm => 1.0,
            Align::StorHdg => self.spec.fast_drift,
            Align::Inflight => 1.5,
        };
        base * kind * if self.confirmed { 1.0 } else { 3.0 }
    }

    /// `dt` seconds with the knob at `knob`: the aircraft on the ground and still or not, the
    /// GPS with its position or not.
    pub fn tick(&mut self, dt: f32, knob: InsKnob, still: bool, gps: bool) {
        // Passing NORM: as if the knob were still where it was, until it has stayed there.
        let (mut head_start, mut confirmed) = (0.0, false);
        let knob = if knob == InsKnob::Norm && self.usable() && self.held + dt < NORM_HOLD_SECS {
            self.held += dt;
            self.knob
        } else {
            if knob == InsKnob::Norm {
                (head_start, confirmed) = (self.held, self.held_confirmed);
            }
            (self.held, self.held_confirmed) = (0.0, false);
            knob
        };
        self.knob = knob;
        let kind = match knob {
            InsKnob::Norm => Some(Align::Norm),
            InsKnob::StorHdg => Some(Align::StorHdg),
            InsKnob::InfltAlign => Some(Align::Inflight),
            _ => None,
        };
        match (kind, self.align) {
            // Aligning: on, starting over when the kind changes.
            (Some(k), a) => {
                if a != Some(k) {
                    self.align = Some(k);
                    self.elapsed = head_start;
                    self.interrupted = false;
                    self.nav = None;
                    self.confirmed = k != Align::Norm || confirmed || !self.spec.confirm;
                }
                // On the ground it must stand still; in the air it needs the GPS.
                let moving = k != Align::Inflight && !still;
                self.interrupted |= moving;
                if !self.interrupted && (k != Align::Inflight || gps) {
                    self.elapsed += dt;
                }
                let late = k == Align::Norm && !self.confirmed && self.elapsed > CONFIRM_SECS;
                self.status = self.status_at(k, self.elapsed, late);
                if self.status <= 10 && gps {
                    self.status = 6;
                }
            }
            (None, _) => {
                // Leaving an alignment: what it reached is what there is.
                if let Some(k) = self.align.take()
                    && matches!(knob, InsKnob::Nav | InsKnob::Cal)
                    && self.status <= 70
                    && !self.interrupted
                {
                    self.nav = Some(self.quality(k));
                }
                match knob {
                    InsKnob::Off => {
                        // Off: the alignment is lost.
                        *self = Self { seed: self.seed, ..Self::off_with(self.spec) };
                    }
                    InsKnob::Att | InsKnob::StorHdg | InsKnob::Norm | InsKnob::InfltAlign => {
                        self.nav = None
                    }
                    InsKnob::Nav | InsKnob::Cal => {}
                }
            }
        }
        // The error: a random walk while navigating, held small by the GPS.
        if let Some(q) = self.nav {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let r = (self.seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
            self.walk += r * dt * 0.01;
            let step = DVec2::new(self.walk.sin() as f64, self.walk.cos() as f64);
            self.error += step * (q * DRIFT_RATE * dt) as f64;
            self.alt_error += q * ALT_DRIFT * dt;
            if gps {
                let k = (dt / GPS_TIME).min(1.0) as f64;
                let len = self.error.length();
                if len > GPS_ERROR {
                    self.error *= 1.0 - k * (1.0 - GPS_ERROR / len);
                }
                self.alt_error *= 1.0 - k as f32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(ins: &mut Ins, secs: f32, knob: InsKnob, still: bool, gps: bool) {
        let mut t = 0.0;
        while t < secs {
            ins.tick(0.5, knob, still, gps);
            t += 0.5;
        }
    }

    /// NORM: 99, 90, 79, 70 (RDY) ... 10 in eight minutes once the position is confirmed;
    /// NAV then navigates.
    #[test]
    fn a_normal_alignment() {
        let mut ins = Ins::off();
        run(&mut ins, 2.0, InsKnob::Norm, true, false);
        assert_eq!(ins.status, 99);
        run(&mut ins, 20.0, InsKnob::Norm, true, false);
        assert_eq!(ins.status, 90);
        ins.confirmed = true;
        run(&mut ins, 80.0, InsKnob::Norm, true, false);
        assert_eq!((ins.status, ins.ready()), (70, Some(false)));
        run(&mut ins, 380.0, InsKnob::Norm, true, false);
        assert_eq!((ins.status, ins.ready()), (10, Some(true)));
        assert!(!ins.navigates());
        run(&mut ins, 1.0, InsKnob::Nav, true, false);
        assert_eq!(ins.nav, Some(1.0));
    }

    /// STOR HDG is ready in 90 s but drifts faster; unconfirmed NORM is degraded; NAV before
    /// RDY gives no navigation; moving stops it.
    #[test]
    fn short_degraded_early_and_moving() {
        let mut ins = Ins::off();
        run(&mut ins, 91.0, InsKnob::StorHdg, true, false);
        assert_eq!(ins.status, 10);
        run(&mut ins, 1.0, InsKnob::Nav, true, false);
        assert_eq!(ins.nav, Some(2.5));
        let mut ins = Ins::off();
        run(&mut ins, 500.0, InsKnob::Norm, true, false);
        assert_eq!(ins.status, 30, "unconfirmed: degraded");
        run(&mut ins, 1.0, InsKnob::Nav, true, false);
        assert_eq!(ins.nav, Some(9.0));
        let mut ins = Ins::off();
        run(&mut ins, 30.0, InsKnob::Norm, true, false);
        run(&mut ins, 1.0, InsKnob::Nav, true, false);
        assert!(!ins.navigates());
        let mut ins = Ins::off();
        ins.confirmed = true;
        run(&mut ins, 60.0, InsKnob::Norm, true, false);
        run(&mut ins, 60.0, InsKnob::Norm, false, false);
        assert!(ins.interrupted);
        let s = ins.status;
        run(&mut ins, 400.0, InsKnob::Norm, true, false);
        assert_eq!(ins.status, s, "interrupted stays");
        run(&mut ins, 1.0, InsKnob::Off, true, false);
        run(&mut ins, 1.0, InsKnob::Norm, true, false);
        assert!(!ins.interrupted && ins.status == 99);
    }

    /// The knob passing NORM (STOR HDG to NAV, or off NAV and back) keeps the alignment; held
    /// there five seconds it starts a NORM one, those seconds and a position confirmed in them
    /// counted. With nothing to lose NORM starts at once.
    #[test]
    fn norm_only_takes_hold_after_five_seconds() {
        let mut ins = Ins::off();
        run(&mut ins, 91.0, InsKnob::StorHdg, true, false);
        run(&mut ins, 4.0, InsKnob::Norm, true, false);
        assert_eq!((ins.align, ins.status), (Some(Align::StorHdg), 10));
        run(&mut ins, 1.0, InsKnob::Nav, true, false);
        assert_eq!(ins.nav, Some(2.5));
        // Off NAV and back, time and again: each stay counts on its own.
        for _ in 0..3 {
            run(&mut ins, 4.0, InsKnob::Norm, true, false);
            assert!(ins.navigates());
            run(&mut ins, 1.0, InsKnob::Nav, true, false);
            assert_eq!(ins.nav, Some(2.5));
        }
        run(&mut ins, 2.0, InsKnob::Norm, true, false);
        ins.confirm();
        run(&mut ins, 3.5, InsKnob::Norm, true, false);
        assert_eq!((ins.align, ins.nav, ins.status), (Some(Align::Norm), None, 99));
        assert!(ins.confirmed && (ins.elapsed - 5.5).abs() < 0.01, "{}", ins.elapsed);
        // A confirmation from before the knob came to NORM is not this alignment's.
        let mut ins = Ins::aligned();
        run(&mut ins, 6.0, InsKnob::Norm, true, false);
        assert_eq!((ins.align, ins.confirmed), (Some(Align::Norm), false));
        // From OFF, passing STOR HDG.
        let mut ins = Ins::off();
        run(&mut ins, 1.0, InsKnob::StorHdg, true, false);
        run(&mut ins, 0.5, InsKnob::Norm, true, false);
        assert_eq!(ins.align, Some(Align::Norm));
    }

    /// The error grows about 0.8 nm an hour aligned, faster when worse; the GPS holds it.
    #[test]
    fn drift_and_the_gps() {
        let mut ins = Ins::aligned();
        run(&mut ins, 3600.0, InsKnob::Nav, false, false);
        let nm = ins.error.length() / 1852.0;
        assert!((0.2..0.9).contains(&nm), "{nm} nm in an hour");
        run(&mut ins, 300.0, InsKnob::Nav, false, true);
        assert!(ins.error.length() < 25.0, "{}", ins.error.length());
        let mut worse = Ins { nav: Some(5.0), ..Ins::aligned() };
        run(&mut worse, 3600.0, InsKnob::Nav, false, false);
        assert!(worse.error.length() / 1852.0 > nm * 2.0);
    }
}
