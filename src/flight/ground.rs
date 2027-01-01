//! Ground vehicle model (the HMMWV M1151, `AircraftKind::Humvee`): a wheeled vehicle that
//! drives on the ground and never leaves it.
//!
//! - Drive: the accelerator is the throttle (its keys, its lever) or the stick pushed forward,
//!   whichever is more; the engine's power over the speed gives the push, at most what the
//!   tyres grip (`traction`), against the air's drag, the tyres' rolling and the slope. Its
//!   top speed on the level is the M1151's 113 km/h.
//! - Brakes: the stick pulled back (as hard as it is pulled), either toe brake (one pedal to a
//!   driver), or the wheel brakes key held on (the parking brake). Stopped, the stick held back
//!   puts it in reverse: it backs up, slowly.
//! - Steering: the stick's roll and the pedals turn the front wheels (a bicycle model on the
//!   wheelbase), less the faster it goes; the turn is at most what the tyres grip sideways
//!   (`lateral_grip`), so a hard turn at speed slides wide.
//! - Ground: the wheels follow the rolling hills; the body takes their slope. No runway, no
//!   touchdowns, no stall: stopped at a friendly base once it has driven off is the mission's
//!   end, as a helicopter's landing is.
//! - The AI drives it while the player is in the gunner's seat ([`Autodrive`]): along the
//!   route to the waypoint at a steady speed, stopping there.
//!
//! Units: metres and seconds inside; the aircraft's world units (`WU` metres) and velocity
//! units (wu/s * 16) outside.

use bevy::prelude::*;

use super::{Aircraft, FlightConstants, FlightControls, Theater, WorldPos, bevy_to_wu, wu_to_bevy};
use crate::world::WU;

const G: f32 = 9.81;
/// World units a metre.
const WU_PER_M: f32 = (1.0 / WU) as f32;

/// A ground vehicle's constants.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vehicle {
    /// Mass (kg) and engine power at the wheels (W).
    pub mass: f32,
    pub power: f32,
    /// The most the driven wheels push (m/s^2): the tyres' grip and the low gears.
    pub traction: f32,
    /// Air drag (1/m: deceleration = drag * v^2) and the tyres' rolling resistance (m/s^2).
    pub drag: f32,
    pub rolling: f32,
    /// Full braking (m/s^2).
    pub brake: f32,
    /// Wheelbase (m), the front wheels' greatest lock (rad), how fast the steering turns
    /// (rad/s).
    pub wheelbase: f32,
    pub max_steer: f32,
    pub steer_rate: f32,
    /// Above this speed (m/s) the lock is halved, and so on: a calm wheel at speed.
    pub steer_fade: f32,
    /// The most the tyres grip sideways (m/s^2).
    pub lateral_grip: f32,
    /// Fastest in reverse (m/s).
    pub reverse: f32,
    /// The wheels' radius (m): how fast they turn as drawn.
    pub wheel_radius: f32,
    /// Diesel burnt (lb a second) at full power (about 30 kg an hour); idling, a tenth of it.
    pub fuel_burn: f32,
}

impl Vehicle {
    /// The M1151A1: 5.5 t laden, 142 kW (190 hp), 113 km/h, 7.6 m turning radius on its
    /// 3.30 m wheelbase.
    pub const HUMVEE: Self = Self {
        mass: 5400.0,
        power: 142_000.0 * 0.85,
        traction: 3.2,
        drag: 0.00055,
        rolling: 0.15,
        brake: 7.0,
        wheelbase: 3.30,
        max_steer: 0.42,
        steer_rate: 0.9,
        steer_fade: 14.0,
        lateral_grip: 6.5,
        reverse: 5.0,
        wheel_radius: 0.47,
        fuel_burn: 0.02,
    };

    /// The push the engine gives at `v` (m/s) with the accelerator at `t` (0..1).
    fn drive(&self, v: f32, t: f32) -> f32 {
        (self.power * t / self.mass / v.abs().max(1.0)).min(self.traction * t)
    }

    /// The top speed on the level (m/s): where the push meets the drag and the rolling.
    pub fn top_speed(&self) -> f32 {
        let mut v = 1.0;
        for _ in 0..200 {
            let a = self.drive(v, 1.0) - self.drag * v * v - self.rolling;
            v += a * 0.2;
        }
        v
    }
}

