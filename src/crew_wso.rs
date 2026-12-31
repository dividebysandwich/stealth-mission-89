//! The AI in the other seat while the player flies: the RIO, the B/N, the WSO, the EWO, the
//! CPG, the gunner. He takes the player's orders from the radio menu's crew station
//! (`crew_orders`) and says what he does on the intercom (`crew_chatter`):
//!
//! - **Attack the primary / the secondary**: the mission's target designated once it is in
//!   reach ahead (an aircraft locked), and again if the designation is lost. The F-14's and
//!   the A-6's automatic back-seaters do it with their own sets (`tomcat::crew`,
//!   `intruder::crew`).
//! - **Engage the nearest air threat**: the nearest hostile aircraft on the displays locked.
//! - **Engage the nearest ground threat**: the nearest hostile radar on the displays, else the
//!   nearest anti-aircraft gun or missile team in sight, locked.
//!
//! In a jet the weapons are the pilot's: the back-seater sets the target up and calls it. A
//! helicopter's gunner fires his missiles at it (Hellfires at the ground, Stingers at an
//! aircraft; the chin gun close in while it follows his sight), the AC-130's his side guns
//! while they bear, unless told to hold fire.
//!
//! The order done (the target destroyed, the aircraft gone) he says so and goes back to what
//! he does by himself: calling the bandits and the radars that come up.

use std::collections::HashSet;

use bevy::prelude::*;
use stealth_i18n::{Text, text};
use stealth_sim::{ENEMY_SLOTS, oflags};

use crate::aircraft::AircraftKind;
use crate::crew_chatter::Chatter;
use crate::crew_orders::{CrewCall, CrewOrders, Role, WsoOrder};
use crate::flight::{Aircraft, FlightSystems, Player};
use crate::input::{Action, ActionEvent};
use crate::mfd::{Contact, ContactKind, ContactRef, Contacts};
use crate::world::{WU, WorldPos, bevy_to_wu};

pub struct CrewWsoPlugin;

impl Plugin for CrewWsoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrewWso>()
            .add_systems(OnExit(crate::settings::AppState::Flight), |mut w: ResMut<CrewWso>| {
                *w = CrewWso::default()
            })
            .add_systems(
                Update,
                work.after(crate::input::InputSystemsSet)
                    .after(crate::script::ScriptSet)
                    .before(FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// Seconds between his looks at the picture.
const LOOK: f32 = 0.5;
/// A target of the route is designated this close ahead (m), within this angle of the nose
/// (rad); a gunner's (his sight turns) within this range all round.
const DESIGNATE_RANGE: f64 = 37_000.0;
const DESIGNATE_CONE: f64 = 1.0;
const GUNNER_RANGE: f64 = 12_000.0;
/// Hostile aircraft are his to engage and to call this close (m).
const AIR_REACH: f64 = 75_000.0;
/// Radars on the displays this close (m), guns and missile teams seen this close.
const RADAR_REACH: f64 = 60_000.0;
const GUN_REACH: f64 = 10_000.0;
/// A lock asked for again this long after the last (s), while it does not hold.
const LOCK_EVERY: f32 = 2.0;
/// Seconds between a gunner's presses of the weapon key and of the master mode's, and between
/// his missiles.
const SELECT_WAIT: f32 = 0.5;
const SHOT_GAP: f32 = 4.0;
/// The chin gun fires this close (m).
const GUN_RANGE: f64 = 1_500.0;
/// The gunship's side guns fire this close (m).
const SIDE_GUN_RANGE: i32 = 7_000;
/// A bandit is called this often at most (s), a radar's lock and its launch.
const BANDIT_EVERY: f64 = 20.0;
const SPIKE_EVERY: f64 = 60.0;
const LAUNCH_EVERY: f64 = 15.0;

/// What he works on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Target {
    /// The mission's primary (0) or secondary (1) target.
    Mission(u8),
    Air(ContactRef),
    /// A world object (a radar site).
    Object(usize),
    /// A ground unit (a gun, a missile team).
    Unit(usize),
}

/// The AI back-seater's state.
#[derive(Resource, Default)]
pub struct CrewWso {
    wait: f32,
    target: Option<Target>,
    /// The target was set up (designated or locked) and said so.
    set_up: bool,
    lock_wait: f32,
    tries: u8,
    select_wait: f32,
    shot_wait: f32,
    /// The trigger a gunner holds (the gunship's side guns, the chin gun).
    fire: bool,
    gun: bool,
    /// Rounds a gunner fired (the test aid's count).
    pub shots: u32,
    /// The aircraft called already (the F-14's: as contacts its IFF has yet to ask), and the
    /// mission's targets seen done.
    called: HashSet<ContactRef>,
    asked: HashSet<ContactRef>,
    done: [bool; 2],
}

impl CrewWso {
    /// The mission target the F-14's and the A-6's automatic back-seaters are to designate
    /// (0 primary, 1 secondary).
    pub fn ordered_target(orders: &CrewOrders) -> Option<usize> {
        match orders.wso {
            Some(WsoOrder::Attack(k)) => Some(k as usize),
            _ => None,
        }
    }
}

/// A point this close (m) to the designated one is the same target.
const SAME_SPOT: f64 = 150.0;

/// The designated ground point the F-14's and the A-6's automatic back-seaters keep, whatever
/// the route goes on to, until it is destroyed or the player moves on (`Picked`, an order, the
/// lock cleared).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Where it is (wu east, north).
    pub at: (f64, f64),
    /// What stood there is destroyed, or the mission's target there is done.
    pub dead: bool,
}

