//! Custom missions (the mission editor's) in the simulation: the aircraft fly their routes and
//! do what the waypoints say, columns drive theirs round and round, aircraft start on runways
//! and carrier decks, the player in the air, and the targets are done once destroyed.

use std::sync::OnceLock;

use stealth_mission::custom::*;
use stealth_mission::world::flags as F;
use stealth_mission::{GameData, Mission, MissionWorld};
use stealth_sim::custom::{CustomRun, Phase};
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

const CE: usize = 3;
const KM: i32 = 64;

fn world(theater: usize) -> &'static MissionWorld {
    &data().gdata.theaters[theater].world
}

/// An airfield (not a carrier) of a side.
fn field(theater: usize, blue: bool) -> usize {
    let w = world(theater);
    bases(w)
        .into_iter()
        .find(|&i| {
            let f = w.objects[i].flags;
            f & F::AIRFIELD != 0
                && f & (F::CARRIER | F::NEUTRAL) == 0
                && (f & F::FRIENDLY != 0) == blue
        })
        .expect("an airfield")
}

/// A mission on a theater with the player in the air far from everything else (south-west of
/// the first blue field) and the given units; the primary target the first other unit.
fn mission(theater: usize, units: Vec<Unit>) -> Mission {
    let mut cm = CustomMission::new(&data().gdata, theater, Default::default());
    cm.name = "test".into();
    let b = world(theater).objects[field(theater, true)];
    cm.units.push(Unit {
        id: 1,
        side: Side::Blue,
        x: b.x,
        y: b.y,
        heading: 0,
        kind: UnitKind::Player { aircraft: "f117".into(), wingmen: 0 },
        start: Start::Airborne { alt_ft: 20000, kts: 300 },
        delay_min: 0,
        route: vec![],
        looped: false,
        pose: Default::default(),
    });
    cm.primary = vec![TargetRef::Unit(units[0].id)];
    cm.units.extend(units);
    to_mission(&data().gdata, &cm, "Pilot").expect("a mission")
}

fn unit(id: u32, side: Side, x: i32, y: i32, kind: UnitKind) -> Unit {
    Unit {
        id,
        side,
        x,
        y,
        heading: 0,
        kind,
        start: Start::Airborne { alt_ft: 8000, kts: 400 },
        delay_min: 0,
        route: vec![],
        looped: false,
        pose: Default::default(),
    }
}

fn jet(id: u32, side: Side, x: i32, y: i32, ty: &str) -> Unit {
    unit(id, side, x, y, UnitKind::Aircraft { ty: ty.into(), count: 1 })
}

fn tanks(id: u32, side: Side, x: i32, y: i32, count: u8) -> Unit {
    unit(id, side, x, y, UnitKind::Ground { kind: "T90".into(), count })
}

fn sim(m: &Mission) -> Sim {
    let opts = SimOptions { air_defence: true, ..Default::default() };
    Sim::with_options(&data().sim, m, opts)
}

/// Run `secs` seconds with the player holding his start state; `each` sees every second.
fn run(sim: &mut Sim, secs: u32, mut each: impl FnMut(&Sim, u32) -> bool) {
    let ps = sim.start_state();
    for s in 0..secs {
        for _ in 0..15 {
            sim.step(&ps, 15);
        }
        if each(sim, s) {
            return;
        }
    }
}

fn custom(sim: &Sim) -> &CustomRun {
    sim.custom_run().expect("a custom mission")
}

#[test]
fn pickup_requires_a_continuous_stop_beside_the_soldier() {
    let cm =
        CustomMission::from_json(include_str!("../../../assets/mission/lynx-89.json")).unwrap();
    let m = to_mission(&data().gdata, &cm, "Pilot").unwrap();
    let setup = m.custom.as_ref().unwrap();
    assert!(setup.secondary.is_empty());
    assert!(!m.orders.primary.contains("DESTROY"));
    assert!(m.orders.return_to.is_empty());
    let soldier = setup.soldiers().next().unwrap();
    let mut s =
        Sim::with_options(&data().sim, &m, SimOptions { helicopter: true, ..Default::default() });
    let mut ps = s.start_state();
    let mut tick = |ps: &PlayerState, frames: usize| {
        for _ in 0..frames {
            s.step(ps, 15);
        }
        (custom(&s).done[0], s.mission_end().map(|e| e.outcome))
    };
    assert_eq!(tick(&ps, 160), (false, None));
    ps.altitude = 0;
    ps.on_ground = true;
    ps.gear_up = false;
    ps.x = (soldier.x + 6) * 32;
    assert_eq!(tick(&ps, 160), (false, None));
    ps.x = (soldier.x + 1) * 32;
    ps.y = (0x8000 - soldier.y) * 32;
    assert_eq!(tick(&ps, 90), (false, None));
    ps.velocity = 5 * 27;
    assert_eq!(tick(&ps, 1), (false, None));
    ps.velocity = 0;
    assert_eq!(tick(&ps, 149), (false, None));
    assert_eq!(tick(&ps, 1), (true, Some(0)));
}

