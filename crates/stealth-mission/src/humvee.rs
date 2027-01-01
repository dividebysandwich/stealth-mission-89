//! Ground vehicle missions (the HMMWV M1151): short drives from a friendly base to places a
//! few kilometres out, with an enemy patrol of light vehicles about. Three kinds, picked by the
//! seed (or [`Scenario::parse`]):
//!
//! * [`Scenario::Supply`]: deliver supplies to an outpost (mission type [`DELIVER`]: stopped
//!   near it while they are unloaded), then pick up a squad at another place ([`PICKUP`]). An
//!   enemy patrol crosses the road between the base and the outpost.
//! * [`Scenario::Rescue`]: pick up a squad pinned down near the enemy ([`PICKUP`]), the enemy
//!   patrol closing in on them, then drop ammunition at an outpost ([`DELIVER`]).
//! * [`Scenario::Ambush`]: an enemy raiding party of pickups with heavy machine guns, trucks and
//!   an armoured personnel carrier is driving at the base: destroy it with the turret's M2
//!   (mission type [`gunship::COLUMN`]), then pick up an observation team that spotted it.
//!
//! The places are the theater's own towns and airfields where some are near, else outposts: a
//! camp ([`OUTPOST_MODEL`]) in place of a house or a windmill of the scenery. No road between
//! them crosses the sea or a lake.
//!
//! The vehicle starts at its base (the generated mission's, or the nearest friendly airfield
//! with places to drive to), comes back there when it is done and ends the mission stopped on
//! it.

use serde::{Deserialize, Serialize};

use crate::gunship::{self, Column};
use crate::world::{WorldObject, flags as F};
use crate::{Base, GameData, MapPoint, Mission, OrdersLine, Target, TheaterData};

/// Mission type: stop near the place while the supplies are unloaded (judged like an
/// insertion, `stealth_sim::objectives`).
pub const DELIVER: i16 = 15;
/// Mission type: stop near the place while the squad gets aboard.
pub const PICKUP: i16 = 16;
/// Map units a kilometre.
const KM: f64 = 64.0;
/// The places driven to: this far from the base at least and at most (map units), the range
/// widened step by step where there are none.
const NEAR: f64 = 4.0 * KM;
const FAR: [f64; 4] = [18.0 * KM, 30.0 * KM, 45.0 * KM, 70.0 * KM];
/// The outposts' special model (`special_targets.glb`: a camp of tents behind an earth wall).
const OUTPOST_MODEL: u8 = 11;
/// Their names.
const OUTPOSTS: [&str; 8] =
    ["Anvil", "Bison", "Cobra", "Dakota", "Eagle", "Falcon", "Granite", "Hammer"];
/// What the weapons take the scenery an outpost may stand in place of for: houses, depots.
const OUTPOST_CLASSES: [u8; 3] = [3, 5, 6];
/// On an island too small for the drive above (Key West), places from this near on (map units),
/// an outpost also in place of a tank farm.
const ISLAND_NEAR: f64 = 0.8 * KM;
const TANK_FARM: u8 = 10;
/// Outposts to choose from at most, the nearest to the base.
const MAX_OUTPOSTS: usize = 10;
/// Two outposts, or an outpost and a place, are this far apart at least, and an outpost this
/// far from the enemy's places (map units).
const APART: f64 = 2.5 * KM;
/// A road is looked at for water every so often (map units).
const ROAD_STEP: f64 = 0.1 * KM;
/// The second place is this far from the first at most (map units), where there is one.
const SECOND_FAR: f64 = 15.0 * KM;
/// The enemy patrol: how far off the road it sets off (map units), and its length.
const PATROL_OFF: f64 = 6.0 * KM;
/// The raiding party sets off this far from the base (map units), driving at it, and stops
/// this short of it.
const RAID_FROM: f64 = 16.0 * KM;
const RAID_SHORT: f64 = 3.0 * KM;

/// What a ground mission is about (see the module).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scenario {
    Supply,
    Rescue,
    Ambush,
}

impl Scenario {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "supply" | "deliver" | "delivery" => Some(Self::Supply),
            "rescue" | "pickup" => Some(Self::Rescue),
            "ambush" | "destroy" | "raid" => Some(Self::Ambush),
            _ => None,
        }
    }
}

