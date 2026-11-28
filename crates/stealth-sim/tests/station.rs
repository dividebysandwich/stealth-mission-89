//! Campaign: friendly air defence manned by a player (`station`).

use std::sync::OnceLock;

use stealth_mission::{GameData, MissionKind, MissionSettings, Seed};
use stealth_sim::aaa::{GroundKind, NASAMS, PATRIOT};
use stealth_sim::ai_loadout::FighterTask;
use stealth_sim::station::{
    BURST, GEPARD_ROUNDS, GEPARD_TRAVERSE, GEPARD_V0, Guidance, NASAMS_STOCK, PATRIOT_STOCK,
    REFILL_SECONDS, SavedStock, StationCmd,
};
use stealth_sim::*;

struct Data {
    sim: SimData,
    gdata: GameData,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let sim = SimData::load_json(&assets.join("sim")).expect("assets/sim");
        let gdata = GameData::load_json(&assets.join("mission")).expect("assets/mission");
        Data { sim, gdata }
    })
}

fn campaign() -> Sim {
    let d = data();
    let s = MissionSettings {
        theater: 3,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[3].world.clone();
    m.weather = Default::default();
    let mut sim =
        Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() });
    for o in sim.objects_mut().iter_mut() {
        o.unit_type = 0;
    }
    sim.units_mut().clear();
    sim
}

fn idle() -> PlayerState {
    PlayerState { on_ground: true, fuel: 10000, ..Default::default() }
}

fn find(sim: &Sim, flags: i32, name_like: &str) -> usize {
    (3..sim.objects().len())
        .find(|&i| {
            sim.objects()[i].flags & 0xF0F == flags
                && sim.place_name(i).eq_ignore_ascii_case(name_like)
        })
        .expect("object")
}

fn run(sim: &mut Sim, secs: i32) -> Vec<SimEvent> {
    let mut ev = Vec::new();
    for _ in 0..secs * 15 {
        ev.extend(sim.step(&idle(), 15));
    }
    ev
}

const ME: u8 = 0;

/// A friendly Patriot battery by Neuburg and an unarmed enemy fighter (tag 8) on its way
/// there: the battery's radar, the fighter's flight unit.
fn battery() -> (Sim, usize, usize) {
    let mut sim = campaign();
    let home = find(&sim, 0x401, "Neuburg");
    let enemy = find(&sim, 0x001, "Komarno");
    let t = sim.objects()[home];
    let f = sim.spawn_fighter(enemy, t.x, t.y, 8, false, FighterTask::Patrol);
    sim.set_fighter_loadout(f, Default::default());
    sim.place_patriot(t.x + 0x100, t.y);
    let radar = kind_index(&sim, GroundKind::PatriotRadar);
    // In the PAC-3's reach: 30 km east, at 2 km.
    let at = sim.units()[radar];
    hold(&mut sim, f, (at.x + 0x780, at.y, 4000));
    (sim, radar, f)
}

fn kind_index(sim: &Sim, kind: GroundKind) -> usize {
    sim.units().iter().position(|u| u.kind == kind).expect("unit")
}

/// The fighter held over a point (map units, world-unit altitude) for a moment.
fn hold(sim: &mut Sim, f: usize, (x, y, alt): (i32, i32, i32)) {
    let u = &mut sim.flights_mut()[f];
    (u.x, u.y, u.alt) = (x, y, alt);
    (u.wx, u.wy) = (u.x << 5, u.y << 5);
    u.flags |= fflags::AIRBORNE;
}

fn launcher_rounds(sim: &Sim, radar: usize) -> i32 {
    sim.battery_launchers(radar).iter().map(|&k| sim.units()[k].rounds).sum()
}

