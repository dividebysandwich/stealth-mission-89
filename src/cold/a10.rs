//! The A-10C's cold start, after Chuck's guide (part 4): the battery and the inverter, the APU
//! (its bleed air turns the engines, its generator feeds the buses until theirs come on line),
//! each throttle from OFF to IDLE (the TF34's fuel and ignition come by themselves), then the
//! avionics: the CDU and the EGI (aligning some four minutes), the CICU and the JTRS (the MFCDs
//! and the datalink), the IFFCC (the HUD and the weapons).
//!
//! The panels: ELECTRICAL POWER on the right console aft, ENGINE START on the left console ahead
//! of the throttle, the auxiliary avionics panel (AAP) on the right console, the armament HUD
//! control panel (AHCP) left of the front panel's MFCD.

use bevy::prelude::*;

use super::plates::Engraving;
use crate::flight::apu::{Apu, ApuSpec};
use crate::flight::checklist::Step;
use crate::flight::start::{StartSpec, Supply};
use crate::flight::{Aircraft, Player};
use crate::ins::{AlignSpec, Ins, InsKnob};

/// The TF34-GE-100: its core idles at 56 %, its ITT spikes towards 900 degrees as it lights.
pub const TF34: StartSpec = StartSpec {
    idle_rpm: 56.0,
    fuel_rpm: 16.0,
    hot_rpm: 10.0,
    light_secs: 3.0,
    run_up_secs: 30.0,
    peak_temp: 870.0,
    idle_temp: 460.0,
    engines: 2,
    auto_fuel: true,
};

/// The EGI aligns in about four minutes; no position to confirm.
pub const ALIGN: AlignSpec =
    AlignSpec { norm_secs: 240.0, fast_secs: 90.0, fast_drift: 2.5, confirm: false };

const SPEC: Option<&StartSpec> = Some(&TF34);
/// The core speed (%) the APU's air turns an engine to.
const CRANK_RPM: f32 = 24.0;
/// The core speed (%) an engine's generator comes on line from, and the seconds it takes.
const GEN_RPM: f32 = 53.0;
const GEN_SECS: f32 = 1.5;
/// Seconds the battery lasts by itself, how much faster it is charged.
pub const BATTERY_SECS: f32 = 600.0;
const CHARGE: f32 = 5.0;
/// Seconds the IFFCC takes to come up, the MFCDs' test after the CICU is on.
const IFFCC_SECS: f32 = 8.0;
const MFCD_TEST_SECS: f32 = 4.0;
/// Long since: on at the start.
const LONG_AGO: f32 = 1.0e6;

/// A switch (all on the panels' plates; the IFFCC's three positions turned forward or back).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Battery,
    Inverter,
    AcGenL,
    AcGenR,
    ApuGen,
    Apu,
    Cdu,
    Egi,
    Cicu,
    Jtrs,
    Iffcc(bool),
}

impl Key {
    pub const ALL: [Key; 11] = [
        Key::Battery,
        Key::Inverter,
        Key::AcGenL,
        Key::AcGenR,
        Key::ApuGen,
        Key::Apu,
        Key::Cdu,
        Key::Egi,
        Key::Cicu,
        Key::Jtrs,
        Key::Iffcc(true),
    ];

    pub fn parse(s: &str) -> Option<Key> {
        match s.trim() {
            "Iffcc(false)" => Some(Key::Iffcc(false)),
            s => Key::ALL.into_iter().find(|k| format!("{k:?}") == s),
        }
    }

    pub fn back(self) -> Option<Key> {
        (self == Key::Iffcc(true)).then_some(Key::Iffcc(false))
    }