/// Two soldiers and a tank column as targets, in the order asked for.
fn pickups(primary: &[u32], secondary: &[u32]) -> (Sim, CustomSetup) {
    let mut cm =
        CustomMission::from_json(include_str!("../../../assets/mission/lynx-89.json")).unwrap();
    let mut other = cm.unit(2).unwrap().clone();
    (other.id, other.y) = (3, other.y - 5 * KM);
    let (x, y) = (other.x, other.y - 40 * KM);
    cm.units.extend([other, tanks(4, Side::Red, x, y, 1)]);
    let targets = |ids: &[u32]| ids.iter().map(|&i| TargetRef::Unit(i)).collect();
    (cm.primary, cm.secondary) = (targets(primary), targets(secondary));
    let m = to_mission(&data().gdata, &cm, "Pilot").unwrap();
    let opts = SimOptions { helicopter: true, ..Default::default() };
    (Sim::with_options(&data().sim, &m, opts), m.custom.unwrap())
}

/// The helicopter stands beside soldier `id` for 11 s.
fn stand_beside(sim: &mut Sim, setup: &CustomSetup, id: u32) {
    let u = setup.soldiers().find(|u| u.id == id).unwrap();
    let mut ps = sim.start_state();
    (ps.altitude, ps.on_ground, ps.gear_up, ps.velocity) = (0, true, false, 0);
    (ps.x, ps.y) = ((u.x + 1) * 32, (0x8000 - u.y) * 32);
    for _ in 0..165 {
        sim.step(&ps, 15);
    }
}

#[test]
fn the_last_of_several_soldiers_ends_a_mission_of_pickups() {
    let (mut s, setup) = pickups(&[2], &[3]);
    stand_beside(&mut s, &setup, 3);
    assert_eq!((custom(&s).done, s.mission_end().is_some()), ([false, true], false));
    stand_beside(&mut s, &setup, 2);
    assert_eq!((custom(&s).done, s.mission_end().map(|e| e.outcome)), ([true, true], Some(0)));
    assert_eq!(custom(&s).boarded, [3, 2]);
}

#[test]
fn a_pickup_beside_a_target_to_destroy_leaves_the_mission_running() {
    let (mut s, setup) = pickups(&[2, 3], &[4]);
    stand_beside(&mut s, &setup, 2);
    assert!(!custom(&s).done[0]);
    stand_beside(&mut s, &setup, 3);
    assert_eq!((custom(&s).done, s.mission_end().is_some()), ([true, false], false));
    assert!(setup.soldiers().count() == 2 && !setup.only_pickups());
}

#[test]
fn the_player_starts_in_the_air() {
    let b = world(CE).objects[field(CE, false)];
    let m = mission(CE, vec![tanks(2, Side::Red, b.x, b.y + 4 * KM, 1)]);
    let s = sim(&m);
    let st = s.start_state();
    assert!(!st.on_ground && st.gear_up);
    assert_eq!(st.altitude, 20000);
    assert_eq!(st.velocity, 300 * 27);
}

#[test]
fn an_aircraft_flies_its_waypoints_round_and_round() {
    let b = world(CE).objects[field(CE, true)];
    let (x, y) = (b.x + 40 * KM, b.y + 40 * KM);
    let mut f = jet(2, Side::Blue, x, y, "f16");
    f.route = vec![
        Waypoint::at(x + 12 * KM, y),
        Waypoint::at(x + 12 * KM, y + 12 * KM),
        Waypoint::at(x, y + 12 * KM),
    ];
    f.looped = true;
    let m = mission(CE, vec![f]);
    let mut s = sim(&m);
    let mut seen = Vec::new();
    run(&mut s, 900, |s, _| {
        let a = custom(s).air[0];
        if seen.last() != Some(&a.next) {
            seen.push(a.next);
        }
        seen.len() >= 5
    });
    assert!(seen.starts_with(&[0, 1, 2, 0, 1]), "waypoints flown: {seen:?}");
}

#[test]
fn a_cap_holds_its_minutes_then_flies_on() {
    let b = world(CE).objects[field(CE, true)];
    let (x, y) = (b.x + 30 * KM, b.y + 30 * KM);
    let mut f = jet(2, Side::Blue, x, y, "f15");
    f.route = vec![
        Waypoint {
            action: Action::Cap { minutes: 1, radius_km: 20 },
            ..Waypoint::at(x + 3 * KM, y)
        },
        Waypoint::at(x + 60 * KM, y),
    ];
    let m = mission(CE, vec![f]);
    let mut s = sim(&m);
    let (mut started, mut ended) = (None, None);
    run(&mut s, 400, |s, t| {
        let a = custom(s).air[0];
        if a.phase == Phase::Acting && started.is_none() {
            started = Some(t);
        }
        if started.is_some() && a.next == 1 {
            ended = Some(t);
            return true;
        }
        false
    });
    let (a, b) = (started.expect("on station"), ended.expect("flew on"));
    assert!((58..=64).contains(&(b - a)), "on station {}s", b - a);
}

