//! Every aircraft with a file flies: it stands still, takes off, flies hands off, stalls and
//! recovers, lands, takes the catapult and the wire.

use super::*;
use crate::flight::tests::airborne;

/// The types with a file, each file once.
fn kinds() -> Vec<(&'static str, FlightConstants)> {
    let mut seen = Vec::new();
    crate::aircraft::AircraftKind::ALL
        .into_iter()
        .map(|kind| kind.spec().flight())
        // (The helicopters have tests of their own, `heli`.)
        .filter(|k| k.heli.is_none())
        .map(|k| (k.fdm, k))
        .filter(|(name, _)| {
            !seen.contains(name) && {
                seen.push(name);
                true
            }
        })
        .collect()
}

/// The pitch it stands at.
fn sits(k: &FlightConstants) -> f32 {
    k.aero.vtol.map_or(0.0, |v| v.ground_pitch)
}

struct Flight {
    a: Aircraft,
    pos: WorldPos,
    tf: Transform,
    k: FlightConstants,
    c: FlightControls,
    f: &'static Airframe,
    t: f32,
}

impl Flight {
    fn new(mut k: FlightConstants, a: Aircraft) -> Self {
        k.landing = 0;
        let pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
        let f = airframe(k.fdm).unwrap();
        // (On unless the player switches it off.)
        let a = Aircraft { auto_trim: f.by_hand, ..a };
        Self { a, pos, tf: default(), k, c: default(), f, t: 0.0 }
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        step(&mut self.a, &mut self.pos, &mut self.tf, dt, &self.c, &self.k, self.f, None);
        assert!(self.a.altitude.is_finite() && self.a.orientation.is_finite());
    }

    fn run(&mut self, secs: f32) {
        for _ in 0..(secs * 120.0) as usize {
            self.step(1.0 / 120.0);
        }
    }

    fn report(&self) -> String {
        let (h, p, r) = self.a.euler();
        let (e, n, _) = bevy_to_wu(self.pos.0);
        format!(
            "{:5.1} s {:5.1} kt alt {:7.2} vs {:6.1} hdg {:5.1} pitch {:5.1} roll {:6.1} aoa {:4.1} g {:4.1} ground {} at {e:.0} {n:.0} surfaces {:.2}",
            self.t,
            self.a.knots(),
            self.a.altitude,
            self.a.climb_rate,
            h.to_degrees(),
            p.to_degrees(),
            r.to_degrees(),
            bam(self.a.fpm).to_degrees(),
            self.a.gees / 16.0,
            self.a.on_ground,
            self.a.fdm.surfaces,
        )
    }
}

/// Every file is one the model reads.
#[test]
fn files_are_read() {
    for (name, ..) in &AIRFRAMES {
        let model = Model::parse(&files::read(name).unwrap(), &|part| files::read(part).ok());
        assert!(model.is_ok(), "{name}: {:#}", model.unwrap_err());
    }
}

/// Parked with the engine at idle it stays where it is, level.
#[test]
fn stands_still() {
    for (name, k) in kinds() {
        let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
        f.run(20.0);
        println!("{name}: {}", f.report());
        let (e, n, _) = bevy_to_wu(f.pos.0);
        let (_, p, r) = f.a.euler();
        assert!(e.hypot(n) < 0.5 && f.a.altitude.abs() < 0.2, "{name} moved");
        assert!((p - sits(&k)).abs() < 0.05 && r.abs() < 0.01, "{name} leans");
    }
}

/// Without the afterburner and the flaps, the stick half back at 1.1 times the stall speed: the
/// nose comes up and it flies.
#[test]
fn takes_off_gently() {
    for (name, k) in kinds() {
        let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
        f.a.set_thrust = 100.0;
        let mut pulled = None;
        while f.a.on_ground && f.t < 60.0 {
            if f.a.velocity > 1.1 * f.a.stall_speed {
                f.c.pitch = 0.5;
                pulled.get_or_insert((f.t, f.a.knots()));
            }
            f.step(1.0 / 120.0);
        }
        let (t, kts) = pulled.expect("flying speed");
        println!("{name}: pulled at {kts:.0} kt, off {:.1} s later {}", f.t - t, f.report());
        // (The C-5 is slow to raise its nose.)
        let most = if name == "c5" { 9.0 } else { 6.0 };
        assert!(!f.a.on_ground && f.t - t < most, "{name} stays on the ground");
    }
}