fn dist(a: (i32, i32), b: (i32, i32)) -> f64 {
    (((a.0 - b.0) as f64).powi(2) + ((a.1 - b.1) as f64).powi(2)).sqrt()
}

fn pos(o: &WorldObject) -> (i32, i32) {
    (o.x, o.y)
}

/// A place on land the vehicle can drive to: friendly or neutral, standing, named, not an
/// air defence site, a ship or a carrier.
fn our_place(o: &WorldObject) -> bool {
    o.flags & (F::FRIENDLY | F::NEUTRAL) != 0
        && o.flags & (F::DISABLED | F::CARRIER | F::SHIP) == 0
        && o.unit_type == 0
        && o.name != 0
}

/// An enemy place on land (where a patrol comes from).
fn enemy_place(o: &WorldObject) -> bool {
    o.flags & (F::FRIENDLY | F::NEUTRAL | F::DISABLED | F::CARRIER | F::SHIP) == 0 && o.name != 0
}

/// Somewhere to drive to: a world object, or scenery where an outpost goes.
#[derive(Debug, Clone, Copy)]
struct Place {
    at: (i32, i32),
    object: Option<usize>,
    shape: u8,
}

/// No sea or lake on the straight road between two map points.
fn dry(th: &TheaterData, a: (i32, i32), b: (i32, i32)) -> bool {
    let n = (dist(a, b) / ROAD_STEP).ceil().max(1.0) as i32;
    (0..=n).all(|k| !th.is_water(a.0 + (b.0 - a.0) * k / n, a.1 + (b.1 - a.1) * k / n))
}

/// The places to drive to from `base`, in the shortest range of [`FAR`] that has two
/// (`island`: see [`ISLAND_NEAR`]).
fn places(m: &Mission, th: &TheaterData, base: (i32, i32), island: bool) -> Option<Vec<Place>> {
    let (near, apart) = if island { (ISLAND_NEAR, ISLAND_NEAR) } else { (NEAR, APART) };
    let w = &m.world;
    let named: Vec<Place> = (3..w.objects.len())
        .filter(|&i| our_place(&w.objects[i]))
        .map(|i| (i, w.objects[i]))
        .map(|(i, o)| Place { at: pos(&o), object: Some(i), shape: o.shape() as u8 })
        .collect();
    let enemies: Vec<(i32, i32)> = (3..w.objects.len())
        .filter(|&i| enemy_place(&w.objects[i]))
        .map(|i| pos(&w.objects[i]))
        .collect();
    // The scenery's houses: by what the weapons take them for, or as the theater's towns.
    let house = |shape: u8| {
        let class = w.shape_class.get(shape as usize).copied().unwrap_or(0) & 0xF;
        OUTPOST_CLASSES.contains(&class)
            || island && class == TANK_FARM
            || named.iter().any(|p| {
                let o = &w.objects[p.object.unwrap_or(0)];
                p.shape == shape && o.flags & F::AIRFIELD == 0
            })
    };
    FAR.iter().find_map(|&far| {
        let mut out: Vec<Place> = named
            .iter()
            .copied()
            .filter(|p| (near..=far).contains(&dist(base, p.at)) && dry(th, base, p.at))
            .collect();
        let mut scenery = th.scenery_near(base, near, far);
        scenery.sort_by(|a, b| dist(base, (a.0, a.1)).total_cmp(&dist(base, (b.0, b.1))));
        let most = out.len() + MAX_OUTPOSTS;
        for (x, y, shape) in scenery {
            if out.len() == most {
                break;
            }
            let clear = |q: (i32, i32)| dist(q, (x, y)) >= apart;
            if house(shape)
                && named.iter().chain(&out).all(|p| clear(p.at))
                && enemies.iter().all(|&e| clear(e))
                && dry(th, base, (x, y))
            {
                out.push(Place { at: (x, y), object: None, shape });
            }
        }
        (out.len() >= 2).then_some(out)
    })
}

