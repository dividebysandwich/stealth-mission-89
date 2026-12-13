//! The AI pilot bombs for the player in the other seat of his own aircraft. The F-14's, while
//! the LANTIRN's picture is up on the RIO's TID; the A-6's, while an attack button is in; the
//! Tornado's, whenever its weapon systems officer has a point locked (with the ground map
//! radar or the pod). With
//! a point designated near the mission's primary or secondary target and bombs aboard the pilot
//! leaves the route, flies over the point and releases a bomb where it falls onto it (a
//! laser-guided one steers to the designated point on its way down, the simulation's). He comes
//! round for another pass while the designation stays and bombs are left; the picture switched
//! away or the attack button out (or the designation dropped: the Tornado's UNLK), he flies on
//! along the route.

use bevy::math::DVec2;
use bevy::prelude::*;

use crate::aircraft::AircraftKind;
use crate::cockpit3d::layout::PanelStyle;
use crate::crew_orders::Pattern;
use crate::flight::{Aircraft, FlightSystems, Player};
use crate::input::{Action, ActionEvent};
use crate::intruder::{AttackMode, IntruderPanel, StationSelect};
use crate::tomcat::{SteerMode, TomcatPanel};
use crate::world::{WU, WorldPos, bevy_to_wu};
use stealth_sim::SHRIKE_WEAPON;

pub struct BombRunPlugin;

impl Plugin for BombRunPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Attack>().add_systems(
            Update,
            fly.after(crate::input::InputSystemsSet)
                .after(crate::script::ScriptSet)
                .after(crate::gunner::orbit)
                .before(FlightSystems)
                .run_if(in_state(crate::settings::AppState::Flight)),
        );
    }
}

/// The weapon types the pilot bombs with: the GBU-12, the Mk 82, 83 and 84.
const BOMBS: [i32; 4] = [LGB, 9, crate::loadout::MK83 as i32, crate::loadout::MK84 as i32];
/// The GBU-12 (laser-guided: it steers to the designated point).
const LGB: i32 = 6;
/// A designated point this close to the primary or the secondary target is his to bomb (m).
const TARGET_AREA: f64 = 6_000.0;
/// Closer than this and not lined up, he flies out first (m).
const RUN_LEAST: f64 = 7_000.0;
/// ... lined up meaning the point within this angle of the nose (rad).
const LINED_UP: f64 = 0.35;
/// On the run in the autopilot's heading error is the point's angle off the nose times this.
const LINE_UP_GAIN: f64 = 4.0;
/// ... and by this much more once the point is within this angle of the track (rad).
const FINE: f64 = 0.06;
const FINE_GAIN: f64 = 2.5;
/// He flies out this far beyond the point before turning in again (m).
const EXTEND: f64 = 9_000.0;
/// He releases only when the bomb would fall this close beside the point (m): a free-fall
/// bomb, and a laser-guided one (its fins make up the rest).
const BESIDE_FREE: f64 = 30.0;
const BESIDE_GUIDED: f64 = 250.0;
/// ... and with the wings this level (rad).
const LEVEL: f32 = 0.35;
/// The release button is held from this long before the release point (s), and this long
/// after (a ripple's bombs follow while it is held).
const HOLD_BEFORE: f64 = 1.5;
const HOLD_AFTER: f32 = 2.0;
/// A level run starts this far short of the release point at least (m), and he flies out
/// beyond the point by the bomb's throw and this much room to turn in (m).
const LINE_UP_RUN: f64 = 3_000.0;
const TURN_ROOM: f64 = 7_000.0;
/// The autopilot's bank in the run's turns (rad).
const RUN_BANK: f32 = 0.9;
/// An attack broken off stays off while the designated point is this close to its point (m).
const ABORT_REACH: f64 = 500.0;
/// He bombs from at least this high over the ground (altitude units, ~4000 ft).
const HEIGHT_LEAST: f32 = 4000.0;
/// The point is designated again this long after the HUD went to A/G (s): the simulation has
/// dropped its lock by then.
const AGAIN: f32 = 0.5;
/// Seconds between his presses of the weapon select key until a bomb is selected.
const SELECT_WAIT: f32 = 0.5;
/// A Shrike is fired with the radar this close to the nose (rad), no sooner than this after
/// the last (s); then he turns away by this much (rad), and turns away anyway this near (m).
const SHRIKE_LINED_UP: f64 = 0.15;
const SHRIKE_GAP: f32 = 8.0;
const BREAK_AWAY: f32 = 2.6;
const SHRIKE_LEAST: f64 = 3_000.0;

/// Shrikes aboard on a station of the A-6's armament panel switched in.
fn shrikes_switched_in(panel: &IntruderPanel, bays: &[(i32, i32)]) -> bool {
    crate::intruder::computer::STATION_BAYS.iter().enumerate().any(|(i, bay)| {
        panel.stations[i] != StationSelect::Off
            && bay.and_then(|b| bays.get(b)).is_some_and(|&(w, n)| w == SHRIKE_WEAPON && n > 0)
    })
}