/// Full power and the stick back at flying speed: off the runway well within its length.
#[test]
fn takes_off() {
    for (name, k) in kinds() {
        let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
        f.a.flaps = true;
        f.c.throttle = Some(1.0);
        while f.a.on_ground && f.t < 60.0 {
            f.c.pitch = if f.a.velocity > 1.05 * f.a.stall_speed { 0.6 } else { 0.0 };
            f.step(1.0 / 120.0);
            if (f.t * 120.0) as i32 % 240 == 0 {
                println!("{name}: {}", f.report());
            }
        }
        let (e, n, _) = bevy_to_wu(f.pos.0);
        println!("{name}: off {}", f.report());
        assert!(!f.a.on_ground && n < 7000.0 && e.abs() < 20.0, "{name}: {n:.0} ft");
        f.c.pitch = 0.15;
        f.run(6.0);
        println!("{name}: then {}", f.report());
        assert!(f.a.altitude > 25.0 && f.a.climb_rate > 0.0, "{name} climbs");
    }
}

/// Hands off for a minute it flies on as it was.
#[test]
fn flies_hands_off() {
    for (name, k) in kinds() {
        for (alt, kts) in [(3000.0, 300.0), (20000.0, 400.0)] {
            let mut f = Flight::new(k.clone(), airborne(alt, kts, 75.0));
            for _ in 0..6 {
                f.run(10.0);
                println!("{name}: {}", f.report());
            }
            let (_, p, r) = f.a.euler();
            assert!(p.abs() < 0.3 && r.abs() < 0.1, "{name} upset");
            assert!((f.a.altitude - alt).abs() < 0.1 * alt, "{name}: {}", f.a.altitude);
        }
    }
}

/// Rolling down the runway hands off, a side wind and the propellers' torque don't turn it.
#[test]
fn rolls_straight_in_a_side_wind() {
    for (name, k) in kinds() {
        let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
        f.a.flaps = true;
        f.a.wind = Vec3::new(25.0, 0.0, 0.0);
        f.c.throttle = Some(1.0);
        let mut most: f32 = 0.0;
        while (f.t < 1.0 || f.a.velocity < f.a.stall_speed) && f.t < 60.0 {
            f.step(1.0 / 120.0);
            most = most.max(bam(bam_diff(to_bam(f.a.euler().0), 0.0)).abs().to_degrees());
        }
        let across = bevy_to_wu(f.pos.0).0;
        assert!(f.a.knots() > 70.0, "{name} never rolled");
        println!("{name}: turned {most:.2}, {across:.0} ft across, {}", f.report());
        assert!(most < 2.0 && across.abs() < 40.0, "{name} turns {most:.2}, {across:.0} ft");
    }
}

/// The autopilot taken out, in level flight or in a turn, leaves the aircraft flying as it was.
#[test]
fn autopilot_hands_over() {
    for (name, k) in kinds() {
        for bearing in [0.0f32, 90.0] {
            let mut f = Flight::new(k.clone(), airborne(8000.0, 330.0, 80.0));
            f.a.autopilot_alt = f.a.view_z();
            f.a.waypoint_bearing = to_bam(bearing.to_radians());
            f.run(8.0);
            let load = f.a.gees;
            f.a.autopilot_alt = 0.0;
            let (mut least, mut most) = (load, load);
            for _ in 0..240 {
                f.step(1.0 / 120.0);
                least = least.min(f.a.gees);
                most = most.max(f.a.gees);
            }
            println!(
                "{name} {bearing}: from {:.2} g {:.2} to {:.2}, {}",
                load / 16.0,
                least / 16.0,
                most / 16.0,
                f.report()
            );
            assert!(most - least < 0.4 * 16.0, "{name} jumps");
        }
    }
}

