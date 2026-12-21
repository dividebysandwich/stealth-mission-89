//! The AH-64D's cold start, after Chuck's guide (part 4): MSTR IGN to BATT, the APU started
//! (its ON light; its generator feeds the MPDs), the rotor brake off; then each engine: ENG
//! START (the APU's air turns the gas generator, NG) and its power lever from OFF to IDLE (the
//! T700's control brings the fuel in): NG idles at 66 %, the rotor turning at 49 % on one engine,
//! 58 % on both. Both power levers to FLY: NR 101 %. The APU off, the EGI aligned.
//!
//! The engines step here (the helicopter model has no jet engine of its own); the rotor's speed
//! follows them through `Aircraft::rotor_drive`.
//!
//! The panel on the pilot's left console ahead of the collective: MSTR IGN, APU, RTR BRK, the
//! ENG START switches, the power levers (on a quadrant in the real cockpit; here two switches).

use bevy::prelude::*;

use super::plates::Engraving;
use crate::flight::apu::{Apu, ApuSpec};
use crate::flight::checklist::Step;
use crate::flight::start::{Core, StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The T700-GE-701D (NG): idle 66 %, its control bringing the fuel in, TGT under 851.
pub const T700: StartSpec = StartSpec {
    idle_rpm: 66.0,
    fuel_rpm: 15.0,
    hot_rpm: 10.0,
    light_secs: 3.0,
    run_up_secs: 24.0,
    peak_temp: 790.0,
    idle_temp: 560.0,
    engines: 2,
    auto_fuel: true,
};

/// The APU: ON within some 20 seconds.
pub const APU: ApuSpec =
    ApuSpec { start_secs: 20.0, peak_egt: 650.0, run_egt: 480.0, self_rpm: 60.0, ready_rpm: 95.0 };

/// The EGI: some four minutes.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 240.0, fast_secs: 90.0, fast_drift: 2.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&T700);
/// The NG (%) the APU's air turns an engine to; ENG START drops out at 52 %.
const CRANK_RPM: f32 = 24.0;
const START_OFF_RPM: f32 = 52.0;
/// The rotor's speed (1 = 100 %) at idle on one engine and on both, at FLY.
const NR_IDLE: [f32; 2] = [0.49, 0.58];
const NR_FLY: f32 = 1.01;
pub const BATTERY_SECS: f32 = 600.0;
const CHARGE: f32 = 5.0;

/// A power lever's positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lever {
    Off,
    Idle,
    Fly,
}

/// A control: MSTR IGN, the APU's button, the rotor brake, ENG START 1 or 2 (false, true), a
/// power lever forward or back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Batt,
    Apu,
    RotorBrake,
    Start(bool),
    Lever1(bool),
    Lever2(bool),
}

impl Key {
    pub const ALL: [Key; 7] = [
        Key::Batt,
        Key::Apu,
        Key::RotorBrake,
        Key::Start(false),
        Key::Start(true),
        Key::Lever1(true),
        Key::Lever2(true),
    ];

    pub fn parse(s: &str) -> Option<Key> {
        match s.trim() {
            "Lever1(false)" => Some(Key::Lever1(false)),
            "Lever2(false)" => Some(Key::Lever2(false)),
            s => Key::ALL.into_iter().find(|k| format!("{k:?}") == s),
        }
    }

    pub fn back(self) -> Option<Key> {
        match self {
            Key::Lever1(true) => Some(Key::Lever1(false)),
            Key::Lever2(true) => Some(Key::Lever2(false)),
            _ => None,
        }
    }

