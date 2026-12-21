//! The F-15E's cold start, after Chuck's guide (part 4): the generators and the engine master
//! switches on, JFS ENABLE on and the JFS handle pulled (its READY light within ten seconds),
//! then each engine: its finger lift engages the JFS (the engine turns up to some 26 %), its
//! throttle from OFF to IDLE (too early: a hot or hung start); the JFS lets go at 55 %, the
//! generator comes on line at 57 %, the engine idles at 72 %. Right engine first; the JFS shuts
//! down by itself once both run. The INS: ALIGN GC (four minutes) or ALIGN STORE (forty
//! seconds, the stored heading), then NAV.
//!
//! The engine panel (the masters, JFS ENABLE, the JFS handle and its READY light, the finger
//! lifts as buttons: the cockpit's one throttle handle has no room for them) on the left
//! console outboard of the throttle; the generators on the right console aft, the INS knob ahead.
//! Electrical power before the generators: the engines' own as they turn past 15 %.

use bevy::prelude::*;

use super::plates::Engraving;
use crate::flight::apu::{Apu, ApuSpec};
use crate::flight::checklist::Step;
use crate::flight::start::{Core, StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The F100-PW-229: idle 72 %, the fuel in from some 26 %, FTIT 480 at idle.
pub const F100: StartSpec = StartSpec {
    idle_rpm: 72.0,
    fuel_rpm: 24.0,
    hot_rpm: 17.0,
    light_secs: 4.0,
    run_up_secs: 30.0,
    peak_temp: 720.0,
    idle_temp: 480.0,
    engines: 2,
    auto_fuel: false,
};

/// The jet fuel starter: READY within ten seconds.
pub const JFS: ApuSpec =
    ApuSpec { start_secs: 8.0, peak_egt: 640.0, run_egt: 480.0, self_rpm: 50.0, ready_rpm: 95.0 };

/// GC four minutes, STORE forty seconds.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 240.0, fast_secs: 40.0, fast_drift: 2.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&F100);
const CRANK_RPM: f32 = 28.0;
/// The engine speeds (%): the JFS lets go, the generator comes on line, the engine powers its
/// own display (and the lights).
const RELEASE_RPM: f32 = 55.0;
const GEN_RPM: f32 = 57.0;
const POWER_RPM: f32 = 15.0;
const MPD_TEST_SECS: f32 = 4.0;
const LONG_AGO: f32 = 1.0e6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsMode {
    Off,
    Store,
    Gc,
    Nav,
}

impl InsMode {
    pub const ALL: [InsMode; 4] = [InsMode::Off, InsMode::Store, InsMode::Gc, InsMode::Nav];

    pub fn name(self) -> &'static str {
        ["OFF", "STORE", "GC", "NAV"][self as usize]
    }

    fn knob(self) -> InsKnob {
        match self {
            InsMode::Off => InsKnob::Off,
            InsMode::Store => InsKnob::StorHdg,
            InsMode::Gc => InsKnob::Norm,
            InsMode::Nav => InsKnob::Nav,
        }
    }
}

pub const INS_STEP: f32 = std::f32::consts::PI / 6.0;

/// A control: the switches, the JFS handle, the finger lifts (false left, true right), the INS
/// knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    GenL,
    GenR,
    MasterL,
    MasterR,
    JfsEnable,
    Jfs,
    Lift(bool),
    Ins(bool),
}

