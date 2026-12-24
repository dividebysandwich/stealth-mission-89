//! The combat air patrol and intercept missions ([`MissionKind::Cap`],
//! [`MissionKind::Intercept`]): a generated mission whose targets are
//! units of its own, spawned, flown and judged as a custom mission's are ([`crate::custom`]).
//! Neither has a ground target to strike besides.
//!
//! - CAP: a friendly airfield or place to defend for some minutes against raids of strike
//!   aircraft, one after the other, with fighters along.
//! - Intercept: one package of strike aircraft or bombers on its way to a friendly place, to be
//!   shot down (primary) before it gets there (secondary).

use anyhow::{Result, ensure};
use stealth_formats::Years;

use crate::custom::{
    Action, CUSTOM_TARGET, CustomSetup, Defend, MAP_PER_KM as KM, SetupKind, SetupUnit, Start,
    TargetRef, Waypoint, briefing_lines, object_name, say,
};
use crate::world::{TheaterData, WorldObject, flags as F};
use crate::{Amount, Base, GameData, MapPoint, Mission, MissionKind, OrdersLine, Target};

/// Weapons (units.ron `weapons`).
const AIM9: i16 = 0;
const AIM120: i16 = 1;
/// A knot in map units a minute.
const KNOT_MIN: f64 = 1.852 / 60.0 * KM;
/// The raids' speed (knots) and the farthest from their target they start (map units).
const RAID_KTS: u16 = 430;
const RAID_FAR: f64 = 260.0 * KM;
/// The native eras' strike aircraft and fighters, the newest first (those of
/// the mission's year are flown).
const STRIKE: [&str; 6] = ["su34", "su25", "su24", "mig23bn", "su22", "il28"];
const FIGHTERS: [&str; 6] = ["su35", "su27", "mig29", "mig23", "mig21", "mig17"];

/// Small LCG for the scenario's choices (the mission generator's RNG is not touched).
struct R(u32);

impl R {
    fn r(&mut self, n: i32) -> i32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12345);
        if n <= 0 { 0 } else { ((self.0 >> 16) % n as u32) as i32 }
    }

    fn pick<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> {
        v.get(self.r(v.len() as i32) as usize)
    }
}

fn dist(a: (i32, i32), b: (i32, i32)) -> f64 {
    ((a.0 - b.0) as f64).hypot((a.1 - b.1) as f64)
}

fn pos(o: &WorldObject) -> (i32, i32) {
    (o.x, o.y)
}

/// `d` map units from `p` toward unit vector `u`.
fn along(p: (i32, i32), u: (f64, f64), d: f64) -> (i32, i32) {
    ((p.0 as f64 + u.0 * d).round() as i32, (p.1 as f64 + u.1 * d).round() as i32)
}

fn toward(a: (i32, i32), b: (i32, i32)) -> (f64, f64) {
    let d = dist(a, b).max(1.0);
    ((b.0 - a.0) as f64 / d, (b.1 - a.1) as f64 / d)
}

/// Degrees clockwise from north of unit vector `u` (y south).
fn heading(u: (f64, f64)) -> u16 {
    (u.0.atan2(-u.1).to_degrees().round() as i32).rem_euclid(360) as u16
}

fn in_service(y: Years, year: u16) -> bool {
    y.from <= year && y.to.is_none_or(|t| year <= t)
}

/// What the scenario is made of so far.
struct Build<'a> {
    data: &'a GameData,
    r: R,
    year: u16,
    setup: CustomSetup,
}