impl Spot {
    pub fn of(
        contacts: &Contacts,
        sim: &stealth_sim::Sim,
        waypoints: &crate::hud::Waypoints,
    ) -> Option<Self> {
        let mut spot = Self { at: contacts.ground_lock?, dead: false };
        let aim = sim.targeting();
        let object = aim.ground.filter(|&g| g > 0).and_then(|g| sim.objects().get(g));
        let o = sim.objectives();
        spot.dead = aim.target_killed
            || object.is_some_and(|o| o.flags & oflags::DESTROYED != 0)
            || [o.primary_done, o.secondary_done].into_iter().enumerate().any(|(k, done)| {
                done && target_point(waypoints, k)
                    .and_then(|i| waypoints.points.get(i))
                    .is_some_and(|wp| spot.on(wp))
            });
        Some(spot)
    }

    /// It is at this waypoint.
    pub fn on(&self, wp: &crate::hud::Waypoint) -> bool {
        (wp.east - self.at.0).hypot(wp.north - self.at.1) * WU < SAME_SPOT
    }
}

/// The waypoint of the mission's target `k` (0 primary, 1 secondary), if it has one.
pub fn target_point(waypoints: &crate::hud::Waypoints, k: usize) -> Option<usize> {
    let i = waypoints.anchors.get(k + 1).copied().unwrap_or(k + 1);
    (i < waypoints.points.len()).then_some(i)
}

/// The waypoint the player steps to by hand: a target of the mission there is the one he moved
/// on to. The route going on by itself as a point is reached is no such choice.
#[derive(Debug, Default)]
pub struct Picked {
    /// The current waypoint and the route's own (`Waypoints::mission_current`) last seen: only
    /// the route going on changes both.
    seen: Option<(usize, usize)>,
    target: Option<usize>,
    /// Another point was picked by hand since the last look.
    pub by_hand: bool,
}

impl Picked {
    /// The mission's target picked (0 primary, 1 secondary), until it is `done` or the current
    /// waypoint changes.
    pub fn look(&mut self, waypoints: &crate::hud::Waypoints, done: [bool; 2]) -> Option<usize> {
        let now = (waypoints.current, waypoints.mission_current);
        let was = self.seen.replace(now).unwrap_or(now);
        self.by_hand = was.0 != now.0 && was.1 == now.1;
        if was.0 != now.0 {
            self.target = (0..2)
                .filter(|_| self.by_hand)
                .find(|&k| target_point(waypoints, k) == Some(now.0));
        }
        self.target = self.target.filter(|&k| !done[k]);
        self.target
    }
}