impl Key {
    pub const ALL: [Key; 9] = [
        Key::GenL,
        Key::GenR,
        Key::MasterL,
        Key::MasterR,
        Key::JfsEnable,
        Key::Jfs,
        Key::Lift(false),
        Key::Lift(true),
        Key::Ins(true),
    ];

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
        match self {
            Key::Ins(_) => "pointer",
            Key::Lift(_) => "button",
            _ => "toggle",
        }
    }

    pub fn sweep(self) -> Option<f32> {
        matches!(self, Key::Ins(_)).then_some(INS_STEP * 3.0)
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::GenL => "L GEN",
            Key::GenR => "R GEN",
            Key::MasterL => "L ENG MASTER",
            Key::MasterR => "R ENG MASTER",
            Key::JfsEnable => "JFS ENABLE",
            Key::Jfs => "JFS",
            Key::Lift(false) => "L FINGER LIFT",
            Key::Lift(true) => "R FINGER LIFT",
            Key::Ins(_) => "INS",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Key::GenL | Key::GenR => "tip-f15e-gen",
            Key::MasterL | Key::MasterR => "tip-f15e-master",
            Key::JfsEnable => "tip-f15e-jfs-enable",
            Key::Jfs => "tip-f15e-jfs",
            Key::Lift(_) => "tip-f15e-lift",
            Key::Ins(_) => "tip-f15e-ins",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub gen_switch: [bool; 2],
    pub master: [bool; 2],
    pub jfs_enable: bool,
    /// The JFS handle pulled (it runs).
    pub jfs_on: bool,
    /// The engine the JFS turns (its finger lift lifted).
    pub engaged: Option<usize>,
    pub ins_mode: InsMode,
    pub jfs: Apu,
    pub ins: Ins,
    gen_secs: [f32; 2],
    ac_secs: f32,
    /// Each engine's speed, last seen (the lights' power).
    rpm: [f32; 2],
    /// Each throttle at OFF, last seen (a finger lift engages only then).
    at_off: [bool; 2],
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
            gen_switch: [true; 2],
            master: [true; 2],
            jfs_enable: false,
            jfs_on: false,
            engaged: None,
            ins_mode: InsMode::Nav,
            jfs: Apu::default(),
            ins: Ins::aligned_with(ALIGN),
            gen_secs: [LONG_AGO; 2],
            ac_secs: LONG_AGO,
            rpm: [F100.idle_rpm; 2],
            at_off: [false; 2],
            refused: None,
        }
    }

    pub fn cold() -> Self {
        Self {
            gen_switch: [false; 2],
            master: [false; 2],
            ins_mode: InsMode::Off,
            ins: Ins::off_with(ALIGN),
            gen_secs: [0.0; 2],
            ac_secs: 0.0,
            rpm: [0.0; 2],
            at_off: [true; 2],
            ..Self::warm()
        }
    }

    pub fn generator(&self, i: usize) -> bool {
        self.gen_switch[i] && self.gen_secs[i] >= 1.0
    }

    pub fn ac(&self) -> bool {
        self.generator(0) || self.generator(1)
    }

    /// Power for the lights and the engine display: the generators, or an engine turning.
    pub fn dc(&self) -> bool {
        self.ac() || self.rpm.iter().any(|&r| r >= POWER_RPM) || self.jfs.ready(&JFS)
    }

    /// The JFS's READY light.
    pub fn ready(&self) -> bool {
        self.jfs.ready(&JFS)
    }

    pub fn press(&mut self, key: Key) {
        let flip = |b: &mut bool| *b = !*b;
        match key {
            Key::GenL => flip(&mut self.gen_switch[0]),
            Key::GenR => flip(&mut self.gen_switch[1]),
            Key::MasterL => flip(&mut self.master[0]),
            Key::MasterR => flip(&mut self.master[1]),
            Key::JfsEnable => flip(&mut self.jfs_enable),
            Key::Jfs if self.jfs_on => (self.jfs_on, self.engaged) = (false, None),
            Key::Jfs if !self.jfs_enable => self.refused = Some("JFS ENABLE OFF"),
            Key::Jfs => self.jfs_on = true,
            Key::Lift(right) => {
                let i = right as usize;
                self.refused = if !self.ready() {
                    Some("JFS NOT READY")
                } else if !self.at_off[i] {
                    Some("THROTTLE NOT AT OFF")
                } else {
                    None
                };
                if self.refused.is_none() {
                    self.engaged = Some(i);
                }
            }
            Key::Ins(cw) => {
                let i = self.ins_mode as usize;
                let j = if cw { (i + 1).min(3) } else { i.saturating_sub(1) };
                self.ins_mode = InsMode::ALL[j];
            }
        }
    }

    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        let two = |on: bool| Some((!on as u8, 2));
        match key {
            Key::GenL => two(self.gen_switch[0]),
            Key::GenR => two(self.gen_switch[1]),
            Key::MasterL => two(self.master[0]),
            Key::MasterR => two(self.master[1]),
            Key::JfsEnable => two(self.jfs_enable),
            Key::Jfs => two(self.jfs_on),
            Key::Ins(true) => Some((self.ins_mode as u8, 4)),
            Key::Lift(_) | Key::Ins(false) => None,
        }
    }

    /// `dt` seconds on with each engine's speed and its throttle at OFF. Returns each engine's
    /// supply (left, right).
    pub fn tick(&mut self, dt: f32, rpm: [f32; 2], at_off: [bool; 2]) -> [Supply; 2] {
        (self.rpm, self.at_off) = (rpm, at_off);
        for i in 0..2 {
            self.gen_secs[i] = if rpm[i] >= GEN_RPM { self.gen_secs[i] + dt } else { 0.0 };
        }
        self.ac_secs = if self.ac() { self.ac_secs + dt } else { 0.0 };
        // The clutch lets go as the engine runs up; the JFS shuts down once both run.
        if let Some(i) = self.engaged
            && (rpm[i] >= RELEASE_RPM || !self.jfs_on)
        {
            self.engaged = None;
        }
        if self.jfs_on
            && (!self.jfs_enable
                || (rpm.iter().all(|&r| r >= RELEASE_RPM) && self.engaged.is_none()))
        {
            (self.jfs_on, self.engaged) = (false, None);
        }
        self.jfs.tick(dt, &JFS, self.jfs_on, true);
        let turning = self.ready();
        [0, 1].map(|i| Supply {
            crank: if turning && self.engaged == Some(i) { CRANK_RPM } else { 0.0 },
            ignition: self.master[i],
        })
    }

    pub fn bus(&self) -> crate::power_bus::Bus {
        use crate::power_bus::{Bus, Screens};
        let ac = self.ac();
        Bus {
            screens: match (ac, self.ac_secs >= MPD_TEST_SECS) {
                (false, _) => Screens::Off,
                (true, false) => Screens::Test,
                (true, true) => Screens::On,
            },
            gauges: self.dc(),
            ..Bus::of(self.dc(), ac)
        }
    }

    pub fn gates(&self) -> crate::viper::power::Gates {
        let ac = self.ac();
        crate::viper::power::Gates { release: ac, radar: ac, radalt: ac, tgp: ac, datalink: ac }
    }
}

