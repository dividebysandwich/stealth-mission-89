//! The sounds of a recording played: the engines, weapons and explosions from its tracks, and
//! the player's cockpit as it was heard while the camera goes with his aircraft. They are told
//! to the flight's sound systems (`sound::Recorded`).

use bevy::math::DVec3;
use bevy::prelude::*;
use stealth_sim::data::AircraftKind as Flies;

use super::acmi::{Cockpit, Kind, Object, PLAYER};
use super::play::{Playback, flyable};
use crate::aircraft::AircraftKind;
use crate::explosions::Blast;
use crate::flight::Aircraft;
use crate::sim_render as draw;
use crate::sound::{CiwsReport, Engine, GunReport, PlaySound, Recorded};
use crate::world::Theater;

/// Slower than this (m/s) an aircraft stands parked, its engines off.
const PARKED: f64 = 0.5;
/// Sounds of the cockpit asked for at a higher speed than this (times real time) are left out:
/// they would run into each other.
const FASTEST_HEARD: f32 = 4.0;

/// What an aircraft of the recording sounds like.
fn engine_of(o: &Object, data: Option<&stealth_sim::SimData>) -> Engine {
    if let Some(k) = flyable(o) {
        return match k {
            AircraftKind::CH47 => Engine::Tandem,
            k if k.spec().helicopter => Engine::Helicopter,
            _ => Engine::Jet,
        };
    }
    let spec = data.and_then(|d| d.aircraft.iter().position(|a| a.name == o.name));
    let Some((spec, data)) = spec.zip(data) else {
        let helicopter = o.model.is_some_and(draw::helicopter_model);
        return if helicopter { Engine::Helicopter } else { Engine::Jet };
    };
    match data.aircraft[spec].kind {
        Flies::Plane => Engine::Jet,
        // (`Uav::label`)
        _ if o.call_sign.starts_with("INT-") => Engine::Quad,
        Flies::Helicopter => Engine::Helicopter,
        Flies::Drone if spec == stealth_mission::drones::GERAN3 as usize => Engine::Jet,
        Flies::Drone if spec == stealth_sim::uav::X12_SPEC as usize => Engine::MicroJet,
        Flies::Drone => Engine::Propeller,
    }
}

/// The player's aircraft as far as its engines are heard.
fn heard_aircraft(o: &Object, t: f64, knots: f32, settled: bool) -> Aircraft {
    let (throttle, afterburner) = o.power(t);
    let mut a = Aircraft::new_on_runway(5000.0);
    // (A flight just begun has its engine at its speed at once, else it follows.)
    a.time = if settled { 10.0 } else { 0.0 };
    a.thrust = throttle * 100.0;
    a.afterburner = afterburner;
    a.velocity = knots * 27.0;
    a.set_rotor(1.0, throttle);
    a
}

/// What is heard at the time shown.
#[allow(clippy::too_many_arguments)]
pub(super) fn sounds(
    p: Res<Playback>,
    mut heard: ResMut<Recorded>,
    theater: Option<Res<Theater>>,
    mut settled: Local<bool>,
    mut plays: MessageWriter<PlaySound>,
    mut guns: MessageWriter<GunReport>,
    mut ciws: MessageWriter<CiwsReport>,
) {
    let mut engines = std::mem::take(&mut heard.engines);
    if p.jumped || p.just_started() {
        *settled = false;
    }
    if engines.len() != p.rec.objects.len() {
        let data = crate::combat::load_sim_data().ok();
        engines = p
            .rec
            .objects
            .iter()
            .map(|o| {
                matches!(o.kind, Kind::Pilot | Kind::Aircraft).then(|| engine_of(o, data.as_ref()))
            })
            .collect();
    }
    *heard = Recorded { jumped: p.jumped, engines, ..default() };
    // Standing still it is silent.
    if !p.playing {
        *settled = false;
        return;
    }
    let (from, to) = p.span();
    let now = |t: f64| t > from && t <= to;
    let with_him = p.object().is_some_and(|o| o.id == PLAYER && o.there(to));
    let cockpit = p.rec.cockpit_at(to);
    heard.cockpit = with_him;
    if with_him {
        let Cockpit { gun, fire, seeker, .. } = cockpit;
        (heard.gun, heard.fire, heard.seeker) = (gun, fire, seeker);
        let first = p.rec.sounds.partition_point(|s| s.0 <= from);
        for &(_, id, priority) in p.rec.sounds[first..].iter().take_while(|s| s.0 <= to) {
            if p.speed <= FASTEST_HEARD {
                plays.write(PlaySound { id, priority });
            }
        }
    }
    let first = p.rec.guns.partition_point(|g| g.0 <= from);
    for &(_, calibre, at) in p.rec.guns[first..].iter().take_while(|g| g.0 <= to) {
        match calibre {
            Some(calibre) => {
                guns.write(GunReport { at, calibre });
            }
            None => {
                ciws.write(CiwsReport { at });
            }
        }
    }
    let ground = |at: DVec3| theater.as_ref().map_or(0.0, |t| t.hills.ground_m(at.x, -at.z) as f64);
    for (at, blast) in p.new_blasts(ground) {
        if !matches!(blast, Blast::GunHit | Blast::Flak | Blast::HeavyFlak) {
            heard.booms.push(at);
        }
    }
    for (i, o) in p.rec.objects.iter().enumerate() {
        match o.kind {
            // (The player's own are among his cockpit's sounds.)
            Kind::Missile if now(o.from()) && !(with_him && o.parent == PLAYER) => {
                heard.launches.push(o.pose(o.from()).0);
            }
            Kind::Pilot | Kind::Aircraft if o.there(to) => {
                let (at, _, vel) = o.pose(to);
                if o.id == PLAYER {
                    if !cockpit.engine {
                        continue;
                    }
                    if with_him {
                        let knots = (vel.length() / 0.514_444) as f32;
                        let kind = flyable(o).unwrap_or_default();
                        heard.own = Some((kind, heard_aircraft(o, to, knots, *settled)));
                        heard.at = at;
                        *settled = true;
                        continue;
                    }
                } else if vel.length() < PARKED {
                    continue;
                }
                if let Some(e) = heard.engines.get(i).copied().flatten() {
                    heard.others.push((i, e, at));
                }
            }
            _ => {}
        }
    }
}
