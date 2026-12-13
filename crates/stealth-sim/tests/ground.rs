//! The campaign's ground war: convoys driving, seeing and fighting.

use std::sync::OnceLock;

use stealth_mission::{GameData, Mission, MissionKind, MissionSettings, Seed};
use stealth_sim::aaa::GroundKind;
use stealth_sim::ground::GroundGun;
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

/// A Central Europe campaign simulation without any air defences.
fn campaign() -> (Mission, Sim) {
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
    (m, sim)
}

fn idle() -> PlayerState {
    PlayerState { on_ground: true, fuel: 10000, ..Default::default() }
}

fn run(sim: &mut Sim, secs: i32) -> Vec<SimEvent> {
    let ps = idle();
    let mut ev = Vec::new();
    for _ in 0..secs * 15 {
        ev.extend(sim.step(&ps, 15));
    }
    ev
}

/// Open country in the north-west of Central Europe (no relief and no hills between these
/// points).
const Y: i32 = 0x1400;
const X: i32 = 0x1140;
/// Map units per kilometre.
const KM: i32 = 64;

fn metres(sim: &Sim, k: usize) -> [f64; 2] {
    let m = sim.units()[k].metres();
    [m[0], m[1]]
}

#[test]
fn a_convoy_drives_its_route_at_road_speed() {
    let (_, mut sim) = campaign();
    let kinds = [GroundKind::Leopard2, GroundKind::Gepard, GroundKind::Bradley];
    sim.spawn_convoy(7, true, &kinds, &[(X, Y), (X + 40 * KM, Y)]);
    assert_eq!(sim.convoys().len(), 1);
    assert_eq!(sim.units().len(), 3);
    let start = metres(&sim, 0);
    // The column strings out behind its head, 60 m apart, facing east.
    assert!((start[0] - metres(&sim, 2)[0] - 120.0).abs() < 1.0);
    run(&mut sim, 60);
    let head = metres(&sim, 0);
    assert!((head[0] - start[0] - 1200.0).abs() < 25.0, "{head:?} from {start:?}");
    assert!((head[1] - start[1]).abs() < 1.0);
    let f = sim.units()[0].fine.unwrap();
    assert!((f.heading - std::f32::consts::FRAC_PI_2).abs() < 1e-3);
    assert!(sim.unit_moving(1) && sim.unit_convoy(1) == 7);
    sim.end_convoy(7);
    run(&mut sim, 5);
    assert_eq!(metres(&sim, 0), head);
}

#[test]
fn ground_units_see_within_sight_range() {
    let (_, mut sim) = campaign();
    sim.spawn_convoy(1, true, &[GroundKind::Leopard2], &[(X, Y), (X + KM, Y)]);
    sim.spawn_convoy(2, false, &[GroundKind::T90], &[(X + 3 * KM, Y), (X + 4 * KM, Y)]);
    sim.spawn_convoy(3, false, &[GroundKind::Bmp2], &[(X + 9 * KM, Y), (X + 10 * KM, Y)]);
    sim.end_convoy(1);
    sim.end_convoy(2);
    sim.end_convoy(3);
    run(&mut sim, 2);
    assert!(sim.unit_seen_by(1, true), "T-90 at 3 km");
    assert!(!sim.unit_seen_by(2, true), "BMP-2 at 9 km");
    assert!(sim.unit_seen_by(0, false));
    assert!(sim.unit_seen_by(0, true), "own side");
}