/// Where the pilot is in his attack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Towards the point, to release on the way over it.
    RunIn,
    /// Out on this heading (rad) to turn in again.
    Extend(f32),
}

/// The AI pilot's attack.
#[derive(Resource, Debug, Default)]
pub struct Attack {
    pub phase: Option<Phase>,
    /// The distance along the track still to go to the release point (ft), last frame.
    along: Option<f64>,
    /// The release button stays held this long yet (s).
    hold: f32,
    select_wait: f32,
    /// The F-14's steering mode before the attack (put back after it).
    steer: Option<SteerMode>,
    /// The point to designate again in this many seconds: the F-14's HUD going to A/G for the
    /// attack lets go of the simulation's ground lock.
    again: Option<((f64, f64), f32)>,
    /// The point of the attack under way (wu east, north): designated again if the lock is lost
    /// (the HUD's mode changing at a release lets go of it).
    point: Option<(f64, f64)>,
    /// Bombs released and Shrikes fired (the test aid's count).
    pub releases: u32,
    /// Seconds to the next Shrike, and whether this attack is the Shrikes'.
    shot_wait: f32,
    arm: Option<bool>,
    log: f32,
    /// The pattern of the run under way (the one told as it began) and where he is on it.
    pattern: Pattern,
    stage: Stage,
    /// The autopilot's altitude (viewZ) before the attack, put back after it; the flight path
    /// angle is this attack's (taken back with it).
    alt_before: Option<f32>,
    glide: bool,
}

impl Attack {
    /// The point of the attack under way (wu east, north).
    pub fn point(&self) -> Option<(f64, f64)> {
        self.point
    }
}

/// The designated point (wu east, north) is in the primary's or the secondary's target area,
/// or near the coordinates the A-6's bombardier keyed (`keyed`).
pub fn in_target_area(
    point: (f64, f64),
    waypoints: &crate::hud::Waypoints,
    keyed: Option<crate::hud::Waypoint>,
) -> bool {
    let near =
        |wp: crate::hud::Waypoint| (wp.east - point.0).hypot(wp.north - point.1) * WU < TARGET_AREA;
    let anchor = |k: usize| waypoints.anchors.get(k).copied().unwrap_or(k);
    [1usize, 2].into_iter().filter_map(|k| waypoints.points.get(anchor(k)).copied()).any(near)
        || keyed.is_some_and(near)
}

/// The next phase: `d` metres from the point, which is `off` rad off the nose, flying
/// `heading` (rad), the run `pattern`'s, its bomb falling `throw` metres ahead.
pub fn next_phase(
    phase: Option<Phase>,
    d: f64,
    off: f64,
    heading: f32,
    pattern: Pattern,
    throw: f64,
) -> Phase {
    let (least, extend) = run_lengths(pattern, throw);
    // (A run with a pull-up or a roll-in needs its length, lined up or not.)
    let short = matches!(pattern, Pattern::Level | Pattern::Laydown) && off.abs() < LINED_UP;
    match phase {
        // A new attack: straight in from far enough or lined up, else out first.
        None if d >= least || short => Phase::RunIn,
        None => Phase::Extend(heading),
        Some(Phase::Extend(_)) if d >= extend && off.abs() > std::f64::consts::FRAC_PI_2 => {
            Phase::RunIn
        }
        Some(p) => p,
    }
}

/// A pattern's run: the least distance to start it from, and how far he flies out beyond the
/// point before turning in again (m). A level run from high up is longer by its bomb's
/// `throw` (m): he has to be lined up before the release point.
pub fn run_lengths(pattern: Pattern, throw: f64) -> (f64, f64) {
    match pattern {
        Pattern::Level | Pattern::Laydown => {
            (RUN_LEAST.max(throw + LINE_UP_RUN), EXTEND.max(throw + TURN_ROOM))
        }
        Pattern::Dive => (10_000.0, 13_000.0),
        Pattern::PopUp => (13_000.0, 16_000.0),
        Pattern::Loft => (9_000.0, 12_000.0),
    }
}

impl Attack {
    /// The autopilot's bank in the run's turns (rad), while he attacks.
    pub fn bank(&self) -> Option<f32> {
        self.phase.map(|_| RUN_BANK)
    }
}

/// Where the pilot is on his run in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    /// To the point at the pattern's height.
    #[default]
    Ingress,
    /// Pulling up (the pop-up's climb, the loft's toss).
    Pull,
    /// Down onto the point.
    Dive,
}

/// What a pattern asks of the autopilot.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Leg {
    /// Terrain following at this clearance (m).
    pub follow: Option<f32>,
    /// Else the height over the ground held (altitude units): this at least, or (`exact`)
    /// this.
    pub height: f32,
    pub exact: bool,
    /// Else the flight path angle flown (rad).
    pub glide: Option<f32>,
}