#[test]
fn a_manned_battery_fires_on_its_lock() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    assert_eq!(sim.station_of(ME).map(|s| s.unit as usize), Some(radar));
    assert_eq!(sim.manned_by(radar), Some(ME));
    assert!(sim.station_command(ME, StationCmd::Fire { launcher: None }).is_err());
    run(&mut sim, 1);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    let before = launcher_rounds(&sim, radar);
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    assert_eq!(launcher_rounds(&sim, radar), before - 1);
    let m: Vec<_> = sim.ai_missiles().iter().filter(|m| m.station.is_some()).collect();
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].spec, PATRIOT);
    assert_eq!(m[0].target, f);
    assert_eq!(m[0].guidance, Some(Guidance::Guided));
    // The launcher begun fires again once ready: it empties before the next one starts.
    let first = sim.next_launcher(radar).expect("launcher");
    assert_eq!(sim.units()[first].rounds, 3);
    assert!(sim.station_command(ME, StationCmd::Fire { launcher: None }).is_err());
    run(&mut sim, 3);
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    assert_eq!(launcher_rounds(&sim, radar), before - 2);
    assert_eq!(sim.units()[first].rounds, 2);
    assert_eq!(sim.next_launcher(radar), Some(first));
}

/// Fighter tag 8 shot down: by a player, and whom.
fn shot_down(ev: &[SimEvent]) -> Option<(bool, Option<u8>)> {
    ev.iter().find_map(|e| match *e {
        SimEvent::CampaignFlightDestroyed { tag: 8, by_player, by, .. } => Some((by_player, by)),
        _ => None,
    })
}

#[test]
fn a_manned_battery_s_kill_is_its_player_s() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 1);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    for _ in 0..20 {
        let _ = sim.station_command(ME, StationCmd::Fire { launcher: None });
        if let Some(by) = shot_down(&run(&mut sim, 4)) {
            assert_eq!(by, (true, Some(ME)));
            return;
        }
    }
    panic!("never shot down");
}

#[test]
fn another_player_cannot_man_a_manned_battery() {
    let (mut sim, radar, _) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    assert!(sim.station_command(1, StationCmd::Man { unit: radar as u16 }).is_err());
    sim.station_command(ME, StationCmd::Leave).unwrap();
    sim.station_command(1, StationCmd::Man { unit: radar as u16 }).unwrap();
    let launcher = kind_index(&sim, GroundKind::PatriotLauncher);
    assert!(sim.station_command(ME, StationCmd::Man { unit: launcher as u16 }).is_err());
}

#[test]
fn going_semi_active_or_changing_the_lock_releases_guided_missiles() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 1);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    let guided = |sim: &Sim| {
        sim.ai_missiles().iter().filter(|m| m.guidance == Some(Guidance::Guided)).count()
    };
    run(&mut sim, 1);
    assert_eq!(guided(&sim), 1, "a guided missile stays guided on its lock");
    sim.station_command(ME, StationCmd::Mode(Guidance::SemiActive)).unwrap();
    assert_eq!(guided(&sim), 0);
    sim.station_command(ME, StationCmd::Mode(Guidance::Guided)).unwrap();
    run(&mut sim, 8);
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    assert_eq!(guided(&sim), 1);
    sim.station_command(ME, StationCmd::Lock(None)).unwrap();
    run(&mut sim, 1);
    assert_eq!(guided(&sim), 0, "the lock changed");
    let semi = sim.ai_missiles().iter().filter(|m| m.guidance == Some(Guidance::SemiActive));
    assert!(semi.count() >= 1, "semi-active missiles fly on at their target");
}

#[test]
fn a_silent_radar_has_no_lock_and_its_missiles_lose_their_target() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 1);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    sim.station_command(ME, StationCmd::Radar(false)).unwrap();
    assert_eq!(sim.station_of(ME).and_then(|s| s.lock), None);
    assert!(sim.station_command(ME, StationCmd::Lock(Some(f as u16))).is_err());
    assert!(sim.ai_missiles().iter().filter(|m| m.station.is_some()).all(|m| m.guidance.is_none()));
    sim.station_command(ME, StationCmd::Radar(true)).unwrap();
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
}

