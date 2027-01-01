//! Loadout editor (otherwise the mission generator picks the stores): the stores on each
//! hardpoint, the F-117A's bays (two real ones, two more inside the wings on the Retro
//! F-117), the F-16's nine pylon stations, the A-10's eleven, the AH-1Z's six or the OH-58D's
//! two.

use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};
use stealth_mission::{Mission, Plane};

use crate::aircraft::AircraftKind;
use crate::layout::{Split, screen_window};
use crate::menu::{AMBER, BRIGHT, DIM, GREEN, MenuState, big_button, facts, icon, section};
use stealth_i18n::{t, t_lines};

/// The weapons (index = weapon type): name (the real one, in every language), the message of
/// what it is for.
pub const WEAPONS: [(&str, &str); 47] = [
    ("AIM-9M Sidewinder", "weapon-role-0"),
    ("AIM-120A AMRAAM", "weapon-role-1"),
    ("AGM-88A HARM", "weapon-role-2"),
    ("Penguin 3 ASM", "weapon-role-3"),
    ("AGM-84A Harpoon", "weapon-role-4"),
    ("AGM-65 Maverick", "weapon-role-5"),
    ("GBU-12 Paveway", "weapon-role-6"),
    ("Mk 20 Rockeye", "weapon-role-7"),
    ("Durandal", "weapon-role-8"),
    ("Mk 82 LDGP", "weapon-role-9"),
    ("Mk 82 Snakeye", "weapon-role-10"),
    ("Mk 20 Rockeye II", "weapon-role-11"),
    ("Mk 122 Fireye", "weapon-role-12"),
    ("CBU-72 FAE", "weapon-role-13"),
    ("Mk 35 incendiary", "weapon-role-14"),
    ("ISCB-1 mines", "weapon-role-15"),
    ("IR/optical camera", "weapon-role-16"),
    ("1900 lb fuel tank", "weapon-role-17"),
    ("Special cargo", "weapon-role-18"),
    ("20 mm cannon", "weapon-role-19"),
    ("AGM-114 Hellfire", "weapon-role-20"),
    ("FIM-92 Stinger", "weapon-role-21"),
    ("M3P .50 cal gun pod", "weapon-role-22"),
    ("CBU-105 SFW", "weapon-role-23"),
    ("Mk 54 lightweight torpedo", "weapon-role-24"),
    ("AGM-84H SLAM-ER", "weapon-role-25"),
    ("AGM-154C JSOW", "weapon-role-26"),
    ("ADM-160 MALD", "weapon-role-27"),
    ("Paratroopers", "weapon-role-28"),
    ("AN/ALQ-99 jammer pod", "weapon-role-29"),
    ("JP233", "weapon-role-30"),
    ("Hydra 70 rockets", "weapon-role-31"),
    ("APKWS laser-guided rockets", "weapon-role-32"),
    ("Mk 83 LDGP", "weapon-role-33"),
    ("Mk 84 LDGP", "weapon-role-34"),
    ("AGM-45 Shrike", "weapon-role-35"),
    ("Zuni rockets", "weapon-role-36"),
    ("AGM-122 Sidearm", "weapon-role-37"),
    ("AIM-54C Phoenix", "weapon-role-38"),
    ("AIM-7M Sparrow", "weapon-role-39"),
    ("AIM-174B", "weapon-role-40"),
    ("ALARM", "weapon-role-41"),
    ("MICA IR", "weapon-role-42"),
    ("MICA EM", "weapon-role-43"),
    ("AASM Hammer", "weapon-role-44"),
    ("Meteor", "weapon-role-45"),
    ("ASRAAM", "weapon-role-46"),
];
/// The F-117 uses its recon store as a bay-mounted SIGINT pod; other aircraft retain
/// their optical camera equipment.
fn weapon_info(aircraft: AircraftKind, w: usize) -> (&'static str, &'static str) {
    crate::f117::weapon_info(aircraft, w).unwrap_or(WEAPONS[w])
}

fn aircraft_employment(aircraft: AircraftKind, w: usize) -> &'static [&'static str] {
    crate::f117::employment(aircraft, w).unwrap_or_else(|| employment(w))
}

/// How each weapon is used (index = weapon type; message ids, "" for nothing to say), shown
/// under its role; ranges in the HUD's km.
/// Missiles: the longest range is the LOCK oval's (the lock range of assets/sim/units.ron,
/// 7/8 of it against the ground, the Hellfire the pod's 8 km), the shortest the launch zone's
/// (dlz.rs) from the given heights, level at 450 kt, with either guidance. Guided bombs (the
/// sim's Rockeye II and CBU-72 too) are in range below 2.5 times the height (targeting.rs, the
/// height compressed above 8,192 ft). The other bombs fall ballistically (ballistics.rs) from
/// a level release at 500 kt.
/// The window's size, frame included.
pub(crate) const LOADOUT_SIZE: egui::Vec2 = egui::vec2(1132.0, 792.0);

const EMPLOYMENT: [&str; 47] = [
    "employment-0",
    "employment-1",
    "employment-2",
    "employment-3",
    "employment-4",
    "employment-5",
    "employment-6",
    MEDIUM_RETARDED,
    "employment-8",
    "employment-9",
    LOW_RETARDED,
    GUIDED_CLUSTER,
    "employment-12",
    GUIDED_CLUSTER,
    MEDIUM_RETARDED,
    LOW_RETARDED,
    "employment-16",
    "",
    "employment-18",
    "",
    "employment-20",
    "employment-21",
    "employment-22",
    "employment-23",
    "employment-24",
    "employment-25",
    "employment-26",
    "employment-27",
    "employment-28",
    "employment-29",
    "employment-30",
    "employment-31",
    "employment-32",
    FREE_FALL,
    FREE_FALL,
    "employment-35",
    "employment-36",
    "employment-37",
    "employment-38",
    "employment-39",
    "employment-40",
    "employment-41",
    "employment-42",
    "employment-43",
    "employment-44",
    "employment-45",
    "employment-46",
];
const GUIDED_CLUSTER: &str = "employment-guided-cluster";
const MEDIUM_RETARDED: &str = "employment-medium-retarded";
const LOW_RETARDED: &str = "employment-low-retarded";
/// The Mk 83 and the Mk 84 fall as the Mk 82 does.
const FREE_FALL: &str = "employment-9";

/// How weapon `w` is used, in the player's language.
fn employment(w: usize) -> &'static [&'static str] {
    match EMPLOYMENT.get(w) {
        Some(&id) if !id.is_empty() => t_lines!(id),
        _ => &[],
    }
}

/// Weapon types kept out of the real F-117A's bays (the Retro F-117 carries them).
pub(crate) const AIR_TO_AIR: [u8; 10] =
    [0, 1, STINGER, PHOENIX, SPARROW, AIM174, MICA_IR, MICA_EM, METEOR, ASRAAM];
/// Rounds of each weapon a bay holds.
const BAY_QTY: [u8; 47] = [
    4, 3, 1, 2, 1, 2, 2, 2, 2, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 1, 4, 6, 1, 2, 1, 1, 1, 1, 1, 1, 1, 7,
    7, 2, 1, 1, 4, 2, 1, 2, 1, 1, 2, 2, 1, 2, 2,
];
/// Rounds on a pylon (with a triple ejector rack for the 500 lb bombs, a four-rail launcher for
/// the Hellfires, a twin launcher for the Stingers, a 7-tube pod of 70 mm rockets, a 4-tube pod
/// of Zunis; the 1,000 and 2,000 lb bombs one to a pylon).
const PYLON_QTY: [u8; 47] = [
    1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 3, 2, 2, 1, 2, 1, 1, 1, 1, 1, 4, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 7,
    7, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 3, 1, 1,
];
/// The Hellfire's, the Stinger's, the machine gun pod's and the CBU-105's weapon types.
pub const HELLFIRE: u8 = 20;
pub const STINGER: u8 = 21;
pub const GUN_POD: u8 = 22;
pub const CBU105: u8 = 23;
/// The Mk 54 torpedo's weapon type (the MH-60R's).
pub const MK54: u8 = 24;
/// The SLAM-ER's weapon type (the F/A-18E's, `stealth_sim::slam`).
pub const SLAMER: u8 = 25;
/// The JSOW's and the MALD's weapon types (`stealth_sim::standoff`).
pub const JSOW: u8 = 26;
pub const MALD: u8 = 27;
/// The paratroopers' weapon type: a stick a round (`stealth_sim::paradrop`).
pub const PARA: u8 = 28;
/// The EA-18G's ALQ-99 jammer pod's weapon type (`stealth_sim::jamming`).
pub const ALQ99: u8 = 29;
/// The Tornado's JP233 dispenser's weapon type (`stealth_sim::jp233`).
pub const JP233: u8 = 30;
/// The 70 mm rocket pods' weapon types: unguided Hydra 70, laser-guided APKWS
/// (`stealth_sim::rockets`); a round is a rocket.
pub const HYDRA: u8 = 31;
pub const APKWS: u8 = 32;
/// The 1,000 lb Mk 83's and the 2,000 lb Mk 84's weapon types: they fall like the Mk 82.
pub const MK83: u8 = 33;
pub const MK84: u8 = 34;
/// The AGM-45 Shrike's weapon type: an early anti-radiation missile, flown like the HARM.
pub const SHRIKE: u8 = 35;
/// The 5 in Zuni rockets' weapon type, four to a LAU-10 pod (`stealth_sim::rockets`).
pub const ZUNI: u8 = 36;
/// The AGM-122 Sidearm's weapon type: the helicopters' and the Harrier's anti-radiation
/// missile, a Sidewinder with a radar seeker, one to a rail (`stealth_sim::SIDEARM_WEAPON`).
pub const SIDEARM: u8 = 37;
/// The F-14's AIM-54C Phoenix and AIM-7M Sparrow (`stealth_sim::PHOENIX_WEAPON`,
/// `SPARROW_WEAPON`): radar guided, one to a station.
pub const PHOENIX: u8 = 38;
pub const SPARROW: u8 = 39;
/// The F/A-18E's AIM-174B (`stealth_sim::AIM174_WEAPON`): very long range, one to a pylon.
pub const AIM174: u8 = 40;
/// The Tornado's ALARM (`stealth_sim::ALARM_WEAPON`): an anti-radiation missile with a loiter
/// mode under a parachute (`stealth_sim::alarm`), one to a pylon.
pub const ALARM: u8 = 41;
/// The Rafale's MICA IR and MICA EM (`stealth_sim::MICA_IR_WEAPON`, `MICA_EM_WEAPON`), one to a
/// pylon or rail.
pub const MICA_IR: u8 = 42;
pub const MICA_EM: u8 = 43;
/// The Rafale's AASM Hammer (`stealth_sim::HAMMER_WEAPON`): three to a pylon on its triple
/// rack, as the Rafale carries them.
pub const HAMMER: u8 = 44;
/// The Typhoon's Meteor and ASRAAM (`stealth_sim::METEOR_WEAPON`, `ASRAAM_WEAPON`), one to a
/// pylon, rail or fuselage station.
pub const METEOR: u8 = 45;
pub const ASRAAM: u8 = 46;

/// A rocket pod: hung as one pod, its rounds the rockets in it.
#[cfg(test)]
pub fn rocket_pod(w: u8) -> bool {
    matches!(w, HYDRA | APKWS | ZUNI)
}

/// A bay or a pylon.
pub struct Hardpoint {
    /// Message id of its name.
    pub name: &'static str,
    /// Short label on the drawing.
    pub label: &'static str,
    /// Position seen from above: metres right of the centreline, metres aft of the nose.
    pub pos: (f32, f32),
    pub bay: bool,
    /// Not on the real aircraft.
    pub fantasy: bool,
    /// The same station on the other side.
    pub mirror: Option<usize>,
    pub loads: &'static [u8],
    /// Rounds of a weapon here other than a bay's or a pylon's usual (weapon, rounds).
    pub qty: &'static [(u8, u8)],
    /// Stations whose stores would hit this one's: loading one empties the other.
    pub excludes: &'static [usize],
    /// Stations a weapon here takes too (weapon, station): its long store reaches them, so
    /// loading it empties them and loading them empties it (the Tornado's JP233).
    pub takes: &'static [(u8, usize)],
}

impl Hardpoint {
    const fn excluding(self, excludes: &'static [usize]) -> Self {
        Hardpoint { excludes, ..self }
    }

    const fn carrying(self, qty: &'static [(u8, u8)]) -> Self {
        Hardpoint { qty, ..self }
    }

    const fn taking(self, takes: &'static [(u8, usize)]) -> Self {
        Hardpoint { takes, ..self }
    }

    /// The stations store `w` here takes besides its own.
    pub fn taken_by(&self, w: u8) -> impl Iterator<Item = usize> + '_ {
        self.takes.iter().filter(move |t| t.0 == w).map(|t| t.1)
    }

    pub fn rounds(&self, w: u8) -> u8 {
        if let Some(&(_, n)) = self.qty.iter().find(|q| q.0 == w) {
            return n;
        }
        let t = if self.bay { &BAY_QTY } else { &PYLON_QTY };
        t.get(w as usize).copied().unwrap_or(0)
    }
}

pub struct Layout {
    /// The exterior model's outline seen from above (metres: x right of the centreline, y aft
    /// of the nose).
    pub outline: &'static [(f32, f32)],
    pub half_span: f32,
    pub length: f32,
    pub hardpoints: &'static [Hardpoint],
}

const ALL: [u8; 20] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, CBU105];
const NO_AIR_TO_AIR: [u8; 18] =
    [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, CBU105];

