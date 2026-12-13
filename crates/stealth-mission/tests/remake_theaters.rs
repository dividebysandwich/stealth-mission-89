//! The remake's own theaters (shipped JSON only): every situation generates missions with
//! targets in enemy territory and friendly takeoff bases.

use std::path::Path;

use stealth_mission::*;

fn data() -> GameData {
    GameData::load_json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mission"))
        .expect("assets/mission")
}

#[test]
fn ukraine_generates_missions() {
    let data = data();
    let theater = stealth_formats::ALL_THEATERS.iter().position(|t| *t == "ukraine").unwrap();
    let th = &data.theaters[theater];
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for kind in MissionKind::ALL {
        for roe in 0..3 {
            for seed in 0..40u16 {
                let s = MissionSettings {
                    theater,
                    roe,
                    kind,
                    opponents: (seed % 4) as u8,
                    ..Default::default()
                };
                let m = generate(&data, &s, Seed::Srand(seed * 977 + 13))
                    .unwrap_or_else(|e| panic!("{kind:?} roe {roe} seed {seed}: {e:#}"));
                assert_eq!(m.theater_name, "Ukraine");
                assert!(!m.takeoff.carrier, "no carriers in Ukraine");
                let base = &th.world.objects[m.takeoff.object_index as usize];
                assert!(
                    base.flags & world::flags::FRIENDLY != 0,
                    "takeoff from {} is not friendly",
                    m.takeoff.name
                );
                // (The forward arming and refuelling points are the helicopters'.)
                assert!(
                    base.flags & world::flags::AIRFIELD != 0,
                    "a jet takes off from {}",
                    m.takeoff.name
                );
                assert!(m.briefing.date.ends_with("2026"), "{}", m.briefing.date);
                if kind.is_strike() {
                    for t in [&m.primary, &m.secondary] {
                        let cell = th.world.span.index(t.position.x, t.position.y, 16).unwrap();
                        let g = th.world.grid[cell];
                        assert_eq!(
                            g & 3,
                            0,
                            "{} at {:?} is not in enemy territory",
                            t.shape_name,
                            t.position
                        );
                    }
                }
                *kinds.entry(m.primary.shape_name.clone()).or_default() += 1;
            }
        }
    }
    eprintln!("primary targets: {kinds:?}");
    assert!(kinds.len() >= 8, "too few kinds of targets: {kinds:?}");
}

#[test]
fn ukraine_drone_defense() {
    let data = data();
    let theater = stealth_formats::ALL_THEATERS.iter().position(|t| *t == "ukraine").unwrap();
    let mut nuclear = 0;
    let mut sizes = std::collections::BTreeSet::new();
    for opponents in 0..4u8 {
        for seed in 0..30u16 {
            let s = MissionSettings {
                theater,
                roe: (seed % 3) as u8,
                kind: MissionKind::DroneDefense,
                opponents,
                ..Default::default()
            };
            let m = generate(&data, &s, Seed::Srand(seed * 131 + 7))
                .unwrap_or_else(|e| panic!("seed {seed}: {e:#}"));
            let w = m.drones.as_ref().expect("a drone wave");
            assert!(w.defend && (4..=12).contains(&w.count) && w.allowance as usize <= w.count / 2);
            assert_eq!(w.first_unit + w.count, m.world.flights.len());
            assert_eq!(m.primary.mission_type, drones::DRONE_INTERCEPT);
            assert_eq!(m.primary.object_index, w.target);
            let target = m.world.objects[w.target as usize];
            assert!(
                target.flags & world::flags::FRIENDLY != 0,
                "{} is not friendly",
                w.target_name
            );
            // The secondary is a launch site, the base a friendly airfield.
            assert_eq!(m.secondary.mission_type, 2);
            assert!(data.theaters[theater].launch_sites.contains(&m.secondary.object_index));
            assert!(
                m.world.objects[m.takeoff.object_index as usize].flags & world::flags::FRIENDLY
                    != 0
            );
            assert!(m.special_aircraft.is_none());
            for f in &m.world.flights[w.first_unit..] {
                assert!(f.plane_type == drones::GERAN2 || f.plane_type == drones::GERAN3);
                assert_eq!(f.waypoint, w.target);
                assert_eq!(f.flags, 3);
            }
            assert!(m.orders.primary.starts_with("STOP GERAN DRONES"), "{}", m.orders.primary);
            nuclear += w.nuclear as usize;
            sizes.insert(w.count);
        }
    }
    assert!(nuclear > 0, "never a nuclear plant");
    assert!(sizes.len() >= 4, "wave sizes {sizes:?}");
    // The classic theaters have no launch sites.
    let s = MissionSettings { theater: 3, kind: MissionKind::DroneDefense, ..Default::default() };
    assert!(generate(&data, &s, Seed::Srand(1)).is_err());
    let s = MissionSettings { theater: 3, kind: MissionKind::Strike, ..Default::default() };
    assert!(generate(&data, &s, Seed::Srand(1)).unwrap().drones.is_none());
    // Ukraine strike missions: a few drones crossing.
    let s = MissionSettings { theater, kind: MissionKind::Strike, ..Default::default() };
    let w = generate(&data, &s, Seed::Srand(5)).unwrap().drones.unwrap();
    assert!(!w.defend && (1..=3).contains(&w.count));
}

