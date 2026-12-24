//! The combat air patrol, intercept and close air support missions
//! (`stealth_mission::scenario`): every theater has them, and they are judged as a custom
//! mission is.

use std::sync::OnceLock;

use stealth_mission::custom::{Action, SetupKind, TargetRef};
use stealth_mission::world::flags::FRIENDLY;
use stealth_mission::{Amount, Era, GameData, Mission, MissionKind, MissionSettings, Seed};
use stealth_sim::custom::CustomRun;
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

const KM: f64 = 64.0;

fn settings(kind: MissionKind, theater: usize, opponents: u8) -> MissionSettings {
    MissionSettings { kind, theater, opponents, any_aircraft: true, ..Default::default() }
}

fn mission(s: &MissionSettings, seed: u16) -> Mission {
    stealth_mission::generate(&data().gdata, s, Seed::Srand(seed))
        .unwrap_or_else(|e| panic!("{:?} in theater {}, seed {seed}: {e:#}", s.kind, s.theater))
}

fn sim(m: &Mission) -> Sim {
    Sim::with_options(&data().sim, m, SimOptions { air_defence: true, ..Default::default() })
}

fn custom(s: &Sim) -> &CustomRun {
    s.custom_run().expect("a scenario")
}

/// Run up to `secs` seconds with the player on his runway until the primary target is judged.
fn judged(s: &mut Sim, secs: u32, mut each: impl FnMut(&mut Sim)) -> (bool, bool) {
    let ps = s.start_state();
    for _ in 0..secs {
        for _ in 0..15 {
            s.step(&ps, 15);
        }
        each(s);
        if s.objectives().primary_done || custom(s).failed[0] {
            break;
        }
    }
    (s.objectives().primary_done, custom(s).failed[0])
}

fn from_takeoff(m: &Mission, x: i32, y: i32) -> f64 {
    let t = m.takeoff.position;
    ((x - t.x) as f64).hypot((y - t.y) as f64) / KM
}

#[test]
fn every_theater_and_era_has_them() {
    let g = &data().gdata;
    for kind in [MissionKind::Cap, MissionKind::Intercept] {
        for (t, th) in g.theaters.iter().enumerate() {
            for era in std::iter::once(Era::Native).chain(th.periods()) {
                for seed in 0..6u16 {
                    let mut s = settings(kind, t, (seed % 4) as u8);
                    s.era = era;
                    s.helicopter = seed == 5;
                    let m = mission(&s, seed * 77 + 1);
                    let c = m.custom.as_ref().expect("its units");
                    let what = format!("{kind:?} theater {t} {era:?} seed {seed}");
                    assert!(!c.primary.is_empty() && !c.units.is_empty(), "{what}");
                    assert_eq!(c.secondary.is_empty(), kind == MissionKind::Cap, "{what}");
                    assert!(!m.briefing.primary_objective.is_empty(), "{what}");
                    assert_eq!(m.takeoff.object_index, m.landing.object_index, "{what}");
                    let p = m.primary.position;
                    let d = from_takeoff(&m, p.x, p.y);
                    assert!(d < 420.0, "{what}: {d:.0} km away");
                    // Every aircraft is a type of its time, a good way off its target.
                    let year = th.date_for(era).2;
                    for u in &c.units {
                        let SetupKind::Aircraft { spec, .. } = u.kind else {
                            panic!("{what}: {:?}", u.kind)
                        };
                        let plane = &g.tables.planes[spec as usize];
                        assert!(plane.years.from <= year, "{what}: a {} in {year}", plane.name);
                        if let Some(Action::Attack(TargetRef::Object(o))) =
                            u.route.last().map(|w| w.action)
                        {
                            let o = m.world.objects[o as usize];
                            assert_ne!(o.flags & FRIENDLY, 0, "{what}: a friendly place");
                            let d = ((u.x - o.x) as f64).hypot((u.y - o.y) as f64) / KM;
                            assert!(d > 60.0, "{what}: raid {d:.0} km out");
                        }
                    }
                }
            }
        }
    }
}

/// Left alone the raids bomb the place: the patrol fails. Shot down, it is done early.
#[test]
fn a_patrol_is_lost_without_the_player_and_won_once_the_raids_are_down() {
    let (mut lost, mut n) = (0, 0);
    for (theater, seed) in [(3, 5u16), (9, 6), (10, 7), (4, 8)] {
        let m = mission(&settings(MissionKind::Cap, theater, 2), seed);
        let minutes = m.custom.as_ref().unwrap().defend[0].minutes as u32;
        let mut s = sim(&m);
        let (done, failed) = judged(&mut s, minutes * 60 + 60, |_| {});
        assert!(done != failed, "theater {theater}: judged");
        n += 1;
        lost += u32::from(failed);

        let mut s = sim(&m);
        let mut at = 0.0;
        let r = judged(&mut s, minutes * 60 + 60, |s| {
            let up: Vec<usize> = custom(s).air.iter().filter_map(|a| a.slot).collect();
            for i in up {
                s.flights_mut()[i].flags |= fflags::DESTROYED;
            }
            at = custom(s).t;
        });
        assert_eq!(r, (true, false), "theater {theater}");
        assert!(at < minutes as f64 * 60.0, "theater {theater}: early, at {at:.0} s");
    }
    assert!(lost * 2 >= n, "{lost} of {n} lost with nobody up");
}

/// Left alone the package bombs its target and flies home: both objectives fail.
#[test]
fn an_intercept_fails_when_the_package_gets_through() {
    let mut through = 0;
    for (theater, seed) in [(3, 5u16), (9, 6), (10, 7), (4, 8)] {
        let m = mission(&settings(MissionKind::Intercept, theater, 1), seed);
        let mut s = sim(&m);
        let (done, failed) = judged(&mut s, 3600, |_| {});
        assert!(!done && failed, "theater {theater}: {:?}", custom(&s).air);
        through += u32::from(custom(&s).failed[1]);
        assert!(s.mission_report().has_secondary);
    }
    assert!(through >= 2, "{through} of 4 bombed");
}

