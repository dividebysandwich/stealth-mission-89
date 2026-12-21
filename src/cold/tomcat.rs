//! The F-14B's cold start, after Chuck's guide (part 4): the ground crew's power and air carts
//! (the radio menu's GROUND CREW station, `super::GroundCrew`), then each engine on the air:
//! ENG CRANK to its side, its throttle from OFF to IDLE at 20 % (earlier: a hot or hung start),
//! the crank switch springing back at 50 %, the engine idling at 70 %. Right engine first. With
//! one engine running the other can be cranked on its bleed air (crossbleed) without the cart.
//! The RIO aligns the INS once there is power (some six minutes).
//!
//! The ENGINE START panel with ENG CRANK at the front of the pilot's right console.

use bevy::prelude::*;

use super::plates::Engraving;
use super::{GroundCall, GroundCrew};
use crate::flight::checklist::Step;
use crate::flight::start::{StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The F110-GE-400: idle 70 %, the fuel in from 20 %, EGT about 500 at idle.
pub const F110: StartSpec = StartSpec {
    idle_rpm: 70.0,
    fuel_rpm: 19.0,
    hot_rpm: 13.0,
    light_secs: 6.0,
    run_up_secs: 28.0,
    peak_temp: 700.0,
    idle_temp: 500.0,
    engines: 2,
    auto_fuel: false,
};

/// The INS: some six minutes on the ground.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 360.0, fast_secs: 120.0, fast_drift: 2.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&F110);
const CRANK_RPM: f32 = 24.0;
const CRANK_OFF_RPM: f32 = 50.0;
const GEN_RPM: f32 = 60.0;
const LONG_AGO: f32 = 1.0e6;

/// The ENG CRANK switch: left engine, off, right engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crank {
    L,
    Off,
    R,
}

/// A control: ENG CRANK towards R (true) or towards L.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Crank(bool),
}

impl Key {
    pub fn parse(s: &str) -> Option<Key> {
        match s.trim() {
            "Crank(true)" => Some(Key::Crank(true)),
            "Crank(false)" => Some(Key::Crank(false)),
            _ => None,
        }
    }

    pub fn back(self) -> Option<Key> {
        (self == Key::Crank(true)).then_some(Key::Crank(false))
    }

    pub fn kind(self) -> &'static str {
        "toggle"
    }

    pub fn label(self) -> &'static str {
        "ENG CRANK"
    }

    pub fn tip(self) -> &'static str {
        "tip-f14-crank"
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub crank: Crank,
    pub ins: Ins,
    gen_secs: [f32; 2],
    pub ground_power: bool,
    pub ground_air: bool,
    ground_working: bool,
    /// The engines running by themselves, as last seen (crossbleed).
    running: [bool; 2],
    pub request: Option<GroundCall>,
    /// The crank switch refused for want of air: shown once.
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
            crank: Crank::Off,
            ins: Ins::aligned_with(ALIGN),
            gen_secs: [LONG_AGO; 2],
            ground_power: false,
            ground_air: false,
            ground_working: false,
            running: [true; 2],
            request: None,
            refused: None,
        }
    }

    pub fn cold() -> Self {
        Self { ins: Ins::off_with(ALIGN), gen_secs: [0.0; 2], running: [false; 2], ..Self::warm() }
    }

    pub fn generator(&self, i: usize) -> bool {
        self.gen_secs[i] >= 1.0
    }

    pub fn ac(&self) -> bool {
        self.generator(0) || self.generator(1) || self.ground_power
    }

    /// Air for a start: the cart's, or bleed air from the other engine running.
    fn air_for(&self, i: usize) -> bool {
        self.ground_air || self.running[1 - i]
    }

    pub fn press(&mut self, key: Key) {
        let Key::Crank(right) = key;
        self.crank = match (self.crank, right) {
            (Crank::L, true) | (Crank::R, false) => Crank::Off,
            (Crank::Off, true) => Crank::R,
            (Crank::Off, false) => Crank::L,
            (c, _) => c,
        };
        let side = match self.crank {
            Crank::L => Some(0),
            Crank::R => Some(1),
            Crank::Off => None,
        };
        if side.is_some_and(|i| !self.air_for(i)) {
            self.crank = Crank::Off;
            self.refused = Some("ENG CRANK NO AIR");
        }
    }

    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        (key == Key::Crank(true)).then_some((self.crank as u8, 3))
    }

    pub fn tick(
        &mut self,
        dt: f32,
        rpm: [f32; 2],
        running: [bool; 2],
        crew: &GroundCrew,
    ) -> [Supply; 2] {
        (self.ground_power, self.ground_air) = (crew.power, crew.air);
        self.ground_working = crew.working.is_some();
        self.running = running;
        for i in 0..2 {
            self.gen_secs[i] = if rpm[i] >= GEN_RPM { self.gen_secs[i] + dt } else { 0.0 };
        }
        let side = match self.crank {
            Crank::L => Some(0),
            Crank::R => Some(1),
            Crank::Off => None,
        };
        if let Some(i) = side
            && (rpm[i] >= CRANK_OFF_RPM || !self.air_for(i))
        {
            self.crank = Crank::Off;
        }
        let cranked = match self.crank {
            Crank::L => Some(0),
            Crank::R => Some(1),
            Crank::Off => None,
        };
        let ac = self.ac();
        [0, 1].map(|i| Supply {
            crank: if cranked == Some(i) { CRANK_RPM } else { 0.0 },
            ignition: ac,
        })
    }

    /// The INS as the RIO runs it.
    pub fn ins_knob(&self) -> InsKnob {
        if !self.ac() {
            InsKnob::Off
        } else if self.ins.status <= 10 {
            InsKnob::Nav
        } else {
            InsKnob::Norm
        }
    }

    pub fn bus(&self) -> crate::power_bus::Bus {
        crate::power_bus::Bus::of(self.ac(), self.ac())
    }

    pub fn gates(&self) -> crate::viper::power::Gates {
        let ac = self.ac();
        crate::viper::power::Gates { release: ac, radar: ac, radalt: ac, tgp: ac, datalink: ac }
    }

    fn call(&mut self, c: GroundCall) {
        if !self.ground_working {
            self.request = Some(c);
            self.ground_working = true;
        }
    }
}

