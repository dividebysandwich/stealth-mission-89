//! The AI pilot takes off while the player sits in the aircraft's other seat (the gunner's,
//! the RIO's, the bombardier/navigator's, the weapon systems officer's), the aircraft still on
//! the runway, the deck or the pad where it started. Without it the aircraft sat there until he
//! went back to the pilot's seat to take off himself.
//!
//! - Started on the apron (not lined up on a runway), a jet first taxies out: along the
//!   scenery's taxiway to the nearer runway end and onto the runway's centreline, at a taxi's
//!   pace (slower into the turns), steering on the nose wheel.
//! - A jet (and the gunship): flaps down, brakes off, take-off power (a little afterburner where
//!   it has one), the nose wheel steering it down the runway on the heading it started on (a
//!   carrier's catapult throws it off); the nose up past the stall speed, then the autopilot
//!   climbs it straight ahead on a path angle (shallower while it is slow), the gear up once it
//!   climbs clear of the ground, the flaps up once high and fast enough. At `CRUISE_AGL` it
//!   hands over to `gunner::orbit`, which flies on along the route.
//! - A helicopter: the collective a little over the hover's, held level on its heading, the
//!   auto-hover taking it once clear of the ground; it climbs in the hover to `HELI_LIFT`, then
//!   the autopilot flies on to the waypoint at `HELI_CRUISE` over the ground (the retractable
//!   gear up).
//!
//! Taking the pilot's seat back hands the controls back at once.

use bevy::prelude::*;

use crate::flight::{AB_DETENT, AB_GAP, Aircraft, FlightSystems, Player};
use crate::input::FlightControls;
use crate::world::{WorldPos, bevy_to_wu};

pub struct CrewTakeoffPlugin;

impl Plugin for CrewTakeoffPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrewTakeoff>().add_systems(
            Update,
            take_off
                .after(crate::input::InputSystemsSet)
                .after(crate::script::ScriptSet)
                .before(FlightSystems)
                .run_if(in_state(crate::settings::AppState::Flight)),
        );
    }
}

/// The AI pilot's take-off under way.
#[derive(Resource, Default)]
pub struct CrewTakeoff {
    phase: Option<Phase>,
    /// The heading it started the roll on (rad).
    heading: f32,
    /// Taxiing out: the route to the runway (ground metres) and the point of it steered for.
    route: Vec<bevy::math::DVec2>,
    leg: usize,
    /// The stick, pedals and throttle the AI holds: `flight::step_flight` flies with them in
    /// place of the gunner seat's parked controls.
    pub controls: Option<FlightControls>,
    /// A ground vehicle's autopilot: the driver has let go of the controls since he engaged it
    /// (taking them again ends it).
    hands_off: bool,
    logged: f32,
}

