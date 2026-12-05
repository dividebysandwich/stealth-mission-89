//! Aircraft cannon rounds on ground units: several hits to destroy anything, more on harder
//! targets and from lighter rounds, and only the A-10's and the Apache's destroy tanks.

use std::sync::OnceLock;

use stealth_mission::{GameData, MissionKind, MissionSettings, Seed};
use stealth_sim::aaa::{Fine, GroundKind, GroundUnit, M_PER_MAP};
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

/// Rounds of the aircraft `opts` flies landing on one vehicle of `kind` until it is destroyed
/// (None: 300 rounds do not), from rng seed `seed`.
fn rounds_to_destroy(opts: &SimOptions, kind: GroundKind, seed: usize) -> Option<usize> {
    let d = data();
    let s = MissionSettings { theater: 3, kind: MissionKind::Strike, ..Default::default() };
    let m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(0x4321)).unwrap();
    let mut sim = Sim::with_options(&d.sim, &m, opts.clone());
    let at = (16384.0 * M_PER_MAP, 16384.0 * M_PER_MAP);
    let fine = Some(Fine { e: at.0 as f32, n: at.1 as f32, heading: 0.0 });
    *sim.units_mut() = vec![GroundUnit { kind, x: 16384, y: 16384, fine, ..Default::default() }];
    // Vary the strike rolls on a unit elsewhere.
    for _ in 0..seed {
        sim.drop_gun_round((0.0, 0.0));
    }
    let p = sim.units()[0].map_xy();
    for n in 1..=300 {
        sim.drop_gun_round(p);
        if sim.units()[0].destroyed {
            return Some(n);
        }
    }
    None
}

fn mean(opts: &SimOptions, kind: GroundKind) -> f64 {
    let n: usize = (0..16).map(|s| rounds_to_destroy(opts, kind, s).expect("destroyed")).sum();
    n as f64 / 16.0
}

#[test]
fn it_takes_several_hits_and_more_on_harder_targets() {
    let f16 = SimOptions::default();
    let a10 = SimOptions { a10: true, ..Default::default() };
    for seed in 0..16 {
        assert!(rounds_to_destroy(&f16, GroundKind::ArmyTruck, seed).unwrap() >= 3);
        assert!(rounds_to_destroy(&f16, GroundKind::Bmp2, seed).unwrap() >= 8);
        assert!(rounds_to_destroy(&a10, GroundKind::Bmp2, seed).unwrap() >= 4);
    }
    let (truck, bmp) = (mean(&f16, GroundKind::ArmyTruck), mean(&f16, GroundKind::Bmp2));
    let bmp_a10 = mean(&a10, GroundKind::Bmp2);
    println!("20 mm: truck {truck}, BMP-2 {bmp}; 30 mm: BMP-2 {bmp_a10}");
    assert!(truck < bmp && bmp_a10 < bmp);
}

#[test]
fn only_the_a10_and_the_apache_destroy_tanks() {
    let apache = SimOptions { helicopter: true, gunship: true, apache: true, ..Default::default() };
    let a10 = SimOptions { a10: true, ..Default::default() };
    let cobra = SimOptions { helicopter: true, gunship: true, ..Default::default() };
    for seed in 0..8 {
        assert!(rounds_to_destroy(&a10, GroundKind::T90, seed).unwrap() >= 4);
        assert!(rounds_to_destroy(&apache, GroundKind::Leopard2, seed).unwrap() >= 7);
        assert_eq!(rounds_to_destroy(&SimOptions::default(), GroundKind::T90, seed), None);
        assert_eq!(rounds_to_destroy(&cobra, GroundKind::Leopard2, seed), None);
    }
    // The others' rounds still destroy what is softer.
    assert!(rounds_to_destroy(&cobra, GroundKind::Technical, 0).is_some());
}

/// Realistic damage: a round counts only where it comes down on the vehicle (no reach, no
/// strike rolls): a truck takes three 20 mm hits; rounds 10 m off it (inside the classic reach)
/// do nothing.
#[test]
fn realistic_rounds_must_land_on_the_vehicle() {
    let d = data();
    let s = MissionSettings { theater: 3, kind: MissionKind::Strike, ..Default::default() };
    let m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(0x4321)).unwrap();
    let opts = SimOptions { realistic_damage: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let at = (16384.0 * M_PER_MAP, 16384.0 * M_PER_MAP);
    let fine = Some(Fine { e: at.0 as f32, n: at.1 as f32, heading: 0.0 });
    let kind = GroundKind::ArmyTruck;
    *sim.units_mut() = vec![GroundUnit { kind, x: 16384, y: 16384, fine, ..Default::default() }];
    let (x, y) = sim.units()[0].map_xy();
    // 10 m east of its middle (it is 2.5 m wide).
    for _ in 0..50 {
        sim.drop_gun_round((x + 10.0 / M_PER_MAP, y));
    }
    assert!(!sim.units()[0].destroyed);
    // 2 m ahead of its middle, on it.
    for n in 1..=3 {
        assert!(!sim.units()[0].destroyed, "destroyed after {n} hits");
        sim.drop_gun_round((x, y - 2.0 / M_PER_MAP));
    }
    assert!(sim.units()[0].destroyed);
}