// tools/models/planform.py
/// aircraft_024 (tools/models/f117.py) seen from above: half span 6.62 m, length 20.38 m.
const F117_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (6.62, 15.98),
    (6.62, 16.92),
    (5.96, 17.64),
    (2.78, 13.94),
    (2.56, 13.92),
    (2.34, 14.82),
    (1.00, 16.32),
    (1.02, 16.60),
    (1.62, 18.60),
    (1.68, 19.44),
    (1.62, 20.38),
    (0.20, 17.86),
    (0.12, 17.46),
    (0.00, 17.44),
    (-0.12, 17.46),
    (-0.20, 17.86),
    (-1.62, 20.38),
    (-1.68, 19.44),
    (-1.62, 18.60),
    (-1.02, 16.60),
    (-1.00, 16.32),
    (-2.34, 14.82),
    (-2.56, 13.92),
    (-2.78, 13.94),
    (-5.96, 17.64),
    (-6.62, 16.92),
    (-6.62, 15.98),
];
/// aircraft_048 (tools/models/kiowa.py) seen from above, without its rotors and pylons: half span
/// (the skids) 1.18 m, length 10.32 m.
const OH58_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.00, 0.18),
    (0.16, 0.20),
    (0.42, 0.38),
    (0.66, 0.72),
    (0.72, 1.02),
    (0.70, 1.96),
    (1.12, 1.96),
    (1.12, 1.26),
    (1.18, 1.26),
    (1.18, 3.86),
    (1.12, 3.86),
    (1.10, 3.50),
    (0.68, 3.52),
    (0.22, 5.68),
    (0.18, 7.02),
    (0.92, 7.04),
    (0.92, 7.52),
    (0.16, 7.50),
    (0.10, 9.32),
    (0.04, 9.34),
    (0.00, 10.32),
    (-0.04, 9.34),
    (-0.10, 9.32),
    (-0.16, 7.50),
    (-0.92, 7.52),
    (-0.92, 7.04),
    (-0.18, 7.02),
    (-0.22, 5.68),
    (-0.68, 3.52),
    (-1.10, 3.50),
    (-1.12, 3.86),
    (-1.18, 3.86),
    (-1.18, 1.26),
    (-1.12, 1.26),
    (-1.12, 1.96),
    (-0.70, 1.96),
    (-0.72, 1.02),
    (-0.66, 0.72),
    (-0.42, 0.38),
    (-0.16, 0.20),
    (0.00, 0.18),
];
/// aircraft_046 (tools/models/comanche.py) seen from above, without its rotors, the bay doors shut:
/// half span (the tail's end plates) 1.58 m, length 13.44 m.
const RAH66_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.32, 0.08),
    (0.56, 0.44),
    (0.56, 0.96),
    (0.86, 2.36),
    (0.96, 3.30),
    (1.16, 3.34),
    (1.16, 3.84),
    (1.08, 3.86),
    (1.10, 6.74),
    (1.00, 7.88),
    (0.70, 8.60),
    (0.44, 10.98),
    (0.26, 11.06),
    (0.26, 12.12),
    (1.44, 12.10),
    (1.58, 12.16),
    (1.58, 12.78),
    (1.30, 13.28),
    (1.24, 13.10),
    (0.06, 13.16),
    (0.00, 13.44),
    (-0.06, 13.16),
    (-1.24, 13.10),
    (-1.30, 13.28),
    (-1.58, 12.78),
    (-1.58, 12.16),
    (-1.44, 12.10),
    (-0.26, 12.12),
    (-0.26, 11.06),
    (-0.44, 10.98),
    (-0.70, 8.60),
    (-1.00, 7.88),
    (-1.10, 6.74),
    (-1.08, 3.86),
    (-1.16, 3.84),
    (-1.16, 3.34),
    (-0.96, 3.30),
    (-0.86, 2.36),
    (-0.56, 0.96),
    (-0.56, 0.44),
    (-0.32, 0.08),
];
/// aircraft_043 (tools/models/ah1z.py) seen from above, without its rotors: half span (the
/// wingtip rails) 2.32 m, length 15.16 m.
const AH1Z_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.18, 0.02),
    (0.30, 0.20),
    (0.24, 0.56),
    (0.34, 0.66),
    (0.44, 1.12),
    (0.50, 4.10),
    (1.10, 4.10),
    (1.10, 2.70),
    (1.16, 2.68),
    (1.18, 5.04),
    (2.24, 5.14),
    (2.30, 4.80),
    (2.32, 5.20),
    (2.30, 6.44),
    (2.24, 6.36),
    (1.18, 6.44),
    (1.18, 7.74),
    (0.98, 7.76),
    (1.14, 8.62),
    (0.88, 8.80),
    (0.72, 8.82),
    (0.56, 8.48),
    (0.36, 8.48),
    (0.28, 8.72),
    (0.16, 11.84),
    (1.58, 12.00),
    (1.60, 12.78),
    (0.14, 12.76),
    (0.12, 14.02),
    (0.00, 15.16),
    (-0.12, 14.02),
    (-0.14, 12.76),
    (-1.60, 12.78),
    (-1.58, 12.00),
    (-0.16, 11.84),
    (-0.28, 8.72),
    (-0.36, 8.48),
    (-0.56, 8.48),
    (-0.72, 8.82),
    (-0.88, 8.80),
    (-1.14, 8.62),
    (-0.98, 7.76),
    (-1.18, 7.74),
    (-1.18, 6.44),
    (-2.24, 6.36),
    (-2.30, 6.44),
    (-2.32, 5.20),
    (-2.30, 4.80),
    (-2.24, 5.14),
    (-1.18, 5.04),
    (-1.16, 2.68),
    (-1.10, 2.70),
    (-1.10, 4.10),
    (-0.50, 4.10),
    (-0.44, 1.12),
    (-0.34, 0.66),
    (-0.24, 0.56),
    (-0.30, 0.20),
    (-0.18, 0.02),
];
/// aircraft_049 (tools/models/chinook.py) seen from above, without its rotors: half span (the
/// aircraft_030 seen from above: half span 33.98 m, length 75.36 m.
const C5_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.54, 0.14),
    (1.24, 0.74),
    (2.20, 2.40),
    (3.16, 5.38),
    (3.36, 6.40),
    (3.56, 8.50),
    (3.56, 21.36),
    (3.80, 22.56),
    (10.96, 26.24),
    (11.18, 26.24),
    (11.16, 25.34),
    (10.86, 25.28),
    (10.68, 24.08),
    (10.70, 22.62),
    (10.84, 22.40),
    (11.84, 22.40),
    (11.90, 22.32),
    (12.04, 22.40),
    (13.04, 22.40),
    (13.18, 22.62),
    (13.20, 24.08),
    (13.02, 25.28),
    (12.72, 25.34),
    (12.62, 27.08),
    (17.72, 29.70),
    (17.94, 29.68),
    (17.94, 29.38),
    (17.90, 28.98),
    (17.66, 28.96),
    (17.60, 28.88),
    (17.42, 27.66),
    (17.44, 26.30),
    (17.50, 26.18),
    (17.58, 26.06),
    (18.60, 26.04),
    (18.66, 25.98),
    (18.78, 26.04),
    (19.80, 26.06),
    (19.94, 26.30),
    (19.96, 27.66),
    (19.76, 28.94),
    (19.48, 28.98),
    (19.38, 30.54),
    (31.78, 36.90),
    (32.90, 37.96),
    (33.50, 38.90),
    (33.98, 40.42),
    (33.96, 42.58),
    (24.60, 40.16),
    (24.58, 38.38),
    (22.38, 37.78),
    (22.16, 37.78),
    (22.14, 40.48),
    (22.02, 41.88),
    (21.88, 42.24),
    (21.78, 41.88),
    (21.66, 40.48),
    (21.66, 37.58),
    (19.52, 37.00),
    (19.26, 37.02),
    (19.24, 39.84),
    (19.14, 41.08),
    (19.00, 41.48),
    (18.88, 41.08),
    (18.78, 39.84),
    (18.78, 36.82),
    (16.42, 36.16),
    (16.02, 36.12),
    (16.00, 38.86),
    (15.88, 40.26),
    (15.74, 40.62),
    (15.64, 40.26),
    (15.52, 38.86),
    (15.54, 35.94),
    (12.80, 35.18),
    (12.42, 35.14),
    (12.38, 38.04),
    (12.28, 39.28),
    (12.14, 39.68),
    (12.02, 39.28),
    (11.92, 38.04),
    (11.92, 34.96),
    (8.74, 34.08),
    (8.44, 34.06),
    (8.42, 36.86),
    (8.30, 38.28),
    (8.16, 38.64),
    (8.06, 38.28),
    (7.94, 36.86),
    (7.96, 33.90),
    (4.76, 33.00),
    (4.32, 32.98),
    (4.32, 33.70),
    (4.48, 33.72),
    (4.48, 34.08),
    (4.60, 34.10),
    (4.60, 35.12),
    (4.48, 35.14),
    (4.48, 35.88),
    (4.60, 35.90),
    (4.60, 36.34),
    (5.08, 36.36),
    (5.10, 35.90),
    (5.50, 35.90),
    (5.50, 36.92),
    (5.10, 36.92),
    (5.08, 36.46),
    (4.62, 36.46),
    (4.60, 36.92),
    (4.48, 36.94),
    (4.48, 37.30),
    (4.32, 37.32),
    (4.32, 39.32),
    (4.20, 40.58),
    (3.86, 42.22),
    (3.56, 42.90),
    (3.56, 53.64),
    (3.50, 55.30),
    (3.22, 58.26),
    (2.42, 62.72),
    (1.62, 66.60),
    (9.50, 70.90),
    (10.38, 71.94),
    (10.38, 73.74),
    (9.48, 73.90),
    (0.70, 72.46),
    (0.46, 74.24),
    (0.00, 75.36),
    (-0.46, 74.24),
    (-0.70, 72.46),
    (-9.48, 73.90),
    (-10.38, 73.74),
    (-10.38, 71.94),
    (-9.50, 70.90),
    (-1.62, 66.60),
    (-2.42, 62.72),
    (-3.22, 58.26),
    (-3.50, 55.30),
    (-3.56, 53.64),
    (-3.56, 42.90),
    (-3.86, 42.22),
    (-4.20, 40.58),
    (-4.32, 39.32),
    (-4.32, 37.32),
    (-4.48, 37.30),
    (-4.48, 36.94),
    (-4.60, 36.92),
    (-4.62, 36.46),
    (-5.08, 36.46),
    (-5.10, 36.92),
    (-5.50, 36.92),
    (-5.50, 35.90),
    (-5.10, 35.90),
    (-5.08, 36.36),
    (-4.60, 36.34),
    (-4.60, 35.90),
    (-4.48, 35.88),
    (-4.48, 35.14),
    (-4.60, 35.12),
    (-4.60, 34.10),
    (-4.48, 34.08),
    (-4.48, 33.72),
    (-4.32, 33.70),
    (-4.32, 32.98),
    (-4.76, 33.00),
    (-7.96, 33.90),
    (-7.94, 36.86),
    (-8.06, 38.28),
    (-8.16, 38.64),
    (-8.30, 38.28),
    (-8.42, 36.86),
    (-8.44, 34.06),
    (-8.74, 34.08),
    (-11.92, 34.96),
    (-11.92, 38.04),
    (-12.02, 39.28),
    (-12.14, 39.68),
    (-12.28, 39.28),
    (-12.38, 38.04),
    (-12.42, 35.14),
    (-12.80, 35.18),
    (-15.54, 35.94),
    (-15.52, 38.86),
    (-15.64, 40.26),
    (-15.74, 40.62),
    (-15.88, 40.26),
    (-16.00, 38.86),
    (-16.02, 36.12),
    (-16.42, 36.16),
    (-18.78, 36.82),
    (-18.78, 39.84),
    (-18.88, 41.08),
    (-19.00, 41.48),
    (-19.14, 41.08),
    (-19.24, 39.84),
    (-19.26, 37.02),
    (-19.52, 37.00),
    (-21.66, 37.58),
    (-21.66, 40.48),
    (-21.78, 41.88),
    (-21.88, 42.24),
    (-22.02, 41.88),
    (-22.14, 40.48),
    (-22.16, 37.78),
    (-22.38, 37.78),
    (-24.58, 38.38),
    (-24.60, 40.16),
    (-33.96, 42.58),
    (-33.98, 40.42),
    (-33.50, 38.90),
    (-32.90, 37.96),
    (-31.78, 36.90),
    (-19.38, 30.54),
    (-19.48, 28.98),
    (-19.76, 28.94),
    (-19.96, 27.66),
    (-19.94, 26.30),
    (-19.80, 26.06),
    (-18.78, 26.04),
    (-18.66, 25.98),
    (-18.60, 26.04),
    (-17.58, 26.06),
    (-17.50, 26.18),
    (-17.44, 26.30),
    (-17.42, 27.66),
    (-17.60, 28.88),
    (-17.66, 28.96),
    (-17.90, 28.98),
    (-17.94, 29.38),
    (-17.94, 29.68),
    (-17.72, 29.70),
    (-12.62, 27.08),
    (-12.72, 25.34),
    (-13.02, 25.28),
    (-13.20, 24.08),
    (-13.18, 22.62),
    (-13.04, 22.40),
    (-12.04, 22.40),
    (-11.90, 22.32),
    (-11.84, 22.40),
    (-10.84, 22.40),
    (-10.70, 22.62),
    (-10.68, 24.08),
    (-10.86, 25.28),
    (-11.16, 25.34),
    (-11.18, 26.24),
    (-10.96, 26.24),
    (-3.80, 22.56),
    (-3.56, 21.36),
    (-3.56, 8.50),
    (-3.36, 6.40),
    (-3.16, 5.38),
    (-2.20, 2.40),
    (-1.24, 0.74),
    (-0.54, 0.14),
];
/// The AC-130 from above (tools/models/planform.py).
const C130_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.32, 0.10),
    (0.56, 0.40),
    (0.78, 1.40),
    (1.46, 2.96),
    (1.98, 4.42),
    (2.12, 5.90),
    (2.12, 8.56),
    (2.34, 8.76),
    (2.54, 9.32),
    (2.64, 10.16),
    (2.66, 11.70),
    (4.72, 11.68),
    (4.74, 9.74),
    (4.82, 9.22),
    (5.66, 9.22),
    (5.74, 9.74),
    (5.78, 11.70),
    (9.44, 11.70),
    (9.56, 9.24),
    (10.40, 9.22),
    (10.50, 9.98),
    (10.54, 11.70),
    (19.92, 11.70),
    (20.16, 11.94),
    (20.28, 12.46),
    (20.28, 13.92),
    (20.16, 14.28),
    (19.92, 14.48),
    (10.34, 15.62),
    (10.18, 15.68),
    (10.10, 16.00),
    (9.88, 16.00),
    (9.78, 15.72),
    (9.50, 15.72),
    (5.82, 16.18),
    (2.60, 16.18),
    (2.36, 17.12),
    (2.12, 17.58),
    (2.00, 21.80),
    (1.68, 24.46),
    (7.72, 25.70),
    (7.94, 25.96),
    (8.06, 26.40),
    (8.06, 27.80),
    (7.94, 28.24),
    (7.74, 28.40),
    (0.62, 28.40),
    (0.32, 29.28),
    (0.00, 29.90),
    (-0.32, 29.28),
    (-0.62, 28.40),
    (-7.74, 28.40),
    (-7.94, 28.24),
    (-8.06, 27.80),
    (-8.06, 26.40),
    (-7.94, 25.96),
    (-7.72, 25.70),
    (-1.68, 24.46),
    (-2.00, 21.80),
    (-2.12, 17.58),
    (-2.36, 17.12),
    (-2.60, 16.18),
    (-5.82, 16.18),
    (-9.50, 15.72),
    (-9.78, 15.72),
    (-9.88, 16.00),
    (-10.10, 16.00),
    (-10.18, 15.68),
    (-10.34, 15.62),
    (-19.92, 14.48),
    (-20.16, 14.28),
    (-20.28, 13.92),
    (-20.28, 12.46),
    (-20.16, 11.94),
    (-19.92, 11.70),
    (-10.54, 11.70),
    (-10.50, 9.98),
    (-10.40, 9.22),
    (-9.56, 9.24),
    (-9.44, 11.70),
    (-5.78, 11.70),
    (-5.74, 9.74),
    (-5.66, 9.22),
    (-4.82, 9.22),
    (-4.74, 9.74),
    (-4.72, 11.68),
    (-2.66, 11.70),
    (-2.64, 10.16),
    (-2.54, 9.32),
    (-2.34, 8.76),
    (-2.12, 8.56),
    (-2.12, 5.90),
    (-1.98, 4.42),
    (-1.46, 2.96),
    (-0.78, 1.40),
    (-0.56, 0.40),
    (-0.32, 0.10),
];
/// sponsons) 1.94 m, length 15.84 m.
const CH47_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.34, 0.00),
    (0.74, 0.14),
    (0.92, 0.30),
    (1.18, 0.74),
    (1.32, 1.44),
    (1.32, 3.92),
    (1.72, 4.02),
    (1.92, 4.16),
    (1.94, 5.76),
    (1.92, 12.40),
    (1.88, 12.66),
    (1.76, 12.82),
    (1.64, 14.12),
    (1.32, 14.16),
    (1.30, 15.34),
    (1.08, 15.60),
    (1.08, 15.84),
    (0.00, 15.84),
    (-1.08, 15.84),
    (-1.08, 15.60),
    (-1.30, 15.34),
    (-1.32, 14.16),
    (-1.64, 14.12),
    (-1.76, 12.82),
    (-1.88, 12.66),
    (-1.92, 12.40),
    (-1.94, 5.76),
    (-1.92, 4.16),
    (-1.72, 4.02),
    (-1.32, 3.92),
    (-1.32, 1.44),
    (-1.18, 0.74),
    (-0.92, 0.30),
    (-0.74, 0.14),
    (-0.34, 0.00),
];
/// aircraft_025 (tools/models/uh60.py) seen from above, without its rotors: half span (the
/// stabilator) 2.16 m, length 15.1 m.
const UH60_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.55, 0.22),
    (0.92, 0.57),
    (1.08, 0.90),
    (1.18, 1.47),
    (1.20, 2.12),
    (1.20, 7.37),
    (0.41, 8.17),
    (0.32, 10.02),
    (0.21, 12.32),
    (2.16, 13.32),
    (2.16, 14.20),
    (0.17, 13.90),
    (0.10, 15.10),
    (-0.10, 15.10),
    (-0.17, 13.90),
    (-2.16, 14.20),
    (-2.16, 13.32),
    (-0.21, 12.32),
    (-0.32, 10.02),
    (-0.41, 8.17),
    (-1.20, 7.37),
    (-1.20, 2.12),
    (-1.18, 1.47),
    (-1.08, 0.90),
    (-0.92, 0.57),
    (-0.55, 0.22),
];
/// aircraft_045 (tools/models/aircraft.py `tornado`, the wings forward) seen from above: half
/// span 6.98 m, length 17.04 m.
const TORNADO_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.00, 0.56),
    (0.30, 1.32),
    (0.50, 2.56),
    (0.66, 5.34),
    (0.70, 5.40),
    (1.40, 5.40),
    (1.40, 6.36),
    (2.34, 8.68),
    (3.58, 9.26),
    (3.80, 9.26),
    (3.82, 8.96),
    (3.96, 8.96),
    (4.00, 9.46),
    (6.68, 10.70),
    (6.98, 10.76),
    (6.98, 11.64),
    (6.90, 11.74),
    (1.76, 10.60),
    (1.76, 9.96),
    (1.30, 9.94),
    (1.14, 12.58),
    (3.42, 14.50),
    (3.42, 15.74),
    (0.78, 15.68),
    (0.58, 17.04),
    (0.50, 17.04),
    (0.36, 15.96),
    (0.02, 15.94),
    (0.00, 16.22),
    (-0.02, 15.94),
    (-0.36, 15.96),
    (-0.50, 17.04),
    (-0.58, 17.04),
    (-0.78, 15.68),
    (-3.42, 15.74),
    (-3.42, 14.50),
    (-1.14, 12.58),
    (-1.30, 9.94),
    (-1.76, 9.96),
    (-1.76, 10.60),
    (-6.90, 11.74),
    (-6.98, 11.64),
    (-6.98, 10.76),
    (-6.68, 10.70),
    (-4.00, 9.46),
    (-3.96, 8.96),
    (-3.82, 8.96),
    (-3.80, 9.26),
    (-3.58, 9.26),
    (-2.34, 8.68),
    (-1.40, 6.36),
    (-1.40, 5.40),
    (-0.70, 5.40),
    (-0.66, 5.34),
    (-0.50, 2.56),
    (-0.30, 1.32),
    (-0.00, 0.56),
];
/// aircraft_032 (tools/models/aircraft.py `a10`) seen from above: half span 8.78 m, length 16.44 m.
const A10_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.10, 0.04),
    (0.10, 0.26),
    (0.22, 0.36),
    (0.34, 0.70),
    (0.64, 2.46),
    (0.70, 7.00),
    (2.26, 7.10),
    (2.32, 6.56),
    (2.56, 6.24),
    (2.80, 6.56),
    (2.88, 7.18),
    (8.50, 7.64),
    (8.78, 7.76),
    (8.78, 9.56),
    (8.58, 9.66),
    (2.10, 10.06),
    (2.06, 12.22),
    (1.94, 12.92),
    (1.70, 13.36),
    (1.16, 13.36),
    (0.90, 12.86),
    (0.80, 11.86),
    (0.50, 11.84),
    (0.38, 14.24),
    (2.82, 14.30),
    (2.86, 14.08),
    (2.92, 14.46),
    (2.86, 16.00),
    (2.86, 15.66),
    (2.80, 15.60),
    (0.32, 15.64),
    (0.00, 16.44),
    (-0.32, 15.64),
    (-2.80, 15.60),
    (-2.86, 15.66),
    (-2.86, 16.00),
    (-2.92, 14.46),
    (-2.86, 14.08),
    (-2.82, 14.30),
    (-0.38, 14.24),
    (-0.50, 11.84),
    (-0.80, 11.86),
    (-0.90, 12.86),
    (-1.16, 13.36),
    (-1.70, 13.36),
    (-1.94, 12.92),
    (-2.06, 12.22),
    (-2.10, 10.06),
    (-8.58, 9.66),
    (-8.78, 9.56),
    (-8.78, 7.76),
    (-8.50, 7.64),
    (-2.88, 7.18),
    (-2.80, 6.56),
    (-2.56, 6.24),
    (-2.32, 6.56),
    (-2.26, 7.10),
    (-0.70, 7.00),
    (-0.64, 2.46),
    (-0.34, 0.70),
    (-0.22, 0.36),
    (-0.10, 0.26),
    (-0.10, 0.04),
];
/// aircraft_023 (tools/models/aircraft.py `f16`) seen from above: half span 4.84 m, length 15.90 m.
const F16_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.42, 1.54),
    (0.84, 4.62),
    (1.34, 6.86),
    (3.62, 8.70),
    (3.90, 8.70),
    (3.90, 8.92),
    (4.52, 9.42),
    (4.74, 9.40),
    (4.74, 8.10),
    (4.78, 7.78),
    (4.84, 8.16),
    (4.84, 11.16),
    (4.74, 11.16),
    (4.72, 10.68),
    (3.92, 10.68),
    (3.90, 11.08),
    (3.82, 11.08),
    (3.80, 10.68),
    (1.02, 10.70),
    (1.02, 12.00),
    (2.80, 13.46),
    (2.80, 14.36),
    (1.00, 14.36),
    (0.98, 14.10),
    (0.48, 14.08),
    (0.44, 14.44),
    (0.24, 14.52),
    (0.00, 15.90),
    (-0.24, 14.52),
    (-0.44, 14.44),
    (-0.48, 14.08),
    (-0.98, 14.10),
    (-1.00, 14.36),
    (-2.80, 14.36),
    (-2.80, 13.46),
    (-1.02, 12.00),
    (-1.02, 10.70),
    (-3.80, 10.68),
    (-3.82, 11.08),
    (-3.90, 11.08),
    (-3.92, 10.68),
    (-4.72, 10.68),
    (-4.74, 11.16),
    (-4.84, 11.16),
    (-4.84, 8.16),
    (-4.78, 7.78),
    (-4.74, 8.10),
    (-4.74, 9.40),
    (-4.52, 9.42),
    (-3.90, 8.92),
    (-3.90, 8.70),
    (-3.62, 8.70),
    (-1.34, 6.86),
    (-0.84, 4.62),
    (-0.42, 1.54),
];

const fn bay(
    name: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    fantasy: bool,
    mirror: usize,
    loads: &'static [u8],
) -> Hardpoint {
    Hardpoint {
        name,
        label,
        pos: (x, y),
        bay: true,
        fantasy,
        mirror: Some(mirror),
        loads,
        qty: &[],
        excludes: &[],
        takes: &[],
    }
}

const fn pylon(
    name: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    mirror: Option<usize>,
    loads: &'static [u8],
) -> Hardpoint {
    Hardpoint {
        name,
        label,
        pos: (x, y),
        bay: false,
        fantasy: false,
        mirror,
        loads,
        qty: &[],
        excludes: &[],
        takes: &[],
    }
}

/// The real F-117A: two bays, no air-to-air missiles.
static F117_REAL: [Hardpoint; 2] = [
    bay("hardpoint-left-bay", "L", -0.52, 8.85, false, 1, &NO_AIR_TO_AIR),
    bay("hardpoint-right-bay", "R", 0.52, 8.85, false, 0, &NO_AIR_TO_AIR),
];
/// The fantasy F-117A: two more bays, inside the wing roots.
static F117_FANTASY: [Hardpoint; 4] = [
    bay("hardpoint-left-bay", "L", -0.52, 8.85, false, 1, &ALL),
    bay("hardpoint-right-bay", "R", 0.52, 8.85, false, 0, &ALL),
    bay("hardpoint-left-wing-bay", "LW", -3.1, 10.5, true, 3, &ALL),
    bay("hardpoint-right-wing-bay", "RW", 3.1, 10.5, true, 2, &ALL),
];
const TIP: [u8; 2] = [0, 1];
const WING_MID: [u8; 20] =
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, HELLFIRE, CBU105, JSOW, MALD];
const WING_INNER: [u8; 13] = [2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17];
const F16_INNER: [u8; 17] =
    [2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, HELLFIRE, CBU105, JSOW];
const CENTRE: [u8; 3] = [16, 17, 18];
/// The wing pylons' stores beside the inner ones' leave no room for a rack of the fat or widely
/// finned ones (the Snakeye's retarders, the Fireye, the Mk 35): one straight on the pylon
/// (tools/models/store_clearance.py).
/// Three Mavericks on a LAU-88, two GBU-12s or CBU-105s on a TER there.
const F16_MID_QTY: [(u8, u8); 6] = [(HELLFIRE, 3), (10, 1), (12, 1), (14, 1), (5, 3), (6, 2)];
/// The inner wing pylons: three Hellfires, two GBU-12s or CBU-105s on a TER.
const F16_INNER_QTY: [(u8, u8); 3] = [(HELLFIRE, 3), (6, 2), (CBU105, 2)];
/// The F-16's stations 1 (left wingtip) to 9 (right wingtip); the wing pylons take a triple
/// ejector rack of Hellfires.
static F16_STATIONS: [Hardpoint; 9] = [
    pylon("hardpoint-station-1-left-wingtip", "1", -4.80, 9.70, Some(8), &TIP),
    pylon("hardpoint-station-2-left-outer-wing", "2", -3.88, 9.81, Some(7), &TIP),
    pylon("hardpoint-station-3-left-wing", "3", -2.93, 9.43, Some(6), &WING_MID)
        .carrying(&F16_MID_QTY)
        .taking(&[(5, 3)]),
    pylon("hardpoint-station-4-left-inner-wing", "4", -1.89, 9.12, Some(5), &F16_INNER)
        .carrying(&F16_INNER_QTY),
    pylon("hardpoint-station-5-centreline", "5", 0.00, 8.79, None, &CENTRE),
    pylon("hardpoint-station-6-right-inner-wing", "6", 1.89, 9.12, Some(3), &F16_INNER)
        .carrying(&F16_INNER_QTY),
    pylon("hardpoint-station-7-right-wing", "7", 2.93, 9.43, Some(2), &WING_MID)
        .carrying(&F16_MID_QTY)
        .taking(&[(5, 5)]),
    pylon("hardpoint-station-8-right-outer-wing", "8", 3.88, 9.81, Some(1), &TIP),
    pylon("hardpoint-station-9-right-wingtip", "9", 4.80, 9.70, Some(0), &TIP),
];

/// The Tornado's wing pylons (swivelling with the sweep) carry the tanks, the fuselage's
/// forward shoulder pylons the heavy stores and the camera; its Sidewinders go on the wing
/// pylons' rails. ALARMs on both.
const TORNADO_WING: [u8; 18] =
    [2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 0, CBU105, JSOW, ALARM];
const TORNADO_BELLY: [u8; 20] =
    [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 18, CBU105, JSOW, JP233, ALARM];