/// The dive's: the height over the ground he rolls in from (altitude units) and the least to
/// roll in from, the point beyond the target his flight path points at (m: the bomb falls
/// short of it, onto the target from about half the height), the flight path's angle to that
/// point he pushes over at (rad), and the height he pulls out at with no bomb gone.
const DIVE_ENTRY: f32 = 8_000.0;
const DIVE_ENTRY_LEAST: f32 = 5_000.0;
const DIVE_AIM_PAST: f64 = 1_050.0;
const DIVE_ROLL_IN: f32 = 0.40;
const DIVE_FLOOR: f32 = 2_000.0;
/// The pop-up's: in low at this clearance (m), the pull-up this far from the point (m) at this
/// flight path angle (rad) to this height over the ground (altitude units), then down at a
/// point this far beyond the target (m), out again with no bomb gone at this height.
const POPUP_CLEARANCE: f32 = crate::crew_orders::LOW_CLEARANCE;
const POPUP_PULL: f64 = 11_000.0;
const POPUP_CLIMB: f32 = 0.26;
const POPUP_APEX: f32 = 2_000.0;
const POPUP_AIM_PAST: f64 = 2_000.0;
const POPUP_FLOOR: f32 = 600.0;
/// The laydown's clearance (m): some 400 ft.
const LAYDOWN_CLEARANCE: f32 = 400.0 * WU as f32;
/// The loft's: the pull-up this far from the point (m) to this flight path angle (rad); no
/// release by this height over the ground (altitude units), he breaks off.
const LOFT_PULL: f64 = 6_500.0;
const LOFT_CLIMB: f32 = 0.52;
const LOFT_APEX: f32 = 5_000.0;
/// Out from a low run he holds this height over the ground (altitude units), and climbs away
/// at this flight path angle (rad) while under the pattern's floor.
const EXTEND_LOW: f32 = 1_500.0;
const RECOVER: f32 = 0.17;

/// The run in: the next stage and what the autopilot flies, `d` metres from the point and
/// `agl` over the ground (altitude units). None: no release this time, out to come in again.
pub fn run_in(pattern: Pattern, stage: Stage, d: f64, agl: f32) -> Option<(Stage, Leg)> {
    let agl_m = agl as f64 * WU;
    let at = |past: f64| (agl_m.atan2(d + past)) as f32;
    let low = |c: f32| Leg { follow: Some(c), ..default() };
    Some(match (pattern, stage) {
        (Pattern::Level, _) => (Stage::Ingress, Leg { height: HEIGHT_LEAST, ..default() }),
        (Pattern::Laydown, _) => (Stage::Ingress, low(LAYDOWN_CLEARANCE)),
        (Pattern::Dive, Stage::Ingress | Stage::Pull) => {
            if at(DIVE_AIM_PAST) >= DIVE_ROLL_IN && agl >= DIVE_ENTRY_LEAST {
                return run_in(pattern, Stage::Dive, d, agl);
            }
            (Stage::Ingress, Leg { height: DIVE_ENTRY, exact: true, ..default() })
        }
        (Pattern::Dive, Stage::Dive) => {
            if agl < DIVE_FLOOR {
                return None;
            }
            let g = -at(DIVE_AIM_PAST).clamp(0.2, 0.8);
            (Stage::Dive, Leg { glide: Some(g), ..default() })
        }
        (Pattern::PopUp, Stage::Ingress) => {
            if d < POPUP_PULL {
                return run_in(pattern, Stage::Pull, d, agl);
            }
            (Stage::Ingress, low(POPUP_CLEARANCE))
        }
        (Pattern::PopUp, Stage::Pull) => {
            if agl >= POPUP_APEX {
                return run_in(pattern, Stage::Dive, d, agl);
            }
            (Stage::Pull, Leg { glide: Some(POPUP_CLIMB), ..default() })
        }
        (Pattern::PopUp, Stage::Dive) => {
            if agl < POPUP_FLOOR {
                return None;
            }
            let g = -at(POPUP_AIM_PAST).clamp(0.05, 0.5);
            (Stage::Dive, Leg { glide: Some(g), ..default() })
        }
        (Pattern::Loft, Stage::Ingress) => {
            if d < LOFT_PULL {
                return run_in(pattern, Stage::Pull, d, agl);
            }
            (Stage::Ingress, low(POPUP_CLEARANCE))
        }
        (Pattern::Loft, _) => {
            if agl > LOFT_APEX {
                return None;
            }
            (Stage::Pull, Leg { glide: Some(LOFT_CLIMB), ..default() })
        }
    })
}

/// Out beyond the point to come in again: what the autopilot flies, `agl` over the ground
/// (altitude units).
pub fn way_out(pattern: Pattern, agl: f32) -> Leg {
    match pattern {
        Pattern::Level => Leg { height: HEIGHT_LEAST, ..default() },
        Pattern::Dive => Leg {
            height: DIVE_ENTRY,
            exact: true,
            glide: (agl < DIVE_ENTRY_LEAST).then_some(RECOVER),
            ..default()
        },
        Pattern::PopUp | Pattern::Laydown | Pattern::Loft => Leg {
            height: EXTEND_LOW,
            exact: true,
            glide: (agl < EXTEND_LOW * 0.5).then_some(RECOVER),
            ..default()
        },
    }
}