#[test]
fn anti_radiation_missiles_often_lose_a_silent_radar() {
    let (mut sim, radar, _) = battery();
    let from = find(&sim, 0x001, "Komarno");
    let (mut lost, mut hits) = (0, 0);
    for tag in 0..10 {
        // A hit radar's console is gone: repaired, manned and silent again.
        sim.units_mut()[radar].destroyed = false;
        sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
        sim.station_command(ME, StationCmd::Radar(false)).unwrap();
        sim.spawn_sead(from, radar, 60 + tag, false);
        let mut last = None;
        for _ in 0..60 * 30 {
            let arm = sim.ai_missiles().iter().find(|m| m.ground == Some(radar) && m.ground_aaa);
            match (arm, last) {
                (Some(m), _) => last = Some(*m),
                (None, Some(_)) => break,
                (None, None) => {}
            }
            let ev = run(&mut sim, 1);
            hits += ev
                .iter()
                .filter(|e| matches!(e, SimEvent::AaaDestroyed { unit, .. } if *unit == radar))
                .count() as i32;
        }
        let m = last.unwrap_or_else(|| panic!("SEAD aircraft {tag} fired no missile"));
        assert!(m.arm_checked, "the missile had its chance at the silent radar");
        lost += m.arm_lost as i32;
    }
    assert!(lost > 0, "every missile kept the silent radar");
    assert!(lost + hits <= 10, "a lost missile hit: {lost} lost, {hits} hits");
    assert!(hits < 10, "every missile hit the silent radar");
    assert!(hits > 0, "a silent radar cannot be hit at all");
}

#[test]
fn missiles_meet_a_banked_target() {
    // The fighter patrols in a gentle bank, slower than its speed says: the missile steers
    // for (and its fuse expects) where it really goes.
    for (dx, dy) in [(0x880, -0x80), (0x980, 0), (0xA80, 0x80), (0xB80, 0x100)] {
        let (mut sim, radar, f) = battery();
        let at = sim.units()[radar];
        hold(&mut sim, f, (at.x + dx, at.y + dy, 3700));
        sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
        run(&mut sim, 1);
        sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
        sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
        let mut fused = false;
        for _ in 0..15 * 90 {
            let ev = sim.step(&idle(), 15);
            fused |= ev.iter().any(|e| matches!(e, SimEvent::Explosion { kind: -6, .. }));
            if sim.ai_missiles().iter().all(|m| m.station.is_none()) {
                break;
            }
        }
        assert!(fused, "the missile at the fighter ({dx}, {dy}) map units off went past it");
    }
}

#[test]
fn a_launcher_refills_from_the_stockpile_in_real_time() {
    let (mut sim, radar, _) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    let l = sim.battery_launchers(radar)[0];
    assert!(sim.station_command(ME, StationCmd::Refill { unit: l as u16 }).is_err(), "not empty");
    sim.units_mut()[l].rounds = 0;
    assert_eq!(sim.stockpile(l), PATRIOT_STOCK);
    sim.station_command(ME, StationCmd::Refill { unit: l as u16 }).unwrap();
    // The game's own clock does not refill it.
    run(&mut sim, 10);
    sim.tick_refills(REFILL_SECONDS - 1.0);
    assert_eq!(sim.units()[l].rounds, 0);
    assert!(sim.refill_left(l) > 0.0);
    sim.tick_refills(1.0);
    assert_eq!(sim.units()[l].rounds, 4);
    assert_eq!(sim.stockpile(l), PATRIOT_STOCK - 4);
    // Short of missiles: what there is.
    let at = sim.units()[radar];
    sim.restore_stocks(&[SavedStock {
        x: at.x,
        y: at.y,
        kind: GroundKind::PatriotRadar,
        stock: 2,
        stock2: 0,
        stock3: 0,
        stock4: 0,
    }]);
    let l2 = sim.battery_launchers(radar)[1];
    sim.units_mut()[l2].rounds = 0;
    sim.station_command(ME, StationCmd::Refill { unit: l2 as u16 }).unwrap();
    sim.tick_refills(REFILL_SECONDS);
    assert_eq!(sim.units()[l2].rounds, 2);
    assert_eq!(sim.stockpile(l2), 0);
}

#[test]
fn an_unmanned_battery_refills_itself() {
    let (mut sim, radar, _) = battery();
    let l = sim.battery_launchers(radar)[0];
    sim.units_mut()[l].rounds = 0;
    sim.tick_refills(1.0);
    assert!(sim.refill_left(l) > 0.0);
    sim.tick_refills(REFILL_SECONDS);
    assert_eq!(sim.units()[l].rounds, 4);
}

