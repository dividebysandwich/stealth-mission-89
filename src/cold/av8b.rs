//! The AV-8B's cold start, after Chuck's guide (part 4): the battery and the generator switch,
//! DECS and the fuel shutoff handle on, the throttle at OFF; ENG ST starts the gas turbine
//! starter (GTS), which lights in some five seconds and turns the Pegasus; once its RPM rises the
//! throttle goes to ground idle and the digital engine control (DECS) brings the fuel in. ENG ST
//! springs back to OFF once the engine runs by itself. Then the INS: its mode knob to GND, NAV
//! once the alignment is good.
//!
//! The GTS's own protection: if it is not up to speed within 25 seconds, or the engine does not
//! run by itself within 40 seconds of it turning, it shuts down and ENG ST goes back to OFF.
//! ENG ST does nothing with the throttle out of OFF (the engine control inhibits the start).
//!
//! The panels: ENGINE on the left console ahead of the throttle and nozzle quadrant, ELECTRICAL
//! on the right console aft, the INS mode knob's panel on the right console.

use bevy::prelude::*;

use super::plates::Engraving;
use crate::flight::apu::{Apu, ApuSpec};
use crate::flight::checklist::Step;
use crate::flight::start::{Core, StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The Pegasus 11-61 as the DCS Harrier's RPM gauge shows it: ground idle 28.5 %, its jet pipe
/// temperature (JPT) under 545 degrees in a good start.
pub const PEGASUS: StartSpec = StartSpec {
    idle_rpm: 28.5,
    fuel_rpm: 10.0,
    hot_rpm: 6.0,
    light_secs: 3.0,
    run_up_secs: 16.0,
    peak_temp: 500.0,
    idle_temp: 380.0,
    engines: 1,
    auto_fuel: true,
};

/// The gas turbine starter: running within some five seconds.
pub const GTS: ApuSpec =
    ApuSpec { start_secs: 5.0, peak_egt: 620.0, run_egt: 480.0, self_rpm: 50.0, ready_rpm: 90.0 };

/// The ASN-139 INS: a ground alignment of about three minutes, a carrier's (SEA) two.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 180.0, fast_secs: 120.0, fast_drift: 1.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&PEGASUS);
/// The RPM (%) the GTS turns the engine to, and from which the engine runs by itself (ENG ST
/// back to OFF).
const CRANK_RPM: f32 = 18.0;
const SELF_RPM: f32 = 15.0;
/// The GTS's limits (s): up to speed, the engine running by itself.
const GTS_LIMIT: f32 = 25.0;
const ENGINE_LIMIT: f32 = 40.0;
/// The RPM (%) the generator comes on line from.
const GEN_RPM: f32 = 27.0;
pub const BATTERY_SECS: f32 = 600.0;
const CHARGE: f32 = 5.0;
/// Seconds the MPCDs test once powered.
const MPCD_TEST_SECS: f32 = 3.0;
const LONG_AGO: f32 = 1.0e6;

/// The INS mode knob's positions (the ones the game models), anticlockwise to clockwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsMode {
    Off,
    Sea,
    Gnd,
    Nav,
    Ifa,
}

impl InsMode {
    pub const ALL: [InsMode; 5] =
        [InsMode::Off, InsMode::Sea, InsMode::Gnd, InsMode::Nav, InsMode::Ifa];

    pub fn name(self) -> &'static str {
        ["OFF", "SEA", "GND", "NAV", "IFA"][self as usize]
    }

    /// As the INS model's knob.
    fn knob(self) -> InsKnob {
        match self {
            InsMode::Off => InsKnob::Off,
            InsMode::Sea => InsKnob::StorHdg,
            InsMode::Gnd => InsKnob::Norm,
            InsMode::Nav => InsKnob::Nav,
            InsMode::Ifa => InsKnob::InfltAlign,
        }
    }
}

/// The INS knob's step between positions (rad).
pub const INS_STEP: f32 = std::f32::consts::PI / 6.0;

/// A control: the switches on the plates, the INS knob turned clockwise or back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Battery,
    Gen,
    Decs,
    FuelShutoff,
    EngSt,
    Ins(bool),
}

impl Key {
    pub const ALL: [Key; 6] =
        [Key::Battery, Key::Gen, Key::Decs, Key::FuelShutoff, Key::EngSt, Key::Ins(true)];