#[test]
fn an_attack_destroys_its_target_and_the_aircraft_flies_on() {
    let b = world(CE).objects[field(CE, true)];
    let (x, y) = (b.x + 30 * KM, b.y + 20 * KM);
    // The A-10, and the AI-only A-4E and F/A-18C.
    for ty in ["a10", "a4", "f18"] {
        let target = tanks(2, Side::Red, x + 15 * KM, y, 1);
        let mut f = jet(3, Side::Blue, x, y, ty);
        f.route = vec![
            Waypoint { action: Action::Attack(TargetRef::Unit(2)), ..Waypoint::at(x + 10 * KM, y) },
            Waypoint::at(x - 20 * KM, y),
        ];
        let m = mission(CE, vec![target, f]);
        let mut s = sim(&m);
        run(&mut s, 900, |s, _| custom(s).air[0].next == 1);
        let k = custom(&s).ground[0].units[0] as usize;
        assert!(s.units()[k].destroyed, "{ty}: the tank stands");
        assert_eq!(custom(&s).air[0].next, 1, "{ty}");
        assert!(s.objectives().primary_done, "{ty}: the primary target is done");
    }
}

#[test]
fn a_looped_column_drives_round_and_holds() {
    let b = world(CE).objects[field(CE, false)];
    let (x, y) = (b.x + 10 * KM, b.y + 10 * KM);
    let mut c = tanks(2, Side::Red, x, y, 2);
    c.route = vec![
        Waypoint { action: Action::Hold { minutes: 1 }, ..Waypoint::at(x + 3 * KM, y) },
        Waypoint::at(x + 3 * KM, y + 3 * KM),
    ];
    c.looped = true;
    let m = mission(CE, vec![c]);
    let mut s = sim(&m);
    s.set_convoy_speed(100.0);
    let mut held = 0;
    run(&mut s, 400, |s, _| {
        let v = &s.convoys()[0];
        if v.hold > 0 {
            held += 1;
        }
        custom(s).ground[0].lap >= 2
    });
    assert!(custom(&s).ground[0].lap >= 2, "laps {}", custom(&s).ground[0].lap);
    assert!(held >= 100, "held {held}s");
}

#[test]
fn aircraft_start_on_runways_and_carrier_decks() {
    let red = field(CE, false);
    let o = world(CE).objects[red];
    let mut f = jet(2, Side::Red, o.x, o.y, "mig29");
    f.start = Start::Ground { base: red as i16 };
    f.route = vec![Waypoint::at(o.x + 20 * KM, o.y)];
    let m = mission(CE, vec![f]);
    let s = sim(&m);
    let a = custom(&s).air[0];
    let u = s.flights()[a.slot.expect("up")];
    assert!((u.x - o.x).abs() < 4 && (u.y - o.y).abs() < 40, "on the runway: {u:?}");
    assert_ne!(u.flags & 0x400, 0, "taking off");
    // A carrier somewhere: a jet on its deck, on a catapult.
    let (t, c) = (0..9)
        .find_map(|t| {
            let w = world(t);
            bases(w)
                .into_iter()
                .find(|&i| {
                    w.objects[i].flags & F::CARRIER != 0 && w.objects[i].flags & F::FRIENDLY != 0
                })
                .map(|c| (t, c))
        })
        .expect("a theater with a carrier");
    let co = world(t).objects[c];
    let mut f = jet(2, Side::Blue, co.x, co.y, "f18");
    f.start = Start::Carrier { base: c as i16 };
    let m = mission(t, vec![tanks(3, Side::Red, co.x + 50 * KM, co.y, 1), f]);
    let s = sim(&m);
    let a = custom(&s).air[0];
    let u = s.flights()[a.slot.expect("up")];
    assert!((u.x - co.x).abs() < 16 && (u.y - co.y).abs() < 16, "on the deck: {u:?}");
    assert_ne!(u.cat, 0, "on a catapult");
}

#[test]
fn the_targets_are_done_once_destroyed() {
    let b = world(CE).objects[field(CE, false)];
    let m = mission(CE, vec![tanks(2, Side::Red, b.x + 10 * KM, b.y, 2)]);
    let mut s = sim(&m);
    run(&mut s, 2, |_, _| false);
    assert!(!s.objectives().primary_done);
    let units = custom(&s).ground[0].units.clone();
    s.units_mut()[units[0] as usize].destroyed = true;
    run(&mut s, 2, |_, _| false);
    assert!(!s.objectives().primary_done, "one of two tanks left");
    s.units_mut()[units[1] as usize].destroyed = true;
    run(&mut s, 2, |_, _| false);
    assert!(s.objectives().primary_done);
}

#[test]
fn friendly_air_defences_engage_the_enemy_aircraft() {
    let b = world(CE).objects[field(CE, true)];
    let (x, y) = (b.x + 20 * KM, b.y + 20 * KM);
    let patriot =
        unit(2, Side::Blue, x, y, UnitKind::Ground { kind: "PatriotRadar".into(), count: 1 });
    let mut f = jet(3, Side::Red, x - 60 * KM, y, "su24");
    f.route = vec![Waypoint::at(x + 60 * KM, y)];
    f.start = Start::Airborne { alt_ft: 15000, kts: 450 };
    let m = mission(CE, vec![f, patriot]);
    let mut s = sim(&m);
    // The battery: its radar and three launchers.
    assert_eq!(custom(&s).ground[0].units.len(), 4);
    run(&mut s, 400, |s, _| custom(s).air[0].destroyed);
    assert!(custom(&s).air[0].destroyed, "the Patriots let it through");
}

