//! The F/A-18E's (and the EA-18G's) cold start, after Chuck's F/A-18C guide (part 4): the
//! battery, the APU (its green READY light), then each engine on the APU's air: ENG CRANK to the
//! engine's side, its throttle from OFF to IDLE at 25 % (too early: a hot or hung start), the
//! crank switch dropping back to OFF as the engine runs up; right engine first. The APU shuts
//! itself down a minute after both engines idle. The INS: its knob to GND, NAV once its
//! alignment is OK (eight minutes; CV on a carrier as long).
//!
//! The panels on the right console: the electrical panel (BATT) aft, the APU panel (APU, ENG
//! CRANK, READY) and the INS knob's panel ahead of it.

use bevy::prelude::*;

use super::plates::Engraving;
use crate::flight::apu::{Apu, ApuSpec};
use crate::flight::checklist::Step;
use crate::flight::start::{StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The F414-GE-400 (as Chuck's guide has the F404's start): idle 63 %, the fuel in from 25 %,
/// the EGT under 750 degrees.
pub const F414: StartSpec = StartSpec {
    idle_rpm: 63.0,
    fuel_rpm: 24.0,
    hot_rpm: 17.0,
    light_secs: 4.0,
    run_up_secs: 26.0,
    peak_temp: 700.0,
    idle_temp: 400.0,
    engines: 2,
    auto_fuel: false,
};

/// The APU: READY within some 20 seconds.
pub const APU: ApuSpec =
    ApuSpec { start_secs: 18.0, peak_egt: 650.0, run_egt: 450.0, self_rpm: 60.0, ready_rpm: 95.0 };

/// The INS: eight minutes on the ground or a carrier.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 480.0, fast_secs: 90.0, fast_drift: 2.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&F414);
/// The core speed (%) the starter turns an engine to, and the one the crank switch drops out at.
const CRANK_RPM: f32 = 30.0;
const CRANK_OFF_RPM: f32 = 50.0;
/// The speed (%) an engine's generator comes on line from.
const GEN_RPM: f32 = 58.0;
/// Seconds after both engines idle that the APU shuts itself down.
const APU_AUTO_OFF: f32 = 60.0;
pub const BATTERY_SECS: f32 = 600.0;
const CHARGE: f32 = 5.0;
const DDI_TEST_SECS: f32 = 4.0;
const LONG_AGO: f32 = 1.0e6;

/// The INS knob's positions (the ones the game models).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsMode {
    Off,
    Cv,
    Gnd,
    Nav,
    Ifa,
}

impl InsMode {
    pub const ALL: [InsMode; 5] =
        [InsMode::Off, InsMode::Cv, InsMode::Gnd, InsMode::Nav, InsMode::Ifa];

    pub fn name(self) -> &'static str {
        ["OFF", "CV", "GND", "NAV", "IFA"][self as usize]
    }

    fn knob(self) -> InsKnob {
        match self {
            InsMode::Off => InsKnob::Off,
            InsMode::Cv | InsMode::Gnd => InsKnob::Norm,
            InsMode::Nav => InsKnob::Nav,
            InsMode::Ifa => InsKnob::InfltAlign,
        }
    }
}

pub const INS_STEP: f32 = std::f32::consts::PI / 6.0;

/// The ENG CRANK switch: left engine, off, right engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crank {
    L,
    Off,
    R,
}

/// A control: the switches (ENG CRANK towards R, or back towards L), the INS knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Batt,
    Apu,
    Crank(bool),
    Ins(bool),
}

impl Key {
    pub const ALL: [Key; 4] = [Key::Batt, Key::Apu, Key::Crank(true), Key::Ins(true)];

    pub fn parse(s: &str) -> Option<Key> {
        match s.trim() {
            "Crank(false)" => Some(Key::Crank(false)),
            "Ins(false)" => Some(Key::Ins(false)),
            s => Key::ALL.into_iter().find(|k| format!("{k:?}") == s),
        }
    }

    pub fn back(self) -> Option<Key> {
        match self {
            Key::Crank(true) => Some(Key::Crank(false)),
            Key::Ins(true) => Some(Key::Ins(false)),
            _ => None,
        }
    }