impl CrewTakeoff {
    /// The AI takes off: `gunner::orbit` leaves the aircraft to it.
    pub fn active(&self) -> bool {
        self.phase.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// From the apron along the taxiway onto the runway.
    Taxi,
    /// Down the runway (or on the catapult), rotating at the end of it.
    Roll,
    /// Off the ground, climbing out on the autopilot.
    Climb,
    /// A helicopter lifting off.
    Lift,
    /// In the hover, climbing.
    Hover,
    /// A ground vehicle's driver: on to the waypoint (`flight::ground::Autodrive`).
    Drive,
}

/// The AI driver drives this fast (m/s, ~45 km/h) and stops this short of the waypoint (m).
const DRIVE_SPEED: f32 = 12.5;
const DRIVE_STOP: f32 = 25.0;
/// The wheel or a pedal moved this far takes the driving back from the autopilot.
const HANDS_ON: f32 = 0.25;

/// The nose comes up at this much over the stall speed, to this pitch (rad), by the stick at
/// this gain (per rad).
const ROTATE_MARGIN: f32 = 1.1;
const ROTATE_PITCH: f32 = 0.22;
const PITCH_GAIN: f32 = 5.0;
/// Nose wheel steering by the pedals, per rad off the heading.
const STEER_GAIN: f32 = 4.0;
/// Taxiing: this fast (kt), this slow into a turn of more than `TAXI_TURN` (rad) within
/// `TAXI_SLOW_M` of it; a point of the route is passed this close (m); the throttle lever at
/// `TAXI_IDLE` plus this much per knot short of the speed (at most `TAXI_MOST`).
const TAXI_KT: f32 = 14.0;
const TAXI_TURN_KT: f32 = 6.0;
const TAXI_TURN: f32 = 0.7;
const TAXI_SLOW_M: f64 = 45.0;
const TAXI_PASS_M: f64 = 10.0;
const TAXI_IDLE: f32 = 0.15;
const TAXI_GAIN: f32 = 0.04;
const TAXI_MOST: f32 = 0.55;
/// Airborne once this high over the ground (altitude units): the autopilot climbs it then.
const AIRBORNE: f32 = 10.0;
/// The climb's path angle (rad): the full one from `CLIMB_FAST` times the (1 g) stall speed,
/// less of it under, none at `CLIMB_SLOW` times it: there it flies level and gathers speed (a
/// weak jet, flaps down, would otherwise settle into a climb just over the stall, with no
/// margin left for a turn).
const CLIMB_GAMMA: f32 = 0.10;
const CLIMB_SLOW: f32 = 1.2;
const CLIMB_FAST: f32 = 1.7;
/// Off the runway it first climbs at `CLEAR_GAMMA` (rad) to `CLEAR_AGL` over the ground
/// (altitude units, 120 m: over the trees and buildings past the runway's end), easing into the
/// climb above over as much again; less of it under `CLEAR_MARGIN` times the stall speed, none
/// at `CLEAR_SLOWEST` times it (it keeps its speed).
const CLEAR_GAMMA: f32 = 0.14;
const CLEAR_AGL: f32 = 250.0;
const CLEAR_MARGIN: f32 = 1.35;
const CLEAR_SLOWEST: f32 = 1.2;
/// It turns towards the waypoint only this much faster than the (1 g) stall.
const TURN_MARGIN: f32 = 1.3;
/// The gear goes up once this high over the ground (altitude units).
const GEAR_UP_AGL: f32 = 30.0;
/// The flaps go up once this high over the ground (altitude units) and this much faster than the
/// stall with them down (the clean wing's stall is up to a third higher).
const FLAPS_UP_AGL: f32 = 200.0;
const FLAPS_UP_MARGIN: f32 = 1.6;
/// It turns from the runway's heading towards the waypoint once this high (altitude units).
const TURN_AGL: f32 = 400.0;
/// It hands over to the cruise at this height over the ground (altitude units).
const CRUISE_AGL: f32 = 1500.0;
/// The share of the afterburner it takes off with, where it has one (climbing out at full dry
/// thrust).
const TAKEOFF_AB: f32 = 0.3;
/// A helicopter climbs in the hover to this height over the ground, then cruises on at the
/// second (altitude units).
const HELI_LIFT: f32 = 50.0;
const HELI_CRUISE: f32 = 120.0;

#[allow(clippy::too_many_arguments)]
pub(crate) fn take_off(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    k: Res<crate::flight::FlightConstants>,
    manning: Option<Res<crate::station::Manning>>,
    waypoints: Res<crate::hud::Waypoints>,
    landing: Res<crate::crew_landing::CrewLanding>,
    mut gunner: ResMut<crate::gunner::GunnerState>,
    mut takeoff: ResMut<CrewTakeoff>,
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    input: Res<FlightControls>,
    mut player: Query<(&mut Aircraft, &WorldPos), With<Player>>,
) {
    let Ok((mut a, pos)) = player.single_mut() else { return };
    // The driver's own autopilot (a ground vehicle's): until he takes the wheel or the pedals
    // again, or there is no waypoint to drive to.
    if let Some(v) = k.ground.filter(|_| manning.is_none() && a.autopilot()) {
        let held = hands_on(&input);
        takeoff.hands_off |= !held;
        if a.ended.is_none()
            && !a.damage.autopilot_failed
            && !(held && takeoff.hands_off)
            && waypoints.target().is_some()
        {
            takeoff.phase = Some(Phase::Drive);
            drive(&mut a, pos, &waypoints, &v, &mut takeoff);
            return;
        }
        a.autopilot_alt = 0.0;
    }
    let own = manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner());
    let able = own
        && settings.aircraft.crew_seat()
        && a.ended.is_none()
        && !a.damage.autopilot_failed
        && !landing.active();
    if !able {
        if takeoff.active() {
            // The pilot's seat taken back (or the autopilot gone): his to fly.
            *takeoff = CrewTakeoff::default();
            a.glide = None;
            if a.orbit.take().is_some() {
                a.autopilot_alt = 0.0;
            }
        }
        return;
    }
    // A ground vehicle: the AI drives to the waypoint and stops there, wherever it is.
    if let Some(v) = k.ground {
        if !takeoff.active() {
            info!("crew takeoff: driving");
            *takeoff = CrewTakeoff { phase: Some(Phase::Drive), ..default() };
        }
        drive(&mut a, pos, &waypoints, &v, &mut takeoff);
        return;
    }
    if !takeoff.active() {
        // Only from where the sortie started: not after a landing; on a cold start once the
        // engines run and the rotor turns at full speed (`cold`).
        if !a.on_ground || a.has_flown || !a.engine_running() || a.rotor_drive.is_some() {
            return;
        }
        let (heading, ..) = a.euler();
        let heli = k.heli.is_some();
        info!(
            "crew takeoff: {} heading {:.0}",
            if heli { "lift" } else { "roll" },
            heading.to_degrees()
        );
        let pilot = crate::crew_orders::Role::Pilot.name();
        chatter.crew(&pilot, stealth_i18n::Text::new("crew-say-taking-off"));
        *takeoff = CrewTakeoff {
            phase: Some(if heli { Phase::Lift } else { Phase::Roll }),
            heading,
            ..default()
        };
        // Off the runway (on the apron, a carrier's deck aside): it taxies out first.
        let at = bevy::math::DVec2::new(pos.0.x, -pos.0.z);
        if !heli
            && a.catapult.is_none()
            && let Some(s) = scenery.as_deref()
            && !s.on_runway_lined_up(at, heading as f64)
            && let Some((route, dir)) = s.taxi_route(at)
        {
            info!("crew takeoff: taxiing out ({} points)", route.len());
            takeoff.phase = Some(Phase::Taxi);
            takeoff.route = route;
            takeoff.heading = dir.x.atan2(dir.y) as f32;
        }
    }
    let agl = a.altitude - a.ground_altitude;
    match &k.heli {
        Some(r) => helicopter(&mut a, &k, r, &mut takeoff, &mut gunner),
        None => {
            let lever = match takeoff.phase {
                Some(Phase::Roll) if k.afterburner() => {
                    AB_DETENT + AB_GAP + TAKEOFF_AB * (1.0 - AB_DETENT - AB_GAP)
                }
                Some(Phase::Climb) if k.afterburner() && agl < 2.0 * CLEAR_AGL => {
                    AB_DETENT + AB_GAP + TAKEOFF_AB * (1.0 - AB_DETENT - AB_GAP)
                }
                _ if k.afterburner() => AB_DETENT,
                _ => 1.0,
            };
            jet(&mut a, pos, &waypoints, lever, &mut takeoff, &mut gunner);
        }
    }
    takeoff.logged -= time.delta_secs();
    if takeoff.logged <= 0.0 && std::env::var_os("SM89_TAKEOFF_LOG").is_some() {
        takeoff.logged = 1.0;
        info!(
            "takeoff {:?} agl {:.0} kt {:.0} stall {:.0} pitch {:.1} gear {} flaps {} glide {:?} \
             ap {:.0} ground {}",
            takeoff.phase,
            agl,
            a.knots(),
            a.stall_speed / 27.0,
            a.euler().1.to_degrees(),
            a.gear_down,
            a.flaps,
            a.glide.map(|g| g.to_degrees()),
            a.autopilot_alt,
            a.on_ground
        );
    }
}