/// The stick held back at idle slows it to its stall; let go, it flies again.
#[test]
fn stalls_and_recovers() {
    for (name, k) in kinds() {
        let mut f = Flight::new(k.clone(), airborne(20000.0, 200.0, 0.0));
        f.c.pitch = 1.0;
        let mut most: f32 = 0.0;
        for i in 0..60 {
            f.run(0.25);
            most = most.max(bam(f.a.fpm).to_degrees());
            if i < 16 || i % 8 == 0 {
                println!(
                    "{name}: {} want {:.2?} {:.2}",
                    f.report(),
                    f.a.modern.rates,
                    f.a.fdm.motion.rates
                );
            }
        }
        println!("{name}: most angle of attack {most:.1}");
        f.c.pitch = 0.0;
        f.c.throttle = Some(1.0);
        for _ in 0..6 {
            f.run(5.0);
            println!("{name}: {}", f.report());
        }
        let (_, p, r) = f.a.euler();
        assert!(f.a.knots() > 180.0 && p.abs() < 0.8 && r.abs() < 0.3, "{name} upset");
        assert!(f.a.altitude > 8000.0, "{name} fell {}", 20000.0 - f.a.altitude);
    }
}

/// Down a steady approach, flared a little: it stays down, straight, and brakes to a stop.
#[test]
fn lands() {
    for (name, k) in kinds() {
        let stall = 120.0;
        let mut a = airborne(300.0, stall * 1.35, 40.0);
        (a.flaps, a.gear_down) = (true, true);
        a.orientation = Aircraft::from_euler(0.0, -0.05, 0.0);
        let mut f = Flight::new(k, a);
        let (mut worst, mut trim) = (0.0f32, 0.0);
        while !f.a.on_ground && f.t < 60.0 {
            f.c.throttle = Some(if f.a.velocity > 1.3 * f.a.stall_speed { 0.0 } else { 0.5 });
            let want = if f.a.altitude < 40.0 { -4.0 } else { -14.0 };
            // (Flown by hand the stick has to be held where it was only pushed.)
            let error = want - f.a.climb_rate;
            if f.f.by_hand {
                trim = (trim + error * 0.02 / 120.0).clamp(-0.4f32, 0.4);
            }
            f.c.pitch = (error * 0.04 + trim).clamp(-0.4, 0.5);
            f.step(1.0 / 120.0);
        }
        println!("{name}: down {}", f.report());
        assert!(f.a.on_ground, "{name}");
        f.c.pitch = 0.0;
        f.c.throttle = Some(0.0);
        for i in 0..30 {
            f.a.brakes = i > 2;
            f.run(1.0);
            worst = worst.max(f.a.altitude);
            if i % 3 == 0 {
                println!("{name}: {}", f.report());
            }
        }
        let (h, p, r) = f.a.euler();
        assert!(worst < 5.0, "{name} bounced {worst}");
        assert!(f.a.knots() < 1.0 && f.a.on_ground, "{name} rolls on");
        let p = p - sits(&f.k);
        assert!(bam_diff(to_bam(h), 0.0).abs() < 400.0 && p.abs() < 0.06 && r.abs() < 0.03);
    }
}

/// Rolling at taxi speed, one toe brake slows it and turns it to its side, both together stop
/// it straight on.
#[test]
fn toe_brakes_turn_it() {
    for (name, k) in kinds() {
        let run = |toes: [f32; 2]| {
            let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
            f.c.throttle = Some(1.0);
            while f.a.knots() < 30.0 && f.t < 40.0 {
                f.step(1.0 / 120.0);
            }
            assert!(f.a.knots() >= 30.0, "{name}: {}", f.report());
            f.c.throttle = Some(0.0);
            f.run(3.0);
            f.c.toe_brakes = toes;
            f.run(3.0);
            println!("{name} {toes:?}: {}", f.report());
            let (h, _, r) = f.a.euler();
            assert!(f.a.on_ground && r.abs() < 0.1, "{name} leans {r}");
            (f.a.knots(), (h + PI).rem_euclid(TAU) - PI)
        };
        let (free, straight) = run([0.0; 2]);
        let (left, right, both) = (run([1.0, 0.0]), run([0.0, 1.0]), run([1.0; 2]));
        assert!(straight.abs() < 0.02, "{name} strays {straight}");
        assert!(left.1 < -0.15 && right.1 > 0.15, "{name} turns {} {}", left.1, right.1);
        assert!(left.0 < free && right.0 < free, "{name} rolls on");
        assert!(both.0 < left.0 && both.1.abs() < 0.02, "{name} {both:?}");
    }
}