#[test]
fn opposing_columns_halt_and_fight() {
    let (_, mut sim) = campaign();
    let blue =
        [GroundKind::Leopard2, GroundKind::Leopard2, GroundKind::Bradley, GroundKind::Gepard];
    let red = [GroundKind::T90, GroundKind::T90, GroundKind::Bmp2, GroundKind::Zsu];
    sim.spawn_convoy(1, true, &blue, &[(X, Y), (X + 30 * KM, Y)]);
    sim.spawn_convoy(2, false, &red, &[(X + 12 * KM, Y), (X - 20 * KM, Y)]);
    let ev = run(&mut sim, 600);
    let shots = ev.iter().filter(|e| matches!(e, SimEvent::GroundShot { .. })).count();
    let kills: Vec<usize> = ev
        .iter()
        .filter_map(|e| match *e {
            SimEvent::AaaDestroyed { unit, by: None } => Some(unit),
            _ => None,
        })
        .collect();
    assert!(shots > 4, "{shots} shots");
    assert!(!kills.is_empty());
    // Every kill is the other side's: no one fires on his own.
    for e in &ev {
        if let SimEvent::GroundShot { from, to, .. } = *e {
            assert_ne!(sim.aaa_blue(from), sim.aaa_blue(to));
        }
    }
    // A tank fires a round every 5 to 9 s; the autocannons fire bursts a few tenths apart.
    let mut last: Vec<Option<usize>> = vec![None; sim.units().len()];
    let mut cannon = 0;
    let ps = idle();
    let (_, mut again) = campaign();
    again.spawn_convoy(1, true, &blue, &[(X, Y), (X + 30 * KM, Y)]);
    again.spawn_convoy(2, false, &red, &[(X + 12 * KM, Y), (X - 20 * KM, Y)]);
    for frame in 0..600 * 15 {
        for e in again.step(&ps, 15) {
            if let SimEvent::GroundShot { from, gun, kill, hit, .. } = e {
                assert!(!kill || hit);
                if let Some(t) = last[from] {
                    let gap = frame - t;
                    match gun {
                        GroundGun::Tank => assert!((70..=140).contains(&gap), "{gap} frames"),
                        _ => assert!(gap >= 1),
                    }
                }
                cannon += (gun == GroundGun::Cannon) as i32;
                last[from] = Some(frame);
            }
        }
    }
    // They closed in far enough for the infantry fighting vehicles' autocannons too.
    assert!(cannon > 10, "{cannon} autocannon rounds");
    // They stopped to fight: neither drove through the other while it still stood.
    let left = |side: std::ops::Range<usize>| side.filter(|&k| !sim.units()[k].destroyed).count();
    if left(0..4) > 0 && left(4..8) > 0 {
        assert!(metres(&sim, 0)[0] < metres(&sim, 4)[0] + 100.0);
    }
    assert!(left(0..4) + left(4..8) <= 5, "{} {}", left(0..4), left(4..8));
}

/// A tank with a hill between it and the enemy holds its fire, even while its side (a Gepard
/// over there) sees the enemy; the enemy in the open gets fired at.
#[test]
fn tanks_do_not_fire_through_hills() {
    let (_, mut sim) = campaign();
    let hills = hills::Hills::from_bytes(vec![255; hills::DIM * hills::DIM]).unwrap();
    let h = |x: i32| {
        let m = stealth_sim::ground::metres_of(x, Y);
        hills.height_m(m[0], m[1]) as f64
    };
    // A ridge between a and b (1.2 km apart), and open ground from b to c 300 m on.
    let open = |b: i32, c: i32| {
        let (hb, hc) = (h(b) + 2.0, h(c) + 2.0);
        (b..=c).all(|x| h(x) <= hb + (hc - hb) * (x - b) as f64 / (c - b) as f64)
    };
    let a = (X..X + 200 * KM)
        .step_by(4)
        .find(|&a| {
            let (b, c) = (a + 6 * KM / 5, a + 3 * KM / 2);
            (a..b).map(h).fold(0.0, f64::max) > h(a).max(h(b)) + 30.0 && open(b, c)
        })
        .expect("a ridge");
    let (b, c) = (a + 6 * KM / 5, a + 3 * KM / 2);
    sim.set_hills(hills.clone());
    sim.spawn_convoy(1, true, &[GroundKind::Leopard2], &[(a, Y), (a - KM, Y)]);
    sim.spawn_convoy(2, false, &[GroundKind::T90], &[(b, Y), (b + KM, Y)]);
    sim.spawn_convoy(3, true, &[GroundKind::Gepard], &[(c, Y), (c + KM, Y)]);
    for tag in 1..=3 {
        sim.end_convoy(tag);
    }
    let mut ev = run(&mut sim, 1);
    assert!(sim.unit_seen_by(1, true), "the Gepard sees the T-90");
    ev.extend(run(&mut sim, 30));
    let from = |k: usize| {
        ev.iter().filter(|e| matches!(**e, SimEvent::GroundShot { from, .. } if from == k)).count()
    };
    assert_eq!(from(0), 0, "the Leopard fired through the hill");
    assert!(from(1) > 0, "the T-90 fires at the Gepard in the open");
}