/// The base and the places driven to from it: the mission's base, else (a carrier, an island)
/// the nearest friendly airfield with some.
fn base_with_places(m: &Mission, th: &TheaterData) -> Option<(Base, Vec<Place>)> {
    let w = &m.world;
    let from = (m.takeoff.position.x, m.takeoff.position.y);
    if !m.takeoff.carrier
        && let Some(p) = places(m, th, from, false)
    {
        return Some((m.takeoff.clone(), p));
    }
    let mut bases: Vec<usize> = (3..w.objects.len())
        .filter(|&i| {
            let f = w.objects[i].flags;
            f & F::AIRFIELD != 0
                && f & F::FRIENDLY != 0
                && f & (F::NEUTRAL | F::CARRIER | F::DISABLED) == 0
                && !th.closed_bases.contains(&w.objects[i].name)
        })
        .collect();
    bases.sort_by(|&a, &b| {
        dist(from, pos(&w.objects[a])).total_cmp(&dist(from, pos(&w.objects[b])))
    });
    [false, true].into_iter().find_map(|island| {
        bases.iter().find_map(|&i| {
            let o = w.objects[i];
            let base = Base {
                object_index: i as i16,
                name: w.name(o.name as i32).to_string(),
                position: MapPoint { x: o.x, y: o.y },
                carrier: false,
                neutral: false,
                distance: 0,
            };
            Some((base, places(m, th, pos(&o), island)?))
        })
    })
}

/// The point `s` map units from `from` along the unit vector (`ux`, `uy`).
fn at(from: (i32, i32), ux: f64, uy: f64, s: f64) -> (i32, i32) {
    ((from.0 as f64 + ux * s).round() as i32, (from.1 as f64 + uy * s).round() as i32)
}

/// The way the enemy comes to `to`: from the unit vector (`ux`, `uy`) for `far` map units, else
/// from the nearest way to it over dry land, else the longest dry way there is. The unit
/// vector and the length.
fn approach(th: &TheaterData, to: (i32, i32), (ux, uy): (f64, f64), far: f64) -> (f64, f64, f64) {
    let ways = (0..16).map(|k| {
        // 0, 1, -1, 2, -2...: a sixteenth of a turn each.
        let turn = if k % 2 == 1 { (k + 1) / 2 } else { -(k / 2) };
        let (s, c) = (turn as f64 * std::f64::consts::FRAC_PI_8).sin_cos();
        (ux * c - uy * s, ux * s + uy * c)
    });
    let mut best = (ux, uy, 0.0);
    for (x, y) in ways {
        let n = (1..=8).take_while(|&n| dry(th, to, at(to, x, y, far * n as f64 / 8.0))).count();
        let long = far * n as f64 / 8.0;
        if long > best.2 {
            best = (x, y, long);
        }
    }
    best
}

/// Place `p` as a world object: its own, or outpost `name` in scratch slot `slot` (1 or 2), as
/// the generator puts a target of the scenery's.
fn object_of(m: &mut Mission, p: Place, slot: usize, name: &str) -> usize {
    if let Some(i) = p.object {
        return i;
    }
    let w = &mut m.world;
    w.names.resize(w.names.len().max(crate::world::TABLE), String::new());
    w.names.push(format!("Outpost {name}"));
    w.objects[slot] = WorldObject {
        name: (w.names.len() - 1) as i16,
        x: p.at.0,
        y: p.at.1,
        flags: F::FRIENDLY,
        object_idx: p.shape as i16 | 0x100,
        ..Default::default()
    };
    slot
}

/// A deterministic roll from the mission's seed.
fn roll(m: &Mission) -> u32 {
    let mut x = (m.rng.holdrand_entry as u64) << 32 | m.rng.holdrand_exit as u64;
    x ^= 0x243F_6A88_85A3_08D3;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 32) as u32
}

