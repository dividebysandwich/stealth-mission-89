//! The F-16's electrical power and engine start: the ELEC panel (the MAIN PWR switch, CAUTION
//! RESET, the generators' and the battery's lights) and the ENG & JET START panel (the JFS and
//! ENG CONT switches) on the left console. The engine itself is `flight::start`'s.
//!
//! - The battery (MAIN PWR at BATT or MAIN PWR) lights the warning lights and feeds the
//!   igniters, `BATTERY_SECS` long; nothing else works on it. With MAIN PWR at OFF on the
//!   ground the crew charges it again.
//! - The jet fuel starter (JFS) runs up on compressed accumulators: START 1 takes one, START 2
//!   both (and runs up faster). Once it runs (the RUN light) it turns the engine to some 25 %.
//!   At `JFS_OFF_RPM` it has done its work and the switch goes back to OFF. The running engine's
//!   hydraulics charge the accumulators, else the ground crew pumps them up.
//! - The standby generator comes on line at `GEN_RPM`, the main generator `MAIN_GEN_SECS`
//!   later: from then on the avionics have power (with MAIN PWR at MAIN PWR). In the air with
//!   the generators lost the emergency power unit (EPU) feeds them, `EPU_SECS` long.
//! - ENG CONT at SEC (under its guard) runs the engine on its secondary control: no afterburner.

use crate::flight::start::Supply;

/// Seconds the battery lasts by itself, and how much faster it is charged.
pub const BATTERY_SECS: f32 = 300.0;
const CHARGE: f32 = 5.0;
/// The battery's FAIL light comes on with this left (s).
const BATTERY_LOW: f32 = 30.0;
/// The engine speeds (%) the generators come on line and the JFS is shut off at.
pub const GEN_RPM: f32 = 60.0;
pub const JFS_OFF_RPM: f32 = 55.0;
const MAIN_GEN_SECS: f32 = 7.0;
pub const EPU_SECS: f32 = 600.0;
/// Seconds the JFS takes to run up on one accumulator and on both.
const JFS_SECS: [f32; 2] = [26.0, 16.0];
const JFS_STOP_SECS: f32 = 12.0;
/// The speed (%) it turns the engine towards.
const CRANK_RPM: f32 = 27.0;
/// Seconds both accumulators take to fill: by the engine's hydraulics, by hand.
const ACCU_SECS: (f32, f32) = (30.0, 60.0);
/// Where the JFS can be started in the air (ft, kt).
const JFS_AIR: (f32, f32) = (20_000.0, 400.0);
/// The engine speeds (%) that put out the HYD/OIL PRESS and SEC lights.
const OIL_RPM: f32 = 52.0;
const SEC_RPM: f32 = 20.0;
/// Seconds the AB RESET switch stays where it is held before it springs back.
const SPRING_SECS: f32 = 0.6;

/// The MAIN PWR switch, aft to forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MainPwr {
    Off,
    Batt,
    Main,
}

impl MainPwr {
    const ALL: [MainPwr; 3] = [MainPwr::Off, MainPwr::Batt, MainPwr::Main];

    pub fn name(self) -> &'static str {
        ["MAIN PWR OFF", "MAIN PWR BATT", "MAIN PWR ON"][self as usize]
    }
}

/// The JFS switch, forward to aft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jfs {
    Start1,
    Off,
    Start2,
}

/// A light of the two panels, and the warning and caution lights that go with the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Light {
    /// The ELEC panel's: FLCS PMG over MAIN GEN, STBY GEN, EPU GEN over EPU PMG, the battery's
    /// TO FLCS over FLCS RLY, its FAIL.
    MainGen,
    StbyGen,
    Epu,
    Flcs,
    Fail,
    /// The JFS's green RUN.
    JfsRun,
    /// Red, right of the glare shield; amber, on the caution panel.
    HydOil,
    ElecSys,
    Sec,
}

