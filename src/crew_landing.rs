//! The AI pilot lands the aircraft at the end of the route while the player sits in its other
//! seat (the A-6's bombardier/navigator, the F-14's RIO, the Tornado's and the EA-18G's back
//! seat, the AC-130's gunner, the helicopters' gunners and the MH-60R's operator).
//!
//! Once the route's last point (the landing base) is the current one and near, the AI takes the
//! approach over from the cruise or orbit `gunner::orbit` flies:
//! - A jet (and the gunship) joins the final approach `FAF_M` out on the runway's centre line
//!   (the end it comes from) or the carrier's angled deck, then flies the glide path down it:
//!   gear and flaps down, the approach speed, the centre line by a point ahead on it, the path
//!   angle by `Aircraft::glide` (flown as the terrain following command). Over a runway it
//!   flares and idles; on the ground it brakes. A deck's wire stops it.
//! - A helicopter flies to the spot (a runway's touchdown point, a carrier's forward spot),
//!   slowing as it comes, hovers over it and settles onto it.
//!
//! The flight model's own "Safe Landing" then ends the sortie. Taking the pilot's seat back
//! hands the controls back at once.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use stealth_sim::types::oflags;

use crate::flight::{Aircraft, FlightSystems, Player};
use crate::world::{WU, WorldPos};

pub struct CrewLandingPlugin;

impl Plugin for CrewLandingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrewLanding>().add_systems(
            Update,
            land.after(crate::input::InputSystemsSet)
                .after(crate::script::ScriptSet)
                .before(FlightSystems)
                .run_if(in_state(crate::settings::AppState::Flight)),
        );
    }
}

/// The AI pilot's landing under way.
#[derive(Resource, Default)]
pub struct CrewLanding {
    site: Option<Site>,
    phase: Phase,
    /// The speed hold's integral part (throttle 0..1), and the height (altitude units over the
    /// ground) a helicopter flew at when the approach began.
    trim: f32,
    cruise_height: f32,
    go_arounds: u32,
    /// A jet too near to turn in flies out on a downwind leg first.
    outbound: bool,
    /// Seconds a helicopter has been setting down on the collective.
    touch: f32,
    logged: f32,
}

impl CrewLanding {
    /// The AI flies the approach: `gunner::orbit` leaves the aircraft to it.
    pub fn active(&self) -> bool {
        self.site.is_some()
    }
}

/// Where it lands.
#[derive(Clone, Copy, Debug)]
struct Site {
    /// The touchdown point (metres east, north) and its height (Bevy y, metres).
    at: DVec2,
    height: f64,
    /// Out from the touchdown point along the approach (unit; the landing heading's opposite).
    out: DVec2,
    /// The glide path (rad).
    glide: f64,
    deck: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// To the final approach fix.
    #[default]
    Join,
    /// Down the glide path.
    Final,
    /// Over the runway's threshold, the throttle closed.
    Flare,
    /// On the wheels, braking.
    Rollout,
    /// A helicopter on its way to the spot.
    Transit,
    /// Hovering over it.
    Hover,
    /// Settling onto it.
    Descend,
    /// The last of it on the collective.
    Touch,
    /// Down.
    Down,
}

