//! Reads a recording (ACMI 2.x text) back into the tracks of what flew, drove and was fired in
//! it: [`Recording`]. The game's own files are what it is made for: places are the theater's
//! (`tacview::AcmiWriter` laid it on the globe), and their own lines (`tacview::OWN`) say more.
//! Another program's file reads too if it is of one of the game's theaters.

use std::collections::HashMap;
use std::io::BufRead;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use bevy::math::{DVec3, Quat, Vec3};
use stealth_mission::Mission;
use stealth_sim::aaa::GroundKind;

use crate::explosions::Calibre;
use crate::flight::Aircraft;
use crate::tacview::OWN;
use crate::world::WU;

/// A tile object of the theater: level, column, row, index.
pub type Tile = (usize, i32, i32, u16);

/// The player's object in the game's own recordings.
pub const PLAYER: u64 = 0x100;
/// The other pilots' and the AI aircraft's first objects, and the first of what is counted up
/// (ground units, rounds): below it are the theater's own sites and buildings.
const PILOTS: std::ops::Range<u64> = 0x200..0x1000;
const COUNTED: u64 = 0x100000;

/// What an object is drawn as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The player's or another pilot's aircraft.
    Pilot,
    Aircraft,
    Missile,
    Bomb,
    /// Vehicles, guns, ships: what stands or drives on the ground.
    Ground,
    /// A gun round, a tank's shell.
    Round,
    Flare,
    Chaff,
    /// Part of the theater, or nothing to see (waypoints, a flak burst: a blast shows it).
    Unseen,
}

/// Where an object is at a time (s): Bevy metres.
#[derive(Debug, Clone, Copy)]
pub struct Key {
    pub t: f64,
    pub at: DVec3,
    pub rot: Quat,
}

/// Something that was in the recording for a while.
#[derive(Debug, Clone)]
pub struct Object {
    pub id: u64,
    pub kind: Kind,
    pub name: String,
    pub pilot: String,
    pub call_sign: String,
    pub blue: bool,
    /// The aircraft model drawn (`tacview::OWN` lines), the ground unit's kind.
    pub model: Option<i32>,
    pub unit: Option<GroundKind>,
    pub keys: Vec<Key>,
    /// When it went, and whether by being destroyed.
    pub gone: f64,
    pub destroyed: bool,
    /// Its gear going down or up.
    gear: Vec<(f64, bool)>,
    /// The player's throttle (0..1) and afterburner (0..1).
    power: Vec<(f64, f32, f32)>,
    /// Who fired it (0: nobody said).
    pub parent: u64,
    /// It lives in metres as drawn, not in the simulation's feet drawn compressed.
    metres: bool,
}

/// Longer than this (s) between two keys nothing moved until just (`HELD`) before the second.
const GAP: f64 = 1.5;
const HELD: f64 = 0.2;
/// Faster than this (m/s) it was moved, not flown.
const JUMP: f64 = 3000.0;

impl Object {
    /// The altitude (ft) at a drawn height (m).
    pub fn altitude(&self, y: f64) -> f64 {
        if self.metres { y / 0.3048 } else { true_feet(y) }
    }

    pub fn from(&self) -> f64 {
        self.keys.first().map_or(f64::INFINITY, |k| k.t)
    }

    pub fn there(&self, t: f64) -> bool {
        t >= self.from() && t < self.gone
    }

    /// Its velocity (m/s) at key `i`, from the keys beside it.
    fn velocity(&self, i: usize) -> DVec3 {
        let k = &self.keys;
        let near = |a: usize, b: usize| steady(&k[a], &k[b]);
        let (a, b) = match (i > 0 && near(i - 1, i), i + 1 < k.len() && near(i, i + 1)) {
            (true, true) => (i - 1, i + 1),
            (true, false) => (i - 1, i),
            (false, true) => (i, i + 1),
            (false, false) => return DVec3::ZERO,
        };
        (k[b].at - k[a].at) / (k[b].t - k[a].t).max(1e-3)
    }