/// The driver steers or works the pedals himself.
fn hands_on(c: &FlightControls) -> bool {
    let [left, right] = c.toe_brakes;
    c.throttle_rate != 0.0
        || [c.roll, c.pitch, c.yaw, left, right].iter().any(|v| v.abs() > HANDS_ON)
}

/// A ground vehicle's AI driver, one frame: to the current waypoint, stopping there (no
/// waypoint: it stays where it is).
fn drive(
    a: &mut Aircraft,
    pos: &WorldPos,
    waypoints: &crate::hud::Waypoints,
    v: &crate::flight::ground::Vehicle,
    takeoff: &mut CrewTakeoff,
) {
    // Keep the player's parking brake engaged when switching to the turret.
    // With no waypoint park until released, never pull back into reverse.
    let target = waypoints.target();
    a.brakes |= target.is_none();
    takeoff.controls = Some(match target {
        Some(w) if !a.brakes => crate::flight::ground::Autodrive {
            goal: crate::world::wu_to_bevy(w.east, w.north, 0.0),
            speed: DRIVE_SPEED.min(v.top_speed() * 0.8),
            stop: DRIVE_STOP,
        }
        .controls(a, pos),
        _ => FlightControls::default(),
    });
    // The hand throttle in: the driver's was held down when he let go.
    if let Some(c) = &mut takeoff.controls {
        c.throttle = Some(0.0);
    }
}