/// Guns, batteries, buildings and vehicles all stand the way their author turned them.
#[test]
fn ground_units_face_the_way_they_were_set() {
    let b = world(CE).objects[field(CE, false)];
    let units =
        ["S60", "Zsu", "Manpads", "FuelDepot", "T72"].iter().enumerate().map(|(k, kind)| {
            let kind = UnitKind::Ground { kind: kind.to_string(), count: 1 };
            let mut u = unit(2 + k as u32, Side::Red, b.x + 200 * k as i32, b.y + 4 * KM, kind);
            u.heading = 90;
            u
        });
    let m = mission(CE, units.collect());
    let s = sim(&m);
    for g in &custom(&s).ground {
        for &k in &g.units {
            let h = s.unit_heading(k as usize).to_degrees();
            assert!((h - 90.0).abs() < 0.1, "{:?}: {h}", s.units()[k as usize].kind);
        }
    }
    let dug = s.units().iter().filter(|u| u.emplaced()).count();
    assert_eq!(dug, 4, "all but the tank stand in the middle of their map unit");
}

/// A SEAD flight goes for the radars round its waypoint one after another, a missile system's
/// before a gun's, leaves what has none, then flies on.
#[test]
fn a_sead_flight_takes_out_the_radars_of_its_area() {
    let b = world(CE).objects[field(CE, false)];
    let (x, y) = (b.x - 20 * KM, b.y + 20 * KM);
    let kind = |k: &str| UnitKind::Ground { kind: k.into(), count: 1 };
    let mut f = jet(4, Side::Red, x - 30 * KM, y, "su24");
    f.route = vec![
        Waypoint { action: Action::Sead { minutes: 12, radius_km: 25 }, ..Waypoint::at(x, y) },
        Waypoint::at(x - 60 * KM, y),
    ];
    let m = mission(
        CE,
        vec![
            unit(2, Side::Blue, x + 5 * KM, y, kind("Gepard")),
            unit(3, Side::Blue, x + 15 * KM, y, kind("HawkRadar")),
            f,
            unit(5, Side::Blue, x, y + 5 * KM, kind("Leopard2")),
        ],
    );
    let mut s = sim(&m);
    let of = |s: &Sim, id: usize| s.units()[custom(s).ground[id].units[0] as usize].destroyed;
    let (mut gun, mut radar) = (None, None);
    run(&mut s, 1500, |s, t| {
        if of(s, 0) {
            gun.get_or_insert(t);
        }
        if of(s, 1) {
            radar.get_or_insert(t);
        }
        custom(s).air[0].next == 1 || custom(s).air[0].destroyed
    });
    assert!(radar.is_some(), "the battery's radar stands (gun {gun:?}, {:?})", custom(&s).air[0]);
    assert!(gun.is_some_and(|g| g >= radar.unwrap()), "gun {gun:?} before radar {radar:?}");
    assert!(!of(&s, 2), "it left the tank alone");
}

/// A radar SAM vehicle is a site of the theater's that drives: its world object goes with it,
/// fires at the player, and dies with it (and it with the object).
#[test]
fn a_radar_sam_vehicle_is_a_site_on_wheels() {
    let b = world(CE).objects[field(CE, true)];
    let kind = |k: &str, count| UnitKind::Ground { kind: k.into(), count };
    let mut osa = unit(2, Side::Red, b.x + 8 * KM, b.y, kind("Sa8", 2));
    osa.route = vec![Waypoint::at(b.x + 8 * KM, b.y - 5 * KM)];
    let mut tor = unit(3, Side::Red, b.x - 5 * KM, b.y, kind("Sa15", 1));
    tor.delay_min = 1;
    let m = mission(CE, vec![osa, tor]);
    let stock = world(CE).objects.len();
    assert_eq!(m.world.objects.len(), stock + 3);
    let mut s = sim(&m);
    let osa = s.objects()[stock];
    assert_eq!(s.threat_name(osa.unit_type), "SA-8B");
    assert_eq!(s.place_name(stock), "SA-8");
    assert_eq!(s.objects()[stock + 2].unit_type, 0, "the Tor is not here yet");
    let mut fired = [false; 3];
    let mut ps = s.start_state();
    (ps.altitude, ps.height) = (6000, 6000);
    (ps.velocity, ps.roll, ps.gear_up) = (500 * 27, 0x3000, false);
    for _ in 0..200 * 15 {
        for e in s.step(&ps, 15) {
            if let SimEvent::MissileLaunched { launcher: Launcher::Site(i), .. } = e
                && i >= stock
            {
                fired[i - stock] = true;
            }
        }
    }
    assert!(fired[0] || fired[1], "no SA-8 fired");
    let (now, k) = (s.objects()[stock], s.carrier_of(stock).unwrap());
    assert!(now.y < osa.y - KM, "it drove its route");
    assert_eq!((now.x, now.y), (s.units()[k].x, s.units()[k].y));
    assert_eq!(s.threat_name(s.objects()[stock + 2].unit_type), "SA-15");

    s.units_mut()[k].destroyed = true;
    s.step(&ps, 15);
    assert!(s.objects()[stock].flags & oflags::DESTROYED != 0, "the site went with its vehicle");
    assert!(!custom(&s).done[0], "its other vehicle still drives");
}