/// The final approach fix: this far out on the centre line (m).
const FAF_M: f64 = 12_000.0;
/// The centre line's intercept: the angle (rad) at most, the offset made up over this
/// fraction of the distance out (at least two turns' radius).
const INTERCEPT_MAX: f64 = 1.05;
const INTERCEPT_DISTANCE: f64 = 0.25;
/// The autopilot's bank in a turn (rad).
const BANK: f64 = 0.52;
/// Final starts this far out at least, inside the approach cone (half angle's tangent) and
/// within `FINAL_TURN` of the course; or nearer, lined up (`ESTABLISHED`).
const FINAL_LEAST_M: f64 = 5_000.0;
const FINAL_CONE: f64 = 0.35;
const FINAL_TURN: f64 = 1.2;
const ESTABLISHED: (f64, f64, f64) = (1_000.0, 0.2, 0.5);
/// Gear and flaps go down this far out on final (m).
const GEAR_M: f64 = 9_000.0;
/// The steering point ahead on the centre line: this fraction of the distance, within limits
/// (m).
const CARROT: (f64, f64, f64) = (0.2, 600.0, 2_000.0);
/// The glide path's correction: the height off it is made up over this fraction of the
/// distance (at least `GLIDE_LEAST_M`), the path angle within this of the glide path's (rad).
const GLIDE_CATCH: f64 = 0.5;
const GLIDE_LEAST_M: f64 = 600.0;
const GLIDE_CORRECTION: f64 = 0.06;
/// The flare: from this height over the runway (m), the path angle down to this fraction of
/// the glide path's.
const FLARE_M: f64 = 12.0;
const FLARE_LEAST: f64 = 0.15;
/// A go-around: past the touchdown point this far (m) still in the air, or this far off the
/// centre line (m, plus the fraction of the distance) inside `GO_AROUND_NEAR_M`.
const GO_AROUND_PAST_M: f64 = 400.0;
const GO_AROUND_OFF: (f64, f64) = (60.0, 0.05);
const GO_AROUND_NEAR_M: f64 = 3_000.0;
/// The joining speed (knots, at most the cruise) and the approach speed over the stall.
const JOIN_KNOTS: f32 = 250.0;
const APPROACH_MARGIN: f32 = 1.3;
/// Over the stall that the approach is flown at, at least (knots).
const APPROACH_LEAST_KNOTS: f32 = 125.0;
/// The speed hold (throttle per knot, and per knot second).
const SPEED_GAIN: f32 = 0.03;
const SPEED_INTEGRAL: f32 = 0.004;
/// The speed brake opens this many knots too fast.
const SPEED_BRAKE_KNOTS: f32 = 20.0;
/// The landing site is within this of the route's last point (m), and the approach begins
/// within this of it (m).
const SITE_REACH_M: f64 = 5_000.0;
const START_M: f64 = 40_000.0;
/// `--crew-land`: the landing site is within this of the aircraft (m).
const FORCED_REACH_M: f64 = 15_000.0;
/// Least height (altitude units) over what stands ahead on the way to the approach.
const CLEARANCE: f32 = 300.0;

/// A helicopter's approach: the speed it slows at (m/s^2), the cruise it keeps at most (knots),
/// the height it comes down to on the way (m per m of distance, at least `HELI_LOW` altitude
/// units), and where it hovers (within `HOVER_M`, `HOVER_HEIGHT` altitude units up) and settles
/// (within `SETTLE_M`, slower than `SETTLE_KNOTS`, into the ground by `SINK_INTO`).
const HELI_DECEL: f64 = 0.7;
const HELI_CRUISE_KNOTS: f32 = 110.0;
const HELI_DESCENT: f64 = 0.05;
const HELI_LOW: f32 = 60.0;
const HOVER_M: f64 = 60.0;
const HOVER_HEIGHT: f32 = 40.0;
const SETTLE_M: f64 = 6.0;
const SETTLE_KNOTS: f32 = 4.0;
const SINK_INTO: f32 = 3.0;
/// Under this height (altitude units) the autopilot lets go and the collective, from this
/// fraction of the hover's, lowered by the second fraction a second, sets it down.
const TOUCH_HEIGHT: f32 = 8.0;
const TOUCH_COLLECTIVE: (f32, f32) = (0.95, 0.05);

/// The test aid `--crew-land`: land at once, at the base or carrier nearest the aircraft.
fn forced() -> bool {
    std::env::args().any(|a| a == "--crew-land")
}