/// The AI empties one launcher before it fires from the next.
#[test]
fn the_ai_fires_one_launcher_empty_first() {
    let (mut sim, radar, f) = battery();
    let at = sim.units()[radar];
    let launchers = sim.battery_launchers(radar);
    assert!(launchers.len() > 1);
    // A launcher begun (not the first): the next shot is its.
    let begun = launchers[1];
    sim.units_mut()[begun].rounds = 2;
    for _ in 0..60 {
        hold(&mut sim, f, (at.x + 0x200, at.y, 4000));
        run(&mut sim, 1);
        if !sim.ai_missiles().is_empty() {
            break;
        }
    }
    assert!(!sim.ai_missiles().is_empty());
    let rounds: Vec<i32> = launchers.iter().map(|&k| sim.units()[k].rounds).collect();
    assert_eq!(sim.units()[begun].rounds, 1, "{rounds:?}");
    assert!(launchers.iter().filter(|&&k| k != begun).all(|&k| sim.units()[k].rounds == 4));
}

#[test]
fn the_ai_leaves_a_manned_battery_alone() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    let at = sim.units()[radar];
    for _ in 0..60 {
        hold(&mut sim, f, (at.x + 0x200, at.y, 4000));
        run(&mut sim, 1);
        assert!(sim.ai_missiles().is_empty(), "the AI fired from a manned battery");
    }
    // Unmanned, it fires.
    sim.station_command(ME, StationCmd::Leave).unwrap();
    let mut fired = false;
    for _ in 0..60 {
        hold(&mut sim, f, (at.x + 0x200, at.y, 4000));
        run(&mut sim, 1);
        fired |= !sim.ai_missiles().is_empty();
    }
    assert!(fired);
}

#[test]
fn losing_the_radar_ends_the_station() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 1);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    sim.units_mut()[radar].destroyed = true;
    run(&mut sim, 1);
    assert!(sim.station_of(ME).is_none());
    assert!(sim.ai_missiles().iter().all(|m| m.guidance.is_none()), "its missiles are lost");
}

#[test]
fn weapons_hold_on_a_friendly_track() {
    let (mut sim, radar, _) = battery();
    let home = find(&sim, 0x401, "Neuburg");
    let t = sim.objects()[home];
    let friend = sim.spawn_fighter(home, t.x, t.y, 9, true, FighterTask::Cap);
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 5);
    hold(&mut sim, friend, (t.x, t.y, 4000));
    sim.station_command(ME, StationCmd::Lock(Some(friend as u16))).unwrap();
    let e = sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap_err();
    assert!(e.tr_in(stealth_i18n::Language::En).contains("Friendly"), "{e}");
}

#[test]
fn a_gepard_burst_brings_down_a_low_raider() {
    let mut sim = campaign();
    let home = find(&sim, 0x401, "Neuburg");
    let enemy = find(&sim, 0x001, "Komarno");
    let o = sim.objects()[home];
    let f = sim.spawn_fighter(enemy, o.x, o.y, 8, false, FighterTask::Patrol);
    sim.set_fighter_loadout(f, Default::default());
    sim.place_defences(o.x, o.y, true, true);
    let g = kind_index(&sim, GroundKind::Gepard);
    // Only the manned Gepard.
    for (k, u) in sim.units_mut().iter_mut().enumerate() {
        u.destroyed = k != g;
    }
    assert_eq!(sim.units()[g].rounds, GEPARD_ROUNDS);
    sim.station_command(ME, StationCmd::Man { unit: g as u16 }).unwrap();
    let at = sim.units()[g];
    // Far: out of range.
    hold(&mut sim, f, (at.x + 0x200, at.y, 1500));
    run(&mut sim, 1);
    hold(&mut sim, f, (at.x + 0x200, at.y, 1500));
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    let e = sim.station_command(ME, StationCmd::Burst).unwrap_err();
    assert!(e.tr_in(stealth_i18n::Language::En).contains("range"), "{e}");
    let mut bursts = 0;
    let mut down = false;
    for _ in 0..40 {
        hold(&mut sim, f, (at.x + 0x30, at.y, 1500));
        if sim.station_command(ME, StationCmd::Burst).is_ok() {
            bursts += 1;
        }
        let ev = run(&mut sim, 2);
        if let Some(by) = shot_down(&ev) {
            // The gunner's kill.
            assert_eq!(by, (true, Some(ME)));
            down = true;
            break;
        }
    }
    assert!(down, "{bursts} bursts never got it");
    // A burst stops when its target is down.
    let used = GEPARD_ROUNDS - sim.units()[g].rounds;
    assert!(
        used > (bursts - 1) * BURST && used <= bursts * BURST,
        "{used} rounds, {bursts} bursts"
    );
}