/// Dropped on the runway far too hard, or on its back: with no crashes it ends on its wheels.
#[test]
fn hard_landings_are_softened() {
    for (name, k) in kinds() {
        for (pitch, roll) in [(-0.3, 0.0), (0.0, 0.5), (-0.1, 3.0)] {
            let mut a = airborne(60.0, 160.0, 30.0);
            a.gear_down = true;
            a.orientation = Aircraft::from_euler(0.0, pitch, roll);
            let mut f = Flight::new(k.clone(), a);
            f.c.pitch = -0.3;
            f.a.brakes = true;
            f.run(4.0);
            f.c.pitch = 0.0;
            f.c.throttle = Some(0.0);
            f.a.brakes = true;
            f.run(20.0);
            println!("{name} {pitch} {roll}: {}", f.report());
            let (_, p, r) = f.a.euler();
            let p = p - sits(&k);
            assert!(p.abs() < 0.06 && r.abs() < 0.03 && f.a.on_ground, "{name}");
        }
    }
}

/// Held on the catapult, thrown off it at the speed it promises; caught by the wire, stopped
/// where it says.
#[test]
fn catapult_and_wire() {
    use crate::flight::{arrest::Trap, catapult::*};
    let carried = |(name, k): &(&str, FlightConstants)| {
        k.aero.vtol.is_none() && !["c5", "c130"].contains(name)
    };
    for (name, k) in kinds().into_iter().filter(carried) {
        let mut a = Aircraft::new_on_runway(k.fuel);
        a.catapult = Some(CatLaunch { cat: 0, carrier: 0, phase: CatPhase::Tension });
        let mut f = Flight::new(k.clone(), a);
        f.run(5.0);
        let (_, n, _) = bevy_to_wu(f.pos.0);
        assert!(n.abs() < 1.0, "{name} not held: {}", f.report());
        f.c.throttle = Some(1.0);
        let mut run = 0.0;
        while f.a.catapult.is_some() && f.t < 40.0 {
            f.step(1.0 / 120.0);
            run = bevy_to_wu(f.pos.0).1 - n;
        }
        println!("{name}: shot over {run:.0}: {}", f.report());
        assert!(f.a.velocity > 1.15 * f.a.stall_speed, "{name} too slow");
        assert!(f.a.euler().1.abs() < 0.06, "{name} pitched");

        // Off any other way than north it rolls on as it was thrown.
        let mut a = Aircraft::new_on_runway(k.fuel);
        a.orientation = Aircraft::from_euler(1.2, 0.0, 0.0);
        a.catapult = Some(CatLaunch { cat: 0, carrier: 0, phase: CatPhase::Tension });
        let mut f = Flight::new(k.clone(), a);
        f.c.throttle = Some(1.0);
        while f.a.catapult.is_some() && f.t < 40.0 {
            f.step(1.0 / 120.0);
        }
        f.run(0.7);
        let off = (f.a.euler().0 - 1.2).to_degrees();
        println!("{name}: {off:.2} deg off");
        assert!(off.abs() < 0.5, "{name} turned: {off} deg");

        let mut a = airborne(20.0, 135.0, 30.0);
        (a.flaps, a.gear_down) = (true, true);
        a.orientation = Aircraft::from_euler(0.0, -0.05, 0.0);
        let mut f = Flight::new(k, a);
        while !f.a.on_ground && f.t < 20.0 {
            f.step(1.0 / 120.0);
        }
        f.c.pitch = 0.0;
        f.c.throttle = Some(1.0);
        let (_, n, _) = bevy_to_wu(f.pos.0);
        let stop = 205.0;
        f.a.trap = Some(Trap { v0: f.a.ground_knots() * 27.0, rolled: 0.0, stop });
        let mut lowest: f32 = 0.0;
        for i in 0..600 {
            f.step(1.0 / 120.0);
            lowest = lowest.min(f.a.euler().1);
            if i % 60 == 0 {
                println!("{name}: {}", f.report());
            }
        }
        let run = bevy_to_wu(f.pos.0).1 - n;
        println!("{name}: caught over {run:.0}, nose down to {:.1}", lowest.to_degrees());
        assert!((run - stop as f64).abs() < 15.0 && f.a.knots() < 1.0, "{name}: {}", f.report());
        assert!(lowest < -0.005 && lowest > -0.2, "{name}: {lowest}");
    }
}