/// Flies a jet's take-off one frame.
fn jet(
    a: &mut Aircraft,
    pos: &WorldPos,
    waypoints: &crate::hud::Waypoints,
    lever: f32,
    takeoff: &mut CrewTakeoff,
    gunner: &mut crate::gunner::GunnerState,
) {
    let (h, p, _) = a.euler();
    let agl = a.altitude - a.ground_altitude;
    // The stall speed in level flight (the aircraft's own is at the load it pulls now).
    let stall = a.stall_speed / 27.0 / (a.gees / 16.0).max(1.0).sqrt();
    if takeoff.phase == Some(Phase::Taxi) {
        let at = bevy::math::DVec2::new(pos.0.x, -pos.0.z);
        while takeoff.route.get(takeoff.leg).is_some_and(|q| q.distance(at) < TAXI_PASS_M) {
            takeoff.leg += 1;
        }
        let Some(&to) = takeoff.route.get(takeoff.leg) else {
            info!("crew takeoff: lined up, rolling");
            takeoff.phase = Some(Phase::Roll);
            return jet(a, pos, waypoints, lever, takeoff, gunner);
        };
        a.gear_down = true;
        a.flaps = true;
        a.autopilot_alt = 0.0;
        let d = to - at;
        let off = wrap(d.x.atan2(d.y) as f32 - h);
        // Slow into a sharp turn at the next point (or the one being turned for).
        let next = takeoff.route.get(takeoff.leg + 1).map(|&q| q - to);
        let corner = next.map_or(0.0, |n| wrap(n.x.atan2(n.y) as f32 - d.x.atan2(d.y) as f32));
        let sharp = off.abs() > TAXI_TURN
            || (corner.abs() > TAXI_TURN && d.length() < TAXI_SLOW_M)
            || next.is_none();
        let want = if sharp { TAXI_TURN_KT } else { TAXI_KT };
        let kt = a.knots();
        a.brakes = kt > want + 3.0;
        let lever = (TAXI_IDLE + (want - kt) * TAXI_GAIN).clamp(0.0, TAXI_MOST);
        let lever = if a.brakes { 0.0 } else { lever };
        takeoff.controls = Some(FlightControls {
            throttle: Some(lever),
            yaw: (off * STEER_GAIN).clamp(-1.0, 1.0),
            ..default()
        });
        return;
    }
    let mut c = FlightControls { throttle: Some(lever), ..default() };
    if takeoff.phase == Some(Phase::Roll) {
        a.brakes = false;
        a.gear_down = true;
        a.flaps = true;
        a.autopilot_alt = 0.0;
        a.glide = None;
        // Down the centre line on the nose wheel, the nose up once fast enough.
        c.yaw = (wrap(takeoff.heading - h) * STEER_GAIN).clamp(-1.0, 1.0);
        if a.catapult.is_none() && stall > 0.0 && a.knots() >= stall * ROTATE_MARGIN {
            c.pitch = ((ROTATE_PITCH - p) * PITCH_GAIN).clamp(-0.3, 1.0);
        }
        if !a.on_ground && agl > AIRBORNE {
            info!("crew takeoff: airborne at {:.0} kt", a.knots());
            takeoff.phase = Some(Phase::Climb);
        }
    }
    if takeoff.phase == Some(Phase::Climb) {
        // Straight ahead until clear, then towards the waypoint (the HUD's bearing is not
        // written while `orbit` is set).
        a.orbit = Some(pos.0);
        let turn = agl > TURN_AGL && a.knots() >= stall * TURN_MARGIN;
        let bearing = match waypoints.target().filter(|_| turn) {
            Some(w) => {
                let (e, n, _) = bevy_to_wu(pos.0);
                ((w.east - e) as f32).atan2((w.north - n) as f32)
            }
            None => takeoff.heading,
        };
        a.waypoint_bearing = crate::flight::to_bam(bearing).rem_euclid(65536.0);
        // The path angle the autopilot flies (`terrain_follow::scan` passes it on).
        a.glide = Some(climb_gamma(agl, a.knots(), stall));
        a.autopilot_alt = crate::flight::view_z(a.ground_altitude + CRUISE_AGL).max(1.0);
        clean_up(a);
        if agl >= CRUISE_AGL && !a.gear_down && !a.flaps {
            // Engaged where it is: `gunner::orbit` cruises on along the route.
            info!("crew takeoff: climbed out at {:.0} kt", a.knots());
            a.glide = None;
            a.orbit = None;
            a.autopilot_alt = a.view_z().max(1.0);
            gunner.route = true;
            *takeoff = CrewTakeoff::default();
            return;
        }
    }
    takeoff.controls = Some(c);
}