impl Light {
    /// Its legends, top and bottom.
    pub fn legends(self) -> [&'static str; 2] {
        match self {
            Light::MainGen => ["FLCS PMG", "MAIN GEN"],
            Light::StbyGen => ["STBY GEN", ""],
            Light::Epu => ["EPU GEN", "EPU PMG"],
            Light::Flcs => ["TO FLCS", "FLCS RLY"],
            Light::Fail => ["FAIL", ""],
            Light::JfsRun => ["RUN", ""],
            Light::HydOil => ["HYD/OIL", "PRESS"],
            Light::ElecSys => ["ELEC", "SYS"],
            Light::Sec => ["SEC", ""],
        }
    }
}

/// How the aircraft is, for the electrics: the engine's speed (%), on the ground, its altitude
/// (ft) and airspeed (kt).
#[derive(Debug, Clone, Copy, Default)]
pub struct Flying {
    pub rpm: f32,
    pub on_ground: bool,
    pub alt_ft: f32,
    pub knots: f32,
}

/// The two panels' switches and what hangs on them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub main_pwr: MainPwr,
    pub jfs: Jfs,
    /// The ENG CONT switch at SEC, and its guard up.
    pub sec: bool,
    pub guard_up: bool,
    /// The AB RESET switch held forward (-1) or aft (1), the seconds until it springs back; the
    /// MAX POWER switch (neither does anything on this engine).
    pub ab_reset: i8,
    spring: f32,
    pub max_power: bool,
    /// Seconds the battery has left; the accumulators' charge (0..2); the EPU's seconds left.
    pub battery: f32,
    pub accumulators: f32,
    pub epu_left: f32,
    /// The JFS is running or running up, its speed (0..1) and the seconds it takes.
    pub jfs_on: bool,
    pub jfs_speed: f32,
    jfs_secs: f32,
    /// Asked to start without the accumulators for it (shown once).
    pub jfs_refused: bool,
    /// Seconds the engine has been fast enough for the generators.
    gen_secs: f32,
    epu: bool,
    /// CAUTION RESET pressed for the electrical fault there is.
    caution_reset: bool,
    /// As the aircraft was last.
    flying: Flying2,
}

/// What the lights need of `Flying`, kept.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Flying2 {
    rpm: f32,
    in_jfs_envelope: bool,
}

impl Default for Start {
    fn default() -> Self {
        Self::warm()
    }
}

impl Start {
    /// The engine running, the generators on line.
    pub fn warm() -> Self {
        Self {
            main_pwr: MainPwr::Main,
            jfs: Jfs::Off,
            sec: false,
            guard_up: false,
            ab_reset: 0,
            spring: 0.0,
            max_power: false,
            battery: BATTERY_SECS,
            accumulators: 2.0,
            epu_left: EPU_SECS,
            jfs_on: false,
            jfs_speed: 0.0,
            jfs_secs: JFS_SECS[1],
            jfs_refused: false,
            gen_secs: MAIN_GEN_SECS + 1.0,
            epu: false,
            caution_reset: false,
            flying: Flying2 { rpm: 100.0, in_jfs_envelope: true },
        }
    }

    /// Everything off, charged.
    pub fn cold() -> Self {
        Self {
            main_pwr: MainPwr::Off,
            gen_secs: 0.0,
            flying: Flying2 { rpm: 0.0, in_jfs_envelope: true },
            ..Self::warm()
        }
    }

    fn stby_gen(&self) -> bool {
        self.main_pwr == MainPwr::Main && self.gen_secs > 0.0
    }

    fn main_gen(&self) -> bool {
        self.stby_gen() && self.gen_secs >= MAIN_GEN_SECS
    }

    /// The avionics have power: a generator or the EPU.
    pub fn ac(&self) -> bool {
        self.stby_gen() || self.epu
    }

    /// The lights have power: that, or the battery.
    pub fn powered(&self) -> bool {
        self.ac() || (self.main_pwr != MainPwr::Off && self.battery > 0.0)
    }

    /// The JFS has run up.
    pub fn jfs_runs(&self) -> bool {
        self.jfs_on && self.jfs_speed >= 1.0
    }

