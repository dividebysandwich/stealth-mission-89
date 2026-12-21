//! The F-4E's cold start, after Chuck's guide (part 4): no starter of its own. The ground crew
//! brings an external power cart and a start air cart (the radio menu's GROUND CREW station,
//! `super::GroundCrew`); the air turns the engine whose master switch is on, right engine first.
//! At 10 % the ignition button held and the throttle from OFF to IDLE: the J79 lights and runs
//! up to 65 %, the air no longer needed from 45 %. Its generator switch on, then the left engine
//! the same way, and the carts taken away. The WSO aligns the INS once there is power.
//!
//! The panels: ENGINE START (the masters, the ignition buttons: on the throttles in the real
//! cockpit) on the left console ahead of the throttle, GENERATORS on the right console.

use bevy::prelude::*;

use super::plates::Engraving;
use super::{GroundCall, GroundCrew};
use crate::flight::checklist::Step;
use crate::flight::start::{Core, StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The J79-GE-17: idle 65 %, the fuel and the ignition at 10 %, EGT 220 to 420 at idle.
pub const J79: StartSpec = StartSpec {
    idle_rpm: 65.0,
    fuel_rpm: 10.0,
    hot_rpm: 6.0,
    light_secs: 3.0,
    run_up_secs: 26.0,
    peak_temp: 620.0,
    idle_temp: 380.0,
    engines: 2,
    auto_fuel: false,
};

/// The AN/ASN-63 INS: some three and a half minutes.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 210.0, fast_secs: 90.0, fast_drift: 2.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&J79);
/// The speed (%) the air cart turns an engine to, and the one it is no longer needed from.
const CRANK_RPM: f32 = 22.0;
const AIR_OFF_RPM: f32 = 45.0;
/// The generators' speed (%), the seconds an ignition button press holds.
const GEN_RPM: f32 = 60.0;
const IGNITION_SECS: f32 = 8.0;
const LONG_AGO: f32 = 1.0e6;

/// A control: the masters and the generators (left, right), an ignition button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    MasterL,
    MasterR,
    GenL,
    GenR,
    Ign(bool),
}

impl Key {
    pub const ALL: [Key; 6] =
        [Key::MasterL, Key::MasterR, Key::GenL, Key::GenR, Key::Ign(false), Key::Ign(true)];

    pub fn parse(s: &str) -> Option<Key> {
        Key::ALL.into_iter().find(|k| format!("{k:?}") == s.trim())
    }

    pub fn kind(self) -> &'static str {
        if matches!(self, Key::Ign(_)) { "button" } else { "toggle" }
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::MasterL => "L ENG MASTER",
            Key::MasterR => "R ENG MASTER",
            Key::GenL => "L GEN",
            Key::GenR => "R GEN",
            Key::Ign(false) => "L IGNITION",
            Key::Ign(true) => "R IGNITION",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Key::MasterL | Key::MasterR => "tip-f4e-master",
            Key::GenL | Key::GenR => "tip-f4e-gen",
            Key::Ign(_) => "tip-f4e-ignition",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub master: [bool; 2],
    pub gen_switch: [bool; 2],
    /// Seconds each ignition button stays held.
    pub ignition: [f32; 2],
    pub ins: Ins,
    gen_secs: [f32; 2],
    /// The ground crew's carts, as last seen, and whether they are at work.
    pub ground_power: bool,
    pub ground_air: bool,
    ground_working: bool,
    /// A call for the ground crew (the checklist's).
    pub request: Option<GroundCall>,
}

impl Default for Start {
    fn default() -> Self {
        Self::warm()
    }
}

impl Start {
    pub fn warm() -> Self {
        Self {
            master: [true; 2],
            gen_switch: [true; 2],
            ignition: [0.0; 2],
            ins: Ins::aligned_with(ALIGN),
            gen_secs: [LONG_AGO; 2],
            ground_power: false,
            ground_air: false,
            ground_working: false,
            request: None,
        }
    }

    pub fn cold() -> Self {
        Self {
            master: [false; 2],
            gen_switch: [false; 2],
            ins: Ins::off_with(ALIGN),
            gen_secs: [0.0; 2],
            ..Self::warm()
        }
    }

    pub fn generator(&self, i: usize) -> bool {
        self.gen_switch[i] && self.gen_secs[i] >= 1.0
    }

    /// Power: a generator, or the ground crew's cart.
    pub fn ac(&self) -> bool {
        self.generator(0) || self.generator(1) || self.ground_power
    }