/// The Tornado IDS's stations: the Sidewinder rails and pylons under the outer wings, and the
/// fuselage's shoulder pylons fore and aft. The rail is drawn further out than its pylon's
/// side, where it is apart from the pylon.
/// Two Snakeyes forward (a full rack's retarders reach the gear), one Fireye aft. A JP233
/// on a forward station reaches back over the aft one on its side.
const TORNADO_FORWARD_QTY: [(u8, u8); 1] = [(10, 2)];
/// The wing pylons: two Sidewinders on a twin launcher, two GBU-12s on a TER.
const TORNADO_WING_QTY: [(u8, u8); 2] = [(0, 2), (6, 2)];
const TORNADO_AFT_QTY: [(u8, u8); 1] = [(12, 1)];
static TORNADO_STATIONS: [Hardpoint; 8] = [
    pylon("hardpoint-tornado-left-wing-rail", "1", -5.20, 10.70, Some(7), &TIP),
    pylon("hardpoint-tornado-left-wing-pylon", "2", -3.60, 10.20, Some(6), &TORNADO_WING)
        .carrying(&TORNADO_WING_QTY),
    pylon("hardpoint-tornado-left-shoulder-forward", "3", -0.80, 7.15, Some(5), &TORNADO_BELLY)
        .carrying(&TORNADO_FORWARD_QTY)
        .taking(&[(JP233, 3)]),
    pylon("hardpoint-tornado-left-shoulder-aft", "4", -0.80, 11.50, Some(4), &WING_INNER)
        .carrying(&TORNADO_AFT_QTY),
    pylon("hardpoint-tornado-right-shoulder-aft", "5", 0.80, 11.50, Some(3), &WING_INNER)
        .carrying(&TORNADO_AFT_QTY),
    pylon("hardpoint-tornado-right-shoulder-forward", "6", 0.80, 7.15, Some(2), &TORNADO_BELLY)
        .carrying(&TORNADO_FORWARD_QTY)
        .taking(&[(JP233, 4)]),
    pylon("hardpoint-tornado-right-wing-pylon", "7", 3.60, 10.20, Some(1), &TORNADO_WING)
        .carrying(&TORNADO_WING_QTY),
    pylon("hardpoint-tornado-right-wing-rail", "8", 5.20, 10.70, Some(0), &TIP),
];

/// The A-10's outer wing pylons carry the Mavericks and the bombs, the centre section's the
/// heavy bombs and the tanks, the fuselage's the lighter bombs; the centreline the tank, the
/// camera or the cargo. No anti-ship or anti-radar missiles.
const A10_WING: [u8; 14] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, CBU105, HYDRA, APKWS];
const A10_INNER: [u8; 15] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, CBU105, HYDRA, APKWS, MK84];
const A10_BELLY: [u8; 7] = [6, 7, 9, 10, 11, 12, 14];
/// The fuselage stations' racks of the fat or widely finned stores would meet: one of them each.
const A10_BELLY_QTY: [(u8, u8); 5] = [(7, 1), (10, 1), (11, 1), (12, 1), (14, 1)];
/// Two Sidewinders on the outer wing pylons' LAU-105 twin launchers.
const A10_SIDEWINDER_QTY: [(u8, u8); 1] = [(0, 2)];
/// Three Mavericks on a LAU-88 (stations 3 and 9), two GBU-12s on a TER.
const A10_WING_QTY: [(u8, u8); 2] = [(5, 3), (6, 2)];
/// The outer bomb pylons: two GBU-12s; one Fireye (a rack of them reaches the LAU-88's).
const A10_GBU12_QTY: [(u8, u8); 2] = [(6, 2), (12, 1)];
const A10_INNER_QTY: [(u8, u8); 1] = [(6, 2)];
/// The A-10's eleven stations: 1 (left outer wing, the Sidewinders) to 11.
static A10_STATIONS: [Hardpoint; 11] = [
    pylon("hardpoint-a10-1-left-outer-wing", "1", -5.95, 8.63, Some(10), &SIDEWINDER)
        .carrying(&A10_SIDEWINDER_QTY),
    pylon("hardpoint-a10-2-left-wing", "2", -4.75, 8.53, Some(9), &A10_WING)
        .carrying(&A10_GBU12_QTY),
    pylon("hardpoint-a10-3-left-wing", "3", -3.55, 8.43, Some(8), &A10_WING)
        .carrying(&A10_WING_QTY),
    pylon("hardpoint-a10-4-left-centre-wing", "4", -1.65, 8.27, Some(7), &A10_INNER)
        .carrying(&A10_INNER_QTY),
    pylon("hardpoint-a10-5-left-fuselage", "5", -0.45, 8.11, Some(6), &A10_BELLY)
        .excluding(&[5])
        .carrying(&A10_BELLY_QTY),
    pylon("hardpoint-a10-6-centreline", "6", 0.0, 8.11, None, &CENTRE).excluding(&[4, 6]),
    pylon("hardpoint-a10-7-right-fuselage", "7", 0.45, 8.11, Some(4), &A10_BELLY)
        .excluding(&[5])
        .carrying(&A10_BELLY_QTY),
    pylon("hardpoint-a10-8-right-centre-wing", "8", 1.65, 8.27, Some(3), &A10_INNER)
        .carrying(&A10_INNER_QTY),
    pylon("hardpoint-a10-9-right-wing", "9", 3.55, 8.43, Some(2), &A10_WING)
        .carrying(&A10_WING_QTY),
    pylon("hardpoint-a10-10-right-wing", "10", 4.75, 8.53, Some(1), &A10_WING)
        .carrying(&A10_GBU12_QTY),
    pylon("hardpoint-a10-11-right-outer-wing", "11", 5.95, 8.63, Some(0), &SIDEWINDER)
        .carrying(&A10_SIDEWINDER_QTY),
];

static F117_REAL_LAYOUT: Layout =
    Layout { outline: F117_OUTLINE, half_span: 6.62, length: 20.38, hardpoints: &F117_REAL };
static F117_FANTASY_LAYOUT: Layout =
    Layout { outline: F117_OUTLINE, half_span: 6.62, length: 20.38, hardpoints: &F117_FANTASY };
static F16_LAYOUT: Layout =
    Layout { outline: F16_OUTLINE, half_span: 4.84, length: 15.90, hardpoints: &F16_STATIONS };
static A10_LAYOUT: Layout =
    Layout { outline: A10_OUTLINE, half_span: 8.78, length: 16.44, hardpoints: &A10_STATIONS };
/// The AV-8B's outer pylons carry the Mavericks, the bombs, Sidewinders and Sidearms, the
/// intermediate ones (on the outriggers' fairings, ahead of the legs) the heavier stores but the
/// Rockeye pairs, the inboard ones (by the intakes) the tanks, the camera, the cargo and the
/// Harpoon too; the Sidewinder (or Sidearm) rails outboard. No centreline station: the gun pods and the bicycle gear's legs
/// leave no room for a store between them.
const AV8B_OUTER: [u8; 12] = [0, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, SIDEARM];
const AV8B_MIDDLE: [u8; 13] = [5, 6, 8, 9, 10, 12, 13, 14, 15, CBU105, HYDRA, APKWS, ZUNI];
const AV8B_INNER: [u8; 20] =
    [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, CBU105, HYDRA, APKWS, MK83, ZUNI];
/// The AV-8B's pylons are close together: the fat or widely finned stores one to a pylon, and on
/// the intermediate ones (by the outrigger legs) the Mk 82s and Durandals too.
const AV8B_OUTER_QTY: [(u8, u8); 3] = [(10, 1), (12, 1), (14, 1)];
const AV8B_MIDDLE_QTY: [(u8, u8); 5] = [(8, 1), (9, 1), (10, 1), (12, 1), (14, 1)];
/// The inboard pylons: two GBU-12s or Mk 83s on a TER, which reach the middle pylon's stores
/// (loading them empties it).
const AV8B_INNER_QTY: [(u8, u8); 5] = [(10, 1), (12, 1), (14, 1), (6, 2), (MK83, 2)];
/// The AV-8B's stations: the left Sidewinder rail (1) to the right one (9), numbered as the
/// real ones (5, the centreline, not fitted).
static AV8B_STATIONS: [Hardpoint; 8] = [
    pylon("hardpoint-av8b-1-left-rail", "1", -3.90, 8.64, Some(7), &RAIL_MISSILES),
    pylon("hardpoint-station-2-left-outer-wing", "2", -3.28, 8.69, Some(6), &AV8B_OUTER)
        .carrying(&AV8B_OUTER_QTY),
    pylon("hardpoint-av8b-3-left-middle-wing", "3", -2.60, 8.19, Some(5), &AV8B_MIDDLE)
        .carrying(&AV8B_MIDDLE_QTY),
    pylon("hardpoint-av8b-4-left-inboard-wing", "4", -1.88, 7.66, Some(4), &AV8B_INNER)
        .carrying(&AV8B_INNER_QTY)
        .taking(&[(6, 2), (MK83, 2)]),
    pylon("hardpoint-av8b-6-right-inboard-wing", "6", 1.88, 7.66, Some(3), &AV8B_INNER)
        .carrying(&AV8B_INNER_QTY)
        .taking(&[(6, 5), (MK83, 5)]),
    pylon("hardpoint-av8b-7-right-middle-wing", "7", 2.60, 8.19, Some(2), &AV8B_MIDDLE)
        .carrying(&AV8B_MIDDLE_QTY),
    pylon("hardpoint-station-8-right-outer-wing", "8", 3.28, 8.69, Some(1), &AV8B_OUTER)
        .carrying(&AV8B_OUTER_QTY),
    pylon("hardpoint-av8b-9-right-rail", "9", 3.90, 8.64, Some(0), &RAIL_MISSILES),
];
static AV8B_LAYOUT: Layout =
    Layout { outline: AV8B_OUTLINE, half_span: 4.46, length: 14.52, hardpoints: &AV8B_STATIONS };

/// The F-22A: a Sidewinder in each side bay (on the intakes' flanks), any one store in each half
/// of the main bay under the fuselage (two AIM-120s, two GBU-32s and the like).
const F22_MAIN: [u8; 21] =
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, HELLFIRE, CBU105];
const F22_SIDE_QTY: [(u8, u8); 1] = [(0, 1)];
static F22_STATIONS: [Hardpoint; 4] = [
    bay("hardpoint-f22-left-side-bay", "LS", -1.75, 8.85, false, 3, &SIDEWINDER)
        .carrying(&F22_SIDE_QTY),
    bay("hardpoint-f22-left-main-bay", "L", -0.45, 9.45, false, 2, &F22_MAIN),
    bay("hardpoint-f22-right-main-bay", "R", 0.45, 9.45, false, 1, &F22_MAIN),
    bay("hardpoint-f22-right-side-bay", "RS", 1.75, 8.85, false, 0, &SIDEWINDER)
        .carrying(&F22_SIDE_QTY),
];
/// The F-35C's bays: the outboard stations the 2,000 lb bombs and the guided weapons, or an
/// AMRAAM; the inboard ones (on the doors) an AMRAAM. Its wing pylons (which give up its small
/// radar return) the heavier stores inboard, the air-to-air missiles outboard.
const F35C_BAY: [u8; 8] = [1, 6, 9, CBU105, JSOW, MK83, MK84, 16];
const F35C_BAY_INNER: [u8; 1] = [1];
const F35C_PYLON: [u8; 9] = [1, 5, 6, 9, 17, CBU105, JSOW, MK83, MK84];
const F35C_OUTER: [u8; 2] = [0, 1];
/// One of each to a bay station or a pylon (the Mk 82 too: no ejector racks; a Mk 83 fills a
/// bay station).
const F35C_QTY: [(u8, u8); 7] = [(1, 1), (6, 1), (9, 1), (CBU105, 1), (16, 1), (5, 1), (MK83, 1)];
/// The F-35C's stations 2 (left outer wing) to 10 (right outer wing); 1, 6 and 11 (the
/// outboard Sidewinder pylons, the centreline gun pod) are left out.
static F35C_STATIONS: [Hardpoint; 8] = [
    pylon("hardpoint-station-2-left-outer-wing", "2", -4.25, 9.96, Some(7), &F35C_OUTER),
    pylon("hardpoint-station-3-left-wing", "3", -3.07, 9.29, Some(6), &F35C_PYLON)
        .carrying(&F35C_QTY),
    bay("hardpoint-f35c-4-left-outer-bay", "4", -0.72, 8.15, false, 5, &F35C_BAY)
        .carrying(&F35C_QTY),
    bay("hardpoint-f35c-5-left-inner-bay", "5", -0.22, 8.15, false, 4, &F35C_BAY_INNER)
        .carrying(&F35C_QTY),
    bay("hardpoint-f35c-7-right-inner-bay", "7", 0.22, 8.15, false, 3, &F35C_BAY_INNER)
        .carrying(&F35C_QTY),
    bay("hardpoint-f35c-8-right-outer-bay", "8", 0.72, 8.15, false, 2, &F35C_BAY)
        .carrying(&F35C_QTY),
    pylon("hardpoint-a10-9-right-wing", "9", 3.07, 9.29, Some(1), &F35C_PYLON).carrying(&F35C_QTY),
    pylon("hardpoint-fa18e-10-right-outer-wing", "10", 4.25, 9.96, Some(0), &F35C_OUTER),
];
/// The Rafale's wingtip rails take the MICAs (and the Sidewinder), its outer wing pylons the
/// air-to-air missiles; the middle and inner wing pylons (wet) the tanks, the Hammers (three
/// to an inner pylon on its rack), the Paveways and the Mk 82s; the fuselage stations the
/// MICAs (and the AMRAAM) under the engines; the centreline a tank, a Hammer or the
/// reconnaissance pod.
const RAFALE_TIP: [u8; 3] = [0, MICA_IR, MICA_EM];
const RAFALE_OUTER: [u8; 4] = [0, 1, MICA_IR, MICA_EM];
const RAFALE_MID: [u8; 8] = [0, 1, MICA_IR, MICA_EM, 6, 9, 17, HAMMER];
const RAFALE_INNER: [u8; 5] = [6, 9, MK83, 17, HAMMER];
const RAFALE_BODY: [u8; 4] = [0, 1, MICA_IR, MICA_EM];
const RAFALE_CENTRE: [u8; 5] = [6, 9, 16, 17, HAMMER];
/// One Hammer and one Mk 82 on a middle wing pylon and on the centreline (no triple rack
/// there: a rack of them reaches the inner pylon's, or the main gear's doors).
const RAFALE_SINGLES: [(u8, u8); 2] = [(HAMMER, 1), (9, 1)];
/// Two GBU-12s on an inner wing pylon's rack.
const RAFALE_INNER_QTY: [(u8, u8); 1] = [(6, 2)];
/// The Rafale's stations 1 (left wingtip) to 11 (right wingtip).
static RAFALE_STATIONS: [Hardpoint; 11] = [
    pylon("hardpoint-station-1-left-wingtip", "1", -5.36, 11.70, Some(10), &RAFALE_TIP),
    pylon("hardpoint-station-2-left-outer-wing", "2", -3.79, 11.95, Some(9), &RAFALE_OUTER),
    pylon("hardpoint-station-3-left-wing", "3", -3.19, 9.75, Some(8), &RAFALE_MID)
        .carrying(&RAFALE_SINGLES),
    pylon("hardpoint-station-4-left-inner-wing", "4", -2.27, 9.80, Some(7), &RAFALE_INNER)
        .carrying(&RAFALE_INNER_QTY),
    pylon("hardpoint-a10-5-left-fuselage", "5", -0.65, 12.30, Some(6), &RAFALE_BODY),
    pylon("hardpoint-a10-6-centreline", "6", 0.00, 9.20, None, &RAFALE_CENTRE)
        .carrying(&RAFALE_SINGLES),
    pylon("hardpoint-a10-7-right-fuselage", "7", 0.65, 12.30, Some(4), &RAFALE_BODY),
    pylon("hardpoint-fa18e-8-right-inner-wing", "8", 2.27, 9.80, Some(3), &RAFALE_INNER)
        .carrying(&RAFALE_INNER_QTY),
    pylon("hardpoint-a10-9-right-wing", "9", 3.19, 9.75, Some(2), &RAFALE_MID)
        .carrying(&RAFALE_SINGLES),
    pylon("hardpoint-fa18e-10-right-outer-wing", "10", 3.79, 11.95, Some(1), &RAFALE_OUTER),
    pylon("hardpoint-fa18e-11-right-wingtip", "11", 5.36, 11.70, Some(0), &RAFALE_TIP),
];
/// The Typhoon's outer wing pylons take the ASRAAMs (and the Sidewinder), its second ones the
/// air-to-air missiles; the third and the inner (wet) wing pylons the bombs (the third an AMRAAM
/// or a Meteor too) and the inner ones the tanks; the semi-recessed fuselage stations the
/// Meteors and AMRAAMs; the centreline a tank or the reconnaissance pod.
const TYPHOON_OUTER: [u8; 2] = [0, ASRAAM];
const TYPHOON_MISSILE: [u8; 4] = [0, 1, ASRAAM, METEOR];
const TYPHOON_WING: [u8; 7] = [1, METEOR, 6, 7, 9, 11, MK83];
const TYPHOON_INNER: [u8; 6] = [6, 7, 9, 11, 17, MK83];
const TYPHOON_BODY: [u8; 2] = [1, METEOR];
const TYPHOON_CENTRE: [u8; 2] = [16, 17];
/// One bomb to a third wing pylon: a rack of them reaches the inner pylon's.
const TYPHOON_SINGLES: [(u8, u8); 3] = [(7, 1), (9, 1), (11, 1)];
/// Two GBU-12s on an inner wing pylon's rack.
const TYPHOON_INNER_QTY: [(u8, u8); 1] = [(6, 2)];
/// The Typhoon's stations 1 (left outer wing) to 13 (right outer wing).
static TYPHOON_STATIONS: [Hardpoint; 13] = [
    pylon("hardpoint-a10-1-left-outer-wing", "1", -4.39, 11.70, Some(12), &TYPHOON_OUTER),
    pylon("hardpoint-a10-2-left-wing", "2", -3.60, 10.85, Some(11), &TYPHOON_MISSILE),
    pylon("hardpoint-a10-3-left-wing", "3", -2.80, 9.85, Some(10), &TYPHOON_WING)
        .carrying(&TYPHOON_SINGLES),
    pylon("hardpoint-station-4-left-inner-wing", "4", -1.95, 8.75, Some(9), &TYPHOON_INNER)
        .carrying(&TYPHOON_INNER_QTY),
    pylon("hardpoint-typhoon-5-left-front-fuselage", "5", -0.80, 6.60, Some(8), &TYPHOON_BODY),
    pylon("hardpoint-typhoon-6-left-rear-fuselage", "6", -0.62, 12.00, Some(7), &TYPHOON_BODY),
    pylon("hardpoint-typhoon-7-centreline", "7", 0.00, 8.60, None, &TYPHOON_CENTRE),
    pylon("hardpoint-typhoon-8-right-rear-fuselage", "8", 0.62, 12.00, Some(5), &TYPHOON_BODY),
    pylon("hardpoint-typhoon-9-right-front-fuselage", "9", 0.80, 6.60, Some(4), &TYPHOON_BODY),
    pylon("hardpoint-typhoon-10-right-inner-wing", "10", 1.95, 8.75, Some(3), &TYPHOON_INNER)
        .carrying(&TYPHOON_INNER_QTY),
    pylon("hardpoint-typhoon-11-right-wing", "11", 2.80, 9.85, Some(2), &TYPHOON_WING)
        .carrying(&TYPHOON_SINGLES),
    pylon("hardpoint-typhoon-12-right-wing", "12", 3.60, 10.85, Some(1), &TYPHOON_MISSILE),
    pylon("hardpoint-typhoon-13-right-outer-wing", "13", 4.39, 11.70, Some(0), &TYPHOON_OUTER),
];
/// The F/A-18E's wing pylons take anything but the camera and the cargo, its outer ones the
/// lighter stores and the air-to-air missiles; AMRAAMs on the nacelle stations, the camera pod,
/// a tank or the cargo on the centreline; Sidewinders on the wingtips.
const FA18E_OUTER: [u8; 16] = [0, 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, CBU105, MALD];
const FA18E_WING: [u8; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, CBU105, SLAMER, JSOW, MALD, MK83,
    MK84, AIM174,
];
const FA18E_NACELLE: [u8; 1] = [1];
/// The middle wing pylons' Fireyes and fuel-air bombs one to a pylon: a rack of them reaches
/// the inner pylon's (tools/models/store_clearance.py).
/// Two GBU-12s or Mk 83s on a canted rack on the middle and inner wing pylons; two AMRAAMs or
/// Sidewinders on a twin launcher on the outer ones (on the others their fins reach the next
/// pylon's stores).
const FA18E_MID_QTY: [(u8, u8); 4] = [(12, 1), (14, 1), (6, 2), (MK83, 2)];
const FA18E_INNER_QTY: [(u8, u8); 2] = [(6, 2), (MK83, 2)];
const FA18E_OUTER_QTY: [(u8, u8); 2] = [(0, 2), (1, 2)];
/// The F/A-18E's stations 1 (left wingtip) to 11 (right wingtip).
static FA18E_STATIONS: [Hardpoint; 11] = [
    pylon("hardpoint-station-1-left-wingtip", "1", -6.78, 11.80, Some(10), &SIDEWINDER),
    pylon("hardpoint-station-2-left-outer-wing", "2", -4.60, 11.75, Some(9), &FA18E_OUTER)
        .carrying(&FA18E_OUTER_QTY),
    pylon("hardpoint-station-3-left-wing", "3", -3.45, 11.40, Some(8), &FA18E_WING)
        .carrying(&FA18E_MID_QTY),
    pylon("hardpoint-station-4-left-inner-wing", "4", -2.30, 11.10, Some(7), &FA18E_WING)
        .carrying(&FA18E_INNER_QTY),
    pylon("hardpoint-a10-5-left-fuselage", "5", -0.85, 9.90, Some(6), &FA18E_NACELLE),
    pylon("hardpoint-a10-6-centreline", "6", 0.00, 10.60, None, &CENTRE),
    pylon("hardpoint-a10-7-right-fuselage", "7", 0.85, 9.90, Some(4), &FA18E_NACELLE),
    pylon("hardpoint-fa18e-8-right-inner-wing", "8", 2.30, 11.10, Some(3), &FA18E_WING)
        .carrying(&FA18E_INNER_QTY),
    pylon("hardpoint-a10-9-right-wing", "9", 3.45, 11.40, Some(2), &FA18E_WING)
        .carrying(&FA18E_MID_QTY),
    pylon("hardpoint-fa18e-10-right-outer-wing", "10", 4.60, 11.75, Some(1), &FA18E_OUTER)
        .carrying(&FA18E_OUTER_QTY),
    pylon("hardpoint-fa18e-11-right-wingtip", "11", 6.78, 11.80, Some(0), &SIDEWINDER),
];
/// The A-6C's wing pylons take the Sidewinder, the anti-radar (the HARM and its own time's
/// Shrike), anti-ship and Maverick missiles, the bombs up to the 2,000 lb Mk 84, the rocket pods
/// (Hydra 70s and Zunis) and the tanks.
const A6_WING: [u8; 19] =
    [0, 2, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 17, HYDRA, MK83, MK84, SHRIKE, ZUNI];