    pub fn kind(self) -> &'static str {
        if matches!(self, Key::Ins(_)) { "pointer" } else { "toggle" }
    }

    pub fn sweep(self) -> Option<f32> {
        matches!(self, Key::Ins(_)).then_some(INS_STEP * 4.0)
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::Batt => "BATT",
            Key::Apu => "APU",
            Key::Crank(_) => "ENG CRANK",
            Key::Ins(_) => "INS",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Key::Batt => "tip-fa18-batt",
            Key::Apu => "tip-fa18-apu",
            Key::Crank(_) => "tip-fa18-crank",
            Key::Ins(_) => "tip-fa18-ins",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub batt: bool,
    pub apu_on: bool,
    pub crank: Crank,
    pub ins_mode: InsMode,
    pub apu: Apu,
    pub battery_secs: f32,
    pub ins: Ins,
    gen_secs: [f32; 2],
    /// Seconds both engines have idled (the APU's own shutdown), the AC has been on.
    both_secs: f32,
    ac_secs: f32,
    /// The crank switch dropped back for want of the APU's air: shown once.
    pub refused: Option<&'static str>,
}

impl Default for Start {
    fn default() -> Self {
        Self::warm()
    }
}

impl Start {
    pub fn warm() -> Self {
        Self {
            batt: true,
            apu_on: false,
            crank: Crank::Off,
            ins_mode: InsMode::Nav,
            apu: Apu::default(),
            battery_secs: BATTERY_SECS,
            ins: Ins::aligned_with(ALIGN),
            gen_secs: [LONG_AGO; 2],
            both_secs: LONG_AGO,
            ac_secs: LONG_AGO,
            refused: None,
        }
    }

    pub fn cold() -> Self {
        Self {
            batt: false,
            ins_mode: InsMode::Off,
            ins: Ins::off_with(ALIGN),
            gen_secs: [0.0; 2],
            both_secs: 0.0,
            ac_secs: 0.0,
            ..Self::warm()
        }
    }

    pub fn generator(&self, i: usize) -> bool {
        self.gen_secs[i] >= 1.0
    }

    pub fn ac(&self) -> bool {
        self.generator(0) || self.generator(1) || self.apu.ready(&APU)
    }

    pub fn dc(&self) -> bool {
        self.ac() || (self.batt && self.battery_secs > 0.0)
    }

    /// The APU's READY light.
    pub fn ready(&self) -> bool {
        self.dc() && self.apu.ready(&APU)
    }

    pub fn press(&mut self, key: Key) {
        match key {
            Key::Batt => self.batt = !self.batt,
            Key::Apu => self.apu_on = !self.apu_on,
            Key::Crank(right) => {
                self.crank = match (self.crank, right) {
                    (Crank::L, true) | (Crank::R, false) => Crank::Off,
                    (Crank::Off, true) => Crank::R,
                    (Crank::Off, false) => Crank::L,
                    (c, _) => c,
                };
                // (It holds only with the APU's air.)
                if self.crank != Crank::Off && !self.apu.ready(&APU) {
                    self.crank = Crank::Off;
                    self.refused = Some("ENG CRANK NO APU AIR");
                }
            }
            Key::Ins(cw) => {
                let i = self.ins_mode as usize;
                let j = if cw { (i + 1).min(4) } else { i.saturating_sub(1) };
                self.ins_mode = InsMode::ALL[j];
            }
        }
    }

    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        let two = |on: bool| Some((!on as u8, 2));
        match key {
            Key::Batt => two(self.batt),
            Key::Apu => two(self.apu_on),
            Key::Crank(true) => Some((self.crank as u8, 3)),
            Key::Ins(true) => Some((self.ins_mode as u8, 5)),
            Key::Crank(false) | Key::Ins(false) => None,
        }
    }

    /// `dt` seconds on with each engine's core speed (%) and whether both run. Returns each
    /// engine's supply (left, right).
    pub fn tick(&mut self, dt: f32, rpm: [f32; 2], running: bool) -> [Supply; 2] {
        for i in 0..2 {
            self.gen_secs[i] = if rpm[i] >= GEN_RPM { self.gen_secs[i] + dt } else { 0.0 };
        }
        self.both_secs = if running { self.both_secs + dt } else { 0.0 };
        // The APU's own shutdown, a minute after both engines came to idle.
        if self.apu_on && self.both_secs >= APU_AUTO_OFF && self.apu.lit {
            self.apu_on = false;
        }
        let dc = self.dc();
        self.apu.tick(dt, &APU, self.apu_on, dc);
        if self.ac() {
            self.battery_secs = (self.battery_secs + CHARGE * dt).min(BATTERY_SECS);
            self.ac_secs += dt;
        } else {
            self.ac_secs = 0.0;
            if self.batt {
                self.battery_secs = (self.battery_secs - dt).max(0.0);
            }
        }
        // The crank switch drops out as the engine runs up, or without the APU's air.
        let side = match self.crank {
            Crank::L => Some(0),
            Crank::R => Some(1),
            Crank::Off => None,
        };
        if let Some(i) = side
            && (rpm[i] >= CRANK_OFF_RPM || !self.apu.ready(&APU))
        {
            self.crank = Crank::Off;
        }
        let air = self.apu.ready(&APU);
        let ignition = self.dc();
        [0, 1].map(|i| Supply {
            crank: if air && side == Some(i) && self.crank != Crank::Off { CRANK_RPM } else { 0.0 },
            ignition,
        })
    }

    pub fn bus(&self) -> crate::power_bus::Bus {
        use crate::power_bus::{Bus, Screens};
        let ac = self.ac();
        Bus {
            screens: match (ac, self.ac_secs >= DDI_TEST_SECS) {
                (false, _) => Screens::Off,
                (true, false) => Screens::Test,
                (true, true) => Screens::On,
            },
            // (The IFEI and the engine instruments on the battery.)
            gauges: self.dc(),
            apu: Some((self.apu.rpm, self.apu.egt)),
            ..Bus::of(self.dc(), ac)
        }
    }

    pub fn gates(&self) -> crate::viper::power::Gates {
        let ac = self.ac();
        crate::viper::power::Gates { release: ac, radar: ac, radalt: ac, tgp: ac, datalink: ac }
    }
}