impl Build<'_> {
    fn id(&self) -> u32 {
        self.setup.units.len() as u32 + 1
    }

    /// A red unit; its id.
    fn unit(
        &mut self,
        kind: SetupKind,
        at: (i32, i32),
        heading: u16,
        start: Start,
        delay_s: u32,
        route: Vec<Waypoint>,
    ) -> u32 {
        let id = self.id();
        let looped = matches!(kind, SetupKind::Ground { .. }) && !route.is_empty();
        self.setup.units.push(SetupUnit {
            id,
            blue: false,
            x: at.0,
            y: at.1,
            heading,
            kind,
            start,
            delay_s,
            route,
            looped,
            object: None,
        });
        id
    }

    /// The enemy's aircraft for a job: the era's, else the native ones of the year.
    fn aircraft(&mut self, m: &Mission, fighters: bool) -> i32 {
        let planes = &self.data.tables.planes;
        let roster =
            m.roster.as_ref().map(|r| if fighters { &r.red.fighter } else { &r.red.strike });
        let types: Vec<i32> = match roster.filter(|v| !v.is_empty()) {
            Some(v) => v.iter().map(|&t| t as i32).collect(),
            None => {
                let native = if fighters { &FIGHTERS } else { &STRIKE };
                native
                    .iter()
                    .filter_map(|id| planes.iter().position(|p| p.id == *id))
                    .filter(|&i| in_service(planes[i].years, self.year))
                    .map(|i| i as i32)
                    .take(3)
                    .collect()
            }
        };
        self.r.pick(&types).copied().unwrap_or(0)
    }

    fn plane_name(&self, spec: i32) -> String {
        self.data.tables.planes.get(spec as usize).map_or_else(String::new, |p| p.name.clone())
    }

    /// `strikers` and their fighters up `minutes` before they are over object `target`, coming
    /// from `from`; the strikers' unit id.
    fn raid(
        &mut self,
        m: &Mission,
        target: usize,
        from: (i32, i32),
        eta: f64,
        strikers: (i32, u8),
        escorts: u8,
    ) -> u32 {
        let tp = pos(&m.world.objects[target]);
        // Each a little to one side of the straight way.
        let u = toward(tp, from);
        let side = (self.r.r(60) - 30) as f64 / 100.0;
        let u = toward((0, 0), along((0, 0), (u.0 - u.1 * side, u.1 + u.0 * side), 10000.0));
        let speed = RAID_KTS as f64 * KNOT_MIN;
        let p = along(tp, u, (speed * eta).min(RAID_FAR));
        let p = m.world.span.clamp(p.0, p.1, 0x100);
        let delay = ((eta - dist(p, tp) / speed) * 60.0).max(0.0) as u32;
        let alt_ft = 12000 + 1000 * self.r.r(9) as u32;
        let start = Start::Airborne { alt_ft, kts: RAID_KTS };
        let alt = |ft: u32, x: i32, y: i32, action| Waypoint { x, y, alt_ft: Some(ft), action };
        let attack = Action::Attack(TargetRef::Object(target as i16));
        let (spec, count) = strikers;
        let id = self.unit(
            SetupKind::Aircraft { spec, count },
            p,
            heading(toward(p, tp)),
            start,
            delay,
            vec![alt(alt_ft, tp.0, tp.1, attack)],
        );
        if escorts > 0 {
            let spec = self.aircraft(m, true);
            // A few kilometres ahead, higher; over the target they stay for a while.
            let e = along(p, toward(p, tp), 6.0 * KM);
            let up = alt_ft + 4000;
            let cap = Action::Cap { minutes: 5, radius_km: 40 };
            let gate = along(tp, u, 25.0 * KM);
            self.unit(
                SetupKind::Aircraft { spec, count: escorts },
                e,
                heading(toward(p, tp)),
                Start::Airborne { alt_ft: up, kts: RAID_KTS },
                delay,
                vec![alt(up, gate.0, gate.1, cap)],
            );
        }
        id
    }
}

/// Minutes the player takes from the start to a place `d` map units off.
fn minutes_to(m: &Mission, d: f64) -> f64 {
    let kts = if m.settings.helicopter { 120.0 } else { 420.0 };
    3.0 + d / (kts * KNOT_MIN)
}

/// How far from the takeoff base the scenario is to be (map units, from and to).
fn reach(m: &Mission) -> (f64, f64) {
    use crate::Length::*;
    let km = match (m.settings.helicopter, m.settings.length) {
        (true, Short) => (6.0, 18.0),
        (true, Medium) => (10.0, 30.0),
        (true, Long) => (25.0, 50.0),
        (false, Short) => (15.0, 45.0),
        (false, Medium) => (30.0, 90.0),
        (false, Long) => (80.0, 160.0),
    };
    (km.0 * KM, km.1 * KM)
}