/// An engine master OFF: no fuel; a running engine stops.
fn masters(s: &Start, a: &mut Aircraft) {
    for i in 0..2 {
        if s.master[i] {
            continue;
        }
        match &mut a.cores[i] {
            Some(c) => c.cut_off = true,
            None => a.cores[i] = Some(Core::shut_down(&F100)),
        }
    }
}

fn at_off(a: &Aircraft) -> [bool; 2] {
    [0, 1].map(|i| a.cores[i].is_some_and(|c| c.cut_off))
}

/// The electrics of the flown F-15E.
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
        (settings.aircraft == crate::aircraft::AircraftKind::F15E, player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.strike_eagle;
    let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
    let supply = s.tick(dt, rpm, at_off(&a));
    masters(s, &mut a);
    for (core, supply) in a.cores.iter_mut().zip(supply) {
        if let Some(c) = core {
            c.supply = supply;
            c.starter = if supply.crank > 0.0 { s.jfs.rpm / 100.0 } else { 0.0 };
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
                    _ => format!("{} {}", key.label(), if on { "ON" } else { "OFF" }),
                });
            }
        }
        if !p.ready() && now.ready() {
            msg.show("JFS READY");
        }
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.strike_eagle, &mut a);
}

fn throttle_out(a: &Aircraft, i: usize) -> bool {
    a.cores[i].is_none_or(|c| !c.cut_off)
}

