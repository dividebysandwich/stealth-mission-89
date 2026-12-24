//! The simulation's units (`assets/sim/units.ron`): radars, aircraft, missiles and stores
//! described by real-world figures, turned into the simulation's game-scaled tables. The
//! formulas are documented at the top of the file.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use serde::Deserialize;
use stealth_formats::THEATERS;

use stealth_mission::units::{game_range, game_speed};

use crate::data::{AircraftKind, AircraftType, MissileType, ThreatType, WeaponType};

#[derive(Deserialize)]
struct Radar {
    id: String,
    name: String,
    search_km: f64,
    year: i32,
    #[serde(default)]
    doppler: bool,
    #[serde(default)]
    airborne: bool,
    missile: Option<String>,
}

#[derive(Deserialize)]
struct Aircraft {
    id: String,
    name: String,
    nato: String,
    mach: Option<f64>,
    kmh: Option<f64>,
    radius_km: f64,
    agility: i16,
    radar: String,
    model: i16,
    #[serde(default)]
    kind: AircraftKind,
    #[serde(default = "full")]
    stealth: u8,
}

fn full() -> u8 {
    100
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
enum Family {
    Sam,
    Air,
    Ground,
    Special,
}

/// Seeker of a missile: the simulation's class number.
#[derive(Deserialize, Clone, Copy)]
enum Seeker {
    RearIr,
    Ir,
    Command,
    SemiActive,
    TrackViaMissile,
    AntiRadiation,
    AntiShip,
    Optical,
    PlayerAam,
    GuidedBomb,
    RetardedBomb,
    FreeFallBomb,
    Dropped,
}

impl Seeker {
    fn class(self) -> i16 {
        match self {
            Seeker::RearIr => -1,
            Seeker::Ir => 0,
            Seeker::Command => 1,
            Seeker::SemiActive => 2,
            Seeker::TrackViaMissile => 3,
            Seeker::AntiRadiation => 4,
            Seeker::AntiShip => 5,
            Seeker::Optical => 6,
            Seeker::PlayerAam => 7,
            Seeker::GuidedBomb => 28,
            Seeker::RetardedBomb | Seeker::Dropped => 29,
            Seeker::FreeFallBomb => 30,
        }
    }
}

#[derive(Deserialize)]
struct Missile {
    id: String,
    name: String,
    family: Family,
    range_km: Option<f64>,
    mach: Option<f64>,
    g: Option<f64>,
    lock: Option<i16>,
    speed: Option<i16>,
    turn: Option<i16>,
    seeker: Seeker,
    model: i16,
}

#[derive(Deserialize)]
struct Weapon {
    id: String,
    short: String,
    long: String,
    missile: String,
    picture: i16,
    #[serde(default)]
    effect: BTreeMap<String, i8>,
}

#[derive(Deserialize)]
struct Units {
    radars: Vec<Radar>,
    aircraft: Vec<Aircraft>,
    missiles: Vec<Missile>,
    weapons: Vec<Weapon>,
    flares: i16,
    chaff: i16,
    decoys: i16,
    gun_rounds: i16,
    runway_north: BTreeMap<String, bool>,
}

pub use stealth_mission::units::TARGET_CLASSES;

/// The game-scaled tables.
pub struct Tables {
    pub threats: Vec<ThreatType>,
    pub aircraft: Vec<AircraftType>,
    pub missiles: Vec<MissileType>,
    pub weapons: Vec<WeaponType>,
    pub compat: Vec<[i8; 16]>,
    pub maneuver: Vec<i16>,
    pub stores_init: [i16; 4],
    pub gun_ammo_init: i16,
    pub start_dir: [i16; 9],
}

fn round_to(v: f64, step: f64) -> i16 {
    ((v / step).round() * step) as i16
}

fn index_of<'a>(ids: impl Iterator<Item = &'a String>, id: &str, what: &str) -> Result<i16> {
    ids.into_iter()
        .position(|i| i == id)
        .map(|i| i as i16)
        .ok_or_else(|| anyhow!("unknown {what} `{id}`"))
}