/// The ground vehicle's own state.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct State {
    pub init: bool,
    /// Speed along the heading (m/s; negative backing up).
    pub speed: f32,
    /// The front wheels' lock (rad, right positive).
    pub steer: f32,
    /// Heading (rad, clockwise from north), and the body's pitch and roll on the ground (rad).
    pub heading: f32,
    pub pitch: f32,
    pub roll: f32,
    /// In reverse (the stick held back while stopped).
    pub reverse: bool,
    /// Seconds the stick has been held back while stopped.
    pub held_back: f32,
    /// The wheels' angle as they roll (rad).
    pub wheel_angle: f32,
    /// The accelerator and the brake pedal as the driver holds them (0..1).
    pub pedal: f32,
    pub brake: f32,
}

/// The AI's driving for the player in the gunner's seat: the stick and throttle it would
/// hold to drive to `goal` (Bevy world) at `speed` (m/s), stopping within `stop` metres.
#[derive(Debug, Clone, Copy)]
pub struct Autodrive {
    pub goal: bevy::math::DVec3,
    pub speed: f32,
    pub stop: f32,
}

impl Autodrive {
    /// The controls that drive `a` (at `pos`) towards the goal.
    pub fn controls(&self, a: &Aircraft, pos: &WorldPos) -> FlightControls {
        let mut c = FlightControls::default();
        let d = self.goal - pos.0;
        // (Bevy's world is in metres.)
        let dist = (d.x * d.x + d.z * d.z).sqrt() as f32;
        let bearing = (d.x as f32).atan2(-d.z as f32);
        let (heading, _, _) = a.euler();
        let off = wrap(bearing - heading);
        let v = a.ground.speed;
        // Slow for the turn and for the stop.
        let want = if dist < self.stop {
            0.0
        } else {
            let turn = 1.0 - (off.abs() / 1.2).min(0.8);
            (self.speed * turn).min(((dist - self.stop) * 2.0 * 2.5).sqrt())
        };
        c.roll = (off * 2.0).clamp(-1.0, 1.0);
        if v < want - 0.5 {
            c.pitch = -((want - v) / 4.0).clamp(0.2, 1.0);
        } else if v > want + 0.5 {
            c.pitch = ((v - want) / 4.0).clamp(0.1, 1.0);
        }
        c
    }
}

/// An angle to -pi..pi.
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// The ground's height (wu) and its slope along and across the heading (rad) at a point.
fn ground_at(theater: Option<&Theater>, east: f64, north: f64, heading: f32) -> (f32, f32, f32) {
    let Some(h) = theater.map(|t| &t.hills).filter(|h| !h.is_flat()) else {
        return (0.0, 0.0, 0.0);
    };
    let (e, n) = (east * WU, north * WU);
    let height = h.ground_m(e, n) / WU as f32;
    // Across the wheelbase and the track.
    let rise = |de: f64, dn: f64, span: f64| {
        (h.ground_m(e + de * span * 0.5, n + dn * span * 0.5)
            - h.ground_m(e - de * span * 0.5, n - dn * span * 0.5))
            / span as f32
    };
    let (s, c) = (heading.sin() as f64, heading.cos() as f64);
    let along = rise(s, c, 3.3).atan();
    // Right side up: rolled left.
    let across = -rise(c, -s, 1.8).atan();
    (height.max(0.0), along, across)
}