    pub fn press(&mut self, key: Key) {
        let flip = |b: &mut bool| *b = !*b;
        match key {
            Key::MasterL => flip(&mut self.master[0]),
            Key::MasterR => flip(&mut self.master[1]),
            Key::GenL => flip(&mut self.gen_switch[0]),
            Key::GenR => flip(&mut self.gen_switch[1]),
            Key::Ign(right) => self.ignition[right as usize] = IGNITION_SECS,
        }
    }

    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        let two = |on: bool| Some((!on as u8, 2));
        match key {
            Key::MasterL => two(self.master[0]),
            Key::MasterR => two(self.master[1]),
            Key::GenL => two(self.gen_switch[0]),
            Key::GenR => two(self.gen_switch[1]),
            Key::Ign(_) => None,
        }
    }

    /// The engine the air cart turns: the right one first, its master on, not yet running by
    /// itself.
    fn motored(&self, rpm: [f32; 2], running: [bool; 2]) -> Option<usize> {
        [1, 0].into_iter().find(|&i| self.master[i] && !running[i] && rpm[i] < AIR_OFF_RPM)
    }

    /// `dt` seconds on with each engine's speed, whether it runs by itself, and the ground
    /// crew's carts. Returns each engine's supply (left, right).
    pub fn tick(
        &mut self,
        dt: f32,
        rpm: [f32; 2],
        running: [bool; 2],
        crew: &GroundCrew,
    ) -> [Supply; 2] {
        (self.ground_power, self.ground_air) = (crew.power, crew.air);
        self.ground_working = crew.working.is_some();
        for i in 0..2 {
            self.gen_secs[i] = if rpm[i] >= GEN_RPM { self.gen_secs[i] + dt } else { 0.0 };
            self.ignition[i] = (self.ignition[i] - dt).max(0.0);
        }
        let motored = if self.ground_air { self.motored(rpm, running) } else { None };
        let ac = self.ac();
        [0, 1].map(|i| Supply {
            crank: if motored == Some(i) { CRANK_RPM } else { 0.0 },
            ignition: ac && self.ignition[i] > 0.0,
        })
    }

    /// The INS as the WSO runs it: aligning once there is power, then navigating.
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

    /// Asks the ground crew, unless they are at it.
    fn call(&mut self, c: GroundCall) {
        if !self.ground_working {
            self.request = Some(c);
            self.ground_working = true;
        }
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
            None => a.cores[i] = Some(Core::shut_down(&J79)),
        }
    }
}

/// The electrics of the flown F-4E.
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
        (settings.aircraft == crate::aircraft::AircraftKind::F4E, player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.phantom;
    let rpm = [0, 1].map(|i| a.engine_rpm(i, SPEC));
    let running = [0, 1].map(|i| a.cores[i].is_none());
    let supply = s.tick(dt, rpm, running, &crew);
    masters(s, &mut a);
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
    let now = *s;
    if let Some(p) = *was {
        for key in Key::ALL {
            if p.position(key) != now.position(key) {
                let on = now.position(key).is_some_and(|p| p.0 == 0);
                msg.show(format!("{} {}", key.label(), if on { "ON" } else { "OFF" }));
            }
        }
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.phantom, &mut a);
    if let Some(c) = cold.phantom.request.take() {
        crew.call(c);
    }
}

fn throttle_out(a: &Aircraft, i: usize) -> bool {
    a.cores[i].is_none_or(|c| !c.cut_off)
}

/// The cold start's checklist (Chuck's guide, part 4): the right engine first.
pub const STEPS: [Step<Start>; 16] = [
    Step {
        label: "chk-f4e-power",
        done: |s, _| s.ground_power,
        act: Some(|s, _| s.call(GroundCall::Power)),
    },
    Step {
        label: "chk-f4e-air",
        done: |s, _| s.ground_air,
        act: Some(|s, _| s.call(GroundCall::Air)),
    },
    Step {
        label: "chk-f4e-master-right",
        done: |s, _| s.master[1],
        act: Some(|s, _| s.press(Key::MasterR)),
    },
    Step { label: "chk-f4e-rpm-right", done: |_, a| a.engine_rpm(1, SPEC) >= 10.0, act: None },
    Step {
        label: "chk-f4e-ignition-right",
        done: |s, a| s.ignition[1] > 0.0 || a.cores[1].is_none_or(|c| c.lit),
        act: Some(|s, _| s.press(Key::Ign(true))),
    },
    Step {
        label: "chk-f4e-throttle-right",
        done: |_, a| throttle_out(a, 1),
        act: Some(|_, a| a.toggle_cut_off(&J79, Some(1))),
    },
    Step { label: "chk-f4e-idle-right", done: |_, a| a.cores[1].is_none(), act: None },
    Step {
        label: "chk-f4e-gen-right",
        done: |s, _| s.gen_switch[1],
        act: Some(|s, _| s.press(Key::GenR)),
    },
    Step {
        label: "chk-f4e-master-left",
        done: |s, _| s.master[0],
        act: Some(|s, _| s.press(Key::MasterL)),
    },
    Step { label: "chk-f4e-rpm-left", done: |_, a| a.engine_rpm(0, SPEC) >= 10.0, act: None },
    Step {
        label: "chk-f4e-ignition-left",
        done: |s, a| s.ignition[0] > 0.0 || a.cores[0].is_none_or(|c| c.lit),
        act: Some(|s, _| s.press(Key::Ign(false))),
    },
    Step {
        label: "chk-f4e-throttle-left",
        done: |_, a| throttle_out(a, 0),
        act: Some(|_, a| a.toggle_cut_off(&J79, Some(0))),
    },
    Step { label: "chk-f4e-idle-left", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-f4e-gen-left",
        done: |s, _| s.gen_switch[0],
        act: Some(|s, _| s.press(Key::GenL)),
    },
    Step {
        label: "chk-f4e-disconnect",
        done: |s, _| !s.ground_power && !s.ground_air,
        act: Some(|s, _| s.call(GroundCall::Disconnect)),
    },
    Step { label: "chk-f4e-ins", done: |s, _| s.ins.navigates(), act: None },
];