/// The A-6C's right inner pylon takes the reconnaissance camera pod too (one: the left one
/// stays as it is).
const A6_CAMERA: [u8; 20] =
    [0, 2, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, HYDRA, MK83, MK84, SHRIKE, ZUNI];
/// The A-6C's wing stations 1, 2, 4 and 5 (station 3, the centreline, carries its TRIM sensor
/// pod: not a hardpoint).
/// Six 500 lb bombs or Rockeyes on a multiple ejector rack, two Mk 83s on a TER.
const A6_QTY: [(u8, u8); 5] = [(7, 6), (9, 6), (10, 6), (11, 6), (MK83, 2)];
static A6_STATIONS: [Hardpoint; 4] = [
    pylon("hardpoint-a6-1-left-outer-wing", "1", -3.68, 6.95, Some(3), &A6_WING).carrying(&A6_QTY),
    pylon("hardpoint-a6-2-left-inner-wing", "2", -2.50, 6.70, Some(2), &A6_WING).carrying(&A6_QTY),
    pylon("hardpoint-a6-4-right-inner-wing", "4", 2.50, 6.70, Some(1), &A6_CAMERA)
        .carrying(&A6_QTY),
    pylon("hardpoint-a6-5-right-outer-wing", "5", 3.68, 6.95, Some(0), &A6_WING).carrying(&A6_QTY),
];
/// The F-14's Sidewinder rails on the glove pylons' outboard sides.
const F14_RAIL: [u8; 1] = [0];
/// The F-14's glove pylons: the Phoenix, the Sparrow (the Sidewinders on the rails beside them).
const F14_GLOVE: [u8; 2] = [PHOENIX, SPARROW];
/// The F-14's nacelle stations: the tanks.
const F14_NACELLE: [u8; 1] = [17];
/// The F-14's tunnel stations between the nacelles: Phoenixes on their pallets, Sparrows
/// semi-recessed, bomb racks; station 5 (rear right) the TARPS reconnaissance pod (the camera)
/// too.
const F14_TUNNEL: [u8; 6] = [PHOENIX, SPARROW, 6, 9, MK83, MK84];
const F14_TARPS: [u8; 7] = [PHOENIX, SPARROW, 6, 9, 16, MK83, MK84];
/// One bomb to a tunnel station (BRU-32 racks, no ejector racks between the nacelles).
const F14_TUNNEL_QTY: [(u8, u8); 1] = [(9, 1)];
/// The F-14's stations 1A to 8A: the glove pylons with the Sidewinder rails on their outboard
/// sides (1A, 1B; 8B, 8A), the nacelles (2, 7), the tunnel fore and aft (3 and 6, 4 and 5).
static F14_STATIONS: [Hardpoint; 10] = [
    pylon("hardpoint-f14-1a-left-shoulder", "1A", -3.15, 10.12, Some(9), &F14_RAIL),
    pylon("hardpoint-f14-1b-left-glove", "1B", -2.85, 10.12, Some(8), &F14_GLOVE),
    pylon("hardpoint-f14-2-left-nacelle", "2", -1.42, 7.92, Some(7), &F14_NACELLE),
    pylon("hardpoint-f14-3-left-front-tunnel", "3", -0.45, 8.62, Some(6), &F14_TUNNEL)
        .carrying(&F14_TUNNEL_QTY),
    pylon("hardpoint-f14-4-left-rear-tunnel", "4", -0.45, 12.62, Some(5), &F14_TUNNEL)
        .carrying(&F14_TUNNEL_QTY),
    pylon("hardpoint-f14-5-right-rear-tunnel", "5", 0.45, 12.62, Some(4), &F14_TARPS)
        .carrying(&F14_TUNNEL_QTY),
    pylon("hardpoint-f14-6-right-front-tunnel", "6", 0.45, 8.62, Some(3), &F14_TUNNEL)
        .carrying(&F14_TUNNEL_QTY),
    pylon("hardpoint-f14-7-right-nacelle", "7", 1.42, 7.92, Some(2), &F14_NACELLE),
    pylon("hardpoint-f14-8b-right-glove", "8B", 2.85, 10.12, Some(1), &F14_GLOVE),
    pylon("hardpoint-f14-8a-right-shoulder", "8A", 3.15, 10.12, Some(0), &F14_RAIL),
];
/// The F-111F's pivoting wing pylons: the bombs and the tanks (no Snakeyes: their retarders
/// foul the deep pylons).
const F111_WING: [u8; 13] = [6, 7, 8, 9, 11, 12, 13, 14, 15, 17, CBU105, MK83, MK84];
/// The right inner pylon takes the reconnaissance camera pod too (one: the left one does not).
const F111_WING_CAMERA: [u8; 14] = [6, 7, 8, 9, 11, 12, 13, 14, 15, 16, 17, CBU105, MK83, MK84];
/// Swept fully back the pylons stand close together: one of the fat or widely finned stores to
/// a pylon (tools/models/store_clearance.py).
const F111_QTY: [(u8, u8); 4] = [(7, 1), (11, 1), (12, 1), (14, 1)];
/// The inner pylons' multiple ejector racks: six Mk 82s.
const F111_INNER_QTY: [(u8, u8); 5] = [(7, 1), (11, 1), (12, 1), (14, 1), (9, 6)];
/// The F-111F's stations: the four pivoting pylons under the outer wings (3, 4, 5, 6), the
/// Sidewinder rails on the outer pylons' outboard sides (3A, 6A).
static F111_STATIONS: [Hardpoint; 6] = [
    pylon("hardpoint-f111-3a-left-rail", "3A", -6.50, 14.12, Some(5), &F14_RAIL),
    pylon("hardpoint-f111-3-left-outer-wing", "3", -6.20, 14.12, Some(4), &F111_WING)
        .carrying(&F111_QTY),
    pylon("hardpoint-f111-4-left-inner-wing", "4", -4.00, 13.72, Some(3), &F111_WING)
        .carrying(&F111_INNER_QTY),
    pylon("hardpoint-f111-5-right-inner-wing", "5", 4.00, 13.72, Some(2), &F111_WING_CAMERA)
        .carrying(&F111_INNER_QTY),
    pylon("hardpoint-f111-6-right-outer-wing", "6", 6.20, 14.12, Some(1), &F111_WING)
        .carrying(&F111_QTY),
    pylon("hardpoint-f111-6a-right-rail", "6A", 6.50, 14.12, Some(0), &F14_RAIL),
];
/// The F-4E's stores (USAF stations 1 to 9). Its outboard pylons: the 370 gal tanks, the bombs.
const F4_OUTER: [u8; 12] = [6, 7, 9, 10, 11, 12, 13, 14, 15, 17, MK83, MK84];
/// The inboard pylons: the bombs, the Mavericks and the Shrikes (the Sidewinders on the LAU-7
/// rails either side of them).
const F4_INNER: [u8; 13] = [5, 6, 7, 9, 10, 11, 12, 13, 14, 15, SHRIKE, MK83, MK84];
/// The four semi-recessed Sparrow wells under the fuselage.
const F4_WELL: [u8; 1] = [SPARROW];
/// The centreline: the 600 gal tank, a rack of bombs, the reconnaissance camera pod.
const F4_CENTRE: [u8; 10] = [7, 9, 10, 11, 13, 14, 16, 17, MK83, MK84];
/// The outboard pylons' multiple ejector racks: six 500 lb bombs or Rockeyes (one on the
/// centreline would reach the Sparrows in their wells).
const F4_OUTER_QTY: [(u8, u8); 4] = [(7, 6), (9, 6), (10, 6), (11, 6)];
/// The inboard pylons: two Mavericks on a LAU-88's side rails (the bottom one's too low over
/// the ground for the F-4's).
const F4_INNER_QTY: [(u8, u8); 1] = [(5, 2)];
/// The F-4E's stations: the outboard pylons (1, 9), the inboard pylons (2, 8) with a Sidewinder
/// rail on each side (2A, 2B; 8B, 8A), the Sparrow wells forward and aft each side (3, 4; 6,
/// 7), the centreline (5). Positions from tools/models/aircraft.py `f4e` (metres right of the
/// centreline, aft of the model's nose).
static F4_STATIONS: [Hardpoint; 13] = [
    pylon("hardpoint-f4-1-left-outboard", "1", -3.55, 11.07, Some(12), &F4_OUTER)
        .carrying(&F4_OUTER_QTY),
    pylon("hardpoint-f4-2a-left-outer-rail", "2A", -2.52, 9.42, Some(11), &F14_RAIL),
    pylon("hardpoint-f4-2-left-inboard", "2", -2.20, 9.42, Some(10), &F4_INNER)
        .carrying(&F4_INNER_QTY),
    pylon("hardpoint-f4-2b-left-inner-rail", "2B", -1.88, 9.42, Some(9), &F14_RAIL),
    pylon("hardpoint-f4-3-left-forward-well", "3", -0.68, 8.95, Some(8), &F4_WELL),
    pylon("hardpoint-f4-4-left-aft-well", "4", -0.65, 12.62, Some(7), &F4_WELL),
    pylon("hardpoint-f4-5-centreline", "5", 0.0, 10.62, None, &F4_CENTRE),
    pylon("hardpoint-f4-6-right-aft-well", "6", 0.65, 12.62, Some(5), &F4_WELL),
    pylon("hardpoint-f4-7-right-forward-well", "7", 0.68, 8.95, Some(4), &F4_WELL),
    pylon("hardpoint-f4-8b-right-inner-rail", "8B", 1.88, 9.42, Some(3), &F14_RAIL),
    pylon("hardpoint-f4-8-right-inboard", "8", 2.20, 9.42, Some(2), &F4_INNER)
        .carrying(&F4_INNER_QTY),
    pylon("hardpoint-f4-8a-right-outer-rail", "8A", 2.52, 9.42, Some(1), &F14_RAIL),
    pylon("hardpoint-f4-9-right-outboard", "9", 3.55, 11.07, Some(0), &F4_OUTER)
        .carrying(&F4_OUTER_QTY),
];
/// The F-15E's wing pylons (2, 8) and centreline (5): tanks, bombs one to a station, the
/// Mavericks, the JSOW.
const F15E_PYLON: [u8; 12] = [5, 6, 7, 9, 10, 11, 13, 17, CBU105, JSOW, MK83, MK84];
/// One of each bomb to a pylon (no ejector racks on the F-15E's).
const F15E_PYLON_QTY: [(u8, u8); 4] = [(7, 1), (9, 1), (10, 1), (11, 1)];
/// The missile rails on the wing pylons' sides (2A, 2B, 8B, 8A): Sidewinders, AMRAAMs.
const F15E_RAIL: [u8; 2] = [0, 1];
/// A conformal tank's row of three tangential stations, loaded as one: three 500 lb bombs or
/// cluster bombs, two GBU-12s or Mk 83s, one Mk 84.
const F15E_CFT: [u8; 8] = [6, 7, 9, 10, 11, CBU105, MK83, MK84];
/// The inner rows, close beside the intakes: no Snakeyes (their retarding fins reach the trunk).
const F15E_CFT_INNER: [u8; 7] = [6, 7, 9, 11, CBU105, MK83, MK84];
const F15E_CFT_QTY: [(u8, u8); 8] =
    [(6, 2), (7, 3), (9, 3), (10, 3), (11, 3), (CBU105, 3), (MK83, 2), (MK84, 1)];
/// The conformal tanks' missile stations under their inboard sides (3C, 4C; 6C, 7C): AMRAAMs, a
/// missile there taking the inner row's place.
const F15E_CFT_MISSILE: [u8; 1] = [1];
/// The F-15E's stations: the wing pylons (2, 8) with a missile rail on each side (2A outboard,
/// 2B inboard; 8B, 8A), each conformal fuel tank's outer and inner rows of tangential stations
/// and its forward and aft missile stations (3C, 4C; 6C, 7C), the centreline (5). Positions from
/// tools/models/aircraft.py `f15e` (metres right of the centreline, aft of the model's nose).
static F15E_STATIONS: [Hardpoint; 15] = [
    pylon("hardpoint-f15e-2a-left-outer-rail", "2A", -3.52, 11.00, Some(14), &F15E_RAIL),
    pylon("hardpoint-f15e-2-left-wing", "2", -3.20, 11.00, Some(13), &F15E_PYLON)
        .carrying(&F15E_PYLON_QTY),
    pylon("hardpoint-f15e-2b-left-inner-rail", "2B", -2.88, 11.00, Some(12), &F15E_RAIL),
    pylon("hardpoint-f15e-lcft-outer", "LO", -2.46, 11.50, Some(11), &F15E_CFT)
        .carrying(&F15E_CFT_QTY),
    pylon("hardpoint-f15e-lcft-inner", "LI", -1.92, 11.50, Some(10), &F15E_CFT_INNER)
        .carrying(&F15E_CFT_QTY)
        .excluding(&[5, 6]),
    pylon("hardpoint-f15e-3c-left-forward-cft", "3C", -1.92, 8.90, Some(9), &F15E_CFT_MISSILE)
        .excluding(&[4]),
    pylon("hardpoint-f15e-4c-left-aft-cft", "4C", -1.92, 14.10, Some(8), &F15E_CFT_MISSILE)
        .excluding(&[4]),
    pylon("hardpoint-f4-5-centreline", "5", 0.0, 11.40, None, &F15E_PYLON)
        .carrying(&F15E_PYLON_QTY),
    pylon("hardpoint-f15e-7c-right-aft-cft", "7C", 1.92, 14.10, Some(6), &F15E_CFT_MISSILE)
        .excluding(&[10]),
    pylon("hardpoint-f15e-6c-right-forward-cft", "6C", 1.92, 8.90, Some(5), &F15E_CFT_MISSILE)
        .excluding(&[10]),
    pylon("hardpoint-f15e-rcft-inner", "RI", 1.92, 11.50, Some(4), &F15E_CFT_INNER)
        .carrying(&F15E_CFT_QTY)
        .excluding(&[8, 9]),
    pylon("hardpoint-f15e-rcft-outer", "RO", 2.46, 11.50, Some(3), &F15E_CFT)
        .carrying(&F15E_CFT_QTY),
    pylon("hardpoint-f15e-8b-right-inner-rail", "8B", 2.88, 11.00, Some(2), &F15E_RAIL),
    pylon("hardpoint-f15e-8-right-wing", "8", 3.20, 11.00, Some(1), &F15E_PYLON)
        .carrying(&F15E_PYLON_QTY),
    pylon("hardpoint-f15e-8a-right-outer-rail", "8A", 3.52, 11.00, Some(0), &F15E_RAIL),
];
/// aircraft_034 (tools/models/aircraft.py `f15(strike=True)`) seen from above: half span
/// 6.50 m, length 19.32 m.
const F15E_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.34, 1.10),
    (0.52, 2.16),
    (0.62, 3.00),
    (0.68, 5.20),
    (1.42, 5.22),
    (1.58, 6.92),
    (1.62, 7.02),
    (1.78, 7.02),
    (2.08, 7.36),
    (2.30, 7.90),
    (2.46, 8.72),
    (2.52, 9.68),
    (2.92, 10.06),
    (3.26, 9.98),
    (3.28, 10.08),
    (3.50, 10.08),
    (3.50, 10.64),
    (6.18, 13.28),
    (6.50, 13.70),
    (6.50, 13.90),
    (5.86, 15.20),
    (4.06, 14.84),
    (2.40, 14.84),
    (2.20, 15.44),
    (1.96, 15.74),
    (1.96, 16.08),
    (2.12, 16.26),
    (2.46, 16.62),
    (2.66, 16.62),
    (2.68, 16.46),
    (4.24, 18.24),
    (4.30, 18.40),
    (4.24, 18.82),
    (4.10, 19.10),
    (3.84, 19.32),
    (1.60, 18.90),
    (1.60, 18.46),
    (1.30, 17.72),
    (1.10, 17.72),
    (1.08, 17.86),
    (0.28, 17.86),
    (0.26, 17.72),
    (0.06, 17.72),
    (0.00, 17.90),
    (-0.06, 17.72),
    (-0.26, 17.72),
    (-0.28, 17.86),
    (-1.08, 17.86),
    (-1.10, 17.72),
    (-1.30, 17.72),
    (-1.60, 18.46),
    (-1.60, 18.90),
    (-3.84, 19.32),
    (-4.10, 19.10),
    (-4.24, 18.82),
    (-4.30, 18.40),
    (-4.24, 18.24),
    (-2.68, 16.46),
    (-2.66, 16.62),
    (-2.46, 16.62),
    (-2.12, 16.26),
    (-1.96, 16.08),
    (-1.96, 15.74),
    (-2.20, 15.44),
    (-2.40, 14.84),
    (-4.06, 14.84),
    (-5.86, 15.20),
    (-6.50, 13.90),
    (-6.50, 13.70),
    (-6.18, 13.28),
    (-3.50, 10.64),
    (-3.50, 10.08),
    (-3.28, 10.08),
    (-3.26, 9.98),
    (-2.92, 10.06),
    (-2.52, 9.68),
    (-2.46, 8.72),
    (-2.30, 7.90),
    (-2.08, 7.36),
    (-1.78, 7.02),
    (-1.62, 7.02),
    (-1.58, 6.92),
    (-1.42, 5.22),
    (-0.68, 5.20),
    (-0.62, 3.00),
    (-0.52, 2.16),
    (-0.34, 1.10),
];
/// aircraft_008 (tools/models/aircraft.py `f4e`) seen from above: half span 5.86 m, length
/// 19.14 m.
const F4_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.02, 0.66),
    (0.34, 1.36),
    (0.48, 2.12),
    (0.60, 3.66),
    (0.62, 5.34),
    (0.78, 5.36),
    (0.78, 6.16),
    (1.34, 6.22),
    (1.38, 7.54),
    (2.08, 8.42),
    (2.52, 8.52),
    (2.54, 9.02),
    (3.38, 10.08),
    (3.62, 10.12),
    (3.62, 10.38),
    (3.76, 10.56),
    (3.84, 10.64),
    (4.06, 10.62),
    (5.86, 13.04),
    (5.86, 14.26),
    (1.64, 13.24),
    (1.24, 13.26),
    (1.04, 14.20),
    (1.08, 15.30),
    (0.62, 15.40),
    (0.54, 16.30),
    (2.42, 18.26),
    (2.42, 18.90),
    (0.22, 18.60),
    (0.00, 19.14),
    (-0.22, 18.60),
    (-2.42, 18.90),
    (-2.42, 18.26),
    (-0.54, 16.30),
    (-0.62, 15.40),
    (-1.08, 15.30),
    (-1.04, 14.20),
    (-1.24, 13.26),
    (-1.64, 13.24),
    (-5.86, 14.26),
    (-5.86, 13.04),
    (-4.06, 10.62),
    (-3.84, 10.64),
    (-3.76, 10.56),
    (-3.62, 10.38),
    (-3.62, 10.12),
    (-3.38, 10.08),
    (-2.54, 9.02),
    (-2.52, 8.52),
    (-2.08, 8.42),
    (-1.38, 7.54),
    (-1.34, 6.22),
    (-0.78, 6.16),
    (-0.78, 5.36),
    (-0.62, 5.34),
    (-0.60, 3.66),
    (-0.48, 2.12),
    (-0.34, 1.36),
    (-0.02, 0.66),
];
/// aircraft_005 (tools/models/aircraft.py `f14`) seen from above, its wings forward: half span
/// 9.64 m, length 19.12 m. (Measured points: 3.14 and 6.28 are not pi and tau.)
#[allow(clippy::approx_constant)]
const F14_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.00, 0.32),
    (0.16, 0.58),
    (0.40, 1.32),
    (0.64, 2.68),
    (0.76, 3.90),
    (0.78, 5.86),
    (1.00, 6.28),
    (1.66, 6.30),
    (2.48, 8.66),
    (2.70, 8.68),
    (2.72, 8.48),
    (2.96, 8.48),
    (3.02, 9.16),
    (3.14, 9.18),
    (3.18, 10.64),
    (8.86, 12.90),
    (9.44, 13.34),
    (9.64, 13.80),
    (9.64, 14.20),
    (9.56, 14.20),
    (2.22, 13.72),
    (2.20, 15.06),
    (4.40, 17.94),
    (4.78, 18.32),
    (4.78, 18.82),
    (4.42, 18.96),
    (2.08, 17.76),
    (1.88, 17.76),
    (1.70, 17.84),
    (1.68, 18.94),
    (1.54, 18.40),
    (0.88, 18.36),
    (0.78, 17.76),
    (0.56, 17.74),
    (0.50, 19.12),
    (0.00, 19.12),
    (-0.50, 19.12),
    (-0.56, 17.74),
    (-0.78, 17.76),
    (-0.88, 18.36),
    (-1.54, 18.40),
    (-1.68, 18.94),
    (-1.70, 17.84),
    (-1.88, 17.76),
    (-2.08, 17.76),
    (-4.42, 18.96),
    (-4.78, 18.82),
    (-4.78, 18.32),
    (-4.40, 17.94),
    (-2.20, 15.06),
    (-2.22, 13.72),
    (-9.56, 14.20),
    (-9.64, 14.20),
    (-9.64, 13.80),
    (-9.44, 13.34),
    (-8.86, 12.90),
    (-3.18, 10.64),
    (-3.14, 9.18),
    (-3.02, 9.16),
    (-2.96, 8.48),
    (-2.72, 8.48),
    (-2.70, 8.68),
    (-2.48, 8.66),
    (-1.66, 6.30),
    (-1.00, 6.28),
    (-0.78, 5.86),
    (-0.76, 3.90),
    (-0.64, 2.68),
    (-0.40, 1.32),
    (-0.16, 0.58),
    (-0.00, 0.32),
];
/// aircraft_027 (tools/models/aircraft.py `a6`) seen from above: half span 8.12 m, length
/// 16.36 m.
const A6_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.28, 0.12),
    (0.66, 0.66),
    (0.82, 1.12),
    (0.94, 2.18),
    (1.22, 2.20),
    (1.24, 2.26),
    (1.36, 4.00),
    (1.98, 4.80),
    (7.96, 7.94),
    (8.12, 8.28),
    (8.12, 9.26),
    (8.04, 9.30),
    (1.26, 8.58),
    (1.26, 9.08),
    (0.82, 9.14),
    (0.50, 12.84),
    (2.92, 14.42),
    (3.24, 14.94),
    (3.24, 15.34),
    (2.92, 15.40),
    (0.54, 14.76),
    (0.30, 14.76),
    (0.00, 16.36),
    (-0.30, 14.76),
    (-0.54, 14.76),
    (-2.92, 15.40),
    (-3.24, 15.34),
    (-3.24, 14.94),
    (-2.92, 14.42),
    (-0.50, 12.84),
    (-0.82, 9.14),
    (-1.26, 9.08),
    (-1.26, 8.58),
    (-8.04, 9.30),
    (-8.12, 9.26),
    (-8.12, 8.28),
    (-7.96, 7.94),
    (-1.98, 4.80),
    (-1.36, 4.00),
    (-1.24, 2.26),
    (-1.22, 2.20),
    (-0.94, 2.18),
    (-0.82, 1.12),
    (-0.66, 0.66),
    (-0.28, 0.12),
];
/// aircraft_029 (tools/models/aircraft.py `f111`) seen from above, its wings forward: half span
/// 9.48 m, length 23.66 m.
const F111_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.00, 0.76),
    (0.26, 1.52),
    (0.60, 3.54),
    (0.78, 5.76),
    (0.82, 7.80),
    (2.44, 12.26),
    (9.22, 14.22),
    (9.48, 14.46),
    (9.48, 15.68),
    (1.80, 15.38),
    (1.66, 17.48),
    (4.46, 21.88),
    (3.48, 22.56),
    (1.94, 22.14),
    (1.72, 22.14),
    (1.70, 22.26),
    (1.40, 22.26),
    (1.38, 21.66),
    (0.30, 21.66),
    (0.20, 23.30),
    (0.00, 23.66),
    (-0.20, 23.30),
    (-0.30, 21.66),
    (-1.38, 21.66),
    (-1.40, 22.26),
    (-1.70, 22.26),
    (-1.72, 22.14),
    (-1.94, 22.14),
    (-3.48, 22.56),
    (-4.46, 21.88),
    (-1.66, 17.48),
    (-1.80, 15.38),
    (-9.48, 15.68),
    (-9.48, 14.46),
    (-9.22, 14.22),
    (-2.44, 12.26),
    (-0.82, 7.80),
    (-0.78, 5.76),
    (-0.60, 3.54),
    (-0.26, 1.52),
    (-0.00, 0.76),
];
static F111_LAYOUT: Layout =
    Layout { outline: F111_OUTLINE, half_span: 9.48, length: 23.66, hardpoints: &F111_STATIONS };