#[test]
fn the_water_grid_agrees_with_the_point_test() {
    let data = data();
    for (i, th) in data.theaters.iter().enumerate() {
        let dim = 512;
        let grid = th.water_grid(dim);
        let span = th.world.span;
        let step = span.side() / dim as i32;
        let (mut wet, mut checked) = (0, 0);
        for r in (0..dim).step_by(7) {
            for c in (0..dim).step_by(5) {
                let (x, y) = (c as i32 * step + step / 2, span.top() + r as i32 * step + step / 2);
                let w = th.is_water(x, y);
                assert_eq!(grid[r * dim + c], w, "theater {i} at ({x}, {y})");
                wet += w as i32;
                checked += 1;
            }
        }
        assert!(i != 3 || wet > 0, "no water in Central Europe of {checked}");
    }
}

/// The cargo jet's missions in every theater: off a land base (never a carrier), an airdrop
/// to friendly troops, then the delivery to a friendly airfield on land where it also lands,
/// the pallets in the hold.
#[test]
fn cargo_jet_missions_drop_and_deliver() {
    let data = data();
    let f = world::flags::FRIENDLY;
    let mut tested = 0;
    for theater in 0..stealth_formats::ALL_THEATERS.len() {
        if data.theaters.get(theater).is_none_or(|t| t.world.objects.is_empty()) {
            continue;
        }
        for (seed, kind) in
            (0..6u16).zip([MissionKind::Strike, MissionKind::Air].into_iter().cycle())
        {
            let s = MissionSettings { theater, kind, land_bases: true, ..Default::default() };
            let Ok(mut m) = generate(&data, &s, Seed::Srand(seed * 3001 + 7)) else { continue };
            assert!(!m.takeoff.carrier, "theater {theater} seed {seed}: carrier takeoff");
            airlift::for_transport(&mut m, &data);
            let w = &m.world;
            let (p, s2) = (&m.primary, &m.secondary);
            let name = &m.theater_name;
            assert_eq!(p.mission_type, airlift::AIRDROP, "{name} {seed}");
            assert_eq!(s2.mission_type, airlift::DELIVERY, "{name} {seed}");
            let zone = w.objects[p.object_index as usize];
            let dest = w.objects[s2.object_index as usize];
            assert!(zone.flags & f != 0 && zone.flags & world::flags::AIRFIELD == 0, "{name}");
            assert!(dest.flags & f != 0 && dest.flags & world::flags::AIRFIELD != 0, "{name}");
            assert!(dest.flags & world::flags::CARRIER == 0, "{name}: delivery to a carrier");
            assert_eq!(m.landing.object_index, s2.object_index);
            assert_eq!(m.loadout.usable_bays, 1);
            assert_eq!(m.loadout.bays[0].weapon, airlift::PALLETS);
            tested += 1;
            // Done once.
            let again = m.clone();
            airlift::for_transport(&mut m, &data);
            assert_eq!(m, again);
        }
    }
    println!("{tested} cargo jet missions");
    assert!(tested >= 20, "only {tested} missions");
}