    pub fn kind(self) -> &'static str {
        match self {
            Key::Apu | Key::Start(_) => "button",
            _ => "toggle",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::Batt => "MSTR IGN",
            Key::Apu => "APU",
            Key::RotorBrake => "RTR BRK",
            Key::Start(false) => "ENG 1 START",
            Key::Start(true) => "ENG 2 START",
            Key::Lever1(_) => "PWR LVR 1",
            Key::Lever2(_) => "PWR LVR 2",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Key::Batt => "tip-ah64-batt",
            Key::Apu => "tip-ah64-apu",
            Key::RotorBrake => "tip-ah64-rotor-brake",
            Key::Start(_) => "tip-ah64-start",
            Key::Lever1(_) | Key::Lever2(_) => "tip-ah64-lever",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub batt: bool,
    pub apu_on: bool,
    pub rotor_brake: bool,
    pub lever: [Lever; 2],
    /// ENG START engaged (until 52 % NG).
    pub starting: [bool; 2],
    pub apu: Apu,
    pub battery_secs: f32,
    pub ins: Ins,
    /// The rotor's speed, last seen (the generators on the gearbox).
    nr: f32,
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
            rotor_brake: false,
            lever: [Lever::Fly; 2],
            starting: [false; 2],
            apu: Apu::default(),
            battery_secs: BATTERY_SECS,
            ins: Ins::aligned_with(ALIGN),
            nr: 1.0,
            refused: None,
        }
    }

    pub fn cold() -> Self {
        Self {
            batt: false,
            rotor_brake: true,
            lever: [Lever::Off; 2],
            ins: Ins::off_with(ALIGN),
            nr: 0.0,
            ..Self::warm()
        }
    }

    /// AC power: the APU's generator, or the main generators on the turning gearbox.
    pub fn ac(&self) -> bool {
        self.apu.ready(&APU) || self.nr >= 0.9
    }

    pub fn dc(&self) -> bool {
        self.ac() || (self.batt && self.battery_secs > 0.0)
    }

    /// The APU's ON light.
    pub fn apu_light(&self) -> bool {
        self.dc() && self.apu.ready(&APU)
    }

    pub fn press(&mut self, key: Key) {
        let step = |l: Lever, fwd: bool| match (l, fwd) {
            (Lever::Off, true) => Lever::Idle,
            (Lever::Idle, true) | (Lever::Fly, _) => Lever::Fly,
            (Lever::Idle, false) => Lever::Off,
            (Lever::Off, false) => Lever::Off,
        };
        match key {
            Key::Batt => self.batt = !self.batt,
            Key::Apu => self.apu_on = !self.apu_on,
            Key::RotorBrake => self.rotor_brake = !self.rotor_brake,
            Key::Start(second) => {
                let i = second as usize;
                if self.apu.ready(&APU) {
                    self.starting[i] = true;
                } else {
                    self.refused = Some("ENG START NO APU");
                }
            }
            Key::Lever1(fwd) => {
                self.lever[0] = if fwd { step(self.lever[0], true) } else { back(self.lever[0]) };
            }
            Key::Lever2(fwd) => {
                self.lever[1] = if fwd { step(self.lever[1], true) } else { back(self.lever[1]) };
            }
        }
    }

    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        let two = |on: bool| Some((!on as u8, 2));
        let lever = |l: Lever| Some((2 - l as u8, 3));
        match key {
            Key::Batt => two(self.batt),
            Key::RotorBrake => two(self.rotor_brake),
            Key::Lever1(true) => lever(self.lever[0]),
            Key::Lever2(true) => lever(self.lever[1]),
            Key::Apu | Key::Start(_) | Key::Lever1(false) | Key::Lever2(false) => None,
        }
    }

    /// `dt` seconds on with each engine's NG and the rotor's speed. Returns each engine's supply.
    pub fn tick(&mut self, dt: f32, ng: [f32; 2], nr: f32) -> [Supply; 2] {
        self.nr = nr;
        let dc = self.dc();
        self.apu.tick(dt, &APU, self.apu_on, dc);
        if self.ac() {
            self.battery_secs = (self.battery_secs + CHARGE * dt).min(BATTERY_SECS);
        } else if self.batt {
            self.battery_secs = (self.battery_secs - dt).max(0.0);
        }
        let air = self.apu.ready(&APU);
        for i in 0..2 {
            if self.starting[i] && (ng[i] >= START_OFF_RPM || !air) {
                self.starting[i] = false;
            }
        }
        let dc = self.dc();
        [0, 1].map(|i| Supply {
            crank: if self.starting[i] && air { CRANK_RPM } else { 0.0 },
            ignition: dc,
        })
    }

    /// The rotor's speed the engines drive it to (1 = 100 %): none with the brake on or no
    /// engine burning; at idle 49 % on one engine, 58 % on both; at FLY 101 %.
    pub fn rotor_drive(&self, ng: [f32; 2], running: [bool; 2]) -> f32 {
        if self.rotor_brake {
            return 0.0;
        }
        let burning: Vec<usize> =
            (0..2).filter(|&i| self.lever[i] > Lever::Off && ng[i] > 20.0).collect();
        if burning.is_empty() {
            return 0.0;
        }
        let fly = burning.iter().any(|&i| self.lever[i] == Lever::Fly && running[i]);
        if fly {
            return NR_FLY;
        }
        let idle = NR_IDLE[burning.len() - 1];
        // (Coming up with the gas generator.)
        let ng = burning.iter().map(|&i| ng[i]).fold(0.0, f32::max);
        idle * ((ng - 20.0) / (T700.idle_rpm - 20.0)).clamp(0.0, 1.0)
    }

    pub fn egi_knob(&self) -> InsKnob {
        if !self.ac() {
            InsKnob::Off
        } else if self.ins.status <= 10 {
            InsKnob::Nav
        } else {
            InsKnob::Norm
        }
    }

    pub fn bus(&self) -> crate::power_bus::Bus {
        crate::power_bus::Bus::of(self.dc(), self.ac())
    }

    pub fn gates(&self) -> crate::viper::power::Gates {
        let ac = self.ac();
        crate::viper::power::Gates { release: ac, radar: ac, radalt: ac, tgp: ac, datalink: ac }
    }
}