/// The cold start's checklist (Chuck's guide, part 4): the right engine first.
pub const STEPS: [Step<Start>; 17] = [
    Step {
        label: "chk-f15e-gens",
        done: |s, _| s.gen_switch == [true; 2],
        act: Some(|s, _| s.press(if s.gen_switch[0] { Key::GenR } else { Key::GenL })),
    },
    Step {
        label: "chk-f15e-masters",
        done: |s, _| s.master == [true; 2],
        act: Some(|s, _| s.press(if s.master[0] { Key::MasterR } else { Key::MasterL })),
    },
    Step {
        label: "chk-f15e-jfs-enable",
        done: |s, _| s.jfs_enable,
        act: Some(|s, _| s.press(Key::JfsEnable)),
    },
    Step {
        label: "chk-f15e-jfs",
        done: |s, a| s.jfs_on || a.engine_running(),
        act: Some(|s, _| s.press(Key::Jfs)),
    },
    Step { label: "chk-f15e-jfs-ready", done: |s, a| s.ready() || a.engine_running(), act: None },
    Step {
        label: "chk-f15e-lift-right",
        done: |s, a| s.engaged == Some(1) || a.engine_rpm(1, SPEC) >= 20.0,
        act: Some(|s, _| s.press(Key::Lift(true))),
    },
    Step { label: "chk-f15e-rpm-right", done: |_, a| a.engine_rpm(1, SPEC) >= 26.0, act: None },
    Step {
        label: "chk-f15e-throttle-right",
        done: |_, a| throttle_out(a, 1),
        act: Some(|_, a| a.toggle_cut_off(&F100, Some(1))),
    },
    Step { label: "chk-f15e-idle-right", done: |_, a| a.cores[1].is_none(), act: None },
    Step {
        label: "chk-f15e-lift-left",
        done: |s, a| s.engaged == Some(0) || a.engine_rpm(0, SPEC) >= 20.0,
        act: Some(|s, _| s.press(Key::Lift(false))),
    },
    Step { label: "chk-f15e-rpm-left", done: |_, a| a.engine_rpm(0, SPEC) >= 26.0, act: None },
    Step {
        label: "chk-f15e-throttle-left",
        done: |_, a| throttle_out(a, 0),
        act: Some(|_, a| a.toggle_cut_off(&F100, Some(0))),
    },
    Step { label: "chk-f15e-idle-left", done: |_, a| a.cores[0].is_none(), act: None },
    Step { label: "chk-f15e-jfs-off", done: |s, _| !s.jfs_on, act: None },
    Step {
        label: "chk-f15e-ins-gc",
        done: |s, _| s.ins_mode == InsMode::Gc || s.ins.navigates(),
        act: Some(|s, _| {
            let cw = (s.ins_mode as u8) < InsMode::Gc as u8;
            s.press(Key::Ins(cw));
        }),
    },
    Step { label: "chk-f15e-ins-ready", done: |s, _| s.ins.status <= 10, act: None },
    Step {
        label: "chk-f15e-ins-nav",
        done: |s, _| s.ins.navigates(),
        act: Some(|s, _| s.press(Key::Ins(true))),
    },
];

// --- the panels' plates (mm from the top left, the top forward on the consoles).

const L: f32 = super::plates::LEGEND;

/// The engine panel on the left console's outboard strip ahead of the throttle, one control
/// under the other: the masters, JFS ENABLE, the JFS handle and READY, the finger lifts.
pub const ENGINE: Engraving = Engraving {
    size: (58.0, 300.0),
    texts: &[
        ((29.0, 8.0), "ENG MASTER", 2.6),
        ((15.0, 17.0), "L", L),
        ((43.0, 17.0), "R", L),
        ((29.0, 25.0), "ON", L),
        ((29.0, 54.0), "OFF", L),
        ((29.0, 72.0), "JFS ENABLE", 2.6),
        ((29.0, 80.0), "ON", L),
        ((29.0, 113.0), "OFF", L),
        ((29.0, 131.0), "JFS HANDLE", 2.6),
        ((29.0, 139.0), "PULL", L),
        ((29.0, 172.0), "IN", L),
        ((29.0, 201.0), "READY", 2.6),
        ((29.0, 219.0), "FINGER LIFT", 2.6),
        ((15.0, 229.0), "L", L),
        ((43.0, 229.0), "R", L),
        ((29.0, 286.0), "ENGINE", 3.6),
    ],
    lines: &[],
};
pub const MASTER: [(f32, f32); 2] = [(15.0, 39.0), (43.0, 39.0)];
pub const JFS_ENABLE: (f32, f32) = (29.0, 96.0);
pub const JFS_HANDLE: (f32, f32) = (29.0, 155.0);
pub const READY: (f32, f32) = (29.0, 188.0);
pub const READY_SIZE: f32 = 10.0;
pub const LIFT: [(f32, f32); 2] = [(15.0, 246.0), (43.0, 246.0)];
pub const LIFT_SIZE: f32 = 13.0;

