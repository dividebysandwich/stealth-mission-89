//! A ground vehicle's cockpit parts (the HMMWV's driver's seat, built by
//! `tools/models/build_cockpit_humvee.py`): the model's objects with a `vehicle` extra, moved
//! from the driving model (`flight::ground`) each frame, about their own origins.
//!
//! * `steering`: the steering wheel, turning about its local Z (towards the driver) with the
//!   front wheels' lock (16:1, clockwise as the driver sees it for a right turn).
//! * `accelerator`, `brake`: the pedals, tipping forward about their local X as pressed.
//! * `shift`: the transmission's lever, about its local X: P, R, N or D.
//! * `park`: the parking brake's lever, raised about its local X while the brakes are set.
//! * `speed`, `fuel`, `temp`, `oil`, `volt`: the gauges' needles, turning clockwise (as seen)
//!   about their local Z from their rest (pointing up, the middle of the scale): the
//!   speedometer 0..60 mph over 240 degrees, the others over 90 degrees.
//! * `wiper`: a windshield wiper, swinging about its local Z through `WIPE` while it rains.
//! * `turret`, `gun`: the gunner's station's turret, turning about its local Y (up) where the
//!   gunner points it, and its M2 elevating about its local X (`HudCues::chin_gun`).

use bevy::prelude::*;

use crate::flight::{Aircraft, FlightConstants, Player};

/// What a part shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Steering,
    Accelerator,
    Brake,
    Shift,
    Park,
    Speed,
    Fuel,
    Temp,
    Oil,
    Volt,
    Wiper,
    Turret,
    Gun,
}

impl Part {
    pub fn of(name: &str) -> Option<Self> {
        Some(match name {
            "steering" => Part::Steering,
            "accelerator" => Part::Accelerator,
            "brake" => Part::Brake,
            "shift" => Part::Shift,
            "park" => Part::Park,
            "speed" => Part::Speed,
            "fuel" => Part::Fuel,
            "temp" => Part::Temp,
            "oil" => Part::Oil,
            "volt" => Part::Volt,
            "wiper" => Part::Wiper,
            "turret" => Part::Turret,
            "gun" => Part::Gun,
            _ => return None,
        })
    }
}

/// A moving part and its transform as modelled (at rest).
#[derive(Component)]
pub struct VehiclePart {
    pub part: Part,
    pub rest: Transform,
}

/// The steering wheel's turns for the front wheels' (16:1).
const STEERING_RATIO: f32 = 16.0;
/// The pedals' travel (rad) and the levers' throws (rad).
const PEDAL: f32 = 0.30;
const PARK: f32 = -0.45;
/// The transmission lever's positions (rad about its X): P, R, N, D.
const SHIFT: [f32; 4] = [-0.30, -0.15, 0.0, 0.15];
/// The speedometer's sweep (rad from 0 to 60 mph) and the small gauges' (from end to end).
const SPEED_SWEEP: f32 = 4.19;
const SMALL_SWEEP: f32 = 1.57;
/// A wiper's swing (rad) and its strokes a second.
const WIPE: f32 = 1.45;
const WIPE_HZ: f32 = 0.7;

/// A needle's angle (clockwise from up, rad) at a fraction 0..1 of its scale.
fn needle(fraction: f32, sweep: f32) -> f32 {
    (fraction.clamp(0.0, 1.0) - 0.5) * sweep
}

/// The parts' rotations from their rest at the vehicle's state.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Readings {
    pub steering: f32,
    pub pedals: (f32, f32),
    pub shift: usize,
    pub park: bool,
    pub mph: f32,
    pub fuel: f32,
    pub temp: f32,
    pub oil: f32,
    pub volt: f32,
    pub wipe: f32,
    /// The turret's azimuth (right +) and the gun's elevation (up +), rad.
    pub turret: (f32, f32),
}

impl Readings {
    pub fn of(a: &Aircraft, k: &FlightConstants, raining: bool) -> Self {
        let running = a.fuel > 0.0 && a.ended.is_none();
        let (pedal, brake) = a.pedals();
        // P stopped with the brakes set (or the run over), R backing, D else (N without fuel).
        let shift = if !running && a.drive_speed().abs() < 0.1 {
            0
        } else if a.in_reverse() {
            1
        } else if a.fuel <= 0.0 {
            2
        } else {
            3
        };
        // The engine warms to its thermostat's 190 F in its first minutes (the scale's middle
        // a little over).
        let warm = (a.time / 120.0).min(1.0);
        Self {
            steering: a.steer_angle() * STEERING_RATIO,
            pedals: (pedal, brake),
            shift: if a.brakes && a.drive_speed().abs() < 0.1 { 0 } else { shift },
            park: a.brakes,
            mph: a.drive_speed().abs() * 2.237,
            fuel: (a.fuel / k.fuel.max(1.0)).clamp(0.0, 1.0),
            temp: if running { 0.15 + 0.45 * warm } else { 0.1 },
            // About 40 psi idling, 60 at full throttle, of the scale's 80.
            oil: if running { 0.5 + 0.25 * pedal } else { 0.0 },
            // 28 volts charging on the 18..32 volt scale; the batteries' 24 off.
            volt: if running { 0.7 } else { 0.43 },
            wipe: if raining {
                (a.time * WIPE_HZ * std::f32::consts::TAU).sin().abs() * WIPE
            } else {
                0.0
            },
            turret: (0.0, 0.0),
        }
    }

