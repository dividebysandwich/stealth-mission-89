//! The AI pilot fights for the player in the other seat of his own aircraft (the RIO's, the
//! weapon systems officer's, the bombardier/navigator's, the gunner's):
//!
//! - A missile homing on the aircraft (the RAD and IR warnings): chaff against a radar missile,
//!   flares against an infrared one, dropped late (a burst as it closes in); a jet breaks
//!   hard to put the missile on its beam once it comes near (the autopilot banking steeply and
//!   pulling, full power), back to what it was doing a few seconds after the warning has gone.
//! - An aircraft the player has locked, hostile (the F-14's identified as a foe by its IFF, the
//!   others' not a friend) and air-to-air missiles aboard: a jet leaves what it was doing, flies
//!   at it (at the cruise's speed, `gunner::orbit`: faster it would turn too wide) and fires a missile from inside its launch zone (the one the player selected if it
//!   reaches, else a Sidewinder close in and a radar missile farther out). Once the missile is
//!   gone (a miss: the target still flies, still locked) he fires again.
//!
//! Defending comes before the attack, the attack before the bombing run (`bomb_run`, whose
//! steering this overrides) and the route. Not on the take-off or the landing (`crew_takeoff`,
//! `crew_landing`), which the countermeasures still guard.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;
use stealth_sim::ENEMY_SLOTS;

use crate::aircraft::AircraftKind;
use crate::flight::{Aircraft, FlightSystems, Player};
use crate::input::{Action, ActionEvent};
use crate::mfd::ContactRef;
use crate::tomcat::{SteerMode, TomcatPanel};
use crate::world::{WU, WorldPos, bevy_to_wu};

pub struct CrewCombatPlugin;