#[allow(clippy::too_many_arguments)]
fn land(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    k: Res<crate::flight::FlightConstants>,
    manning: Option<Res<crate::station::Manning>>,
    waypoints: Res<crate::hud::Waypoints>,
    papi: Option<Res<crate::scenery::PapiSites>>,
    theater: Option<Res<crate::world::Theater>>,
    combat: Option<Res<crate::combat::Combat>>,
    attack: Res<crate::bomb_run::Attack>,
    mut gunner: ResMut<crate::gunner::GunnerState>,
    mut landing: ResMut<CrewLanding>,
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
    mut player: Query<(&mut Aircraft, &WorldPos), With<Player>>,
) {
    let Ok((mut a, pos)) = player.single_mut() else { return };
    let own = manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner());
    let able = own
        && settings.aircraft.crew_seat()
        && a.ended.is_none()
        && !a.damage.autopilot_failed
        && attack.phase.is_none();
    if !able {
        if landing.active() {
            // The pilot's seat taken back (or the autopilot gone): his to fly.
            *landing = CrewLanding::default();
            a.glide = None;
            a.orbit = None;
            a.brakes = false;
        }
        return;
    }
    let here = DVec2::new(pos.0.x, -pos.0.z);
    if !landing.active() {
        if a.on_ground {
            return;
        }
        let last = waypoints.points.len().checked_sub(1);
        let to = if forced() {
            Some(here)
        } else {
            last.filter(|&l| l > 0 && waypoints.current == l)
                .and_then(|l| waypoints.points.get(l))
                .map(|w| DVec2::new(w.east, w.north) * WU)
                .filter(|p| p.distance(here) < START_M)
        };
        let Some(to) = to else { return };
        let sim = combat.as_deref().map(|c| &c.sim);
        let heli = k.heli.is_some();
        let reach = if forced() { FORCED_REACH_M } else { SITE_REACH_M };
        let Some(site) = find_site(to, here, reach, heli, sim, papi.as_deref(), theater.as_deref())
        else {
            return;
        };
        info!(
            "crew landing: {} at ({:.0}, {:.0}) m, {:.0} m away",
            if site.deck { "carrier" } else { "base" },
            site.at.x,
            site.at.y,
            site.at.distance(here)
        );
        let pilot = crate::crew_orders::Role::Pilot.name();
        chatter.crew(&pilot, stealth_i18n::Text::new("crew-say-landing"));
        *landing = CrewLanding {
            site: Some(site),
            phase: if heli { Phase::Transit } else { Phase::Join },
            trim: (a.set_thrust / 100.0).clamp(0.0, 1.0),
            cruise_height: (a.altitude - a.ground_altitude).max(HELI_LOW * 2.0),
            ..default()
        };
    }
    let Some(site) = landing.site else { return };
    let dt = time.delta_secs();
    a.orbit = Some(DVec3::new(site.at.x, site.height, -site.at.y));
    match &k.heli {
        Some(r) => helicopter(&mut a, pos.0, &site, r, dt, &mut landing),
        None => {
            let throttle = jet(&mut a, pos.0, &site, dt, &mut landing);
            gunner.orbit_throttle = Some(throttle);
        }
    }
    landing.logged -= dt;
    if landing.logged <= 0.0 && std::env::var_os("SM89_LAND_LOG").is_some() {
        landing.logged = 1.0;
        let rel = here - site.at;
        info!(
            "land {:?} along {:.0} off {:.0} h {:.0} kt {:.0} gear {} flaps {} glide {:?} ap {:.0} \
             ground {}",
            landing.phase,
            rel.dot(site.out),
            rel.perp_dot(site.out),
            pos.0.y - site.height,
            a.knots(),
            a.gear_down,
            a.flaps,
            a.glide.map(|g| g.to_degrees()),
            a.autopilot_alt,
            a.on_ground
        );
    }
}

/// The landing site for the route's last point `to` (metres east, north): a carrier there, else
/// its runway (the end the aircraft at `here` comes in to), else the point itself (a
/// helicopter's).
fn find_site(
    to: DVec2,
    here: DVec2,
    reach: f64,
    heli: bool,
    sim: Option<&stealth_sim::Sim>,
    papi: Option<&crate::scenery::PapiSites>,
    theater: Option<&crate::world::Theater>,
) -> Option<Site> {
    use stealth_sim::catapult;
    let deck_m = crate::sea::DECK_WU as f64 * WU;
    if let Some(sim) = sim {
        let carrier = sim
            .objects()
            .iter()
            .filter(|o| o.flags & oflags::CARRIER != 0 && o.flags & oflags::DESTROYED == 0)
            .map(|o| (o, catapult::landing((o.x, o.y), sim.ns())))
            .map(|(o, l)| (o, l, DVec2::new(l.east, l.north) * WU))
            .filter(|(.., p)| p.distance(to) < reach)
            .min_by(|a, b| a.2.distance(to).total_cmp(&b.2.distance(to)));
        if let Some((o, l, at)) = carrier {
            let out = -DVec2::new(l.heading.sin(), l.heading.cos());
            // A helicopter sets down on the forward spot, clear of the landing area.
            let at = if heli {
                let (e, n) = catapult::deck_point((o.x, o.y), sim.ns(), catapult::DECK_START);
                DVec2::new(e, n) * WU
            } else {
                at
            };
            let glide = catapult::GLIDE_DEG.to_radians();
            return Some(Site { at, height: deck_m, out, glide, deck: true });
        }
    }
    let ground = |p: DVec2| theater.map_or(0.0, |t| t.hills.ground_m(p.x, p.y).max(0.0) as f64);
    let glide = crate::scenery::airfield::GLIDE_PATH_DEG.to_radians();
    let runway = papi
        .into_iter()
        .flat_map(|p| p.0.iter())
        .filter(|s| s.friendly && s.aim.distance(to) < reach)
        .max_by(|a, b| (here - a.aim).dot(a.toward).total_cmp(&(here - b.aim).dot(b.toward)));
    if let Some(s) = runway {
        return Some(Site { at: s.aim, height: ground(s.aim), out: s.toward, glide, deck: false });
    }
    // No runway: a helicopter lands at the point itself.
    heli.then(|| Site { at: to, height: ground(to), out: DVec2::Y, glide, deck: false })
}

