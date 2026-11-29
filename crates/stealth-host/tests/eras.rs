//! A campaign in another era than its theater's own: the AI flies and fields that era's
//! aircraft and air defences only.

use stealth_campaign::CampaignSetup;
use stealth_host::{Host, Rules, theater};
use stealth_mission::{Era, Years};
use stealth_sim::types::fflags;

/// Runs `minutes` of a campaign in `era` and returns what flew and stood: (aircraft ids,
/// air defence units by side, Phalanx mounts).
fn run(code: &str, era: Era, minutes: usize) -> (Vec<String>, Vec<(bool, String)>, usize) {
    let s = CampaignSetup {
        theater: theater::theater_index(code).unwrap(),
        theater_code: code.into(),
        roe: 2,
        opponents: 1,
        seed: 31,
        sky_ratio: 24.0,
        start_hour: 8.0,
        dynamic_weather: false,
        crew_scaling: true,
        era,
        any_aircraft: false,
    };
    let data = theater::game_data().unwrap();
    let sim_data = theater::sim_data(s.theater, code).unwrap();
    let mut host = Host::new(s, &data, Rules::default()).unwrap();
    assert_eq!(host.state.roster.is_some(), !era.is_native());
    let mut sim = host.new_sim(&sim_data);
    host.begin(&mut sim);
    let planes = &data.tables.planes;
    let mut flown = Vec::new();
    for frame in 0..15 * 60 * minutes {
        let e = sim.step_pilots(&[], 15);
        let mut e2 = host.take_sim_events(&mut sim);
        e2.extend(e);
        host.tick(&mut sim, 1.0 / 15.0, &e2);
        if frame % 150 == 0 {
            for f in sim.flights().iter().filter(|f| f.flags & fflags::EXISTS != 0) {
                if let Some(p) = planes.get(f.spec as usize)
                    && !flown.contains(&p.id)
                {
                    flown.push(p.id.clone());
                }
            }
        }
    }
    let mut ad: Vec<(bool, String)> = Vec::new();
    for (k, u) in sim.units().iter().enumerate() {
        if let Some(n) = u.kind.air_defence_name() {
            let e = (sim.aaa_blue(k), n.to_string());
            if !ad.contains(&e) {
                ad.push(e);
            }
        }
    }
    (flown, ad, sim.naval().mounts.len())
}

fn years(id: &str) -> Years {
    let data = theater::game_data().unwrap();
    data.tables.planes.iter().find(|p| p.id == id).map_or(Years::ANY, |p| p.years)
}

/// Vietnam 1972: MiGs, F-4s and A-6s, no AWACS, Gepards, Patriots or Phalanx mounts.
#[test]
fn vietnam_war_in_its_own_time() {
    let (flown, ad, ciws) = run("vietnam", Era::Vietnam, 40);
    eprintln!("flown {flown:?}\nair defence {ad:?}");
    for id in &flown {
        assert!(Era::Vietnam.allows(years(id)), "{id} in the Vietnam era");
    }
    assert!(!flown.iter().any(|f| f == "a50" || f == "e767"), "{flown:?}");
    for (blue, n) in &ad {
        assert!(!blue || n == "Manpads", "blue {n}");
    }
    assert_eq!(ciws, 0);
}

/// Central Europe today: the modern Russian jets.
#[test]
fn central_europe_today() {
    let (flown, _, _) = run("central_europe", Era::Modern, 40);
    eprintln!("flown {flown:?}");
    for id in &flown {
        assert!(Era::Modern.allows(years(id)), "{id} in the modern era");
    }
}