    /// Where it is at `t` (its first or last place outside its time) and its velocity (m/s).
    pub fn pose(&self, t: f64) -> (DVec3, Quat, DVec3) {
        let k = &self.keys;
        let i = k.partition_point(|k| k.t <= t);
        if i == 0 || k.is_empty() {
            return k.first().map_or((DVec3::ZERO, Quat::IDENTITY, DVec3::ZERO), |k| {
                (k.at, k.rot, DVec3::ZERO)
            });
        }
        let a = &k[i - 1];
        let Some(b) = k.get(i) else {
            // A little past the last: it flies on until it is said to be gone.
            let v = if t - a.t < 0.5 { self.velocity(i - 1) } else { DVec3::ZERO };
            return (a.at + v * (t - a.t).min(0.5), a.rot, v);
        };
        // A round flies on from one to the next however long.
        let round = self.kind == Kind::Round;
        if !round && a.at.distance(b.at) > JUMP * (b.t - a.t) + 50.0 {
            return (a.at, a.rot, DVec3::ZERO);
        }
        let from = if !round && b.t - a.t > GAP { b.t - HELD } else { a.t };
        if t < from {
            return (a.at, a.rot, DVec3::ZERO);
        }
        let dt = (b.t - from).max(1e-6);
        let s = ((t - from) / dt).clamp(0.0, 1.0);
        let rot = a.rot.slerp(b.rot, s as f32);
        if round || from != a.t {
            let v = (b.at - a.at) / dt;
            return (a.at.lerp(b.at, s), rot, v);
        }
        // Hermite between the two keys.
        let (va, vb) = (self.velocity(i - 1), self.velocity(i));
        let (s2, s3) = (s * s, s * s * s);
        let at = a.at * (2.0 * s3 - 3.0 * s2 + 1.0)
            + va * dt * (s3 - 2.0 * s2 + s)
            + b.at * (3.0 * s2 - 2.0 * s3)
            + vb * dt * (s3 - s2);
        (at, rot, va.lerp(vb, s))
    }

    /// Whether its gear is down at `t` (None: it never said).
    pub fn gear_down(&self, t: f64) -> Option<bool> {
        let i = self.gear.partition_point(|g| g.0 <= t);
        self.gear.get(i.saturating_sub(1)).map(|g| g.1)
    }

    /// Its throttle and afterburner (0..1) at `t`; cruising if it never said.
    pub fn power(&self, t: f64) -> (f32, f32) {
        let i = self.power.partition_point(|p| p.0 <= t);
        self.power.get(i.saturating_sub(1)).map_or((0.7, 0.0), |p| (p.1, p.2))
    }
}

/// Two keys of one movement: close in time, no jump between them.
fn steady(a: &Key, b: &Key) -> bool {
    let dt = b.t - a.t;
    dt <= GAP && a.at.distance(b.at) <= JUMP * dt + 50.0
}

/// The sky's clock: from a time on, seconds of the day and how many go by a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    pub t: f64,
    pub seconds: f64,
    pub rate: f64,
}

/// An explosion: where (map units, altitude units) and its kind (`Combat::explosions`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blast {
    pub t: f64,
    pub at: (i32, i32, i32),
    pub kind: i32,
}

/// The lasting sounds in the player's cockpit: his gun, the fire siren, the Sidewinder seeker's
/// tone (`sound::SeekerTone`), his engines running.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cockpit {
    pub gun: bool,
    pub fire: bool,
    pub seeker: Option<usize>,
    pub engine: bool,
}

impl Cockpit {
    const QUIET: Self = Self { gun: false, fire: false, seeker: None, engine: true };
}

/// The words for the guns heard firing (None: a ship's Phalanx).
const GUNS: [(&str, Option<Calibre>); 6] = [
    ("small", Some(Calibre::Small)),
    ("cannon", Some(Calibre::Cannon)),
    ("tank", Some(Calibre::Tank)),
    ("40mm", Some(Calibre::Mm40)),
    ("105mm", Some(Calibre::Mm105)),
    ("phalanx", None),
];

