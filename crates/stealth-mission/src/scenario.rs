//! The combat air patrol, intercept and close air support missions ([`MissionKind::Cap`],
//! [`MissionKind::Intercept`], [`MissionKind::Cas`]): a generated mission whose targets are
//! units of its own, spawned, flown and judged as a custom mission's are ([`crate::custom`]).
//! None of them has a ground target to strike besides.
//!
//! - CAP: a friendly airfield or place to defend for some minutes against raids of strike
//!   aircraft, one after the other, with fighters along.
//! - Intercept: one package of strike aircraft or bombers on its way to a friendly place, to be
//!   shot down (primary) before it gets there (secondary).
//! - CAS: the enemy's tanks and fighting vehicles gathered round a town at the front, or a column
//!   of them on the move, with guns and shoulder-fired missiles along.

use anyhow::{Result, ensure};
use stealth_formats::Years;

use crate::airlift::sam_sites;
use crate::custom::{
    Action, CUSTOM_TARGET, CustomSetup, Defend, MAP_PER_KM as KM, SetupKind, SetupUnit, Start,
    TargetRef, Waypoint, briefing_lines, object_name, say,
};
use crate::world::{TheaterData, WorldObject, flags as F};
use crate::{
    Amount, Base, GameData, MapPoint, Mission, MissionKind, OrdersLine, Target, WorldPoint,
};

/// Weapons (units.ron `weapons`).
const AIM9: i16 = 0;
const AIM120: i16 = 1;
const MAVERICK: i16 = 5;
const GBU12: i16 = 6;
const ROCKEYE: i16 = 7;
/// A knot in map units a minute.
const KNOT_MIN: f64 = 1.852 / 60.0 * KM;
/// The raids' speed (knots) and the farthest from their target they start (map units).
const RAID_KTS: u16 = 430;
const RAID_FAR: f64 = 260.0 * KM;
/// Vehicles of a column stand this far apart (map units), its units a little more.
const COLUMN_GAP: f64 = 0.35 * KM;
/// The column's way (map units).
const COLUMN_WAY: f64 = 12.0 * KM;
/// Where the vehicles are is this far from every SAM site, if there is such a place.
const SAM_CLEAR: f64 = 18.0 * KM;

/// A friendly town this near an enemy place is at the front (map units).
const FRONT: f64 = 80.0 * KM;