/// Two infantry fighting vehicles 1.5 km apart fire bursts of 3 to 5 at each other, a dozen
/// hits or so to knock one out.
#[test]
fn infantry_fighting_vehicles_fire_bursts() {
    let (_, mut sim) = campaign();
    sim.spawn_convoy(1, true, &[GroundKind::Bradley], &[(X, Y), (X + KM, Y)]);
    sim.spawn_convoy(2, false, &[GroundKind::Bmp2], &[(X + 3 * KM / 2, Y), (X + 3 * KM, Y)]);
    sim.end_convoy(1);
    sim.end_convoy(2);
    let ps = idle();
    let mut rounds: Vec<(usize, i32, bool)> = Vec::new();
    for frame in 0..300 * 15 {
        for e in sim.step(&ps, 15) {
            if let SimEvent::GroundShot { from, gun, hit, .. } = e {
                assert_eq!(gun, GroundGun::Cannon);
                rounds.push((from, frame, hit));
            }
        }
        if sim.units().iter().any(|u| u.destroyed) {
            break;
        }
    }
    let loser = (0..2).find(|&k| sim.units()[k].destroyed).expect("one knocked out");
    let hits = rounds.iter().filter(|r| r.0 != loser && r.2).count();
    assert!((8..=16).contains(&hits), "{hits} hits");
    // Bursts: rounds 4 or 5 frames apart, then a pause of seconds.
    let mine: Vec<i32> = rounds.iter().filter(|r| r.0 != loser).map(|r| r.1).collect();
    let gaps: Vec<i32> = mine.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.iter().all(|&g| (3..=5).contains(&g) || g >= 30), "{gaps:?}");
    let pauses = gaps.iter().filter(|&&g| g >= 30).count();
    let per_burst = mine.len() as f64 / (pauses + 1) as f64;
    assert!((3.0..=5.0).contains(&per_burst), "{per_burst}");
}

#[test]
fn a_garrison_fights_the_convoy_that_attacks_it() {
    let (_, mut sim) = campaign();
    let (gx, gy) = (X + 10 * KM, Y);
    sim.place_defences(gx, gy, false, false);
    let garrison: Vec<usize> =
        (0..sim.units().len()).filter(|&k| sim.units()[k].kind.armour()).collect();
    assert_eq!(garrison.len(), 3);
    assert!(garrison.iter().all(|&k| !sim.aaa_blue(k)));
    let first = sim.units().len();
    let blue =
        [GroundKind::Leopard2, GroundKind::Leopard2, GroundKind::Leopard2, GroundKind::Bradley];
    sim.spawn_convoy(5, true, &blue, &[(X, Y), (gx, gy)]);
    let ev = run(&mut sim, 900);
    assert!(
        ev.iter()
            .any(|e| matches!(*e, SimEvent::GroundShot { from, .. } if garrison.contains(&from)))
    );
    assert!(ev.iter().any(|e| matches!(*e, SimEvent::GroundShot { from, .. } if from >= first)));
    // Whoever is left of the convoy closed in on the place.
    let live: Vec<usize> =
        (first..sim.units().len()).filter(|&k| !sim.units()[k].destroyed).collect();
    let goal = stealth_sim::ground::metres_of(gx, gy);
    for k in live {
        let p = metres(&sim, k);
        assert!((p[0] - goal[0]).hypot(p[1] - goal[1]) < 2100.0, "{k} at {p:?}");
    }
}

#[test]
fn a_client_mirrors_the_convoys() {
    let (_, mut host) = campaign();
    let (_, mut client) = campaign();
    sim_mirror(&mut host, &mut client);
    host.spawn_convoy(3, false, &[GroundKind::T90, GroundKind::Bmp2], &[(X, Y), (X, Y + 30 * KM)]);
    let mut base = stealth_sim::net::SlowBase::default();
    for _ in 0..40 {
        run(&mut host, 1);
        client.apply_world_slow(&host.world_slow(&mut base));
        client.apply_world_fast(&host.world_fast());
    }
    assert_eq!(client.units().len(), 2);
    for k in 0..2 {
        assert_eq!(client.units()[k].fine, host.units()[k].fine);
        assert_eq!(
            (client.units()[k].x, client.units()[k].y),
            (host.units()[k].x, host.units()[k].y)
        );
    }
    assert!(client.unit_moving(0));
    // A vehicle knocked out on the march: its wreck stays where it was hit, on the client too.
    host.units_mut()[1].destroyed = true;
    for _ in 0..3 {
        run(&mut host, 1);
        client.apply_world_slow(&host.world_slow(&mut base));
        client.apply_world_fast(&host.world_fast());
    }
    assert!(client.units()[1].destroyed);
    assert_eq!(client.units()[1].fine, host.units()[1].fine);
    assert_eq!(client.units()[0].fine, host.units()[0].fine);
}

fn sim_mirror(_host: &mut Sim, client: &mut Sim) {
    client.units_mut().clear();
}