/// Frame hitches: steps up to 1/120 s of any length, controls thrown about.
#[test]
fn survives_anything() {
    for (name, k) in kinds() {
        let mut f = Flight::new(k.clone(), airborne(15000.0, 350.0, 100.0));
        for i in 0..12000 {
            let t = i as f32 * 0.01;
            f.c.pitch = (t * 1.3).sin();
            f.c.roll = (t * 0.7).cos();
            f.c.yaw = (t * 2.1).sin();
            f.a.flaps = i % 1000 > 700;
            f.a.wind = Vec3::new((t * 3.0).sin() * 40.0, 0.0, 30.0);
            f.step([1.0 / 120.0, 0.001, 0.004][i % 3]);
        }
        println!("{name}: {}", f.report());
    }
}

/// A full stick roll, step by step (for tuning).
#[test]
fn rolls() {
    for (name, k) in kinds() {
        for kts in [250.0, 450.0] {
            let mut f = Flight::new(k.clone(), airborne(8000.0, kts, 80.0));
            f.run(1.0);
            f.c.roll = 1.0;
            let mut fastest: f64 = 0.0;
            for i in 0..18 {
                if i == 12 {
                    f.c.roll = 0.0;
                }
                f.run(0.1);
                fastest = fastest.max(f.a.fdm.motion.rates.x);
                println!(
                    "{name}: {} beta {:.1} want {:.2?} {:.2} acc {:.2} effect {:.1}",
                    f.report(),
                    f.a.fdm.motion.get(P::BetaDeg),
                    f.a.modern.rates,
                    f.a.fdm.motion.rates,
                    f.a.fdm.motion.pqr_dot,
                    f.a.fdm.effect,
                );
            }
        }
    }
}

/// After a tap of the key at any height and speed the nose comes to rest soon, and the path stays
/// where it is: it doesn't go on pulling up by itself.
#[test]
fn a_tap_ends_with_the_key() {
    for (name, k) in kinds() {
        for alt in [3000.0, 15000.0, 28000.0, 38000.0] {
            for kts in [350.0, 500.0, 650.0] {
                // (Heavies hardly fly up there at that speed.)
                if ["c5", "c130"].contains(&name) && alt > 30000.0 {
                    continue;
                }
                for tap in [0.15, 0.4, 1.0, 2.0] {
                    let mut f = Flight::new(k.clone(), airborne(alt, kts, 100.0));
                    f.a.auto_trim = true;
                    f.c.throttle = Some(1.0);
                    f.run(1.0);
                    f.c.pitch = 1.0;
                    f.run(tap);
                    f.c.pitch = 0.0;
                    let nose = |f: &Flight| f.a.euler().1.to_degrees();
                    let path = |f: &Flight| {
                        let v = f.a.modern.vel;
                        (v.y / v.length()).asin().to_degrees()
                    };
                    let (off, mut most) = (nose(&f), -90.0f32);
                    for _ in 0..80 {
                        f.run(0.1);
                        most = most.max(nose(&f));
                    }
                    let settled = path(&f);
                    f.run(20.0);
                    let what = format!("{name} at {alt} ft {kts} kt, {tap} s");
                    println!(
                        "{what}: let go at {off:.0}, to {most:.0}, path {settled:.0} then {:.0}",
                        path(&f)
                    );
                    assert!(most - off < 15.0, "{what}: the nose ran on");
                    // (High and slow it mushes at first, and climbs a little better with its speed back.)
                    assert!(path(&f) < settled + 6.0, "{what}: it pulls up");
                }
            }
        }
    }
}