/// The electrics of the flown F-14B.
#[allow(clippy::too_many_arguments)]
pub fn electrics(
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut cold: ResMut<super::ColdStart>,
    mut player: Query<&mut Aircraft, With<Player>>,
    (mut bus, mut gates, mut list, mut crew): (
        ResMut<crate::power_bus::Bus>,
        ResMut<crate::viper::power::Gates>,
        ResMut<crate::flight::checklist::StartChecklist>,
        ResMut<GroundCrew>,
    ),
    mut waypoints: ResMut<crate::hud::Waypoints>,
    mut msg: ResMut<crate::hud::HudMessages>,
    mut was: Local<Option<Start>>,
) {
    let (true, Ok(mut a)) =
        (settings.aircraft == crate::aircraft::AircraftKind::F14, player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.tomcat;
    let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
    let running = [0, 1].map(|i| a.cores[i].is_none());
    let supply = s.tick(dt, rpm, running, &crew);
    for (core, supply) in a.cores.iter_mut().zip(supply) {
        if let Some(c) = core {
            c.supply = supply;
            c.starter = if supply.crank > 0.0 { 0.6 } else { 0.0 };
        }
    }
    let year =
        mission.as_ref().map_or(1990, |m| crate::tacview::briefing_date(&m.0.briefing.date).0);
    let still = a.on_ground && a.ground_knots() < 1.0;
    let knob = s.ins_knob();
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
    if was.is_some_and(|p| p.crank != now.crank) {
        msg.show(format!("ENG CRANK {:?}", now.crank).to_uppercase());
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.tomcat, &mut a);
    if let Some(c) = cold.tomcat.request.take() {
        crew.call(c);
    }
}

fn throttle_out(a: &Aircraft, i: usize) -> bool {
    a.cores[i].is_none_or(|c| !c.cut_off)
}

/// The cold start's checklist (Chuck's guide, part 4): the right engine first.
pub const STEPS: [Step<Start>; 12] = [
    Step {
        label: "chk-f14-power",
        done: |s, _| s.ground_power,
        act: Some(|s, _| s.call(GroundCall::Power)),
    },
    Step {
        label: "chk-f14-air",
        done: |s, _| s.ground_air,
        act: Some(|s, _| s.call(GroundCall::Air)),
    },
    Step {
        label: "chk-f14-crank-right",
        done: |s, a| s.crank == Crank::R || a.engine_rpm(1, SPEC) >= 15.0,
        act: Some(|s, _| s.press(Key::Crank(true))),
    },
    Step { label: "chk-f14-rpm-right", done: |_, a| a.engine_rpm(1, SPEC) >= 20.0, act: None },
    Step {
        label: "chk-f14-throttle-right",
        done: |_, a| throttle_out(a, 1),
        act: Some(|_, a| a.toggle_cut_off(&F110, Some(1))),
    },
    Step { label: "chk-f14-idle-right", done: |_, a| a.cores[1].is_none(), act: None },
    Step {
        label: "chk-f14-crank-left",
        done: |s, a| s.crank == Crank::L || a.engine_rpm(0, SPEC) >= 15.0,
        act: Some(|s, _| s.press(Key::Crank(false))),
    },
    Step { label: "chk-f14-rpm-left", done: |_, a| a.engine_rpm(0, SPEC) >= 20.0, act: None },
    Step {
        label: "chk-f14-throttle-left",
        done: |_, a| throttle_out(a, 0),
        act: Some(|_, a| a.toggle_cut_off(&F110, Some(0))),
    },
    Step { label: "chk-f14-idle-left", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-f14-disconnect",
        done: |s, _| !s.ground_power && !s.ground_air,
        act: Some(|s, _| s.call(GroundCall::Disconnect)),
    },
    Step { label: "chk-f14-ins", done: |s, _| s.ins.navigates(), act: None },
];

const L: f32 = super::plates::LEGEND;

/// ENGINE START on the pilot's right console: ENG CRANK (L forward, R aft), the air source's
/// knob (not modelled, at 110, 44).
pub const ENGINE: Engraving = Engraving {
    size: (150.0, 100.0),
    texts: &[
        ((45.0, 12.0), "ENG CRANK", L),
        ((45.0, 25.0), "L", L),
        ((64.0, 44.0), "OFF", L),
        ((45.0, 63.0), "R", L),
        ((110.0, 12.0), "AIR SOURCE", L),
        ((110.0, 66.0), "OFF  BOTH", 2.8),
        ((75.0, 88.0), "ENGINE START", 4.0),
    ],
    lines: &[],
};
pub const CRANK: (f32, f32) = (45.0, 44.0);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;
    use crate::flight::start::Core;

    fn tick(s: &mut Start, crew: &mut GroundCrew, a: &mut Aircraft, dt: f32) {
        if let Some(c) = s.request.take() {
            crew.call(c);
        }
        if let Some((c, left)) = crew.working {
            if left - dt > 0.0 {
                crew.working = Some((c, left - dt));
            } else {
                crew.working = None;
                match c {
                    GroundCall::Power => crew.power = true,
                    GroundCall::Air => crew.air = true,
                    GroundCall::Disconnect => (crew.power, crew.air) = (false, false),
                }
            }
        }
        let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
        let running = [0, 1].map(|i| a.cores[i].is_none());
        let supply = s.tick(dt, rpm, running, crew);
        for (core, supply) in a.cores.iter_mut().zip(supply) {
            if let Some(c) = core {
                c.supply = supply;
                if c.step(dt, &F110, 0.0, true) {
                    *core = None;
                }
            }
        }
        let knob = s.ins_knob();
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_jet() -> (Start, GroundCrew, Aircraft) {
        let mut a = Aircraft::new_on_runway(16_000.0);
        a.cores = [Some(Core::cold()); 2];
        (Start::cold(), GroundCrew::default(), a)
    }

    /// The whole start by the checklist, and the RIO's INS six minutes on.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut crew, mut a) = cold_jet();
        let total = checklist::run(&STEPS, &mut s, &mut a, 900.0, |s, a, dt| {
            tick(s, &mut crew, a, dt);
        })
        .expect("the checklist done");
        assert!((360.0..560.0).contains(&total), "done after {total} s");
        assert!(a.engine_running() && !crew.air && s.crank == Crank::Off && s.ins.navigates());
    }

    /// No air, no crank; with the right engine running the left one cranks on its bleed air.
    #[test]
    fn crossbleed() {
        let (mut s, crew, mut a) = cold_jet();
        s.press(Key::Crank(true));
        assert!(s.crank == Crank::Off && s.refused.is_some());
        a.cores[1] = None;
        s.tick(0.1, [70.0, 0.0], [false, true], &crew);
        s.press(Key::Crank(false));
        assert_eq!(s.crank, Crank::L);
        let mut crew = crew;
        for _ in 0..200 {
            tick(&mut s, &mut crew, &mut a, 0.1);
        }
        assert!(a.engine_rpm(0, SPEC) >= 20.0);
        assert_eq!(Key::parse("Crank(false)"), Some(Key::Crank(false)));
    }
}
