//! The eras of the theaters (`assets/mission/eras.ron`): each era fields its own time's units,
//! and missions generate in every era a theater offers.

use std::path::Path;
use std::sync::OnceLock;

use stealth_mission::*;

fn data() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| {
        GameData::load_json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mission"))
            .expect("assets/mission")
    })
}

/// Every aircraft, missile, radar and air defence unit an era names was in service then: in
/// the era, and on the date its theater is flown in it (no C-5 over Cuba in 1962).
#[test]
fn eras_field_their_own_units() {
    let d = data();
    let mut wrong = Vec::new();
    for (code, th) in stealth_formats::ALL_THEATERS.iter().zip(&d.theaters) {
        assert!(!th.native_era.is_native(), "{code}: no entry in eras.ron");
        for v in &th.eras {
            let year = v.date.2;
            for (kind, id, years) in eras::units_of(v, &d.tables) {
                let dated = years.from <= year && years.to.is_none_or(|t| t >= year);
                // The stand-ins for the transports and helicopters the game lacks (eras.ron).
                let stand_in = matches!((kind, id.as_str()), ("aircraft", "c5" | "mi8"));
                let dated = dated || (stand_in && v.era.allows(years));
                if !v.era.allows(years) || !dated {
                    wrong.push(format!("{code} {year}: {kind} {id} ({years:?})"));
                }
            }
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "units out of their era:\n{}", wrong.join("\n"));
}

/// The period a theater is built in (`stealth_formats::native_period`, what the simulation and
/// the campaign take "native" for) is its `native` in eras.ron.
#[test]
fn a_theaters_native_period_is_its_own_era() {
    let d = data();
    for (code, th) in stealth_formats::ALL_THEATERS.iter().zip(&d.theaters) {
        assert_eq!(native_period(code), th.native_era, "{code}");
        assert_eq!(Era::Native.in_theater(code), th.native_era, "{code}");
    }
}

/// Each era period has theaters, and Vietnam-era and modern ones among the classic theaters.
#[test]
fn every_period_has_theaters() {
    let d = data();
    for era in Era::PERIODS {
        let n = d.theaters.iter().filter(|t| t.offers(era)).count();
        assert!(n >= 3, "{era:?}: {n} theaters");
    }
    assert_eq!(d.theaters[4].periods(), vec![Era::Vietnam, Era::ColdWar]);
    assert!(d.theaters[9].periods() == vec![Era::Modern]);
}

/// Missions generate in every era of every theater, with that era's aircraft and SAMs only,
/// even with the strongest air defences, and the briefing carries the era's year.
#[test]
fn missions_generate_in_every_era() {
    let d = data();
    let x = &d.tables;
    for (t, th) in d.theaters.iter().enumerate() {
        for era in th.periods() {
            for i in 0..40u32 {
                let s = MissionSettings {
                    theater: t,
                    roe: (i % 3) as u8,
                    kind: MissionKind::from_index((i % 4) as u8).unwrap(),
                    opponents: (i % 4) as u8,
                    helicopter: i % 5 == 1,
                    air_defences: if i % 2 == 0 { Amount::High } else { Amount::Normal },
                    era,
                    ..Default::default()
                };
                let m = generate(d, &s, Seed::Srand(i as u16 * 977 + 3))
                    .unwrap_or_else(|e| panic!("{t} {era:?} {i}: {e}"));
                let n = (m.world.ground_unit_count as usize).min(m.world.objects.len());
                for o in &m.world.objects[..n] {
                    if o.unit_type > 0 {
                        let year = x.radar_years[o.unit_type as usize];
                        assert!(
                            era.allows(Years::since(year)),
                            "{t} {era:?} {i}: radar {}",
                            x.radars[o.unit_type as usize]
                        );
                    }
                }
                for f in &m.world.flights {
                    let p = x.plane(f.plane_type);
                    assert!(era.allows(p.years), "{t} {era:?} {i}: aircraft {}", p.id);
                }
                assert_eq!(m.roster.is_some(), era != th.native_era, "{t} {era:?}");
                let year = th.date_for(era).2.to_string();
                assert!(
                    m.briefing.lines.iter().any(|l| l.contains(&year)),
                    "{t} {era:?}: {:?}",
                    m.briefing.lines
                );
            }
        }
    }
}

/// The theater default is the theater as built.
#[test]
fn native_era_changes_nothing() {
    let d = data();
    for t in [0, 3, 4, 9] {
        let s = MissionSettings { theater: t, ..Default::default() };
        let native = generate(d, &s, Seed::Srand(77)).unwrap();
        let own = generate(
            d,
            &MissionSettings { era: d.theaters[t].native_era, ..s.clone() },
            Seed::Srand(77),
        )
        .unwrap();
        assert_eq!(native.world.flights, own.world.flights);
        assert!(native.roster.is_none() && own.roster.is_none());
    }
}