    /// The MAIN PWR switch a step forward or aft.
    pub fn turn_main_pwr(&mut self, forward: bool) {
        let i = self.main_pwr as usize;
        self.main_pwr = MainPwr::ALL[if forward { (i + 1).min(2) } else { i.saturating_sub(1) }];
    }

    /// The JFS switch a step aft or forward: out of OFF it starts the JFS (with power and the
    /// accumulators for it, else it springs back), to OFF it shuts it down.
    pub fn turn_jfs(&mut self, aft: bool) {
        let to = match (self.jfs, aft) {
            (Jfs::Start1, true) | (Jfs::Start2, false) => Jfs::Off,
            (Jfs::Off, true) => Jfs::Start2,
            (Jfs::Off, false) => Jfs::Start1,
            (now, _) => now,
        };
        if to == self.jfs {
            return;
        }
        self.jfs = to;
        let (need, secs) = match to {
            Jfs::Off => {
                self.jfs_on = false;
                return;
            }
            Jfs::Start1 => (1.0, JFS_SECS[0]),
            Jfs::Start2 => (2.0, JFS_SECS[1]),
        };
        let charged = self.accumulators >= need - 0.05;
        if charged && self.powered() && self.flying.in_jfs_envelope {
            self.accumulators = (self.accumulators - need).max(0.0);
            (self.jfs_on, self.jfs_secs) = (true, secs);
        } else {
            self.jfs = Jfs::Off;
            self.jfs_refused = self.powered();
        }
    }

    /// ENG CONT: only with its guard up; the guard closed puts it back to PRI.
    pub fn turn_eng_cont(&mut self) {
        if self.guard_up {
            self.sec = !self.sec;
        }
    }

    pub fn turn_guard(&mut self) {
        self.guard_up = !self.guard_up;
        self.sec &= self.guard_up;
    }

    pub fn hold_ab_reset(&mut self, forward: bool) {
        (self.ab_reset, self.spring) = (if forward { -1 } else { 1 }, SPRING_SECS);
    }

    pub fn reset_caution(&mut self) {
        self.caution_reset = true;
    }

    /// `dt` seconds on. Returns what the engine gets for its start.
    pub fn tick(&mut self, dt: f32, f: Flying) -> Supply {
        self.flying = Flying2 {
            rpm: f.rpm,
            in_jfs_envelope: f.on_ground || (f.alt_ft < JFS_AIR.0 && f.knots < JFS_AIR.1),
        };
        self.spring -= dt;
        if self.spring <= 0.0 {
            self.ab_reset = 0;
        }
        // The generators, the EPU in their place in the air.
        self.gen_secs = if f.rpm >= GEN_RPM { self.gen_secs + dt } else { 0.0 };
        self.epu = self.main_pwr == MainPwr::Main
            && !self.stby_gen()
            && !f.on_ground
            && self.epu_left > 0.0;
        if self.epu {
            self.epu_left -= dt;
        }
        if self.main_gen() {
            self.caution_reset = false;
        }
        // The battery.
        if self.ac() || (self.main_pwr == MainPwr::Off && f.on_ground) {
            self.battery = (self.battery + CHARGE * dt).min(BATTERY_SECS);
        } else if self.main_pwr != MainPwr::Off {
            self.battery = (self.battery - dt).max(0.0);
        }
        // The JFS: shut off with the engine up to speed, or without power.
        if self.jfs_on && (f.rpm >= JFS_OFF_RPM || !self.powered()) {
            (self.jfs_on, self.jfs) = (false, Jfs::Off);
        }
        self.jfs_speed = if self.jfs_on {
            (self.jfs_speed + dt / self.jfs_secs).min(1.0)
        } else {
            (self.jfs_speed - dt / JFS_STOP_SECS).max(0.0)
        };
        if !self.jfs_on {
            let secs = if f.rpm >= GEN_RPM {
                Some(ACCU_SECS.0)
            } else {
                f.on_ground.then_some(ACCU_SECS.1)
            };
            if let Some(secs) = secs {
                self.accumulators = (self.accumulators + 2.0 * dt / secs).min(2.0);
            }
        }
        Supply { crank: if self.jfs_runs() { CRANK_RPM } else { 0.0 }, ignition: self.powered() }
    }