/// The targeting pod's lock on a vehicle: the designated point drives with it.
#[test]
fn a_designated_vehicle_carries_the_point_with_it() {
    let (_, mut sim) = campaign();
    sim.spawn_convoy(4, false, &[GroundKind::T90], &[(X, Y), (X + 30 * KM, Y)]);
    let (x, y) = Sim::map_to_world(X + 2 * KM, Y + KM);
    let mut p = PlayerState {
        x,
        y,
        altitude: 3000,
        height: 3000,
        velocity: 300 * 27,
        gear_up: true,
        fuel: 10000,
        hud_visible: true,
        hud_mode: HudMode::Gnd,
        ..Default::default()
    };
    // In the world (off a friendly airfield), then over the tank.
    let base = (3..sim.objects().len())
        .find(|&i| {
            sim.objects()[i].flags & (oflags::AIRFIELD | oflags::FRIENDLY)
                == oflags::AIRFIELD | oflags::FRIENDLY
        })
        .expect("a friendly airfield");
    sim.respawn_player(base, None);
    sim.step(&p, 15);
    p.cmd.designate_unit = Some(0);
    sim.step(&p, 15);
    p.cmd = Commands::default();
    assert_eq!(sim.targeting().ground, Some(0), "{:?}", sim.targeting());
    let start = sim.objects()[0];
    for _ in 0..15 * 10 {
        sim.step(&p, 15);
    }
    let now = sim.objects()[0];
    // The map unit it stands in (the weapons aim at its middle).
    let (ux, uy) = sim.units()[0].map_xy();
    assert_eq!((now.x, now.y), (ux.floor() as i32, uy.floor() as i32));
    // 200 m east in ten seconds.
    assert!((now.x - start.x - 13).abs() <= 1, "{start:?} -> {now:?}");
    assert_eq!(sim.targeting().ground, Some(0));
}

/// A column that took its place hands over to the place's garrison: its vehicles leave the
/// world (no wrecks) and the new owner's usual garrison stands there in their slots.
#[test]
fn a_column_that_took_its_place_hands_over_to_the_garrison() {
    let (_, mut sim) = campaign();
    let (gx, gy) = (X + 10 * KM, Y);
    let blue = [
        GroundKind::Leopard2,
        GroundKind::Leopard2,
        GroundKind::Bradley,
        GroundKind::Bradley,
        GroundKind::Gepard,
    ];
    sim.spawn_convoy(5, true, &blue, &[(gx - KM, gy), (gx, gy)]);
    run(&mut sim, 5);
    sim.end_convoy(5);
    let column: Vec<usize> = (0..sim.units().len()).filter(|&k| sim.unit_convoy(k) == 5).collect();
    assert_eq!(column.len(), 5);
    let before = sim.units().len();
    sim.convoys_hand_over(gx, gy, true);
    sim.place_defences(gx, gy, false, true);
    // The column is gone (not wrecks) or its slots hold the garrison now.
    for &k in &column {
        let u = sim.units()[k];
        assert!(u.gone && u.destroyed || sim.unit_convoy(k) == 0, "{k}: {u:?}");
    }
    let near = |k: usize| {
        let u = sim.units()[k];
        (u.x - gx).abs() < 0x180 && (u.y - gy).abs() < 0x180
    };
    let live: Vec<GroundKind> = (0..sim.units().len())
        .filter(|&k| near(k) && !sim.units()[k].destroyed)
        .map(|k| sim.units()[k].kind)
        .collect();
    assert_eq!(live.iter().filter(|k| k.tank()).count(), 2, "{live:?}");
    assert_eq!(live.iter().filter(|k| k.carrier()).count(), 1, "{live:?}");
    assert!(sim.units().len() <= before + 1, "the slots were reused");
}

#[test]
fn a_supply_convoy_drives_to_its_base_and_leaves_the_world() {
    let (_, mut sim) = campaign();
    let kinds =
        [GroundKind::Technical, GroundKind::ArmyTruck, GroundKind::CivTruck, GroundKind::ArmyTruck];
    let a = stealth_sim::ground::metres_of(X, Y);
    let route = [a, [a[0] + 3000.0, a[1]]];
    sim.spawn_supply_convoy(9, false, &kinds, &route, 0.0);
    assert_eq!(sim.units().len(), 4);
    // Driving east, in the right-hand lane: south of the road's middle.
    run(&mut sim, 5);
    let lane = a[1] - metres(&sim, 0)[1];
    assert!((lane - stealth_sim::ground::SUPPLY_LANE).abs() < 0.1, "{lane} m right");
    // A truck is lost on the way.
    sim.units_mut()[2].destroyed = true;
    let ev = run(&mut sim, 200);
    let arrived: Vec<_> =
        ev.iter().filter(|e| matches!(e, SimEvent::SupplyConvoyArrived { .. })).collect();
    assert_eq!(arrived, [&SimEvent::SupplyConvoyArrived { tag: 9, trucks: 2 }]);
    assert!(sim.convoys().is_empty());
    assert!(sim.units().iter().enumerate().all(|(k, u)| u.destroyed && (u.gone || k == 2)));
}