/// The Harrier up off the runway on its nozzles, step by step (for tuning).
#[test]
fn rises_on_its_nozzles() {
    let k = FlightConstants::av8b();
    let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
    f.c.nozzle = Some(k.aero.vtol.unwrap().hover_lever());
    for i in 0..400 {
        let a = &f.a;
        f.c.throttle = Some(0.90 + (100.0 - a.altitude) * 0.004 - a.climb_rate * 0.03);
        f.run(0.1);
        if i < 60 || i % 20 == 0 {
            println!("av8b: {} vel {:.1} want {:.2}", f.report(), f.a.modern.vel, f.a.modern.rates);
        }
    }
    assert!(f.a.altitude > 85.0 && f.a.knots() < 5.0);
}

/// Heavy and slow, just off the runway with the wheels and the flaps down, the autopilot settles
/// on the path angle the AI pilot gives it (by the speed, as `crew_takeoff` does) instead of
/// swinging about it.
#[test]
fn follows_a_path_angle_slow_and_heavy() {
    for (name, k) in kinds() {
        let mut a = airborne(300.0, 200.0, 100.0);
        a.fuel = k.fuel;
        (a.gear_down, a.flaps) = (true, true);
        let mut f = Flight::new(k.clone(), a);
        f.run(0.1);
        let stall = |a: &Aircraft| a.stall_speed / 27.0 / (a.gees / 16.0).max(1.0).sqrt();
        let mut a = f.a.clone();
        a.velocity = stall(&a) * 1.3 * 27.0;
        a.restart_motion();
        let mut f = Flight::new(k.clone(), a);
        f.c.throttle = Some(1.0);
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for i in 0..300 {
            f.a.autopilot_alt = crate::flight::view_z(6000.0);
            let fast = f.a.knots() / stall(&f.a);
            f.a.tf_gamma = Some(0.1 * ((fast - 1.15) / 0.35).clamp(0.0, 1.0));
            f.run(0.1);
            if i >= 150 {
                low = low.min(f.a.gees / 16.0);
                high = high.max(f.a.gees / 16.0);
            }
        }
        println!("{name}: {low:.2}..{high:.2} g, {}", f.report());
        assert!(high - low < 0.3, "{name} swings: {low:.2}..{high:.2} g");
    }
}

/// The player's aircraft from an old save, written without this model's state, flies on as it
/// was: at its speed, attitude and load.
#[test]
fn flies_on_from_old_saves() {
    for old in [
        include_str!("../../../tests/saves/2026-10-30.json"),
        include_str!("../../../tests/saves/2026-12-07.json"),
    ] {
        let save: serde_json::Value = serde_json::from_str(old).unwrap();
        assert!(save["aircraft"].get("fdm").is_none());
        let mut a: Aircraft = serde_json::from_value(save["aircraft"].clone()).unwrap();
        // (The saves' flights are not under way: in the air, with the engine running.)
        (a.altitude, a.on_ground, a.gear_down) = (3000.0, false, false);
        (a.set_thrust, a.thrust) = (80.0, 80.0);
        let (before, knots) = (a.orientation, a.knots());
        let mut f = Flight::new(crate::aircraft::AircraftKind::F16.spec().flight(), a);
        f.run(0.5);
        println!("{}", f.report());
        assert!((f.a.knots() - knots).abs() < 15.0, "{}", f.report());
        assert!(f.a.orientation.angle_between(before) < 0.1, "{}", f.report());
        f.run(5.0);
        println!("{}", f.report());
        assert!((0.0..3.0).contains(&(f.a.gees / 16.0)), "{}", f.report());
    }
}