/// The path angle (rad) a jet climbs out at `agl` over the ground (altitude units) at `knots`
/// with a stall speed of `stall` knots: steep until clear of what stands past the runway's
/// end, then gathering speed.
fn climb_gamma(agl: f32, knots: f32, stall: f32) -> f32 {
    let speed = knots / stall.max(1.0);
    let fast = ((speed - CLIMB_SLOW) / (CLIMB_FAST - CLIMB_SLOW)).clamp(0.0, 1.0);
    let climb = CLIMB_GAMMA * fast;
    let spare = ((speed - CLEAR_SLOWEST) / (CLEAR_MARGIN - CLEAR_SLOWEST)).clamp(0.0, 1.0);
    let clear = climb.max(CLEAR_GAMMA * spare);
    let above = ((agl - CLEAR_AGL) / CLEAR_AGL).clamp(0.0, 1.0);
    clear + (climb - clear) * above
}

/// Flies a helicopter's take-off one frame.
fn helicopter(
    a: &mut Aircraft,
    k: &crate::flight::FlightConstants,
    r: &crate::flight::heli::Rotor,
    takeoff: &mut CrewTakeoff,
    gunner: &mut crate::gunner::GunnerState,
) {
    use crate::flight::heli;
    let agl = a.altitude - a.ground_altitude;
    if takeoff.phase == Some(Phase::Lift) {
        let mut c = FlightControls::default();
        if heli::lift_off(a, r, takeoff.heading, &mut c) {
            info!("crew takeoff: hovering");
            takeoff.phase = Some(Phase::Hover);
        } else {
            takeoff.controls = Some(c);
            return;
        }
    }
    // The auto-hover climbs; the stick left alone (moved, it would take the hover out).
    takeoff.controls = None;
    if a.on_ground || !a.auto_hover() {
        takeoff.phase = Some(Phase::Lift);
        return;
    }
    a.autopilot_alt = crate::flight::view_z(a.ground_altitude + HELI_LIFT).max(1.0);
    if agl >= HELI_LIFT - 5.0 {
        info!("crew takeoff: flying on");
        crate::flight::crew_fly_on(a, k);
        if r.retract_gear.is_some() {
            a.gear_down = false;
        }
        gunner.height = Some(HELI_CRUISE);
        *takeoff = CrewTakeoff::default();
    }
}

