//! Starting an engine, and shutting it down: what its core does while it is not simply running.
//!
//! An aircraft's engine runs all the time (`Aircraft::core` is None) unless the aircraft has a
//! start procedure (`AircraftKind::start_spec`) and begins cold, or its throttle is pulled back
//! to the cut-off. Then `Core` has its speed, its temperature and whether it burns, until it
//! is up to idle and runs again.
//!
//! The parts every aircraft shares are here: light-off, a hot or a hung start with the fuel in
//! too early, the run-up to idle, the run-down, windmilling in the air. What turns the engine
//! and feeds its igniters is the aircraft's own (`Supply`; the F-16's in `viper::start`), set
//! each frame. To give another aircraft a start procedure: its `StartSpec`, a starter that sets
//! its supply, and its cockpit's switches.

use super::Aircraft;

/// An engine's start, as its manual has it (speeds in % of full, temperatures in degrees C).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartSpec {
    /// Idle, where the engine runs by itself with the throttle closed.
    pub idle_rpm: f32,
    /// The fuel may go in from this speed on; below it the start hangs, below `hot_rpm` it
    /// burns too hot.
    pub fuel_rpm: f32,
    pub hot_rpm: f32,
    /// Seconds from the fuel to the light-off.
    pub light_secs: f32,
    /// Seconds from `fuel_rpm` to idle once it burns.
    pub run_up_secs: f32,
    /// The temperature's peak in a good start, and at idle.
    pub peak_temp: f32,
    pub idle_temp: f32,
}

impl StartSpec {
    /// The F-16C's F110-GE-129.
    pub const F16: Self = Self {
        idle_rpm: 65.0,
        fuel_rpm: 20.0,
        hot_rpm: 14.0,
        light_secs: 4.0,
        run_up_secs: 28.0,
        peak_temp: 690.0,
        idle_temp: 350.0,
    };
}

/// What turns the engine and feeds its igniters now.
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Supply {
    /// The speed (%) the starter can turn the engine to (0: none).
    pub crank: f32,
    /// The igniters have power.
    pub ignition: bool,
}

/// A start gone wrong: the fuel in too early.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Fault {
    /// The speed stagnates below idle.
    Hung,
    /// And the turbine gets far too hot.
    Hot,
}

/// Where a hung start stays (share of idle), a hot start's temperature.
const HUNG: f32 = 0.6;
const HOT_TEMP: f32 = 1120.0;
/// The outside temperature (degrees C).
pub const AMBIENT: f32 = 15.0;
/// How fast a starter turns the engine up and how fast it runs down by itself (time constants,
/// s), how fast it cools without and with air drawn through it.
const CRANK_TAU: f32 = 11.0;
const RUN_DOWN_TAU: f32 = 9.0;
const COOL_TAU: f32 = 60.0;
const HEAT_TAU: f32 = 3.0;
/// The airspeed (knots) that windmills the engine to `WINDMILL_RPM`, in proportion below it.
const WINDMILL_KNOTS: f32 = 400.0;
const WINDMILL_RPM: f32 = 25.0;

/// An engine that is not running at idle or above.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Core {
    /// Its speed (%) and its turbine's temperature (degrees C).
    pub rpm: f32,
    pub temp: f32,
    /// The throttle at OFF: no fuel.
    pub cut_off: bool,
    /// It burns.
    pub lit: bool,
    pub fault: Option<Fault>,
    /// Seconds the fuel has been in without a light.
    fuelled: f32,
    /// Where the starter runs (share of its full speed; for its sound).
    #[serde(default)]
    pub starter: f32,
    #[serde(skip)]
    pub supply: Supply,
}

impl Core {
    /// Cold and still, the throttle at OFF.
    pub fn cold() -> Self {
        Self {
            rpm: 0.0,
            temp: AMBIENT,
            cut_off: true,
            lit: false,
            fault: None,
            fuelled: 0.0,
            starter: 0.0,
            supply: Supply::default(),
        }
    }