/// A bomb released now from `own` (wu east, north) `height` ft over the ground with velocity
/// `v` (ft/s east, south, up): how far its impact point still is from the point `target` along
/// the track, less `half_stick` (ft, <= 0 at and past the release point), how far beside it
/// the bomb passes (ft), and the ground speed (ft/s).
pub fn solution(
    own: (f64, f64),
    height: f64,
    v: [f64; 3],
    target: (f64, f64),
    half_stick: f64,
    drag: f64,
) -> Option<(f64, f64, f64)> {
    let vh = v[0].hypot(v[1]);
    if vh < 1.0 {
        return None;
    }
    let (d, _) = stealth_sim::ballistics::impact(
        v,
        drag,
        height - stealth_sim::ballistics::RELEASE_DROP,
        1.0 / crate::combat::FS as f64,
    )?;
    // The impact's offset is east and south, the track's east and north.
    let rel = DVec2::new(target.0 - (own.0 + d[0]), target.1 - (own.1 - d[1]));
    let track = DVec2::new(v[0], -v[1]) / vh;
    Some((rel.dot(track) - half_stick, rel.perp_dot(track), vh))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn fly(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    contacts: Res<crate::mfd::Contacts>,
    waypoints: Res<crate::hud::Waypoints>,
    mfd: Res<crate::mfd::MfdState>,
    mut combat: Option<ResMut<crate::combat::Combat>>,
    hud: Res<crate::hud::HudState>,
    mut panel: ResMut<TomcatPanel>,
    intruder: Res<IntruderPanel>,
    mut controls: ResMut<crate::input::FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    mut player: Query<(&mut Aircraft, &WorldPos), With<Player>>,
    mut attack: ResMut<Attack>,
    (mut orders, mut chatter): (
        ResMut<crate::crew_orders::CrewOrders>,
        ResMut<crate::crew_chatter::Chatter>,
    ),
) {
    let pilot = crate::crew_orders::Role::Pilot.name();
    let say = |chatter: &mut crate::crew_chatter::Chatter, id: &str| {
        chatter.crew(&pilot, stealth_i18n::tf!(id).to_string());
    };
    let dt = time.delta_secs();
    let Ok((mut a, pos)) = player.single_mut() else { return };
    // The player in his own aircraft's other seat: the F-14's with the LANTIRN's picture up,
    // the A-6's with an attack on (not the rockets') or master arm on with a bomb station
    // switched in.
    let tomcat = settings.aircraft == AircraftKind::F14;
    let tornado = settings.aircraft.wso_systems();
    let rio = (tornado || matches!(settings.aircraft, AircraftKind::F14 | AircraftKind::A6))
        && manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner())
        && !a.on_ground
        && a.ended.is_none();
    let lantirn = if tomcat {
        panel.lts_lantirn && crate::tomcat::avionics::tv_shown(&panel, PanelStyle::F14Rio)
    } else if tornado {
        // The weapon systems officer's lock is the order.
        true
    } else {
        let switched = intruder.stations.iter().any(|s| *s != StationSelect::Off);
        intruder.attack.is_some_and(|m| m != AttackMode::Rocket)
            || (intruder.master_arm && switched && intruder.attack.is_none())
    };
    let intruder6 = settings.aircraft == AircraftKind::A6;
    let sim = combat.as_deref().map(|c| &c.sim);
    // The A-6 against a radar on the air with Shrikes on a station switched in: the Shrikes
    // (chosen as the attack begins: the radar may go off the air for a while meanwhile).
    let shrikes = intruder6
        && intruder.master_arm
        && sim.is_some_and(|s| shrikes_switched_in(&intruder, s.bays().0));
    let arm = shrikes
        && match attack.arm.filter(|_| attack.phase.is_some()) {
            Some(chosen) => chosen,
            None => sim.is_some_and(|s| s.targeting().ground.is_some_and(|g| s.radar_emitting(g))),
        };
    attack.arm = Some(arm);
    let bombs =
        arm || sim.is_some_and(|s| s.bays().0.iter().any(|b| b.1 > 0 && BOMBS.contains(&b.0)));
    // The lock, else the point the release is computed for (the pod's point track, a gun or
    // vehicle it tracks).
    let aim = sim.and_then(|s| s.ccrp_aim()).map(|(x, y)| (x * 32.0, (0x8000 as f64 - y) * 32.0));
    let designated = contacts.ground_lock.or(aim);
    // An attack the player told him to break off: not that point again until another is
    // designated (`crew_orders`).
    if let Some(ab) = orders.pilot.abort
        && designated.is_none_or(|p| (p.0 - ab.0).hypot(p.1 - ab.1) * WU > ABORT_REACH)
    {
        orders.pilot.abort = None;
    }
    let aborted = orders.pilot.abort.is_some();
    if aborted {
        attack.point = None;
        attack.again = None;
    }
    let target = designated
        .filter(|_| !aborted)
        .filter(|_| rio && lantirn && bombs)
        // (Destroyed, it is done: the next designation is the next target.)
        .filter(|_| sim.is_some_and(|s| !s.targeting().target_killed))
        .filter(|p| in_target_area(*p, &waypoints, intruder.keyed_waypoint()));
    // The lock lost in the middle of the attack (not the target): the point again.
    let killed = sim.is_none_or(|s| s.targeting().target_killed);
    if target.is_none()
        && attack.again.is_none()
        && let Some(p) = attack.point.take().filter(|_| rio && lantirn && bombs && !killed)
    {
        attack.again = Some((p, AGAIN));
    }
    if target.is_none()
        && let Some((p, wait)) = attack.again.take().filter(|_| rio && lantirn && bombs)
    {
        if wait > dt {
            attack.again = Some((p, wait - dt));
        } else if let Some(c) = combat.as_deref_mut() {
            c.designate_at(
                (p.0 / 32.0).round() as i32,
                (0x8000 as f64 - p.1 / 32.0).round() as i32,
            );
        }
        return;
    }
    let (Some(target), Some(sim)) = (target, sim) else {
        // Back to the route, the steering as it was.
        if attack.phase.take().is_some() {
            let done = if killed { "crew-say-target-destroyed" } else { "crew-say-off-target" };
            say(&mut chatter, done);
            a.orbit = None;
            if let Some(alt) = attack.alt_before.take()
                && a.autopilot()
            {
                a.autopilot_alt = alt;
            }
            if std::mem::take(&mut attack.glide) {
                a.glide = None;
            }
            attack.stage = Stage::Ingress;
            if let Some(s) = attack.steer.take()
                && panel.steer == SteerMode::AirToGround
            {
                panel.steer = s;
            }
        }
        attack.along = None;
        attack.hold = 0.0;
        return;
    };
    // The autopilot steers the pilot's heading, not the route's (`hud::advance_waypoints`),
    // high enough over the ground for the bomb.
    a.orbit = Some(crate::world::wu_to_bevy(target.0, target.1, a.ground_altitude as f64));
    if attack.phase.is_none() {
        attack.alt_before = Some(a.autopilot_alt).filter(|_| a.autopilot());
        attack.pattern = orders.pilot.pattern;
        attack.stage = Stage::Ingress;
    }
    // The F-14's HUD in A/G and a bomb selected (the A-6's attack button has its computer in
    // the mode, and its weapons are the armament panel's: the bombardier's).
    if tomcat {
        if attack.phase.is_none() {
            attack.steer = Some(panel.steer);
            attack.again = (hud.mode != crate::hud::HudMode::Gnd).then_some((target, AGAIN));
        } else if let Some((p, wait)) = attack.again.take().filter(|a| a.1 > dt) {
            attack.again = Some((p, wait - dt));
        }
        if panel.steer != SteerMode::AirToGround {
            panel.steer = SteerMode::AirToGround;
        }
    }
    if attack.phase.is_none() {
        say(&mut chatter, "crew-say-run-in");
    }
    attack.point = Some(target);
    // The Tornado's and the A-6's HUD in A/G too (the master mode key; the lock it lets go of is
    // designated again).
    if !tomcat {
        if attack.phase.is_none() && hud.mode != crate::hud::HudMode::Gnd {
            actions.write(ActionEvent(Action::HudGnd));
            attack.again = Some((target, AGAIN));
        } else if let Some((p, wait)) = attack.again.take().filter(|a| a.1 > dt) {
            attack.again = Some((p, wait - dt));
        }
    }
    let (bays, cur) = sim.bays();
    let weapon = if sim.gun_selected() { -1 } else { bays.get(cur).map_or(-1, |b| b.0) };
    // The bomb for the run, whatever the RIO selected meanwhile: the laser-guided one while
    // there are any (the LANTIRN guides it), else the first kind left. (All the stations of a
    // kind are one selection: the selected one may be the empty one.)
    // (The A-6's bomb is any its bombardier switched in; against a radar on the air, the Shrike.)
    let wanted = BOMBS.into_iter().find(|&w| bays.iter().any(|b| b.0 == w && b.1 > 0));
    let selected = if arm {
        weapon == SHRIKE_WEAPON
    } else {
        wanted.is_some_and(|w| w == weapon) || (intruder6 && BOMBS.contains(&weapon))
    };
    attack.select_wait -= dt;
    attack.shot_wait -= dt;
    if !selected && attack.select_wait <= 0.0 {
        attack.select_wait = SELECT_WAIT;
        actions.write(ActionEvent(Action::SelectWeapon));
    }

    let (east, north, _) = bevy_to_wu(pos.0);
    let (de, dn) = (target.0 - east, target.1 - north);
    let d = de.hypot(dn) * WU;
    let bearing = de.atan2(dn);
    let (heading, _, roll) = a.euler();
    let off = (bearing - heading as f64 + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
        - std::f64::consts::PI;
    // A Shrike is fired level, whatever the pattern.
    let pattern = if arm { Pattern::Level } else { attack.pattern };
    // How far ahead a bomb released level from here would fall (m).
    let agl_m = ((a.altitude - a.ground_altitude).max(0.0) as f64) * WU;
    let throw = a.knots() as f64 * 0.514_444 * (2.0 * agl_m / 9.81).sqrt();
    let mut phase = next_phase(attack.phase, d, off, heading, pattern, throw);
    if phase == Phase::RunIn && attack.phase != Some(Phase::RunIn) {
        // (Another pattern told meanwhile is the next run's.)
        attack.pattern = orders.pilot.pattern;
        attack.stage = Stage::Ingress;
    }
    let pattern = if arm { Pattern::Level } else { attack.pattern };
    // The pattern's profile: its height, its terrain following or its flight path.
    let agl = a.altitude - a.terrain_ahead.map_or(a.ground_altitude, |t| t.ground);
    let leg = match phase {
        Phase::RunIn => match run_in(pattern, attack.stage, d, agl) {
            Some((stage, leg)) => {
                if stage != attack.stage {
                    match (pattern, stage) {
                        (Pattern::Dive, Stage::Dive) => say(&mut chatter, "crew-say-rolling-in"),
                        (Pattern::PopUp, Stage::Pull) => say(&mut chatter, "crew-say-popping-up"),
                        (Pattern::Loft, Stage::Pull) => say(&mut chatter, "crew-say-pulling-up"),
                        _ => {}
                    }
                }
                attack.stage = stage;
                leg
            }
            // Too low (or too high) with no bomb gone: out, to come in again.
            None => {
                say(&mut chatter, "crew-say-again");
                phase = Phase::Extend(heading);
                attack.stage = Stage::Ingress;
                way_out(pattern, agl)
            }
        },
        Phase::Extend(_) => way_out(pattern, agl),
    };
    a.crew_tf = Some(match leg.follow {
        Some(c) => crate::flight::TfOrder::Follow(c),
        None => crate::flight::TfOrder::Off,
    });
    if a.autopilot() && leg.follow.is_none() {
        let ground = a.terrain_ahead.map_or(a.ground_altitude, |t| t.top.max(t.ground));
        let alt = crate::flight::view_z(ground + leg.height);
        if leg.exact || a.autopilot_alt < alt {
            a.autopilot_alt = alt;
        }
    }
    if leg.glide.is_some() || attack.glide {
        a.glide = leg.glide;
        attack.glide = leg.glide.is_some();
    }

    // The release: where the bomb falls now against the point.
    let drag = stealth_sim::ballistics::drag(30, sim.opts.fix_classic_bugs);
    let v = stealth_sim::ballistics::release_velocity(
        crate::flight::to_bam(heading) as i32,
        a.velocity as i32,
        a.climb_rate as i32,
    );
    let (n, spacing) = mfd.ripple();
    let half_stick = (n.max(1) - 1) as f64 * spacing as f64 / 2.0;
    let height = (a.altitude - a.ground_altitude) as f64;
    // A Shrike: fired from inside its reach, lined up; then away, to come again if the radar
    // still stands.
    if arm && selected && phase == Phase::RunIn {
        let zone = sim.launch_zone();
        let lined = off.abs() < SHRIKE_LINED_UP;
        if zone.is_some_and(|z| z.in_zone()) && lined && !mfd.master_safe && attack.shot_wait <= 0.0
        {
            actions.write(ActionEvent(Action::FireWeapon));
            attack.releases += 1;
            attack.shot_wait = SHRIKE_GAP;
            say(&mut chatter, "crew-say-shrike-away");
            phase = Phase::Extend(heading + BREAK_AWAY);
        } else if zone.is_some_and(|z| z.too_close()) || d < SHRIKE_LEAST {
            phase = Phase::Extend(heading + BREAK_AWAY);
        }
    }
    let solved = drag
        .filter(|_| !arm && selected && phase == Phase::RunIn)
        .and_then(|k| solution((east, north), height, v, target, half_stick, k));
    let mut along_now = None;
    // (A pop-up's bomb goes in the dive: on the way up it would be a loft's toss.)
    let climbing = pattern == Pattern::PopUp && attack.stage == Stage::Pull;
    if let Some((along, beside, vh)) = solved.filter(|_| !climbing) {
        along_now = Some(along);
        let most = if weapon == LGB { BESIDE_GUIDED } else { BESIDE_FREE };
        let good = beside.abs() * WU < most && roll.abs() < LEVEL;
        // The button held through the release point (the bomb goes there by itself in CCRP).
        if good && along > 0.0 && along / vh < HOLD_BEFORE {
            attack.hold = attack.hold.max(dt * 2.0);
        }
        if attack.along.is_some_and(|last| last > 0.0) && along <= 0.0 {
            // (The A-6's master arm is the bombardier's.)
            if good && !mfd.master_safe {
                actions.write(ActionEvent(Action::FireWeapon));
                attack.hold = HOLD_AFTER;
                attack.releases += 1;
                say(&mut chatter, "crew-say-bombs-away");
            } else {
                say(&mut chatter, "crew-say-again");
            }
            // Over the point and out, to come in again (a loft's toss: away from it).
            let away = if pattern == Pattern::Loft { BREAK_AWAY } else { 0.0 };
            phase = Phase::Extend(heading + away);
            attack.stage = Stage::Ingress;
        }
    } else if phase == Phase::RunIn && d < 500.0 {
        // Over the point with nothing to drop yet.
        phase = Phase::Extend(heading);
        say(&mut chatter, "crew-say-again");
    }
    attack.along = along_now;
    if attack.hold > 0.0 {
        attack.hold -= dt;
        controls.fire = true;
    }
    // Lined up by where the bomb would fall beside the point (the track's error: the nose's
    // leaves the drift out), once that is known and small.
    let aim = match solved {
        Some((_, beside, _)) if off.abs() < LINED_UP && d > 1_000.0 => beside * WU / d,
        _ => off,
    };
    let steer = match phase {
        // (The autopilot banks gently on a small error: it is steered past the point's bearing
        // to be lined up in time, the more so on the last of it.)
        Phase::RunIn => {
            let gain = if aim.abs() < FINE { LINE_UP_GAIN * FINE_GAIN } else { LINE_UP_GAIN };
            heading + (aim * gain).clamp(-1.0, 1.0) as f32
        }
        Phase::Extend(h) => h,
    };
    a.waypoint_bearing = crate::flight::to_bam(steer).rem_euclid(65536.0);
    a.ap_bank = Some(RUN_BANK);
    attack.phase = Some(phase);

    // Test aid `SM89_ATTACK_LOG`.
    attack.log += dt;
    if attack.log >= 1.0 && std::env::var_os("SM89_ATTACK_LOG").is_some() {
        attack.log = 0.0;
        eprintln!(
            "attack {:?} {:?}/{:?} agl={:.0} gamma={:.1} glide={:?} d={:.0} off={:.2} alt={:.0} kt={:.0} weapon={} solved={:?} releases={}",
            phase,
            pattern,
            attack.stage,
            agl,
            a.path_dir().y.clamp(-1.0, 1.0).asin().to_degrees(),
            a.glide.map(|g| (g.to_degrees() * 10.0).round() / 10.0),
            d,
            off,
            a.altitude,
            a.knots(),
            weapon,
            solved.map(|s| (s.0.round(), s.1.round())),
            attack.releases
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{Waypoint, Waypoints};

    #[test]
    fn only_points_near_the_targets_are_bombed() {
        let at = |east: f64, north: f64| Waypoint { east, north };
        let km = 1000.0 / WU;
        let w = Waypoints::planned(
            vec![at(0.0, 0.0), at(100.0 * km, 0.0), at(0.0, 100.0 * km), at(0.0, 0.0)],
            vec![0, 1, 2, 3],
        );
        assert!(in_target_area((100.0 * km, 3.0 * km), &w, None));
        assert!(in_target_area((-2.0 * km, 100.0 * km), &w, None));
        // The route's first point and the base are no targets.
        assert!(!in_target_area((1.0 * km, 1.0 * km), &w, None));
        assert!(!in_target_area((100.0 * km, 10.0 * km), &w, None));
        // The coordinates the bombardier keyed are.
        let keyed = Some(at(50.0 * km, 50.0 * km));
        assert!(in_target_area((51.0 * km, 50.0 * km), &w, keyed));
        assert!(!in_target_area((51.0 * km, 50.0 * km), &w, None));
    }

    #[test]
    fn he_runs_in_from_afar_and_extends_when_close_and_off() {
        let level = Pattern::Level;
        assert_eq!(next_phase(None, 20_000.0, 2.0, 0.5, level, 0.0), Phase::RunIn);
        assert_eq!(next_phase(None, 3_000.0, 0.1, 0.5, level, 0.0), Phase::RunIn);
        assert_eq!(next_phase(None, 3_000.0, 1.0, 0.5, level, 0.0), Phase::Extend(0.5));
        // Out until far enough with the point behind.
        let out = Some(Phase::Extend(0.5));
        assert_eq!(next_phase(out, 5_000.0, 3.0, 1.0, level, 0.0), Phase::Extend(0.5));
        assert_eq!(next_phase(out, 10_000.0, 1.0, 1.0, level, 0.0), Phase::Extend(0.5));
        assert_eq!(next_phase(out, 10_000.0, 3.0, 1.0, level, 0.0), Phase::RunIn);
        assert_eq!(next_phase(Some(Phase::RunIn), 100.0, 3.0, 1.0, level, 0.0), Phase::RunIn);
        // A pop-up needs its run, lined up or not, and flies out farther for it.
        assert_eq!(next_phase(None, 3_000.0, 0.1, 0.5, Pattern::PopUp, 0.0), Phase::Extend(0.5));
        assert_eq!(next_phase(out, 10_000.0, 3.0, 1.0, Pattern::PopUp, 0.0), Phase::Extend(0.5));
        assert_eq!(next_phase(out, 16_500.0, 3.0, 1.0, Pattern::PopUp, 0.0), Phase::RunIn);
        // From high up the bomb falls far ahead: a longer run to be lined up in time.
        assert_eq!(next_phase(None, 8_000.0, 1.0, 0.5, level, 6_500.0), Phase::Extend(0.5));
        assert_eq!(next_phase(out, 10_000.0, 3.0, 1.0, level, 6_500.0), Phase::Extend(0.5));
        assert_eq!(next_phase(out, 13_600.0, 3.0, 1.0, level, 6_500.0), Phase::RunIn);
    }

    #[test]
    fn a_dive_rolls_in_from_high_onto_a_point_past_the_target() {
        // Far out: level at the entry height.
        let (stage, leg) = run_in(Pattern::Dive, Stage::Ingress, 15_000.0, 8_000.0).unwrap();
        assert_eq!(stage, Stage::Ingress);
        assert_eq!((leg.height, leg.exact, leg.glide), (DIVE_ENTRY, true, None));
        // Near enough: down, the flight path at the point beyond the target.
        let (stage, leg) = run_in(Pattern::Dive, Stage::Ingress, 6_000.0, 8_000.0).unwrap();
        assert_eq!(stage, Stage::Dive);
        let g = leg.glide.unwrap();
        assert!((-0.6..-0.4).contains(&g), "{g}");
        // Too low to roll in: a level pass.
        assert_eq!(
            run_in(Pattern::Dive, Stage::Ingress, 3_000.0, 3_000.0).unwrap().0,
            Stage::Ingress
        );
        // No release by the floor: out.
        assert!(run_in(Pattern::Dive, Stage::Dive, 1_500.0, 1_900.0).is_none());
        assert_eq!(way_out(Pattern::Dive, 2_500.0).glide, Some(RECOVER));
        assert_eq!(way_out(Pattern::Dive, 7_000.0).glide, None);
    }

    #[test]
    fn a_pop_up_comes_in_low_pulls_up_and_dives() {
        let p = Pattern::PopUp;
        let (stage, leg) = run_in(p, Stage::Ingress, 12_500.0, 500.0).unwrap();
        assert_eq!((stage, leg.follow), (Stage::Ingress, Some(POPUP_CLEARANCE)));
        let (stage, leg) = run_in(p, Stage::Ingress, 8_900.0, 500.0).unwrap();
        assert_eq!((stage, leg.glide, leg.follow), (Stage::Pull, Some(POPUP_CLIMB), None));
        let (stage, leg) = run_in(p, Stage::Pull, 5_000.0, 2_600.0).unwrap();
        assert_eq!(stage, Stage::Dive);
        assert!(leg.glide.unwrap() < -0.1);
        assert!(run_in(p, Stage::Dive, 1_000.0, 500.0).is_none());
    }

    #[test]
    fn a_laydown_stays_low_and_a_loft_pulls_up_short_of_the_point() {
        let (stage, leg) = run_in(Pattern::Laydown, Stage::Ingress, 2_000.0, 400.0).unwrap();
        assert_eq!((stage, leg.follow), (Stage::Ingress, Some(LAYDOWN_CLEARANCE)));
        let (stage, leg) = run_in(Pattern::Loft, Stage::Ingress, 8_000.0, 500.0).unwrap();
        assert_eq!((stage, leg.glide), (Stage::Ingress, None));
        assert!(leg.follow.is_some());
        let (stage, leg) = run_in(Pattern::Loft, Stage::Ingress, 6_000.0, 500.0).unwrap();
        assert_eq!((stage, leg.glide), (Stage::Pull, Some(LOFT_CLIMB)));
        assert!(run_in(Pattern::Loft, Stage::Pull, 3_000.0, 5_100.0).is_none());
        assert_eq!(
            run_in(Pattern::Level, Stage::Ingress, 5_000.0, 6_000.0).unwrap().1.height,
            HEIGHT_LEAST
        );
    }

    #[test]
    fn the_release_point_is_where_the_bomb_falls_onto_the_target() {
        let drag = stealth_sim::ballistics::drag(30, true).unwrap();
        // Northward at 700 ft/s, 8000 ft up.
        let v = [0.0, -700.0, 0.0];
        let (d, _) = stealth_sim::ballistics::impact(
            v,
            drag,
            8000.0 - stealth_sim::ballistics::RELEASE_DROP,
            1.0 / crate::combat::FS as f64,
        )
        .unwrap();
        let throw = -d[1];
        assert!(throw > 5000.0, "{throw}");
        // Short of the release point, at it, past it; a target off to the east is beside.
        let s = |north: f64, east: f64| {
            solution((0.0, 0.0), 8000.0, v, (east, north), 0.0, drag).unwrap()
        };
        assert!(s(throw + 1000.0, 0.0).0 > 999.0);
        assert!(s(throw, 0.0).0.abs() < 1e-6);
        assert!(s(throw - 500.0, 0.0).0 < -499.0);
        assert!(s(throw, 0.0).1.abs() < 1e-6);
        assert!((s(throw, 300.0).1.abs() - 300.0).abs() < 1e-6);
        // A ripple starts half its stick early.
        let half = solution((0.0, 0.0), 8000.0, v, (0.0, throw), 200.0, drag).unwrap();
        assert!((half.0 + 200.0).abs() < 1e-6);
    }
}