    pub fn parse(s: &str) -> Option<Key> {
        match s.trim() {
            "Ins(false)" => Some(Key::Ins(false)),
            s => Key::ALL.into_iter().find(|k| format!("{k:?}") == s),
        }
    }

    pub fn back(self) -> Option<Key> {
        (self == Key::Ins(true)).then_some(Key::Ins(false))
    }

    pub fn kind(self) -> &'static str {
        if matches!(self, Key::Ins(_)) { "pointer" } else { "toggle" }
    }

    /// The INS knob's turn from its first position to its last.
    pub fn sweep(self) -> Option<f32> {
        matches!(self, Key::Ins(_)).then_some(INS_STEP * 4.0)
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::Battery => "BATTERY",
            Key::Gen => "GEN",
            Key::Decs => "DECS",
            Key::FuelShutoff => "FUEL SHUTOFF",
            Key::EngSt => "ENG ST",
            Key::Ins(_) => "INS",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Key::Battery => "tip-av8b-battery",
            Key::Gen => "tip-av8b-gen",
            Key::Decs => "tip-av8b-decs",
            Key::FuelShutoff => "tip-av8b-fuel-shutoff",
            Key::EngSt => "tip-av8b-eng-st",
            Key::Ins(_) => "tip-av8b-ins",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub battery: bool,
    pub gen_switch: bool,
    pub decs: bool,
    /// The fuel shutoff handle ON (down).
    pub fuel: bool,
    /// ENG ST held at START (it springs back by itself).
    pub eng_st: bool,
    pub ins_mode: InsMode,
    pub gts: Apu,
    pub battery_secs: f32,
    pub ins: Ins,
    /// Seconds since ENG ST, since the GTS turned the engine; the generator's speed held.
    st_secs: f32,
    crank_secs: f32,
    gen_secs: f32,
    ac_secs: f32,
    /// ENG ST was refused (throttle out of OFF, no DECS or power) or the GTS gave up: shown once.
    pub refused: Option<&'static str>,
    /// The throttle is at OFF (as last seen).
    pub at_off: bool,
}

impl Default for Start {
    fn default() -> Self {
        Self::warm()
    }
}

impl Start {
    /// Running as handed over: power on, the INS navigating.
    pub fn warm() -> Self {
        Self {
            battery: true,
            gen_switch: true,
            decs: true,
            fuel: true,
            eng_st: false,
            ins_mode: InsMode::Nav,
            gts: Apu::default(),
            battery_secs: BATTERY_SECS,
            ins: Ins::aligned_with(ALIGN),
            st_secs: 0.0,
            crank_secs: 0.0,
            gen_secs: LONG_AGO,
            ac_secs: LONG_AGO,
            refused: None,
            at_off: false,
        }
    }

    pub fn cold() -> Self {
        Self {
            battery: false,
            gen_switch: false,
            decs: false,
            fuel: false,
            ins_mode: InsMode::Off,
            ins: Ins::off_with(ALIGN),
            gen_secs: 0.0,
            ac_secs: 0.0,
            at_off: true,
            ..Self::warm()
        }
    }

    pub fn generator(&self) -> bool {
        self.gen_switch && self.gen_secs >= 1.0
    }

    pub fn ac(&self) -> bool {
        self.generator()
    }

    pub fn dc(&self) -> bool {
        self.ac() || (self.battery && self.battery_secs > 0.0)
    }