    pub fn kind(self) -> &'static str {
        "toggle"
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::Battery => "BATTERY",
            Key::Inverter => "INVERTER",
            Key::AcGenL => "AC GEN L",
            Key::AcGenR => "AC GEN R",
            Key::ApuGen => "APU GEN",
            Key::Apu => "APU START",
            Key::Cdu => "CDU",
            Key::Egi => "EGI",
            Key::Cicu => "CICU",
            Key::Jtrs => "JTRS",
            Key::Iffcc(_) => "IFFCC",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Key::Battery => "tip-a10-battery",
            Key::Inverter => "tip-a10-inverter",
            Key::AcGenL | Key::AcGenR => "tip-a10-ac-gen",
            Key::ApuGen => "tip-a10-apu-gen",
            Key::Apu => "tip-a10-apu",
            Key::Cdu => "tip-a10-cdu",
            Key::Egi => "tip-a10-egi",
            Key::Cicu => "tip-a10-cicu",
            Key::Jtrs => "tip-a10-jtrs",
            Key::Iffcc(_) => "tip-a10-iffcc",
        }
    }
}

/// The switches, the APU, the battery and the EGI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub battery: bool,
    /// At STBY (else OFF).
    pub inverter: bool,
    pub ac_gen: [bool; 2],
    pub apu_gen: bool,
    pub apu_on: bool,
    pub cdu: bool,
    pub egi: bool,
    pub cicu: bool,
    pub jtrs: bool,
    /// 0 OFF, 1 TEST, 2 ON.
    pub iffcc: u8,
    pub apu: Apu,
    /// Seconds the battery has left.
    pub battery_secs: f32,
    pub ins: Ins,
    /// Seconds each engine's generator has had its speed; the IFFCC and the CICU have been on
    /// with power.
    gen_secs: [f32; 2],
    iffcc_secs: f32,
    cicu_secs: f32,
}

impl Default for Start {
    fn default() -> Self {
        Self::warm()
    }
}

/// How the aircraft is, for the electrics: each engine's core speed (%) and its throttle at OFF.
#[derive(Debug, Clone, Copy, Default)]
pub struct Flying {
    pub rpm: [f32; 2],
    pub cut_off: [bool; 2],
}

impl Start {
    /// Running, as the ground crew hands it over: the generators on line, the APU off, the
    /// avionics on and the EGI navigating.
    pub fn warm() -> Self {
        Self {
            battery: true,
            inverter: true,
            ac_gen: [true; 2],
            apu_gen: false,
            apu_on: false,
            cdu: true,
            egi: true,
            cicu: true,
            jtrs: true,
            iffcc: 2,
            apu: Apu::default(),
            battery_secs: BATTERY_SECS,
            ins: Ins::aligned_with(ALIGN),
            gen_secs: [LONG_AGO; 2],
            iffcc_secs: LONG_AGO,
            cicu_secs: LONG_AGO,
        }
    }

    /// Everything off, the battery charged.
    pub fn cold() -> Self {
        Self {
            battery: false,
            inverter: false,
            ac_gen: [false; 2],
            cdu: false,
            egi: false,
            cicu: false,
            jtrs: false,
            iffcc: 0,
            ins: Ins::off_with(ALIGN),
            gen_secs: [0.0; 2],
            iffcc_secs: 0.0,
            cicu_secs: 0.0,
            ..Self::warm()
        }
    }

    /// Engine `i`'s generator is on line.
    pub fn generator(&self, i: usize) -> bool {
        self.ac_gen[i] && self.gen_secs[i] >= GEN_SECS
    }

    /// The APU's generator is on line.
    pub fn apu_power(&self) -> bool {
        self.apu_gen && self.apu.ready(&ApuSpec::A10)
    }

    /// The AC buses have power: a generator.
    pub fn ac(&self) -> bool {
        self.generator(0) || self.generator(1) || self.apu_power()
    }

    /// The DC buses have power: the AC's, or the battery's.
    pub fn dc(&self) -> bool {
        self.ac() || (self.battery && self.battery_secs > 0.0)
    }

    /// The IFFCC is up: the HUD and the weapons.
    pub fn iffcc_ready(&self) -> bool {
        self.iffcc == 2 && self.ac() && self.iffcc_secs >= IFFCC_SECS
    }