/// Turns a generated mission into a ground vehicle's (see the module): `choice` the scenario,
/// else the seed's. Done once; a theater without anywhere to drive to keeps the generated
/// mission (none of the game's).
pub fn for_vehicle(m: &mut Mission, data: &GameData, choice: Option<Scenario>) {
    if matches!(m.primary.mission_type, DELIVER | PICKUP)
        || (m.primary.mission_type == gunship::COLUMN && m.column.is_some())
    {
        return;
    }
    let Some(th) = data.theaters.get(m.settings.theater) else { return };
    let Some((home, mut near)) = base_with_places(m, th) else { return };
    let base = (home.position.x, home.position.y);
    let r = roll(m);
    let scenario = choice.unwrap_or(match r % 3 {
        0 => Scenario::Supply,
        1 => Scenario::Rescue,
        _ => Scenario::Ambush,
    });
    let w = &m.world;
    let enemies: Vec<(i32, i32)> = (3..w.objects.len())
        .filter(|&i| enemy_place(&w.objects[i]))
        .map(|i| pos(&w.objects[i]))
        .collect();
    // Toward the enemy: the nearest enemy place's way from the base (else north).
    let enemy_way = enemies
        .iter()
        .min_by(|a, b| dist(base, **a).total_cmp(&dist(base, **b)))
        .map(|&e| {
            let (dx, dy) = ((e.0 - base.0) as f64, (e.1 - base.1) as f64);
            let l = dx.hypot(dy).max(1.0);
            (dx / l, dy / l)
        })
        .unwrap_or((0.0, -1.0));
    // The places, the nearest first; the rescue's the most toward the enemy.
    let toward = |p: &Place| {
        let (dx, dy) = ((p.at.0 - base.0) as f64, (p.at.1 - base.1) as f64);
        (dx * enemy_way.0 + dy * enemy_way.1) / dx.hypot(dy).max(1.0)
    };
    match scenario {
        Scenario::Rescue => near.sort_by(|a, b| toward(b).total_cmp(&toward(a))),
        _ => near.sort_by(|a, b| dist(base, a.at).total_cmp(&dist(base, b.at))),
    }
    let few = near.len().min(3);
    let first = near.remove((r >> 4) as usize % few);
    let fp = first.at;
    // The second place: the nearest other one to the first, by land where one is.
    let second = near
        .iter()
        .min_by_key(|p| {
            let far = dist(fp, p.at) > SECOND_FAR.max(dist(base, fp));
            (!dry(th, fp, p.at), far, dist(fp, p.at) as i32)
        })
        .copied()
        .unwrap_or(first);
    let sp = second.at;
    // (Two different names.)
    let call = (r >> 16) as usize;
    let first = object_of(m, first, 1, OUTPOSTS[call % OUTPOSTS.len()]);
    let second = object_of(m, second, 2, OUTPOSTS[(call + 3) % OUTPOSTS.len()]);
    let w = &m.world;
    let name = |i: usize| w.name(w.objects[i].name as i32).to_string();
    let (first_name, second_name) = (name(first), name(second));

    // The enemy's vehicles and road (see the module); off the water where it can be.
    let unit = |a: (i32, i32), b: (i32, i32)| {
        let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let l = dx.hypot(dy).max(1.0);
        (dx / l, dy / l)
    };
    let side = if r & 0x100 != 0 { 1.0 } else { -1.0 };
    let (kinds, route): (Vec<u8>, Vec<(i32, i32)>) = match scenario {
        Scenario::Supply => {
            // Across the road halfway to the outpost.
            let mid = ((base.0 + fp.0) / 2, (base.1 + fp.1) / 2);
            let (ux, uy) = unit(base, fp);
            let (px, py, long) = approach(th, mid, (-uy * side, ux * side), PATROL_OFF);
            let route = vec![at(mid, px, py, long), mid, at(mid, px, py, -PATROL_OFF)];
            (vec![gunship::TECHNICAL, gunship::TECHNICAL, gunship::BTR60], route)
        }
        Scenario::Rescue => {
            // From beyond the squad toward it, past it a little.
            let (ux, uy, long) = approach(th, fp, unit(base, fp), PATROL_OFF);
            let near = at(fp, ux, uy, long / 3.0);
            let route = vec![at(fp, ux, uy, long), near, at(fp, ux, uy, -KM)];
            (
                vec![gunship::TECHNICAL, gunship::BTR60, gunship::TECHNICAL, gunship::TECHNICAL],
                route,
            )
        }
        Scenario::Ambush => {
            // From the enemy's way, bending, at the base.
            let (ux, uy, long) = approach(th, base, enemy_way, RAID_FROM);
            let bend = at(base, ux - uy * side * 0.3, uy + ux * side * 0.3, long * 0.55);
            let route =
                vec![at(base, ux, uy, long), bend, at(base, ux, uy, RAID_SHORT.min(long / 3.0))];
            let kinds = match (r >> 12) % 3 {
                0 => vec![
                    gunship::TECHNICAL,
                    gunship::ARMY_TRUCK,
                    gunship::TECHNICAL,
                    gunship::ARMY_TRUCK,
                    gunship::BTR60,
                ],
                1 => vec![
                    gunship::TECHNICAL,
                    gunship::TECHNICAL,
                    gunship::ARMY_TRUCK,
                    gunship::BTR60,
                ],
                _ => vec![
                    gunship::BTR60,
                    gunship::TECHNICAL,
                    gunship::ARMY_TRUCK,
                    gunship::TECHNICAL,
                    gunship::TECHNICAL,
                ],
            };
            (kinds, route)
        }
    };
    // (Straight on past a stretch that is under water.)
    let mut road = vec![route[0]];
    for p in route.into_iter().skip(1) {
        if dry(th, road[road.len() - 1], p) {
            road.push(p);
        }
    }
    if road.len() < 2 {
        road.push(fp);
    }
    let route = road;
    let start = route[0];
    let count = kinds.len();

    let class = |o: &WorldObject| w.shape_class.get(o.shape()).copied().unwrap_or(0) & 0xF;
    let place_target =
        |i: usize, kind: i16, intelligence: String, objective: String, t: &Target| {
            let o = w.objects[i];
            Target {
                mission_type: kind,
                type_name: if kind == DELIVER { "deliver" } else { "pickup" }.into(),
                code: 0,
                has_deadline: false,
                area_target: false,
                rubble_at_deadline: false,
                // (Slots 1 and 2: the outposts.)
                special_model: (i < 3).then_some(OUTPOST_MODEL),
                object_index: i as i16,
                base_index: home.object_index,
                place_name: name(i),
                shape: o.shape() as u8,
                shape_name: if i < 3 { "Outpost" } else { w.name(o.shape() as i32) }.into(),
                placed_by_generator: i < 3,
                position: MapPoint { x: o.x, y: o.y },
                role: w.role(o.shape()),
                weapon_class: class(&o),
                dist: 0,
                intelligence,
                objective,
                ..t.clone()
            }
        };
    let deliver_objective =
        |p: &str| format!("Stop within 500 m of {p} for 10 seconds while the cargo is unloaded.");
    let pickup_objective =
        |p: &str| format!("Stop within 500 m of {p} for 10 seconds while the squad gets aboard.");
    let (title, primary, secondary, orders) = match scenario {
        Scenario::Supply => (
            "Supply run",
            place_target(
                first,
                DELIVER,
                format!(
                    "The outpost at {first_name} is short of ammunition and water. An enemy \
                     patrol of armed pickups and a BTR-60 has been seen crossing the road on \
                     the way."
                ),
                deliver_objective(&first_name),
                &m.primary,
            ),
            place_target(
                second,
                PICKUP,
                format!("A squad at {second_name} is due back at base."),
                pickup_objective(&second_name),
                &m.secondary,
            ),
            [
                ("Deliver supplies to".to_string(), first_name.clone()),
                ("Pick up the squad at".to_string(), second_name.clone()),
            ],
        ),
        Scenario::Rescue => (
            "Pickup under fire",
            place_target(
                first,
                PICKUP,
                format!(
                    "A squad is pinned down near {first_name}, close to the enemy. An enemy \
                     patrol of {count} vehicles is closing in on them: get there first, or \
                     clear the way with the M2."
                ),
                pickup_objective(&first_name),
                &m.primary,
            ),
            place_target(
                second,
                DELIVER,
                format!("The outpost at {second_name} needs ammunition."),
                deliver_objective(&second_name),
                &m.secondary,
            ),
            [
                ("Pick up the squad at".to_string(), first_name.clone()),
                ("Deliver ammunition to".to_string(), second_name.clone()),
            ],
        ),
        Scenario::Ambush => {
            let primary = Target {
                mission_type: gunship::COLUMN,
                type_name: "column".into(),
                code: 0,
                has_deadline: false,
                area_target: false,
                rubble_at_deadline: false,
                special_model: None,
                object_index: -1,
                base_index: home.object_index,
                place_name: "the base".into(),
                placed_by_generator: false,
                position: MapPoint { x: start.0, y: start.1 },
                dist: 0,
                intelligence: format!(
                    "An enemy raiding party of {count} vehicles (armed pickups, trucks and a \
                     BTR-60) has slipped through the lines and is driving at the base. Catch it \
                     on the way and destroy it with the M2."
                ),
                objective: "Destroy most of the raiding party's vehicles.".into(),
                ..m.primary.clone()
            };
            (
                "Raiders",
                primary,
                place_target(
                    second,
                    PICKUP,
                    format!("The observation team that spotted the raiders is at {second_name}."),
                    pickup_objective(&second_name),
                    &m.secondary,
                ),
                [
                    ("Destroy the raiding party".to_string(), "on its way to the base".to_string()),
                    ("Pick up the team at".to_string(), second_name.clone()),
                ],
            )
        }
    };
    m.primary = primary;
    m.secondary = secondary;
    // Out from the base and back to it.
    let (old_takeoff, old_landing) = (m.takeoff.name.clone(), m.landing.name.clone());
    m.exit_code = 0x0C;
    m.start_position = crate::WorldPoint { x: (base.0 << 5) + 2, y: (0x8000 - base.1) << 5 };
    m.landing = home.clone();
    m.takeoff = home;
    m.column = Some(Column { kinds, route });
    m.quiet = true;
    m.escorts = 0;
    // Route: halfway, the primary, the secondary, home.
    let pp = (m.primary.position.x, m.primary.position.y);
    let point = |p: (i32, i32)| MapPoint { x: p.0, y: p.1 };
    let half = ((base.0 + pp.0) / 2, (base.1 + pp.1) / 2);
    m.waypoints = [point(half), point(pp), point(sp), point(base)];
    m.route_length = ((dist(base, pp) + dist(pp, sp) + dist(sp, base)) / KM) as i16;
    m.time.has_deadline = false;
    m.time.deadline_ticks = i16::MAX;
    // The turret's M2 is the vehicle's own: nothing in the bays.
    m.loadout.usable_bays = 0;

    let b = &mut m.briefing;
    b.title = title.into();
    b.depart_line = b.depart_line.replace(&old_takeoff, &m.takeoff.name);
    b.land_line = b.land_line.replace(&old_landing, &m.landing.name);
    b.base_date_line = b.base_date_line.replace(&old_takeoff, &m.takeoff.name);
    b.primary_summary.clone_from(&m.primary.intelligence);
    b.primary_objective.clone_from(&m.primary.objective);
    b.secondary_summary.clone_from(&m.secondary.intelligence);
    b.secondary_objective.clone_from(&m.secondary.objective);
    b.armament = vec!["M2 .50 cal, 800 rounds".into()];
    let l = &data.briefings.labels;
    let mut lines = vec![
        b.header.clone(),
        b.title.clone(),
        b.pilot_line.clone(),
        b.base_date_line.clone(),
        l.primary.clone(),
        b.primary_summary.clone(),
        l.objective.clone(),
        b.primary_objective.clone(),
        l.secondary.clone(),
        b.secondary_summary.clone(),
        l.objective.clone(),
        b.secondary_objective.clone(),
        l.flight_plan.clone(),
        b.depart_line.clone(),
        b.land_line.clone(),
        l.roe.clone(),
        b.roe_text.clone(),
        l.armament.clone(),
    ];
    lines.extend(b.armament.iter().cloned());
    lines.retain(|l| !l.is_empty());
    b.lines = lines;
    let o = &mut m.orders;
    o.lines = vec![
        OrdersLine { text: orders[0].0.clone(), color: 0x11 },
        OrdersLine { text: orders[0].1.clone(), color: 0x11 },
        OrdersLine { text: orders[1].0.clone(), color: 0x29 },
        OrdersLine { text: orders[1].1.clone(), color: 0x29 },
    ];
    o.primary = format!("{} {}", orders[0].0, orders[0].1).to_uppercase();
    o.secondary = format!("{} {}", orders[1].0, orders[1].1).to_uppercase();
}