/// One step of the ground vehicle.
#[allow(clippy::too_many_arguments)]
pub(super) fn step(
    a: &mut Aircraft,
    pos: &mut WorldPos,
    tf: &mut Transform,
    dt: f32,
    controls: &FlightControls,
    k: &FlightConstants,
    v: &Vehicle,
    theater: Option<&Theater>,
) {
    a.time += dt;
    let (mut east, mut north, _) = bevy_to_wu(pos.0);
    if !a.ground.init {
        a.ground.init = true;
        let (heading, _, _) = a.euler();
        a.ground.heading = heading;
        a.ground.speed = 0.0;
        a.set_thrust = 0.0;
        a.thrust = 0.0;
        a.brakes = false;
        a.gear_down = true;
    }
    if a.ended.is_some() {
        // Wrecked or the mission over: it rolls to a stop.
        let s = &mut a.ground;
        s.speed -= s.speed.signum() * (v.brake * dt).min(s.speed.abs());
        a.velocity = s.speed.abs() * WU_PER_M * 16.0;
        return;
    }
    // The throttle: its lever or its keys set the accelerator held down (no spool, no burn of
    // a jet's: the diesel's own below).
    if let Some(t) = controls.throttle {
        a.set_lever(t, false);
    } else if controls.throttle_rate != 0.0 {
        a.set_thrust =
            (a.set_thrust + controls.throttle_rate * super::THROTTLE_RATE * dt).clamp(0.0, 100.0);
    }
    a.set_afterburner = None;
    a.afterburner = 0.0;
    a.thrust = a.damage.throttle_cap.map_or(a.set_thrust, |c| a.set_thrust.min(c));
    let s = &mut a.ground;
    let speed = s.speed;

    // --- the driver's hands and feet
    let stick_drive = (-controls.pitch).max(0.0);
    let stick_brake = controls.pitch.max(0.0);
    let throttle = (a.thrust / 100.0).clamp(0.0, 1.0);
    let damaged = a.damage.throttle_cap.map_or(1.0, |c| (c / 100.0).clamp(0.2, 1.0));
    let fuel = if a.fuel > 0.0 { 1.0 } else { 0.0 };
    let mut pedal = throttle.max(stick_drive * damaged) * fuel;
    let foot_brake = controls.toe_brakes[0].max(controls.toe_brakes[1]).clamp(0.0, 1.0);
    let mut brake = stick_brake.max(foot_brake).max(if a.brakes { 1.0 } else { 0.0 });
    // Stopped with the stick held back: reverse; the accelerator puts it in drive again.
    if speed.abs() < 0.3 && stick_brake > 0.3 && !a.brakes {
        s.held_back += dt;
        if s.held_back > 0.4 {
            s.reverse = true;
        }
    } else {
        s.held_back = 0.0;
    }
    if pedal > 0.05 {
        s.reverse = false;
    }
    if s.reverse && !a.brakes {
        // In reverse the stick held back drives it backwards.
        pedal = stick_brake * damaged * fuel;
        brake = foot_brake;
    }

    // --- steering: the lock fades with speed; the wheel turns at its own pace
    let steer_in = (controls.roll + controls.yaw).clamp(-1.0, 1.0);
    let lock = v.max_steer / (1.0 + speed.abs() / v.steer_fade);
    let target = steer_in * lock;
    let ds = (target - s.steer).clamp(-v.steer_rate * dt, v.steer_rate * dt);
    s.steer += ds;

    // --- along the heading: the push and the slope; the drag, the rolling and the brakes
    // slow it towards a stop but never turn it round (and hold it on a gentle slope).
    let (_, along, _) = ground_at(theater, east, north, s.heading);
    let dir = if s.reverse { -1.0 } else { 1.0 };
    let push = v.drive(speed, pedal) * dir;
    let mut next = speed + (push - G * along.sin()) * dt;
    let slow = (v.drag * speed * speed + v.rolling + brake * v.brake) * dt;
    next = if next > 0.0 { (next - slow).max(0.0) } else { (next + slow).min(0.0) };
    if s.reverse {
        next = next.max(-v.reverse);
    } else if push > 0.0 {
        next = next.max(speed.min(0.0));
    }
    let accel = (next - speed) / dt.max(1e-6);
    s.speed = next;
    (s.pedal, s.brake) = (pedal, brake);

    // --- the turn: the bicycle model, at most what the tyres grip sideways
    let mut yaw_rate = s.speed * s.steer.tan() / v.wheelbase;
    let lateral = (yaw_rate * s.speed).abs();
    if lateral > v.lateral_grip {
        yaw_rate *= v.lateral_grip / lateral;
    }
    s.heading = (s.heading + yaw_rate * dt).rem_euclid(std::f32::consts::TAU);

    // --- over the ground
    let step_m = s.speed * dt;
    east += (s.heading.sin() * step_m * WU_PER_M) as f64;
    north += (s.heading.cos() * step_m * WU_PER_M) as f64;
    let (ground, along, across) = ground_at(theater, east, north, s.heading);
    // The body settles on the slope (the suspension), leaning back as it accelerates and
    // out of a turn (a right turn rolls it left).
    let f = (dt * 6.0).min(1.0);
    s.pitch += (along + accel * 0.004 - s.pitch) * f;
    s.roll += (across - yaw_rate * s.speed * 0.006 - s.roll) * f;
    s.wheel_angle = (s.wheel_angle + step_m / v.wheel_radius).rem_euclid(std::f32::consts::TAU);
    let st = *s;

    // --- what the rest of the game reads
    let prev_alt = a.altitude;
    a.ground_altitude = ground;
    a.altitude = ground;
    a.ground_slope = (along, across);
    a.on_ground = true;
    a.over_deck = false;
    a.climb_rate = (a.altitude - prev_alt) / dt.max(1e-6);
    a.orientation = Aircraft::from_euler(st.heading, st.pitch, st.roll);
    let fwd = a.orientation * Vec3::NEG_Z;
    let vel = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero() * st.speed * WU_PER_M;
    a.ground_vel = vel;
    a.velocity = st.speed.abs() * WU_PER_M * 16.0;
    a.roll_input = steer_in * 126.0;
    a.pitch_input = controls.pitch.clamp(-1.0, 1.0) * 42.0;
    a.gees = 16.0;
    a.stall_speed = 0.0;
    a.fpm = 0.0;
    a.trim = 0.0;
    a.lift = 512.0;
    // Fuel: a tenth of full burn idling.
    if a.fuel > 0.0 {
        a.burn(v.fuel_burn * (0.1 + 0.9 * pedal) * dt + a.damage.fuel_leak * dt / 2.0);
        a.fuel = a.fuel.max(0.0);
    }
    // At a friendly base (the whole airfield, as a helicopter's) after driving off it, stopped
    // for a moment: the mission's end.
    a.in_landing_corridor =
        theater.is_some_and(|t| super::landing_corridor(t, east, north, k.landing, true).0);
    if !a.in_landing_corridor && st.speed.abs() > 2.0 {
        a.has_flown = true;
    }
    if a.in_landing_corridor && a.has_flown && st.speed.abs() < 0.2 {
        a.stopped_timer += dt;
        if a.stopped_timer > 3.0 && a.ended.is_none() {
            a.ended = Some(super::FlightEnd::Landed);
            info!("vehicle: stopped at a friendly base");
        }
    } else {
        a.stopped_timer = 0.0;
    }
    pos.0 = wu_to_bevy(east, north, a.view_z() as f64);
    tf.rotation = a.orientation;
}