/// Flies a jet's approach one frame: the steering, the path angle, gear and flaps; returns
/// the throttle.
fn jet(a: &mut Aircraft, pos: DVec3, site: &Site, dt: f32, landing: &mut CrewLanding) -> f32 {
    let here = DVec2::new(pos.x, -pos.z);
    let rel = here - site.at;
    let along = rel.dot(site.out);
    let off = rel.perp_dot(site.out);
    let height = pos.y - site.height;
    let inbound = -site.out;
    let course = inbound.x.atan2(inbound.y);
    // Right of the centre line, seen inbound.
    let right = DVec2::new(inbound.y, -inbound.x);
    let lat = rel.dot(right);
    let (heading, _, _) = a.euler();
    let turn = wrap(course as f32 - heading).abs() as f64;
    let steer_to = |a: &mut Aircraft, p: DVec2| {
        let d = p - here;
        a.waypoint_bearing = crate::flight::to_bam(d.x.atan2(d.y) as f32).rem_euclid(65536.0);
    };
    let stall = a.stall_speed / 27.0;
    let approach = (stall * APPROACH_MARGIN).max(APPROACH_LEAST_KNOTS);
    if a.on_ground {
        landing.phase = Phase::Rollout;
    }
    // Lined up, or inside the approach cone far enough out: final.
    if landing.phase == Phase::Join {
        let wide =
            along > FINAL_LEAST_M && off.abs() < along * FINAL_CONE + 300.0 && turn < FINAL_TURN;
        let (least, cone, turn_max) = ESTABLISHED;
        let lined_up = along > least && off.abs() < along * cone + 150.0 && turn < turn_max;
        if wide || lined_up {
            landing.phase = Phase::Final;
        }
    }
    // Passed the touchdown point in the air, or too far off the centre line near it: round
    // again.
    if matches!(landing.phase, Phase::Final | Phase::Flare)
        && (along < -GO_AROUND_PAST_M
            || (along < GO_AROUND_NEAR_M
                && off.abs() > GO_AROUND_OFF.0 + along.max(0.0) * GO_AROUND_OFF.1))
    {
        landing.phase = Phase::Join;
        landing.go_arounds += 1;
        info!("crew landing: go-around ({along:.0} m out, {off:.0} m off)");
    }
    if landing.phase == Phase::Final && !site.deck && height < FLARE_M && along < GO_AROUND_NEAR_M {
        landing.phase = Phase::Flare;
    }
    let mut target = approach;
    match landing.phase {
        Phase::Join => {
            a.glide = None;
            // Too near to turn in: out on a downwind leg two turns wide first, on the side it
            // is on; then onto the centre line at an intercept angle.
            let radius = turn_radius(a.knots());
            if along < FINAL_LEAST_M + radius {
                landing.outbound = true;
            }
            if along > FAF_M {
                landing.outbound = false;
            }
            if landing.outbound {
                let side = if lat < 0.0 { -1.0 } else { 1.0 };
                steer_to(a, site.at + site.out * (FAF_M + radius) + right * side * 2.0 * radius);
            } else {
                let d = (along * INTERCEPT_DISTANCE).max(2.0 * radius);
                let cut = (lat / d).atan().clamp(-INTERCEPT_MAX, INTERCEPT_MAX);
                a.waypoint_bearing =
                    crate::flight::to_bam((course - cut) as f32).rem_euclid(65536.0);
            }
            let fix_height = (site.height + FAF_M * site.glide.tan()) / WU;
            let mut alt = fix_height as f32;
            if let Some(t) = a.terrain_ahead {
                alt = alt.max(t.top.max(t.ground) + CLEARANCE);
            }
            a.autopilot_alt = crate::flight::view_z(alt).max(1.0);
            if height / WU > CLEARANCE as f64 / 3.0 {
                a.gear_down = false;
                a.flaps = false;
            }
            target = JOIN_KNOTS.max(approach + 40.0);
        }
        Phase::Final | Phase::Flare => {
            let ahead = (along * CARROT.0).clamp(CARROT.1, CARROT.2);
            steer_to(a, site.at + site.out * (along - ahead));
            // Level at the fix's height until the glide path comes down to it.
            let slope = if along > FAF_M { 0.0 } else { site.glide };
            let path = along.clamp(0.0, FAF_M) * site.glide.tan();
            let catch = (along * GLIDE_CATCH).max(GLIDE_LEAST_M);
            let fix = ((height - path) / catch).clamp(-GLIDE_CORRECTION, GLIDE_CORRECTION);
            let mut gamma = -slope - fix;
            if landing.phase == Phase::Flare {
                gamma = -site.glide * (height / FLARE_M).clamp(FLARE_LEAST, 1.0);
            }
            a.glide = Some(gamma as f32);
            // Engaged (the path is flown in its place).
            a.autopilot_alt = a.view_z().max(1.0);
            if along < GEAR_M {
                a.gear_down = true;
                a.flaps = true;
            } else {
                target = JOIN_KNOTS.max(approach + 40.0);
            }
        }
        _ => {
            a.glide = None;
            a.autopilot_alt = 0.0;
            a.brakes = true;
            return 0.0;
        }
    }
    let err = target - a.knots();
    a.brakes = err < -SPEED_BRAKE_KNOTS;
    if landing.phase == Phase::Flare {
        return 0.0;
    }
    landing.trim = (landing.trim + err * SPEED_INTEGRAL * dt).clamp(0.0, 1.0);
    (landing.trim + err * SPEED_GAIN).clamp(0.0, 1.0)
}