/// Reads `units.ron` and builds the simulation's tables.
pub fn tables(text: &str) -> Result<Tables> {
    let u: Units = ron::from_str(text).context("units.ron")?;
    let missile_ids = || u.missiles.iter().map(|m| &m.id);
    let radar_ids = || u.radars.iter().map(|r| &r.id);

    let mut threats = Vec::new();
    for r in &u.radars {
        let missile =
            r.missile.as_deref().map(|m| index_of(missile_ids(), m, "missile")).transpose()?;
        threats.push(ThreatType {
            name: r.name.clone(),
            lethality: if r.search_km <= 0.0 {
                0
            } else {
                round_to(60.0 + 0.7 * r.search_km, 10.0).clamp(50, 500)
            },
            tier: if r.search_km <= 0.0 {
                0
            } else {
                (((r.year - 1945) as f64 / 6.5).round() as i16).clamp(2, 8)
            },
            flags: r.doppler as i16 | (r.airborne as i16) << 1,
            missile,
        });
    }

    let mut aircraft = Vec::new();
    for a in &u.aircraft {
        let radar = match a.radar.as_str() {
            "none" => 0,
            "friendly" => -1,
            id => index_of(radar_ids(), id, "radar")?,
        };
        let max_speed = game_speed(a.mach, a.kmh, a.kind == AircraftKind::Helicopter)
            .ok_or_else(|| anyhow!("aircraft `{}` without a speed", a.id))?;
        aircraft.push(AircraftType {
            name: a.name.clone(),
            nato: a.nato.clone(),
            max_speed,
            range: game_range(a.radius_km),
            agility: a.agility,
            radar,
            model: a.model,
            unknown: 2,
            kills: 0,
            kind: a.kind,
            stealth: a.stealth,
        });
    }

    let mut missiles = Vec::new();
    for m in &u.missiles {
        let (lock, speed, turn) = if m.family == Family::Special {
            (m.lock.unwrap_or(0), m.speed.unwrap_or(0), m.turn.unwrap_or(1))
        } else {
            let range = m.range_km.ok_or_else(|| anyhow!("missile `{}` without a range", m.id))?;
            let lock = match m.family {
                Family::Sam => (2.75 * range).min(150.0),
                Family::Air => 4.0 + 0.45 * range,
                _ => 4.0 + 0.35 * range,
            };
            let mach = m.mach.unwrap_or(0.0);
            let g = m.g.unwrap_or(5.0);
            (
                lock.round() as i16,
                round_to(400.0 + 450.0 * mach, 50.0).min(2000),
                ((1.2 * g.sqrt()).round() as i16).clamp(1, 8),
            )
        };
        missiles.push(MissileType {
            name: m.name.clone(),
            lock_range: lock,
            max_speed: speed,
            class: m.seeker.class(),
            turn,
            model: m.model,
        });
    }

    let mut weapons = Vec::new();
    let mut compat = Vec::new();
    for w in &u.weapons {
        let spec = match w.missile.as_str() {
            "camera" => -1,
            "fuel" => -2,
            "guns" => 0,
            id => index_of(missile_ids(), id, "missile")?,
        };
        weapons.push(WeaponType {
            short_name: w.short.clone(),
            long_name: w.long.clone(),
            spec,
            picture: w.picture,
        });
        let mut row = [0i8; 16];
        for (class, v) in &w.effect {
            let k = TARGET_CLASSES
                .iter()
                .position(|c| c == class)
                .ok_or_else(|| anyhow!("weapon `{}`: unknown target class `{class}`", w.id))?;
            row[k] = *v;
        }
        compat.push(row);
    }

    let mut start_dir = [1i16; 9];
    for (k, t) in THEATERS.iter().enumerate() {
        let north =
            *u.runway_north.get(*t).ok_or_else(|| anyhow!("no runway direction for {t}"))?;
        start_dir[k] = if north { 1 } else { -1 };
    }

    Ok(Tables {
        threats,
        aircraft,
        missiles,
        weapons,
        compat,
        maneuver: maneuver_table(),
        stores_init: [0, u.flares, u.chaff, u.decoys],
        gun_ammo_init: u.gun_rounds,
        start_dir,
    })
}