/// A red radar SAM vehicle is found by a SEAD flight, and an attack on it goes for its radar.
#[test]
fn a_sead_flight_takes_out_a_radar_sam_vehicle() {
    let b = world(CE).objects[field(CE, false)];
    let (x, y) = (b.x - 20 * KM, b.y + 20 * KM);
    let mut f = jet(3, Side::Blue, x - 40 * KM, y, "f16");
    f.route = vec![
        Waypoint { action: Action::Sead { minutes: 12, radius_km: 25 }, ..Waypoint::at(x, y) },
        Waypoint::at(x - 60 * KM, y),
    ];
    let kind = UnitKind::Ground { kind: "Sa8".into(), count: 1 };
    let m = mission(CE, vec![unit(2, Side::Red, x, y, kind), f]);
    let mut s = sim(&m);
    run(&mut s, 1500, |s, _| custom(s).done[0] || custom(s).air[0].destroyed);
    assert!(custom(&s).done[0], "the SA-8 stands ({:?})", custom(&s).air[0]);
    let k = custom(&s).ground[0].units[0] as usize;
    assert!(s.units()[k].destroyed);
}

/// A placed ship is a ship to everything: it sails its route, its missiles are a site's, its
/// hull is what the weapons find there, and an attack on it sinks it.
#[test]
fn a_placed_ship_sails_and_is_sunk() {
    let b = world(CE).objects[field(CE, true)];
    let ship = |k: &str| UnitKind::Ground { kind: k.into(), count: 1 };
    let mut frigate = unit(2, Side::Red, b.x + 60 * KM, b.y, ship("Frigate"));
    frigate.route = vec![Waypoint::at(b.x + 60 * KM, b.y - 5 * KM)];
    let tanker = unit(3, Side::Red, b.x + 30 * KM, b.y, ship("Tanker"));
    let mut strike =
        unit(4, Side::Blue, b.x + 8 * KM, b.y, UnitKind::Aircraft { ty: "f16".into(), count: 1 });
    strike.route = vec![Waypoint {
        action: Action::Attack(TargetRef::Unit(3)),
        ..Waypoint::at(b.x + 12 * KM, b.y)
    }];
    let mut m = mission(CE, vec![frigate, tanker, strike]);
    m.custom.as_mut().unwrap().primary = vec![TargetRef::Unit(3)];
    let stock = world(CE).objects.len();
    let mut s = sim(&m);
    assert!(s.object_is_ship(stock) && s.object_is_ship(stock + 1));
    assert_eq!(s.threat_name(s.objects()[stock].unit_type), "SA-N-4");
    assert_eq!(s.objects()[stock + 1].unit_type, 0, "a tanker is unarmed");
    let start = s.objects()[stock];
    // The tanker lies bow north, 240 m by 34 m: some 15 map units long, 2 wide.
    let t = s.objects()[stock + 1];
    assert_eq!(s.ship_at(t.x, t.y - 7), Some(stock + 1), "its bow");
    assert_eq!(s.ship_at(t.x, t.y + 6), Some(stock + 1), "its stern");
    assert_eq!(s.ship_at(t.x, t.y - 10), None, "ahead of it");
    assert_eq!(s.ship_at(t.x + 4, t.y), None, "beside it");
    let ps = s.start_state();
    let mut sunk = None;
    for n in 0..20 * 60 * 15 {
        s.step(&ps, 15);
        if n == 100 * 15 {
            // 900 m at 9 m/s.
            let gone = start.y - s.objects()[stock].y;
            assert!((50..66).contains(&gone), "the frigate made {gone} map units");
        }
        if s.objects()[stock + 1].flags & oflags::DESTROYED != 0 {
            sunk = Some(n);
            break;
        }
    }
    assert!(sunk.is_some(), "the tanker was never sunk: {:?}", custom(&s).air[0]);
    s.step(&ps, 15);
    assert!(s.units()[s.carrier_of(stock + 1).unwrap()].destroyed);
    assert!(custom(&s).done[0]);
    assert_eq!(s.objects()[stock].flags & oflags::DESTROYED, 0);
}