/// A manned Gepard and an unarmed enemy fighter (tag 8) by Neuburg: the Gepard, the fighter.
fn gepard() -> (Sim, usize, usize) {
    let mut sim = campaign();
    let home = find(&sim, 0x401, "Neuburg");
    let enemy = find(&sim, 0x001, "Komarno");
    let o = sim.objects()[home];
    let f = sim.spawn_fighter(enemy, o.x, o.y, 8, false, FighterTask::Patrol);
    sim.set_fighter_loadout(f, Default::default());
    sim.place_defences(o.x, o.y, true, true);
    let g = kind_index(&sim, GroundKind::Gepard);
    for (k, u) in sim.units_mut().iter_mut().enumerate() {
        u.destroyed = k != g;
    }
    sim.station_command(ME, StationCmd::Man { unit: g as u16 }).unwrap();
    (sim, g, f)
}

#[test]
fn a_gepard_is_slewed_by_hand_without_a_lock() {
    let (mut sim, g, _) = gepard();
    sim.units_mut()[g].aim_az = 0.0;
    sim.units_mut()[g].aim_el = 0.3;
    // Faster than it can: limited to its traverse.
    sim.station_command(ME, StationCmd::Slew { az: 5.0, el: 5.0 }).unwrap();
    run(&mut sim, 1);
    let u = sim.units()[g];
    assert!((u.aim_az - GEPARD_TRAVERSE).abs() < 0.01, "{}", u.aim_az);
    run(&mut sim, 3);
    assert!(sim.units()[g].aim_el < 1.5, "stops at its limit");
    sim.station_command(ME, StationCmd::Slew { az: 0.0, el: 0.0 }).unwrap();
    let before = sim.units()[g];
    run(&mut sim, 1);
    assert_eq!(sim.units()[g].aim_az, before.aim_az);
    assert!(sim.units()[g].rounds == GEPARD_ROUNDS, "no rounds without the trigger");
}

#[test]
fn a_gepard_without_a_lock_fires_one_burst_along_its_barrels() {
    let (mut sim, g, f) = gepard();
    let at = sim.units()[g];
    let to = (at.x + 0x30, at.y, 1500);
    // Held all but still (no lead; at a standstill the AI would scramble it).
    let stop = |sim: &mut Sim| {
        hold(sim, f, to);
        sim.flights_mut()[f].speed = 1;
    };
    stop(&mut sim);
    run(&mut sim, 1);
    // Laid on the fighter by hand.
    let m = stealth_sim::types::WU_METRES;
    let p = at.metres();
    let (east, up) = ((to.0 << 5) as f64 * m - p[0], to.2 as f64 * m - p[2]);
    sim.units_mut()[g].aim_az = std::f32::consts::FRAC_PI_2;
    sim.units_mut()[g].aim_el = up.atan2(east) as f32;
    // One press, one burst: not another while it fires.
    sim.station_command(ME, StationCmd::Burst).unwrap();
    let e = sim.station_command(ME, StationCmd::Burst).unwrap_err();
    assert!(e.tr_in(stealth_i18n::Language::En).contains("Firing"), "{e}");
    run(&mut sim, 3);
    assert_eq!(sim.units()[g].rounds, GEPARD_ROUNDS - BURST);
    assert_eq!(sim.units()[g].burst, 0);
    let mut bursts = 1;
    let mut down = false;
    for _ in 0..10 {
        if sim.station_command(ME, StationCmd::Burst).is_ok() {
            bursts += 1;
        }
        for _ in 0..15 * 2 {
            stop(&mut sim);
            let ev = sim.step(&idle(), 15);
            down |=
                ev.iter().any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: 8, .. }));
        }
        if down {
            break;
        }
    }
    assert!(down, "{bursts} bursts never got it");
    assert_eq!(sim.units()[g].rounds, GEPARD_ROUNDS - bursts * BURST);
}

