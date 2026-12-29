//! The port against flights recorded from the real JSBSim (tools/flight/reference.py).

use std::collections::HashMap;
use std::path::PathBuf;

use glam::{DQuat, DVec3, EulerRot};
use stealth_fdm::{Controls, EngineInput, Level, Model, P, PropellerState, RotorState, State};

fn data(name: &str) -> Option<String> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    std::fs::read_to_string(dir.join(name)).ok()
}

fn model(name: &str) -> Model {
    Model::parse(&data(&format!("{name}.xml")).unwrap(), &|e| data(&format!("{e}.xml"))).unwrap()
}

/// How far the port may be off: ft, ft/s, rad/s, rad.
struct Off {
    position: f64,
    velocity: f64,
    rates: f64,
    attitude: f64,
}

fn compare(aircraft: &str, flight: &str, off: Off) {
    let model = model(aircraft);
    let csv = data(&format!("{flight}.csv")).unwrap();
    let mut lines = csv.lines();
    let columns: Vec<&str> = lines.next().unwrap().split(',').collect();
    let rows: Vec<HashMap<&str, f64>> = lines
        .map(|l| columns.iter().copied().zip(l.split(',').map(|v| v.parse().unwrap())).collect())
        .collect();
    let v = |r: &HashMap<&str, f64>, x: &str, y: &str, z: &str| DVec3::new(r[x], r[y], r[z]);
    let attitude =
        |r: &HashMap<&str, f64>| DQuat::from_euler(EulerRot::ZYX, r["psi"], r["theta"], r["phi"]);
    let first = &rows[0];
    let q = attitude(first);
    let place = |r: &HashMap<&str, f64>| DVec3::new(r["north"], r["east"], -r["h"]);
    let mut s = State::new(place(first), q * v(first, "u", "v", "w"), q);
    s.rates = v(first, "p", "q", "r");
    s.propellers = vec![Some(PropellerState { pitch: 85.0, ..Default::default() })];
    if let Some(&rpm) = first.get("rpm") {
        let state = |nu: &str, lambda: &str| {
            let mut s = RotorState::turning(rpm, first["h"]);
            (s.nu, s.lambda) = (first[nu], first[lambda]);
            // (Its smoothed height over the ground has only begun to rise from nothing.)
            s.height[1] *= 0.08;
            Some(s)
        };
        s.rotors = vec![state("nu", "lambda"), state("nu1", "lambda1")];
    }
    let mut worst = [0.0f64; 4];
    let mut report = String::new();
    for pair in rows.windows(2) {
        let (r, next) = (&pair[0], &pair[1]);
        let fuel = r["weight"] - model.mass(0.0, 0.0).0;
        let throttle = r["throttle"];
        let get = |x: &str| r.get(x).copied().unwrap_or(0.0);
        let engine = EngineInput {
            running: throttle > 0.0 || flight == "propeller",
            spool: throttle.min(1.0),
            augment: (throttle - 1.0).max(0.0),
            health: 1.0,
            ..Default::default()
        };
        let mut engines = vec![engine; model.engine_count()];
        if r.contains_key("collective") {
            let main = EngineInput {
                running: true,
                spool: throttle,
                health: 1.0,
                collective: get("collective"),
                cyclic: [get("lateral"), get("longitudinal")],
                ground_effect: 1.0,
                ..Default::default()
            };
            let tail = EngineInput { collective: get("tail"), cyclic: [0.0; 2], ..main };
            engines = vec![main, tail];
        }
        let c = Controls {
            surfaces: vec![
                (P::Elevator, get("elevator")),
                (P::Aileron, get("aileron")),
                (P::Rudder, get("rudder")),
                (P::Lef, get("lef")),
                (P::Flaperon, get("flaperon")),
                (P::SpeedbrakeRad, get("speedbrake")),
            ],
            engines,
            gear: get("gear"),
            brakes: [get("brake_l"), get("brake_r"), 0.0],
            steer: get("steer").to_radians()
                / model.contacts.iter().map(|c| c.max_steer).fold(1e-9, f64::max),
            fuel,
            ..Default::default()
        };
        for _ in 0..12 {
            model.step(&mut s, &c, &Level(0.0), 1.0 / 120.0);
        }
        assert!(s.is_finite());
        let errors = [
            (s.position - place(next)).length(),
            (s.uvw() - v(next, "u", "v", "w")).length(),
            (s.rates - v(next, "p", "q", "r")).length(),
            s.attitude.angle_between(attitude(next)),
        ];
        for (w, e) in worst.iter_mut().zip(errors) {
            *w = w.max(e);
        }
        if let (Some(Some(rotor)), Some(rpm)) = (s.rotors.first(), next.get("rpm")) {
            assert!((rotor.rpm - rpm).abs() < 0.5, "{:.1} rpm {} {rpm}", next["t"], rotor.rpm);
            let torque = next["torque"];
            assert!((rotor.torque - torque).abs() < 50.0, "{} {torque}", rotor.torque);
        }
        report += &format!("{:.1} {errors:.5?}\n", next["t"]);
    }
    println!("{flight}: worst {worst:.6?}");
    let limits = [off.position, off.velocity, off.rates, off.attitude];
    for (w, l) in worst.iter().zip(limits) {
        assert!(w <= &l, "{flight} is off by {worst:?}, more than {limits:?}\n{report}");
    }
}

/// In the air the port is JSBSim to within rounding and the start of the integration.
const CLOSE: Off = Off { position: 0.1, velocity: 0.05, rates: 0.001, attitude: 0.0005 };

#[test]
fn falls() {
    // (From a standstill the angle of attack is undefined at first, and the start shows.)
    compare("f16", "f16_fall", Off { velocity: 0.1, ..CLOSE });
}

#[test]
fn flies_level() {
    compare("f16", "f16_level", CLOSE);
}

#[test]
fn answers_its_surfaces() {
    compare("f16", "f16_surfaces", CLOSE);
}

#[test]
fn flies_supersonic_in_reheat() {
    compare("f16", "f16_reheat", CLOSE);
}

/// Turned up by the air, then by the engine, pulling askew.
#[test]
fn turns_a_propeller() {
    compare("f16prop", "propeller", CLOSE);
}

/// Spun up from a standstill, hovering near the ground, its power cut.
#[test]
fn hovers_on_its_rotors() {
    compare("ah1s", "rotor_hover", CLOSE);
}

#[test]
fn flies_forward_on_its_rotors() {
    compare("ah1s", "rotor_cruise", Off { position: 0.2, ..CLOSE });
}

#[test]
fn settles_on_its_gear() {
    compare("f16", "f16_drop", CLOSE);
}

#[test]
fn rolls_steers_and_brakes() {
    compare("f16", "f16_roll", CLOSE);
}

#[test]
fn slides_on_its_belly() {
    compare("f16", "f16_belly", CLOSE);
}