    /// A switch pressed (ENG ST only with the throttle at OFF).
    pub fn press(&mut self, key: Key) {
        let at_off = self.at_off;
        let flip = |b: &mut bool| *b = !*b;
        match key {
            Key::Battery => flip(&mut self.battery),
            Key::Gen => flip(&mut self.gen_switch),
            Key::Decs => flip(&mut self.decs),
            Key::FuelShutoff => flip(&mut self.fuel),
            Key::EngSt if self.eng_st => self.eng_st = false,
            Key::EngSt => {
                self.refused = if !self.dc() {
                    Some("ENG ST NO POWER")
                } else if !self.decs {
                    Some("ENG ST DECS OFF")
                } else if !at_off {
                    Some("ENG ST INHIBIT THROTTLE")
                } else {
                    None
                };
                if self.refused.is_none() {
                    (self.eng_st, self.st_secs, self.crank_secs) = (true, 0.0, 0.0);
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
            Key::Battery => two(self.battery),
            Key::Gen => two(self.gen_switch),
            Key::Decs => two(self.decs),
            Key::FuelShutoff => two(self.fuel),
            Key::EngSt => two(self.eng_st),
            Key::Ins(true) => Some((self.ins_mode as u8, 5)),
            Key::Ins(false) => None,
        }
    }

    /// `dt` seconds on with the engine at `rpm` (lit or not), its throttle `at_off`. Returns
    /// what it gets for its start.
    pub fn tick(&mut self, dt: f32, rpm: f32, lit: bool, at_off: bool) -> Supply {
        self.at_off = at_off;
        self.gen_secs = if rpm >= GEN_RPM { self.gen_secs + dt } else { 0.0 };
        if self.ac() {
            self.battery_secs = (self.battery_secs + CHARGE * dt).min(BATTERY_SECS);
            self.ac_secs += dt;
        } else {
            self.ac_secs = 0.0;
            if self.battery {
                self.battery_secs = (self.battery_secs - dt).max(0.0);
            }
        }
        if self.eng_st {
            self.st_secs += dt;
            if self.gts.ready(&GTS) {
                self.crank_secs += dt;
            }
            // Running by itself: done; else the GTS's protection.
            if lit && rpm >= SELF_RPM {
                self.eng_st = false;
            } else if (!self.gts.ready(&GTS) && self.st_secs > GTS_LIMIT)
                || self.crank_secs > ENGINE_LIMIT
                || !self.dc()
            {
                self.eng_st = false;
                self.refused = Some("GTS SHUTDOWN");
            }
        }
        let dc = self.dc();
        self.gts.tick(dt, &GTS, self.eng_st, dc);
        Supply {
            crank: if self.eng_st && self.gts.ready(&GTS) { CRANK_RPM } else { 0.0 },
            ignition: dc,
        }
    }

    pub fn bus(&self) -> crate::power_bus::Bus {
        use crate::power_bus::{Bus, Screens};
        let ac = self.ac();
        Bus {
            screens: match (ac, self.ac_secs >= MPCD_TEST_SECS) {
                (false, _) => Screens::Off,
                (true, false) => Screens::Test,
                (true, true) => Screens::On,
            },
            // (The engine display panel runs on the battery.)
            gauges: self.dc(),
            ..Bus::of(self.dc(), ac)
        }
    }

    pub fn gates(&self) -> crate::viper::power::Gates {
        let ac = self.ac();
        crate::viper::power::Gates { release: ac, radar: ac, radalt: ac, tgp: ac, datalink: ac }
    }
}

/// The electrics of the flown AV-8B.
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
    let (true, Ok(mut a)) =
        (settings.aircraft == crate::aircraft::AircraftKind::AV8B, player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.av8b;
    let lit = a.cores[0].is_none_or(|c| c.lit);
    let supply = s.tick(dt, a.engine_rpm(0, SPEC), lit, at_off(&a));
    shut_off(s, &mut a);
    if let Some(c) = &mut a.cores[0] {
        c.supply = supply;
        c.starter = s.gts.rpm / 100.0;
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
    let now = *s;
    if let Some(r) = s.refused.take() {
        msg.show(r);
    }
    if let Some(p) = *was {
        for key in Key::ALL {
            if p.position(key) != now.position(key) {
                let on = now.position(key).is_some_and(|p| p.0 == 0);
                msg.show(match key {
                    Key::Ins(_) => format!("INS {}", now.ins_mode.name()),
                    Key::Battery => format!("BATTERY {}", if on { "BATT" } else { "OFF" }),
                    Key::EngSt => format!("ENG ST {}", if on { "START" } else { "OFF" }),
                    _ => format!("{} {}", key.label(), if on { "ON" } else { "OFF" }),
                });
            }
        }
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.av8b, &mut a);
}

/// The fuel shutoff handle off: no fuel, a running engine stops.
fn shut_off(s: &Start, a: &mut Aircraft) {
    if s.fuel {
        return;
    }
    match &mut a.cores[0] {
        Some(c) => c.cut_off = true,
        None => a.cores[0] = Some(Core::shut_down(&PEGASUS)),
    }
}

fn at_off(a: &Aircraft) -> bool {
    a.cores[0].is_some_and(|c| c.cut_off)
}

/// The cold start's checklist (Chuck's guide, part 4).
pub const STEPS: [Step<Start>; 11] = [
    Step {
        label: "chk-av8b-battery",
        done: |s, _| s.battery,
        act: Some(|s, _| s.press(Key::Battery)),
    },
    Step { label: "chk-av8b-gen", done: |s, _| s.gen_switch, act: Some(|s, _| s.press(Key::Gen)) },
    Step { label: "chk-av8b-decs", done: |s, _| s.decs, act: Some(|s, _| s.press(Key::Decs)) },
    Step {
        label: "chk-av8b-fuel",
        done: |s, _| s.fuel,
        act: Some(|s, _| s.press(Key::FuelShutoff)),
    },
    Step {
        label: "chk-av8b-eng-st",
        done: |s, a| s.eng_st || a.engine_rpm(0, SPEC) >= 8.0,
        act: Some(|s, _| s.press(Key::EngSt)),
    },
    Step { label: "chk-av8b-rpm", done: |_, a| a.engine_rpm(0, SPEC) >= 8.0, act: None },
    Step {
        label: "chk-av8b-throttle",
        done: |_, a| !at_off(a),
        act: Some(|_, a| a.toggle_cut_off(&PEGASUS, Some(0))),
    },
    Step { label: "chk-av8b-idle", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-av8b-ins-gnd",
        done: |s, _| s.ins_mode == InsMode::Gnd || s.ins.navigates(),
        act: Some(|s, _| {
            let cw = (s.ins_mode as u8) < InsMode::Gnd as u8;
            s.press(Key::Ins(cw));
        }),
    },
    Step { label: "chk-av8b-ins-ready", done: |s, _| s.ins.status <= 10, act: None },
    Step {
        label: "chk-av8b-ins-nav",
        done: |s, _| s.ins.navigates(),
        act: Some(|s, _| s.press(Key::Ins(true))),
    },
];

// --- the panels' plates (mm from the top left, the top forward on the consoles).

const L: f32 = super::plates::LEGEND;

/// ENGINE: ENG ST, DECS and the fuel shutoff, with the APU GEN and EFC switches (not modelled,
/// at 26 and 164, 44 down).
pub const ENGINE: Engraving = Engraving {
    size: (190.0, 100.0),
    texts: &[
        ((26.0, 14.0), "APU GEN", L),
        ((26.0, 28.0), "ON", L),
        ((26.0, 60.0), "OFF", L),
        ((60.0, 14.0), "ENG ST", L),
        ((60.0, 28.0), "START", L),
        ((60.0, 60.0), "OFF", L),
        ((95.0, 14.0), "DECS", L),
        ((95.0, 28.0), "ON", L),
        ((95.0, 60.0), "OFF", L),
        ((130.0, 14.0), "FUEL\nSHUTOFF", L),
        ((130.0, 28.0), "ON", L),
        ((130.0, 60.0), "OFF", L),
        ((164.0, 14.0), "EFC", L),
        ((164.0, 28.0), "POS 2", L),
        ((164.0, 60.0), "POS 1", L),
        ((95.0, 86.0), "ENGINE", 4.2),
    ],
    lines: &[],
};
pub const ENG_ST: (f32, f32) = (60.0, 44.0);
pub const DECS: (f32, f32) = (95.0, 44.0);
pub const FUEL_SHUTOFF: (f32, f32) = (130.0, 44.0);

/// ELECTRICAL: BATTERY and GEN, with the voltmeter's knob (not modelled, at 150, 50).
pub const ELEC: Engraving = Engraving {
    size: (190.0, 100.0),
    texts: &[
        ((40.0, 14.0), "BATTERY", L),
        ((40.0, 28.0), "BATT", L),
        ((40.0, 60.0), "OFF", L),
        ((95.0, 14.0), "GEN", L),
        ((95.0, 28.0), "GEN", L),
        ((95.0, 60.0), "OFF\nRESET", L),
        ((150.0, 26.0), "VOLT", L),
        ((95.0, 86.0), "ELECTRICAL", 4.2),
    ],
    lines: &[],
};
pub const BATTERY: (f32, f32) = (40.0, 44.0);
pub const GEN: (f32, f32) = (95.0, 44.0);

/// The INS mode knob's plate: its positions round it (OFF to IFA, 30 degrees apart).
pub const INS_PLATE: Engraving = Engraving {
    size: (110.0, 120.0),
    texts: &[
        ((55.0, 14.0), "INS", 4.2),
        ((31.0, 56.0), "OFF", L),
        ((40.5, 42.0), "SEA", L),
        ((55.0, 37.0), "GND", L),
        ((69.5, 42.0), "NAV", L),
        ((79.0, 56.0), "IFA", L),
        ((55.0, 108.0), "MODE", L),
    ],
    lines: &[
        ((41.1, 62.0), (38.5, 60.5)),
        ((47.0, 56.1), (45.5, 53.5)),
        ((55.0, 54.0), (55.0, 51.0)),
        ((63.0, 56.1), (64.5, 53.5)),
        ((68.9, 62.0), (71.5, 60.5)),
    ],
};
/// The INS knob's middle on its plate and its skirt's diameter.
pub const INS_KNOB: (f32, f32) = (55.0, 70.0);
pub const INS_KNOB_SIZE: f32 = 26.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;

    fn tick(s: &mut Start, a: &mut Aircraft, dt: f32) {
        let lit = a.cores[0].is_none_or(|c| c.lit);
        let supply = s.tick(dt, a.engine_rpm(0, SPEC), lit, at_off(a));
        shut_off(s, a);
        if let Some(c) = &mut a.cores[0] {
            c.supply = supply;
            if c.step(dt, &PEGASUS, 0.0, true) {
                a.cores[0] = None;
            }
        }
        let knob = if s.ac() { s.ins_mode.knob() } else { InsKnob::Off };
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_jet() -> (Start, Aircraft) {
        let mut a = Aircraft::new_on_runway(7_000.0);
        a.cores[0] = Some(Core::cold());
        (Start::cold(), a)
    }

    /// The whole start by the checklist: the engine at ground idle within a minute of ENG ST,
    /// its JPT under 545, ENG ST back to OFF by itself; the INS navigating some three minutes
    /// after the generator came on line.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut a) = cold_jet();
        let mut hottest = 0.0f32;
        let total = checklist::run(&STEPS, &mut s, &mut a, 600.0, |s, a, dt| {
            tick(s, a, dt);
            hottest = hottest.max(a.cores[0].map_or(0.0, |c| c.temp));
        })
        .expect("the checklist done");
        assert!((180.0..300.0).contains(&total), "done after {total} s");
        assert!((380.0..545.0).contains(&hottest), "JPT peak {hottest}");
        assert!(a.engine_running() && !s.eng_st && s.ac() && s.ins.navigates());
        assert_eq!(s.ins_mode, InsMode::Nav);
    }

    /// ENG ST is inhibited with the throttle out of OFF and without DECS; left at OFF the
    /// throttle never lets the fuel in and the GTS gives up after its 40 seconds; the fuel
    /// shutoff stops a running engine.
    #[test]
    fn inhibits_and_the_gts_limit() {
        let (mut s, mut a) = cold_jet();
        s.press(Key::Battery);
        s.press(Key::EngSt);
        assert!(!s.eng_st && s.refused == Some("ENG ST DECS OFF"));
        s.press(Key::Decs);
        s.at_off = false;
        s.press(Key::EngSt);
        assert!(!s.eng_st && s.refused == Some("ENG ST INHIBIT THROTTLE"));
        s.at_off = true;
        s.press(Key::FuelShutoff);
        s.press(Key::EngSt);
        assert!(s.eng_st);
        for _ in 0..600 {
            tick(&mut s, &mut a, 0.1);
        }
        assert!(!s.eng_st && s.refused == Some("GTS SHUTDOWN"));
        assert!(a.cores[0].is_some_and(|c| !c.lit));
        let mut s = Start::warm();
        let mut a = Aircraft::new_on_runway(7_000.0);
        s.press(Key::FuelShutoff);
        tick(&mut s, &mut a, 0.1);
        assert!(a.cores[0].is_some_and(|c| c.cut_off));
    }

    #[test]
    fn keys_parse_and_the_knob_turns() {
        for k in Key::ALL.into_iter().chain([Key::Ins(false)]) {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
        }
        let mut s = Start::cold();
        for _ in 0..6 {
            s.press(Key::Ins(true));
        }
        assert_eq!(s.ins_mode, InsMode::Ifa);
        s.press(Key::Ins(false));
        assert_eq!(s.position(Key::Ins(true)), Some((3, 5)));
    }
}
