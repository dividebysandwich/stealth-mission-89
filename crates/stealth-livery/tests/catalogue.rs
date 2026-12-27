//! The liveries that come with the game are sound, and every aircraft of every theater and era
//! has one.

use std::collections::BTreeSet;
use std::path::Path;

use stealth_livery::format::{Layer, Place};
use stealth_livery::{Catalogue, Side, anchor, font, ramps};

const THEATERS: [&str; 12] = [
    "libya",
    "persian_gulf",
    "north_cape",
    "central_europe",
    "vietnam",
    "middle_east",
    "desert_storm",
    "cuba",
    "korea",
    "ukraine",
    "gulf_of_finland",
    "suwalki",
];
const FLYABLE: &str = "f117 f16 f22 f35c rafale typhoon fa18e ea18g f14 a6 f111 f4e f15e tornado \
    a10 av8b uh60 mh60r ah1z ah64 rah66 oh58 ch47 c5 ac130";
/// The types the other side flies.
const RED: &str = "mig23 mig25 mig29 su27 a50 f4e f14 an72 yak38 tu95 mi24 f5 mig17 f1 mig21 su35 \
    mig19 il28 su22 su24 su25 mi8 su33 su30";

fn catalogue() -> Catalogue {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    Catalogue::load(|f| Ok(std::fs::read_to_string(assets.join(f))?)).unwrap()
}

#[test]
fn every_livery_is_sound() {
    let c = catalogue();
    let mut types: BTreeSet<&str> = ramps::models().map(|m| c.type_of(m).expect(m)).collect();
    types.extend([ramps::BLUE_VEHICLE, ramps::RED_VEHICLE]);
    let mut ids = BTreeSet::new();
    for t in &types {
        for e in c.of(t) {
            ids.insert(&e.id);
            assert!(e.aircraft.iter().all(|a| types.contains(a.as_str())), "{}", e.id);
            let l = c.livery(e, t);
            l.check().unwrap_or_else(|x| panic!("{}: {x}", e.id));
            for layer in &l.layers {
                let place = match layer {
                    Layer::Mark(m) => {
                        assert!(c.marks.0.contains_key(&m.id), "{}: no mark {}", e.id, m.id);
                        &m.at
                    }
                    Layer::Text(t) => {
                        assert!(t.text.chars().all(font::has), "{}: {}", e.id, t.text);
                        &t.at
                    }
                    _ => continue,
                };
                assert!(
                    matches!(place, Place::Anchor(a) if anchor::NAMES.contains(&a.as_str())),
                    "{}: {place:?}",
                    e.id
                );
            }
        }
    }
    assert!(ids.len() > 60);
}

#[test]
fn every_aircraft_has_a_livery_everywhere() {
    let c = catalogue();
    for theater in THEATERS {
        for era in ["vietnam", "cold_war", "modern"] {
            for (side, types) in [(Side::Blue, FLYABLE), (Side::Red, RED)] {
                for t in types.split_whitespace() {
                    let found = c.automatic(t, side, theater, era);
                    assert!(found.is_some(), "{t} {side:?} in {theater}, {era}");
                }
            }
        }
    }
    for t in FLYABLE.split_whitespace() {
        assert!(c.of(t).count() >= 3, "{t}: its own livery and two others");
    }
}

/// Red aircraft are the enemy nation's in its theater, whatever type the mission gives it; only
/// the big Soviet ones and the Flankers Russia flies abroad are not.
#[test]
fn red_aircraft_are_the_nations() {
    let c = catalogue();
    let types = "mig17 mig19 mig21 mig23 mig25 mig29 su27 su22 su24 su25 il28 an72 mi24 mi8";
    for (theater, nation, more) in [
        ("libya", "libyan", "f1"),
        ("persian_gulf", "iranian", "f14 f4e f5 a50"),
        ("vietnam", "north_vietnamese", "yak38"),
        ("middle_east", "syrian", "f5"),
        ("desert_storm", "iraqi", "f1 a50"),
        ("cuba", "cuban", ""),
        ("korea", "north_korean", ""),
        ("central_europe", "soviet", "a50 tu95"),
        ("north_cape", "soviet", "a50 tu95 yak38"),
        ("ukraine", "russian", "a50 tu95 su35 su30 su33"),
        ("gulf_of_finland", "russian", "a50 tu95 su35 su30 su33"),
        ("suwalki", "russian", "a50 tu95 su35 su30 su33"),
    ] {
        let eras: &[&str] = match nation {
            "soviet" => &["vietnam", "cold_war"],
            "russian" => &["modern"],
            _ => &["vietnam", "cold_war", "modern"],
        };
        for era in eras {
            for t in types.split_whitespace().chain(more.split_whitespace()) {
                // (No Beagle or Fresco is left in Russia.)
                if nation == "russian" && ["il28", "mig17", "mig19"].contains(&t) {
                    continue;
                }
                let id = &c.automatic(t, Side::Red, theater, era).unwrap().id;
                // (The Russian Su-34s over Syria, drawn as Su-27s.)
                if (theater, *era, t) == ("middle_east", "modern", "su27") {
                    assert_eq!(id, "russian_flanker");
                    continue;
                }
                assert!(id.starts_with(nation), "{t} in {theater}, {era}: {id}");
            }
        }
    }
}

/// The ground units have a camouflage in every theater and era, no aircraft's.
#[test]
fn ground_units_have_a_livery_everywhere() {
    let c = catalogue();
    for theater in THEATERS {
        for era in ["vietnam", "cold_war", "modern"] {
            for (side, t) in [(Side::Blue, ramps::BLUE_VEHICLE), (Side::Red, ramps::RED_VEHICLE)] {
                let e = c.automatic(t, side, theater, era).expect(theater);
                assert!(e.id.starts_with("vehicle_"), "{}", e.id);
            }
        }
    }
    let worn = |side, t, theater| &c.automatic(t, side, theater, "modern").unwrap().id;
    assert_eq!(worn(Side::Red, ramps::RED_VEHICLE, "desert_storm"), "vehicle_iraq_sand");
    assert_eq!(worn(Side::Blue, ramps::BLUE_VEHICLE, "ukraine"), "vehicle_ukraine_digital");
}
