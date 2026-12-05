//! The stations' stores on the shipped game data: external fuel tanks are no weapons.

use std::sync::OnceLock;

use stealth_mission::{GameData, Mission, MissionKind, MissionSettings, Seed};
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

fn mission(d: &Data) -> Mission {
    let s = MissionSettings {
        theater: 3,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    stealth_mission::generate(&d.gdata, &s, Seed::Srand(0x1234)).unwrap()
}

/// The external fuel tank (`units.ron`).
const TANK: i32 = 17;
/// The AIM-9 Sidewinder.
const SIDEWINDER: i32 = 0;

/// In the air at 20,000 ft, 450 kt, the HUD in `mode`.
fn flying(mode: HudMode) -> PlayerState {
    PlayerState {
        x: 40_000,
        y: 40_000,
        altitude: 20000,
        height: 20000,
        velocity: 450 * 27,
        gear_up: true,
        fuel: 10000,
        hud_visible: true,
        hud_mode: mode,
        ..Default::default()
    }
}

fn step(sim: &mut Sim, p: &mut PlayerState) -> Vec<SimEvent> {
    let e = sim.step(p, 15);
    p.cmd = Commands::default();
    e
}

/// Tanks are never selected (not at the start, not by the next weapon's key, not by their
/// station), are not fired, and stay on their stations.
#[test]
fn fuel_tanks_are_no_weapons() {
    let d = data();
    let m = mission(d);
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    sim.set_training(true);
    sim.set_loadout(&[(TANK, 1), (SIDEWINDER, 2), (TANK, 1)]);
    assert_eq!(sim.fuel_tanks(), 2);
    assert_eq!(sim.bays().1, 1, "the Sidewinders first");
    let mut p = flying(HudMode::Air);
    for _ in 0..4 {
        p.cmd.next_bay = true;
        step(&mut sim, &mut p);
        assert!(sim.gun_selected() || sim.bays().1 == 1, "a tank selected: {:?}", sim.bays());
    }
    p.cmd.select = Some(0);
    step(&mut sim, &mut p);
    assert_ne!(sim.bays().1, 0, "the tank's station selected");
    // Even with its station forced, a tank does not go.
    sim.select_bay(0);
    assert_eq!(sim.weapon_groups().1, None, "a tank reported selected");
    p.cmd.fire = true;
    step(&mut sim, &mut p);
    assert_eq!(sim.bays().0[0], (TANK, 1));
    assert_eq!(sim.fuel_tanks(), 2);
}

/// Only tanks aboard: nothing is selected (the gun if there is one).
#[test]
fn tanks_alone_select_nothing() {
    let d = data();
    let m = mission(d);
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    sim.set_loadout(&[(TANK, 1), (TANK, 1)]);
    assert_eq!(sim.weapon_groups().1, None);
}

/// Jettisoned stations are empty at once, each reported, none fired; the selection moves on
/// from a jettisoned weapon to the same weapon elsewhere, else to what is left.
#[test]
fn jettisoned_stores_are_gone_unfired() {
    let d = data();
    let m = mission(d);
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    sim.set_training(true);
    sim.set_loadout(&[(TANK, 1), (SIDEWINDER, 1), (1, 2), (SIDEWINDER, 1), (TANK, 1)]);
    assert_eq!(sim.bays().1, 1);
    let mut p = flying(HudMode::Air);
    p.cmd.jettison = 1 << 0 | 1 << 1;
    let events = step(&mut sim, &mut p);
    let gone: Vec<(u8, i32, i32)> = events
        .iter()
        .filter_map(|e| match *e {
            SimEvent::Jettisoned { station, weapon, count } => Some((station, weapon, count)),
            _ => None,
        })
        .collect();
    assert_eq!(gone, vec![(0, TANK, 1), (1, SIDEWINDER, 1)]);
    assert_eq!(&sim.bays().0[..2], &[(-1, 0), (-1, 0)]);
    assert_eq!(sim.fuel_tanks(), 1);
    assert_eq!(sim.bays().1, 3, "the other Sidewinder selected");
    assert!(sim.projectiles().iter().all(|m| m.ttl == 0), "something was fired");
    // Empty stations jettison nothing.
    p.cmd.jettison = 1 << 0;
    assert!(!step(&mut sim, &mut p).iter().any(|e| matches!(e, SimEvent::Jettisoned { .. })));
}