    pub fn press(&mut self, key: Key) {
        let flip = |b: &mut bool| *b = !*b;
        match key {
            Key::Battery => flip(&mut self.battery),
            Key::Inverter => flip(&mut self.inverter),
            Key::AcGenL => flip(&mut self.ac_gen[0]),
            Key::AcGenR => flip(&mut self.ac_gen[1]),
            Key::ApuGen => flip(&mut self.apu_gen),
            Key::Apu => flip(&mut self.apu_on),
            Key::Cdu => flip(&mut self.cdu),
            Key::Egi => flip(&mut self.egi),
            Key::Cicu => flip(&mut self.cicu),
            Key::Jtrs => flip(&mut self.jtrs),
            Key::Iffcc(true) => self.iffcc = (self.iffcc + 1).min(2),
            Key::Iffcc(false) => self.iffcc = self.iffcc.saturating_sub(1),
        }
    }

    /// A switch's position (forward first) and how many it has.
    pub fn position(&self, key: Key) -> Option<(u8, u8)> {
        let two = |on: bool| Some((!on as u8, 2));
        match key {
            Key::Battery => two(self.battery),
            Key::Inverter => two(self.inverter),
            Key::AcGenL => two(self.ac_gen[0]),
            Key::AcGenR => two(self.ac_gen[1]),
            Key::ApuGen => two(self.apu_gen),
            Key::Apu => two(self.apu_on),
            Key::Cdu => two(self.cdu),
            Key::Egi => two(self.egi),
            Key::Cicu => two(self.cicu),
            Key::Jtrs => two(self.jtrs),
            Key::Iffcc(true) => Some((2 - self.iffcc.min(2), 3)),
            Key::Iffcc(false) => None,
        }
    }

    /// `dt` seconds on. Returns what each engine gets for its start.
    pub fn tick(&mut self, dt: f32, f: Flying) -> [Supply; 2] {
        for i in 0..2 {
            self.gen_secs[i] = if f.rpm[i] >= GEN_RPM { self.gen_secs[i] + dt } else { 0.0 };
        }
        let dc = self.dc();
        self.apu.tick(dt, &ApuSpec::A10, self.apu_on, dc);
        if self.ac() {
            self.battery_secs = (self.battery_secs + CHARGE * dt).min(BATTERY_SECS);
        } else if self.battery {
            self.battery_secs = (self.battery_secs - dt).max(0.0);
        }
        let ac = self.ac();
        self.iffcc_secs = if self.iffcc == 2 && ac { self.iffcc_secs + dt } else { 0.0 };
        self.cicu_secs = if self.cicu && ac { self.cicu_secs + dt } else { 0.0 };
        // The APU's air turns an engine whose throttle is out of OFF.
        let air = self.apu.ready(&ApuSpec::A10);
        let ignition = self.dc();
        [0, 1]
            .map(|i| Supply { crank: if air && !f.cut_off[i] { CRANK_RPM } else { 0.0 }, ignition })
    }

    /// The EGI's mode: off without power, aligning, navigating once aligned.
    pub fn egi_knob(&self) -> InsKnob {
        if !(self.ac() && self.egi) {
            InsKnob::Off
        } else if self.ins.status <= 10 {
            InsKnob::Nav
        } else {
            InsKnob::Norm
        }
    }

    /// What the power feeds.
    pub fn bus(&self) -> crate::power_bus::Bus {
        use crate::power_bus::{Bus, Screens};
        let ac = self.ac();
        let screens = match (ac && self.cicu, self.cicu_secs >= MFCD_TEST_SECS) {
            (false, _) => Screens::Off,
            (true, false) => Screens::Test,
            (true, true) => Screens::On,
        };
        Bus {
            hud: if self.iffcc_ready() { 1.0 } else { 0.0 },
            screens,
            gauges: ac || (self.dc() && self.inverter),
            apu: Some((self.apu.rpm, self.apu.egt)),
            ..Bus::of(self.dc(), ac)
        }
    }

    /// What the avionics allow.
    pub fn gates(&self) -> crate::viper::power::Gates {
        let ac = self.ac();
        crate::viper::power::Gates {
            release: self.iffcc_ready() && self.cicu,
            radar: true,
            radalt: ac,
            tgp: ac && self.cicu,
            datalink: ac && self.cicu && self.jtrs,
        }
    }
}