/// A placed SAM battery stands anywhere: its radar is a site, its missiles leave its launchers,
/// without them it only looks, and it is done for without its radar.
#[test]
fn a_sam_battery_stands_where_it_is_placed() {
    let b = world(CE).objects[field(CE, true)];
    let site = |k: &str| UnitKind::Ground { kind: k.into(), count: 1 };
    let sa10 = unit(2, Side::Red, b.x + 8 * KM, b.y, site("SiteSa10"));
    let m = {
        let mut m = mission(CE, vec![sa10]);
        m.custom.as_mut().unwrap().primary = vec![TargetRef::Unit(2)];
        m
    };
    let stock = world(CE).objects.len();
    assert_eq!(m.world.objects.len(), stock + 1, "only the radar is a site");
    let mut s = sim(&m);
    assert_eq!(s.threat_name(s.objects()[stock].unit_type), "SA-10");
    let radar = s.carrier_of(stock).unwrap();
    let launchers: Vec<usize> =
        (0..s.units().len()).filter(|&k| s.site_radar_of(k) == Some(radar)).collect();
    assert_eq!(launchers.len(), 4);
    let mut ps = s.start_state();
    (ps.altitude, ps.height) = (6000, 6000);
    (ps.velocity, ps.roll, ps.gear_up) = (500 * 27, 0x3000, false);
    let launches = |s: &mut Sim, seconds: usize| {
        let mut n = 0;
        for _ in 0..seconds * 15 {
            for e in s.step(&ps, 15) {
                n += matches!(e, SimEvent::MissileLaunched { launcher: Launcher::Site(i), .. }
                    if i == stock) as usize;
            }
        }
        n
    };
    assert!(launches(&mut s, 150) > 0, "it never fired");
    for &k in &launchers {
        s.units_mut()[k].destroyed = true;
    }
    assert_eq!(launches(&mut s, 60), 0, "it fired without a launcher");
    assert!(!custom(&s).done[0], "its radar still stands");
    s.units_mut()[radar].destroyed = true;
    s.units_mut()[launchers[0]].destroyed = false;
    launches(&mut s, 1);
    assert!(custom(&s).done[0]);
}

/// A helicopter's AI type.
fn heli() -> UnitKind {
    let t = &data().gdata.tables.planes;
    let p = t.iter().find(|p| p.name.contains("AH-64")).expect("a helicopter");
    UnitKind::Aircraft { ty: p.id.clone(), count: 2 }
}

#[test]
fn helicopters_start_and_land_at_a_placed_farp() {
    let b = world(CE).objects[field(CE, true)];
    let (x, y) = (b.x + 20 * KM, b.y + 3 * KM);
    let farp =
        |id, x, y| unit(id, Side::Blue, x, y, UnitKind::Ground { kind: "Farp".into(), count: 1 });
    let mut cm = CustomMission::new(&data().gdata, CE, Default::default());
    cm.units = vec![farp(5, x, y), farp(7, x + 10 * KM, y)];
    let (first, second) = (cm.units[0].as_base().unwrap(), cm.units[1].as_base().unwrap());
    let w = world(CE);
    // A helicopter snaps to it, an aeroplane does not, nor does the other side's helicopter.
    let farps = SnapTo::Field { farp: true };
    assert_eq!(snap_to_base(&cm, w, x + 9, y, Side::Blue, farps), Some((first, false)));
    let field_only = snap_to_base(&cm, w, x, y, Side::Blue, SnapTo::Field { farp: false });
    assert!(field_only.unwrap().0 < PLACED_BASE);
    assert!(snap_to_base(&cm, w, x, y, Side::Red, farps).unwrap().0 < PLACED_BASE);
    // The player on one, two helicopters from it to the other.
    let start = Start::Ground { base: first };
    let player = UnitKind::Player { aircraft: "ah64".into(), wingmen: 0 };
    cm.units.push(Unit { start, ..unit(1, Side::Blue, x, y, player) });
    let land = Waypoint { action: Action::Land { base: second }, ..Waypoint::at(x + 10 * KM, y) };
    cm.units.push(Unit { start, route: vec![land], ..unit(2, Side::Blue, x, y, heli()) });
    cm.primary = vec![TargetRef::Object(field(CE, false) as i16)];
    assert_eq!(cm.validate(w), vec![]);
    // Moved, everything there goes along; removed, it is missed.
    let mut moved = cm.clone();
    moved.move_unit(5, x + 64, y);
    assert!(moved.units.iter().filter(|u| u.x == x + 64).count() == 3);
    moved.remove_unit(7);
    assert_eq!(moved.unit(2).unwrap().route[0].action, Action::Continue);
    moved.remove_unit(5);
    assert_eq!(moved.validate(w), vec![Issue::NoBase(1), Issue::NoBase(2)]);

    let m = to_mission(&data().gdata, &cm, "Test").unwrap();
    assert_eq!(m.takeoff.name, "FARP Alpha");
    let mut s = sim(&m);
    let ps = s.start_state();
    assert!(ps.on_ground);
    assert_eq!((ps.x >> 5, 0x8000 - (ps.y >> 5)), (x, y));
    let up = |s: &Sim| -> Vec<FlightUnit> {
        let slots: Vec<usize> = custom(s).air.iter().filter_map(|a| a.slot).collect();
        slots.into_iter().map(|i| s.flights()[i].clone()).collect()
    };
    let near = |u: &FlightUnit, x: i32| (u.x - x).abs() < 10 && (u.y - y).abs() < 10;
    assert!(near(&up(&s)[0], x), "off its pad: {:?}", up(&s)[0]);
    // Both come down on the other one's yard.
    let mut down = Vec::new();
    for _ in 0..400 * 15 {
        for e in s.step(&ps, 15) {
            if let SimEvent::CampaignFlightLanded { x: lx, y: ly, .. } = e {
                down.push((lx - x - 10 * KM, ly - y));
            }
        }
    }
    assert_eq!(down.len(), 2);
    assert!(down.iter().all(|d| d.0.abs() < 6 && d.1.abs() < 6), "short of it: {down:?}");
}