// --- the panels' plates (mm from the top left, the top forward on the consoles).

const L: f32 = super::plates::LEGEND;

/// ENGINE START: the masters and the ignition buttons.
pub const ENGINE: Engraving = Engraving {
    size: (166.0, 100.0),
    texts: &[
        ((50.0, 12.0), "ENG MASTER", L),
        ((32.0, 21.0), "L", L),
        ((68.0, 21.0), "R", L),
        ((50.0, 29.0), "ON", L),
        ((50.0, 60.0), "OFF", L),
        ((126.0, 12.0), "IGNITION", L),
        ((110.0, 21.0), "L", L),
        ((142.0, 21.0), "R", L),
        ((83.0, 86.0), "ENGINE START", 4.0),
    ],
    lines: &[],
};
pub const MASTER: [(f32, f32); 2] = [(32.0, 44.0), (68.0, 44.0)];
pub const IGNITION: [(f32, f32); 2] = [(110.0, 42.0), (142.0, 42.0)];
pub const IGNITION_SIZE: f32 = 14.0;

/// GENERATORS: the left and right generator switches.
pub const ELEC: Engraving = Engraving {
    size: (166.0, 100.0),
    texts: &[
        ((50.0, 14.0), "L GEN", L),
        ((116.0, 14.0), "R GEN", L),
        ((50.0, 28.0), "ON", L),
        ((116.0, 28.0), "ON", L),
        ((50.0, 60.0), "OFF", L),
        ((116.0, 60.0), "OFF", L),
        ((83.0, 86.0), "GENERATORS", 4.0),
    ],
    lines: &[],
};
pub const GEN: [(f32, f32); 2] = [(50.0, 44.0), (116.0, 44.0)];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;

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
        masters(s, a);
        for (core, supply) in a.cores.iter_mut().zip(supply) {
            if let Some(c) = core {
                c.supply = supply;
                if c.step(dt, &J79, 0.0, true) {
                    *core = None;
                }
            }
        }
        let knob = s.ins_knob();
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_jet() -> (Start, GroundCrew, Aircraft) {
        let mut a = Aircraft::new_on_runway(12_000.0);
        a.cores = [Some(Core::cold()); 2];
        (Start::cold(), GroundCrew::default(), a)
    }

    /// The whole start by the checklist: the carts, both engines at idle, the carts away, the
    /// INS navigating.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut crew, mut a) = cold_jet();
        let mut hottest = 0.0f32;
        let total = checklist::run(&STEPS, &mut s, &mut a, 600.0, |s, a, dt| {
            tick(s, &mut crew, a, dt);
            hottest = hottest.max(a.cores.iter().flatten().map(|c| c.temp).fold(0.0, f32::max));
        })
        .expect("the checklist done");
        assert!((200.0..400.0).contains(&total), "done after {total} s");
        assert!((450.0..700.0).contains(&hottest), "EGT peak {hottest}");
        assert!(a.engine_running() && !crew.power && !crew.air && s.ac());
    }

    /// Without the air cart nothing turns; without the ignition button the fuel does not
    /// light.
    #[test]
    fn air_and_ignition() {
        let (mut s, mut crew, mut a) = cold_jet();
        crew.power = true;
        s.press(Key::MasterR);
        for _ in 0..200 {
            tick(&mut s, &mut crew, &mut a, 0.1);
        }
        assert!(a.cores[1].is_some_and(|c| c.rpm == 0.0));
        crew.air = true;
        for _ in 0..200 {
            tick(&mut s, &mut crew, &mut a, 0.1);
        }
        a.toggle_cut_off(&J79, Some(1));
        for _ in 0..200 {
            tick(&mut s, &mut crew, &mut a, 0.1);
        }
        assert!(a.cores[1].is_some_and(|c| !c.lit), "no ignition, no light");
        for k in Key::ALL {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
        }
    }
}