/// One of `places` (object indices) within reach of `from`, else the one nearest to it.
fn choose(m: &Mission, r: &mut R, places: &[usize], from: (i32, i32)) -> Option<usize> {
    let (lo, hi) = reach(m);
    let d = |i: usize| dist(pos(&m.world.objects[i]), from);
    let within: Vec<usize> =
        places.iter().copied().filter(|&i| (lo..=hi).contains(&d(i))).collect();
    r.pick(&within).copied().or_else(|| {
        let off = |i: usize| (d(i) - lo).abs().min((d(i) - hi).abs());
        places.iter().copied().min_by(|&a, &b| off(a).total_cmp(&off(b)))
    })
}

/// The object of a place that may be defended: a friendly airfield, or a named friendly place.
fn defendable(o: &WorldObject) -> bool {
    o.flags & F::FRIENDLY != 0
        && o.flags & (F::NEUTRAL | F::DISABLED | F::CARRIER | F::SHIP | F::FARP) == 0
        && o.name != 0
        && (o.x, o.y) != (0, 0)
}

/// What the briefing says.
struct Story {
    summary: String,
    primary: Vec<(String, Option<u16>)>,
    secondary: Vec<(String, Option<u16>)>,
    /// Where the targets are, and what the primary one is called.
    at: (i32, i32),
    second_at: (i32, i32),
    place: String,
}

/// Turns a generated mission into the scenario its kind asks for.
pub(crate) fn apply(m: &mut Mission, data: &GameData, th: &TheaterData) -> Result<()> {
    let mut b = Build {
        data,
        r: R(m.rng.holdrand_exit ^ 0x5CE4_A210 ^ (m.settings.kind.id() as u32) << 8),
        year: th.date_for(m.settings.era).2,
        setup: CustomSetup {
            defences: m.settings.air_defences != Amount::None,
            ..Default::default()
        },
    };
    // The generator's own targets go, and its special aircraft stays home.
    for o in m.world.objects.iter_mut().take(3) {
        *o = Default::default();
    }
    if let (Some(f), Some(home)) =
        (m.world.flights.first_mut(), th.world_for(m.settings.era).flights.first())
    {
        *f = *home;
    }
    m.special_aircraft = None;
    m.escort = -1;
    let from = (m.takeoff.position.x, m.takeoff.position.y);
    let story = match m.settings.kind {
        MissionKind::Cap => patrol(m, &mut b, from)?,
        _ => intercept(m, &mut b, from)?,
    };
    // By way of a point half way there.
    let half = ((from.0 + story.at.0) / 2, (from.1 + story.at.1) / 2);
    b.setup.route = vec![half, story.at];
    m.custom = Some(b.setup);
    brief(m, data, &story, half);
    Ok(())
}

/// The friendly place to defend and where its attackers come from.
fn threatened(m: &Mission, b: &mut Build, from: (i32, i32)) -> Result<(usize, (i32, i32))> {
    let o = &m.world.objects;
    let places: Vec<usize> =
        (3..o.len()).filter(|&i| defendable(&o[i]) && i as i16 != m.takeoff.object_index).collect();
    let fields: Vec<usize> =
        places.iter().copied().filter(|&i| o[i].flags & F::AIRFIELD != 0).collect();
    // An airfield half the time, where there is one in reach.
    let (lo, hi) = reach(m);
    let near = fields.iter().any(|&i| (lo..=hi).contains(&dist(pos(&o[i]), from)));
    let list = if near && b.r.r(2) == 0 { &fields } else { &places };
    let place = choose(m, &mut b.r, list, from);
    ensure!(place.is_some(), "no friendly place in {}", m.theater_name);
    let place = place.unwrap_or(0);
    let p = pos(&o[place]);
    let red = (3..o.len())
        .filter(|&i| {
            o[i].flags & (F::FRIENDLY | F::NEUTRAL | F::DISABLED | F::CARRIER) == 0
                && o[i].flags & F::AIRFIELD != 0
        })
        .map(|i| pos(&o[i]))
        .min_by(|a, c| dist(*a, p).total_cmp(&dist(*c, p)));
    ensure!(red.is_some(), "no enemy airfield in {}", m.theater_name);
    Ok((place, red.unwrap_or(p)))
}

/// Fighters with each raid.
fn escorts(m: &Mission, b: &mut Build) -> u8 {
    let n = match m.settings.enemy_aircraft {
        Amount::None => return 0,
        Amount::Low => m.settings.opponents as i32 - 1,
        Amount::Normal => m.settings.opponents as i32 - 1 + b.r.r(2),
        Amount::High => m.settings.opponents as i32 + 1,
    };
    n.clamp(0, 4) as u8
}