#[test]
fn a_placed_farp_is_bombed_like_a_building() {
    let b = world(CE).objects[field(CE, true)];
    let farp = UnitKind::Ground { kind: "Farp".into(), count: 1 };
    let m = mission(CE, vec![unit(2, Side::Red, b.x + 8 * KM, b.y, farp)]);
    let mut s = sim(&m);
    let object = world(CE).objects.len();
    let k = s.carrier_of(object).unwrap();
    let ps = s.start_state();
    s.step(&ps, 15);
    assert!(!custom(&s).done[0]);
    s.units_mut()[k].destroyed = true;
    s.step(&ps, 15);
    assert!(custom(&s).done[0]);
    assert!(s.objects()[object].flags & oflags::DESTROYED != 0);
}

/// The player at `base` made blue (whoever's it was) rolls along its runway and climbs out:
/// what ended the mission meanwhile, if anything.
fn take_off_from(theater: usize, base: usize) -> Option<i32> {
    let w = world(theater);
    let o = w.objects[base];
    let mut cm = CustomMission::new(&data().gdata, theater, Default::default());
    cm.set_owner(w, base, Owner::Blue);
    let start = Start::Ground { base: base as i16 };
    let player = UnitKind::Player { aircraft: "f16".into(), wingmen: 0 };
    cm.units = vec![Unit { start, ..unit(1, Side::Blue, o.x, o.y, player) }];
    let other = bases(w).into_iter().find(|&i| i != base).unwrap();
    cm.primary = vec![TargetRef::Object(other as i16)];
    let m = to_mission(&data().gdata, &cm, "Test").unwrap();
    let mut s = sim(&m);
    let mut ps = s.start_state();
    let north = if ps.heading == 0 { 1 } else { -1 };
    let mut v = 0.0;
    for n in 0..60 * 15 {
        v = f64::min(v + 6.0 / 15.0, 160.0);
        ps.velocity = (v * 27.0 * 1.0) as u16;
        // (A map unit is 32 world units, 15.625 m.)
        ps.y += north * (v * 0.5144 / 15.0 * 2.048) as i32;
        if v >= 150.0 {
            (ps.on_ground, ps.altitude, ps.height) = (false, 200, 200);
        }
        for e in s.step(&ps, 15) {
            if let SimEvent::MissionEnd(e) = e {
                println!(
                    "{theater} {} ended {} at {} s, {v:.0} kt, {} from it",
                    w.name(o.name as i32),
                    e.outcome,
                    n / 15,
                    0x8000 - (ps.y >> 5) - o.y
                );
                return Some(e.outcome as i32);
            }
        }
    }
    None
}

#[test]
fn the_player_takes_off_from_any_airfield_made_friendly() {
    let mut crashed = Vec::new();
    for t in 0..data().gdata.theaters.len() {
        for b in bases(world(t)) {
            if world(t).objects[b].flags & (F::CARRIER | F::FARP) == 0 {
                if let Some(end) = take_off_from(t, b) {
                    crashed.push((t, b, end));
                }
            }
        }
    }
    assert_eq!(crashed, vec![]);
}

/// Gun rounds on ground unit `k` until it is destroyed.
fn shoot(s: &mut Sim, k: usize) {
    let p = s.units()[k].map_xy();
    for _ in 0..1000 {
        if s.units()[k].destroyed {
            return;
        }
        s.drop_gun_round(p);
    }
    panic!("unit {k} stands");
}

/// The debrief counts and lists the ground units the player destroyed, each once (a radar SAM
/// vehicle is a world object too), and the objective; none of his own side's.
#[test]
fn the_debrief_lists_the_ground_units_destroyed() {
    let b = world(CE).objects[field(CE, false)];
    let ground = |id, side, east: i32, kind: &str| {
        let kind = UnitKind::Ground { kind: kind.into(), count: 1 };
        unit(id, side, b.x + east * KM, b.y, kind)
    };
    let m = mission(
        CE,
        vec![
            ground(2, Side::Red, 10, "ArmyTruck"),
            ground(3, Side::Red, 14, "S60"),
            ground(4, Side::Red, 18, "Sa8"),
            ground(5, Side::Blue, 22, "ArmyTruck"),
        ],
    );
    let mut s = sim(&m);
    run(&mut s, 2, |_, _| false);
    assert_eq!(s.mission_report().ground_kills, 0);
    let units: Vec<usize> = custom(&s).ground.iter().map(|g| g.units[0] as usize).collect();
    for k in units {
        shoot(&mut s, k);
    }
    run(&mut s, 2, |_, _| false);
    let r = s.mission_report();
    let lines: Vec<String> =
        r.timeline.iter().map(|e| e.text.tr_in(stealth_i18n::Language::En).to_string()).collect();
    println!("{lines:?} {:?}", r.points);
    assert_eq!(r.ground_kills, 3);
    for name in ["Ural truck", "S-60", "SA-8"] {
        assert_eq!(lines.iter().filter(|l| l.contains(name)).count(), 1, "{name}: {lines:?}");
    }
    assert!(r.primary_done);
    assert!(lines.iter().any(|l| l.contains("primary")), "{lines:?}");
    assert!(r.points.iter().any(|p| p.1 == 30));
}