/// Gear and flaps up as the AI pilot climbs out: the gear once clear of the ground, the flaps
/// once high and fast enough (`gunner::orbit` too, for a pilot who left his seat just after
/// taking off).
pub fn clean_up(a: &mut Aircraft) {
    let agl = a.altitude - a.ground_altitude;
    if agl > GEAR_UP_AGL {
        a.gear_down = false;
    }
    if agl > FLAPS_UP_AGL && a.knots() > a.stall_speed / 27.0 * FLAPS_UP_MARGIN {
        a.flaps = false;
    }
}

/// The smaller angle `a` (rad) either way round.
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn humvee_driver_waits_for_the_parking_brake() {
        let mut a = Aircraft::new_on_runway(100.0);
        let pos = WorldPos(crate::world::wu_to_bevy(0.0, 0.0, 0.0));
        let mut driver = CrewTakeoff::default();
        let route = crate::hud::Waypoints {
            points: vec![crate::hud::Waypoint { east: 0.0, north: 500.0 }],
            ..default()
        };
        let v = crate::flight::ground::Vehicle::HUMVEE;
        a.brakes = true;
        drive(&mut a, &pos, &route, &v, &mut driver);
        assert!(a.brakes);
        assert_eq!(driver.controls.as_ref().unwrap().pitch, 0.0);
        a.brakes = false;
        drive(&mut a, &pos, &route, &v, &mut driver);
        assert!(driver.controls.as_ref().unwrap().pitch < 0.0);
    }

    /// The driver's autopilot lets go when he takes the wheel, a pedal or the hand throttle.
    #[test]
    fn the_driver_takes_the_wheel_back() {
        assert!(!hands_on(&FlightControls::default()));
        assert!(!hands_on(&FlightControls { roll: 0.1, ..default() }));
        assert!(hands_on(&FlightControls { roll: -0.6, ..default() }));
        assert!(hands_on(&FlightControls { pitch: 1.0, ..default() }));
        assert!(hands_on(&FlightControls { toe_brakes: [0.0, 1.0], ..default() }));
        assert!(hands_on(&FlightControls { throttle_rate: 1.0, ..default() }));
    }

    #[test]
    fn it_climbs_steeply_until_clear_of_the_runway_end() {
        let stall = 120.0;
        // Just off the ground at a healthy speed: the steep clearance climb (not the slow
        // schedule's few degrees).
        assert_eq!(climb_gamma(20.0, stall * 1.4, stall), CLEAR_GAMMA);
        // Eased into the schedule above, without a step.
        let schedule = climb_gamma(2.0 * CLEAR_AGL, stall * 1.4, stall);
        assert!(schedule < CLEAR_GAMMA);
        let mut last = climb_gamma(CLEAR_AGL, stall * 1.4, stall);
        assert_eq!(last, CLEAR_GAMMA);
        for k in 1..=50 {
            let g = climb_gamma(CLEAR_AGL * (1.0 + k as f32 / 50.0), stall * 1.4, stall);
            assert!(g <= last && last - g < 0.01, "{g} after {last}");
            last = g;
        }
        assert_eq!(last, schedule);
    }

    #[test]
    fn it_flies_level_to_gather_speed_when_slow() {
        let stall = 106.0;
        for agl in [20.0, CLEAR_AGL, 2.0 * CLEAR_AGL, 1000.0] {
            for s in [1.0, 1.1, CLEAR_SLOWEST, CLIMB_SLOW] {
                assert_eq!(climb_gamma(agl, stall * s, stall), 0.0, "{agl} {s}");
            }
            // Less climb the slower.
            let mut last = 0.0;
            for k in 0..=20 {
                let g = climb_gamma(agl, stall * (1.2 + k as f32 * 0.03), stall);
                assert!(g >= last, "{agl}: {g} after {last}");
                last = g;
            }
        }
    }
}
