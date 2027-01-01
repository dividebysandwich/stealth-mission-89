//! A ground vehicle's missions (`stealth_mission::humvee`) played on the shipped game data.

use std::path::Path;

use stealth_mission::humvee::{self, Scenario};
use stealth_mission::{GameData, MapPoint, MissionSettings, Seed};
use stealth_sim::*;

/// A supply run and a pickup under fire end to end, in theaters whose places are outposts or
/// towns: stopped at the first place, then at the second, the objectives are done after ten
/// seconds each, not before, and the mission goes on (the game ends it, back at the base).
#[test]
fn stopping_at_each_place_does_the_objectives() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let tables = SimData::load_json(&assets.join("sim")).expect("assets/sim");
    let data = GameData::load_json(&assets.join("mission")).expect("assets/mission");
    for code in ["central_europe", "north_cape", "middle_east", "cuba", "korea"] {
        let theater = stealth_formats::ALL_THEATERS.iter().position(|c| *c == code).unwrap();
        for scenario in [Scenario::Supply, Scenario::Rescue] {
            let s = MissionSettings { theater, land_bases: true, ..Default::default() };
            let mut m = stealth_mission::generate(&data, &s, Seed::Srand(1)).unwrap();
            humvee::for_vehicle(&mut m, &data, Some(scenario));
            let opts =
                SimOptions { helicopter: true, gunship: true, humvee: true, ..Default::default() };
            let mut sim = Sim::with_options(&tables, &m, opts);
            sim.set_training(true);
            let at = |p: MapPoint, knots: u16| PlayerState {
                x: p.x * 32,
                y: (0x8000 - p.y) * 32,
                on_ground: true,
                velocity: knots * 27,
                fuel: 10000,
                hud_visible: true,
                ..Default::default()
            };
            let mut stop = |p: MapPoint, seconds: i32| {
                for _ in 0..15 * seconds {
                    sim.step(&at(p, 0), 15);
                }
                let o = sim.objectives();
                let end = sim.mission_end().map(|e| e.outcome);
                for _ in 0..15 {
                    sim.step(&at(p, 20), 15);
                }
                (o.primary_done, o.secondary_done, end)
            };
            let name = format!("{code} {scenario:?}");
            assert_eq!(stop(m.primary.position, 5), (false, false, None), "{name}");
            assert_eq!(stop(m.primary.position, 12), (true, false, None), "{name}");
            assert_eq!(stop(m.secondary.position, 12), (true, true, None), "{name}");
        }
    }
}