static A6_LAYOUT: Layout =
    Layout { outline: A6_OUTLINE, half_span: 8.12, length: 16.36, hardpoints: &A6_STATIONS };
static F4_LAYOUT: Layout =
    Layout { outline: F4_OUTLINE, half_span: 5.86, length: 19.14, hardpoints: &F4_STATIONS };
static F15E_LAYOUT: Layout =
    Layout { outline: F15E_OUTLINE, half_span: 6.50, length: 19.32, hardpoints: &F15E_STATIONS };
static F14_LAYOUT: Layout =
    Layout { outline: F14_OUTLINE, half_span: 9.64, length: 19.12, hardpoints: &F14_STATIONS };
/// The EA-18G's stations 2 to 10 (its wingtips hold the ALQ-218 receivers): the ALQ-99 pods on
/// the centreline and the middle wing pylons, HARMs and MALDs outboard, AMRAAMs on the
/// nacelles, tanks inboard.
const EA18G_OUTER: [u8; 4] = [0, 1, 2, MALD];
const EA18G_WING: [u8; 6] = [1, 2, 17, JSOW, MALD, ALQ99];
const EA18G_INNER: [u8; 5] = [1, 2, 17, MALD, ALQ99];
const EA18G_CENTRE: [u8; 2] = [17, ALQ99];
static EA18G_STATIONS: [Hardpoint; 9] = [
    pylon("hardpoint-station-2-left-outer-wing", "2", -4.60, 11.75, Some(8), &EA18G_OUTER),
    pylon("hardpoint-station-3-left-wing", "3", -3.45, 11.40, Some(7), &EA18G_WING),
    pylon("hardpoint-station-4-left-inner-wing", "4", -2.30, 11.10, Some(6), &EA18G_INNER),
    pylon("hardpoint-a10-5-left-fuselage", "5", -0.85, 9.90, Some(5), &FA18E_NACELLE),
    pylon("hardpoint-a10-6-centreline", "6", 0.00, 10.60, None, &EA18G_CENTRE),
    pylon("hardpoint-a10-7-right-fuselage", "7", 0.85, 9.90, Some(3), &FA18E_NACELLE),
    pylon("hardpoint-fa18e-8-right-inner-wing", "8", 2.30, 11.10, Some(2), &EA18G_INNER),
    pylon("hardpoint-a10-9-right-wing", "9", 3.45, 11.40, Some(1), &EA18G_WING),
    pylon("hardpoint-fa18e-10-right-outer-wing", "10", 4.60, 11.75, Some(0), &EA18G_OUTER),
];
static EA18G_LAYOUT: Layout =
    Layout { outline: FA18E_OUTLINE, half_span: 6.80, length: 18.14, hardpoints: &EA18G_STATIONS };
static F22_LAYOUT: Layout =
    Layout { outline: F22_OUTLINE, half_span: 6.76, length: 18.62, hardpoints: &F22_STATIONS };
static F35C_LAYOUT: Layout =
    Layout { outline: F35C_OUTLINE, half_span: 6.55, length: 15.67, hardpoints: &F35C_STATIONS };
static TORNADO_LAYOUT: Layout = Layout {
    outline: TORNADO_OUTLINE,
    half_span: 6.98,
    length: 17.04,
    hardpoints: &TORNADO_STATIONS,
};
/// The AH-1Z's stations 1 (left wingtip rail) to 6 (right wingtip rail).
static AH1Z_STATIONS: [Hardpoint; 6] = [
    pylon("hardpoint-station-1-left-wingtip-rail", "1", -2.30, 5.6, Some(5), &RAIL_MISSILES),
    pylon("hardpoint-station-2-left-outer-pylon", "2", -1.75, 5.5, Some(4), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-3-left-inner-pylon", "3", -1.05, 5.4, Some(3), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-4-right-inner-pylon", "4", 1.05, 5.4, Some(2), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-5-right-outer-pylon", "5", 1.75, 5.5, Some(1), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-6-right-wingtip-rail", "6", 2.30, 5.6, Some(0), &RAIL_MISSILES),
];
/// aircraft_079 (tools/models/aircraft.py `fa18e`) seen from above: half span 6.80 m, length
/// 18.14 m.
const FA18E_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.26, 0.58),
    (0.36, 1.10),
    (0.52, 4.36),
    (1.34, 5.98),
    (1.86, 8.08),
    (1.92, 9.04),
    (4.68, 10.40),
    (4.88, 10.40),
    (6.50, 11.28),
    (6.72, 11.26),
    (6.72, 10.28),
    (6.80, 10.28),
    (6.80, 13.20),
    (1.34, 13.44),
    (1.34, 13.64),
    (1.88, 14.82),
    (1.88, 15.00),
    (3.70, 16.88),
    (3.70, 17.94),
    (3.16, 18.14),
    (1.14, 17.08),
    (0.92, 17.08),
    (0.90, 17.28),
    (0.16, 17.28),
    (0.12, 16.40),
    (0.00, 16.38),
    (-0.12, 16.40),
    (-0.16, 17.28),
    (-0.90, 17.28),
    (-0.92, 17.08),
    (-1.14, 17.08),
    (-3.16, 18.14),
    (-3.70, 17.94),
    (-3.70, 16.88),
    (-1.88, 15.00),
    (-1.88, 14.82),
    (-1.34, 13.64),
    (-1.34, 13.44),
    (-6.80, 13.20),
    (-6.80, 10.28),
    (-6.72, 10.28),
    (-6.72, 11.26),
    (-6.50, 11.28),
    (-4.88, 10.40),
    (-4.68, 10.40),
    (-1.92, 9.04),
    (-1.86, 8.08),
    (-1.34, 5.98),
    (-0.52, 4.36),
    (-0.36, 1.10),
    (-0.26, 0.58),
];
static FA18E_LAYOUT: Layout =
    Layout { outline: FA18E_OUTLINE, half_span: 6.80, length: 18.14, hardpoints: &FA18E_STATIONS };
static RAFALE_LAYOUT: Layout = Layout {
    outline: RAFALE_OUTLINE,
    half_span: 5.40,
    length: 15.32,
    hardpoints: &RAFALE_STATIONS,
};
static TYPHOON_LAYOUT: Layout = Layout {
    outline: TYPHOON_OUTLINE,
    half_span: 5.44,
    length: 15.92,
    hardpoints: &TYPHOON_STATIONS,
};
/// aircraft_205 seen from above: half span 5.44 m, length 15.92 m.
const TYPHOON_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.30, 0.90),
    (0.56, 2.78),
    (2.02, 3.92),
    (2.02, 4.48),
    (1.02, 4.22),
    (0.80, 4.24),
    (0.82, 5.58),
    (0.92, 5.72),
    (0.98, 6.26),
    (1.16, 6.50),
    (1.16, 6.78),
    (1.32, 6.98),
    (1.52, 6.98),
    (1.58, 7.32),
    (3.28, 9.46),
    (3.42, 9.48),
    (3.42, 9.64),
    (4.12, 10.52),
    (4.42, 10.58),
    (4.44, 10.92),
    (5.28, 11.98),
    (5.44, 12.00),
    (5.44, 13.58),
    (1.00, 13.88),
    (0.94, 14.84),
    (0.76, 15.92),
    (0.18, 15.92),
    (0.16, 15.84),
    (0.00, 15.84),
    (-0.16, 15.84),
    (-0.18, 15.92),
    (-0.76, 15.92),
    (-0.94, 14.84),
    (-1.00, 13.88),
    (-5.44, 13.58),
    (-5.44, 12.00),
    (-5.28, 11.98),
    (-4.44, 10.92),
    (-4.42, 10.58),
    (-4.12, 10.52),
    (-3.42, 9.64),
    (-3.42, 9.48),
    (-3.28, 9.46),
    (-1.58, 7.32),
    (-1.52, 6.98),
    (-1.32, 6.98),
    (-1.16, 6.78),
    (-1.16, 6.50),
    (-0.98, 6.26),
    (-0.92, 5.72),
    (-0.82, 5.58),
    (-0.80, 4.24),
    (-1.02, 4.22),
    (-2.02, 4.48),
    (-2.02, 3.92),
    (-0.56, 2.78),
    (-0.30, 0.90),
];
/// aircraft_200 seen from above: half span 5.12 m, length 15.32 m.
const RAFALE_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.34, 1.30),
    (0.56, 1.32),
    (0.60, 1.16),
    (0.68, 1.22),
    (0.74, 1.68),
    (0.58, 2.08),
    (0.60, 2.42),
    (1.06, 4.16),
    (1.34, 4.68),
    (1.48, 4.74),
    (1.48, 5.16),
    (2.70, 6.42),
    (2.70, 7.12),
    (1.92, 6.82),
    (1.68, 6.84),
    (1.70, 7.74),
    (2.90, 9.08),
    (3.10, 9.08),
    (3.12, 8.96),
    (3.24, 8.96),
    (3.24, 9.46),
    (4.78, 11.16),
    (4.98, 11.16),
    (5.00, 10.96),
    (5.12, 10.96),
    (5.12, 13.42),
    (4.90, 13.42),
    (4.88, 13.28),
    (4.44, 13.28),
    (1.70, 13.48),
    (1.66, 14.74),
    (1.64, 14.84),
    (1.48, 14.86),
    (1.44, 15.12),
    (0.50, 15.12),
    (0.42, 14.72),
    (0.12, 14.68),
    (0.10, 15.32),
    (0.00, 15.32),
    (-0.10, 15.32),
    (-0.12, 14.68),
    (-0.42, 14.72),
    (-0.50, 15.12),
    (-1.44, 15.12),
    (-1.48, 14.86),
    (-1.64, 14.84),
    (-1.66, 14.74),
    (-1.70, 13.48),
    (-4.44, 13.28),
    (-4.88, 13.28),
    (-4.90, 13.42),
    (-5.12, 13.42),
    (-5.12, 10.96),
    (-5.00, 10.96),
    (-4.98, 11.16),
    (-4.78, 11.16),
    (-3.24, 9.46),
    (-3.24, 8.96),
    (-3.12, 8.96),
    (-3.10, 9.08),
    (-2.90, 9.08),
    (-1.70, 7.74),
    (-1.68, 6.84),
    (-1.92, 6.82),
    (-2.70, 7.12),
    (-2.70, 6.42),
    (-1.48, 5.16),
    (-1.48, 4.74),
    (-1.34, 4.68),
    (-1.06, 4.16),
    (-0.60, 2.42),
    (-0.58, 2.08),
    (-0.74, 1.68),
    (-0.68, 1.22),
    (-0.60, 1.16),
    (-0.56, 1.32),
    (-0.34, 1.30),
];
/// aircraft_075 (tools/models/aircraft.py `f22`) seen from above, the bays shut: half span 6.76
/// m, length 18.62 m.
const F35C_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.44, 1.02),
    (0.76, 3.74),
    (0.94, 4.50),
    (1.18, 4.52),
    (1.46, 4.24),
    (1.64, 4.56),
    (1.76, 7.10),
    (4.66, 9.10),
    (4.88, 9.08),
    (4.88, 8.68),
    (5.00, 8.54),
    (5.04, 9.34),
    (6.52, 10.36),
    (6.52, 11.78),
    (2.42, 12.82),
    (2.46, 13.08),
    (3.96, 14.10),
    (3.96, 15.10),
    (0.98, 15.64),
    (0.70, 13.80),
    (0.48, 13.78),
    (0.36, 14.04),
    (0.00, 14.04),
    (-0.36, 14.04),
    (-0.48, 13.78),
    (-0.70, 13.80),
    (-0.98, 15.64),
    (-3.96, 15.10),
    (-3.96, 14.10),
    (-2.46, 13.08),
    (-2.42, 12.82),
    (-6.52, 11.78),
    (-6.52, 10.36),
    (-5.04, 9.34),
    (-5.00, 8.54),
    (-4.88, 8.68),
    (-4.88, 9.08),
    (-4.66, 9.10),
    (-1.76, 7.10),
    (-1.64, 4.56),
    (-1.46, 4.24),
    (-1.18, 4.52),
    (-0.94, 4.50),
    (-0.76, 3.74),
    (-0.44, 1.02),
];
const F22_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.48, 1.10),
    (0.70, 2.08),
    (0.92, 4.82),
    (1.88, 5.60),
    (2.08, 7.48),
    (2.08, 8.30),
    (6.76, 12.38),
    (6.76, 13.62),
    (6.04, 14.28),
    (5.90, 14.38),
    (3.42, 15.16),
    (3.42, 15.38),
    (4.56, 16.84),
    (4.56, 18.14),
    (2.82, 18.62),
    (1.30, 17.34),
    (1.08, 17.36),
    (1.08, 17.64),
    (1.04, 17.58),
    (0.78, 17.64),
    (0.72, 17.58),
    (0.46, 17.64),
    (0.18, 17.58),
    (0.04, 17.66),
    (0.00, 17.86),
    (-0.04, 17.66),
    (-0.18, 17.58),
    (-0.46, 17.64),
    (-0.72, 17.58),
    (-0.78, 17.64),
    (-1.04, 17.58),
    (-1.08, 17.64),
    (-1.08, 17.36),
    (-1.30, 17.34),
    (-2.82, 18.62),
    (-4.56, 18.14),
    (-4.56, 16.84),
    (-3.42, 15.38),
    (-3.42, 15.16),
    (-5.90, 14.38),
    (-6.04, 14.28),
    (-6.76, 13.62),
    (-6.76, 12.38),
    (-2.08, 8.30),
    (-2.08, 7.48),
    (-1.88, 5.60),
    (-0.92, 4.82),
    (-0.70, 2.08),
    (-0.48, 1.10),
];
/// aircraft_047 (tools/models/aircraft.py `harrier`) seen from above: half span 4.46 m, length
/// 14.52 m.
const AV8B_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.50, 1.40),
    (0.56, 3.62),
    (1.20, 3.68),
    (1.22, 4.92),
    (1.14, 6.04),
    (4.46, 8.46),
    (4.46, 9.28),
    (3.34, 9.24),
    (3.32, 9.42),
    (3.22, 9.42),
    (3.18, 9.22),
    (2.70, 9.22),
    (2.60, 10.16),
    (2.48, 9.80),
    (2.46, 9.20),
    (0.66, 9.16),
    (0.32, 11.96),
    (2.08, 13.30),
    (2.08, 13.80),
    (0.14, 13.44),
    (0.10, 14.32),
    (0.00, 14.52),
    (-0.10, 14.32),
    (-0.14, 13.44),
    (-2.08, 13.80),
    (-2.08, 13.30),
    (-0.32, 11.96),
    (-0.66, 9.16),
    (-2.46, 9.20),
    (-2.48, 9.80),
    (-2.60, 10.16),
    (-2.70, 9.22),
    (-3.18, 9.22),
    (-3.22, 9.42),
    (-3.32, 9.42),
    (-3.34, 9.24),
    (-4.46, 9.28),
    (-4.46, 8.46),
    (-1.14, 6.04),
    (-1.22, 4.92),
    (-1.20, 3.68),
    (-0.56, 3.62),
    (-0.50, 1.40),
];
const SIDEWINDER: [u8; 1] = [0];
/// The AV-8B's and the AH-1Z's missile rails: a Sidewinder, or the Sidearm built from one.
const RAIL_MISSILES: [u8; 2] = [0, SIDEARM];
/// An attack helicopter's wing pylon: a Hellfire launcher or a 19-tube rocket pod.
const ATTACK_PYLON: [u8; 3] = [HELLFIRE, HYDRA, APKWS];
const POD_19: [(u8, u8); 2] = [(HYDRA, 19), (APKWS, 19)];

static AH1Z_LAYOUT: Layout =
    Layout { outline: AH1Z_OUTLINE, half_span: 2.32, length: 15.16, hardpoints: &AH1Z_STATIONS };
/// The AH-64's stations 1 (left wingtip) to 6 (right wingtip): the Stinger launchers (or a
/// Sidearm's rail) on the tips, M299 launchers of four Hellfires on the four wing pylons.
static AH64_STATIONS: [Hardpoint; 6] = [
    pylon("hardpoint-station-1-left-wingtip-rail", "1", -2.70, 4.7, Some(5), &APACHE_TIP)
        .carrying(&STINGER_PAIR),
    pylon("hardpoint-station-2-left-outer-pylon", "2", -2.35, 4.6, Some(4), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-3-left-inner-pylon", "3", -1.62, 4.6, Some(3), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-4-right-inner-pylon", "4", 1.62, 4.6, Some(2), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-5-right-outer-pylon", "5", 2.35, 4.6, Some(1), &ATTACK_PYLON)
        .carrying(&POD_19),
    pylon("hardpoint-station-6-right-wingtip-rail", "6", 2.70, 4.7, Some(0), &APACHE_TIP)
        .carrying(&STINGER_PAIR),
];
/// The AH-64's wingtips: the Stinger launcher, or a rail with a Sidearm.
const APACHE_TIP: [u8; 2] = [STINGER, SIDEARM];
const STINGER_PAIR: [(u8, u8); 1] = [(STINGER, 2)];
static AH64_LAYOUT: Layout =
    Layout { outline: AH64_OUTLINE, half_span: 2.66, length: 15.04, hardpoints: &AH64_STATIONS };
/// aircraft_077 (tools/models/apache.py) seen from above, without its rotors: half span 2.66
/// m, length 15.04 m.
const AH64_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.14, 0.12),
    (0.12, 0.60),
    (0.34, 0.62),
    (0.42, 0.96),
    (0.80, 1.62),
    (0.82, 2.78),
    (0.88, 2.80),
    (0.82, 3.46),
    (1.06, 3.48),
    (1.06, 4.14),
    (0.88, 4.16),
    (0.82, 4.56),
    (1.34, 4.58),
    (1.40, 3.96),
    (1.50, 4.22),
    (1.72, 4.22),
    (1.78, 3.96),
    (1.88, 4.12),
    (2.08, 4.12),
    (2.16, 3.96),
    (2.24, 4.22),
    (2.44, 4.22),
    (2.54, 3.96),
    (2.60, 4.56),
    (2.66, 4.58),
    (2.66, 5.54),
    (2.60, 5.60),
    (1.50, 5.56),
    (1.32, 5.62),
    (1.26, 7.62),
    (1.22, 7.68),
    (0.68, 7.70),
    (0.42, 9.42),
    (0.24, 13.52),
    (1.68, 13.56),
    (1.68, 14.54),
    (0.04, 14.58),
    (0.00, 15.04),
    (-0.04, 14.58),
    (-1.68, 14.54),
    (-1.68, 13.56),
    (-0.24, 13.52),
    (-0.42, 9.42),
    (-0.68, 7.70),
    (-1.22, 7.68),
    (-1.26, 7.62),
    (-1.32, 5.62),
    (-1.50, 5.56),
    (-2.60, 5.60),
    (-2.66, 5.54),
    (-2.66, 4.58),
    (-2.60, 4.56),
    (-2.54, 3.96),
    (-2.44, 4.22),
    (-2.24, 4.22),
    (-2.16, 3.96),
    (-2.08, 4.12),
    (-1.88, 4.12),
    (-1.78, 3.96),
    (-1.72, 4.22),
    (-1.50, 4.22),
    (-1.40, 3.96),
    (-1.34, 4.58),
    (-0.82, 4.56),
    (-0.88, 4.16),
    (-1.06, 4.14),
    (-1.06, 3.48),
    (-0.82, 3.46),
    (-0.88, 2.80),
    (-0.82, 2.78),
    (-0.80, 1.62),
    (-0.42, 0.96),
    (-0.34, 0.62),
    (-0.12, 0.60),
    (-0.14, 0.12),
];
/// The RAH-66's bay doors, left and right: each swings up and out with three Hellfires, six
/// Stingers or a Sidearm on its inside.
static RAH66_STATIONS: [Hardpoint; 2] =
    [door("Left bay door", "L", -1.0, 1), door("Right bay door", "R", 1.0, 0)];