#[test]
fn no_fighters_without_enemy_aircraft() {
    for seed in 0..10 {
        let mut s = settings(MissionKind::Cap, 9, 3);
        s.enemy_aircraft = Amount::None;
        let m = mission(&s, seed);
        let caps = m
            .custom
            .unwrap()
            .units
            .iter()
            .filter(|u| u.route.iter().any(|w| matches!(w.action, Action::Cap { .. })))
            .count();
        assert_eq!(caps, 0);
    }
}

/// Every theater and era has its close air support: vehicles on land, near enough, of the time.
#[test]
fn close_air_support_finds_armour_everywhere() {
    let g = &data().gdata;
    let (mut columns, mut groups) = (0, 0);
    for (t, th) in g.theaters.iter().enumerate() {
        for era in std::iter::once(Era::Native).chain(th.periods()) {
            for seed in 0..8u16 {
                let mut s = settings(MissionKind::Cas, t, (seed % 4) as u8);
                s.era = era;
                s.helicopter = seed >= 6;
                let m = mission(&s, seed * 91 + 3);
                let c = m.custom.as_ref().expect("its units");
                let what = format!("theater {t} {era:?} seed {seed}");
                assert!(c.secondary.is_empty() && c.defend.is_empty(), "{what}");
                assert!(c.primary.len() >= 2, "{what}: {:?}", c.units);
                let moving = c.units.iter().any(|u| !u.route.is_empty());
                if moving {
                    columns += 1;
                } else {
                    groups += 1;
                }
                for u in &c.units {
                    let SetupKind::Ground { kind, .. } = &u.kind else { panic!("{what}") };
                    let k = stealth_sim::custom::ground_kind(kind).expect("a known kind");
                    assert_eq!(k.armour(), c.primary.contains(&TargetRef::Unit(u.id)), "{what}");
                    assert!(!th.is_water(u.x, u.y), "{what}: a {kind} in the water");
                    assert!(u.route.iter().all(|w| !th.is_water(w.x, w.y)), "{what}");
                    assert_eq!(u.looped, moving, "{what}");
                }
                let p = m.primary.position;
                let d = from_takeoff(&m, p.x, p.y);
                assert!(d < 420.0, "{what}: {d:.0} km away");
            }
        }
    }
    assert!(columns > 40 && groups > 40, "{columns} columns, {groups} groups");
}

/// The vehicles stand (or drive) in the simulation, and the job is done with the last of them.
#[test]
fn close_air_support_is_done_with_the_last_vehicle() {
    let mut drove = 0;
    for (theater, seed) in [(3, 1u16), (9, 2), (10, 3), (4, 4), (6, 5), (9, 6)] {
        let m = mission(&settings(MissionKind::Cas, theater, 1), seed);
        let mut s = sim(&m);
        let armour: Vec<usize> = (0..s.units().len())
            .filter(|&k| s.units()[k].kind.armour() && !s.aaa_blue(k))
            .collect();
        assert!(armour.len() >= 6, "theater {theater}: {}", armour.len());
        let at: Vec<_> = armour.iter().map(|&k| (s.units()[k].x, s.units()[k].y)).collect();
        assert_eq!(judged(&mut s, 60, |_| {}), (false, false), "theater {theater}");
        let now: Vec<_> = armour.iter().map(|&k| (s.units()[k].x, s.units()[k].y)).collect();
        let moving = m.custom.as_ref().unwrap().units[0].looped;
        assert_eq!(at != now, moving, "theater {theater}");
        drove += u32::from(moving);
        for &k in &armour[1..] {
            s.units_mut()[k].destroyed = true;
        }
        assert_eq!(judged(&mut s, 3, |_| {}), (false, false), "theater {theater}: one left");
        s.units_mut()[armour[0]].destroyed = true;
        assert_eq!(judged(&mut s, 3, |_| {}), (true, false), "theater {theater}");
        assert!(!s.mission_report().has_secondary);
    }
    assert!((1..6).contains(&drove), "{drove} columns of 6");
}

/// Air defences switched off, nothing shoots back; on high there is more of it.
#[test]
fn close_air_support_has_the_air_defences_asked_for() {
    let guns = |amount: Amount| -> usize {
        (0..12u16)
            .map(|seed| {
                let mut s = settings(MissionKind::Cas, 9, 2);
                s.air_defences = amount;
                let c = mission(&s, seed).custom.unwrap();
                c.units.len() - c.primary.len()
            })
            .sum()
    };
    let (none, low, high) = (guns(Amount::None), guns(Amount::Low), guns(Amount::High));
    assert_eq!(none, 0);
    assert!(low > 0 && high > low, "{low}, {high}");
}

/// A SEAD package and every amount of enemy aircraft go with them, in a career's situations.
#[test]
fn they_fly_with_the_other_options() {
    for (n, kind) in
        [MissionKind::Cap, MissionKind::Intercept, MissionKind::Cas].into_iter().enumerate()
    {
        for (k, amount) in Amount::ALL.into_iter().enumerate() {
            let mut s = settings(kind, [3, 9, 10, 6][k], k as u8);
            s.roe = (k % 3) as u8;
            s.sead = true;
            s.enemy_aircraft = amount;
            s.air_defences = amount;
            let m = mission(&s, (n * 10 + k) as u16);
            let mut s = sim(&m);
            assert!(!judged(&mut s, 20, |_| {}).0, "{kind:?} {amount:?}");
        }
    }
}