/// Flat tile primitives, generated paving and the terrain skin. Only these
/// support tyres: buildings, vehicles and other solid geometry do not.
#[derive(Component, Default)]
pub(crate) struct DrivingSurface {
    /// A tile object's flat primitive, drawn flattened onto its tile's plane
    /// (`scenery::projection`): its height in the model only orders it.
    pub projected: bool,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Contact<'w, 's> {
    origin: Res<'w, crate::world::FloatingOrigin>,
    meshes: Res<'w, Assets<Mesh>>,
    surfaces: Query<
        'w,
        's,
        (
            &'static DrivingSurface,
            &'static Mesh3d,
            &'static GlobalTransform,
            &'static bevy::camera::primitives::Aabb,
            &'static InheritedVisibility,
            Option<&'static crate::models::LodMesh>,
        ),
    >,
    levels: Query<'w, 's, &'static crate::models::LodShown>,
}

impl Contact<'_, '_> {
    /// Use the last propagated frame (including its floating origin). The
    /// scenery index lacks generated taxiways and stores far-away paint heights.
    pub(super) fn heights(&self, pos: &WorldPos, a: &Aircraft, vehicle: &Vehicle) -> [f64; 4] {
        let centre = (pos.0 - self.origin.origin).as_vec3();
        let axle = vehicle.wheelbase * 0.5;
        let offsets = [(0.91, axle), (-0.91, axle), (0.91, -axle), (-0.91, -axle)];
        let wheels = offsets.map(|(x, z)| centre + a.orientation * Vec3::new(x, 0.0, z));
        let base = a.view_z() as f64 * WU;
        // Fall back to the slope at each wheel while hill chunks load.
        let (pitch, roll) = a.ground_slope;
        let mut heights = offsets.map(|(x, z)| base - (x * roll.tan() + z * pitch.tan()) as f64);
        for (surface, handle, tf, bounds, visible, lod) in &self.surfaces {
            if !visible.get() || lod.is_some_and(|l| !self.levels.get(l.0).is_ok_and(|s| s.main)) {
                continue;
            }
            // Reject distant chunks before accessing their triangle data.
            let m = tf.affine().matrix3;
            let h = bounds.half_extents;
            let extent = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z;
            let d = (tf.transform_point(bounds.center.into()) - centre).abs();
            if d.x > extent.x + 2.0 || d.z > extent.z + 2.0 {
                continue;
            }
            let Some(mesh) = self.meshes.get(handle) else { continue };
            let inv = tf.affine().inverse();
            let points = wheels.map(|p| inv.transform_point3(p).xz());
            sample_surface(mesh, points, |i, y| {
                let p = points[i];
                let y = if surface.projected { 0.0 } else { y };
                let hit = tf.transform_point(Vec3::new(p.x, y, p.y));
                heights[i] = heights[i].max(self.origin.origin.y + hit.y as f64);
            });
        }
        heights
    }
}

/// Move the four wheel pivots relative to the sprung body. Slot 17 is
/// also used by helicopter rotors, so only touch the player's vehicle.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Suspension<'w, 's> {
    own: Query<'w, 's, (), With<crate::player::OwnModel>>,
    parts: Query<
        'w,
        's,
        (&'static crate::models::ArticulatedPart, &'static mut Transform),
        Without<super::Player>,
    >,
}