fn patrol(m: &Mission, b: &mut Build, from: (i32, i32)) -> Result<Story> {
    let (place, red) = threatened(m, b, from)?;
    let at = pos(&m.world.objects[place]);
    let level = m.settings.opponents as i32;
    let raids = 2 + i32::from(level >= 2);
    let mut eta = (minutes_to(m, dist(from, at)) + 3.0).max(8.0);
    for _ in 0..raids {
        let spec = b.aircraft(m, false);
        let count = (1 + level / 2 + b.r.r(2)).clamp(1, 4) as u8;
        let escort = escorts(m, b);
        b.raid(m, place, red, eta, (spec, count), escort);
        eta += (5 + b.r.r(4)) as f64;
    }
    let minutes = (eta.ceil() as u16).next_multiple_of(5);
    let target = TargetRef::Object(place as i16);
    b.setup.primary = vec![target];
    b.setup.defend = vec![Defend { target, minutes }];
    let name = object_name(&m.world, place);
    Ok(Story {
        summary: say(
            "scen-cap",
            "Enemy strike aircraft are expected over {place}. Hold the air over it until they are \
             beaten off: a single one that gets through can put it out of action.",
            &[("place", &name)],
        ),
        primary: vec![(name.clone(), Some(minutes))],
        secondary: Vec::new(),
        at,
        second_at: at,
        place: name,
    })
}

fn intercept(m: &Mission, b: &mut Build, from: (i32, i32)) -> Result<Story> {
    let (place, red) = threatened(m, b, from)?;
    let tp = pos(&m.world.objects[place]);
    let level = m.settings.opponents as i32;
    let spec = b.aircraft(m, false);
    let count = (2 + level + b.r.r(2) - 1).clamp(2, 4) as u8;
    let escort = escorts(m, b);
    // Time to climb out and meet them short of their target.
    let eta = (minutes_to(m, dist(from, tp)) + 6.0).max(13.0);
    let id = b.raid(m, place, red, eta, (spec, count), escort);
    let target = TargetRef::Object(place as i16);
    b.setup.primary = vec![TargetRef::Unit(id)];
    b.setup.secondary = vec![target];
    let minutes = (eta.ceil() as u16 + 5).next_multiple_of(5);
    b.setup.defend = vec![Defend { target, minutes }];
    let name = object_name(&m.world, place);
    let what = format!("{count} x {}", b.plane_name(spec));
    let start = b.setup.units.iter().find(|u| u.id == id).map_or(red, |u| (u.x, u.y));
    let mut summary = say(
        "scen-intercept",
        "Early warning reports {aircraft} on their way to {place}. Shoot them down before they \
         get there.",
        &[("aircraft", &what), ("place", &name)],
    );
    let meet = if m.settings.helicopter { 10.0 } else { 40.0 };
    if escort > 0 {
        summary.push(' ');
        summary.push_str(&say("scen-escorted", "Fighters escort them.", &[]));
    }
    Ok(Story {
        summary,
        primary: vec![(what.clone(), None)],
        secondary: vec![(name, Some(minutes))],
        // Where they are met: a third of their way out from the place.
        at: along(tp, toward(tp, start), (dist(tp, start) / 3.0).min(meet * KM)),
        second_at: tp,
        place: what,
    })
}