    /// A part's turn from its rest.
    pub fn rotation(&self, part: Part) -> Quat {
        match part {
            Part::Steering => Quat::from_rotation_z(-self.steering),
            Part::Accelerator => Quat::from_rotation_x(-PEDAL * self.pedals.0),
            // (Hung from its pivot: its pad swings forward the other way.)
            Part::Brake => Quat::from_rotation_x(PEDAL * self.pedals.1),
            Part::Shift => Quat::from_rotation_x(SHIFT[self.shift.min(3)]),
            Part::Park => Quat::from_rotation_x(if self.park { PARK } else { 0.0 }),
            Part::Speed => Quat::from_rotation_z(-needle(self.mph / 60.0, SPEED_SWEEP)),
            Part::Fuel => Quat::from_rotation_z(-needle(self.fuel, SMALL_SWEEP)),
            Part::Temp => Quat::from_rotation_z(-needle(self.temp, SMALL_SWEEP)),
            Part::Oil => Quat::from_rotation_z(-needle(self.oil, SMALL_SWEEP)),
            Part::Volt => Quat::from_rotation_z(-needle(self.volt, SMALL_SWEEP)),
            Part::Wiper => Quat::from_rotation_z(self.wipe),
            Part::Turret => Quat::from_rotation_y(-self.turret.0),
            Part::Gun => Quat::from_rotation_x(self.turret.1),
        }
    }
}

pub(super) fn animate(
    k: Option<Res<FlightConstants>>,
    weather: Option<Res<crate::weather::WeatherState>>,
    cues: Option<Res<crate::hud::HudCues>>,
    player: Query<&Aircraft, With<Player>>,
    mut parts: Query<(&VehiclePart, &mut Transform)>,
) {
    if parts.is_empty() {
        return;
    }
    let (Ok(a), Some(k)) = (player.single(), k) else { return };
    let raining = weather.is_some_and(|w| w.raining());
    let mut r = Readings::of(a, &k, raining);
    r.turret = cues.and_then(|c| c.chin_gun).unwrap_or((0.0, 0.0));
    for (p, mut tf) in &mut parts {
        let rot = p.rest.rotation * r.rotation(p.part);
        if tf.rotation != rot {
            tf.rotation = rot;
        }
    }
}

/// The HMMWV's gunner stands in the turret: his head goes round the ring with it and looks
/// along the M2 (the turret's azimuth on the free look, the gun's elevation on its pitch), so the
/// gun stays ahead of him wherever he lays it.
pub(super) fn gunner_head(
    settings: Res<crate::settings::Settings>,
    view: Res<crate::camera::ViewState>,
    cues: Option<Res<crate::hud::HudCues>>,
    mut head: Query<&mut Transform, With<crate::camera::HeadAnchor>>,
) {
    if settings.aircraft != crate::aircraft::AircraftKind::Humvee
        || settings.gunner_seat().is_none()
        || settings.vr
        || !matches!(
            view.view,
            crate::camera::View::Cockpit
                | crate::camera::View::LookLeft
                | crate::camera::View::LookRight
                | crate::camera::View::LookRear
        )
    {
        return;
    }
    let Ok(mut tf) = head.single_mut() else { return };
    let (az, el) = cues.and_then(|c| c.chin_gun).unwrap_or((0.0, 0.0));
    *tf = turn_with_turret(*tf, az, el);
}

/// A head pose (aircraft frame) carried round the ring by the turret's azimuth (rad, right)
/// and tilted up by the gun's elevation.
fn turn_with_turret(head: Transform, azimuth: f32, elevation: f32) -> Transform {
    let ring = crate::aircraft::HUMVEE_RING;
    let turn = Quat::from_rotation_y(-azimuth);
    Transform {
        translation: ring + turn * (head.translation - ring),
        rotation: turn * head.rotation * Quat::from_rotation_x(elevation),
        ..head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gunner_turns_with_the_turret() {
        let ring = crate::aircraft::HUMVEE_RING;
        // Behind the ring, looking ahead (-Z).
        let head = Transform::from_translation(ring + Vec3::new(0.0, 0.5, 0.8));
        // Laid right: the eye goes to the ring's left, looking right (+X).
        let t = turn_with_turret(head, std::f32::consts::FRAC_PI_2, 0.0);
        assert!((t.translation - (ring + Vec3::new(-0.8, 0.5, 0.0))).length() < 1e-4);
        assert!((t.rotation * Vec3::NEG_Z - Vec3::X).length() < 1e-4);
        // Raised: looks up.
        let t = turn_with_turret(head, 0.0, 0.3);
        assert!((t.rotation * Vec3::NEG_Z).y > 0.25);
    }

    #[test]
    fn names() {
        for n in
            ["steering", "accelerator", "brake", "shift", "park", "speed", "fuel", "temp", "oil", "volt", "wiper", "turret", "gun"]
        {
            assert!(Part::of(n).is_some(), "{n}");
        }
        assert!(Part::of("yoke").is_none());
    }

    #[test]
    fn needles_sweep_their_scales() {
        assert_eq!(needle(0.5, SPEED_SWEEP), 0.0);
        assert!((needle(0.0, SPEED_SWEEP) + SPEED_SWEEP / 2.0).abs() < 1e-6);
        assert!((needle(2.0, SMALL_SWEEP) - SMALL_SWEEP / 2.0).abs() < 1e-6);
    }

    #[test]
    fn a_right_turn_turns_the_wheel_clockwise() {
        let r = Readings { steering: 1.0, ..default() };
        // Clockwise seen from the driver (+Z towards him): the top of the wheel goes right.
        let top = r.rotation(Part::Steering) * Vec3::Y;
        assert!(top.x > 0.5);
    }
}