/// The electrics of the flown A-10C: its engines' supply, its buses, its EGI, its checklist.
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
        (settings.aircraft == crate::aircraft::AircraftKind::A10, player.single_mut())
    else {
        *was = None;
        return;
    };
    let dt = time.delta_secs();
    let s = &mut cold.a10;
    let f = Flying {
        rpm: [0, 1].map(|i| a.engine_rpm(i, SPEC)),
        cut_off: [0, 1].map(|i| a.cores[i].is_some_and(|c| c.cut_off)),
    };
    let supply = s.tick(dt, f);
    for (core, supply) in a.cores.iter_mut().zip(supply) {
        if let Some(c) = core {
            c.supply = supply;
            c.starter = if supply.crank > 0.0 { s.apu.rpm / 100.0 } else { 0.0 };
        }
    }
    // The EGI: aligning standing still, its error growing in flight; the GPS from 1994 on.
    let year =
        mission.as_ref().map_or(1990, |m| crate::tacview::briefing_date(&m.0.briefing.date).0);
    let still = a.on_ground && a.ground_knots() < 1.0;
    let knob = s.egi_knob();
    s.ins.tick(dt, knob, still, s.egi && s.ac() && year >= 1994);
    if waypoints.nav_lost == s.ins.navigates() {
        waypoints.nav_lost = !s.ins.navigates();
    }
    let shift = (s.ins.error.x / crate::world::WU, s.ins.error.y / crate::world::WU);
    if waypoints.nav_error != shift {
        waypoints.nav_error = shift;
    }
    crate::power_bus::set(&mut bus, s.bus());
    crate::power_bus::set(&mut gates, s.gates());
    // A switch moved: its position on the HUD's message line.
    let now = *s;
    if let Some(p) = *was {
        for key in Key::ALL {
            if p.position(key) != now.position(key) {
                msg.show(position_name(key, &now));
            }
        }
    }
    *was = Some(now);
    list.drive(dt, &STEPS, &mut cold.a10, &mut a);
}

/// A switch and where it is, as engraved.
fn position_name(key: Key, s: &Start) -> String {
    let on = s.position(key).is_some_and(|p| p.0 == 0);
    let pos = match key {
        Key::Battery | Key::AcGenL | Key::AcGenR | Key::ApuGen => ["PWR", "OFF"],
        Key::Inverter => ["STBY", "OFF"],
        Key::Apu => ["START", "OFF"],
        Key::Iffcc(_) => {
            return format!("IFFCC {}", ["OFF", "TEST", "ON"][s.iffcc.min(2) as usize]);
        }
        _ => ["ON", "OFF"],
    };
    format!("{} {}", key.label(), pos[!on as usize])
}

/// The first of `keys` that is off.
fn first_off(s: &Start, keys: &[Key]) -> Option<Key> {
    keys.iter().copied().find(|&k| s.position(k).is_some_and(|p| p.0 != 0))
}

fn throttle_out(a: &Aircraft, i: usize) -> bool {
    a.cores[i].is_none_or(|c| !c.cut_off)
}