const fn door(name: &'static str, label: &'static str, x: f32, mirror: usize) -> Hardpoint {
    Hardpoint {
        name,
        label,
        pos: (x, 5.3),
        bay: true,
        fantasy: false,
        mirror: Some(mirror),
        loads: &[HELLFIRE, STINGER, SIDEARM],
        qty: &[(HELLFIRE, 3), (STINGER, 6), (SIDEARM, 1)],
        excludes: &[],
        takes: &[],
    }
}

static RAH66_LAYOUT: Layout =
    Layout { outline: RAH66_OUTLINE, half_span: 1.58, length: 13.44, hardpoints: &RAH66_STATIONS };
/// The OH-58D's universal weapons pylons, left and right: two Hellfires, two Stingers or a
/// .50 cal machine gun pod each, or none (the pylon left off).
static OH58_STATIONS: [Hardpoint; 2] = [
    Hardpoint {
        name: "hardpoint-oh58-left-pylon",
        label: "L",
        pos: (-1.36, 3.04),
        bay: false,
        fantasy: false,
        mirror: Some(1),
        loads: &OH58_LOADS,
        qty: &[(HELLFIRE, 2), (STINGER, 2), (GUN_POD, 1), (HYDRA, 7), (APKWS, 7)],
        excludes: &[],
        takes: &[],
    },
    Hardpoint {
        name: "hardpoint-oh58-right-pylon",
        label: "R",
        pos: (1.36, 3.04),
        bay: false,
        fantasy: false,
        mirror: Some(0),
        loads: &OH58_LOADS,
        qty: &[(HELLFIRE, 2), (STINGER, 2), (GUN_POD, 1), (HYDRA, 7), (APKWS, 7)],
        excludes: &[],
        takes: &[],
    },
];
const OH58_LOADS: [u8; 5] = [HELLFIRE, STINGER, GUN_POD, HYDRA, APKWS];

static OH58_LAYOUT: Layout =
    Layout { outline: OH58_OUTLINE, half_span: 1.40, length: 10.32, hardpoints: &OH58_STATIONS };
/// The UH-60A carries troops, no stores.
/// The MH-60R's weapons pylons behind the cabin door: the four-rail Hellfire launcher outboard
/// on the left, a torpedo under each inner station (the right outer one carries the MAD's
/// towed body, not a store).
static MH60R_STATIONS: [Hardpoint; 3] = [
    Hardpoint {
        name: "hardpoint-mh60r-left-outer",
        label: "LO",
        pos: (-2.08, 5.87),
        bay: false,
        fantasy: false,
        mirror: None,
        loads: &[HELLFIRE],
        qty: &[(HELLFIRE, 4)],
        excludes: &[],
        takes: &[],
    },
    Hardpoint {
        name: "hardpoint-mh60r-left-inner",
        label: "LI",
        pos: (-1.55, 5.87),
        bay: false,
        fantasy: false,
        mirror: Some(2),
        loads: &[MK54],
        qty: &[(MK54, 1)],
        excludes: &[],
        takes: &[],
    },
    Hardpoint {
        name: "hardpoint-mh60r-right-inner",
        label: "RI",
        pos: (1.55, 5.87),
        bay: false,
        fantasy: false,
        mirror: Some(1),
        loads: &[MK54],
        qty: &[(MK54, 1)],
        excludes: &[],
        takes: &[],
    },
];
static MH60R_LAYOUT: Layout =
    Layout { outline: UH60_OUTLINE, half_span: 2.30, length: 15.1, hardpoints: &MH60R_STATIONS };
static UH60_LAYOUT: Layout =
    Layout { outline: UH60_OUTLINE, half_span: 2.16, length: 15.1, hardpoints: &[] };
/// The CH-47 slings cargo, no stores.
/// The CH-47's cabin: a stick of paratroopers (an insertion it drops rather than lands).
static CH47_STATIONS: [Hardpoint; 1] = [Hardpoint {
    name: "hardpoint-ch47-cabin",
    label: "CABIN",
    pos: (0.0, 8.0),
    bay: true,
    fantasy: false,
    mirror: None,
    loads: &[PARA],
    qty: &[(PARA, 1)],
    excludes: &[],
    takes: &[],
}];
static CH47_LAYOUT: Layout =
    Layout { outline: CH47_OUTLINE, half_span: 1.94, length: 15.84, hardpoints: &CH47_STATIONS };

/// The C-5 carries its cargo inside: the airdrop pallets in the hold, dropped over the ramp.
static C5_STATIONS: [Hardpoint; 1] = [Hardpoint {
    name: "hardpoint-c5-hold",
    label: "HOLD",
    pos: (0.0, 40.0),
    bay: true,
    fantasy: false,
    mirror: None,
    loads: &[18, PARA],
    qty: &[(18, 4), (PARA, 2)],
    excludes: &[],
    takes: &[],
}];
static C5_LAYOUT: Layout =
    Layout { outline: C5_OUTLINE, half_span: 33.98, length: 75.36, hardpoints: &C5_STATIONS };

/// The AC-130's guns are fixed in its cabin: no stores.
static AC130_LAYOUT: Layout =
    Layout { outline: C130_OUTLINE, half_span: 20.28, length: 29.90, hardpoints: &[] };

/// The HMMWV M1151 seen from above (half, tools/models/humvee.py): the bumper, the hood
/// widening to the fenders, the cab with its mirrors, the rear deck.
const HUMVEE_OUTLINE: &[(f32, f32)] = &[
    (0.00, 0.00),
    (0.95, 0.02),
    (1.07, 0.12),
    (1.09, 1.40),
    (1.16, 1.48),
    (1.16, 1.60),
    (1.09, 1.62),
    (1.09, 4.85),
    (1.03, 4.93),
    (0.00, 4.93),
];

/// The HMMWV's M2 is in its turret: no stores.
static HUMVEE_LAYOUT: Layout =
    Layout { outline: HUMVEE_OUTLINE, half_span: 1.16, length: 4.93, hardpoints: &[] };

/// A campaign insertion's mission (the C-5 and CH-47 drop paratroopers on it).
fn insertion(m: &Mission) -> bool {
    m.primary.type_name == "INSERTION"
}

/// The hardpoints of an aircraft (the F-117A's real two bays, the Retro F-117's four).
pub fn layout(aircraft: AircraftKind) -> &'static Layout {
    match aircraft {
        AircraftKind::F117 => &F117_REAL_LAYOUT,
        AircraftKind::F117Retro => &F117_FANTASY_LAYOUT,
        AircraftKind::F16 => &F16_LAYOUT,
        AircraftKind::Tornado => &TORNADO_LAYOUT,
        AircraftKind::A10 => &A10_LAYOUT,
        AircraftKind::AV8B => &AV8B_LAYOUT,
        AircraftKind::F22 => &F22_LAYOUT,
        AircraftKind::F35C => &F35C_LAYOUT,
        AircraftKind::Rafale => &RAFALE_LAYOUT,
        AircraftKind::Typhoon => &TYPHOON_LAYOUT,
        AircraftKind::FA18E => &FA18E_LAYOUT,
        AircraftKind::EA18G => &EA18G_LAYOUT,
        AircraftKind::A6 => &A6_LAYOUT,
        AircraftKind::F14 => &F14_LAYOUT,
        AircraftKind::F111 => &F111_LAYOUT,
        AircraftKind::F4E => &F4_LAYOUT,
        AircraftKind::F15E => &F15E_LAYOUT,
        AircraftKind::UH60 => &UH60_LAYOUT,
        AircraftKind::MH60R => &MH60R_LAYOUT,
        AircraftKind::AH1Z => &AH1Z_LAYOUT,
        AircraftKind::AH64 => &AH64_LAYOUT,
        AircraftKind::RAH66 => &RAH66_LAYOUT,
        AircraftKind::OH58 => &OH58_LAYOUT,
        AircraftKind::CH47 => &CH47_LAYOUT,
        AircraftKind::C5 => &C5_LAYOUT,
        AircraftKind::AC130 => &AC130_LAYOUT,
        AircraftKind::Humvee => &HUMVEE_LAYOUT,
    }
}

/// The mission is briefed with its camera or special equipment (a photograph, a drop): its
/// stores are the briefed ones, not the player's own (`PlannedLoadout::remembered`).
pub(crate) fn needs_equipment(m: &Mission) -> bool {
    m.loadout.bays.iter().any(|b| b.weapon == 16 || b.weapon == 18)
}

/// Weapon type `w` is carried in the mission's era (`era::carries`).
fn in_era(m: &Mission, w: u8) -> bool {
    crate::era::carries(m.settings.era, m.settings.any_aircraft, w)
}

/// Weapon types the mission has none of (random shortages).
fn out_of_stock(m: &Mission, w: u8) -> bool {
    !AIR_TO_AIR.contains(&w) && m.weapon_unavailable.get(w as usize).is_some_and(|&u| u != 0)
}

/// What an aircraft that cannot carry the briefed air-to-ground weapon `w` takes for its
/// target instead, the best first: a weapon of its kind, then the guided ones before the
/// unguided. Empty for what is no air-to-ground weapon.
fn stand_ins(w: u8) -> &'static [u8] {
    match w {
        // Against ships: the anti-ship missiles, then what hits a point.
        3 | 4 | SLAMER => &[4, 3, SLAMER, 5, JSOW, HAMMER, 6, HELLFIRE, MK84, MK83, 9],
        // Against radars.
        2 | SHRIKE | SIDEARM => {
            &[2, SHRIKE, SIDEARM, 5, JSOW, HAMMER, 6, HELLFIRE, CBU105, 11, 7, 9]
        }
        // Against vehicles and small hard targets.
        5 | HELLFIRE | APKWS | CBU105 => {
            &[5, HELLFIRE, 6, HAMMER, CBU105, APKWS, 11, 7, HYDRA, ZUNI, MK83, 9]
        }
        // Against runways.
        8 | JP233 => &[8, JP233, 6, HAMMER, MK84, MK83, 9],
        // Bombs: the laser-guided one, then the heavier free-fall ones.
        6 | 7 | 9..=15 | MK83 | MK84 | JSOW | HAMMER | HYDRA | ZUNI => {
            &[6, JSOW, HAMMER, 5, MK84, MK83, 9, 10, 11, 7, CBU105]
        }
        _ => &[],
    }
}

/// The weapon flown for the briefed `w` on stations that carry `loads`: `w` itself where one
/// carries it, else the first of its stand-ins one carries and the mission has (None: nothing
/// for it; what is no air-to-ground weapon is left out rather than replaced). `guided`: the
/// stand-ins before `w` itself (an aircraft whose pod guides them).
fn flown_for(m: &Mission, w: u8, loads: &[u8], guided: bool) -> Option<u8> {
    let own = (loads.contains(&w) && in_era(m, w)).then_some(w);
    let other = || {
        stand_ins(w)
            .iter()
            .copied()
            .find(|s| loads.contains(s) && !out_of_stock(m, *s) && in_era(m, *s))
    };
    if guided && !stand_ins(w).is_empty() { other().or(own) } else { own.or_else(other) }
}

/// The stores flown: a weapon type (or nothing) on each hardpoint.
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedLoadout {
    /// The mission it belongs to (`PlannedRoute::key`).
    pub mission: (String, u8, u32),
    pub aircraft: AircraftKind,
    pub stores: Vec<Option<u8>>,
}

/// File the menu hands the loadout to the VR process in (`--loadout`).
pub const LOADOUT_FILE: &str = "loadout.json";

/// The player's own loadouts (`loadouts.json` in the config folder): the stores last flown on
/// each aircraft for each kind of mission, where they were not the briefed ones.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Remembered {
    loadouts: Vec<RememberedLoadout>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct RememberedLoadout {
    aircraft: AircraftKind,
    kind: stealth_mission::MissionKind,
    stores: Vec<Option<u8>>,
}

const REMEMBERED_FILE: &str = "loadouts.json";

impl Remembered {
    fn load() -> Self {
        crate::prefs::load_json(REMEMBERED_FILE).unwrap_or_default()
    }

    fn stores(&self, lo: &PlannedLoadout, m: &Mission) -> Option<&Vec<Option<u8>>> {
        self.loadouts
            .iter()
            .find(|r| r.aircraft == lo.aircraft && r.kind == m.settings.kind)
            .map(|r| &r.stores)
    }

    /// Keeps `lo` for the next missions of its kind on its aircraft; the briefed stores forget
    /// it.
    fn keep(&mut self, lo: &PlannedLoadout, m: &Mission) {
        // A mission's camera or special equipment says nothing of the stores for the next.
        if needs_equipment(m) {
            return;
        }
        self.loadouts.retain(|r| !(r.aircraft == lo.aircraft && r.kind == m.settings.kind));
        if lo.stores != PlannedLoadout::of(m, lo.aircraft).stores {
            self.loadouts.push(RememberedLoadout {
                aircraft: lo.aircraft,
                kind: m.settings.kind,
                stores: lo.stores.clone(),
            });
        }
    }
}

impl PlannedLoadout {
    /// The generator's stores: in the F-117A's bays as they are, on the F-16, the Tornado, the
    /// A-10, the A-6 and the AV-8B each on the first free pair of stations that carries it, and Sidewinders on the free
    /// wingtips or rails; the AH-1Z and the AH-64 full, the RAH-66 with Hellfires in both bays, the OH-58D
    /// with Hellfires on the left and a gun pod on the right.
    pub fn of(m: &Mission, aircraft: AircraftKind) -> Self {
        let lay = layout(aircraft);
        let briefed = m.loadout.bays.iter().take(m.loadout.usable_bays).map(|b| b.weapon as u8);
        let mut stores = vec![None; lay.hardpoints.len()];
        match aircraft {
            AircraftKind::F117 | AircraftKind::F117Retro => {
                for (s, w) in stores.iter_mut().zip(briefed) {
                    *s = Some(w);
                }
            }
            // Sidewinders in the side bays, the first two briefed stores in the main bay.
            AircraftKind::F22 => {
                stores[0] = Some(0);
                stores[3] = Some(0);
                let main: Vec<u8> = briefed.filter(|w| F22_MAIN.contains(w)).take(2).collect();
                for (i, &w) in [1usize, 2].into_iter().zip(main.iter().cycle()) {
                    stores[i] = Some(w);
                }
            }
            // AMRAAMs on the inboard bay stations, the first two briefed stores that fit on the
            // outboard ones (else AMRAAMs too); the wing pylons empty (stealthy).
            AircraftKind::F35C => {
                stores[3] = Some(1);
                stores[4] = Some(1);
                let main: Vec<u8> = briefed.filter(|w| F35C_BAY.contains(w)).take(2).collect();
                for (k, i) in [2usize, 5].into_iter().enumerate() {
                    stores[i] = Some(main.get(k).or(main.first()).copied().unwrap_or(1));
                }
            }
            // MICA IRs on the wingtips and MICA EMs on the fuselage stations whatever the
            // briefing; the camera or a tank on the centreline; the briefed stores on the inner
            // wing pylons first, then the middle ones; air-to-air missiles briefed: MICA EMs on
            // the outer wing pylons.
            AircraftKind::Rafale => {
                stores[0] = Some(MICA_IR);
                stores[10] = Some(MICA_IR);
                stores[4] = Some(MICA_EM);
                stores[6] = Some(MICA_EM);
                let carried: Vec<u8> =
                    lay.hardpoints.iter().flat_map(|h| h.loads).copied().collect();
                let mut briefed: Vec<u8> = briefed.collect();
                briefed.sort_by_key(|w| !matches!(w, 16 | 18));
                let mut pairs = [(3usize, 7usize), (2, 8)].into_iter();
                for w in briefed.into_iter().filter_map(|w| flown_for(m, w, &carried, false)) {
                    if AIR_TO_AIR.contains(&w) {
                        stores[1] = Some(MICA_EM);
                        stores[9] = Some(MICA_EM);
                    } else if matches!(w, 16 | 17) {
                        stores[5].get_or_insert(w);
                    } else if let Some((i, j)) = pairs.next() {
                        stores[i] = Some(w);
                        stores[j] = Some(w);
                    }
                }
            }
            // ASRAAMs on the outer wing pylons and Meteors on the four fuselage stations whatever
            // the briefing (Sidewinders and AMRAAMs before their years); the camera or a tank on
            // the centreline; the briefed stores on the inner wing pylons first, then the third
            // ones; air-to-air missiles briefed: two more on the second wing pylons.
            AircraftKind::Typhoon => {
                let short = if in_era(m, ASRAAM) { ASRAAM } else { 0 };
                let long = if in_era(m, METEOR) { METEOR } else { 1 };
                stores[0] = Some(short);
                stores[12] = Some(short);
                for i in [4, 5, 7, 8] {
                    stores[i] = Some(long);
                }
                let carried: Vec<u8> =
                    lay.hardpoints.iter().flat_map(|h| h.loads).copied().collect();
                let mut briefed: Vec<u8> = briefed.collect();
                briefed.sort_by_key(|w| !matches!(w, 16 | 18));
                let mut pairs = [(3usize, 9usize), (2, 10)].into_iter();
                for w in briefed.into_iter().filter_map(|w| flown_for(m, w, &carried, false)) {
                    if AIR_TO_AIR.contains(&w) {
                        stores[1] = Some(long);
                        stores[11] = Some(long);
                    } else if matches!(w, 16 | 17) {
                        stores[6].get_or_insert(w);
                    } else if let Some((i, j)) = pairs.next() {
                        stores[i] = Some(w);
                        stores[j] = Some(w);
                    }
                }
            }
            AircraftKind::UH60 | AircraftKind::AC130 | AircraftKind::Humvee => {}
            // An insertion: paratroopers to drop on the place (else the cabin is empty: its
            // sling loads are the mission's).
            AircraftKind::CH47 => {
                stores[0] = insertion(m).then_some(PARA);
            }
            // The pallets for an airdrop, paratroopers for an insertion, else an empty hold
            // (the cargo it lands is the mission's, not a store).
            AircraftKind::C5 => {
                stores[0] = if insertion(m) {
                    Some(PARA)
                } else {
                    briefed.into_iter().any(|w| w == 18).then_some(18)
                };
            }
            AircraftKind::OH58 => {
                stores[0] = Some(HELLFIRE);
                stores[1] = Some(GUN_POD);
            }
            // Whatever the briefing: the Sidewinders on the rails, a full launcher of Hellfires
            // on every pylon.
            AircraftKind::AH1Z | AircraftKind::AH64 | AircraftKind::RAH66 | AircraftKind::MH60R => {
                for (s, h) in stores.iter_mut().zip(lay.hardpoints) {
                    *s = h.loads.first().copied();
                }
            }
            // Whatever the briefing: three jammer pods, HARMs outboard, AMRAAMs on the
            // nacelles, tanks inboard.
            AircraftKind::EA18G => {
                for (i, w) in [
                    (0, 2),
                    (1, ALQ99),
                    (2, 17),
                    (3, 1),
                    (4, ALQ99),
                    (5, 1),
                    (6, 17),
                    (7, ALQ99),
                    (8, 2),
                ] {
                    stores[i] = Some(w);
                }
            }
            // The Sidewinders on the shoulder rails, Phoenixes on the glove pylons, the tanks on
            // the nacelles if briefed. In the tunnel (front pair first) the stores for the
            // mission: for a target on the ground or at sea the laser-guided bombs the LANTIRN
            // guides (whatever the briefing's weapon, which is the F-117A's; without them in
            // stock the briefed bombs or the heaviest it carries), the briefed camera; else
            // Phoenixes there too.
            AircraftKind::F14 => {
                stores[0] = Some(0);
                stores[9] = Some(0);
                stores[1] = Some(PHOENIX);
                stores[8] = Some(PHOENIX);
                let briefed: Vec<u8> = briefed.collect();
                if briefed.contains(&17) {
                    stores[2] = Some(17);
                    stores[7] = Some(17);
                }
                let mut tunnel: Vec<u8> = Vec::new();
                for w in briefed.into_iter().filter_map(|w| flown_for(m, w, &F14_TARPS, true)) {
                    if !tunnel.contains(&w) {
                        tunnel.push(w);
                    }
                }
                // (The briefing's own air-to-air missiles say nothing against a strike's
                // bombs: those go first.)
                tunnel.sort_by_key(|w| AIR_TO_AIR.contains(w));
                for (k, (i, j)) in [(3usize, 6usize), (4, 5)].into_iter().enumerate() {
                    let w = tunnel.get(k).or(tunnel.first()).copied().unwrap_or(PHOENIX);
                    // One camera pod (TARPS) on the rear right station.
                    if w == 16 {
                        stores[5] = Some(16);
                        continue;
                    }
                    stores[i] = Some(w);
                    stores[j] = Some(w);
                }
            }
            AircraftKind::F16
            | AircraftKind::FA18E
            | AircraftKind::A6
            | AircraftKind::Tornado
            | AircraftKind::F111
            | AircraftKind::F4E
            | AircraftKind::F15E
            | AircraftKind::A10
            | AircraftKind::AV8B => {
                let tornado = aircraft == AircraftKind::Tornado;
                let phantom = aircraft == AircraftKind::F4E;
                // The F-4E's Sparrows in all four wells, whatever the briefing.
                if phantom {
                    for i in [4, 5, 7, 8] {
                        stores[i] = Some(SPARROW);
                    }
                }
                let strike_eagle = aircraft == AircraftKind::F15E;
                // The F-15E's AMRAAMs on the wing pylons' inner rails, whatever the briefing.
                if strike_eagle {
                    stores[2] = Some(1);
                    stores[12] = Some(1);
                }
                let aardvark = aircraft == AircraftKind::F111;
                let hornet = aircraft == AircraftKind::FA18E;
                let intruder = aircraft == AircraftKind::A6;
                let a10 = aircraft == AircraftKind::A10;
                let harrier = aircraft == AircraftKind::AV8B;
                // The mission's camera or cargo first: its station must not be blocked. (On the
                // F-16 the camera before the cargo: the camera has only the centreline, the
                // cargo the inner wing pylons too.)
                let f16 = aircraft == AircraftKind::F16;
                let mut briefed: Vec<u8> = briefed.collect();
                briefed.sort_by_key(|&w| (!matches!(w, 16 | 18), f16 && w == 18));
                // What this aircraft cannot carry at all: the nearest weapon it can, for the
                // same target.
                let carried: Vec<u8> =
                    lay.hardpoints.iter().flat_map(|h| h.loads).copied().collect();
                let briefed: Vec<u8> =
                    briefed.into_iter().filter_map(|w| flown_for(m, w, &carried, false)).collect();
                for w in briefed.into_iter().chain([0]) {
                    // Stations preferred for each kind of store (pairs by their left station).
                    let order: &[usize] = match w {
                        0 if harrier => &[0, 1],
                        16 | 18 if harrier => &[3],
                        17 if harrier => &[3, 2],
                        4 if harrier => &[3],
                        5 if harrier => &[1, 2],
                        _ if harrier => &[2, 3, 1],
                        0 if hornet => &[0, 1, 2],
                        1 if hornet => &[4, 1, 2],
                        16 | 18 if hornet => &[5],
                        17 if hornet => &[5, 3],
                        4 if hornet => &[3, 2],
                        _ if hornet => &[3, 2, 1],
                        // The A-6's two pairs: the missiles outboard, the tanks and the
                        // bombs inboard first.
                        0 | 2 | 5 if intruder => &[0, 1],
                        16 if intruder => &[2],
                        _ if intruder => &[1, 0],
                        0 if a10 => &[0],
                        16 | 18 if a10 => &[5],
                        17 if a10 => &[3],
                        5 if a10 => &[2, 1],
                        _ if a10 => &[1, 2, 3, 4],
                        // The F-111's: the Sidewinders on the rails, the tanks outboard, the
                        // bombs on the inner pylons first.
                        // The F-4E's: the Sidewinders on the inboard pylons' rails, the tanks
                        // outboard and on the centreline, the bombs inboard first.
                        // The F-15E's: the Sidewinders on the outer rails, the AMRAAMs on the
                        // inner rails and the conformal tanks, the tanks on the wings and the
                        // centreline, the bombs in rows on the conformal tanks first.
                        0 if strike_eagle => &[0],
                        1 if strike_eagle => &[2, 5, 6],
                        17 if strike_eagle => &[1, 7],
                        _ if strike_eagle => &[3, 4, 1, 7],
                        0 if phantom => &[1, 3],
                        16 if phantom => &[6],
                        17 if phantom => &[0, 6],
                        _ if phantom => &[2, 6, 0],
                        0 if aardvark => &[0],
                        16 if aardvark => &[3],
                        17 if aardvark => &[1],
                        _ if aardvark => &[2, 1],
                        0 if tornado => &[0, 1],
                        0 => &[0, 1, 2],
                        1 if tornado => &[0],
                        1 => &[1, 0, 2],
                        16 | 18 if tornado => &[2],
                        16 => &[4],
                        18 => &[4, 3],
                        17 if tornado => &[1],
                        17 => &[4, 3],
                        _ if tornado => &[2, 3, 1],
                        _ => &[2, 3],
                    };
                    if w == 0 && stores.contains(&Some(0)) {
                        continue;
                    }
                    let free = |i: usize| {
                        let h = &lay.hardpoints[i];
                        stores[i].is_none()
                            && h.excludes.iter().all(|&j| stores[j].is_none())
                            && h.taken_by(w).all(|j| stores[j].is_none())
                            && !lay
                                .hardpoints
                                .iter()
                                .zip(&stores)
                                .any(|(o, s)| s.is_some_and(|s| o.taken_by(s).any(|j| j == i)))
                    };
                    if let Some(&i) = order.iter().find(|&&i| {
                        free(i)
                            && lay.hardpoints[i].mirror.is_none_or(free)
                            && lay.hardpoints[i].loads.contains(&w)
                    }) {
                        stores[i] = Some(w);
                        // (A single store, the A-6's camera pod, where the mirror takes none.)
                        if let Some(j) = lay.hardpoints[i].mirror
                            && lay.hardpoints[j].loads.contains(&w)
                        {
                            stores[j] = Some(w);
                        }
                    }
                }
            }
        }
        // The era's stores: one of another era gives way to what stands in for it here (the
        // Sparrow, else the Sidewinder, for the AMRAAM and the Phoenix), or to none.
        for (st, h) in stores.iter_mut().zip(lay.hardpoints) {
            if let Some(w) = *st
                && !in_era(m, w)
            {
                let air = [SPARROW, 0].into_iter().filter(|_| AIR_TO_AIR.contains(&w));
                *st = air
                    .chain(flown_for(m, w, h.loads, false))
                    .find(|&x| h.loads.contains(&x) && in_era(m, x));
            }
        }
        Self { mission: crate::mission::PlannedRoute::key(m), aircraft, stores }
    }