/// The electrics of the flown F/A-18E or EA-18G.
#[allow(clippy::too_many_arguments)]
pub fn electrics(
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut cold: ResMut<super::ColdStart>,
    mut player: Query<&mut Aircraft, With<Player>>,
    (mut bus, mut gates, mut list): (
        ResMut<crate::power_bus::Bus>,
        ResMut<crate::viper::power::Gates>,
        ResMut<crate::flight::checklist::StartChecklist>,
    ),
    mut waypoints: ResMut<crate::hud::Waypoints>,
    mut msg: ResMut<crate::hud::HudMessages>,
    mut was: Local<Option<Start>>,
) {
    use crate::aircraft::AircraftKind as K;
    let (true, Ok(mut a)) = (matches!(settings.aircraft, K::FA18E | K::EA18G), player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.hornet;
    let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
    let supply = s.tick(dt, rpm, a.engine_running());
    for (core, supply) in a.cores.iter_mut().zip(supply) {
        if let Some(c) = core {
            c.supply = supply;
            c.starter = if supply.crank > 0.0 { s.apu.rpm / 100.0 } else { 0.0 };
        }
    }
    let year =
        mission.as_ref().map_or(1990, |m| crate::tacview::briefing_date(&m.0.briefing.date).0);
    let still = a.on_ground && a.ground_knots() < 1.0;
    let knob = if s.ac() { s.ins_mode.knob() } else { InsKnob::Off };
    s.ins.tick(dt, knob, still, s.ac() && year >= 1994);
    if waypoints.nav_lost == s.ins.navigates() {
        waypoints.nav_lost = !s.ins.navigates();
    }
    let shift = (s.ins.error.x / crate::world::WU, s.ins.error.y / crate::world::WU);
    if waypoints.nav_error != shift {
        waypoints.nav_error = shift;
    }
    crate::power_bus::set(&mut bus, s.bus());
    crate::power_bus::set(&mut gates, s.gates());
    if let Some(r) = s.refused.take() {
        msg.show(r);
    }
    let now = *s;
    if let Some(p) = *was {
        for key in Key::ALL {
            if p.position(key) != now.position(key) {
                let on = now.position(key).is_some_and(|p| p.0 == 0);
                msg.show(match key {
                    Key::Ins(_) => format!("INS {}", now.ins_mode.name()),
                    Key::Crank(_) => format!("ENG CRANK {:?}", now.crank).to_uppercase(),
                    _ => format!("{} {}", key.label(), if on { "ON" } else { "OFF" }),
                });
            }
        }
        if !p.ready() && now.ready() {
            msg.show("APU READY");
        }
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.hornet, &mut a);
}

fn throttle_out(a: &Aircraft, i: usize) -> bool {
    a.cores[i].is_none_or(|c| !c.cut_off)
}

/// The cold start's checklist (Chuck's F/A-18C guide, part 4): the right engine first.
pub const STEPS: [Step<Start>; 15] = [
    Step { label: "chk-fa18-batt", done: |s, _| s.batt, act: Some(|s, _| s.press(Key::Batt)) },
    Step { label: "chk-fa18-apu", done: |s, _| s.apu_on, act: Some(|s, _| s.press(Key::Apu)) },
    Step { label: "chk-fa18-apu-ready", done: |s, _| s.ready(), act: None },
    Step {
        label: "chk-fa18-crank-right",
        done: |s, a| s.crank == Crank::R || a.cores[1].is_none_or(|c| c.rpm >= 20.0),
        act: Some(|s, _| s.press(Key::Crank(true))),
    },
    Step { label: "chk-fa18-rpm-right", done: |_, a| a.engine_rpm(1, SPEC) >= 25.0, act: None },
    Step {
        label: "chk-fa18-throttle-right",
        done: |_, a| throttle_out(a, 1),
        act: Some(|_, a| a.toggle_cut_off(&F414, Some(1))),
    },
    Step { label: "chk-fa18-idle-right", done: |_, a| a.cores[1].is_none(), act: None },
    Step {
        label: "chk-fa18-crank-left",
        done: |s, a| s.crank == Crank::L || a.cores[0].is_none_or(|c| c.rpm >= 20.0),
        act: Some(|s, _| s.press(Key::Crank(false))),
    },
    Step { label: "chk-fa18-rpm-left", done: |_, a| a.engine_rpm(0, SPEC) >= 25.0, act: None },
    Step {
        label: "chk-fa18-throttle-left",
        done: |_, a| throttle_out(a, 0),
        act: Some(|_, a| a.toggle_cut_off(&F414, Some(0))),
    },
    Step { label: "chk-fa18-idle-left", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-fa18-ins-gnd",
        done: |s, _| s.ins_mode == InsMode::Gnd || s.ins.navigates(),
        act: Some(|s, _| {
            let cw = (s.ins_mode as u8) < InsMode::Gnd as u8;
            s.press(Key::Ins(cw));
        }),
    },
    Step { label: "chk-fa18-ins-ok", done: |s, _| s.ins.status <= 10, act: None },
    Step {
        label: "chk-fa18-ins-nav",
        done: |s, _| s.ins.navigates(),
        act: Some(|s, _| s.press(Key::Ins(true))),
    },
    Step { label: "chk-fa18-apu-off", done: |s, _| !s.apu.lit, act: None },
];

// --- the panels' plates (mm from the top left, the top forward on the right console).

const L: f32 = super::plates::LEGEND;

/// The electrical panel: BATT, with the generators' switches (not modelled, at 95 and 140).
pub const ELEC: Engraving = Engraving {
    size: (190.0, 105.0),
    texts: &[
        ((45.0, 14.0), "BATT", L),
        ((45.0, 28.0), "ON", L),
        ((45.0, 62.0), "OFF", L),
        ((95.0, 14.0), "L GEN", L),
        ((95.0, 28.0), "NORM", L),
        ((95.0, 62.0), "OFF", L),
        ((140.0, 14.0), "R GEN", L),
        ((140.0, 28.0), "NORM", L),
        ((140.0, 62.0), "OFF", L),
        ((95.0, 92.0), "ELEC", 4.2),
    ],
    lines: &[],
};
pub const BATT: (f32, f32) = (45.0, 45.0);

/// The APU panel: the APU switch and its READY light, ENG CRANK (L forward, R aft).
pub const APU_PLATE: Engraving = Engraving {
    size: (190.0, 88.0),
    texts: &[
        ((40.0, 12.0), "APU", L),
        ((40.0, 24.0), "ON", L),
        ((40.0, 60.0), "OFF", L),
        ((78.0, 24.0), "READY", 2.8),
        ((135.0, 12.0), "ENG CRANK", L),
        ((135.0, 24.0), "LEFT", L),
        ((156.0, 42.0), "OFF", L),
        ((135.0, 60.0), "RIGHT", L),
        ((95.0, 78.0), "APU", 4.2),
    ],
    lines: &[],
};
pub const APU_SWITCH: (f32, f32) = (40.0, 42.0);
pub const CRANK: (f32, f32) = (135.0, 42.0);
/// The READY light's middle and size.
pub const READY: (f32, f32) = (78.0, 40.0);
pub const READY_SIZE: f32 = 12.0;

/// The INS knob's plate: OFF to IFA, 30 degrees apart.
pub const INS_PLATE: Engraving = Engraving {
    size: (86.0, 96.0),
    texts: &[
        ((43.0, 10.0), "INS", 4.2),
        ((19.0, 52.0), "OFF", L),
        ((28.5, 38.0), "CV", L),
        ((43.0, 33.0), "GND", L),
        ((57.5, 38.0), "NAV", L),
        ((67.0, 52.0), "IFA", L),
    ],
    lines: &[
        ((29.1, 58.0), (26.5, 56.5)),
        ((35.0, 52.1), (33.5, 49.5)),
        ((43.0, 50.0), (43.0, 47.0)),
        ((51.0, 52.1), (52.5, 49.5)),
        ((56.9, 58.0), (59.5, 56.5)),
    ],
};
pub const INS_KNOB: (f32, f32) = (43.0, 66.0);
pub const INS_KNOB_SIZE: f32 = 26.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;
    use crate::flight::start::{Core, Fault};

    fn tick(s: &mut Start, a: &mut Aircraft, dt: f32) {
        let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
        let supply = s.tick(dt, rpm, a.engine_running());
        for (core, supply) in a.cores.iter_mut().zip(supply) {
            if let Some(c) = core {
                c.supply = supply;
                if c.step(dt, &F414, 0.0, true) {
                    *core = None;
                }
            }
        }
        let knob = if s.ac() { s.ins_mode.knob() } else { InsKnob::Off };
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_jet() -> (Start, Aircraft) {
        let mut a = Aircraft::new_on_runway(14_000.0);
        a.cores = [Some(Core::cold()); 2];
        (Start::cold(), a)
    }

    /// The whole start by the checklist: right then left engine at idle, the EGT under 750,
    /// the INS navigating eight minutes on, the APU off by itself.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut a) = cold_jet();
        let mut hottest = 0.0f32;
        let total = checklist::run(&STEPS, &mut s, &mut a, 900.0, |s, a, dt| {
            tick(s, a, dt);
            hottest = hottest.max(a.cores.iter().flatten().map(|c| c.temp).fold(0.0, f32::max));
        })
        .expect("the checklist done");
        assert!((500.0..700.0).contains(&total), "done after {total} s");
        assert!((550.0..750.0).contains(&hottest), "EGT peak {hottest}");
        assert!(a.engine_running() && s.ins.navigates() && !s.apu.lit && s.crank == Crank::Off);
    }

    /// The crank needs the APU's air; the throttle early gives a hung start.
    #[test]
    fn crank_needs_air_and_patience() {
        let (mut s, mut a) = cold_jet();
        s.press(Key::Batt);
        s.press(Key::Crank(true));
        assert!(s.crank == Crank::Off && s.refused.is_some());
        s.press(Key::Apu);
        for _ in 0..300 {
            tick(&mut s, &mut a, 0.1);
        }
        assert!(s.ready());
        s.press(Key::Crank(true));
        assert_eq!(s.crank, Crank::R);
        for _ in 0..30 {
            tick(&mut s, &mut a, 0.1);
        }
        a.toggle_cut_off(&F414, Some(1));
        for _ in 0..300 {
            tick(&mut s, &mut a, 0.1);
        }
        assert!(a.cores[1].is_some_and(|c| c.fault.is_some()), "{:?}", a.cores[1]);
        assert!(a.cores[1].is_some_and(|c| matches!(c.fault, Some(Fault::Hot | Fault::Hung))));
    }

    #[test]
    fn keys_parse() {
        for k in Key::ALL.into_iter().chain([Key::Crank(false), Key::Ins(false)]) {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
        }
        let mut s = Start::warm();
        s.apu.rpm = 100.0;
        s.apu.lit = true;
        s.press(Key::Crank(false));
        assert_eq!(s.position(Key::Crank(true)), Some((0, 3)));
    }
}