#[test]
fn a_gepard_laid_by_hand_on_the_lead_brings_down_a_moving_raider() {
    let (mut sim, g, f) = gepard();
    let at = sim.units()[g];
    let mut down = false;
    for _ in 0..10 {
        // Flying past northward at 350 kt: laid where the console's camera draws its lead
        // (its velocity over a step, as the camera has it).
        hold(&mut sim, f, (at.x + 0x30, at.y + 0x10, 1500));
        (sim.flights_mut()[f].heading, sim.flights_mut()[f].speed) = (0, 350);
        let (before, _) = sim.track_alive(f).expect("airborne");
        sim.step(&idle(), 15);
        let (pos, _) = sim.track_alive(f).expect("airborne");
        let vel = [0, 1, 2].map(|k| (pos[k] - before[k]) * 15.0);
        let (az, el, _) = stealth_sim::aaa::lead(at.metres(), pos, vel, GEPARD_V0);
        sim.units_mut()[g].aim_az = az as f32;
        sim.units_mut()[g].aim_el = el as f32;
        sim.station_command(ME, StationCmd::Burst).unwrap();
        let ev = run(&mut sim, 3);
        if ev.iter().any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: 8, .. })) {
            down = true;
            break;
        }
    }
    assert!(down, "never got it");
}

#[test]
fn one_launcher_fires_its_missiles_within_seconds() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 1);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    let l = sim.battery_launchers(radar)[0];
    let fire = StationCmd::Fire { launcher: Some(l as u16) };
    sim.station_command(ME, fire.clone()).unwrap();
    assert!(sim.station_command(ME, fire.clone()).is_err(), "not at once");
    run(&mut sim, 3);
    sim.station_command(ME, fire).unwrap();
    assert_eq!(sim.units()[l].rounds, 2);
}

#[test]
fn no_shot_beyond_the_pac3_reach() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    let at = sim.units()[radar];
    // 130 km east.
    hold(&mut sim, f, (at.x + 8320, at.y, 16000));
    run(&mut sim, 1);
    hold(&mut sim, f, (at.x + 8320, at.y, 16000));
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    let e = sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap_err();
    assert!(e.tr_in(stealth_i18n::Language::En).contains("range"), "{e}");
}

#[test]
fn captures_reuse_the_wrecks_and_a_friendly_field_keeps_its_gepard() {
    let mut sim = campaign();
    let home = find(&sim, 0x401, "Neuburg");
    let o = sim.objects()[home];
    sim.place_defences(o.x, o.y, true, true);
    let len = sim.units().len();
    for i in 0..60 {
        let blue = i % 2 == 1;
        sim.place_defences(o.x, o.y, true, blue);
        sim.wreck_defences(o.x, o.y, blue, 10);
        if blue {
            let k =
                sim.units().iter().enumerate().position(|(k, u)| {
                    u.kind == GroundKind::Gepard && !u.destroyed && sim.aaa_blue(k)
                });
            assert!(k.is_some(), "capture {i}: no Gepard");
            assert_eq!(sim.units()[k.unwrap()].rounds, GEPARD_ROUNDS);
        }
    }
    assert!(sim.units().len() <= len + 12, "{} units from {len}", sim.units().len());
}

/// A PAC-3 reaches an aircraft that holds still 78 km out (the old one fell short).
#[test]
fn a_pac3_reaches_78_km() {
    let (mut sim, radar, f) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    let at = sim.units()[radar];
    let p = (at.x + 4992, at.y, 16000);
    hold(&mut sim, f, p);
    run(&mut sim, 1);
    hold(&mut sim, f, p);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    for _ in 0..300 {
        hold(&mut sim, f, p);
        run(&mut sim, 1);
        if sim.flights()[f].flags & fflags::DESTROYED != 0 {
            return;
        }
        if !sim.ai_missiles().iter().any(|m| m.station.is_some()) {
            break;
        }
    }
    panic!("the missile fell short");
}