/// The targets, the route, the stores, the briefing and the orders.
fn brief(m: &mut Mission, data: &GameData, s: &Story, half: (i32, i32)) {
    let base = m.takeoff.object_index;
    let point = |p: (i32, i32)| MapPoint { x: p.0, y: p.1 };
    let target = |old: &Target, any: bool, at: (i32, i32), name: &str| Target {
        mission_type: if any { CUSTOM_TARGET } else { 0 },
        type_name: "custom".into(),
        code: 0,
        has_deadline: false,
        area_target: false,
        rubble_at_deadline: false,
        special_model: None,
        object_index: -1,
        base_index: base,
        place_name: name.to_string(),
        shape: 0,
        shape_name: String::new(),
        placed_by_generator: false,
        position: point(at),
        role: None,
        weapon_class: 0,
        dist: 0,
        intelligence: String::new(),
        objective: String::new(),
        ..old.clone()
    };
    m.primary = target(&m.primary, true, s.at, &s.place);
    let second = s.secondary.first().map_or("", |x| x.0.as_str());
    m.secondary = target(&m.secondary, !s.secondary.is_empty(), s.second_at, second);

    // There and back to where it took off.
    let (old_landing, home) = (m.landing.name.clone(), m.takeoff.name.clone());
    let from = (m.takeoff.position.x, m.takeoff.position.y);
    m.landing = Base { distance: dist(from, s.at) as i16, ..m.takeoff.clone() };
    m.waypoints = [point(half), point(s.at), point(s.second_at), point(from)];
    let way = dist(from, s.at) + dist(s.at, s.second_at) + dist(s.second_at, from);
    m.route_length = (way / KM) as i16;
    m.time.has_deadline = false;
    m.time.deadline_ticks = i16::MAX;
    let old_fuel = m.fuel_lbs.to_string();
    // (And the time over the place.)
    m.fuel_lbs = (12 * (m.route_length as i32 + 150)).min(i16::MAX as i32) as i16;
    m.briefing.fuel_line = m.briefing.fuel_line.replace(&old_fuel, &m.fuel_lbs.to_string());

    // The stores: air-to-air missiles (the real F-117A carries none: the generator's).
    let x = &data.tables;
    let unavailable = |w: i16| m.weapon_unavailable.get(w as usize).is_some_and(|&u| u != 0);
    let first = |list: &[i16]| list.iter().copied().find(|&w| !unavailable(w)).unwrap_or(list[0]);
    let bays = match m.loadout.usable_bays {
        2 => Vec::new(),
        _ => vec![first(&[AIM120, AIM9]), AIM9, first(&[AIM120, AIM9]), AIM9],
    };
    for (b, w) in m.loadout.bays.iter_mut().zip(bays) {
        b.weapon = w;
        b.name = x.weapon_name(w).into();
        b.count = x.weapon_qty(w);
    }

    let line = |list: &[(String, Option<u16>)]| -> String {
        let part = |defend: bool, id: &str, english: &str| {
            let v: Vec<String> = list
                .iter()
                .filter(|t| t.1.is_some() == defend)
                .map(|(n, min)| min.map_or_else(|| n.clone(), |min| format!("{n} ({min} min)")))
                .collect();
            (!v.is_empty()).then(|| say(id, english, &[("targets", &v.join(", "))]))
        };
        [
            part(false, "cust-briefing-primary", "Destroy: {targets}"),
            part(true, "cust-briefing-defend", "Defend: {targets}"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(". ")
    };
    let (id, title) = match m.settings.kind {
        MissionKind::Cap => ("kind-cap", "Combat air patrol"),
        _ => ("kind-intercept", "Intercept"),
    };
    let b = &mut m.briefing;
    b.title = say(id, title, &[]);
    b.primary_summary = s.summary.clone();
    b.primary_objective = line(&s.primary);
    b.secondary_summary = String::new();
    b.secondary_objective = if s.secondary.is_empty() {
        String::new()
    } else {
        say("cust-briefing-secondary", "Secondary: {targets}", &[("targets", &line(&s.secondary))])
    };
    b.land_line = b.land_line.replace(&old_landing, &home);
    b.armament = m.loadout.bays[..m.loadout.usable_bays].iter().map(|b| b.name.clone()).collect();
    briefing_lines(b, &data.briefings.labels);
    let order = |list: &[(String, Option<u16>)], upper: bool| -> Vec<String> {
        list.iter()
            .map(|(n, min)| {
                let verb = if min.is_some() { "Defend" } else { "Destroy" };
                let t = format!("{verb} {n}");
                if upper { t.to_uppercase() } else { t }
            })
            .collect()
    };
    let o = &mut m.orders;
    o.lines = vec![OrdersLine { text: m.briefing.title.clone(), color: 0x11 }];
    for text in order(&s.primary, false).into_iter().chain(order(&s.secondary, false)) {
        o.lines.push(OrdersLine { text, color: 0x29 });
    }
    o.lines.push(OrdersLine { text: format!("Return to {home}"), color: 0x29 });
    o.primary = order(&s.primary, true).join(" / ");
    o.secondary = order(&s.secondary, true).join(" / ");
    o.return_to = format!("RETURN TO {}", home.to_uppercase());
}