/// The native eras' strike aircraft, bombers, fighters and armour, the newest first (those of
/// the mission's year are flown and fielded).
const STRIKE: [&str; 6] = ["su34", "su25", "su24", "mig23bn", "su22", "il28"];
const FIGHTERS: [&str; 6] = ["su35", "su27", "mig29", "mig23", "mig21", "mig17"];
const TANKS: [(&str, u16); 3] = [("T90", 1996), ("T72", 1973), ("T55", 0)];
const CARRIERS: [(&str, u16); 2] = [("Bmp2", 1980), ("Btr60", 0)];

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
            pose: Default::default(),
            object: None,
        });
        id
    }

    fn ground(&mut self, kind: &str, count: u8, at: (i32, i32), way: Vec<Waypoint>) -> u32 {
        let heading = match way.first() {
            Some(w) => heading(toward(at, (w.x, w.y))),
            None => self.r.r(360) as u16,
        };
        let kind = SetupKind::Ground { kind: kind.into(), count };
        self.unit(kind, at, heading, Start::default(), 0, way)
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

    /// The enemy's tank and fighting vehicle.
    fn armour(&self, m: &Mission) -> (String, String) {
        if let Some(g) = m.roster.as_ref().and_then(|r| r.red.garrison.clone()) {
            return g;
        }
        let of = |list: &[(&str, u16)]| {
            list.iter().find(|k| k.1 <= self.year).map_or("T55", |k| k.0).to_string()
        };
        (of(&TANKS), of(&CARRIERS))
    }

    /// The air defence that goes with the enemy's armour.
    fn defences(&self, m: &Mission) -> Vec<&'static str> {
        let year = self.year;
        crate::eras::AIR_DEFENCE
            .iter()
            .filter(|(n, y)| match &m.roster {
                Some(r) => r.red.fields(n),
                None => in_service(*y, year),
            })
            .map(|d| d.0)
            .filter(|n| matches!(*n, "Zsu" | "Manpads" | "Sa9" | "Sa13" | "Zsu572"))
            // (The SA-13 in the SA-9's place where both are there.)
            .filter(|n| *n != "Sa9" || year < 1980)
            .filter(|n| *n != "Zsu572" || year < 1970)
            .collect()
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

/// The friendly base nearest `p` the player's aircraft may take off from (object index): an
/// airfield, or a helicopter's forward arming and refuelling point; not at `p` itself.
fn base_near(m: &Mission, p: (i32, i32)) -> Option<(usize, f64)> {
    let o = &m.world.objects;
    let kinds = F::AIRFIELD | if m.settings.helicopter { F::FARP } else { 0 };
    (3..o.len())
        .filter(|&i| {
            o[i].flags & kinds != 0
                && o[i].flags & F::FRIENDLY != 0
                && o[i].flags & (F::NEUTRAL | F::CARRIER | F::DISABLED) == 0
        })
        .map(|i| (i, dist(pos(&o[i]), p)))
        .filter(|&(_, d)| d > 3.0 * KM)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Takes off from the base nearest `p` instead when the generated one is out of reach of it;
/// where it takes off.
fn take_off_near(m: &mut Mission, p: (i32, i32)) -> (i32, i32) {
    let from = (m.takeoff.position.x, m.takeoff.position.y);
    let d = dist(from, p);
    let Some((i, _)) = base_near(m, p).filter(|b| d > reach(m).1 && b.1 < d) else {
        return from;
    };
    let old = m.takeoff.name.clone();
    let at = pos(&m.world.objects[i]);
    let name = object_name(&m.world, i);
    m.takeoff = Base {
        object_index: i as i16,
        name: name.clone(),
        position: MapPoint { x: at.0, y: at.1 },
        carrier: false,
        neutral: false,
        distance: 0,
    };
    m.exit_code = 0x0C;
    m.start_position = WorldPoint { x: at.0 << 5, y: ((0x8000 - at.1) << 5) - 0x708 };
    let b = &mut m.briefing;
    for l in [&mut b.base_date_line, &mut b.depart_line] {
        *l = l.replace(&old, &name);
    }
    at
}

/// The object of a place that may be defended: a friendly airfield, or a named friendly place.
fn defendable(o: &WorldObject) -> bool {
    o.flags & F::FRIENDLY != 0
        && o.flags & (F::NEUTRAL | F::DISABLED | F::CARRIER | F::SHIP | F::FARP) == 0
        && o.name != 0
        && (o.x, o.y) != (0, 0)
}

/// An enemy place on land the vehicles gather at.
fn enemy_place(o: &WorldObject) -> bool {
    o.flags & (F::FRIENDLY | F::NEUTRAL | F::DISABLED | F::AIRFIELD | F::CARRIER | F::SHIP) == 0
        && o.unit_type == 0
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
    let story = match m.settings.kind {
        MissionKind::Cap => patrol(m, &mut b)?,
        MissionKind::Intercept => intercept(m, &mut b)?,
        _ => support(m, &mut b, th)?,
    };
    // By way of a point half way there.
    let from = (m.takeoff.position.x, m.takeoff.position.y);
    let half = ((from.0 + story.at.0) / 2, (from.1 + story.at.1) / 2);
    b.setup.route = vec![half, story.at];
    m.custom = Some(b.setup);
    brief(m, data, &story, half);
    Ok(())
}

/// The friendly place to defend and where its attackers come from (the takeoff base moved near
/// it when it is far from everything).
fn threatened(m: &mut Mission, b: &mut Build) -> Result<(usize, (i32, i32))> {
    let from = (m.takeoff.position.x, m.takeoff.position.y);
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
    take_off_near(m, p);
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

fn patrol(m: &mut Mission, b: &mut Build) -> Result<Story> {
    let (place, red) = threatened(m, b)?;
    let from = (m.takeoff.position.x, m.takeoff.position.y);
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

fn intercept(m: &mut Mission, b: &mut Build) -> Result<Story> {
    let (place, red) = threatened(m, b)?;
    let from = (m.takeoff.position.x, m.takeoff.position.y);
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

fn support(m: &mut Mission, b: &mut Build, th: &TheaterData) -> Result<Story> {
    let dry = |p: (i32, i32)| !th.is_water(p.0, p.1);
    let o = &m.world.objects;
    // The enemy's places and the friendly towns at the front, with how far they are from the
    // friendly base nearest them.
    let red: Vec<(i32, i32)> = o.iter().skip(3).filter(|o| enemy_place(o)).map(pos).collect();
    let front = |o: &WorldObject| {
        defendable(o) && o.flags & F::AIRFIELD == 0 && red.iter().any(|&q| dist(q, pos(o)) <= FRONT)
    };
    let mut places: Vec<(usize, f64)> = (3..o.len())
        .filter(|&i| (enemy_place(&o[i]) || front(&o[i])) && dry(pos(&o[i])))
        .map(|i| (i, base_near(m, pos(&o[i])).map_or(f64::MAX, |b| b.1)))
        .collect();
    ensure!(!places.is_empty(), "no enemy place on land in {}", m.theater_name);
    places.sort_by(|a, b| a.1.total_cmp(&b.1));
    // One the length asked for away, out of the immediate reach of the SAM sites if there is
    // such a place; where there are few, one of the nearest.
    let sams = sam_sites(m);
    let clear = |i: usize| sams.iter().all(|&s| dist(s, pos(&o[i])) >= SAM_CLEAR);
    let (lo, hi) = reach(m);
    let mut within: Vec<usize> =
        places.iter().filter(|p| (lo..=hi).contains(&p.1)).map(|p| p.0).collect();
    if within.len() < 3 {
        within =
            places.iter().filter(|p| p.1 >= lo && p.1 <= hi * 2.0).take(4).map(|p| p.0).collect();
    }
    let calm: Vec<usize> = within.iter().copied().filter(|&i| clear(i)).collect();
    let list = if calm.is_empty() { &within } else { &calm };
    let place = b.r.pick(list).copied().unwrap_or(places[0].0);
    let p = pos(&o[place]);
    let from = take_off_near(m, p);
    let level = m.settings.opponents as i32;
    let (tank, carrier) = b.armour(m);
    // The road: toward the friendly base first, then turning farther off that way.
    let home = toward(p, from);
    let road = (0..12).find_map(|k| {
        let turn = (if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 }) as f64 * 30f64.to_radians();
        let u =
            (home.0 * turn.cos() - home.1 * turn.sin(), home.0 * turn.sin() + home.1 * turn.cos());
        // (The column's tail is behind its place.)
        let ok = (-5..=12).all(|s| dry(along(p, u, s as f64 * COLUMN_WAY / 12.0)));
        ok.then_some(u)
    });
    let column = b.r.r(2) == 0;
    let mut targets = Vec::new();
    let mut vehicles = 0;
    let guns = b.defences(m);
    let escort = match m.settings.air_defences {
        Amount::None => 0,
        Amount::Low => 1,
        Amount::Normal => 1 + level / 2,
        Amount::High => 2 + level,
    };
    let at = match road.filter(|_| column) {
        Some(u) => {
            let off = |d: f64, s: f64| along(along(p, u, d), (-u.1, u.0), s);
            // A bend in the middle, where there is room for one.
            let bend = Some((b.r.r(21) - 10) as f64 / 100.0)
                .filter(|&b| {
                    (0..=8).all(|k| {
                        let f = k as f64 / 8.0;
                        let side = COLUMN_WAY * b * (1.0 - (2.0 * f - 1.0).abs());
                        dry(off(COLUMN_WAY * f, side))
                    })
                })
                .unwrap_or(0.0);
            // The tanks lead, the fighting vehicles behind them, a gun or missiles after each.
            let mut back = 0.0;
            let mut units = vec![(tank, 3 + b.r.r(2) as u8, true), (carrier, 4, true)];
            // (What drives along: the teams with shoulder-fired missiles do not.)
            let driven: Vec<&str> = guns.into_iter().filter(|g| *g != "Manpads").collect();
            if escort > 0
                && let Some(g) = b.r.pick(&driven)
            {
                units.push((g.to_string(), escort.min(3) as u8, false));
            }
            for (kind, count, target) in units {
                let s = off(-back, 0.0);
                let way = [off(COLUMN_WAY * 0.5, COLUMN_WAY * bend), off(COLUMN_WAY, 0.0)]
                    .map(|(x, y)| Waypoint::at(x, y));
                let id = b.ground(&kind, count, s, way.to_vec());
                back += (count as f64 + 1.0) * COLUMN_GAP;
                if target {
                    targets.push(TargetRef::Unit(id));
                    vehicles += count as i32;
                }
            }
            off(COLUMN_WAY * 0.3, 0.0)
        }
        None => {
            // Round the place: groups of two or three, a gun or a missile team between them.
            let groups = 3 + level.min(2) / 2 + b.r.r(2);
            let turn = b.r.r(360) as f64;
            let n = groups + escort;
            for k in 0..n {
                let a = (turn + 360.0 * k as f64 / n as f64).to_radians();
                let far = (0.7 + b.r.r(13) as f64 / 10.0) * KM;
                // (A harbour: nearer in, where it is dry.)
                let spot = [1.0, 0.7, 0.4, 0.2]
                    .iter()
                    .map(|s| along(p, (a.cos(), a.sin()), far * s))
                    .find(|&q| dry(q));
                let Some(q) = spot else { continue };
                // The groups first round the ring, every other one of tanks.
                if k * groups / n != (k + 1) * groups / n || escort == 0 {
                    let count = 2 + b.r.r(2) as u8;
                    let kind = if targets.len() % 2 == 0 { tank.clone() } else { carrier.clone() };
                    let id = b.ground(&kind, count, q, Vec::new());
                    targets.push(TargetRef::Unit(id));
                    vehicles += count as i32;
                } else if let Some(&g) = b.r.pick(&guns) {
                    b.ground(g, 1, q, Vec::new());
                }
            }
            p
        }
    };
    ensure!(!targets.is_empty(), "no room for vehicles in {}", m.theater_name);
    let moving = b.setup.units.iter().any(|u| !u.route.is_empty());
    b.setup.primary = targets;
    let name = object_name(&m.world, place);
    let count = vehicles.to_string();
    let (id, english) = if moving {
        (
            "scen-cas-column",
            "An enemy column of {count} armoured vehicles is on the move near {place}. Find it \
             and destroy it.",
        )
    } else {
        (
            "scen-cas-group",
            "{count} enemy armoured vehicles have gathered around {place}. Destroy them before \
             they move on.",
        )
    };
    let armour = say(
        "scen-armour",
        "{count} armoured vehicles near {place}",
        &[("count", &count), ("place", &name)],
    );
    Ok(Story {
        summary: say(id, english, &[("count", &count), ("place", &name)]),
        primary: vec![(armour, None)],
        secondary: Vec::new(),
        at,
        second_at: at,
        place: name,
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

    // The stores: air-to-air missiles, or what kills vehicles (the real F-117A: its bombs).
    let x = &data.tables;
    let unavailable = |w: i16| m.weapon_unavailable.get(w as usize).is_some_and(|&u| u != 0);
    let first = |list: &[i16]| list.iter().copied().find(|&w| !unavailable(w)).unwrap_or(list[0]);
    let bays = match (m.settings.kind, m.loadout.usable_bays) {
        (MissionKind::Cas, 2) => vec![GBU12, first(&[ROCKEYE, GBU12])],
        (MissionKind::Cas, _) => {
            let (a, c) = (first(&[MAVERICK, GBU12]), first(&[ROCKEYE, GBU12]));
            vec![a, GBU12, c, a]
        }
        (_, 2) => Vec::new(),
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
        MissionKind::Intercept => ("kind-intercept", "Intercept"),
        _ => ("kind-cas", "Close air support"),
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