    /// Whether a light's top and bottom legends are lit.
    pub fn lit(&self, light: Light) -> [bool; 2] {
        if !self.powered() {
            return [false; 2];
        }
        let both = |on: bool| [on; 2];
        let on_battery = !self.ac();
        match light {
            Light::MainGen => [false, !self.main_gen()],
            Light::StbyGen => [!self.stby_gen(), false],
            // (Lit only with the EPU asked for and not delivering.)
            Light::Epu => both(false),
            // The battery feeds the flight controls once the JFS runs.
            Light::Flcs => [on_battery && self.jfs_runs(), on_battery && !self.jfs_runs()],
            Light::Fail => [self.battery < BATTERY_LOW && on_battery, false],
            Light::JfsRun => [self.jfs_runs(), false],
            Light::HydOil => both(self.flying.rpm < OIL_RPM),
            Light::ElecSys => both(!self.main_gen() && !self.caution_reset),
            Light::Sec => [self.sec || self.flying.rpm < SEC_RPM, false],
        }
    }

    /// The ENGINE warning light: the engine below idle.
    pub fn engine_light(&self) -> bool {
        self.powered() && self.flying.rpm < GEN_RPM
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::start::{Core, StartSpec};

    /// The panels and an engine together on the ground.
    struct Jet {
        s: Start,
        core: Option<Core>,
    }

    impl Jet {
        fn cold() -> Self {
            Self { s: Start::cold(), core: Some(Core::cold()) }
        }

        fn rpm(&self) -> f32 {
            self.core.map_or(StartSpec::F16.idle_rpm, |c| c.rpm)
        }

        /// Runs until `done` (at most `most` seconds); the seconds it took.
        fn until(&mut self, most: f32, done: impl Fn(&Jet) -> bool) -> Option<f32> {
            let dt = 1.0 / 30.0;
            let mut t = 0.0;
            while !done(self) {
                let f = Flying { rpm: self.rpm(), on_ground: true, ..Default::default() };
                let supply = self.s.tick(dt, f);
                if let Some(c) = &mut self.core {
                    c.supply = supply;
                    if c.step(dt, &StartSpec::F16, 0.0, true) {
                        self.core = None;
                    }
                }
                t += dt;
                if t > most {
                    return None;
                }
            }
            Some(t)
        }

        fn wait(&mut self, secs: f32) {
            assert!(self.until(secs, |_| false).is_none());
        }

        fn lit(&self, l: Light) -> [bool; 2] {
            self.s.lit(l)
        }
    }

    /// The whole procedure, the lights as the manual has them on the way.
    #[test]
    fn start_procedure() {
        use Light::*;
        let mut j = Jet::cold();
        j.wait(1.0);
        for l in [MainGen, StbyGen, Epu, Flcs, Fail, JfsRun, HydOil, ElecSys, Sec] {
            assert_eq!(j.lit(l), [false; 2], "{l:?} without power");
        }
        // MAIN PWR to BATT, then to MAIN PWR.
        j.s.turn_main_pwr(true);
        j.wait(1.0);
        assert_eq!(j.s.main_pwr, MainPwr::Batt);
        assert_eq!(j.lit(Flcs), [false, true]);
        j.s.turn_main_pwr(true);
        j.wait(1.0);
        assert!(!j.s.ac() && j.s.powered() && j.s.engine_light());
        assert_eq!((j.lit(MainGen), j.lit(StbyGen)), ([false, true], [true, false]));
        for l in [HydOil, ElecSys] {
            assert_eq!(j.lit(l), [true; 2], "{l:?}");
        }
        assert!(j.lit(Sec)[0] && j.lit(Epu) == [false; 2]);
        // JFS to START 2: running within 30 s; FLCS RLY out, TO FLCS on.
        j.s.turn_jfs(true);
        assert_eq!(j.s.jfs, Jfs::Start2);
        let t = j.until(30.0, |j| j.s.jfs_runs()).expect("the JFS runs");
        assert!(t > 5.0);
        assert_eq!((j.lit(JfsRun)[0], j.lit(Flcs)), (true, [true, false]));
        // It turns the engine to 20 %, where SEC goes out, and holds it below 30 %.
        j.until(30.0, |j| j.rpm() >= 20.0).expect("20 %");
        j.wait(0.1);
        assert!(!j.lit(Sec)[0]);
        j.wait(20.0);
        assert!((20.0..30.0).contains(&j.rpm()), "{}", j.rpm());
        // The throttle to idle: it lights and runs up; the JFS goes off by itself.
        j.core.as_mut().unwrap().cut_off = false;
        j.until(10.0, |j| j.core.is_some_and(|c| c.lit)).expect("light-off");
        j.until(60.0, |j| !j.s.jfs_on).expect("the JFS off");
        assert!(j.rpm() >= JFS_OFF_RPM && j.s.jfs == Jfs::Off && !j.s.ac());
        j.until(20.0, |j| j.s.ac()).expect("the standby generator");
        assert!(!j.lit(StbyGen)[0] && j.lit(MainGen)[1] && !j.s.engine_light());
        let t = j.until(20.0, |j| j.s.main_gen()).expect("the main generator");
        assert!((5.0..10.0).contains(&t), "{t} s later");
        j.until(20.0, |j| j.core.is_none()).expect("at idle");
        for l in [MainGen, StbyGen, Epu, Flcs, Fail, JfsRun, HydOil, ElecSys, Sec] {
            assert_eq!(j.lit(l), [false; 2], "{l:?} at idle");
        }
    }

    /// Without power the JFS switch springs back; START 2 takes both accumulators, which the
    /// crew pumps up again; the battery is flat after five minutes and charged with MAIN PWR off.
    #[test]
    fn battery_and_accumulators() {
        let mut j = Jet::cold();
        j.s.turn_jfs(true);
        assert!(j.s.jfs == Jfs::Off && !j.s.jfs_on && j.s.accumulators == 2.0);
        j.s.turn_main_pwr(true);
        j.s.turn_jfs(true);
        assert!(j.s.jfs_on && j.s.accumulators == 0.0);
        j.s.turn_jfs(false);
        assert!(!j.s.jfs_on);
        j.s.turn_jfs(false);
        assert!(j.s.jfs == Jfs::Off && j.s.jfs_refused, "no accumulator for START 1");
        j.wait(35.0);
        j.s.turn_jfs(false);
        assert!(j.s.jfs == Jfs::Start1 && j.s.jfs_on, "{}", j.s.accumulators);
        j.s.turn_jfs(true);
        j.wait(BATTERY_SECS);
        assert!(!j.s.powered());
        j.s.turn_main_pwr(false);
        j.wait(BATTERY_SECS / CHARGE + 1.0);
        j.s.turn_main_pwr(true);
        assert!(j.s.powered() && !j.lit(Light::Fail)[0]);
    }

    /// In the air the EPU feeds the avionics with the engine out; ENG CONT needs its guard up.
    #[test]
    fn epu_and_engine_control() {
        let mut s = Start::warm();
        let f = Flying { rpm: 15.0, on_ground: false, alt_ft: 10_000.0, knots: 250.0 };
        s.tick(0.1, f);
        assert!(s.ac() && s.lit(Light::MainGen)[1]);
        s.tick(0.1, Flying { on_ground: true, ..f });
        assert!(!s.ac());
        s.turn_eng_cont();
        assert!(!s.sec);
        s.turn_guard();
        s.turn_eng_cont();
        assert!(s.sec && s.lit(Light::Sec)[0]);
        s.turn_guard();
        assert!(!s.sec);
        s.hold_ab_reset(true);
        s.tick(0.1, f);
        assert_eq!(s.ab_reset, -1);
        s.tick(1.0, f);
        assert_eq!(s.ab_reset, 0);
    }
}
