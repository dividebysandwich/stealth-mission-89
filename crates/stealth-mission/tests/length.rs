//! The single mission's length choice: short missions' routes are shorter than the classic
//! (medium) ones, long ones longer, in every theater, for jets, helicopters and free flights.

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

/// The mean route length (km) of some missions of a theater.
fn mean(theater: usize, length: Length, set: impl Fn(&mut MissionSettings)) -> f64 {
    let lengths: Vec<f64> = (0..24u16)
        .map(|k| {
            let mut s = MissionSettings { theater, length, ..Default::default() };
            s.kind = if k % 2 == 0 { MissionKind::Strike } else { MissionKind::Air };
            set(&mut s);
            let m = generate(data(), &s, Seed::Srand(1000 + k * 37)).expect("a mission");
            m.route_length as f64
        })
        .collect();
    lengths.iter().sum::<f64>() / lengths.len() as f64
}

/// Every theater's missions are no shorter the longer the choice (a theater's geography may
/// leave no choice: a carrier far out, a narrow country); `apart` of the theaters' differ by
/// the factor `by`.
fn ordered(what: &str, set: impl Fn(&mut MissionSettings) + Copy, by: f64, apart: usize) {
    let theaters = stealth_formats::ALL_THEATERS;
    let (mut short_apart, mut long_apart) = (0, 0);
    for (t, code) in theaters.iter().enumerate() {
        let [short, medium, long] = Length::ALL.map(|l| mean(t, l, set));
        if std::env::var_os("SM89_LENGTHS").is_some() {
            println!("{what} {code}: {short:.0} {medium:.0} {long:.0}");
        }
        assert!(short <= medium * 1.05, "{what} {code}: short {short:.0}, medium {medium:.0}");
        assert!(medium <= long * 1.05, "{what} {code}: medium {medium:.0}, long {long:.0}");
        short_apart += (short * by < medium) as usize;
        long_apart += (medium * by < long) as usize;
    }
    assert!(short_apart >= apart, "{what}: short apart in {short_apart}");
    assert!(long_apart >= theaters.len() * 3 / 4, "{what}: long apart in {long_apart}");
}

#[test]
fn jet_missions_follow_the_length() {
    ordered("jet", |_| {}, 1.2, 12);
}

#[test]
fn helicopter_missions_follow_the_length() {
    ordered("helicopter", |s| s.helicopter = true, 1.1, 2);
}

#[test]
fn free_flights_follow_the_length() {
    ordered("free flight", |s| s.free_flight = true, 1.2, 12);
}

/// Medium is the classic mission: the setting is not even written.
#[test]
fn medium_is_the_default() {
    let s = MissionSettings::default();
    assert_eq!(s.length, Length::Medium);
    assert!(!serde_json::to_string(&s).unwrap().contains("length"));
}