/// The lines of what is heard (`own_line` reads them).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub fn sound_line(id: u8, priority: u8) -> String {
    format!("{OWN}sound {id} {priority}\n")
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub fn gun_line(calibre: Option<Calibre>, at: DVec3) -> String {
    let word = GUNS.iter().find(|g| g.1 == calibre).map_or("small", |g| g.0);
    format!("{OWN}gun {word} {:.1} {:.1} {:.1}\n", at.x, at.y, at.z)
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub fn cockpit_line(c: Cockpit) -> String {
    let seeker = c.seeker.map_or(-1, |s| s as i32);
    format!("{OWN}cockpit {} {} {seeker} {}\n", c.gun as u8, c.fire as u8, c.engine as u8)
}

#[derive(Debug, Default)]
pub struct Recording {
    /// The theater's code.
    pub theater: String,
    /// The mission flown, if the file says.
    pub mission: Option<Box<Mission>>,
    /// The local hour (0..24) at its start, by its reference time.
    pub hour: Option<f64>,
    pub title: String,
    /// Its length (s).
    pub end: f64,
    pub objects: Vec<Object>,
    /// The soldiers who boarded the helicopter (unit id), and when.
    pub pickups: Vec<(u32, f64)>,
    pub clocks: Vec<Clock>,
    pub blasts: Vec<Blast>,
    /// The tile objects' changes: the shape drawn, None as built.
    pub tiles: Vec<(f64, Tile, Option<i32>)>,
    /// The player's sounds (`sound::PlaySound`: id, priority), the guns heard firing (None: a
    /// Phalanx) and where, and what lasts in his cockpit.
    pub sounds: Vec<(f64, u8, u8)>,
    pub guns: Vec<(f64, Option<Calibre>, DVec3)>,
    pub cockpit: Vec<(f64, Cockpit)>,
    /// All heights are written on the aircraft's scale (`tacview::tacview_height`); in older
    /// recordings the ground units and drones have theirs as drawn.
    one_scale: bool,
}

impl Recording {
    /// The seconds of the day at `t`.
    pub fn seconds_of_day(&self, t: f64) -> f64 {
        let i = self.clocks.partition_point(|c| c.t <= t);
        match self.clocks.get(i.saturating_sub(1)) {
            Some(c) => c.seconds + (t - c.t) * c.rate,
            None => self.hour.unwrap_or(12.0) * 3600.0 + t,
        }
    }

    pub fn cockpit_at(&self, t: f64) -> Cockpit {
        let i = self.cockpit.partition_point(|c| c.0 <= t);
        self.cockpit.get(i.saturating_sub(1)).map_or(Cockpit::QUIET, |c| c.1)
    }

    /// A recording that does not say what was heard: the weapons and the gear from the tracks.
    fn sounds_from_tracks(&mut self) {
        use crate::sound::{BOMB_RELEASE, GEAR_MOVES, MISSILE_LAUNCH};
        /// Gun rounds of the player's leave this near him (m); a burst goes on over a gap (s)
        /// between two of them.
        const OWN_ROUND: f64 = 300.0;
        const BURST: f64 = 0.5;
        let mut rounds = Vec::new();
        for o in &self.objects {
            let (t, at) = (o.from(), o.pose(o.from()).0);
            match o.kind {
                Kind::Missile if o.parent == PLAYER => self.sounds.push((t, MISSILE_LAUNCH, 2)),
                Kind::Bomb if o.parent == PLAYER => self.sounds.push((t, BOMB_RELEASE, 2)),
                Kind::Pilot if o.id == PLAYER => {
                    let moves = o.gear.windows(2).filter(|g| g[0].1 != g[1].1);
                    self.sounds.extend(moves.map(|g| (g[1].0, GEAR_MOVES, crate::sound::DIRECT)));
                }
                Kind::Round => {
                    let calibre = match o.name.as_str() {
                        "Tank round" => Calibre::Tank,
                        "Autocannon round" => Calibre::Cannon,
                        "Flak round" => Calibre::Small,
                        _ => {
                            let own = |p: &&Object| p.id == PLAYER && p.there(t);
                            let near = |p: &Object| p.pose(t).0.distance(at) < OWN_ROUND;
                            if o.blue && self.objects.iter().find(own).is_some_and(near) {
                                rounds.push(t);
                            }
                            continue;
                        }
                    };
                    self.guns.push((t, Some(calibre), at));
                }
                _ => {}
            }
        }
        self.sounds.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.guns.sort_by(|a, b| a.0.total_cmp(&b.0));
        rounds.sort_by(f64::total_cmp);
        for burst in rounds.chunk_by(|a, b| b - a <= BURST) {
            let (first, last) = (burst[0], burst[burst.len() - 1]);
            self.cockpit.push((first, Cockpit { gun: true, ..Cockpit::QUIET }));
            self.cockpit.push((last + 0.1, Cockpit::QUIET));
        }
        // (Before the first burst too.)
        self.cockpit.insert(0, (0.0, Cockpit::QUIET));
    }
}

/// How far a file is read, and whether to give up.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub cancel: AtomicBool,
}

/// Why a file cannot be played.
#[derive(Debug)]
pub enum Error {
    Read(std::io::Error),
    /// Not an ACMI text file (a zipped one).
    Format,
    /// None of the game's theaters.
    Theater,
    /// Nothing in it.
    Empty,
    Cancelled,
}

/// Reads a recording.
pub fn read(path: &Path, progress: &Progress) -> Result<Recording, Error> {
    let file = std::fs::File::open(path).map_err(Error::Read)?;
    parse(std::io::BufReader::with_capacity(1 << 18, file), progress)
}

/// A key as written: degrees off the reference point, metres, degrees.
#[derive(Clone, Copy, Default)]
struct Raw {
    t: f64,
    lon: f64,
    lat: f64,
    alt: f64,
    roll: f32,
    pitch: f32,
    heading: f32,
}

/// An object while the file is read.
#[derive(Default)]
struct Open {
    id: u64,
    ty: String,
    name: String,
    pilot: String,
    call_sign: String,
    group: String,
    blue: bool,
    model: Option<i32>,
    unit: Option<GroundKind>,
    keys: Vec<Raw>,
    gone: Option<f64>,
    destroyed: bool,
    gear: Vec<(f64, bool)>,
    power: Vec<(f64, f32, f32)>,
    parent: u64,
}