/// The cold start's checklist (Chuck's guide, part 4).
pub const STEPS: [Step<Start>; 15] = [
    Step {
        label: "chk-a10-battery",
        done: |s, _| s.battery,
        act: Some(|s, _| s.press(Key::Battery)),
    },
    Step {
        label: "chk-a10-inverter",
        done: |s, _| s.inverter,
        act: Some(|s, _| s.press(Key::Inverter)),
    },
    Step {
        label: "chk-a10-ac-gens",
        done: |s, _| first_off(s, &[Key::AcGenL, Key::AcGenR]).is_none(),
        act: Some(|s, _| {
            if let Some(k) = first_off(s, &[Key::AcGenL, Key::AcGenR]) {
                s.press(k);
            }
        }),
    },
    Step { label: "chk-a10-apu", done: |s, _| s.apu_on, act: Some(|s, _| s.press(Key::Apu)) },
    Step { label: "chk-a10-apu-ready", done: |s, _| s.apu.ready(&ApuSpec::A10), act: None },
    Step {
        label: "chk-a10-apu-gen",
        done: |s, _| s.apu_gen,
        act: Some(|s, _| s.press(Key::ApuGen)),
    },
    Step {
        label: "chk-a10-throttle-left",
        done: |_, a| throttle_out(a, 0),
        act: Some(|_, a| a.toggle_cut_off(&TF34, Some(0))),
    },
    Step { label: "chk-a10-idle-left", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-a10-throttle-right",
        done: |_, a| throttle_out(a, 1),
        act: Some(|_, a| a.toggle_cut_off(&TF34, Some(1))),
    },
    Step { label: "chk-a10-idle-right", done: |_, a| a.cores[1].is_none(), act: None },
    Step {
        label: "chk-a10-apu-off",
        done: |s, _| !s.apu_gen && !s.apu_on,
        act: Some(|s, _| s.press(if s.apu_gen { Key::ApuGen } else { Key::Apu })),
    },
    Step {
        label: "chk-a10-cdu-egi",
        done: |s, _| first_off(s, &[Key::Cdu, Key::Egi]).is_none(),
        act: Some(|s, _| {
            if let Some(k) = first_off(s, &[Key::Cdu, Key::Egi]) {
                s.press(k);
            }
        }),
    },
    Step {
        label: "chk-a10-cicu-jtrs",
        done: |s, _| first_off(s, &[Key::Cicu, Key::Jtrs]).is_none(),
        act: Some(|s, _| {
            if let Some(k) = first_off(s, &[Key::Cicu, Key::Jtrs]) {
                s.press(k);
            }
        }),
    },
    Step {
        label: "chk-a10-iffcc",
        done: |s, _| s.iffcc == 2,
        act: Some(|s, _| s.press(Key::Iffcc(true))),
    },
    Step { label: "chk-a10-egi-aligned", done: |s, _| s.ins.navigates(), act: None },
];

// --- the panels: their plates (mm from the top left, the top forward on the consoles) and
// where the switches stand on them.

const L: f32 = super::plates::LEGEND;

/// ELECTRICAL POWER: APU GEN, INVERTER, EMER FLOOD and BATTERY over the two AC GEN switches
/// (EMER FLOOD, not modelled, at (118, 40): `tools/models/build_cockpit_a10.py`).
pub const ELEC: Engraving = Engraving {
    size: (190.0, 120.0),
    texts: &[
        ((26.0, 15.0), "APU GEN", L),
        ((26.0, 26.0), "PWR", L),
        ((26.0, 54.0), "OFF\nRESET", L),
        ((72.0, 15.0), "INVERTER", L),
        ((72.0, 26.0), "STBY", L),
        ((72.0, 54.0), "OFF\nTEST", L),
        ((118.0, 15.0), "EMER\nFLOOD", L),
        ((118.0, 26.0), "ON", L),
        ((118.0, 54.0), "OFF", L),
        ((164.0, 15.0), "BATTERY", L),
        ((164.0, 26.0), "PWR", L),
        ((164.0, 54.0), "OFF", L),
        ((95.0, 70.0), "AC GEN", L),
        ((72.0, 79.0), "L  PWR", L),
        ((118.0, 79.0), "R  PWR", L),
        ((72.0, 104.0), "OFF RESET", L),
        ((118.0, 104.0), "OFF RESET", L),
        ((95.0, 115.0), "ELECTRICAL POWER", L),
    ],
    lines: &[((50.0, 70.0), (82.0, 70.0)), ((108.0, 70.0), (140.0, 70.0))],
};
pub const APU_GEN: (f32, f32) = (26.0, 40.0);
pub const INVERTER: (f32, f32) = (72.0, 40.0);
pub const BATTERY: (f32, f32) = (164.0, 40.0);
pub const AC_GEN: [(f32, f32); 2] = [(72.0, 92.0), (118.0, 92.0)];