/// The AI's dogfight roll command for skill 0..2, the target's aspect (0 head-on .. 4 the
/// target behind and pointing the same way) and the target's bearing sector off the nose
/// (0..3 to the right, 4..7 to the left, 45 degrees each): the roll in quarters of a full
/// command (+ right), or 256 for a climbing pull-up, 512 for a split-S.
pub fn maneuver(skill: i32, aspect: i32, sector: i32) -> i16 {
    let side = if sector < 4 { 1 } else { -1 };
    // 0: ahead .. 3: behind, on that side.
    let off = if sector < 4 { sector } else { 7 - sector };
    let max = [3, 4, 4][skill.clamp(0, 2) as usize];
    // The target sits behind and points at us: break (the best pilots go vertical).
    let threatened = (3..=5).contains(&aspect) && off >= 2;
    if threatened {
        return match skill {
            0 => (-side * 3) as i16,
            1 => (-side * 4) as i16,
            _ if (aspect + sector) % 3 == 0 => 512,
            _ if off == 3 => 256,
            _ => (-side * 4) as i16,
        };
    }
    // Head-on: lead the turn gently; otherwise turn after the target harder the further off
    // the nose it is.
    let head_on = matches!(aspect, 0 | 1 | 7);
    let roll = if head_on { (off + 1).min(max - 1) } else { (1 + off).min(max) };
    (side * roll.max(1)) as i16
}