/// Flies a helicopter's approach one frame.
fn helicopter(
    a: &mut Aircraft,
    pos: DVec3,
    site: &Site,
    r: &crate::flight::heli::Rotor,
    dt: f32,
    landing: &mut CrewLanding,
) {
    use crate::flight::heli;
    let here = DVec2::new(pos.x, -pos.z);
    let to = site.at - here;
    let dist = to.length();
    let site_alt = (site.height / WU) as f32;
    if a.on_ground {
        // Down: the collective lowered.
        landing.phase = Phase::Down;
        a.autopilot_alt = 0.0;
        a.set_thrust = 0.0;
        return;
    }
    a.waypoint_bearing = crate::flight::to_bam(to.x.atan2(to.y) as f32).rem_euclid(65536.0);
    // Bevy x and z, world units: the hover's way back to the spot.
    let off = Vec2::new((to.x / WU) as f32, (-to.y / WU) as f32);
    let slow = a.ground_knots() < heli::HOVER_KNOTS;
    if landing.phase == Phase::Transit && dist < HOVER_M && slow {
        landing.phase = Phase::Hover;
    }
    if landing.phase == Phase::Hover && dist < SETTLE_M && a.ground_knots() < SETTLE_KNOTS {
        landing.phase = Phase::Descend;
    }
    match landing.phase {
        Phase::Transit => {
            // Slowing so as to stop at the spot, coming down on the way.
            let knots = ((2.0 * HELI_DECEL * dist).sqrt() / 0.5144) as f32;
            heli::fly_at(a, r, knots.min(HELI_CRUISE_KNOTS));
            let height = ((dist * HELI_DESCENT / WU) as f32)
                .clamp(HELI_LOW, landing.cruise_height.max(HELI_LOW));
            let mut alt = site_alt.max(a.ground_altitude) + height;
            if let Some(t) = a.terrain_ahead {
                alt = alt.max(t.top.max(t.ground) + HELI_LOW / 2.0);
            }
            a.autopilot_alt = crate::flight::view_z(alt).max(1.0);
        }
        Phase::Hover => {
            if heli::hover_over(a, off) {
                a.autopilot_alt =
                    crate::flight::view_z(site_alt.max(a.ground_altitude) + HOVER_HEIGHT).max(1.0);
            } else {
                heli::fly_at(a, r, 0.0);
            }
        }
        Phase::Descend => {
            a.gear_down = true;
            heli::hover_over(a, off);
            a.autopilot_alt = crate::flight::view_z(a.ground_altitude - SINK_INTO).max(1.0);
            if a.altitude - a.ground_altitude < TOUCH_HEIGHT {
                landing.phase = Phase::Touch;
                landing.touch = 0.0;
            }
        }
        _ => {
            // The last of the height on the collective, lowered from just under the hover's
            // (the autopilot holds no height at or under the sea's).
            landing.touch += dt;
            a.autopilot_alt = 0.0;
            let c = (TOUCH_COLLECTIVE.0 - TOUCH_COLLECTIVE.1 * landing.touch).max(0.5);
            a.set_thrust = r.hover_collective() * 100.0 * c;
        }
    }
}

/// The radius (m) of the autopilot's turn at `knots`.
fn turn_radius(knots: f32) -> f64 {
    let v = knots.max(100.0) as f64 * 0.5144;
    v * v / (9.81 * BANK.tan())
}

/// The smaller angle `a` (rad) either way round.
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