    /// Just shut down, from idle.
    pub fn shut_down(spec: &StartSpec) -> Self {
        Self { rpm: spec.idle_rpm, temp: spec.idle_temp, ..Self::cold() }
    }

    /// `dt` seconds at `knots` through the air, with fuel or none left. Returns whether the
    /// engine is up to idle.
    pub fn step(&mut self, dt: f32, spec: &StartSpec, knots: f32, fuel: bool) -> bool {
        let windmill = (knots / WINDMILL_KNOTS).min(1.2) * WINDMILL_RPM;
        if self.cut_off || !fuel {
            (self.lit, self.fault, self.fuelled) = (false, None, 0.0);
        } else if !self.lit {
            // The fuel in: it lights after a moment, if it turns at all.
            if self.supply.ignition && self.rpm > 2.0 {
                if self.fuelled == 0.0 {
                    self.fault = if self.rpm < spec.hot_rpm {
                        Some(Fault::Hot)
                    } else if self.rpm < spec.fuel_rpm - 0.5 {
                        Some(Fault::Hung)
                    } else {
                        None
                    };
                }
                self.fuelled += dt;
                self.lit = self.fuelled >= spec.light_secs;
            } else {
                self.fuelled = 0.0;
            }
        }
        // The speed: run up by its own turbine, else turned by the starter or the airflow.
        let toward = |v: f32, to: f32, tau: f32| to + (v - to) * (-dt / tau).exp();
        if self.lit && self.fault.is_none() {
            // Slowly at first, faster as it gets there.
            let span = spec.idle_rpm - spec.fuel_rpm;
            let up = ((self.rpm - spec.fuel_rpm) / span).clamp(0.0, 1.0);
            self.rpm += span / spec.run_up_secs * (0.5 + 1.25 * up) * dt;
        } else if self.lit {
            self.rpm = toward(self.rpm, spec.idle_rpm * HUNG, CRANK_TAU);
        } else {
            let to = self.supply.crank.max(windmill);
            self.rpm = toward(self.rpm, to, if to > self.rpm { CRANK_TAU } else { RUN_DOWN_TAU });
            // (Friction stops it in the end.)
            if to <= 0.0 {
                self.rpm = (self.rpm - 0.5 * dt).max(0.0);
            }
        }
        // The temperature: up at the light-off, down to idle's as the airflow comes.
        self.temp = if self.lit {
            let to = match self.fault {
                Some(Fault::Hot) => HOT_TEMP,
                Some(Fault::Hung) => spec.peak_temp + 100.0,
                None => {
                    let up = ((self.rpm - spec.fuel_rpm) / (spec.idle_rpm - spec.fuel_rpm))
                        .clamp(0.0, 1.0);
                    spec.peak_temp + (spec.idle_temp - spec.peak_temp) * up * up
                }
            };
            toward(self.temp, to, HEAT_TAU)
        } else {
            toward(self.temp, AMBIENT, COOL_TAU / (1.0 + self.rpm / 10.0))
        };
        self.lit && self.fault.is_none() && self.rpm >= spec.idle_rpm
    }
}

impl Aircraft {
    /// The engine is running: at idle or above, with fuel.
    pub fn engine_running(&self) -> bool {
        self.core.is_none() && self.fuel > 0.0
    }

    /// The engine's speed (% of full) as its gauge shows it.
    pub fn engine_rpm(&self, spec: Option<&StartSpec>) -> f32 {
        let idle = spec.map_or(60.0, |s| s.idle_rpm);
        match &self.core {
            Some(c) => c.rpm,
            None if self.fuel <= 0.0 => 0.0,
            None => idle + (100.0 - idle) * (self.thrust / 100.0).clamp(0.0, 1.0),
        }
    }

    /// The throttle moved between OFF (the cut-off) and idle: only with its lever back at idle.
    pub fn toggle_cut_off(&mut self, spec: &StartSpec) {
        match &mut self.core {
            Some(c) => c.cut_off = !c.cut_off && self.set_thrust <= 0.0,
            None if self.set_thrust <= 0.0 => self.core = Some(Core::shut_down(spec)),
            None => {}
        }
    }