/// ENGINE START: the engines' fuel flow switches (at 22 and 50) and operation switches (140 and
/// 168) either side of APU START, all 44 down (only APU START modelled as a control).
pub const ENG_START: Engraving = Engraving {
    size: (190.0, 100.0),
    texts: &[
        ((36.0, 11.0), "ENG FUEL FLOW", L),
        ((22.0, 21.0), "L", L),
        ((50.0, 21.0), "R", L),
        ((22.0, 29.0), "NORM", L),
        ((50.0, 29.0), "NORM", L),
        ((22.0, 60.0), "OVRD", L),
        ((50.0, 60.0), "OVRD", L),
        ((95.0, 11.0), "APU", L),
        ((95.0, 29.0), "START", L),
        ((95.0, 60.0), "OFF", L),
        ((154.0, 11.0), "ENG OPER", L),
        ((140.0, 21.0), "L", L),
        ((168.0, 21.0), "R", L),
        ((140.0, 29.0), "MOTOR", L),
        ((168.0, 29.0), "MOTOR", L),
        ((154.0, 44.0), "NORM", L),
        ((140.0, 60.0), "IGN", L),
        ((168.0, 60.0), "IGN", L),
        ((95.0, 86.0), "ENGINE START", 4.2),
    ],
    lines: &[],
};
pub const APU: (f32, f32) = (95.0, 44.0);

/// The auxiliary avionics panel: CDU and EGI power, the STEER PT and PAGE knobs (not modelled
/// as controls, at (22, 92) and (58, 92)).
pub const AAP: Engraving = Engraving {
    size: (80.0, 120.0),
    texts: &[
        ((22.0, 14.0), "CDU", L),
        ((58.0, 14.0), "EGI", L),
        ((22.0, 23.0), "ON", L),
        ((58.0, 23.0), "ON", L),
        ((22.0, 52.0), "OFF", L),
        ((58.0, 52.0), "OFF", L),
        ((22.0, 70.0), "STEER PT", L),
        ((58.0, 70.0), "PAGE", L),
    ],
    lines: &[],
};
pub const CDU: (f32, f32) = (22.0, 37.0);
pub const EGI: (f32, f32) = (58.0, 37.0);

/// The armament HUD control panel: three columns of switches in four rows (`ahcp_switch`).
pub const AHCP: Engraving = Engraving {
    size: (102.0, 168.0),
    texts: &[
        ((21.0, 9.0), "MASTER ARM", 2.9),
        ((21.0, 17.0), "ARM", L),
        ((21.0, 38.0), "SAFE", L),
        ((53.0, 9.0), "GUN/PAC", 2.9),
        ((53.0, 17.0), "ARM", L),
        ((53.0, 38.0), "SAFE", L),
        ((21.0, 49.0), "LASER", 2.9),
        ((21.0, 57.0), "ARM", L),
        ((21.0, 78.0), "SAFE", L),
        ((53.0, 49.0), "TGP", 2.9),
        ((53.0, 57.0), "ON", L),
        ((53.0, 78.0), "OFF", L),
        ((21.0, 89.0), "ALT SCE", 2.9),
        ((21.0, 97.0), "BARO", L),
        ((21.0, 118.0), "RADAR", L),
        ((53.0, 89.0), "HUD", 2.9),
        ((53.0, 97.0), "NORM", L),
        ((53.0, 118.0), "STBY", L),
        ((85.0, 89.0), "HUD", 2.9),
        ((85.0, 97.0), "DAY", L),
        ((85.0, 118.0), "NIGHT", L),
        ((21.0, 129.0), "CICU", 2.9),
        ((21.0, 137.0), "ON", L),
        ((21.0, 158.0), "OFF", L),
        ((53.0, 129.0), "JTRS", 2.9),
        ((53.0, 137.0), "ON", L),
        ((53.0, 158.0), "OFF", L),
        ((85.0, 129.0), "IFFCC", 2.9),
        ((85.0, 137.0), "ON", L),
        ((85.0, 158.0), "OFF", L),
        ((94.5, 146.0), "TEST", 2.4),
    ],
    lines: &[],
};