/// A power lever a step back (FLY to IDLE to OFF).
fn back(l: Lever) -> Lever {
    match l {
        Lever::Fly => Lever::Idle,
        _ => Lever::Off,
    }
}

/// One step of the engines and the rotor's drive: the levers at OFF cut the fuel, each core
/// steps (the helicopter model does not), the rotor follows.
pub fn step_engines(s: &mut Start, a: &mut Aircraft, dt: f32) {
    let ng = [0, 1].map(|i| a.engine_rpm(i, SPEC));
    let supply = s.tick(dt, ng, a.rotor_speed());
    let fuel = a.fuel > 0.0;
    for (i, (core, supply)) in a.cores.iter_mut().zip(supply).enumerate() {
        let off = s.lever[i] == Lever::Off;
        match core {
            Some(c) => {
                c.cut_off = off;
                c.supply = supply;
                c.starter = if supply.crank > 0.0 { s.apu.rpm / 100.0 } else { 0.0 };
                if c.step(dt, &T700, 0.0, fuel) {
                    *core = None;
                }
            }
            // A running engine shut down with its lever at OFF.
            None if off => *core = Some(Core::shut_down(&T700)),
            None => {}
        }
    }
    let ng = [0, 1].map(|i| a.engine_rpm(i, SPEC));
    let running = [0, 1].map(|i| a.cores[i].is_none());
    let drive = s.rotor_drive(ng, running);
    a.rotor_drive = (drive < NR_FLY || a.cores.iter().any(Option::is_some)).then_some(drive);
}

/// The electrics of the flown AH-64D.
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
        (settings.aircraft == crate::aircraft::AircraftKind::AH64, player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.apache;
    step_engines(s, &mut a, dt);
    let year =
        mission.as_ref().map_or(1990, |m| crate::tacview::briefing_date(&m.0.briefing.date).0);
    let still = a.on_ground && a.ground_knots() < 1.0;
    let knob = s.egi_knob();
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
                msg.show(match key {
                    Key::Lever1(_) => format!("PWR LVR 1 {:?}", now.lever[0]).to_uppercase(),
                    Key::Lever2(_) => format!("PWR LVR 2 {:?}", now.lever[1]).to_uppercase(),
                    Key::Batt => format!("MSTR IGN {}", if now.batt { "BATT" } else { "OFF" }),
                    _ => format!("{} {}", key.label(), if now.rotor_brake { "BRK" } else { "OFF" }),
                });
            }
        }
        if !p.apu_light() && now.apu_light() {
            msg.show("APU ON");
        }
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.apache, &mut a);
}

/// The cold start's checklist (Chuck's guide, part 4).
pub const STEPS: [Step<Start>; 14] = [
    Step { label: "chk-ah64-batt", done: |s, _| s.batt, act: Some(|s, _| s.press(Key::Batt)) },
    Step { label: "chk-ah64-apu", done: |s, _| s.apu_on, act: Some(|s, _| s.press(Key::Apu)) },
    Step { label: "chk-ah64-apu-on", done: |s, _| s.apu_light(), act: None },
    Step {
        label: "chk-ah64-rotor-brake",
        done: |s, _| !s.rotor_brake,
        act: Some(|s, _| s.press(Key::RotorBrake)),
    },
    Step {
        label: "chk-ah64-start-1",
        done: |s, a| s.starting[0] || a.engine_rpm(0, SPEC) >= 15.0,
        act: Some(|s, _| s.press(Key::Start(false))),
    },
    Step {
        label: "chk-ah64-lever-1",
        done: |s, _| s.lever[0] >= Lever::Idle,
        act: Some(|s, _| s.press(Key::Lever1(true))),
    },
    Step { label: "chk-ah64-idle-1", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-ah64-start-2",
        done: |s, a| s.starting[1] || a.engine_rpm(1, SPEC) >= 15.0,
        act: Some(|s, _| s.press(Key::Start(true))),
    },
    Step {
        label: "chk-ah64-lever-2",
        done: |s, _| s.lever[1] >= Lever::Idle,
        act: Some(|s, _| s.press(Key::Lever2(true))),
    },
    Step { label: "chk-ah64-idle-2", done: |_, a| a.cores[1].is_none(), act: None },
    Step {
        label: "chk-ah64-fly",
        done: |s, _| s.lever == [Lever::Fly; 2],
        act: Some(|s, _| {
            s.press(if s.lever[0] != Lever::Fly { Key::Lever1(true) } else { Key::Lever2(true) })
        }),
    },
    Step { label: "chk-ah64-nr", done: |_, a| a.rotor_speed() >= 0.97, act: None },
    Step { label: "chk-ah64-apu-off", done: |s, _| !s.apu_on, act: Some(|s, _| s.press(Key::Apu)) },
    Step { label: "chk-ah64-egi", done: |s, _| s.ins.navigates(), act: None },
];