/// The clock position (1..=12) of a bearing `rel` rad off the nose (clockwise).
pub fn clock(rel: f32) -> u32 {
    let h = (rel.to_degrees().rem_euclid(360.0) / 30.0).round() as u32 % 12;
    if h == 0 { 12 } else { h }
}

/// Nautical miles, rounded, at least 1.
fn miles(m: f64) -> u32 {
    (m / 1852.0).round().max(1.0) as u32
}

/// The nearest aircraft on the displays that is no friend: what locks it, and how far it is
/// (m). The F-14's are friends or foes by what its own IFF found (`iff`: unknown until the RIO
/// has interrogated them), the others' by what their displays show.
fn nearest_air(
    contacts: &Contacts,
    iff: Option<&crate::awg9::Awg9>,
    east: f64,
    north: f64,
) -> Option<(ContactRef, Contact, f64)> {
    contacts
        .shown()
        .filter(|c| matches!(c.kind, ContactKind::Aircraft | ContactKind::Drone) && !c.own)
        .filter(|c| match (iff, c.target) {
            (Some(iff), Some(r)) => iff.identity(r) != Some(true),
            _ => !c.friendly && c.identity != Some(true),
        })
        .filter_map(|c| match c.target {
            Some(r @ (ContactRef::Unit(_) | ContactRef::Pilot(_))) => {
                Some((r, *c, (c.east - east).hypot(c.north - north) * WU))
            }
            _ => None,
        })
        .filter(|t| t.2 < AIR_REACH)
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// The nearest ground threat: a hostile radar on the displays, else an anti-aircraft gun or a
/// missile team in sight; where it is (wu east, north) and how far (m).
fn nearest_ground(
    contacts: &Contacts,
    sim: &stealth_sim::Sim,
    east: f64,
    north: f64,
) -> Option<(Target, (f64, f64), f64)> {
    let radar = contacts
        .shown()
        .filter(|c| c.kind == ContactKind::GroundRadar && !c.friendly && c.threat.is_some())
        .filter_map(|c| match c.target {
            Some(ContactRef::Object(i)) => {
                let d = (c.east - east).hypot(c.north - north) * WU;
                Some((Target::Object(i), (c.east, c.north), d))
            }
            _ => None,
        })
        .filter(|t| t.2 < RADAR_REACH)
        .min_by(|a, b| a.2.total_cmp(&b.2));
    let gun = sim
        .units()
        .iter()
        .enumerate()
        .filter(|(_, u)| !u.destroyed && !u.gone && !u.kind.unarmed() && !u.kind.blue_gun())
        .map(|(k, u)| {
            let (x, y) = u.map_xy();
            let at = (x * 32.0, (0x8000 as f64 - y) * 32.0);
            (Target::Unit(k), at, (at.0 - east).hypot(at.1 - north) * WU)
        })
        .filter(|t| t.2 < GUN_REACH)
        .min_by(|a, b| a.2.total_cmp(&b.2));
    // (The guns shoot from close: the nearer of the two.)
    match (radar, gun) {
        (Some(r), Some(g)) => Some(if g.2 < r.2 { g } else { r }),
        (r, g) => r.or(g),
    }
}

/// The back-seater at work: the orders taken, the target set up and kept, a gunner's fire, the
/// calls.
#[allow(clippy::too_many_arguments)]
fn work(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    contacts: Res<Contacts>,
    emitters: Res<crate::rwr::Emitters>,
    waypoints: Res<crate::hud::Waypoints>,
    hud: Res<crate::hud::HudState>,
    mut mfd: ResMut<crate::mfd::MfdState>,
    mut combat: Option<ResMut<crate::combat::Combat>>,
    mut orders: ResMut<CrewOrders>,
    mut chatter: ResMut<Chatter>,
    mut state: ResMut<CrewWso>,
    mut controls: ResMut<crate::input::FlightControls>,
    (mut actions, mut locks, mut tracks): (
        MessageWriter<ActionEvent>,
        MessageWriter<crate::avionics::LockRequest>,
        MessageWriter<crate::avionics::PodTrack>,
    ),
    awg9: Option<Res<crate::awg9::Awg9>>,
    player: Query<(&Aircraft, &WorldPos), With<Player>>,
) {
    let dt = time.delta_secs();
    let kind = settings.aircraft;
    let role = combat
        .as_deref()
        .and_then(|c| crate::crew_orders::ai_crewman(kind, manning.as_deref(), &c.sim))
        .filter(|r| *r != Role::Pilot);
    let (Some(role), Some(combat), Ok((a, pos))) = (role, combat.as_deref_mut(), player.single())
    else {
        if state.target.is_some() || orders.wso.is_some() || orders.hold_fire {
            let keep = (std::mem::take(&mut state.called), state.done, state.shots);
            let asked = std::mem::take(&mut state.asked);
            *state = CrewWso { called: keep.0, asked, done: keep.1, shots: keep.2, ..default() };
            orders.wso = None;
            orders.hold_fire = false;
        }
        return;
    };
    if a.ended.is_some() {
        return;
    }
    // The triggers he holds, every frame.
    if state.fire && !orders.hold_fire {
        controls.fire = true;
    }
    if state.gun && !orders.hold_fire {
        controls.gun = true;
    }
    state.lock_wait -= dt;
    state.select_wait -= dt;
    state.shot_wait -= dt;
    state.wait -= dt;
    if state.wait > 0.0 {
        return;
    }
    state.wait = LOOK;
    state.fire = false;
    state.gun = false;

    let name = role.name();
    let t = |id: &str| Text::new(id);
    // The F-14's own IFF tells its friends from its foes (the RIO interrogates what the radar
    // holds, `tomcat::crew`).
    let iff = awg9.as_deref().filter(|_| kind == AircraftKind::F14);
    let (east, north, _) = bevy_to_wu(pos.0);
    let (heading, ..) = a.euler();
    let rel = |e: f64, n: f64| ((e - east) as f32).atan2((n - north) as f32) - heading;
    let anchor = |i: usize| waypoints.anchors.get(i).copied().unwrap_or(i);
    let done = combat.sim.objectives();
    let done = [done.primary_done, done.secondary_done];

    // His orders.
    for call in orders.take_wso(role) {
        let said = match call {
            CrewCall::AttackPrimary | CrewCall::AttackSecondary => {
                let k = (call == CrewCall::AttackSecondary) as usize;
                if waypoints.points.get(anchor(k + 1)).is_none() {
                    // (A mission may have no secondary target.)
                    t("crew-unable-no-point")
                } else if done[k] {
                    t(if k == 0 {
                        "crew-unable-primary-done"
                    } else {
                        "crew-unable-secondary-done"
                    })
                } else {
                    orders.wso = Some(WsoOrder::Attack(k as u8));
                    state.target = Some(Target::Mission(k as u8));
                    state.set_up = false;
                    t(if k == 0 { "crew-ack-attack-primary" } else { "crew-ack-attack-secondary" })
                }
            }
            CrewCall::EngageAir => match nearest_air(&contacts, iff, east, north) {
                Some((r, c, d)) => {
                    orders.wso = Some(WsoOrder::EngageAir);
                    state.target = Some(Target::Air(r));
                    state.set_up = false;
                    state.called.insert(r);
                    text!(
                        "crew-ack-engage-air",
                        clock = clock(rel(c.east, c.north)),
                        miles = miles(d)
                    )
                }
                None => t("crew-unable-no-bandit"),
            },
            CrewCall::EngageGround => match nearest_ground(&contacts, &combat.sim, east, north) {
                Some((target, at, d)) => {
                    orders.wso = Some(WsoOrder::EngageGround);
                    state.target = Some(target);
                    state.set_up = false;
                    text!(
                        "crew-ack-engage-ground",
                        clock = clock(rel(at.0, at.1)),
                        miles = miles(d)
                    )
                }
                None => t("crew-unable-no-threat"),
            },
            CrewCall::HoldFire => {
                orders.hold_fire = true;
                t("crew-ack-hold-fire")
            }
            CrewCall::Resume => {
                if state.target.take().is_some() && state.set_up {
                    combat.clear_target();
                }
                orders.wso = None;
                orders.hold_fire = false;
                state.set_up = false;
                t("crew-ack-resume")
            }
            _ => continue,
        };
        chatter.crew(&name, said);
    }

    // The mission's targets done: said once, by whoever killed them.
    for k in 0..2 {
        if done[k] && !state.done[k] {
            let id =
                if k == 0 { "crew-say-primary-destroyed" } else { "crew-say-secondary-destroyed" };
            chatter.crew(&name, t(id));
        }
    }
    state.done = done;

    // The target he works on: where it is, whether it still stands, whether the lock holds.
    let sim = &combat.sim;
    let locked_at = |at: (f64, f64)| {
        contacts.ground_lock.is_some_and(|g| (g.0 - at.0).hypot(g.1 - at.1) * WU < 150.0)
    };
    // (at, gone, held, air)
    let status = state.target.and_then(|target| match target {
        Target::Mission(k) => {
            let slot = sim.target_slots()[k as usize];
            if (5..=8).contains(&slot.mission_type) {
                // An aircraft to shoot down: the mission's flight unit 0.
                let r = ContactRef::Unit(0);
                let c = contacts.list.iter().find(|c| c.target == Some(r));
                let at = c.map(|c| (c.east, c.north));
                Some((at, done[k as usize], contacts.locked == Some(r), true))
            } else {
                let wp = waypoints.points.get(anchor(k as usize + 1))?;
                let at = (wp.east, wp.north);
                // (What stood at the point is destroyed: done, whatever the mission asks
                // for beyond that.)
                let held = locked_at(at);
                let aim = sim.targeting();
                let wrecked = aim.ground.filter(|&g| g > 0).and_then(|g| sim.objects().get(g));
                let dead = held
                    && (aim.target_killed
                        || wrecked.is_some_and(|o| o.flags & oflags::DESTROYED != 0));
                Some((Some(at), done[k as usize] || dead, held, false))
            }
        }
        Target::Air(r) => {
            let c = contacts.list.iter().find(|c| c.target == Some(r));
            Some((c.map(|c| (c.east, c.north)), c.is_none(), contacts.locked == Some(r), true))
        }
        Target::Object(i) => {
            let o = sim.objects().get(i)?;
            let at = (o.x as f64 * 32.0, (0x8000 - o.y) as f64 * 32.0);
            let gone = o.flags & oflags::DESTROYED != 0;
            Some((Some(at), gone, contacts.locked == Some(ContactRef::Object(i)), false))
        }
        Target::Unit(k) => {
            let u = sim.units().get(k)?;
            let (x, y) = u.map_xy();
            let at = (x * 32.0, (0x8000 as f64 - y) * 32.0);
            Some((Some(at), u.destroyed || u.gone, locked_at(at), false))
        }
    });
    let Some((at, gone, held, air)) = status else {
        if state.target.take().is_some() {
            orders.wso = None;
        }
        callouts(
            &mut state,
            &mut chatter,
            &contacts,
            iff,
            &emitters,
            &name,
            (east, north),
            heading,
        );
        return;
    };
    // The F-14's IFF found the aircraft he was told to engage a friend: off it.
    if let (Some(Target::Air(r)), Some(iff)) = (state.target, iff)
        && iff.identity(r) == Some(true)
    {
        chatter.crew(&name, t("crew-say-friendly"));
        if state.set_up {
            combat.clear_target();
        }
        state.target = None;
        state.set_up = false;
        orders.wso = None;
        return;
    }
    if gone {
        // Done: back to what he was doing.
        let said = match state.target {
            Some(Target::Mission(k)) => done[k as usize],
            _ => false,
        };
        // (One call a kill: the kill calls may have made it, `kill_calls`.)
        if !said
            && chatter.may(crate::kill_calls::CREW_KILL_TOPIC, crate::kill_calls::CREW_KILL_EVERY)
        {
            let id = if air { "crew-say-splash" } else { "crew-say-threat-destroyed" };
            chatter.crew(&name, t(id));
        }
        chatter.crew(&name, t("crew-say-resuming"));
        state.target = None;
        state.set_up = false;
        orders.wso = None;
        return;
    }
    let Some(at) = at else { return };
    let d = (at.0 - east).hypot(at.1 - north) * WU;
    let off = crate::crew_combat::wrap(rel(at.0, at.1));

    // Set up: designated or locked once in reach, again while it does not hold.
    let own_set = matches!(kind, AircraftKind::F14 | AircraftKind::A6)
        && matches!(state.target, Some(Target::Mission(_)))
        && !air;
    let in_reach = if role.fires() {
        d < GUNNER_RANGE
    } else {
        d < DESIGNATE_RANGE && (off.abs() as f64) < DESIGNATE_CONE
    };
    if !held && in_reach && !own_set && state.lock_wait <= 0.0 {
        // (Asked less often while it will not hold: the target in cloud, say.)
        state.tries = (state.tries + 1).min(5);
        state.lock_wait = LOCK_EVERY * state.tries as f32;
        // (The pod follows the lock.)
        if role.fires() && mfd.av.tgp.mode != crate::avionics::TgpMode::Slaved {
            mfd.av.tgp.mode = crate::avionics::TgpMode::Slaved;
        }
        match state.target {
            Some(Target::Mission(_)) if air => {
                locks.write(crate::avionics::LockRequest(ContactRef::Unit(0)));
            }
            Some(Target::Air(r)) => {
                locks.write(crate::avionics::LockRequest(r));
            }
            Some(Target::Object(i)) => {
                locks.write(crate::avionics::LockRequest(ContactRef::Object(i)));
            }
            Some(Target::Unit(k)) => {
                tracks.write(crate::avionics::PodTrack(k));
            }
            _ => {
                let (x, y) = (at.0 / 32.0, 0x8000 as f64 - at.1 / 32.0);
                combat.designate_at(x.round() as i32, y.round() as i32);
            }
        }
    }
    if held {
        state.tries = 0;
    }
    if held && !state.set_up {
        state.set_up = true;
        let id = if air { "crew-say-locked" } else { "crew-say-designated" };
        chatter.crew(&name, text!(id, clock = clock(off), miles = miles(d)));
    }
    if !role.fires() || orders.hold_fire || !held {
        return;
    }

    // A gunner's fire.
    let sim = &combat.sim;
    if kind.spectre() {
        // The side guns, while they bear.
        match sim.side_guns() {
            Some(g) if !g.out_of_gimbal && g.range > 0 && g.range < SIDE_GUN_RANGE => {
                if g.rounds[g.gun as usize] > 0 {
                    state.fire = true;
                    if chatter.crew_once("crew-guns", 20.0, &name, t("crew-say-guns")) {
                        state.shots += 1;
                    }
                } else {
                    chatter.crew_once("crew-winchester", 60.0, &name, t("crew-say-winchester"));
                }
            }
            Some(_) => {
                chatter.crew_once("crew-gimbal", 30.0, &name, t("crew-say-no-gimbal"));
            }
            None => {}
        }
        return;
    }
    // A helicopter's: the master mode for the target, the missile for it, fired from inside its
    // zone, one at a time; the chin gun close in while it follows the sight.
    let mode = if air { crate::hud::HudMode::Air } else { crate::hud::HudMode::Gnd };
    if hud.mode != mode {
        if state.select_wait <= 0.0 {
            state.select_wait = SELECT_WAIT;
            actions.write(ActionEvent(if air { Action::HudAir } else { Action::HudGnd }));
        }
        return;
    }
    let (bays, cur) = sim.bays();
    let selected = if sim.gun_selected() { -1 } else { bays.get(cur).map_or(-1, |b| b.0) };
    // Test aid `SM89_CREW_WSO_LOG`.
    if std::env::var_os("SM89_CREW_WSO_LOG").is_some() {
        info!(
            "crew gunner: d {d:.0} off {off:.2} selected {selected} bays {bays:?} zone {:?} proj {:?} killed {} lock {:?}",
            sim.launch_zone(),
            sim.active_projectiles().iter().map(|p| (p.0, p.1.ttl, p.3)).collect::<Vec<_>>(),
            sim.targeting().target_killed,
            sim.targeting().ground,
        );
    }
    let missile = if air { crate::loadout::STINGER } else { crate::loadout::HELLFIRE } as i32;
    let aboard = bays.iter().any(|b| b.0 == missile && b.1 > 0);
    if !aboard {
        // Nothing for it but the gun.
        if !kind.kiowa() && sim.gun_on_pod() && sim.gun_ammo() > 0 && d < GUN_RANGE && !air {
            state.gun = true;
            chatter.crew_once("crew-guns", 20.0, &name, t("crew-say-guns"));
        } else {
            chatter.crew_once("crew-winchester", 60.0, &name, t("crew-say-winchester"));
        }
        return;
    }
    if selected != missile {
        if state.select_wait <= 0.0 {
            state.select_wait = SELECT_WAIT;
            actions.write(ActionEvent(Action::SelectWeapon));
        }
        return;
    }
    let in_flight =
        sim.active_projectiles().iter().any(|(s, m, _, _)| *s >= ENEMY_SLOTS && m.ttl != 0);
    if sim.launch_zone().is_some_and(|z| z.in_zone())
        && !in_flight
        && !mfd.master_safe
        && state.shot_wait <= 0.0
    {
        state.shot_wait = SHOT_GAP;
        state.shots += 1;
        info!("crew gunner: fires weapon {selected} at {d:.0} m");
        actions.write(ActionEvent(Action::FireWeapon));
        chatter.crew(&name, t(if air { "crew-say-fox-two" } else { "crew-say-rifle" }));
    }
}

/// What he calls by himself: a new hostile aircraft, a radar locking on, a launch.
#[allow(clippy::too_many_arguments)]
fn callouts(
    state: &mut CrewWso,
    chatter: &mut Chatter,
    contacts: &Contacts,
    iff: Option<&crate::awg9::Awg9>,
    emitters: &crate::rwr::Emitters,
    name: &Text,
    (east, north): (f64, f64),
    heading: f32,
) {
    let rel = |e: f64, n: f64| ((e - east) as f32).atan2((n - north) as f32) - heading;
    if let Some((r, c, d)) = nearest_air(contacts, iff, east, north) {
        // (The F-14's: a contact until its IFF has asked it, a bandit once it gave no answer.)
        let unknown = iff.is_some_and(|i| i.identity(r).is_none());
        let (said, id) = if unknown {
            (&mut state.asked, "crew-say-contact")
        } else {
            (&mut state.called, "crew-say-bandit")
        };
        if !said.contains(&r) && chatter.may(id, BANDIT_EVERY) {
            said.insert(r);
            let said = text!(id, clock = clock(rel(c.east, c.north)), miles = miles(d));
            chatter.crew(name, said);
        }
    }
    // (The list is sorted most dangerous first.)
    if let Some(e) = emitters.list.iter().find(|e| e.launch) {
        let said = text!("crew-say-launch", clock = clock(e.rel_bearing));
        chatter.crew_once("crew-launch", LAUNCH_EVERY, name, said);
    } else if let Some(e) = emitters.list.iter().find(|e| e.tracking && !e.air) {
        if chatter.may(&format!("crew-spike-{:?}", e.source), SPIKE_EVERY) {
            let said =
                text!("crew-say-spike", label = e.label.as_str(), clock = clock(e.rel_bearing));
            chatter.crew(name, said);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_waypoint_picked_by_hand_moves_him_on() {
        let p = |k: f64| crate::hud::Waypoint { east: k * 10_000.0, north: 0.0 };
        let mut w = crate::hud::Waypoints::planned((0..4).map(|k| p(k as f64)).collect(), vec![]);
        let mut picked = Picked::default();
        let open = [false; 2];
        assert_eq!(picked.look(&w, open), None);
        // The route goes on to the primary and the secondary by itself.
        for i in [1, 2] {
            (w.current, w.mission_current) = (i, i);
            assert_eq!((picked.look(&w, open), picked.by_hand), (None, false));
        }
        // Back to the primary by hand, and on to the secondary: until it is done.
        w.current = 1;
        assert_eq!((picked.look(&w, open), picked.by_hand), (Some(0), true));
        assert_eq!((picked.look(&w, open), picked.by_hand), (Some(0), false));
        w.current = 2;
        assert_eq!(picked.look(&w, open), Some(1));
        assert_eq!(picked.look(&w, [false, true]), None);
        // Home by hand: no target.
        w.current = 3;
        assert_eq!((picked.look(&w, open), picked.by_hand), (None, true));
    }

    #[test]
    fn a_spot_is_on_the_waypoint_it_was_designated_at() {
        let at = |east: f64| crate::hud::Waypoint { east, north: 0.0 };
        let spot = Spot { at: (0.0, 0.0), dead: false };
        assert!(spot.on(&at(100.0 / WU)) && !spot.on(&at(200.0 / WU)));
    }

    #[test]
    fn clock_positions() {
        assert_eq!(clock(0.0), 12);
        assert_eq!(clock(std::f32::consts::FRAC_PI_2), 3);
        assert_eq!(clock(std::f32::consts::PI), 6);
        assert_eq!(clock(-std::f32::consts::FRAC_PI_2), 9);
        assert_eq!(clock(-0.2), 12);
        assert_eq!(clock(0.5), 1);
    }

    #[test]
    fn miles_are_whole_and_never_none() {
        assert_eq!(miles(100.0), 1);
        assert_eq!(miles(18_520.0), 10);
    }

    fn air(target: ContactRef, east: f64, friendly: bool) -> Contact {
        Contact {
            kind: ContactKind::Aircraft,
            east,
            north: 0.0,
            alt: 0.0,
            heading: 0,
            friendly,
            identity: None,
            target: Some(target),
            threat: None,
            seen: true,
            own: false,
            jammer: false,
            speed: 0.0,
        }
    }

    #[test]
    fn the_nearest_hostile_aircraft_shown_is_his() {
        let km = 1000.0 / WU;
        let mut contacts = Contacts::default();
        contacts.list.push(air(ContactRef::Unit(1), 30.0 * km, false));
        contacts.list.push(air(ContactRef::Unit(2), 10.0 * km, true));
        contacts.list.push(air(ContactRef::Unit(3), 20.0 * km, false));
        let mut unseen = air(ContactRef::Unit(4), 5.0 * km, false);
        unseen.seen = false;
        contacts.list.push(unseen);
        let (r, _, d) = nearest_air(&contacts, None, 0.0, 0.0).unwrap();
        assert_eq!(r, ContactRef::Unit(3));
        assert!((d - 20_000.0).abs() < 1.0);
        // Too far: none.
        let mut far = Contacts::default();
        far.list.push(air(ContactRef::Unit(1), 200.0 * km, false));
        assert!(nearest_air(&far, None, 0.0, 0.0).is_none());
    }
}