    /// The stores the player flew last on this aircraft for this kind of mission (`remember`),
    /// where every one still fits its station and the mission has it; else the briefed ones.
    pub fn remembered(m: &Mission, aircraft: AircraftKind) -> Self {
        Self::with_remembered(m, aircraft, &Remembered::load())
    }

    fn with_remembered(m: &Mission, aircraft: AircraftKind, kept: &Remembered) -> Self {
        let mut lo = Self::of(m, aircraft);
        if let Some(stores) = kept.stores(&lo, m)
            && !needs_equipment(m)
            && lo.can_carry(m, stores)
        {
            lo.stores = stores.clone();
        }
        lo
    }

    /// Every store fits its station and is in the mission's stocks.
    fn can_carry(&self, m: &Mission, stores: &[Option<u8>]) -> bool {
        let lay = self.layout();
        stores.len() == lay.hardpoints.len()
            && lay.hardpoints.iter().zip(stores).all(|(h, s)| {
                s.is_none_or(|w| h.loads.contains(&w) && !out_of_stock(m, w) && in_era(m, w))
            })
    }

    /// The stores differ from the briefed ones (`remembered` gave them, or the player changed
    /// them).
    pub fn is_own(&self, m: &Mission) -> bool {
        self.stores != Self::of(m, self.aircraft).stores
    }

    /// Flown: these stores come again on the next missions of their kind on this aircraft
    /// (`remembered`); the briefed ones are forgotten so.
    pub fn remember(&self, m: &Mission) {
        let mut kept = Remembered::load();
        kept.keep(self, m);
        if let Err(e) = crate::prefs::save_json(REMEMBERED_FILE, &kept) {
            warn!("{REMEMBERED_FILE}: {e:#}");
        }
    }

    pub fn fits(&self, m: &Mission, aircraft: AircraftKind) -> bool {
        self.mission == crate::mission::PlannedRoute::key(m)
            && self.aircraft == aircraft
            && self.realistic() == (m.settings.plane == Plane::Lockheed)
            && self.stores.len() == self.layout().hardpoints.len()
    }

    pub fn layout(&self) -> &'static Layout {
        layout(self.aircraft)
    }

    /// The real F-117A's stores (the mission's Lockheed plane).
    pub fn realistic(&self) -> bool {
        self.aircraft.lockheed()
    }

    /// Puts `store` on station `i` (and its mirror too with `mirror`), emptying the stations
    /// whose stores would hit it.
    pub fn load(&mut self, i: usize, store: Option<u8>, mirror: bool) {
        let lay = self.layout();
        let mut put = |i: usize| {
            self.stores[i] = store;
            if let Some(w) = store {
                for &j in lay.hardpoints[i].excludes {
                    self.stores[j] = None;
                }
                for j in lay.hardpoints[i].taken_by(w) {
                    self.stores[j] = None;
                }
                // A long store elsewhere that reaches this station goes.
                for (k, h) in lay.hardpoints.iter().enumerate() {
                    if k != i && self.stores[k].is_some_and(|o| h.taken_by(o).any(|j| j == i)) {
                        self.stores[k] = None;
                    }
                }
            }
        };
        put(i);
        // (Not a store the mirror takes none of: the A-6's camera pod.)
        if mirror
            && let Some(j) = lay.hardpoints[i].mirror
            && store.is_none_or(|w| lay.hardpoints[j].loads.contains(&w))
        {
            put(j);
        }
    }

    /// The simulation's stations: (weapon type, rounds), -1 empty.
    /// Stores on a station outside a bay of an aircraft that has bays (the F-35C's wing pylons).
    pub fn on_pylons(&self) -> bool {
        let hp = self.layout().hardpoints;
        hp.iter().any(|h| h.bay) && hp.iter().zip(&self.stores).any(|(h, s)| !h.bay && s.is_some())
    }

    pub fn stations(&self) -> Vec<(i32, i32)> {
        self.layout()
            .hardpoints
            .iter()
            .zip(&self.stores)
            .map(|(h, s)| s.map_or((-1, 0), |w| (w as i32, h.rounds(w) as i32)))
            .collect()
    }

    /// The station selected at the start: the one with the briefed main weapon, else with the
    /// first weapon that stands in for it, else the first loaded one.
    pub fn first_choice(&self, m: &Mission) -> usize {
        let main = m.loadout.bays.first().map(|b| b.weapon as u8);
        let with = |w: u8| self.stores.iter().position(|s| *s == Some(w));
        main.and_then(|w| with(w).or_else(|| stand_ins(w).iter().find_map(|&s| with(s))))
            .or_else(|| self.stores.iter().position(Option::is_some))
            .unwrap_or(0)
    }

    /// The stores in words, e.g. "4 AIM-9M Sidewinder, 2 GBU-12 Paveway".
    pub fn summary(&self) -> String {
        let mut totals: Vec<(u8, u32)> = Vec::new();
        for (h, s) in self.layout().hardpoints.iter().zip(&self.stores) {
            if let Some(w) = *s {
                match totals.iter_mut().find(|t| t.0 == w) {
                    Some(t) => t.1 += h.rounds(w) as u32,
                    None => totals.push((w, h.rounds(w) as u32)),
                }
            }
        }
        if totals.is_empty() {
            return t!("loadout-none").into();
        }
        totals
            .iter()
            .map(|(w, n)| format!("{n} {}", weapon_info(self.aircraft, *w as usize).0))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The loadout window.
#[derive(Resource, Default)]
pub struct LoadoutWindow {
    pub open: bool,
    selected: usize,
    mirror: Option<bool>,
}

impl LoadoutWindow {
    pub fn opened(open: bool) -> Self {
        Self { open, ..default() }
    }
}

pub fn loadout_ui(
    ctx: &egui::Context,
    w: &mut LoadoutWindow,
    state: &mut MenuState,
    aircraft: AircraftKind,
    wingmen: &mut u8,
) {
    if !w.open {
        return;
    }
    let Some(Ok(m)) = state.mission.clone() else {
        w.open = false;
        return;
    };
    let lo = state.loadout.get_or_insert_with(|| PlannedLoadout::remembered(&m, aircraft));
    if !lo.fits(&m, aircraft) {
        *lo = PlannedLoadout::remembered(&m, aircraft);
    }
    let window = screen_window(ctx, "Loadout", LOADOUT_SIZE);
    let panel =
        crate::menu::Panel::new(t!("menu-loadout")).note(aircraft.name().to_ascii_uppercase());
    panel.window(window, ctx, |ui| {
        let split = Split::new(ui, "loadout");
        split.body_sized(ui, |ui, room| editor(ui, w, lo, &m, room, &|_| None));
        split.footer(ui, |ui| {
            crate::menu::footer_rule(ui);
            // Own stores come again on the next missions of the kind on this aircraft.
            if lo.is_own(&m) && !needs_equipment(&m) {
                ui.label(egui::RichText::new(t!("loadout-own")).small().color(DIM));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if facts(
                    ui.add(big_button(t!("loadout-briefed")).icon(icon::BRIEFED)),
                    t_lines!("loadout-briefed.facts"),
                )
                .clicked()
                {
                    *lo = PlannedLoadout::of(&m, aircraft);
                }
                if facts(
                    ui.add(big_button(t!("loadout-clear")).icon(icon::CLEAR)),
                    t_lines!("loadout-clear.facts"),
                )
                .clicked()
                {
                    lo.stores.iter_mut().for_each(|s| *s = None);
                }
                ui.add_space(12.0);
                // AI wingmen of the same aircraft and stores come along.
                facts(
                    crate::campaign::shell::count_picker(
                        ui,
                        wingmen,
                        0,
                        crate::menu::max_wingmen(),
                        &t!("loadout-wingmen"),
                    ),
                    t_lines!("loadout-wingmen.facts"),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(big_button(t!("loadout-done")).icon(icon::DONE).primary()).clicked() {
                        w.open = false;
                    }
                });
            });
        });
    });
}

/// The editor: the aircraft's hardpoints and the stores of the selected one (the menu's
/// loadout window, the campaign's briefing). `height`: the space it may take; `stock`: how
/// many of a weapon type the base has (None: it never runs out).
pub fn editor(
    ui: &mut egui::Ui,
    w: &mut LoadoutWindow,
    lo: &mut PlannedLoadout,
    m: &Mission,
    height: f32,
    stock: &dyn Fn(u8) -> Option<u32>,
) {
    let lay = lo.layout();
    w.selected = w.selected.min(lay.hardpoints.len().saturating_sub(1));
    let mirror = w.mirror.get_or_insert(true);
    let size = egui::vec2(ui.available_width(), height);
    ui.horizontal_top(|ui| {
        // Half the width for the stores (more of a narrow window), the rest for the diagram.
        let wide = ui.available_width();
        let side = (wide * 0.5).min(380.0).max((wide * 0.6).min(280.0));
        let draw = egui::vec2((wide - side - 12.0).max(0.0), height.max(0.0));
        if let Some(i) = diagram(ui, lo.aircraft, lay, &lo.stores, w.selected, draw) {
            w.selected = i;
        }
        ui.vertical(|ui| {
            ui.set_width(side);
            let Some(hp) = lay.hardpoints.get(w.selected) else {
                section(ui, t!("loadout-no-hardpoints"));
                ui.label(egui::RichText::new(t!("loadout-no-stores")).color(DIM));
                return;
            };
            section(ui, t!(hp.name));
            if hp.fantasy {
                ui.label(egui::RichText::new(t!("loadout-fantasy")).small().color(AMBER));
            }
            let mut pick = lo.stores[w.selected];
            // Rounds of each weapon the other stations take.
            let stations = lo.stations();
            let elsewhere = |wpn: u8| -> u32 {
                let other = stations.iter().enumerate().filter(|(i, _)| *i != w.selected);
                other.filter(|(_, s)| s.0 == wpn as i32).map(|(_, s)| s.1.max(0) as u32).sum()
            };
            // The column's full width: the scroll bar on its right edge, clear of the names.
            let list = egui::ScrollArea::vertical().max_height((size.y - 200.0).max(80.0));
            list.auto_shrink([false, true]).show(ui, |ui| {
                ui.radio_value(&mut pick, None, t!("loadout-empty"));
                for &wpn in hp.loads.iter().filter(|&&w| in_era(m, w)) {
                    let (name, role) = weapon_info(lo.aircraft, wpn as usize);
                    let left = stock(wpn);
                    let base_has = left.is_none_or(|n| n >= hp.rounds(wpn) as u32 + elsewhere(wpn));
                    let in_stock = !out_of_stock(m, wpn) && (base_has || pick == Some(wpn));
                    let r = ui.add_enabled(
                        in_stock,
                        egui::RadioButton::new(
                            pick == Some(wpn),
                            if let Some(n) = left.filter(|_| in_stock) {
                                format!(
                                    "{}x {name} {}",
                                    hp.rounds(wpn),
                                    t!("loadout-at-base", count = n)
                                )
                            } else if in_stock {
                                format!("{}x {name}", hp.rounds(wpn))
                            } else {
                                // Said in the name too: VR has no hover text.
                                format!(
                                    "{}x {name} {}",
                                    hp.rounds(wpn),
                                    t!("loadout-none-in-stock")
                                )
                            },
                        ),
                    );
                    let why =
                        if base_has { t!("loadout-out-of-stock") } else { t!("loadout-base-out") };
                    let r = r.on_disabled_hover_text(why);
                    let mut lines = vec![t!(role)];
                    lines.extend(aircraft_employment(lo.aircraft, wpn as usize));
                    if facts(r, &lines).clicked() {
                        pick = Some(wpn);
                    }
                }
            });
            if let Some(j) = hp.mirror {
                ui.add_space(4.0);
                let other = t!(lay.hardpoints[j].name).to_lowercase();
                facts(
                    ui.checkbox(mirror, t!("loadout-mirror")),
                    &[&t!("loadout-mirror.facts", station = other)],
                );
            }
            let emptied: Vec<usize> = hp
                .excludes
                .iter()
                .copied()
                .chain(pick.into_iter().flat_map(|w| hp.taken_by(w)))
                .collect();
            if !emptied.is_empty() {
                let names: Vec<_> = emptied.iter().map(|&j| lay.hardpoints[j].label).collect();
                let text = match names[..] {
                    [a, b] => t!("loadout-empties-two", first = a, second = b),
                    _ => t!("loadout-empties", stations = names.join(", ")),
                };
                ui.label(egui::RichText::new(text).small().color(AMBER));
            }
            if pick != lo.stores[w.selected] {
                lo.load(w.selected, pick, *mirror);
            }
            section(ui, t!("loadout-stores"));
            ui.label(egui::RichText::new(lo.summary()).color(GREEN));
            if needs_equipment(m) {
                ui.label(egui::RichText::new(t!("loadout-needs-equipment")).small().color(AMBER));
            }
        });
    });
}