/// The AHCP switch in `row` and `col` (its middle on the plate).
pub const fn ahcp_switch(row: usize, col: usize) -> (f32, f32) {
    (21.0 + 32.0 * col as f32, 26.0 + 40.0 * row as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::checklist;

    /// Ticks the electrics and the engines `dt` on the ground (the EGI standing still, no GPS).
    fn tick(s: &mut Start, a: &mut Aircraft, dt: f32) {
        let f = Flying {
            rpm: [0, 1].map(|i| a.engine_rpm(i, SPEC)),
            cut_off: [0, 1].map(|i| a.cores[i].is_some_and(|c| c.cut_off)),
        };
        let supply = s.tick(dt, f);
        for (core, supply) in a.cores.iter_mut().zip(supply) {
            if let Some(c) = core {
                c.supply = supply;
                if c.step(dt, &TF34, 0.0, true) {
                    *core = None;
                }
            }
        }
        let knob = s.egi_knob();
        s.ins.tick(dt, knob, true, false);
    }

    fn cold_jet() -> (Start, Aircraft) {
        let mut a = Aircraft::new_on_runway(10_000.0);
        a.cores = [Some(crate::flight::start::Core::cold()); 2];
        (Start::cold(), a)
    }

    /// The whole start by the checklist: each engine at idle within a minute of its throttle,
    /// its ITT under 900; the APU off at the end; the EGI navigating about four minutes after
    /// it went on; the HUD, the MFCDs and the weapons up.
    #[test]
    fn cold_start_by_the_checklist() {
        let (mut s, mut a) = cold_jet();
        let mut hottest = 0.0f32;
        let total = checklist::run(&STEPS, &mut s, &mut a, 900.0, |s, a, dt| {
            tick(s, a, dt);
            hottest = hottest.max(a.cores.iter().flatten().map(|c| c.temp).fold(0.0, f32::max));
        })
        .expect("the checklist done");
        assert!((260.0..420.0).contains(&total), "done after {total} s");
        assert!((650.0..900.0).contains(&hottest), "ITT peak {hottest}");
        assert!(a.engine_running() && !s.apu_on && !s.apu_gen);
        assert!(s.generator(0) && s.generator(1) && s.ac() && s.ins.navigates());
        let bus = s.bus();
        assert!(bus.hud == 1.0 && bus.screens == crate::power_bus::Screens::On);
        assert!(s.gates().release && s.gates().datalink);
    }

    /// Without the APU's air a throttle at IDLE turns nothing; the APU needs the battery to
    /// start; the battery runs flat on its own.
    #[test]
    fn no_air_no_start() {
        let (mut s, mut a) = cold_jet();
        a.toggle_cut_off(&TF34, Some(0));
        s.press(Key::Battery);
        for _ in 0..600 {
            tick(&mut s, &mut a, 0.1);
        }
        assert!(a.cores[0].is_some_and(|c| c.rpm == 0.0 && !c.lit));
        let (mut s, mut a) = cold_jet();
        s.press(Key::Apu);
        for _ in 0..300 {
            tick(&mut s, &mut a, 0.1);
        }
        assert!(!s.apu.lit, "no battery, no APU");
        s.press(Key::Battery);
        for _ in 0..(BATTERY_SECS as usize * 10 + 10) {
            tick(&mut s, &mut a, 0.1);
        }
        // (The APU runs by itself once going; the battery still drains without its generator.)
        assert!(s.apu.ready(&ApuSpec::A10) && s.battery_secs == 0.0 && !s.dc());
    }

    /// Engine generators on line only with their switches; the IFFCC goes through TEST to ON
    /// and back.
    #[test]
    fn generators_and_iffcc() {
        let mut s = Start::warm();
        s.tick(0.1, Flying { rpm: [60.0, 60.0], cut_off: [false; 2] });
        assert!(s.ac());
        s.press(Key::AcGenL);
        s.press(Key::AcGenR);
        s.tick(0.1, Flying { rpm: [60.0, 60.0], cut_off: [false; 2] });
        assert!(!s.ac());
        let mut s = Start::cold();
        assert_eq!(s.position(Key::Iffcc(true)), Some((2, 3)));
        s.press(Key::Iffcc(true));
        assert_eq!(s.iffcc, 1);
        s.press(Key::Iffcc(true));
        s.press(Key::Iffcc(true));
        assert_eq!((s.iffcc, s.position(Key::Iffcc(true))), (2, Some((0, 3))));
        s.press(Key::Iffcc(false));
        assert_eq!(s.iffcc, 1);
        for k in Key::ALL.into_iter().chain([Key::Iffcc(false)]) {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
        }
    }
}