const L: f32 = super::plates::LEGEND;

/// The engine panel: MSTR IGN, APU, RTR BRK over ENG START 1 and 2 and the power levers.
pub const ENGINE: Engraving = Engraving {
    size: (150.0, 150.0),
    texts: &[
        ((25.0, 12.0), "MSTR IGN", L),
        ((25.0, 22.0), "BATT", L),
        ((25.0, 52.0), "OFF", L),
        ((75.0, 12.0), "APU", L),
        ((125.0, 12.0), "RTR BRK", L),
        ((125.0, 22.0), "BRK", L),
        ((125.0, 52.0), "OFF", L),
        ((44.0, 70.0), "ENG START", L),
        ((28.0, 79.0), "1", L),
        ((60.0, 79.0), "2", L),
        ((113.0, 70.0), "PWR LVR", L),
        ((99.0, 79.0), "1", L),
        ((127.0, 79.0), "2", L),
        ((113.0, 87.0), "FLY", 2.8),
        ((113.0, 102.0), "IDLE", 2.8),
        ((113.0, 117.0), "OFF", 2.8),
        ((75.0, 140.0), "ENGINE", 4.0),
    ],
    lines: &[],
};
pub const BATT: (f32, f32) = (25.0, 37.0);
pub const APU_BUTTON: (f32, f32) = (75.0, 33.0);
pub const APU_LIGHT: (f32, f32) = (75.0, 50.0);
pub const ROTOR_BRAKE: (f32, f32) = (125.0, 37.0);
pub const START: [(f32, f32); 2] = [(28.0, 98.0), (60.0, 98.0)];
pub const LEVERS: [(f32, f32); 2] = [(99.0, 102.0), (127.0, 102.0)];
pub const BUTTON_SIZE: f32 = 14.0;
pub const LIGHT_SIZE: f32 = 9.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;

    /// The rotor following its drive, as the helicopter model does.
    fn tick(s: &mut Start, a: &mut Aircraft, dt: f32) {
        step_engines(s, a, dt);
        a.spin_rotor_towards(a.rotor_drive.unwrap_or(1.0), dt);
        let knob = s.egi_knob();
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_heli() -> (Start, Aircraft) {
        let mut a = Aircraft::new_on_runway(2_500.0);
        a.cores = [Some(Core::cold()); 2];
        a.stop_rotor();
        (Start::cold(), a)
    }

    /// The whole start by the checklist: NR 101 % with both levers at FLY, the TGT under 851,
    /// the APU off, the EGI navigating.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut a) = cold_heli();
        let mut hottest = 0.0f32;
        let total = checklist::run(&STEPS, &mut s, &mut a, 900.0, |s, a, dt| {
            tick(s, a, dt);
            hottest = hottest.max(a.cores.iter().flatten().map(|c| c.temp).fold(0.0, f32::max));
        })
        .expect("the checklist done");
        assert!((240.0..420.0).contains(&total), "done after {total} s");
        assert!((600.0..851.0).contains(&hottest), "TGT peak {hottest}");
        assert!(a.engine_running() && a.rotor_speed() > 0.97 && a.rotor_drive.is_none());
        assert!(!s.apu_on && s.ins.navigates());
    }

    /// Idle on one engine turns the rotor at about half speed; the rotor brake holds it; a power
    /// lever to OFF stops its engine.
    #[test]
    fn idle_brake_and_levers() {
        let mut s = Start::cold();
        s.rotor_brake = false;
        s.lever[0] = Lever::Idle;
        assert!((s.rotor_drive([66.0, 0.0], [true, false]) - 0.49).abs() < 0.01);
        assert!((s.rotor_drive([66.0, 66.0], [true, true]) - 0.49).abs() < 0.01);
        s.lever[1] = Lever::Idle;
        assert!((s.rotor_drive([66.0, 66.0], [true, true]) - 0.58).abs() < 0.01);
        s.rotor_brake = true;
        assert_eq!(s.rotor_drive([66.0, 66.0], [true, true]), 0.0);
        let mut s = Start::warm();
        let mut a = Aircraft::new_on_runway(2_500.0);
        s.press(Key::Lever1(false));
        s.press(Key::Lever1(false));
        step_engines(&mut s, &mut a, 0.1);
        assert!(a.cores[0].is_some_and(|c| c.cut_off) && a.cores[1].is_none());
        for k in Key::ALL.into_iter().chain([Key::Lever1(false), Key::Lever2(false)]) {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
        }
    }
}
