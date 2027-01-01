//! A ground vehicle's missions (`stealth_mission::humvee`).

use std::collections::BTreeSet;
use std::path::Path;

use stealth_formats::ALL_THEATERS;
use stealth_mission::humvee::{self, DELIVER, PICKUP, Scenario};
use stealth_mission::world::flags as F;
use stealth_mission::{GameData, MissionSettings, Seed, gunship};

/// Map units a kilometre.
const KM: f64 = 64.0;

/// Every theater and seed gives each of the three missions, from a friendly airfield on land
/// (also where the generated mission starts on a carrier) and back to it, its places a drive
/// over dry land away.
#[test]
fn every_theater_has_every_mission() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mission");
    let data = GameData::load_json(&dir).expect("assets/mission");
    // (Each theater on its own thread: thousands of missions.)
    std::thread::scope(|threads| {
        for (t, code) in ALL_THEATERS.iter().enumerate() {
            let data = &data;
            threads.spawn(move || check(data, t, code));
        }
    });
}

fn check(data: &GameData, t: usize, code: &str) {
    let th = &data.theaters[t];
    let (mut longest, mut bases) = (0.0f64, BTreeSet::new());
    let (mut outposts, mut wet_roads) = (0, 0);
    for seed in 0..60u16 {
        let land_bases = seed % 4 != 0;
        let s = MissionSettings { theater: t, land_bases, ..Default::default() };
        let generated = stealth_mission::generate(data, &s, Seed::Srand(seed)).unwrap();
        for scenario in [Scenario::Supply, Scenario::Rescue, Scenario::Ambush] {
            let mut m = generated.clone();
            humvee::for_vehicle(&mut m, data, Some(scenario));
            let at = format!("{code} {seed} {scenario:?}");
            let kinds = match scenario {
                Scenario::Supply => [DELIVER, PICKUP],
                Scenario::Rescue => [PICKUP, DELIVER],
                Scenario::Ambush => [gunship::COLUMN, PICKUP],
            };
            assert_eq!([m.primary.mission_type, m.secondary.mission_type], kinds, "{at}");
            let road = &m.column.as_ref().expect("an enemy patrol").route;
            let wet = road.windows(2).filter(|w| {
                (0..=20).any(|k| {
                    let step = |a: i32, b: i32| a + (b - a) * k / 20;
                    th.is_water(step(w[0].0, w[1].0), step(w[0].1, w[1].1))
                })
            });
            assert!(road.len() >= 2, "{at}");
            wet_roads += (wet.count() > 0) as i32;

            let base = m.world.objects[m.takeoff.object_index as usize];
            assert_ne!(base.flags & F::AIRFIELD, 0, "{at}");
            assert_eq!(base.flags & F::CARRIER, 0, "{at}");
            assert_eq!(m.takeoff, m.landing, "{at}");
            assert_eq!(m.primary.base_index, m.takeoff.object_index, "{at}");
            assert!(m.briefing.depart_line.contains(&m.takeoff.name), "{at}");
            assert!(m.briefing.land_line.contains(&m.landing.name), "{at}");
            bases.insert(m.takeoff.name.clone());

            for target in [&m.primary, &m.secondary] {
                if target.mission_type == gunship::COLUMN {
                    continue;
                }
                let o = m.world.objects[target.object_index as usize];
                assert_eq!((o.x, o.y), (target.position.x, target.position.y), "{at}");
                assert_eq!(m.world.name(o.name as i32), target.place_name, "{at}");
                let (dx, dy) = (o.x - base.x, o.y - base.y);
                let km = (dx as f64).hypot(dy as f64) / KM;
                assert!((0.7..=70.1).contains(&km), "{at}: {km} km");
                longest = longest.max(km);
                outposts += target.special_model.is_some() as i32;
                // (A river's sliver between two of the road's own looks passes.)
                let wet = (0..=100)
                    .filter(|k| th.is_water(base.x + dx * k / 100, base.y + dy * k / 100))
                    .count();
                assert!(wet <= 1, "{at}: the sea on the way");
            }
            if scenario != Scenario::Ambush {
                assert_ne!(m.primary.object_index, m.secondary.object_index, "{at}");
                assert_ne!(m.primary.position, m.secondary.position, "{at}");
            }
        }
    }
    println!(
        "{code}: {longest:.0} km at most, {outposts}/300 outposts, {wet_roads}/180 wet roads, {bases:?}"
    );
}