#[test]
fn a_cut_road_turns_the_trucks_back_short_of_the_gap() {
    let (_, mut sim) = campaign();
    let a = stealth_sim::ground::metres_of(X, Y);
    let route = [a, [a[0] + 20_000.0, a[1]]];
    let kinds =
        [GroundKind::CivTruck, GroundKind::Technical, GroundKind::CivTruck, GroundKind::ArmyTruck];
    // Column 1 far short of the gap; column 2 across it when it comes down (its head 200 m
    // past it, its tail 100 m short of it after 10 s).
    sim.spawn_supply_convoy(1, false, &kinds, &route, 0.0);
    sim.spawn_supply_convoy(2, false, &kinds, &route, 9_900.0);
    run(&mut sim, 10);
    let gap = [a[0] + 10_200.0, a[1]];
    sim.cut_supply(gap, 50.0);
    let ev = run(&mut sim, 600);
    let of = |tag| -> Vec<&SimEvent> {
        ev.iter()
            .filter(|e| {
                matches!(e, SimEvent::SupplyConvoyArrived { tag: t, .. } | SimEvent::SupplyTurnedBack { tag: t, .. } if *t == tag)
            })
            .collect()
    };
    // Column 1 drives up to the gap and turns back with its three trucks.
    assert_eq!(
        of(1),
        [
            &SimEvent::SupplyTurnedBack { tag: 1, trucks: 3 },
            &SimEvent::SupplyConvoyArrived { tag: 1, trucks: 0 }
        ]
    );
    let head = metres(&sim, 0);
    assert!(head[0] < gap[0] - 49.0 && head[0] > gap[0] - 52.0, "stopped at {head:?}");
    // Column 2: its head (200 m past the gap) and the technical (100 m past) drive on, the
    // truck on the span goes down with it, its last truck (100 m short) turns back at once.
    assert_eq!(
        of(2),
        [
            &SimEvent::SupplyTurnedBack { tag: 2, trucks: 1 },
            &SimEvent::SupplyConvoyArrived { tag: 2, trucks: 1 }
        ]
    );
}

#[test]
fn convoys_stand_still_without_fuel() {
    let (_, mut sim) = campaign();
    let kinds = [GroundKind::Leopard2, GroundKind::Bradley];
    sim.spawn_convoy(7, true, &kinds, &[(X, Y), (X + 40 * KM, Y)]);
    let a = stealth_sim::ground::metres_of(X, Y + 2 * KM);
    let trucks = [GroundKind::ArmyTruck, GroundKind::CivTruck];
    sim.spawn_supply_convoy(9, false, &trucks, &[a, [a[0] + 3000.0, a[1]]], 0.0);
    let dry = |blue| stealth_sim::ground::DryArea { blue, at: a, r: 5000.0 };
    // The other side's fuel depot is no matter to them.
    sim.set_dry_areas(vec![dry(true)]);
    run(&mut sim, 2);
    let (tank, truck) = (metres(&sim, 0), metres(&sim, 2));
    run(&mut sim, 30);
    assert_eq!(metres(&sim, 0), tank, "the friendly column drove without fuel");
    assert!(metres(&sim, 2)[0] > truck[0] + 100.0, "the enemy's trucks stopped");
    sim.set_dry_areas(vec![dry(false)]);
    run(&mut sim, 2);
    let truck = metres(&sim, 2);
    run(&mut sim, 30);
    assert_eq!(metres(&sim, 2), truck, "the trucks drove without fuel");
    assert!(metres(&sim, 0)[0] > tank[0] + 100.0, "the column did not set off again");
}

/// Tanks drive past a facility's building: the ground war leaves it to the aircraft.
#[test]
fn tanks_leave_buildings_alone() {
    let (_, mut sim) = campaign();
    let depot = sim.place_structure(GroundKind::FuelDepot, X + 2 * KM, Y + 10, false, 0.0).unwrap();
    sim.spawn_convoy(7, true, &[GroundKind::Leopard2], &[(X, Y), (X + 20 * KM, Y)]);
    let ev = run(&mut sim, 200);
    assert!(!sim.units()[depot].destroyed);
    assert!(!ev.iter().any(|e| matches!(e, SimEvent::AaaDestroyed { .. })));
    assert!(metres(&sim, 1)[0] > metres(&sim, depot)[0] + 1000.0, "the tank halted for it");
}