/// About half the cargo jet's missions are routine, behind the lines (no escort, the enemy's
/// fighters grounded), their routes far clearer of the enemy than the front-line drops, which
/// get two escorts.
#[test]
fn cargo_jet_missions_are_quiet_or_escorted() {
    let data = data();
    let (mut quiet, mut front) = (Vec::new(), Vec::new());
    for theater in 0..stealth_formats::ALL_THEATERS.len() {
        if data.theaters.get(theater).is_none_or(|t| t.world.objects.is_empty()) {
            continue;
        }
        for seed in 0..12u16 {
            let kind = if seed % 2 == 0 { MissionKind::Strike } else { MissionKind::Air };
            let s = MissionSettings { theater, kind, land_bases: true, ..Default::default() };
            let Ok(mut m) = generate(&data, &s, Seed::Srand(seed * 3001 + 7)) else { continue };
            airlift::for_transport(&mut m, &data);
            let t = airlift::threats(&m);
            let p = |b: &stealth_mission::MapPoint| (b.x, b.y);
            let km = airlift::route_clearance(
                &t,
                p(&m.takeoff.position),
                p(&m.primary.position),
                p(&m.secondary.position),
            ) / 64.0;
            if m.quiet {
                assert_eq!(m.escorts, 0);
                quiet.push(km);
            } else {
                assert_eq!(m.escorts, airlift::ESCORTS);
                front.push(km);
            }
        }
    }
    let median = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let n = (quiet.len() + front.len()) as f64;
    let (q, f) = (median(&mut quiet), median(&mut front));
    println!(
        "{} quiet (median clearance {q:.0} km, least {:.0}), {} front ({f:.0} km)",
        quiet.len(),
        quiet[0],
        front.len()
    );
    assert!((0.3..0.7).contains(&(quiet.len() as f64 / n)), "quiet share");
    assert!(q > f + 10.0, "quiet routes {q:.0} km, front {f:.0} km");
}

/// The gunship's missions: an enemy column always, never within a SAM launcher's immediate
/// reach; about half quiet (far from every SAM site and airfield, no escort), the others nearer
/// the front with two escorts.
#[test]
fn gunship_missions_find_a_column_clear_of_the_sams() {
    use stealth_mission::gunship;
    let data = data();
    let (mut quiet, mut front) = (0, 0);
    for theater in 0..stealth_formats::ALL_THEATERS.len() {
        if data.theaters.get(theater).is_none_or(|t| t.world.objects.is_empty()) {
            continue;
        }
        for seed in 0..10u16 {
            let s = MissionSettings {
                theater,
                kind: MissionKind::Strike,
                land_bases: true,
                ..Default::default()
            };
            let Ok(mut m) = generate(&data, &s, Seed::Srand(seed * 3001 + 7)) else { continue };
            gunship::for_gunship(&mut m, &data);
            let name = &m.theater_name;
            if m.primary.mission_type != gunship::COLUMN {
                println!("{name} {seed}: no ground target, kept the generated mission");
                continue;
            }
            let c = m.column.as_ref().expect("a column");
            assert!((5..=6).contains(&c.kinds.len()), "{name} {seed}");
            assert!(c.route.len() >= 2, "{name} {seed}");
            assert_eq!(m.primary.position.x, c.route[0].0);
            assert!(m.secondary.object_index > 2);
            // Where the column is caught.
            let p = (m.primary.position.x, m.primary.position.y);
            let d = |q: &(i32, i32)| {
                (((q.0 - p.0) as f64).powi(2) + ((q.1 - p.1) as f64).powi(2)).sqrt()
            };
            let sam = airlift::sam_sites(&m).iter().map(d).fold(f64::MAX, f64::min) / 64.0;
            if m.quiet {
                quiet += 1;
                assert_eq!(m.escorts, 0);
                assert!(sam >= 30.0, "{name} {seed}: quiet {sam:.0} km from a SAM");
            } else {
                front += 1;
                assert_eq!(m.escorts, gunship::ESCORTS);
                assert!(sam >= 15.0, "{name} {seed}: {sam:.0} km from a SAM");
            }
            let again = m.clone();
            gunship::for_gunship(&mut m, &data);
            assert_eq!(m, again);
        }
    }
    println!("gunship: {quiet} quiet, {front} front-line");
    let n = quiet + front;
    assert!(n >= 40, "only {n} gunship missions");
    assert!(quiet * 100 >= n * 30 && front * 100 >= n * 30, "{quiet} quiet of {n}");
}

