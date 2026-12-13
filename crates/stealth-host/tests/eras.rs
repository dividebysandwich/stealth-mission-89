//! A campaign in another era than its theater's own: the AI flies and fields that era's
//! aircraft and air defences only.

use stealth_campaign::CampaignSetup;
use stealth_host::{Host, Rules, theater};
use stealth_mission::{Era, Years};
use stealth_sim::aaa::GroundKind;
use stealth_sim::types::fflags;

/// What flew and stood in a campaign: aircraft ids, air defence units by side, Phalanx mounts,
/// armour by side (`GroundKind::name`s); at its start, the KS-19s and those with a Fire Can to
/// lay them.
struct Fielded {
    flown: Vec<String>,
    ad: Vec<(bool, String)>,
    ciws: usize,
    armour: Vec<(bool, String)>,
    ks19: (usize, usize),
}

/// Runs `minutes` of a campaign in `era` and returns what flew and stood.
fn run(code: &str, era: Era, minutes: usize) -> Fielded {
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
    let ks19: Vec<usize> =
        (0..sim.units().len()).filter(|&k| sim.units()[k].kind == GroundKind::Ks19).collect();
    let laid = ks19
        .iter()
        .filter(|&&k| {
            let same = |r: usize| sim.aaa_blue(r) == sim.aaa_blue(k);
            stealth_sim::aaa::fire_can_of(sim.units(), k, same).is_some()
        })
        .count();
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
    let mut armour: Vec<(bool, String)> = Vec::new();
    for (k, u) in sim.units().iter().enumerate() {
        if let Some(n) = u.kind.air_defence_name() {
            let e = (sim.aaa_blue(k), n.to_string());
            if !ad.contains(&e) {
                ad.push(e);
            }
        }
        if u.kind.armour() {
            let e = (sim.aaa_blue(k), u.kind.name().to_string());
            if !armour.contains(&e) {
                armour.push(e);
            }
        }
    }
    Fielded { flown, ad, ciws: sim.naval().mounts.len(), armour, ks19: (ks19.len(), laid) }
}

fn years(id: &str) -> Years {
    let data = theater::game_data().unwrap();
    data.tables.planes.iter().find(|p| p.id == id).map_or(Years::ANY, |p| p.years)
}

/// Vietnam 1972: MiGs, F-4s and A-6s, no AWACS or Phalanx mounts; KS-19 batteries among the
/// enemy's flak, each with its Fire Can, M163s and Hawk batteries in place of the Gepards and
/// Patriots (no NASAMS); T-55s and BTR-60s against M48s and M113s.
#[test]
fn vietnam_war_in_its_own_time() {
    let Fielded { flown, ad, ciws, armour, ks19 } = run("vietnam", Era::Vietnam, 40);
    assert!(ks19.0 > 0 && ks19.1 == ks19.0, "KS-19s laid by a Fire Can: {} of {}", ks19.1, ks19.0);
    eprintln!("flown {flown:?}\nair defence {ad:?}\narmour {armour:?}");
    for id in &flown {
        assert!(Era::Vietnam.allows(years(id)), "{id} in the Vietnam era");
    }
    assert!(!flown.iter().any(|f| f == "a50" || f == "e767"), "{flown:?}");
    for (blue, n) in &ad {
        assert!(
            !blue || ["Manpads", "M163", "Hawk", "Chaparral"].contains(&n.as_str()),
            "blue {n}"
        );
        assert!(*blue || n != "Gepard" && n != "Patriot" && n != "Nasams", "red {n}");
    }
    let has = |blue: bool, n: &str| ad.contains(&(blue, n.to_string()));
    assert!(has(false, "Ks19"), "no KS-19 batteries: {ad:?}");
    assert!(has(true, "M163"), "no M163s: {ad:?}");
    assert!(has(true, "Chaparral"), "no Chaparrals: {ad:?}");
    assert!(has(true, "Hawk"), "no Hawk batteries: {ad:?}");
    let tanks = |blue: bool| {
        let mut v: Vec<&str> =
            armour.iter().filter(|a| a.0 == blue).map(|a| a.1.as_str()).collect();
        v.sort();
        v
    };
    assert_eq!(tanks(false), ["BTR-60", "T-55"], "{armour:?}");
    assert_eq!(tanks(true), ["M113", "M48 Patton"], "{armour:?}");
    assert_eq!(ciws, 0);
}

/// Central Europe today: the modern Russian jets.
#[test]
fn central_europe_today() {
    let Fielded { flown, armour, .. } = run("central_europe", Era::Modern, 40);
    eprintln!("armour {armour:?}");
    for (blue, n) in &armour {
        let want: &[&str] = if *blue { &["Leopard 2", "M2 Bradley"] } else { &["T-90", "BMP-2"] };
        assert!(want.contains(&n.as_str()), "{n}");
    }
    eprintln!("flown {flown:?}");
    for id in &flown {
        assert!(Era::Modern.allows(years(id)), "{id} in the modern era");
    }
}
