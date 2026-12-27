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
    let types: BTreeSet<&str> = ramps::models().map(|m| c.type_of(m).expect(m)).collect();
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