pub fn parse(mut input: impl BufRead, progress: &Progress) -> Result<Recording, Error> {
    let mut rec = Recording::default();
    let mut objects: Vec<Open> = Vec::new();
    let mut by_id: HashMap<u64, usize> = HashMap::new();
    let (mut lon0, mut lat0) = (0.0, 0.0);
    let mut reference = String::new();
    let mut mission = String::new();
    let mut now = 0.0f64;
    let mut raw = Vec::new();
    let mut line = String::new();
    let mut first = true;
    let (mut read, mut lines) = (0u64, 0u32);
    loop {
        raw.clear();
        let n = input.read_until(b'\n', &mut raw).map_err(Error::Read)?;
        if n == 0 {
            break;
        }
        read += n as u64;
        lines = lines.wrapping_add(1);
        if lines.is_multiple_of(4096) {
            progress.done.store(read, Ordering::Relaxed);
            if progress.cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
        }
        let text = String::from_utf8_lossy(&raw);
        let mut text = text.trim_end_matches(['\n', '\r']);
        if first {
            first = false;
            text = text.trim_start_matches('\u{feff}');
            if !text.starts_with("FileType=text/acmi") {
                return Err(Error::Format);
            }
            continue;
        }
        if line.is_empty()
            && let Some(own) = text.strip_prefix(OWN)
        {
            own_line(own, now, &mut rec, &mut mission, |id| {
                by_id.get(&id).map(|&i| &mut objects[i])
            });
            continue;
        }
        if line.is_empty() && text.starts_with("//") {
            continue;
        }
        // A text over several lines: each but the last ends in a backslash.
        if let Some(part) = text.strip_suffix('\\') {
            line.push_str(part);
            line.push('\n');
            continue;
        }
        let joined;
        let text = if line.is_empty() {
            text
        } else {
            joined = std::mem::take(&mut line) + text;
            &joined
        };
        if let Some(t) = text.strip_prefix('#') {
            if let Ok(t) = t.trim().parse::<f64>()
                && t.is_finite()
            {
                now = t.max(now);
                rec.end = now;
            }
        } else if let Some(id) = text.strip_prefix('-') {
            if let Ok(id) = u64::from_str_radix(id.trim(), 16)
                && let Some(i) = by_id.remove(&id)
            {
                objects[i].gone = Some(now);
            }
        } else if let Some((id, rest)) = text.split_once(',')
            && let Ok(id) = u64::from_str_radix(id.trim(), 16)
        {
            if id == 0 {
                for (key, value) in properties(rest) {
                    match key {
                        "ReferenceLongitude" => lon0 = value.parse().unwrap_or(0.0),
                        "ReferenceLatitude" => lat0 = value.parse().unwrap_or(0.0),
                        "ReferenceTime" => reference = value,
                        "Title" => rec.title = value,
                        "Event" => {
                            if let Some(id) = value.strip_prefix("Destroyed|")
                                && let Ok(id) =
                                    u64::from_str_radix(id.split('|').next().unwrap_or(""), 16)
                                && let Some(&i) = by_id.get(&id)
                            {
                                objects[i].destroyed = true;
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            }
            let i = *by_id.entry(id).or_insert_with(|| {
                objects.push(Open { id, ..Default::default() });
                objects.len() - 1
            });
            let o = &mut objects[i];
            for (key, value) in properties(rest) {
                match key {
                    "T" => place(o, now, &value),
                    "Type" => o.ty = value,
                    "Name" => o.name = value,
                    "Pilot" => o.pilot = value,
                    "CallSign" => o.call_sign = value,
                    "Group" => o.group = value,
                    "Color" => o.blue = value == "Blue",
                    "LandingGear" => {
                        o.gear.push((now, value.parse::<f32>().is_ok_and(|v| v > 0.5)))
                    }
                    "Throttle" if id == PLAYER => {
                        o.power.push((now, share(&value), 0.0));
                    }
                    // (On the throttle's line, after it.)
                    "Afterburner" if id == PLAYER => {
                        if let Some(p) = o.power.last_mut() {
                            p.2 = share(&value);
                        }
                    }
                    "Parent" => o.parent = u64::from_str_radix(&value, 16).unwrap_or(0),
                    _ => {}
                }
            }
        }
    }
    progress.done.store(read, Ordering::Relaxed);
    let theater = crate::menu::THEATERS.iter().find(|t| {
        let (lon, lat) = crate::world::geo_origin(t.0);
        (lon - lon0).abs() < 1e-4 && (lat - lat0).abs() < 1e-4
    });
    rec.theater = theater.ok_or(Error::Theater)?.0.to_string();
    rec.mission = serde_json::from_str::<Box<Mission>>(&mission)
        .ok()
        .filter(|m| m.theater_code.eq_ignore_ascii_case(&rec.theater));
    rec.hour = local_hour(&reference, lon0);
    let (end, one_scale) = (rec.end, rec.one_scale);
    rec.objects = objects.into_iter().filter_map(|o| object(o, lat0, end, one_scale)).collect();
    if rec.cockpit.is_empty() {
        rec.sounds_from_tracks();
    }
    if rec.objects.iter().all(|o| o.kind == Kind::Unseen) || end <= 0.0 {
        return Err(Error::Empty);
    }
    Ok(rec)
}

/// A property from 0 to 1.
fn share(value: &str) -> f32 {
    value.parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 1.0)
}

/// A line of the game's own.
fn own_line<'a>(
    line: &str,
    now: f64,
    rec: &mut Recording,
    mission: &mut String,
    object: impl FnOnce(u64) -> Option<&'a mut Open>,
) {
    let Some((what, rest)) = line.split_once(' ') else { return };
    // (The mission's text is cut anywhere, spaces and all.)
    if what == "mission" {
        mission.push_str(rest);
        return;
    }
    let mut words = rest.split(' ');
    let id = |w: Option<&str>| u64::from_str_radix(w?, 16).ok();
    let int = |w: Option<&str>| w?.parse::<i32>().ok();
    match what {
        "pickup" => {
            if let Ok(id) = rest.trim().parse() {
                rec.pickups.push((id, now));
            }
        }
        "clock" => {
            let mut num = || words.next()?.parse::<f64>().ok().filter(|v| v.is_finite());
            if let (Some(seconds), Some(rate)) = (num(), num()) {
                rec.clocks.push(Clock { t: now, seconds, rate });
            }
        }
        "blast" => {
            let v: Vec<i32> = words.map_while(|w| int(Some(w))).collect();
            if let [x, y, alt, kind] = v[..] {
                rec.blasts.push(Blast { t: now, at: (x, y, alt), kind });
            }
        }
        "tile" => {
            let v: Vec<i32> = words.map_while(|w| int(Some(w))).collect();
            if let [lod, col, row, index, ref shape @ ..] = v[..]
                && let (Ok(lod), Ok(index)) = (usize::try_from(lod), u16::try_from(index))
            {
                rec.tiles.push((now, (lod, col, row, index), shape.first().copied()));
            }
        }
        "sound" => {
            let v: Vec<u8> = words.map_while(|w| w.parse().ok()).collect();
            if let [id, priority] = v[..] {
                rec.sounds.push((now, id, priority));
            }
        }
        "gun" => {
            let gun = words.next().and_then(|w| GUNS.iter().find(|g| g.0 == w));
            let v: Vec<f64> =
                words.map_while(|w| w.parse::<f64>().ok().filter(|v| v.is_finite())).collect();
            if let (Some(gun), [x, y, z]) = (gun, &v[..]) {
                rec.guns.push((now, gun.1, DVec3::new(*x, *y, *z)));
            }
        }
        "cockpit" => {
            let v: Vec<i32> = words.map_while(|w| int(Some(w))).collect();
            if let [gun, fire, seeker, engine] = v[..] {
                let seeker = usize::try_from(seeker).ok().filter(|s| *s < 3);
                let c = Cockpit { gun: gun != 0, fire: fire != 0, seeker, engine: engine != 0 };
                rec.cockpit.push((now, c));
            }
        }
        "heights" => rec.one_scale = rest == "feet",
        "model" => {
            if let Some(o) = id(words.next()).and_then(object) {
                o.model = int(words.next());
            }
        }
        "unit" => {
            if let Some(o) = id(words.next()).and_then(object) {
                let name = words.next().unwrap_or("").to_string();
                o.unit = serde_json::from_value(serde_json::Value::String(name)).ok();
            }
        }
        _ => {}
    }
}

/// The `key=value` properties of a line, their commas unescaped.
fn properties(mut rest: &str) -> impl Iterator<Item = (&str, String)> {
    std::iter::from_fn(move || {
        while !rest.is_empty() {
            let bytes = rest.as_bytes();
            let end = (0..bytes.len())
                .find(|&i| bytes[i] == b',' && (i == 0 || bytes[i - 1] != b'\\'))
                .unwrap_or(bytes.len());
            let part = &rest[..end];
            rest = rest.get(end + 1..).unwrap_or("");
            if let Some((k, v)) = part.split_once('=') {
                return Some((k, v.replace("\\,", ",")));
            }
        }
        None
    })
}

/// A `T=` value: the fields left empty as they were. (Three fields: a place; five: with the
/// flat world's; six: with roll, pitch and heading; nine: all of it.)
fn place(o: &mut Open, now: f64, value: &str) {
    let mut k = o.keys.last().copied().unwrap_or_default();
    k.t = now;
    let mut fields = [None; 9];
    let mut n = 0;
    for f in value.split('|').take(9) {
        fields[n] = f.parse::<f64>().ok().filter(|v| v.is_finite());
        n += 1;
    }
    let take = |v: &mut f64, f: Option<f64>| *v = f.unwrap_or(*v);
    take(&mut k.lon, fields[0]);
    take(&mut k.lat, fields[1]);
    take(&mut k.alt, fields[2]);
    if n >= 6 {
        let take = |v: &mut f32, f: Option<f64>| *v = f.map_or(*v, |f| f as f32);
        take(&mut k.roll, fields[3]);
        take(&mut k.pitch, fields[4]);
        take(&mut k.heading, fields[5]);
    }
    match o.keys.last_mut() {
        // Twice in a frame: the last counts.
        Some(last) if last.t == now => *last = k,
        _ => o.keys.push(k),
    }
}

/// The local solar hour (0..24) of an ISO 8601 UTC time at a longitude.
fn local_hour(reference: &str, lon: f64) -> Option<f64> {
    let time = reference.split_once('T')?.1.trim_end_matches('Z');
    let mut parts = time.split(':').map(|p| p.parse::<f64>().ok());
    let (h, m) = (parts.next()??, parts.next()??);
    let s = parts.next().flatten().unwrap_or(0.0);
    Some((h + m / 60.0 + s / 3600.0 + lon / 15.0).rem_euclid(24.0))
}

/// The height (m) something is drawn at whose altitude (m) comes from the simulation's feet
/// (`flight::view_z`: compressed high up, a foot drawn as a world unit).
fn drawn_height(alt: f64) -> f64 {
    let ft = alt / 0.3048;
    let z = if ft < 8192.0 {
        ft
    } else if ft < 16384.0 {
        8192.0 + (ft - 8192.0) / 2.0
    } else {
        12288.0 + (ft - 16384.0) / 4.0
    };
    z * WU
}

/// The altitude (ft) of something drawn at a height (m), `drawn_height` back.
fn true_feet(y: f64) -> f64 {
    let z = y / WU;
    if z < 8192.0 {
        z
    } else if z < 12288.0 {
        8192.0 + (z - 8192.0) * 2.0
    } else {
        16384.0 + (z - 12288.0) * 4.0
    }
}

fn object(o: Open, lat0: f64, end: f64, one_scale: bool) -> Option<Object> {
    if o.keys.is_empty() {
        return None;
    }
    let has = |tag: &str| o.ty.split('+').any(|t| t == tag);
    let kind = if o.id == PLAYER || PILOTS.contains(&o.id) {
        Kind::Pilot
    } else if has("Air") {
        Kind::Aircraft
    } else if has("Shell") || has("Bullet") {
        Kind::Round
    } else if has("Flare") {
        Kind::Flare
    } else if has("Decoy") {
        Kind::Chaff
    } else if has("Bomb") || has("Container") {
        Kind::Bomb
    } else if has("Weapon") {
        Kind::Missile
    } else if (has("Ground") || has("Sea")) && (o.unit.is_some() || o.id >= COUNTED) {
        Kind::Ground
    } else {
        Kind::Unseen
    };
    // The drones, the ground units and their shells are where they are drawn; what the
    // simulation has in feet is drawn higher.
    let metres = kind == Kind::Ground
        || has("Shell")
        || (kind == Kind::Aircraft && o.group.starts_with("GCS"));
    let mut keys: Vec<Key> = o
        .keys
        .iter()
        .map(|k| {
            let north = k.lat * 111_200.0;
            let east = k.lon * 111_320.0 * (lat0 + k.lat).to_radians().cos();
            let y = if metres && !one_scale { k.alt } else { drawn_height(k.alt) };
            let rot = Aircraft::from_euler(
                k.heading.to_radians(),
                k.pitch.to_radians(),
                k.roll.to_radians(),
            );
            Key { t: k.t, at: DVec3::new(east, y, -north), rot }
        })
        .collect();
    // (The player's own track is exact.)
    if matches!(kind, Kind::Aircraft | Kind::Missile | Kind::Bomb)
        || (kind == Kind::Pilot && o.id != PLAYER)
    {
        smooth(&mut keys);
        if kind == Kind::Missile {
            smooth(&mut keys);
        }
    }
    let mut out = Object {
        id: o.id,
        kind,
        name: o.name,
        pilot: o.pilot,
        call_sign: o.call_sign,
        blue: o.blue,
        model: o.model,
        unit: o.unit,
        keys,
        gone: o.gone.unwrap_or(end + 1.0),
        destroyed: o.destroyed,
        gear: o.gear,
        power: o.power,
        parent: o.parent,
        metres,
    };
    // The simulation turns a missile a step at a time: it is drawn along its path.
    if kind == Kind::Missile {
        for i in 0..out.keys.len() {
            let v = out.velocity(i);
            if v.length() > 1.0 {
                let heading = v.x.atan2(-v.z) as f32;
                let pitch = v.y.atan2(v.x.hypot(v.z)) as f32;
                out.keys[i].rot = Aircraft::from_euler(heading, pitch, 0.0);
            }
        }
    }
    Some(out)
}

/// Takes the steps of whole world units out of a track (twice a binomial mean of three keys),
/// its ends and what is beside a gap left as they are.
fn smooth(keys: &mut [Key]) {
    for _ in 0..2 {
        let mut before = None;
        for i in 1..keys.len().saturating_sub(1) {
            let (a, b, c) = (before.unwrap_or(keys[i - 1].at), keys[i].at, keys[i + 1].at);
            before = Some(b);
            let old = Key { at: a, ..keys[i - 1] };
            if steady(&old, &keys[i]) && steady(&keys[i], &keys[i + 1]) {
                keys[i].at = a * 0.25 + b * 0.5 + c * 0.25;
            }
        }
    }
}

/// The nose's direction of an attitude.
pub fn nose(rot: Quat) -> Vec3 {
    rot * Vec3::NEG_Z
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(lines: &str) -> Result<Recording, Error> {
        let (lon, lat) = crate::world::geo_origin("cuba");
        let head = format!(
            "\u{feff}FileType=text/acmi/tacview\nFileVersion=2.2\n\
             0,ReferenceTime=1990-05-01T20:35:38Z\n0,ReferenceLongitude={lon}\n\
             0,ReferenceLatitude={lat}\n0,Title=Cuba - A\\, B\n"
        );
        parse((head + lines).as_bytes(), &Progress::default())
    }

    #[test]
    fn objects_come_and_go() {
        let r = text(
            "#0\n100,T=1|1|304.8|0|0|90,Type=Air+FixedWing,Name=F-16C,Pilot=A\\, B,Color=Blue\n\
             // a comment\n\
             8003,T=1|1|0,Type=Ground+Static+AntiAircraft,Name=SA-2\n\
             #1\n100,T=1.001||310,LandingGear=1\n2000,T=1|1|0|0|0|0,Type=Weapon+Missile,Name=SA-2\n\
             #2\n100,T=1.002|||||\n2000,T=1|1.001|0|0|0|0\n\
             #3\n0,Event=Destroyed|100|\n-100\n-2000\n#4\n100,T=2|2|0,Name=again\n",
        )
        .unwrap();
        assert_eq!(r.theater, "cuba");
        assert_eq!(r.title, "Cuba - A, B");
        assert_eq!(r.end, 4.0);
        let me = &r.objects[0];
        assert_eq!((me.kind, me.name.as_str(), me.pilot.as_str()), (Kind::Pilot, "F-16C", "A, B"));
        assert_eq!((me.keys.len(), me.gone, me.destroyed, me.blue), (3, 3.0, true, true));
        // Fields left out stay as they were.
        assert!((me.keys[1].at.y - 310.0 / 0.3048 * WU).abs() < 1e-6);
        assert_eq!(me.keys[2].at.y, me.keys[1].at.y);
        assert!((nose(me.keys[2].rot) - Vec3::X).length() < 1e-5);
        assert_eq!((me.gear_down(0.5), me.gear_down(1.5)), (Some(true), Some(true)));
        assert!(me.there(2.9) && !me.there(3.0));
        // The theater's own site is not drawn; the missile flies north (its meridian leans).
        assert_eq!(r.objects[1].kind, Kind::Unseen);
        let m = &r.objects[2];
        assert_eq!(m.kind, Kind::Missile);
        assert!((nose(m.pose(1.5).1) - Vec3::NEG_Z).length() < 1e-2);
        // Back under the same number it is another one.
        assert_eq!(r.objects[3].name, "again");
        // The local time of 20:35 UTC at Havana.
        assert!((r.hour.unwrap() - 15.0).abs() < 0.01, "{:?}", r.hour);
    }

    #[test]
    fn own_lines_say_more() {
        let r = text(
            "#0\n100000,T=1|1|0|0|0|90,Type=Ground+Heavy+Armor+Vehicle+Tank,Name=T-55\n\
             //SM89 unit 100000 T55\n1004,T=1|1|0|0|0|0,Type=Air+FixedWing,Name=MiG\n\
             //SM89 model 1004 21\n//SM89 clock 3600.0 2.0\n//SM89 tile 1 2 -3 4 261\n\
             #10\n//SM89 pickup 2\n//SM89 blast 5 6 0 -100\n//SM89 tile 1 2 -3 4\n#20\n",
        )
        .unwrap();
        assert_eq!((r.objects[0].kind, r.objects[0].unit), (Kind::Ground, Some(GroundKind::T55)));
        assert_eq!(r.objects[1].model, Some(21));
        assert_eq!(r.seconds_of_day(10.0), 3620.0);
        assert_eq!(r.pickups, [(2, 10.0)]);
        assert_eq!(r.blasts, [Blast { t: 10.0, at: (5, 6, 0), kind: -100 }]);
        assert_eq!(r.tiles, [(0.0, (1, 2, -3, 4), Some(261)), (10.0, (1, 2, -3, 4), None)]);
    }

    /// A tank on a hill is as high as it was, in a new recording and in an old one.
    #[test]
    fn ground_heights_old_and_new() {
        let tank = |own: &str, alt: f64| {
            let r = text(&format!(
                "#0\n{own}100000,T=1|1|{alt}|0|0|90,Type=Ground+Heavy+Armor+Vehicle+Tank,Name=T-55\n\
                 //SM89 unit 100000 T55\n#5\n"
            ))
            .unwrap();
            r.objects[0].keys[0].at.y
        };
        let new = tank("//SM89 heights feet\n", crate::tacview::tacview_height(120.0));
        assert!((new - 120.0).abs() < 1e-6, "{new}");
        assert_eq!(tank("", 120.0), 120.0);
    }

    /// What was heard reads back as it was written.
    #[test]
    fn sound_lines_round_trip() {
        let siren = Cockpit { gun: false, fire: true, seeker: Some(2), engine: false };
        let at = DVec3::new(1.5, 2.0, -300.0);
        let lines = "#0\n100,T=1|1|900|0|0|0,Type=Air+FixedWing,Name=F-16C\n\
             100,Throttle=0.50,Afterburner=0.00\n#1\n100,Throttle=1.00,Afterburner=0.75\n"
            .to_string()
            + &cockpit_line(siren)
            + &sound_line(103, 1)
            + &gun_line(Some(Calibre::Tank), at)
            + &gun_line(None, at)
            + "#2\n";
        let r = text(&lines).unwrap();
        assert_eq!(r.sounds, [(1.0, 103, 1)]);
        assert_eq!(r.guns, [(1.0, Some(Calibre::Tank), at), (1.0, None, at)]);
        assert_eq!(r.cockpit_at(1.5), siren);
        assert_eq!((r.objects[0].power(0.5), r.objects[0].power(1.5)), ((0.5, 0.0), (1.0, 0.75)));
    }

    /// A recording from before the sounds were in it: the weapons from the tracks.
    #[test]
    fn older_recordings_have_their_weapons_heard() {
        use crate::sound::{GEAR_MOVES, MISSILE_LAUNCH};
        let round = "Type=Weapon+Projectile+Bullet,Name=Gun round,Color=Blue";
        let r = text(&format!(
            "#0\n100,T=1|1|900|0|0|0,Type=Air+FixedWing,Name=F-16C,Color=Blue,LandingGear=1\n\
             #2\n100,LandingGear=0\n\
             #5\n2000,T=1|1|900|0|0|0,Type=Weapon+Missile,Name=AIM-9,Parent=100\n\
             2001,T=2|2|0|0|0|0,Type=Weapon+Missile,Name=SA-2,Parent=8003\n\
             #8\n100001,T=1|1|900,{round}\n#8.2\n100002,T=1|1|900,{round}\n\
             100003,T=2|2|0,Type=Weapon+Projectile+Shell,Name=Tank round\n#20\n",
        ))
        .unwrap();
        assert_eq!(r.sounds, [(2.0, GEAR_MOVES, crate::sound::DIRECT), (5.0, MISSILE_LAUNCH, 2)]);
        let gun = |t: f64| r.cockpit_at(t).gun;
        assert_eq!([gun(7.9), gun(8.1), gun(8.25), gun(8.5)], [false, true, true, false]);
        assert_eq!((r.guns.len(), r.guns[0].1), (1, Some(Calibre::Tank)));
    }

    #[test]
    fn what_is_no_recording_is_refused() {
        let p = Progress::default();
        assert!(matches!(parse(&b"PK\x03\x04"[..], &p), Err(Error::Format)));
        let other = "FileType=text/acmi/tacview\n0,ReferenceLongitude=1\n#1\n";
        assert!(matches!(parse(other.as_bytes(), &p), Err(Error::Theater)));
        assert!(matches!(text("#0\n#5\n"), Err(Error::Empty)));
        let p = Progress { cancel: true.into(), ..Default::default() };
        let long = "FileType=text/acmi/tacview\n".to_string() + &"#1\n".repeat(5000);
        assert!(matches!(parse(long.as_bytes(), &p), Err(Error::Cancelled)));
    }

    /// Steady flight in whole world units, five times a second, is drawn steadily.
    #[test]
    fn tracks_are_smooth() {
        let key = |i: usize| {
            let x = (i as f64 * 0.2 * 211.3 / WU).round() * WU;
            Key { t: i as f64 * 0.2, at: DVec3::new(x, 0.0, 0.0), rot: Quat::IDENTITY }
        };
        let mut keys: Vec<Key> = (0..50).map(key).collect();
        smooth(&mut keys);
        let o = Object {
            id: 1,
            kind: Kind::Aircraft,
            name: String::new(),
            pilot: String::new(),
            call_sign: String::new(),
            blue: false,
            model: None,
            unit: None,
            keys,
            gone: 10.0,
            destroyed: false,
            metres: false,
            gear: vec![],
            power: vec![],
            parent: 0,
        };
        for i in 100..800 {
            let t = i as f64 * 0.01;
            assert!((o.pose(t).0.x - t * 211.3).abs() < 0.35, "{t}");
        }
        // Parked, then moving off: it stands until just before.
        let mut parked = o.clone();
        parked.keys = vec![key(0), Key { t: 100.0, ..key(1) }];
        parked.gone = 200.0;
        assert_eq!(parked.pose(99.0).0, parked.keys[0].at);
        assert_eq!(parked.pose(100.0).0, parked.keys[1].at);
    }
}