impl Plugin for CrewCombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrewCombat>()
            .add_systems(OnExit(crate::settings::AppState::Flight), |mut c: ResMut<CrewCombat>| {
                *c = CrewCombat::default()
            })
            .add_systems(
                Update,
                fight
                    .after(crate::input::InputSystemsSet)
                    .after(crate::script::ScriptSet)
                    .after(crate::gunner::orbit)
                    .after(crate::bomb_run::fly)
                    .after(crate::crew_takeoff::take_off)
                    .before(FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// The defence goes on this long after the last warning (s).
const DEFEND_HOLD: f32 = 3.0;
/// The missile counts as close this long after the last klaxon (s).
const CLOSE_HOLD: f32 = 2.0;
/// Cartridges go as the missile passes these ranges (m: the odds of fooling it rise from 15 % at
/// about 9 km to 80 % inside 1.5 km; three are out at a time), at least this far apart (s); the
/// burst again for a missile this much farther than the last (m). Not knowing where the
/// missile is, one this often (s) while it is close.
const DROP_AT: [f64; 3] = [3_000.0, 1_600.0, 800.0];
const DROP_GAP: f32 = 0.3;
const REARM_OPENING: f64 = 1_000.0;
const CLOSE_EVERY: f32 = 0.7;
/// The break's bank (rad): a jet's, a terrain following one's (low over the ground), the
/// gunship's.
const BREAK_BANK: f32 = 1.4;
const BREAK_BANK_LOW: f32 = 0.8;
const BREAK_BANK_HEAVY: f32 = 0.6;
/// An enemy missile whose heading is within this of the bearing to the aircraft (rad) is the
/// one homing on it.
const THREAT_CONE: f32 = 0.9;
/// He breaks once the missile is this close (m); one this close and pointing at the aircraft
/// is defended against even with the warning out (m).
const BEAM_RANGE: f64 = 25_000.0;
const NEAR_RANGE: f64 = 8_000.0;
/// The attack's bank at most (rad).
const ENGAGE_BANK: f32 = 1.35;
/// On the attack the autopilot's heading error is the target's angle off the nose times this
/// (it banks only gently on a small error).
const LINE_UP_GAIN: f32 = 3.0;
/// A missile is fired with the target this close to the nose (rad).
const FIRE_CONE: f32 = 0.35;
/// Seconds between his shots at the least (the missile shows in flight by then).
const SHOT_GAP: f32 = 3.0;
/// Seconds between his presses of the weapon select key (and of the HUD's A/A key).
const SELECT_WAIT: f32 = 0.5;
/// Closer than this (m) a Sidewinder is his first choice, farther a radar missile.
const IR_RANGE: f64 = 12_000.0;
/// He keeps this much over the ground and what stands on it on the attack (altitude units).
const CLEARANCE: f32 = 500.0;
/// The air-to-air weapons (`loadout::AIR_TO_AIR`): the Sidewinder, the AMRAAM, the Stinger,
/// the Phoenix, the Sparrow.
const SIDEWINDER: i32 = 0;
const AMRAAM: i32 = 1;

/// The AI pilot's fight.
#[derive(Resource, Debug, Default)]
pub struct CrewCombat {
    /// Seconds the defence against a radar and an infrared missile goes on yet.
    radar: f32,
    infrared: f32,
    /// Seconds the missile still counts as close.
    close: f32,
    /// The break's side (+1 right, -1 left), chosen as the defence begins.
    side: Option<f32>,
    /// Cartridges dropped against the missile in this burst, seconds since the last, and the
    /// missile's range last frame (m).
    drops: usize,
    since_drop: f32,
    last_range: f64,
    /// The attack under way.
    engage: Option<Engage>,
    select_wait: f32,
    shot_wait: f32,
    /// Missiles fired and cartridges dropped (the test aid's count).
    pub shots: u32,
    pub cartridges: u32,
    log: f32,
}

#[derive(Debug, Clone, Copy)]
struct Engage {
    /// The autopilot's altitude before it (put back after it).
    alt: f32,
    /// The F-14's steering mode before it.
    steer: Option<SteerMode>,
}

impl CrewCombat {
    fn defending(&self) -> bool {
        self.radar > 0.0 || self.infrared > 0.0
    }
}

/// The smaller angle `a` (rad) either way round.
pub(crate) fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// The air-to-air missile he wants against a target `d` metres away, of the kinds `aboard`:
/// a Sidewinder (a Stinger) close in, a radar missile farther out, the longest-reaching first.
fn choice(d: f64, aboard: &[i32]) -> Option<i32> {
    let close =
        [ASRAAM, SIDEWINDER, MICA_IR, STINGER, MICA_EM, AMRAAM, METEOR, SPARROW, PHOENIX, AIM174];
    let far =
        [AIM174, METEOR, PHOENIX, AMRAAM, MICA_EM, SPARROW, ASRAAM, MICA_IR, SIDEWINDER, STINGER];
    let order = if d < IR_RANGE { close } else { far };
    order.into_iter().find(|w| aboard.contains(w))
}
const STINGER: i32 = crate::loadout::STINGER as i32;

/// The brevity call for a missile fired: a semi-active radar one, an infrared one, an active
/// radar one.
fn fox(weapon: i32) -> &'static str {
    match weapon {
        SPARROW => "crew-say-fox-one",
        SIDEWINDER | STINGER | MICA_IR | ASRAAM => "crew-say-fox-two",
        _ => "crew-say-fox-three",
    }
}
const PHOENIX: i32 = stealth_sim::PHOENIX_WEAPON;
const AIM174: i32 = stealth_sim::AIM174_WEAPON;
const SPARROW: i32 = stealth_sim::SPARROW_WEAPON;
const MICA_IR: i32 = stealth_sim::MICA_IR_WEAPON;
const MICA_EM: i32 = stealth_sim::MICA_EM_WEAPON;
const METEOR: i32 = stealth_sim::METEOR_WEAPON;
const ASRAAM: i32 = stealth_sim::ASRAAM_WEAPON;

/// The heading (rad) that puts a missile on bearing `bearing` (rad) on the beam, on `side`.
fn beam(bearing: f32, side: f32) -> f32 {
    bearing - side * FRAC_PI_2
}

/// The side to break to: the beam heading nearer the one flown.
fn break_side(bearing: f32, heading: f32) -> f32 {
    if wrap(beam(bearing, 1.0) - heading).abs() <= wrap(beam(bearing, -1.0) - heading).abs() {
        1.0
    } else {
        -1.0
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn fight(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    k: Res<crate::flight::FlightConstants>,
    manning: Option<Res<crate::station::Manning>>,
    contacts: Res<crate::mfd::Contacts>,
    emitters: Res<crate::rwr::Emitters>,
    combat: Option<Res<crate::combat::Combat>>,
    (awg9, hud, mfd): (
        Option<Res<crate::awg9::Awg9>>,
        Res<crate::hud::HudState>,
        Res<crate::mfd::MfdState>,
    ),
    (takeoff, landing, attack): (
        Res<crate::crew_takeoff::CrewTakeoff>,
        Res<crate::crew_landing::CrewLanding>,
        Res<crate::bomb_run::Attack>,
    ),
    mut panel: ResMut<TomcatPanel>,
    mut gunner: ResMut<crate::gunner::GunnerState>,
    mut actions: MessageWriter<ActionEvent>,
    mut player: Query<(&mut Aircraft, &WorldPos), With<Player>>,
    mut fight: ResMut<CrewCombat>,
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
) {
    let dt = time.delta_secs();
    let pilot = crate::crew_orders::Role::Pilot.name();
    let Ok((mut a, pos)) = player.single_mut() else { return };
    let own = manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner());
    let sim = combat.as_deref().map(|c| &c.sim).filter(|_| own && !a.on_ground);
    let Some(sim) = sim.filter(|_| a.ended.is_none()) else {
        a.ap_bank = None;
        release(&mut a, &mut fight, &mut panel);
        fight.radar = 0.0;
        fight.infrared = 0.0;
        fight.side = None;
        return;
    };
    let jet = k.heli.is_none();
    let gunship = settings.aircraft.spectre();
    let steering = jet
        && a.autopilot()
        && !a.damage.autopilot_failed
        && !takeoff.active()
        && !landing.active();

    // The enemy missile nearest the aircraft of those pointing at it (m away, wu east, north,
    // its class: 0 and below infrared, else radar).
    let (east, north, _) = bevy_to_wu(pos.0);
    let missile = sim
        .active_projectiles()
        .into_iter()
        .filter(|(s, ..)| *s < ENEMY_SLOTS)
        .filter_map(|(_, m, _, class)| {
            let (e, n) = crate::combat::map_wu(m.x, m.y);
            let d = (e - east).hypot(n - north) * WU;
            let to_us = ((east - e) as f32).atan2((north - n) as f32);
            let points = m.heading as u16 as f32 / 65536.0 * TAU;
            (wrap(points - to_us).abs() < THREAT_CONE).then_some((d, e, n, class))
        })
        .min_by(|p, q| p.0.total_cmp(&q.0));
    // The warnings: a radar or an infrared missile homing on the aircraft (a long-range one
    // warns from its launch, a minute away); one still near and pointing at it though the
    // warning has gone out (decoyed, it may find the aircraft again).
    let l = sim.lights();
    let near = missile.filter(|m| m.0 < NEAR_RANGE);
    let radar = l.rad_threat || near.is_some_and(|m| m.3 != 0);
    let infrared = l.ir_threat || near.is_some_and(|m| m.3 <= 0);
    fight.radar = if radar { DEFEND_HOLD } else { (fight.radar - dt).max(0.0) };
    fight.infrared = if infrared { DEFEND_HOLD } else { (fight.infrared - dt).max(0.0) };
    fight.close = if l.klaxon { CLOSE_HOLD } else { (fight.close - dt).max(0.0) };
    // Not knowing where (another player's missile): as if close.
    let range = missile.filter(|_| fight.defending()).map_or(0.0, |m| m.0);
    // The cartridges go late, a missile being fooled far more often the closer it is when it
    // first sees one (`stealth_sim` `cm_fool_pct`), and only three are out at a time: one as
    // it passes each of `DROP_AT` (as soon as one has burnt out if they are all out: one
    // dropped then is lost), a burst again once they have all burnt out (the missile still
    // coming) or for the next missile. Not knowing where it is, one now and then while the
    // klaxon says it is close.
    fight.since_drop += dt;
    let cms = &sim.countermeasures()[1..];
    let free = cms.iter().any(|c| c.ttl == 0);
    if missile.is_none_or(|m| m.0 > fight.last_range + REARM_OPENING)
        || (fight.drops == DROP_AT.len() && cms.iter().all(|c| c.ttl == 0))
    {
        fight.drops = 0;
    }
    fight.last_range = missile.map_or(f64::INFINITY, |m| m.0);
    let drop = match missile.filter(|_| fight.defending()) {
        Some(m) => DROP_AT.get(fight.drops).is_some_and(|&at| m.0 < at),
        None => fight.close > 0.0 && fight.since_drop >= CLOSE_EVERY,
    };
    if drop && free && (radar || infrared) && fight.since_drop >= DROP_GAP {
        fight.drops += 1;
        fight.since_drop = 0.0;
        if std::env::var_os("SM89_CREW_COMBAT_LOG").is_some() {
            info!("crew combat: drop {} at {:.0} m", fight.drops, range);
        }
        if radar {
            fight.cartridges += 1;
            actions.write(ActionEvent(Action::Chaff));
        }
        if infrared {
            fight.cartridges += 1;
            actions.write(ActionEvent(Action::Flare));
        }
    }

    let (heading, ..) = a.euler();
    let bearing_to = |e: f64, n: f64| ((e - east) as f32).atan2((n - north) as f32);
    // (Test aid `SM89_NO_CREW_BREAK`: no break, to watch a bombing run through.)
    let breaks = steering && std::env::var_os("SM89_NO_CREW_BREAK").is_none();
    if fight.defending() && range < BEAM_RANGE && breaks {
        release(&mut a, &mut fight, &mut panel);
        // From the missile, else the radar the warning receiver hears launching.
        let from = missile
            .map(|m| (m.1, m.2))
            .or_else(|| emitters.list.iter().find(|e| e.launch).map(|e| (e.east, e.north)))
            .map(|(e, n)| bearing_to(e, n));
        let breaking = fight.side.is_none();
        let steer = match from {
            Some(b) => {
                let side = *fight.side.get_or_insert_with(|| break_side(b, heading));
                beam(b, side)
            }
            // Nothing to say where: a hard turn the way it banks already.
            None => {
                let side = *fight.side.get_or_insert(if a.euler().2 < 0.0 { -1.0 } else { 1.0 });
                heading + side * FRAC_PI_2
            }
        };
        if breaking {
            // (A positive angle turns to the right.)
            let id = if wrap(steer - heading) >= 0.0 {
                "crew-say-break-right"
            } else {
                "crew-say-break-left"
            };
            chatter.crew_once("crew-break", 20.0, &pilot, stealth_i18n::tf!(id).to_string());
        }
        a.waypoint_bearing = crate::flight::to_bam(steer).rem_euclid(65536.0);
        a.ap_bank = Some(if gunship {
            BREAK_BANK_HEAVY
        } else if a.terrain_following() {
            BREAK_BANK_LOW
        } else {
            BREAK_BANK
        });
        gunner.orbit_throttle = Some(1.0);
        log(&mut fight, dt, &a, "defend", Some(range as f32));
        if fight.log == 0.0 && std::env::var_os("SM89_CREW_COMBAT_LOG").is_some() {
            info!(
                "crew combat: warnings rad {} ir {} klaxon {} close {:.1} hold {:.1}/{:.1}",
                l.rad_threat, l.ir_threat, l.klaxon, fight.close, fight.radar, fight.infrared
            );
        }
        return;
    }
    fight.side = None;
    // (A bombing run's turns are its own, `bomb_run`.)
    a.ap_bank = attack.bank();

    // The attack: the player's lock on a hostile aircraft, air-to-air missiles aboard.
    let (bays, cur) = sim.bays();
    let aam = |w: i32| w >= 0 && crate::loadout::AIR_TO_AIR.contains(&(w as u8));
    let mut aboard: Vec<i32> = bays.iter().filter(|b| b.1 > 0 && aam(b.0)).map(|b| b.0).collect();
    aboard.dedup();
    let tomcat = settings.aircraft == AircraftKind::F14;
    let target = contacts
        .locked
        .filter(|r| matches!(r, ContactRef::Unit(_) | ContactRef::Pilot(_)))
        .and_then(|r| contacts.list.iter().find(|c| c.target == Some(r)).map(|c| (r, c)))
        // The F-14's IFF has to have found it a foe; the others' displays tell a friend.
        .filter(|(r, c)| {
            if tomcat {
                awg9.as_deref().and_then(|x| x.identity(*r)) == Some(false)
            } else {
                !c.friendly
            }
        })
        .map(|(_, c)| *c)
        .filter(|_| steering && !gunship && !aboard.is_empty());
    let Some(target) = target else {
        release(&mut a, &mut fight, &mut panel);
        return;
    };
    if fight.engage.is_none() {
        info!("crew combat: engages");
        chatter.crew(&pilot, stealth_i18n::tf!("crew-say-engaging").to_string());
        fight.engage = Some(Engage { alt: a.autopilot_alt, steer: tomcat.then_some(panel.steer) });
    }
    // The HUD in A/A: the F-14's by its steering mode, the others' by the master mode key.
    fight.select_wait -= dt;
    fight.shot_wait -= dt;
    if tomcat {
        if panel.steer != SteerMode::AirToAir {
            panel.steer = SteerMode::AirToAir;
        }
    } else if hud.mode != crate::hud::HudMode::Air && fight.select_wait <= 0.0 {
        fight.select_wait = SELECT_WAIT;
        actions.write(ActionEvent(Action::HudAir));
    }
    // At it, at its altitude, clear of the ground (on the route the autopilot is steered by
    // `hud::advance_waypoints`, and terrain following holds it low: not while `orbit` is set).
    let d = (target.east - east).hypot(target.north - north) * WU;
    let off = wrap(bearing_to(target.east, target.north) - heading);
    a.orbit = Some(crate::world::wu_to_bevy(target.east, target.north, target.alt as f64));
    // (At the target's altitude, whatever band he was told to fly.)
    a.crew_tf = None;
    let steer = heading + (off * LINE_UP_GAIN).clamp(-1.2, 1.2);
    a.waypoint_bearing = crate::flight::to_bam(steer).rem_euclid(65536.0);
    a.ap_bank = Some(ENGAGE_BANK);
    let floor = match a.terrain_ahead {
        Some(t) => t.top.max(t.ground) + CLEARANCE,
        None => a.ground_altitude + CLEARANCE,
    };
    a.autopilot_alt = target.alt.max(crate::flight::view_z(floor)).max(1.0);

    // The missile: the selected one while it reaches the target, else his choice.
    let selected = if sim.gun_selected() { -1 } else { bays.get(cur).map_or(-1, |b| b.0) };
    let zone = sim.launch_zone();
    let in_zone = zone.is_some_and(|z| z.in_zone());
    let wanted = if aam(selected) && aboard.contains(&selected) && in_zone {
        Some(selected)
    } else {
        choice(d, &aboard)
    };
    if wanted.is_some_and(|w| w != selected) && fight.select_wait <= 0.0 {
        fight.select_wait = SELECT_WAIT;
        actions.write(ActionEvent(Action::SelectWeapon));
    }
    // One at a time: the next once the last is gone (it missed, the target still locked).
    let in_flight = sim
        .active_projectiles()
        .iter()
        .any(|(s, m, _, class)| *s >= ENEMY_SLOTS && *class == 7 && m.ttl != 0);
    if wanted == Some(selected)
        && in_zone
        && off.abs() < FIRE_CONE
        && !in_flight
        && !mfd.master_safe
        && fight.shot_wait <= 0.0
        && hud.mode == crate::hud::HudMode::Air
    {
        fight.shot_wait = SHOT_GAP;
        fight.shots += 1;
        info!("crew combat: fires weapon {selected} at {:.0} m", d);
        chatter.crew(&pilot, stealth_i18n::tf!(fox(selected)).to_string());
        actions.write(ActionEvent(Action::FireWeapon));
    }
    log(&mut fight, dt, &a, "engage", Some(off.to_degrees()));
    if std::env::var_os("SM89_CREW_COMBAT_LOG").is_some() && fight.log == 0.0 {
        info!(
            "crew combat: d {:.0} selected {} wanted {:?} zone {:?} in flight {}",
            d, selected, wanted, zone, in_flight
        );
    }
}

/// Back to what the pilot was doing: the route (or the bombing run), the altitude and the F-14's
/// steering as they were.
fn release(a: &mut Aircraft, fight: &mut CrewCombat, panel: &mut TomcatPanel) {
    let Some(e) = fight.engage.take() else { return };
    a.orbit = None;
    if a.autopilot() {
        a.autopilot_alt = e.alt.max(1.0);
    }
    if let Some(s) = e.steer
        && panel.steer == SteerMode::AirToAir
    {
        panel.steer = s;
    }
}

/// Test aid `SM89_CREW_COMBAT_LOG`: once a second.
/// (`value`: the missile's range in m, defending; the target's angle off the nose in degrees,
/// attacking.)
fn log(fight: &mut CrewCombat, dt: f32, a: &Aircraft, what: &str, value: Option<f32>) {
    fight.log += dt;
    if fight.log < 1.0 {
        return;
    }
    fight.log = 0.0;
    if std::env::var_os("SM89_CREW_COMBAT_LOG").is_some() {
        let (h, _, roll) = a.euler();
        info!(
            "crew combat: {what} {:?} hdg {:.0} roll {:.0} kt {:.0} alt {:.0} ap {:.0} \
             cartridges {} shots {}",
            value.map(f32::round),
            h.to_degrees(),
            roll.to_degrees(),
            a.knots(),
            a.altitude,
            a.autopilot_alt,
            fight.cartridges,
            fight.shots
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_picks_a_sidewinder_close_in_and_a_radar_missile_far_out() {
        let all = [SIDEWINDER, SPARROW, PHOENIX];
        assert_eq!(choice(5_000.0, &all), Some(SIDEWINDER));
        assert_eq!(choice(50_000.0, &all), Some(PHOENIX));
        assert_eq!(choice(50_000.0, &[SIDEWINDER, SPARROW]), Some(SPARROW));
        assert_eq!(choice(5_000.0, &[SPARROW]), Some(SPARROW));
        assert_eq!(choice(5_000.0, &[]), None);
    }

    #[test]
    fn the_break_puts_the_missile_on_the_nearer_beam() {
        // A missile from the north, flying east: a turn to the east (90 deg) keeps it on the
        // left wing.
        let side = break_side(0.0, 1.2);
        assert!((wrap(beam(0.0, side) - FRAC_PI_2)).abs() < 1e-5, "{side}");
        // Flying west: the turn to the west.
        let side = break_side(0.0, -1.2);
        assert!((wrap(beam(0.0, side) + FRAC_PI_2)).abs() < 1e-5, "{side}");
        // From the south-east (135 deg), flying north: the beam at 45 deg.
        let b = 135f32.to_radians();
        let h = beam(b, break_side(b, 0.0));
        assert!((wrap(h - 45f32.to_radians())).abs() < 1e-5, "{}", h.to_degrees());
    }
}