fn maneuver_table() -> Vec<i16> {
    let mut t = Vec::with_capacity(192);
    for skill in 0..3 {
        for aspect in 0..8 {
            for sector in 0..8 {
                t.push(maneuver(skill, aspect, sector));
            }
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Tables {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/sim/units.ron"
        ))
        .unwrap();
        tables(&text).unwrap()
    }

    /// The shipped units resolve, keep the indices the theaters and the code use, and come out
    /// in the simulation's ranges.
    #[test]
    fn units_build_the_tables() {
        let t = shipped();
        assert_eq!(t.threats.len(), 29);
        assert_eq!(t.aircraft.len(), 67);
        // The Su-27 family's Su-33 and Su-30SM, appended, and the Su-35 on its own model.
        assert_eq!(t.aircraft[crate::ai_missions::SU33 as usize].name, "Su-33");
        assert_eq!(t.aircraft[crate::ai_missions::SU30 as usize].name, "Su-30SM");
        assert_eq!(t.aircraft[crate::ai_missions::SU35 as usize].model, 38);
        // The eras' enemy aircraft, appended: the Mi-8 last of them, in the remake's drones.glb.
        assert_eq!((t.aircraft[58].name.as_str(), t.aircraft[58].model), ("Mi-8", 107));
        // The F-15E after them.
        assert_eq!(t.aircraft[59].name, "F-15E");
        // The F-35C after it.
        assert_eq!(t.aircraft[crate::ai_missions::F35C as usize].name, "F-35C");
        assert_eq!(t.aircraft[crate::ai_missions::SU24 as usize].name, "Su-24");
        assert_eq!(t.aircraft[crate::strike_missiles::ISKANDER as usize].name, "Iskander");
        assert_eq!(t.aircraft[crate::strike_missiles::FLAMINGO as usize].name, "Flamingo");
        assert_eq!(t.aircraft[crate::strike_missiles::TOMAHAWK as usize].name, "Tomahawk");
        assert_eq!(t.aircraft[crate::strike_missiles::TU95 as usize].name, "Tu-95");
        assert_eq!(t.aircraft[crate::ai_missions::FA18E as usize].model, 79);
        assert_eq!(t.aircraft[crate::ai_missions::EA18G as usize].model, 81);
        assert_eq!(t.aircraft[crate::ai_missions::MH60R as usize].model, 78);
        assert_eq!(t.aircraft[crate::ai_missions::A6 as usize].model, 27);
        assert_eq!(t.aircraft[crate::ai_missions::F111 as usize].model, 29);
        assert_eq!(t.aircraft[crate::ai_missions::F4E as usize].model, 8);
        assert_eq!(t.aircraft[crate::ai_missions::F15E as usize].model, 34);
        assert_eq!(t.aircraft[crate::ai_missions::F35C as usize].model, 37);
        // The Rafale, appended: the first model numbered after the hundred.
        let rafale = &t.aircraft[crate::ai_missions::RAFALE as usize];
        assert_eq!((rafale.name.as_str(), rafale.model), ("Rafale", 200));
        // The Typhoon, appended.
        let typhoon = &t.aircraft[crate::ai_missions::TYPHOON as usize];
        assert_eq!((typhoon.name.as_str(), typhoon.model), ("Typhoon", 205));
        // The A-4E, appended, and the Hornets.
        let a4 = &t.aircraft[crate::ai_missions::A4 as usize];
        assert_eq!((a4.name.as_str(), a4.model), ("A-4E", 211));
        assert_eq!(t.aircraft[crate::ai_missions::F18 as usize].model, 26);
        assert_eq!(t.aircraft[crate::ai_missions::F18D as usize].model, 3);
        // The blue F-14 (units.ron `f14_blue`): the friendly one, model 5.
        let f14 = &t.aircraft[crate::ai_missions::F14 as usize];
        assert_eq!((f14.model, f14.radar), (5, -1));
        assert_eq!(t.missiles.len(), 80);
        // The Rafale's MICA IR and MICA EM, and its Hammer, appended: their weapons fire them;
        // the MICAs the player's air-to-air seeker, the IR one a heat seeker; the EM one
        // reaching about as far as the AMRAAM, both turning as hard (harder in the realistic
        // flight, `crate::guidance`).
        use crate::types::{HAMMER_SPEC, HAMMER_WEAPON, MICA_EM_SPEC, MICA_EM_WEAPON};
        use crate::types::{MICA_IR_SPEC, MICA_IR_WEAPON};
        for (w, spec) in [
            (MICA_IR_WEAPON, MICA_IR_SPEC),
            (MICA_EM_WEAPON, MICA_EM_SPEC),
            (HAMMER_WEAPON, HAMMER_SPEC),
        ] {
            assert_eq!(t.weapons[w as usize].spec as i32, spec);
        }
        let (mica_ir, mica_em) =
            (&t.missiles[MICA_IR_SPEC as usize], &t.missiles[MICA_EM_SPEC as usize]);
        assert_eq!((mica_ir.class, mica_em.class), (7, 7));
        assert!(crate::types::ir_aam(MICA_IR_SPEC) && !crate::types::ir_aam(MICA_EM_SPEC));
        assert!(mica_em.lock_range > mica_ir.lock_range && mica_ir.turn >= t.missiles[22].turn);
        // The Typhoon's Meteor and ASRAAM, appended: the Meteor reaching about twice as far as
        // the AMRAAM, the ASRAAM a heat seeker farther than the Sidewinder and turning harder.
        use crate::types::{ASRAAM_SPEC, ASRAAM_WEAPON, METEOR_SPEC, METEOR_WEAPON};
        for (w, spec) in [(METEOR_WEAPON, METEOR_SPEC), (ASRAAM_WEAPON, ASRAAM_SPEC)] {
            assert_eq!(t.weapons[w as usize].spec as i32, spec);
        }
        let (meteor, asraam) =
            (&t.missiles[METEOR_SPEC as usize], &t.missiles[ASRAAM_SPEC as usize]);
        assert_eq!((meteor.class, asraam.class), (7, 7));
        assert!(crate::types::ir_aam(ASRAAM_SPEC) && !crate::types::ir_aam(METEOR_SPEC));
        assert!(meteor.lock_range >= 18 * t.missiles[22].lock_range / 10);
        assert!(asraam.lock_range > t.missiles[23].lock_range && asraam.turn > t.missiles[23].turn);
        // The ALARM, appended: its weapon fires it, an anti-radiation missile as the HARM is.
        let alarm = &t.missiles[crate::types::ALARM_SPEC as usize];
        assert_eq!(
            t.weapons[crate::types::ALARM_WEAPON as usize].spec as i32,
            crate::types::ALARM_SPEC
        );
        assert_eq!(alarm.class, t.missiles[24].class, "anti-radiation");
        // The R-77, appended: farther and harder turning than the AA-10, its own model.
        let (aa10, aa12) = (&t.missiles[21], &t.missiles[crate::ai_loadout::AA12 as usize]);
        assert_eq!((aa12.name.as_str(), aa12.model), ("AA-12", 41));
        assert!(aa12.lock_range > aa10.lock_range && aa12.turn > aa10.turn);
        // The Chaparral's and the Burkes' missiles, appended.
        assert_eq!(t.missiles[crate::aaa::MIM72 as usize].name, "MIM-72 Chaparral");
        assert_eq!(t.missiles[crate::naval::SM2 as usize].name, "RIM-66 SM-2MR");
        assert_eq!(t.missiles[crate::naval::SM6 as usize].name, "RIM-174 SM-6");
        // The friendly I-Hawk batteries' missile, appended.
        assert_eq!(t.missiles[crate::aaa::HAWK as usize].name, "MIM-23 Hawk");
        assert_eq!(t.missiles[crate::naval::SEA_MISSILE_SPEC as usize].name, "3M-54");
        assert_eq!((t.weapons.len(), t.compat.len()), (47, 47));
        // The F/A-18E's AIM-174B: the player's air-to-air seeker, reaching beyond the Phoenix.
        use crate::types::{AIM174_SPEC, AIM174_WEAPON};
        assert_eq!(t.weapons[AIM174_WEAPON as usize].spec as i32, AIM174_SPEC);
        let aim174 = &t.missiles[AIM174_SPEC as usize];
        assert_eq!((aim174.name.as_str(), aim174.class), ("AIM-174B", 7));
        assert!(aim174.lock_range > t.missiles[crate::types::PHOENIX_SPEC as usize].lock_range);
        // The F-14's Phoenix and Sparrow: the player's air-to-air seeker, the Phoenix reaching
        // twice as far as the AMRAAM at least.
        use crate::types::{PHOENIX_SPEC, PHOENIX_WEAPON, SPARROW_SPEC, SPARROW_WEAPON};
        assert_eq!(t.weapons[PHOENIX_WEAPON as usize].spec as i32, PHOENIX_SPEC);
        assert_eq!(t.weapons[SPARROW_WEAPON as usize].spec as i32, SPARROW_SPEC);
        let (aim54, aim120) = (&t.missiles[PHOENIX_SPEC as usize], &t.missiles[22]);
        assert_eq!((aim54.class, t.missiles[SPARROW_SPEC as usize].class), (7, 7));
        assert!(aim54.lock_range >= 2 * aim120.lock_range);
        // The Mk 83 and the Mk 84 fall like the Mk 82 and do more to everything it harms.
        let (mk83, mk84) = (crate::types::MK83_WEAPON as usize, crate::types::MK84_WEAPON as usize);
        for (w, less) in [(mk83, 9), (mk84, mk83)] {
            assert_eq!(t.weapons[w].spec, t.weapons[9].spec, "{}", t.weapons[w].short_name);
            assert!(t.compat[w].iter().zip(&t.compat[less]).all(|(a, b)| a > b || *b == 0));
        }
        let shrike = &t.missiles[crate::types::SHRIKE_SPEC as usize];
        let harm = &t.missiles[t.weapons[crate::types::HARM_WEAPON as usize].spec as usize];
        assert_eq!(
            t.weapons[crate::types::SHRIKE_WEAPON as usize].spec as i32,
            crate::types::SHRIKE_SPEC
        );
        assert_eq!(shrike.class, harm.class, "anti-radiation");
        // Some 40% of the HARM's reach, and slower.
        assert!((0.35..0.45).contains(&(shrike.lock_range as f64 / harm.lock_range as f64)));
        assert!(shrike.max_speed < harm.max_speed && shrike.turn < harm.turn);
        // The Sidearm: about half the Shrike's reach, a Sidewinder's agility.
        let sidearm = &t.missiles[crate::types::SIDEARM_SPEC as usize];
        assert_eq!(
            t.weapons[crate::types::SIDEARM_WEAPON as usize].spec as i32,
            crate::types::SIDEARM_SPEC
        );
        assert_eq!(sidearm.class, harm.class, "anti-radiation");
        assert!((0.4..0.6).contains(&(sidearm.lock_range as f64 / shrike.lock_range as f64)));
        assert_eq!(sidearm.turn, t.missiles[t.weapons[0].spec as usize].turn);
        assert_eq!(
            t.weapons[crate::rockets::ZUNI_WEAPON as usize].spec as i32,
            crate::rockets::ZUNI_SPEC
        );
        assert_eq!(t.weapons[crate::jp233::JP233_WEAPON as usize].short_name, "JP233");
        assert_eq!(
            t.weapons[crate::rockets::HYDRA_WEAPON as usize].spec as i32,
            crate::rockets::HYDRA_SPEC
        );
        assert_eq!(
            t.weapons[crate::rockets::APKWS_WEAPON as usize].spec as i32,
            crate::rockets::APKWS_SPEC
        );
        assert_eq!(t.weapons[25].spec as i32, crate::types::SLAMER_SPEC, "SLAM-ER");
        assert_eq!(t.weapons[26].spec as i32, crate::types::JSOW_SPEC, "JSOW");
        assert_eq!(t.weapons[27].spec as i32, crate::types::MALD_SPEC, "MALD");
        assert!(
            t.threats
                .iter()
                .skip(1)
                .all(|r| (50..=500).contains(&r.lethality) && (2..=8).contains(&r.tier))
        );
        // The command center's small drones (but the interceptor) are slower than anything
        // else.
        assert!(t.aircraft.iter().all(|a| {
            let low = if a.kind == AircraftKind::Drone { 50 } else { 100 };
            (low..=900).contains(&a.max_speed)
        }));
        assert!(
            t.missiles
                .iter()
                .all(|m| (0..=2600).contains(&m.max_speed) && (0..=8).contains(&m.turn))
        );
        assert_eq!(t.weapons[19].spec, 0, "guns");
        assert_eq!(t.weapons[22].spec, 0, "gun pod");
        assert_eq!(t.weapons[23].spec as i32, crate::types::CBU105_SPEC, "CBU-105");
        assert_eq!(t.weapons[16].spec, -1, "camera");
        assert_eq!(t.aircraft[22].name, "F-16");
        assert_eq!(t.missiles[t.weapons[1].spec as usize].name, "AIM-120");
    }

    /// The dogfight rules turn after a target ahead, break from one behind.
    #[test]
    fn maneuvers_follow_the_target() {
        assert!(maneuver(1, 4, 1) > 0, "target ahead right: turn right");
        assert!(maneuver(1, 4, 6) < 0, "target ahead left: turn left");
        assert!(maneuver(0, 4, 3) < 0, "attacker behind right: break left");
        assert!(matches!(maneuver(2, 4, 3), 256 | 512 | -4));
    }
}
