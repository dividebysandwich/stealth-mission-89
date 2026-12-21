//! An auxiliary power unit: the small gas turbine that gives an aircraft (the A-10C's, the
//! F/A-18's, the AH-64's) its electrical power and the air to start its engines with, before
//! they run. Switched on, it is turned by the battery, lights and runs up to full speed; its
//! exhaust temperature peaks on the way and settles; switched off it runs down.

/// Seconds it takes from the switch to full speed, its exhaust temperature's peak and its
/// running temperature (degrees C); the speed (%) it runs by itself from, and that gives its
/// generator and its air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApuSpec {
    pub start_secs: f32,
    pub peak_egt: f32,
    pub run_egt: f32,
    pub self_rpm: f32,
    pub ready_rpm: f32,
}

impl ApuSpec {
    /// The A-10C's GTCP36: 100 % within a minute, its EGT up to some 700 degrees on the way.
    pub const A10: Self =
        Self { start_secs: 35.0, peak_egt: 700.0, run_egt: 420.0, self_rpm: 60.0, ready_rpm: 95.0 };
}

/// How fast it runs down and cools (time constants, s).
const RUN_DOWN_TAU: f32 = 6.0;
const COOL_TAU: f32 = 40.0;
const HEAT_TAU: f32 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apu {
    /// Its speed (%) and exhaust temperature (degrees C).
    pub rpm: f32,
    pub egt: f32,
    /// It burns.
    pub lit: bool,
}

impl Default for Apu {
    fn default() -> Self {
        Self { rpm: 0.0, egt: crate::flight::start::AMBIENT, lit: false }
    }
}

impl Apu {
    /// Up to speed: its generator and its air.
    pub fn ready(&self, spec: &ApuSpec) -> bool {
        self.lit && self.rpm >= spec.ready_rpm
    }

    /// `dt` seconds on with its switch `on`, the battery's power `dc` (it needs it to start,
    /// not to run).
    pub fn tick(&mut self, dt: f32, spec: &ApuSpec, on: bool, dc: bool) {
        let toward = |v: f32, to: f32, tau: f32| to + (v - to) * (-dt / tau).exp();
        if on && (dc || self.rpm >= spec.self_rpm) {
            self.lit = true;
            // Faster as it gets going, slowing into full speed.
            let f = self.rpm / 100.0;
            let rate = 100.0 / spec.start_secs * (0.6 + 1.6 * f * (1.0 - f) + 0.4 * (1.0 - f));
            self.rpm = (self.rpm + rate * dt).min(100.0);
            let f = self.rpm / 100.0;
            // The temperature: up to the peak by mid-speed, down to the running one at full.
            let to = if f < 0.5 {
                crate::flight::start::AMBIENT
                    + (spec.peak_egt - crate::flight::start::AMBIENT) * f * 2.0
            } else {
                spec.peak_egt + (spec.run_egt - spec.peak_egt) * (f - 0.5) * 2.0
            };
            self.egt = toward(self.egt, to, HEAT_TAU);
        } else {
            self.lit = false;
            self.rpm = toward(self.rpm, 0.0, RUN_DOWN_TAU);
            if self.rpm < 0.5 {
                self.rpm = 0.0;
            }
            self.egt = toward(self.egt, crate::flight::start::AMBIENT, COOL_TAU);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Switched on with the battery it is ready within a minute, its EGT peaking under 750;
    /// without the battery it never starts; switched off it runs down.
    #[test]
    fn start_and_stop() {
        let spec = ApuSpec::A10;
        let mut apu = Apu::default();
        let (mut t, mut peak) = (0.0, 0.0f32);
        while !apu.ready(&spec) {
            apu.tick(0.1, &spec, true, true);
            peak = peak.max(apu.egt);
            t += 0.1;
            assert!(t < 60.0, "not ready: {apu:?}");
        }
        assert!((25.0..50.0).contains(&t), "ready after {t} s");
        assert!((600.0..750.0).contains(&peak), "EGT peak {peak}");
        for _ in 0..300 {
            apu.tick(0.1, &spec, true, false);
        }
        assert!(apu.rpm == 100.0 && (apu.egt - spec.run_egt).abs() < 20.0, "{apu:?}");
        for _ in 0..600 {
            apu.tick(0.1, &spec, false, true);
        }
        assert!(apu.rpm == 0.0 && !apu.lit && apu.egt < 200.0, "{apu:?}");
        let mut flat = Apu::default();
        flat.tick(5.0, &spec, true, false);
        assert!(!flat.lit && flat.rpm == 0.0);
    }
}