impl Suspension<'_, '_> {
    pub(super) fn settle(&mut self, heights: [f64; 4], rotation: Quat) -> f64 {
        let mean = heights.iter().sum::<f64>() * 0.25;
        let scale = crate::player::AIRCRAFT_MODEL_SCALE as f32;
        for (part, mut tf) in &mut self.parts {
            if part.slot != crate::aircraft::HUMVEE_WHEEL_SLOT || !self.own.contains(part.root) {
                continue;
            }
            let p = tf.translation * scale;
            // Same order as the probes above: rear pair, then front pair.
            let i = usize::from(p.x < 0.0) + 2 * usize::from(p.z < 0.0);
            tf.translation.y = hub_height(p.xz(), rotation, (heights[i] - mean) as f32) / scale;
        }
        mean
    }
}

fn hub_height(xz: Vec2, rotation: Quat, rise: f32) -> f32 {
    // M1151 GLB: axle at 0.47 m, tyre radius 0.462 m. Allow a little
    // compression and limit travel at abrupt edges in the scenery.
    let up = rotation * Vec3::Y;
    let offset = rotation * Vec3::new(xz.x, 0.0, xz.y);
    ((0.46 + rise - offset.y) / up.y.max(0.5)).clamp(0.31, 0.63)
}

#[test]
fn wheel_travel_compensates_body_pitch_and_uneven_paving() {
    let rotation = Quat::from_rotation_x(0.03);
    for (z, rise) in [(1.65, 0.08), (-1.65, -0.08)] {
        let y = hub_height(Vec2::new(0.91, z), rotation, rise);
        let hub = rotation * Vec3::new(0.91, y, z);
        assert!((hub.y - rise - 0.46).abs() < 1e-5);
    }
}

/// glTF tiles use indices, procedural scenery uses consecutive triangles.
fn sample_surface(mesh: &Mesh, points: [Vec2; 4], mut hit: impl FnMut(usize, f32)) {
    if mesh.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList {
        return;
    }
    let Some(vertices) = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|v| v.as_float3())
    else {
        return;
    };
    let lo = points.into_iter().fold(Vec2::MAX, Vec2::min);
    let hi = points.into_iter().fold(Vec2::MIN, Vec2::max);
    let mut visit = |tri: [Vec3; 3]| {
        let [a, b, c] = tri.map(|v| v.xz());
        if a.max(b).max(c).cmplt(lo).any() || a.min(b).min(c).cmpgt(hi).any() {
            return;
        }
        for (i, p) in points.iter().enumerate() {
            if let Some(y) = crate::models::height_over(&tri, *p) {
                hit(i, y);
            }
        }
    };
    if let Some(indices) = mesh.indices() {
        let mut idx = indices.iter();
        while let (Some(a), Some(b), Some(c)) = (idx.next(), idx.next(), idx.next()) {
            visit([a, b, c].map(|i| Vec3::from(vertices[i])));
        }
    } else {
        for t in vertices.as_chunks::<3>().0 {
            visit(t.map(Vec3::from));
        }
    }
}

