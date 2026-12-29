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
        .filter_map(|k| Some((k.fdm?, k)))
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
        let f = airframe(k.fdm.unwrap()).unwrap();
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

/// The point-mass model and this one side by side (for tuning the files: `--nocapture`): level
/// speeds, climb, turn, roll and take-off run.
#[test]
fn compared_with_the_point_mass_model() {
    for (name, k) in kinds() {
        let fly = |old: bool,
                   a: Aircraft,
                   secs: f32,
                   ctl: &mut dyn FnMut(&Aircraft, &mut FlightControls)| {
            let mut f = Flight::new(k.clone(), a);
            for _ in 0..(secs * 120.0) as usize {
                ctl(&f.a, &mut f.c);
                let (dt, c) = (1.0 / 120.0, f.c.clone());
                if old {
                    modern::step(&mut f.a, &mut f.pos, &mut f.tf, dt, &c, &f.k, None);
                } else {
                    f.step(dt);
                }
                f.a.sweep_wing(&f.k, dt);
            }
            f
        };
        let both = |what: &str, run: &dyn Fn(bool) -> f32| {
            println!("{name:8} {what:28} old {:7.1} new {:7.1}", run(true), run(false));
        };
        let level = |alt: f32, kts: f32, thrust: f32, ab: bool| {
            let mut a = airborne(alt, kts, thrust);
            a.fuel = k.fuel;
            a.autopilot_alt = a.view_z();
            if ab {
                (a.set_afterburner, a.afterburner) = (Some(1.0), 1.0);
            }
            a
        };
        for (alt, kts) in [(1000.0, 450.0), (20000.0, 450.0), (36000.0, 480.0)] {
            for (thrust, ab) in [(50.0, false), (100.0, false), (100.0, true)] {
                if ab && !k.afterburner() {
                    continue;
                }
                both(
                    &format!("kt at {alt} thrust {thrust} {}", if ab { "ab" } else { "" }),
                    &|old| fly(old, level(alt, kts, thrust, ab), 200.0, &mut |_, _| {}).a.knots(),
                );
            }
        }
        both("kt after 20 s idle", &|old| {
            fly(old, level(5000.0, 400.0, 0.0, false), 20.0, &mut |_, _| {}).a.knots()
        });
        both("kt after 20 s idle, brake", &|old| {
            let mut a = level(5000.0, 400.0, 0.0, false);
            a.brakes = true;
            fly(old, a, 20.0, &mut |_, _| {}).a.knots()
        });
        both("kt after 20 s idle, gear flaps", &|old| {
            let mut a = level(5000.0, 250.0, 0.0, false);
            (a.gear_down, a.flaps) = (true, true);
            fly(old, a, 12.0, &mut |_, _| {}).a.knots()
        });
        both("s from 300 to 450 kt", &|old| {
            let mut t = 0.0;
            fly(old, level(1000.0, 300.0, 100.0, k.afterburner()), 60.0, &mut |a, _| {
                if a.knots() < 450.0 {
                    t += 1.0 / 120.0;
                }
            });
            t
        });
        both("kt after 5 s full pull", &|old| {
            let mut a = level(5000.0, 400.0, 100.0, k.afterburner());
            a.autopilot_alt = 0.0;
            a.orientation = Aircraft::from_euler(0.0, 0.0, 75f32.to_radians());
            fly(old, a, 5.0, &mut |_, c| c.pitch = 1.0).a.knots()
        });
        for kts in [250.0, 400.0, 550.0] {
            both(&format!("most g at {kts}"), &|old| {
                let mut most: f32 = 0.0;
                let mut a = level(8000.0, kts, 100.0, false);
                a.autopilot_alt = 0.0;
                fly(old, a, 3.0, &mut |a, c| {
                    c.pitch = 1.0;
                    most = most.max(a.gees / 16.0);
                });
                most
            });
            both(&format!("roll rate at {kts}"), &|old| {
                let mut most: f32 = 0.0;
                let (mut last, mut a) = (0.0, level(8000.0, kts, 100.0, false));
                a.autopilot_alt = 0.0;
                fly(old, a, 1.5, &mut |a, c| {
                    c.roll = 1.0;
                    let r = a.euler().2;
                    most = most.max(bam(bam_diff(to_bam(r), to_bam(last))) * 120.0);
                    last = r;
                });
                most.to_degrees()
            });
        }
        both("aoa at 200 kt", &|old| {
            bam(fly(old, level(1000.0, 200.0, 40.0, false), 3.0, &mut |_, _| {}).a.fpm).to_degrees()
        });
        both("take-off run (ft)", &|old| {
            let mut a = Aircraft::new_on_runway(k.fuel);
            a.flaps = true;
            let mut run = 0.0;
            fly(old, a, 45.0, &mut |a, c| {
                c.throttle = Some(1.0);
                c.pitch = if a.velocity > a.stall_speed { 0.5 } else { 0.0 };
                if a.on_ground {
                    run += a.ground_vel.length() / 120.0;
                }
            });
            run
        });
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

/// A full pull, step by step (for tuning).
#[test]
fn pulls() {
    for (name, k) in kinds() {
        for kts in [300.0, 500.0] {
            for old in [true, false] {
                let mut f = Flight::new(k.clone(), airborne(10000.0, kts, 100.0));
                f.c.pitch = 1.0;
                for i in 0..480 {
                    if old {
                        let c = f.c.clone();
                        modern::step(&mut f.a, &mut f.pos, &mut f.tf, 1.0 / 120.0, &c, &f.k, None);
                    } else {
                        f.step(1.0 / 120.0);
                    }
                    if i % 24 == 23 {
                        let a = &f.a;
                        println!(
                            "{name} old {old} {:.1} s {:.0} kt aoa {:.1} g {:.2} want q {:.3} has {:.3} surfaces {:.2} per alpha {:.1} power {:.1}",
                            i as f32 / 120.0,
                            a.knots(),
                            bam(a.fpm).to_degrees(),
                            a.gees / 16.0,
                            a.modern.rates.y,
                            a.fdm.motion.rates.y,
                            a.fdm.surfaces,
                            a.fdm.per_alpha,
                            a.fdm.pitch_power,
                        );
                    }
                }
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