/// A friendly NASAMS battery by Neuburg and an unarmed enemy fighter (tag 8) 20 km east of it
/// at 2 km: the Sentinel radar, the fighter's flight unit.
fn nasams() -> (Sim, usize, usize) {
    let mut sim = campaign();
    let home = find(&sim, 0x401, "Neuburg");
    let enemy = find(&sim, 0x001, "Komarno");
    let t = sim.objects()[home];
    let f = sim.spawn_fighter(enemy, t.x, t.y, 8, false, FighterTask::Patrol);
    sim.set_fighter_loadout(f, Default::default());
    sim.place_nasams(t.x + 0x100, t.y);
    let radar = kind_index(&sim, GroundKind::NasamsRadar);
    let at = sim.units()[radar];
    hold(&mut sim, f, (at.x + 0x500, at.y, 4000));
    (sim, radar, f)
}

#[test]
fn a_manned_nasams_fires_aim120s_from_six_canister_launchers() {
    let (mut sim, radar, f) = nasams();
    assert_eq!(sim.battery_launchers(radar).len(), 3);
    assert!(sim.battery_launchers(radar).iter().all(|&l| sim.units()[l].rounds == 6));
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    run(&mut sim, 1);
    assert_eq!(sim.stockpile(radar), NASAMS_STOCK);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap();
    assert_eq!(launcher_rounds(&sim, radar), 17);
    let m: Vec<_> = sim.ai_missiles().iter().filter(|m| m.station.is_some()).collect();
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].spec, NASAMS);
    assert!(m[0].flight.is_some(), "the realistic missile flight");
}

/// Reloads under way keep their missiles: with 8 left, one empty launcher reloads in full, a
/// second gets no partial load while it does, and the rest goes to it once the first is done.
#[test]
fn no_nasams_reload_without_the_missiles_for_it() {
    let (mut sim, radar, _) = nasams();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    let at = sim.units()[radar];
    sim.restore_stocks(&[SavedStock {
        x: at.x,
        y: at.y,
        kind: GroundKind::NasamsRadar,
        stock: 8,
        stock2: 0,
        stock3: 0,
        stock4: 0,
    }]);
    let l = sim.battery_launchers(radar);
    for &k in &l {
        sim.units_mut()[k].rounds = 0;
    }
    let refill =
        |sim: &mut Sim, k: usize| sim.station_command(ME, StationCmd::Refill { unit: k as u16 });
    refill(&mut sim, l[0]).unwrap();
    assert_eq!(sim.stockpile_free(radar), 2);
    let e = refill(&mut sim, l[1]).unwrap_err();
    assert!(e.tr_in(stealth_i18n::Language::En).contains("Not enough"), "{e}");
    assert!(refill(&mut sim, l[2]).is_err());
    sim.tick_refills(REFILL_SECONDS);
    assert_eq!(sim.units()[l[0]].rounds, 6);
    assert_eq!(sim.stockpile(radar), 2);
    // Nothing else under way: the last two.
    refill(&mut sim, l[1]).unwrap();
    assert!(refill(&mut sim, l[2]).is_err());
    sim.tick_refills(REFILL_SECONDS);
    assert_eq!(sim.units()[l[1]].rounds, 2);
    assert_eq!(sim.stockpile(radar), 0);
}

#[test]
fn no_nasams_shot_beyond_40_km() {
    let (mut sim, radar, f) = nasams();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    let at = sim.units()[radar];
    // 45 km east: in a Patriot's reach, not a NASAMS's.
    let p = (at.x + 2880, at.y, 12000);
    hold(&mut sim, f, p);
    run(&mut sim, 1);
    hold(&mut sim, f, p);
    sim.station_command(ME, StationCmd::Lock(Some(f as u16))).unwrap();
    let e = sim.station_command(ME, StationCmd::Fire { launcher: None }).unwrap_err();
    assert!(e.tr_in(stealth_i18n::Language::En).contains("range"), "{e}");
}

/// A battery without power and fuel cannot be manned; its crew (a player) is sent off.
#[test]
fn an_offline_battery_cannot_be_manned() {
    let (mut sim, radar, _) = battery();
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
    sim.set_unit_cut(radar, stealth_sim::aaa::CUT_POWER | stealth_sim::aaa::CUT_FUEL);
    run(&mut sim, 1);
    assert_eq!(sim.station_of(ME), None);
    assert!(sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).is_err());
    sim.set_unit_cut(radar, stealth_sim::aaa::CUT_FUEL);
    sim.station_command(ME, StationCmd::Man { unit: radar as u16 }).unwrap();
}