/// The editor in large (the campaign's briefing, the headset): the stations as big buttons
/// over the drawing, the stores as tiles that say what each is for and how many the base has
/// (no hover text in the headset), the mirror as a switch. `size`: the room it has.
pub fn editor_large(
    ui: &mut egui::Ui,
    w: &mut LoadoutWindow,
    lo: &mut PlannedLoadout,
    m: &Mission,
    size: egui::Vec2,
    stock: &dyn Fn(u8) -> Option<u32>,
) {
    use crate::campaign::shell;
    let lay = lo.layout();
    w.selected = w.selected.min(lay.hardpoints.len().saturating_sub(1));
    let mirror = w.mirror.get_or_insert(true);
    let left = (size.x * 0.4).clamp(300.0, 520.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        ui.vertical(|ui| {
            ui.set_width(left);
            section(ui, t!("loadout-stations"));
            // The stations as buttons, four to a row: the station and what it carries.
            let n = lay.hardpoints.len();
            let per_row = n.clamp(1, 4);
            let gap = 6.0;
            let bw = (left - gap * (per_row - 1) as f32) / per_row as f32;
            for row in (0..n).collect::<Vec<_>>().chunks(per_row) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &i in row {
                        let hp = &lay.hardpoints[i];
                        let store = lo.stores[i].map_or("-".to_string(), |wpn| {
                            let n = hp.rounds(wpn);
                            let name = weapon_info(lo.aircraft, wpn as usize)
                                .0
                                .split(' ')
                                .next()
                                .unwrap_or("");
                            if n > 1 { format!("{n}x {name}") } else { name.to_string() }
                        });
                        let on = i == w.selected;
                        if shell::tile(ui, None, hp.label, Some(&store), on, 60.0, Some(bw))
                            .clicked()
                        {
                            w.selected = i;
                        }
                    }
                });
            }
            ui.add_space(8.0);
            let room = (size.y - ui.min_rect().height() - 30.0).max(120.0);
            if let Some(i) =
                diagram(ui, lo.aircraft, lay, &lo.stores, w.selected, egui::vec2(left, room))
            {
                w.selected = i;
            }
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(t!("loadout-click-drawing")).small().color(DIM));
            });
        });
        ui.vertical(|ui| {
            let Some(hp) = lay.hardpoints.get(w.selected) else {
                section(ui, t!("loadout-no-hardpoints"));
                ui.label(egui::RichText::new(t!("loadout-no-stores")).color(DIM));
                return;
            };
            section(ui, t!(hp.name));
            if hp.fantasy {
                ui.label(egui::RichText::new(t!("loadout-fantasy")).small().color(AMBER));
            }
            let mut pick = lo.stores[w.selected];
            let stations = lo.stations();
            let elsewhere = |wpn: u8| -> u32 {
                let other = stations.iter().enumerate().filter(|(i, _)| *i != w.selected);
                other.filter(|(_, s)| s.0 == wpn as i32).map(|(_, s)| s.1.max(0) as u32).sum()
            };
            let width = ui.available_width();
            let tile_w = (width - 8.0) / 2.0;
            // Room under the tiles for the switch, the warnings and the stores.
            let list_h = (size.y - 230.0).max(140.0);
            egui::ScrollArea::vertical()
                .id_salt("stores_large")
                .max_height(list_h)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let mut tiles: Vec<Option<u8>> = vec![None];
                    tiles.extend(hp.loads.iter().filter(|&&w| in_era(m, w)).map(|&w| Some(w)));
                    for row in tiles.chunks(2) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for &t in row {
                                let Some(wpn) = t else {
                                    let on = pick.is_none();
                                    if shell::tile(
                                        ui,
                                        None,
                                        t!("loadout-empty"),
                                        Some(""),
                                        on,
                                        64.0,
                                        Some(tile_w),
                                    )
                                    .clicked()
                                    {
                                        pick = None;
                                    }
                                    continue;
                                };
                                let (name, role) = weapon_info(lo.aircraft, wpn as usize);
                                let left = stock(wpn);
                                let base_has = left
                                    .is_none_or(|n| n >= hp.rounds(wpn) as u32 + elsewhere(wpn));
                                let in_stock =
                                    !out_of_stock(m, wpn) && (base_has || pick == Some(wpn));
                                let title = format!("{}x {name}", hp.rounds(wpn));
                                let count = match left {
                                    _ if !in_stock => t!("loadout-none-in-stock").to_string(),
                                    Some(n) => t!("loadout-at-base", count = n).to_string(),
                                    None => String::new(),
                                };
                                let sub = if count.is_empty() {
                                    t!(role).to_string()
                                } else {
                                    format!("{}  ·  {count}", t!(role))
                                };
                                let on = pick == Some(wpn);
                                let r = ui
                                    .add_enabled_ui(in_stock, |ui| {
                                        shell::tile(
                                            ui,
                                            None,
                                            &title,
                                            Some(&sub),
                                            on,
                                            64.0,
                                            Some(tile_w),
                                        )
                                    })
                                    .inner;
                                let why = if base_has {
                                    t!("loadout-out-of-stock")
                                } else {
                                    t!("loadout-base-out")
                                };
                                let r = r.on_disabled_hover_text(why);
                                let mut lines = vec![t!(role)];
                                lines.extend(aircraft_employment(lo.aircraft, wpn as usize));
                                if facts(r, &lines).clicked() {
                                    pick = Some(wpn);
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                });
            ui.add_space(6.0);
            if let Some(j) = hp.mirror {
                let other = t!(lay.hardpoints[j].name).to_lowercase();
                facts(
                    shell::switch(ui, mirror, t!("loadout-mirror")),
                    &[&t!("loadout-mirror.facts", station = other)],
                );
            }
            let warn = |ui: &mut egui::Ui, text: &str| {
                egui::Frame::new()
                    .stroke(egui::Stroke::new(1.0, AMBER))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(text).color(AMBER));
                    });
            };
            let emptied: Vec<usize> = hp
                .excludes
                .iter()
                .copied()
                .chain(pick.into_iter().flat_map(|w| hp.taken_by(w)))
                .collect();
            if !emptied.is_empty() {
                let names: Vec<_> = emptied.iter().map(|&j| lay.hardpoints[j].label).collect();
                let text = match names[..] {
                    [a, b] => t!("loadout-empties-two", first = a, second = b),
                    _ => t!("loadout-empties", stations = names.join(", ")),
                };
                warn(ui, &text);
            }
            if pick != lo.stores[w.selected] {
                lo.load(w.selected, pick, *mirror);
            }
            if needs_equipment(m) {
                warn(ui, t!("loadout-needs-equipment"));
            }
            section(ui, t!("loadout-stores"));
            ui.label(egui::RichText::new(lo.summary()).color(GREEN));
        });
    });
}

/// An aircraft's outline from above, fitted into `rect` (the briefing's aircraft cards).
pub fn silhouette(p: &egui::Painter, rect: egui::Rect, kind: AircraftKind, colour: egui::Color32) {
    let lay = layout(kind);
    let s = (rect.width() / (2.0 * lay.half_span + 1.0)).min(rect.height() / (lay.length + 1.0));
    let origin = egui::pos2(rect.center().x, rect.center().y - lay.length * s / 2.0);
    let pts: Vec<egui::Pos2> =
        lay.outline.iter().map(|&(x, y)| origin + egui::vec2(x * s, y * s)).collect();
    p.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.5, colour)));
}

/// The aircraft from above with its hardpoints; returns the one clicked.
fn diagram(
    ui: &mut egui::Ui,
    aircraft: AircraftKind,
    lay: &Layout,
    stores: &[Option<u8>],
    selected: usize,
    size: egui::Vec2,
) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let s = (rect.width() / (2.0 * lay.half_span + 3.0)).min(rect.height() / (lay.length + 2.0));
    let origin = egui::pos2(rect.center().x, rect.center().y - lay.length * s / 2.0);
    let at = |x: f32, y: f32| origin + egui::vec2(x * s, y * s);
    let p = ui.painter_at(rect);
    let outline: Vec<egui::Pos2> = lay.outline.iter().map(|&(x, y)| at(x, y)).collect();
    p.add(egui::Shape::closed_line(outline, egui::Stroke::new(1.5, DIM)));
    let mut clicked = None;
    for (i, hp) in lay.hardpoints.iter().enumerate() {
        let c = at(hp.pos.0, hp.pos.1);
        let r = if hp.bay {
            egui::Rect::from_center_size(c, egui::vec2(0.8 * s, 3.4 * s))
        } else {
            egui::Rect::from_center_size(c, egui::vec2(16.0, 16.0))
        };
        let resp = ui.interact(r.expand(4.0), ui.id().with(("hardpoint", i)), egui::Sense::click());
        if resp.clicked() {
            clicked = Some(i);
        }
        let colour = if i == selected {
            BRIGHT
        } else if resp.hovered() {
            GREEN
        } else if hp.fantasy {
            AMBER
        } else {
            DIM
        };
        let fill = if stores[i].is_some() && !hp.bay {
            DIM.gamma_multiply(0.6)
        } else {
            egui::Color32::TRANSPARENT
        };
        let width = if i == selected { 2.5 } else { 1.5 };
        if hp.bay {
            p.rect(r, 0.0, fill, egui::Stroke::new(width, colour), egui::StrokeKind::Inside);
        } else {
            p.circle(c, 7.0, fill, egui::Stroke::new(width, colour));
        }
        let label_at = if hp.bay {
            r.center_bottom() + egui::vec2(0.0, 10.0)
        } else {
            c - egui::vec2(0.0, 18.0)
        };
        p.text(
            label_at,
            egui::Align2::CENTER_CENTER,
            hp.label,
            egui::FontId::monospace(12.0),
            colour,
        );
        // The store's name turned along the bay, or down from the pylon.
        let Some(w) = stores[i] else { continue };
        let name = weapon_info(aircraft, w as usize).0.split(' ').next().unwrap_or("").to_string();
        let galley =
            ui.ctx().fonts_mut(|f| f.layout_no_wrap(name, egui::FontId::monospace(11.0), colour));
        let size = galley.size();
        let quarter = std::f32::consts::FRAC_PI_2;
        let shape = if hp.bay {
            egui::epaint::TextShape::new(r.center() - size / 2.0, galley, colour)
                .with_angle_and_anchor(quarter, egui::Align2::CENTER_CENTER)
        } else {
            let start = c + egui::vec2(0.0, 12.0);
            egui::epaint::TextShape::new(start - egui::vec2(0.0, size.y / 2.0), galley, colour)
                .with_angle_and_anchor(quarter, egui::Align2::LEFT_CENTER)
        };
        p.add(shape);
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mission(seed: u16, realistic: bool) -> Mission {
        let data = crate::mission::MissionData::load().expect("mission data");
        crate::mission::generate(
            &data,
            &crate::mission::settings(
                3,
                1,
                stealth_mission::MissionKind::Strike,
                1,
                realistic,
                None,
                None,
            ),
            seed,
        )
        .unwrap()
    }

    /// A photo mission's A-6: its camera pod on the right inner pylon alone (the left one keeps
    /// its own load); the editor puts it there without its mirror.
    #[test]
    fn the_a6_carries_one_camera_pod() {
        let photo = (1..200)
            .map(|seed| mission(seed, false))
            .find(|m| m.loadout.bays.iter().any(|b| b.weapon == 16) && !out_of_stock(m, 16))
            .expect("a photo mission");
        let lo = PlannedLoadout::of(&photo, AircraftKind::A6);
        assert_eq!(lo.stores[2], Some(16), "{:?}", lo.stores);
        assert_eq!(lo.stores.iter().filter(|s| **s == Some(16)).count(), 1, "{:?}", lo.stores);
        let mut lo = PlannedLoadout::of(&photo, AircraftKind::A6);
        lo.load(1, Some(9), true);
        lo.load(2, Some(16), true);
        assert_eq!((lo.stores[1], lo.stores[2]), (Some(9), Some(16)));
    }

    /// A photo mission's F-111F carries the camera pod on its right inner pylon alone, the F-4E
    /// on its centreline.
    #[test]
    fn the_f111_and_the_f4e_carry_the_camera_pod() {
        let photo = (1..200)
            .map(|seed| mission(seed, false))
            .find(|m| m.loadout.bays.iter().any(|b| b.weapon == 16) && !out_of_stock(m, 16))
            .expect("a photo mission");
        for (aircraft, station) in [(AircraftKind::F111, 3), (AircraftKind::F4E, 6)] {
            let lo = PlannedLoadout::of(&photo, aircraft);
            assert_eq!(lo.stores[station], Some(16), "{aircraft:?} {:?}", lo.stores);
            let pods = lo.stores.iter().filter(|s| **s == Some(16)).count();
            assert_eq!(pods, 1, "{aircraft:?} {:?}", lo.stores);
        }
    }

    /// A drop with a photograph to take: the F-16 carries the camera on its centreline and the
    /// cargo on its inner wing pylons; a drop alone the cargo on its centreline.
    #[test]
    fn the_f16_carries_the_camera_and_the_cargo() {
        let data = crate::mission::MissionData::load().expect("mission data");
        let briefed = |m: &Mission, w: u8| {
            m.loadout.bays.iter().take(m.loadout.usable_bays).any(|b| b.weapon as u8 == w)
        };
        let missions: Vec<Mission> = (1..200)
            .filter_map(|seed| {
                let s = crate::mission::settings(
                    1,
                    1,
                    stealth_mission::MissionKind::Strike,
                    1,
                    false,
                    None,
                    None,
                );
                crate::mission::generate(&data, &s, seed).ok()
            })
            .filter(|m| briefed(m, 18) && !out_of_stock(m, 16))
            .collect();
        let both = missions.iter().find(|m| briefed(m, 16)).expect("a drop with a photograph");
        let lo = PlannedLoadout::of(both, AircraftKind::F16);
        assert_eq!(lo.stores[4], Some(16), "{:?}", lo.stores);
        assert_eq!((lo.stores[3], lo.stores[5]), (Some(18), Some(18)), "{:?}", lo.stores);
        let drop = missions.iter().find(|m| !briefed(m, 16)).expect("a drop alone");
        let lo = PlannedLoadout::of(drop, AircraftKind::F16);
        assert_eq!(lo.stores[4], Some(18), "{:?}", lo.stores);
        assert_eq!(lo.stores.iter().filter(|s| **s == Some(18)).count(), 1, "{:?}", lo.stores);
    }

    /// Stores flown that differ from the briefed ones come again on the next mission of the kind
    /// on the aircraft, unless one no longer fits; flying the briefed ones forgets them.
    #[test]
    fn own_loadouts_are_remembered() {
        let plain = |seed| Some(mission(seed, false)).filter(|m| !needs_equipment(m));
        let mut seeds = (1..40).filter_map(plain);
        let (a, b) = (seeds.next().unwrap(), seeds.next().unwrap());
        let mut kept = Remembered::default();
        let mut own = PlannedLoadout::of(&a, AircraftKind::F16);
        own.stores.iter_mut().for_each(|s| *s = None);
        let first = own.layout().hardpoints[0].loads[0];
        own.stores[0] = Some(first);
        kept.keep(&own, &a);
        assert_eq!(kept.loadouts.len(), 1);
        let next = PlannedLoadout::with_remembered(&b, AircraftKind::F16, &kept);
        assert!(next.fits(&b, AircraftKind::F16));
        if !out_of_stock(&b, first) {
            assert_eq!(next.stores, own.stores);
        }
        // Not on another aircraft.
        let other = PlannedLoadout::with_remembered(&b, AircraftKind::A10, &kept);
        assert_eq!(other.stores, PlannedLoadout::of(&b, AircraftKind::A10).stores);
        // A store the station can't carry: the briefed ones.
        kept.loadouts[0].stores[0] = Some(u8::MAX);
        let next = PlannedLoadout::with_remembered(&b, AircraftKind::F16, &kept);
        assert_eq!(next.stores, PlannedLoadout::of(&b, AircraftKind::F16).stores);
        // The briefed stores flown: forgotten.
        kept.keep(&PlannedLoadout::of(&a, AircraftKind::F16), &a);
        assert!(kept.loadouts.is_empty());
    }

    /// A briefing with weapons an aircraft cannot carry: it flies the nearest it can for the
    /// target. The F-14 takes laser-guided bombs for every target on the ground or at sea (the
    /// briefed bombs if there are none), Phoenixes for one in the air; the selected station is
    /// the bombs'.
    #[test]
    fn stores_suit_the_mission() {
        let briefed = |m: &Mission| -> Vec<u8> {
            m.loadout.bays.iter().take(m.loadout.usable_bays).map(|b| b.weapon as u8).collect()
        };
        let attack = |m: &Mission| briefed(m).iter().any(|w| !stand_ins(*w).is_empty());
        let mut ground = 0;
        for seed in 1..60 {
            let m = mission(seed, false);
            let lo = PlannedLoadout::of(&m, AircraftKind::F14);
            let tunnel: Vec<u8> = lo.stores[3..7].iter().flatten().copied().collect();
            if attack(&m) {
                ground += 1;
                let want = if out_of_stock(&m, 6) { None } else { Some(6) };
                if let Some(w) = want {
                    assert!(
                        tunnel.contains(&w),
                        "seed {seed}: {:?} for {:?}",
                        lo.stores,
                        briefed(&m)
                    );
                    // (The briefing's first weapon may be a missile for the way there.)
                    if !stand_ins(briefed(&m)[0]).is_empty() {
                        assert_eq!(lo.stores[lo.first_choice(&m)], Some(w), "seed {seed}");
                    }
                }
                assert!(
                    tunnel.iter().any(|w| !AIR_TO_AIR.contains(w) && *w != 16),
                    "seed {seed}: {:?} for {:?}",
                    lo.stores,
                    briefed(&m)
                );
            }
            // The other pylon aircraft: every briefed attack weapon is flown or stood in for.
            for kind in [AircraftKind::F16, AircraftKind::A10, AircraftKind::A6] {
                let lo = PlannedLoadout::of(&m, kind);
                if attack(&m) {
                    assert!(
                        lo.stores.iter().flatten().any(|w| !stand_ins(*w).is_empty()),
                        "seed {seed} {kind:?}: {:?} for {:?}",
                        lo.stores,
                        briefed(&m)
                    );
                }
            }
        }
        assert!(ground > 20);
        // The stand-ins: guided before unguided, and never an air-to-air weapon or equipment.
        let m = mission(1, false);
        let stock = |w: u8| !out_of_stock(&m, w);
        if stock(6) {
            assert_eq!(flown_for(&m, 4, &F14_TARPS, true), Some(6));
            assert_eq!(flown_for(&m, 9, &F14_TARPS, true), Some(6));
            assert_eq!(flown_for(&m, 9, &[9, 6], false), Some(9));
        }
        assert_eq!(flown_for(&m, 1, &F14_TARPS, true), None);
        assert_eq!(flown_for(&m, 16, &F14_TARPS, true), Some(16));
        assert_eq!(flown_for(&m, PHOENIX, &F14_TARPS, true), Some(PHOENIX));
        for w in 0..WEAPONS.len() as u8 {
            assert!(stand_ins(w).iter().all(|s| !AIR_TO_AIR.contains(s) && !matches!(s, 16..=19)));
            let i = stand_ins(w).iter().position(|s| *s == 6);
            let j = stand_ins(w).iter().position(|s| *s == 9);
            assert!(i.zip(j).is_none_or(|(i, j)| i < j), "{w}");
        }
    }

    #[test]
    fn weapon_tables_match_the_sim_data() {
        let data = crate::mission::MissionData::load().expect("mission data");
        let t = &data.0.tables;
        assert_eq!(t.weapons.len(), BAY_QTY.len());
        for (w, &qty) in t.weapons.iter().zip(&BAY_QTY) {
            assert_eq!(w.bay, qty, "{}", w.name);
        }
    }

    #[test]
    fn missile_ranges_match_the_lock_ranges() {
        let sim = stealth_host::theater::sim_tables().expect("sim tables");
        for w in [
            0, 1, 2, 3, 4, 5, STINGER, SHRIKE, SIDEARM, PHOENIX, SPARROW, AIM174, MICA_IR, MICA_EM,
            METEOR, ASRAAM,
        ]
        .map(|w| w as usize)
        {
            let lock = sim.missile(sim.weapons[w].spec as i32).lock_range as f64;
            // 7/8 of it against the ground, less a little for the height.
            let km =
                if AIR_TO_AIR.contains(&(w as u8)) { lock } else { (lock * 0.875 - 0.5).ceil() };
            let range = format!("-{km} km");
            assert!(employment(w)[0].contains(&range), "{}: {range}", WEAPONS[w].0);
        }
    }

    #[test]
    fn the_f117_flies_the_briefed_bays() {
        for kind in [AircraftKind::F117Retro, AircraftKind::F117] {
            let m = mission(7, kind.lockheed());
            let lo = PlannedLoadout::of(&m, kind);
            assert!(lo.fits(&m, kind));
            let bays: Vec<(i32, i32)> = m
                .loadout
                .bays
                .iter()
                .take(m.loadout.usable_bays)
                .map(|b| (b.weapon as i32, b.count as i32))
                .collect();
            assert_eq!(lo.stations(), bays);
            assert_eq!(lo.first_choice(&m), 0);
        }
    }

    #[test]
    fn recon_equipment_is_sigint_only_on_the_realistic_f117() {
        for kind in [AircraftKind::F117, AircraftKind::F117Retro, AircraftKind::F16] {
            let m = mission(7, kind.lockheed());
            let mut lo = PlannedLoadout::of(&m, kind);
            lo.stores.fill(None);
            let bay = lo.layout().hardpoints.iter().position(|h| h.loads.contains(&16)).unwrap();
            lo.load(bay, Some(16), false);
            let summary = lo.summary();
            if kind == AircraftKind::F117 {
                assert!(summary.contains("SIGINT POD"), "{summary}");
                assert_eq!(weapon_info(kind, 16).1, "weapon-role-sigint");
                assert!(aircraft_employment(kind, 16).iter().any(|line| line.contains("DLIR")));
            } else {
                assert!(summary.contains(WEAPONS[16].0), "{summary}");
                assert_eq!(weapon_info(kind, 16), WEAPONS[16]);
                assert_eq!(aircraft_employment(kind, 16), employment(16));
            }
        }
    }

    /// The F-22A: Sidewinders in the side bays, the briefed stores in the main bay's halves.
    #[test]
    fn the_f22_flies_sidewinders_and_the_briefed_stores() {
        for seed in 0..40 {
            let m = mission(seed, false);
            let lo = PlannedLoadout::of(&m, AircraftKind::F22);
            assert!(lo.fits(&m, AircraftKind::F22));
            let st = lo.stations();
            assert_eq!((st[0], st[3]), ((0, 1), (0, 1)), "seed {seed}");
            let main = m.loadout.bays[0].weapon as u8;
            if F22_MAIN.contains(&main) {
                assert_eq!(lo.stores[1], Some(main), "seed {seed}");
            }
            assert!(lo.stores[1].is_some() && lo.stores[2].is_some(), "seed {seed}");
        }
        // Every store fits in each half of the main bay, one type at a time.
        for w in F22_MAIN {
            assert!(F22_STATIONS[1].rounds(w) >= 1 && F22_STATIONS[2].rounds(w) >= 1, "{w}");
        }
    }

    #[test]
    fn the_f16_carries_the_briefed_stores_in_pairs() {
        for seed in 0..40 {
            let m = mission(seed, false);
            let lo = PlannedLoadout::of(&m, AircraftKind::F16);
            for (i, (h, s)) in F16_STATIONS.iter().zip(&lo.stores).enumerate() {
                if let Some(w) = s {
                    assert!(h.loads.contains(w), "station {} {w}", i + 1);
                    if let Some(j) = h.mirror {
                        assert_eq!(lo.stores[j], *s);
                    }
                }
            }
            let main = m.loadout.bays[0].weapon as u8;
            assert_eq!(lo.stores[lo.first_choice(&m)], Some(main), "seed {seed}");
            assert_eq!(lo.stores[0], Some(0));
        }
    }

    #[test]
    fn the_editor_draws_every_aircraft() {
        let m = mission(7, false);
        for a in AircraftKind::ALL {
            let mut lo = PlannedLoadout::of(&m, a);
            let mut w = LoadoutWindow::opened(true);
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                editor(ui, &mut w, &mut lo, &m, 600.0, &|_| None);
            });
            out.textures_delta.clear();
        }
    }
}