/// The mission with its primary target `t` to be defended for `minutes`.
fn defend(mut m: Mission, t: TargetRef, minutes: u16) -> Mission {
    let c = m.custom.as_mut().expect("custom");
    c.primary = vec![t];
    c.defend = vec![Defend { target: t, minutes }];
    m
}

/// Whether the primary objective is done, and whether it has failed.
fn outcome(s: &Sim) -> (bool, bool) {
    (s.objectives().primary_done, custom(s).failed[0])
}

/// A friendly column to defend: done once it has lasted its minutes, failed once it is gone.
#[test]
fn a_defended_column_has_to_outlast_its_minutes() {
    let b = world(CE).objects[field(CE, true)];
    let column = || tanks(2, Side::Blue, b.x + 4 * KM, b.y, 2);
    let m = defend(mission(CE, vec![column()]), TargetRef::Unit(2), 1);
    let mut s = sim(&m);
    run(&mut s, 55, |_, _| false);
    assert_eq!(outcome(&s), (false, false), "too early");
    run(&mut s, 8, |_, _| false);
    assert_eq!(outcome(&s), (true, false));
    // Lost afterwards, it stays done.
    for k in custom(&s).ground[0].units.clone() {
        s.units_mut()[k as usize].destroyed = true;
    }
    run(&mut s, 3, |_, _| false);
    assert_eq!(outcome(&s), (true, false));

    let mut s = sim(&m);
    let units = custom(&s).ground[0].units.clone();
    s.units_mut()[units[0] as usize].destroyed = true;
    run(&mut s, 3, |_, _| false);
    assert_eq!(outcome(&s), (false, false), "one of two left");
    s.units_mut()[units[1] as usize].destroyed = true;
    run(&mut s, 90, |_, _| false);
    assert_eq!(outcome(&s), (false, true), "lost, and lost it stays");
    assert!(!s.mission_report().has_secondary);
}

/// An airfield to defend from a strike jet: lost when it is bombed, held once the jet is shot
/// down before.
#[test]
fn a_defended_airfield_is_held_once_its_attackers_are_gone() {
    let base = field(CE, true);
    let b = world(CE).objects[base];
    let target = TargetRef::Object(base as i16);
    let mut f = jet(2, Side::Red, b.x - 60 * KM, b.y, "su24");
    f.route = vec![Waypoint { action: Action::Attack(target), ..Waypoint::at(b.x, b.y) }];
    let mut m = defend(mission(CE, vec![f]), target, 60);
    // (The player out of the way.)
    m.custom.as_mut().unwrap().airborne.as_mut().unwrap().3 -= 150 * KM;
    let mut s = sim(&m);
    run(&mut s, 900, |s, _| outcome(s) != (false, false));
    assert_eq!(outcome(&s), (false, true), "bombed: {:?}", custom(&s).air[0]);

    // Patriots in its way.
    let mut c = m.custom.clone().unwrap();
    let mut battery = c.units[0].clone();
    battery.id = 3;
    battery.blue = true;
    battery.route.clear();
    battery.kind = SetupKind::Ground { kind: "PatriotRadar".into(), count: 1 };
    (battery.x, battery.y) = (b.x - 20 * KM, b.y + 2 * KM);
    c.units.push(battery);
    m.custom = Some(c);
    let mut s = sim(&m);
    let mut down = None;
    run(&mut s, 900, |s, t| {
        if custom(s).air[0].destroyed {
            down.get_or_insert(t);
        }
        outcome(s) != (false, false)
    });
    assert!(down.is_some(), "the Patriots let it through");
    assert_eq!(outcome(&s), (true, false));
    assert!(custom(&s).t < 900.0, "long before its hour is up");
}

/// Enemy tanks alone in a defended airfield take it; with tanks of its own there they do not.
#[test]
fn enemy_armour_overruns_a_defended_airfield() {
    let base = field(CE, true);
    let b = world(CE).objects[base];
    let red = tanks(2, Side::Red, b.x + 20, b.y + 20, 1);
    let m = defend(mission(CE, vec![red]), TargetRef::Object(base as i16), 5);
    let mut s = sim(&m);
    run(&mut s, 20, |_, _| false);
    assert_eq!(outcome(&s), (false, false));
    run(&mut s, 20, |_, _| false);
    assert_eq!(outcome(&s), (false, true));
}

/// A defended aircraft is safe once it has landed; one to shoot down that lands got away.
#[test]
fn an_aircraft_that_lands_is_safe_or_got_away() {
    let base = field(CE, true);
    let b = world(CE).objects[base];
    let mut f = jet(2, Side::Blue, b.x + 25 * KM, b.y, "f16");
    f.heading = 270;
    f.route = vec![Waypoint {
        action: Action::Land { base: base as i16 },
        ..Waypoint::at(b.x + 15 * KM, b.y)
    }];
    let m = mission(CE, vec![f]);
    let mut s = sim(&m);
    run(&mut s, 1500, |s, _| outcome(s) != (false, false));
    assert_eq!(outcome(&s), (false, true), "{:?}", custom(&s).air[0]);
    let mut s = sim(&defend(m, TargetRef::Unit(2), 200));
    run(&mut s, 1500, |s, _| outcome(s) != (false, false));
    assert_eq!(outcome(&s), (true, false));
}