/// The generators' panel on the right console (EMER GEN not modelled, at 150, 44).
pub const ELEC: Engraving = Engraving {
    size: (190.0, 110.0),
    texts: &[
        ((40.0, 14.0), "L GEN", L),
        ((90.0, 14.0), "R GEN", L),
        ((40.0, 28.0), "ON", L),
        ((90.0, 28.0), "ON", L),
        ((40.0, 60.0), "OFF", L),
        ((90.0, 60.0), "OFF", L),
        ((150.0, 14.0), "EMER GEN", L),
        ((150.0, 28.0), "AUTO", L),
        ((150.0, 60.0), "MAN", L),
        ((95.0, 95.0), "GENERATORS", 4.2),
    ],
    lines: &[],
};
pub const GEN: [(f32, f32); 2] = [(40.0, 44.0), (90.0, 44.0)];

/// The INS mode knob's plate: OFF, STORE, GC, NAV, 30 degrees apart.
pub const INS_PLATE: Engraving = Engraving {
    size: (110.0, 120.0),
    texts: &[
        ((55.0, 12.0), "INS", 4.2),
        ((34.0, 52.0), "OFF", L),
        ((44.0, 38.0), "STORE", L),
        ((66.0, 38.0), "GC", L),
        ((76.0, 52.0), "NAV", L),
        ((55.0, 108.0), "MODE", L),
    ],
    lines: &[
        ((44.0, 64.5), (41.8, 62.0)),
        ((51.1, 59.3), (50.2, 56.4)),
        ((58.9, 59.3), (59.8, 56.4)),
        ((66.0, 64.5), (68.2, 62.0)),
    ],
};
pub const INS_KNOB: (f32, f32) = (55.0, 72.0);
pub const INS_KNOB_SIZE: f32 = 26.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;

    fn tick(s: &mut Start, a: &mut Aircraft, dt: f32) {
        let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
        let supply = s.tick(dt, rpm, at_off(a));
        masters(s, a);
        for (core, supply) in a.cores.iter_mut().zip(supply) {
            if let Some(c) = core {
                c.supply = supply;
                if c.step(dt, &F100, 0.0, true) {
                    *core = None;
                }
            }
        }
        let knob = if s.ac() { s.ins_mode.knob() } else { InsKnob::Off };
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_jet() -> (Start, Aircraft) {
        let mut a = Aircraft::new_on_runway(13_000.0);
        a.cores = [Some(Core::cold()); 2];
        (Start::cold(), a)
    }

    /// The whole start by the checklist: both engines at idle, the JFS off, the INS
    /// navigating some four minutes on.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut a) = cold_jet();
        let mut hottest = 0.0f32;
        let total = checklist::run(&STEPS, &mut s, &mut a, 600.0, |s, a, dt| {
            tick(s, a, dt);
            hottest = hottest.max(a.cores.iter().flatten().map(|c| c.temp).fold(0.0, f32::max));
        })
        .expect("the checklist done");
        assert!((300.0..450.0).contains(&total), "done after {total} s");
        assert!((550.0..800.0).contains(&hottest), "FTIT peak {hottest}");
        assert!(a.engine_running() && !s.jfs_on && s.ac() && s.ins.navigates());
    }

    /// The JFS needs its ENABLE switch; a finger lift needs the JFS and the throttle at OFF; an
    /// engine master OFF stops the engine.
    #[test]
    fn refusals_and_masters() {
        let (mut s, mut a) = cold_jet();
        s.press(Key::Jfs);
        assert!(!s.jfs_on && s.refused.is_some());
        s.press(Key::Lift(true));
        assert!(s.engaged.is_none());
        let mut s = Start::warm();
        let mut a2 = Aircraft::new_on_runway(13_000.0);
        s.press(Key::MasterL);
        tick(&mut s, &mut a2, 0.1);
        assert!(a2.cores[0].is_some_and(|c| c.cut_off) && a2.cores[1].is_none());
        tick(&mut s, &mut a, 0.1);
        for k in Key::ALL.into_iter().chain([Key::Ins(false)]) {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
        }
    }
}