/// Flown by hand, off the runway with the stick back: it leaves in trim and goes on up at a
/// climb's angle with the stick let go, the gear still out; a push brings it down.
#[test]
fn leaves_the_runway_in_trim() {
    for (name, k) in kinds() {
        if !airframe(k.fdm).unwrap().by_hand || k.aero.vtol.is_some() {
            continue;
        }
        for push in [0.0, -0.4] {
            let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
            f.a.flaps = true;
            f.c.throttle = Some(1.0);
            while f.a.on_ground && f.t < 60.0 {
                f.c.pitch = if f.a.velocity > f.a.stall_speed { 0.8 } else { 0.0 };
                f.step(1.0 / 120.0);
            }
            assert!(!f.a.on_ground, "{name} stays on the ground");
            f.run(0.5);
            f.c.pitch = 0.0;
            let trim = f.a.stick_trim.y;
            let (mut steepest, mut level) = (0.0f32, None);
            let from = f.t;
            // (It may skip once on its wheels yet.)
            while f.t - from < 30.0 && !(f.a.on_ground && f.t - from > 2.0) {
                // (The push after a second, until it no longer climbs.)
                let (_, pitch, _) = f.a.euler();
                if f.t - from > 1.0 && level.is_none() {
                    f.c.pitch = push;
                    if push < 0.0 && f.a.climb_rate < 0.0 {
                        level = Some(f.t - from);
                        break;
                    }
                }
                steepest = steepest.max(pitch);
                f.step(1.0 / 120.0);
            }
            println!("{name}: trim {trim:.2}, stick {push}: steepest {steepest:.2} {}", f.report());
            assert!(steepest < 0.45, "{name} pitches up to {steepest}");
            if push < 0.0 {
                assert!(level.is_some_and(|t| t < 8.0), "{name} climbs on against the push");
            } else {
                assert!(!f.a.on_ground && f.a.climb_rate > 0.0, "{name} sinks back");
            }
        }
    }
}

/// The stick held back after a take-off with the flaps, as one does: slow, it still climbs away
/// (the A-6 had more drag than thrust there, and sank back to the ground past the runway).
#[test]
fn climbs_away_with_the_stick_held() {
    for (name, k) in kinds() {
        if !airframe(k.fdm).unwrap().by_hand || k.aero.vtol.is_some() {
            continue;
        }
        let mut f = Flight::new(k.clone(), Aircraft::new_on_runway(k.fuel));
        f.a.flaps = true;
        f.c.throttle = Some(1.0);
        while f.a.on_ground && f.t < 60.0 {
            f.c.pitch = if f.a.velocity > f.a.stall_speed { 0.7 } else { 0.0 };
            f.step(1.0 / 120.0);
        }
        let (_, n, _) = bevy_to_wu(f.pos.0);
        f.c.pitch = 0.3;
        let from = f.t;
        while f.t - from < 25.0 && !(f.a.on_ground && f.t - from > 2.0) {
            f.step(1.0 / 120.0);
        }
        println!("{name}: off at {n:.0} ft, then {}", f.report());
        assert!(!f.a.on_ground && f.a.altitude > 300.0, "{name} does not climb away");
    }
}

/// The stick let go after a roll, the roll ends there: it doesn't roll back (the roll trim once
/// took the dying roll for a lean, and gave back all the aircraft had coasted).
#[test]
fn a_roll_ends_where_it_is_let_go() {
    for (name, k) in kinds() {
        for kts in [250.0, 450.0] {
            for hold in [0.5, 1.2] {
                let mut f = Flight::new(k.clone(), airborne(8000.0, kts, 80.0));
                f.run(1.0);
                f.c.roll = 1.0;
                f.run(hold);
                f.c.roll = 0.0;
                let (mut turned, mut most) = (0.0f64, 0.0f64);
                for _ in 0..480 {
                    f.step(1.0 / 120.0);
                    turned += f.a.fdm.motion.rates.x / 120.0;
                    most = most.max(turned);
                }
                let back = (most - turned).to_degrees();
                println!(
                    "{name} at {kts} kt, {hold} s: on by {:.1}, back {back:.1}",
                    most.to_degrees()
                );
                assert!(back < 5.0, "{name} at {kts} kt, {hold} s: rolls back {back:.1} deg");
            }
        }
    }
}