    /// The throttle is at OFF.
    pub fn cut_off(&self) -> bool {
        self.core.is_some_and(|c| c.cut_off)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: StartSpec = StartSpec::F16;

    /// Steps the core `secs` seconds; the time it was up to idle, if it got there.
    fn run(c: &mut Core, secs: f32, knots: f32, fuel: bool) -> Option<f32> {
        let dt = 1.0 / 60.0;
        (0..(secs / dt) as usize).find(|_| c.step(dt, &SPEC, knots, fuel)).map(|i| i as f32 * dt)
    }

    /// Turned by a starter until it has `rpm`.
    fn cranked(rpm: f32) -> Core {
        let mut c = Core::cold();
        c.supply = Supply { crank: 27.0, ignition: true };
        let mut t = 0.0;
        while c.rpm < rpm {
            assert!(run(&mut c, 0.1, 0.0, true).is_none());
            t += 0.1;
            assert!(t < 60.0, "{rpm} % never reached: {}", c.rpm);
        }
        c
    }

    /// Without a starter nothing happens; turned to 20 % and given fuel it lights within ten
    /// seconds and is at idle in well under a minute, never too hot.
    #[test]
    fn a_good_start() {
        let mut c = Core::cold();
        c.cut_off = false;
        assert!(run(&mut c, 30.0, 0.0, true).is_none());
        assert!(c.rpm == 0.0 && !c.lit);

        let mut c = cranked(20.0);
        assert!(!c.lit, "no fuel, no light");
        c.cut_off = false;
        run(&mut c, 10.0, 0.0, true);
        assert!(c.lit && c.fault.is_none());
        let mut hottest = 0.0f32;
        let mut t = 10.0;
        while run(&mut c, 0.5, 0.0, true).is_none() {
            hottest = hottest.max(c.temp);
            t += 0.5;
            assert!(t < 60.0, "not at idle: {} %", c.rpm);
        }
        assert!((20.0..50.0).contains(&t), "idle after {t} s");
        assert!((500.0..935.0).contains(&hottest), "FTIT peak {hottest}");
        assert!(c.temp < 650.0, "idle FTIT {}", c.temp);
    }

    /// The fuel in too early: the start hangs, still earlier it burns too hot. The throttle
    /// back at OFF and the engine turned up again, the next start is good.
    #[test]
    fn fuel_too_early() {
        for (rpm, fault, hot) in [(16.0, Fault::Hung, false), (8.0, Fault::Hot, true)] {
            let mut c = cranked(rpm);
            c.cut_off = false;
            assert!(run(&mut c, 90.0, 0.0, true).is_none(), "{rpm} %: started");
            assert_eq!(c.fault, Some(fault));
            assert!(c.rpm < SPEC.idle_rpm * 0.7, "{rpm} %: {}", c.rpm);
            assert_eq!(c.temp > 935.0, hot, "{rpm} %: {}", c.temp);
            c.cut_off = true;
            run(&mut c, 40.0, 0.0, true);
            assert!(c.fault.is_none() && !c.lit && c.rpm > 20.0);
            c.cut_off = false;
            assert!(run(&mut c, 60.0, 0.0, true).is_some(), "the second start");
        }
    }

    /// Shut down it runs down and cools; in the air the airflow turns it, fast enough at speed
    /// to light it again.
    #[test]
    fn run_down_and_windmilling() {
        let mut c = Core::shut_down(&SPEC);
        run(&mut c, 120.0, 0.0, true);
        assert!(c.rpm == 0.0 && c.temp < 120.0, "{c:?}");
        let mut c = Core::shut_down(&SPEC);
        c.supply.ignition = true;
        run(&mut c, 60.0, 400.0, true);
        assert!(c.rpm > 20.0, "{}", c.rpm);
        c.cut_off = false;
        assert!(run(&mut c, 60.0, 400.0, true).is_some());
        // Not without fuel.
        let mut c = cranked(22.0);
        c.cut_off = false;
        assert!(run(&mut c, 60.0, 0.0, false).is_none() && !c.lit);
    }
}