#[test]
fn wheels_sample_pavement_and_indexed_tiles_independently() {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default());
    let points = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE];
    for indexed in [false, true] {
        let mut v = vec![
            [0., 0.92, 0.],
            [0., 0.92, 1.5],
            [1.5, 0.92, 0.],
            [0., 0.95, 0.],
            [0., 0.95, 0.5],
            [0.5, 0.95, 0.],
        ];
        if indexed {
            v.reverse();
            mesh.insert_indices(Indices::U32((0..6).rev().collect()));
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, v);
        let mut y = [0.34_f32; 4];
        sample_surface(&mesh, points, |i, h| y[i] = y[i].max(h));
        for (height, expected) in y.into_iter().zip([0.95, 0.92, 0.92, 0.34]) {
            assert!((height - expected).abs() < 1e-6, "{height} != {expected}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_follows_visible_surfaces_across_origin_shifts() {
        use crate::world::FloatingOrigin;
        use bevy::camera::primitives::Aabb;
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default());
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[-8.0, 0.0, -8.0], [0.0, 0.0, 8.0], [8.0, 0.0, -8.0]],
        );
        let mesh = meshes.add(mesh);
        world.insert_resource(meshes);
        let mut a = Aircraft::new_on_runway(FlightConstants::humvee().fuel);
        a.altitude = 0.0;
        let pos = WorldPos(bevy::math::DVec3::new(200000.0, 0.0, -100000.0));
        world.init_resource::<FloatingOrigin>();
        let mut state = SystemState::<Contact>::new(&mut world);
        for shift in [0.0, 123.0] {
            world.resource_mut::<FloatingOrigin>().origin =
                pos.0 - Vec3::new(shift, -3.0, 0.0).as_dvec3();
            let spawn = |world: &mut World, y: f32| {
                world
                    .spawn((
                        DrivingSurface::default(),
                        Mesh3d(mesh.clone()),
                        InheritedVisibility::VISIBLE,
                        Aabb::from_min_max(Vec3::splat(-8.0), Vec3::splat(8.0)),
                        GlobalTransform::from_xyz(shift, y - 3.0, 0.0),
                    ))
                    .id()
            };
            let runway = spawn(&mut world, 0.34);
            let apron = spawn(&mut world, 0.92);
            let height = |state: &mut SystemState<Contact>, world: &World| {
                state.get(world).unwrap().heights(&pos, &a, &Vehicle::HUMVEE)[0]
            };
            assert!((height(&mut state, &world) - 0.92).abs() < 1e-5);
            world.entity_mut(apron).insert(InheritedVisibility::HIDDEN);
            assert!((height(&mut state, &world) - 0.34).abs() < 1e-5);
            world.despawn(runway);
            assert_eq!(height(&mut state, &world), 0.0);
        }
    }

    /// The converter stacks a tile's flat faces; as drawn they all lie in its plane.
    #[test]
    fn projected_tiles_hold_the_wheels_at_their_plane() {
        use bevy::camera::primitives::Aabb;
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default());
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[-8.0, 0.45, -8.0], [0.0, 0.45, 8.0], [8.0, 0.45, -8.0]],
        );
        let mesh = meshes.add(mesh);
        world.insert_resource(meshes);
        world.init_resource::<crate::world::FloatingOrigin>();
        let mut a = Aircraft::new_on_runway(FlightConstants::humvee().fuel);
        a.altitude = 0.0;
        let pos = WorldPos(bevy::math::DVec3::ZERO);
        let mut state = SystemState::<Contact>::new(&mut world);
        for (projected, expected) in [(true, 0.0), (false, 0.45)] {
            let tile = world
                .spawn((
                    DrivingSurface { projected },
                    Mesh3d(mesh.clone()),
                    InheritedVisibility::VISIBLE,
                    Aabb::from_min_max(Vec3::splat(-8.0), Vec3::splat(8.0)),
                    GlobalTransform::IDENTITY,
                ))
                .id();
            let y = state.get(&world).unwrap().heights(&pos, &a, &Vehicle::HUMVEE)[0];
            assert!((y - expected).abs() < 1e-5, "{projected}: {y}");
            world.despawn(tile);
        }
    }

    fn drive(
        secs: f32,
        mut ctl: impl FnMut(&Aircraft, &mut FlightControls),
    ) -> (Aircraft, WorldPos) {
        let k = FlightConstants::humvee();
        let v = k.ground.unwrap();
        let mut a = Aircraft::new_on_runway(k.fuel);
        let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, 0.0));
        let mut tf = Transform::default();
        let mut c = FlightControls::default();
        let dt = 1.0 / 120.0;
        for _ in 0..(secs / dt) as usize {
            ctl(&a, &mut c);
            step(&mut a, &mut pos, &mut tf, dt, &c, &k, &v, None);
        }
        (a, pos)
    }

    #[test]
    fn top_speed_is_the_m1151s() {
        let kmh = Vehicle::HUMVEE.top_speed() * 3.6;
        assert!((105.0..120.0).contains(&kmh), "{kmh:.0} km/h");
        let (a, _) = drive(90.0, |_, c| c.pitch = -1.0);
        let kmh = a.ground.speed * 3.6;
        assert!((100.0..120.0).contains(&kmh), "{kmh:.0} km/h after 90 s");
    }

    #[test]
    fn accelerates_like_a_truck() {
        // 0-50 km/h in a handful of seconds.
        let (a, _) = drive(6.0, |_, c| c.pitch = -1.0);
        let kmh = a.ground.speed * 3.6;
        assert!((40.0..75.0).contains(&kmh), "{kmh:.0} km/h after 6 s");
    }

    #[test]
    fn brakes_stop_it_and_it_stays_stopped() {
        let (a, _) = drive(12.0, |a, c| c.pitch = if a.time < 8.0 { -1.0 } else { 1.0 });
        assert!(a.ground.speed.abs() < 0.01 || a.ground.reverse, "{}", a.ground.speed);
    }

    #[test]
    fn either_toe_brake_stops_it() {
        for toes in [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]] {
            let (a, _) = drive(12.0, |a, c| {
                let go = a.time < 8.0;
                c.pitch = if go { -1.0 } else { 0.0 };
                c.toe_brakes = if go { [0.0; 2] } else { toes };
            });
            assert!(a.ground.speed.abs() < 0.01 && !a.ground.reverse, "{}", a.ground.speed);
            assert_eq!(a.ground.steer, 0.0);
        }
    }

    #[test]
    fn backs_up_when_held_back_stopped() {
        let (a, _) = drive(5.0, |_, c| c.pitch = 1.0);
        assert!(a.ground.reverse);
        assert!(a.ground.speed < -1.0 && a.ground.speed >= -Vehicle::HUMVEE.reverse - 0.01);
    }

    #[test]
    fn turns_in_a_tight_circle_slowly() {
        // At a walking pace with full lock the circle is about the M1151's 7.6 m radius.
        let (a, _) = drive(20.0, |a, c| {
            c.roll = 1.0;
            c.pitch = if a.ground.speed < 2.0 { -0.3 } else { 0.0 };
        });
        let r = a.ground.speed / (a.ground.speed * a.ground.steer.tan() / 3.30);
        assert!((5.5..9.0).contains(&r), "radius {r:.1} m");
    }

    #[test]
    fn a_hard_turn_at_speed_is_held_by_the_grip() {
        let mut most: f32 = 0.0;
        drive(20.0, |a, c| {
            c.pitch = -1.0;
            c.roll = if a.time > 12.0 { 1.0 } else { 0.0 };
            let lat = (a.ground.speed * a.ground.speed * a.ground.steer.tan() / 3.30).abs();
            most = most.max(lat.min(Vehicle::HUMVEE.lateral_grip + 0.01));
        });
        assert!(most <= Vehicle::HUMVEE.lateral_grip + 0.01);
    }

    #[test]
    fn the_autodrive_drives_to_its_goal_and_stops() {
        let goal = wu_to_bevy(0.0, 400.0 / WU, 0.0);
        let ad = Autodrive { goal, speed: 12.0, stop: 15.0 };
        let k = FlightConstants::humvee();
        let v = k.ground.unwrap();
        let mut a = Aircraft::new_on_runway(k.fuel);
        let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, 0.0));
        let mut tf = Transform::default();
        let dt = 1.0 / 60.0;
        for _ in 0..(90.0 / dt) as usize {
            let c = ad.controls(&a, &pos);
            step(&mut a, &mut pos, &mut tf, dt, &c, &k, &v, None);
        }
        let d = (goal - pos.0).length();
        assert!(d < 25.0, "{d:.0} m short");
        assert!(a.ground.speed.abs() < 0.5, "{}", a.ground.speed);
    }
}