/// The Seahawk's hunts: in every theater with a friendly carrier, each scenario (or the
/// carrier attack when the theater has no port or ship for it); from and back to the carrier,
/// the submarines starting on open water some way off what they go for.
#[test]
fn asw_hunts_start_from_the_carrier_with_submarines_at_sea() {
    use stealth_mission::asw::{self, Scenario, SubIntent};
    let data = data();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut theaters = 0;
    for theater in 0..stealth_formats::ALL_THEATERS.len() {
        let Some(th) = data.theaters.get(theater).filter(|t| !t.world.objects.is_empty()) else {
            continue;
        };
        let carrier =
            th.world.objects.iter().any(|o| {
                o.flags & world::flags::CARRIER != 0 && o.flags & world::flags::FRIENDLY != 0
            });
        // A narrow sea without a carrier: its blockade between two friendly airfields.
        let barrier = asw::BARRIERS.iter().any(|b| b.0 == stealth_formats::ALL_THEATERS[theater]);
        for (k, scenario) in
            [Scenario::Blockade, Scenario::Convoy, Scenario::Carrier].into_iter().enumerate()
        {
            let s = MissionSettings {
                theater,
                kind: MissionKind::Strike,
                helicopter: true,
                opponents: (k % 2) as u8 * 3,
                ..Default::default()
            };
            let Ok(mut m) = generate(&data, &s, Seed::Srand(k as u16 * 911 + 5)) else { continue };
            asw::for_asw(&mut m, &data, Some(scenario));
            let name = m.theater_name.clone();
            if !carrier && !barrier {
                assert_ne!(m.primary.mission_type, asw::HUNT, "{name}: no carrier, no hunt");
                continue;
            }
            assert_eq!(m.primary.mission_type, asw::HUNT, "{name} {scenario:?}");
            let h = m.hunt.as_ref().expect("a hunt");
            if barrier && !carrier {
                // Always the blockade, from the first airfield, in shallow water.
                assert_eq!(h.scenario, Scenario::Blockade, "{name}");
                assert!(!m.takeoff.carrier && m.takeoff.object_index > 0, "{name}");
                assert!((15..=34).contains(&h.layer) && h.bottom == 100, "{name}");
                for sub in &h.subs {
                    assert!(th.is_water(sub.at.0, sub.at.1), "{name}: sub on land");
                    let SubIntent::Blockade { a, b, goal } = sub.intent else {
                        panic!("{name}: {:?}", sub.intent)
                    };
                    let side = |p: (i32, i32)| {
                        ((b.0 - a.0) as i64) * ((p.1 - a.1) as i64)
                            - ((b.1 - a.1) as i64) * ((p.0 - a.0) as i64)
                    };
                    assert!(
                        side(sub.at).signum() != side(goal).signum(),
                        "{name}: the goal across the line"
                    );
                }
                assert!(!h.subs.is_empty());
                continue;
            }
            *seen.entry(format!("{:?}", h.scenario)).or_default() += 1;
            assert!(m.takeoff.carrier && m.landing.carrier, "{name}");
            assert_eq!(m.primary.base_index, m.takeoff.object_index, "{name}");
            assert!((30..=120).contains(&h.layer), "{name}");
            assert!(!h.subs.is_empty() && h.subs.len() <= 2);
            let cp = (m.takeoff.position.x, m.takeoff.position.y);
            for sub in &h.subs {
                assert!(th.is_water(sub.at.0, sub.at.1), "{name} {:?}: sub on land", h.scenario);
                let d = |a: (i32, i32), b: (i32, i32)| {
                    (((a.0 - b.0) as f64).powi(2) + ((a.1 - b.1) as f64).powi(2)).sqrt() / 64.0
                };
                match sub.intent {
                    SubIntent::Attack { object }
                    | SubIntent::Approach { object }
                    | SubIntent::Escort { carrier: object } => {
                        let o = th.world.objects[object as usize];
                        let km = d(sub.at, (o.x as i32, o.y as i32));
                        assert!((20.0..=30.0).contains(&km), "{name}: {km:.0} km from its target");
                    }
                    SubIntent::Blockade { goal, .. } => {
                        assert!(
                            d(goal, cp) < d(sub.at, cp),
                            "{name}: the goal lies toward the carrier"
                        );
                    }
                }
            }
            let again = m.clone();
            asw::for_asw(&mut m, &data, Some(scenario));
            assert_eq!(m, again);
        }
        theaters += carrier as usize;
    }
    println!("hunts: {seen:?} in {theaters} carrier theaters");
    assert!(theaters >= 8, "{theaters} carrier theaters");
    assert!(seen.get("Carrier").copied().unwrap_or(0) >= 8);
    assert!(seen.get("Blockade").copied().unwrap_or(0) >= 3, "{seen:?}");
    assert!(seen.get("Convoy").copied().unwrap_or(0) >= 3, "{seen:?}");
}

/// The size listed for a theater's id is the size its files were built with.
#[test]
fn listed_theater_sizes_are_the_built_ones() {
    let data = data();
    for (i, id) in stealth_formats::ALL_THEATERS.iter().enumerate() {
        let span = stealth_formats::theater_span(id);
        let w = &data.theaters[i].world;
        assert_eq!(w.span, span, "{id}");
        assert_eq!(w.grid.len(), span.cells(16).pow(2), "{id}: territory grid");
    }
}
