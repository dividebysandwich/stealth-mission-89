//! The eras each theater can be flown in (`assets/mission/eras.ron`). A theater is built for
//! one era, its native one: flown in that era (or in [`Era::Native`]) it stays as built. Each
//! other era it offers changes its date, the types of its flights (one for one, same tasks),
//! its SAM sites' radars, the aircraft of the mission templates, and gives the campaign's AI
//! the era's aircraft and air defences ([`Roster`]).

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use stealth_formats::{ALL_THEATERS, Era, Years};

use crate::tables::MissionTables;
use crate::world::{MissionWorld, TheaterData};

#[derive(Deserialize)]
struct File {
    theaters: BTreeMap<String, TheaterEras>,
}

#[derive(Deserialize)]
struct TheaterEras {
    native: Era,
    #[serde(default)]
    eras: BTreeMap<Era, EraDef>,
}

#[derive(Deserialize)]
struct EraDef {
    date: (u8, u8, u16),
    /// (aircraft, missile) of each flight unit, in the world's order.
    flights: Vec<(String, String)>,
    /// A radar type as built -> the types its sites have in this era (in turn, "none": no
    /// site).
    #[serde(default)]
    sams: BTreeMap<String, Vec<String>>,
    /// An aircraft of the mission templates -> the era's.
    #[serde(default)]
    swap: BTreeMap<String, String>,
    /// The aircraft of a fighter patrol (as the theater's `patrol_fighter`).
    #[serde(default)]
    patrol_fighter: Option<String>,
    roster: RosterDef,
}

#[derive(Deserialize)]
struct SideDef {
    fighter: Vec<String>,
    strike: Vec<String>,
    recon: Vec<String>,
    helicopter: Vec<String>,
    cargo: Vec<String>,
    #[serde(default)]
    awacs: Vec<String>,
    radar_missile: String,
    ir_missile: String,
    /// The MANPADS teams' missile (none: the classic SA-14 and Stinger).
    #[serde(default)]
    manpads: Option<String>,
    air_defence: Vec<String>,
    /// The garrisons' and convoys' (tank, infantry fighting vehicle) ([`GARRISON`] names;
    /// none: the classic ones).
    #[serde(default)]
    garrison: Option<(String, String)>,
}

#[derive(Deserialize)]
struct RosterDef {
    red: SideDef,
    blue: SideDef,
    #[serde(default = "yes")]
    ciws: bool,
}

fn yes() -> bool {
    true
}

/// Ground air defence units a roster may name (`stealth_sim::GroundKind` by these names, the
/// SAM batteries by their system).
pub const AIR_DEFENCE: [(&str, Years); 13] = [
    ("Zsu", Years::since(1965)),
    ("Zsu572", Years::since(1957)),
    ("S60", Years::since(1950)),
    ("Manpads", Years::since(1968)),
    ("Gepard", Years::since(1976)),
    ("Patriot", Years::since(1984)),
    ("Nasams", Years::since(1998)),
    ("Ks19", Years::since(1949)),
    ("M163", Years::between(1969, 2000)),
    ("Hawk", Years::between(1960, 2010)),
    ("Chaparral", Years::between(1969, 1998)),
    ("Sa9", Years::since(1968)),
    ("Sa13", Years::since(1976)),
];

/// Armour a roster's garrisons may have (`stealth_sim::GroundKind` by these names): whether it
/// is a tank (else an infantry fighting vehicle or carrier), its years.
pub const GARRISON: [(&str, bool, Years); 9] = [
    ("T90", true, Years::since(1992)),
    ("T72", true, Years::since(1973)),
    ("T55", true, Years::since(1958)),
    ("Leopard2", true, Years::since(1979)),
    ("M48", true, Years::between(1953, 1997)),
    ("Bmp2", false, Years::since(1980)),
    ("Btr60", false, Years::since(1961)),
    ("Bradley", false, Years::since(1981)),
    ("M113", false, Years::since(1960)),
];

/// What one side flies and fields in an era (aircraft and missile types: unit table indices).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SideRoster {
    pub fighter: Vec<i16>,
    pub strike: Vec<i16>,
    pub recon: Vec<i16>,
    pub helicopter: Vec<i16>,
    pub cargo: Vec<i16>,
    /// None: the side has no airborne early warning.
    pub awacs: Vec<i16>,
    /// The fighters' radar-guided and infrared air-to-air missiles.
    pub radar_missile: i16,
    pub ir_missile: i16,
    /// The MANPADS teams' missile (none: the classic one).
    #[serde(default)]
    pub manpads: Option<i16>,
    /// Its ground air defence ([`AIR_DEFENCE`] names).
    pub air_defence: Vec<String>,
    /// Its garrisons' and convoys' tank and infantry fighting vehicle ([`GARRISON`] names;
    /// none: the classic ones).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub garrison: Option<(String, String)>,
}

impl SideRoster {
    /// It fields air defence unit `name` ([`AIR_DEFENCE`]).
    pub fn fields(&self, name: &str) -> bool {
        self.air_defence.iter().any(|n| n == name)
    }
}

/// Both sides' aircraft and air defences in an era.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Roster {
    pub era: Era,
    pub red: SideRoster,
    pub blue: SideRoster,
    /// The carriers' and escorts' Phalanx mounts are there.
    pub ciws: bool,
}

impl Roster {
    pub fn side(&self, blue: bool) -> &SideRoster {
        if blue { &self.blue } else { &self.red }
    }
}

/// A theater in one of its other eras.
#[derive(Debug, Clone)]
pub struct EraVariant {
    pub era: Era,
    pub date: (u8, u8, u16),
    /// The theater's world with the era's flights and SAM sites.
    pub world: MissionWorld,
    pub patrol_fighter: Option<String>,
    /// Aircraft of the mission templates and their stand-ins (aircraft types).
    pub swap: Vec<(i16, i16)>,
    pub roster: Roster,
}

impl EraVariant {
    /// The stand-in of aircraft type `plane` in this era (itself without one).
    pub fn plane(&self, plane: i16) -> i16 {
        self.swap.iter().find(|s| s.0 == plane).map_or(plane, |s| s.1)
    }
}

/// The eras of the theaters (indexed as [`ALL_THEATERS`]): each one's native era and variants.
pub(crate) fn read(
    text: &str,
    x: &MissionTables,
    theaters: &[TheaterData],
) -> Result<Vec<(Era, Vec<EraVariant>)>> {
    let file: File = ron::from_str(text).context("eras.ron")?;
    for code in file.theaters.keys() {
        ensure!(
            ALL_THEATERS.iter().any(|t| t.eq_ignore_ascii_case(code)),
            "eras.ron: unknown theater `{code}`"
        );
    }
    ALL_THEATERS
        .iter()
        .zip(theaters)
        .map(|(code, th)| {
            let Some(t) = file.theaters.get(&code.to_ascii_lowercase()) else {
                return Ok((Era::Native, Vec::new()));
            };
            ensure!(!t.native.is_native(), "eras.ron `{code}`: its native era is a period");
            let variants = t
                .eras
                .iter()
                .filter(|(era, _)| **era != t.native && !era.is_native())
                .map(|(&era, d)| {
                    variant(era, d, x, &th.world)
                        .with_context(|| format!("eras.ron `{code}` {era:?}"))
                })
                .collect::<Result<_>>()?;
            Ok((t.native, variants))
        })
        .collect()
}

fn find(ids: impl Iterator<Item = impl AsRef<str>>, id: &str, what: &str) -> Result<i16> {
    let mut ids = ids;
    ids.position(|i| i.as_ref() == id)
        .map(|i| i as i16)
        .ok_or_else(|| anyhow!("unknown {what} `{id}`"))
}

fn variant(era: Era, d: &EraDef, x: &MissionTables, native: &MissionWorld) -> Result<EraVariant> {
    let plane = |id: &str| find(x.planes.iter().map(|p| &p.id), id, "aircraft");
    let missile = |id: &str| find(x.missiles.iter().map(|m| &m.0), id, "missile");
    let radar = |id: &str| find(x.radars.iter(), id, "radar");
    let mut world = native.clone();
    ensure!(
        d.flights.len() == world.flights.len(),
        "{} flights for the theater's {}",
        d.flights.len(),
        world.flights.len()
    );
    for (f, (a, m)) in world.flights.iter_mut().zip(&d.flights) {
        f.plane_type = plane(a)?;
        f.reserved[0] = missile(m)?;
    }
    let mut sams = BTreeMap::new();
    for (from, to) in &d.sams {
        ensure!(!to.is_empty(), "radar `{from}` without a stand-in");
        let to = to.iter().map(|r| radar(r)).collect::<Result<Vec<_>>>()?;
        sams.insert(radar(from)?, to);
    }
    let mut turn: BTreeMap<i16, usize> = BTreeMap::new();
    for o in &mut world.objects {
        if let Some(to) = sams.get(&o.unit_type) {
            let k = turn.entry(o.unit_type).or_default();
            o.unit_type = to[*k % to.len()];
            *k += 1;
        }
    }
    let swap = d.swap.iter().map(|(a, b)| Ok((plane(a)?, plane(b)?))).collect::<Result<_>>()?;
    if let Some(p) = &d.patrol_fighter {
        plane(p)?;
    }
    let side = |s: &SideDef| -> Result<SideRoster> {
        let planes = |v: &[String]| v.iter().map(|a| plane(a)).collect::<Result<Vec<_>>>();
        for a in &s.air_defence {
            ensure!(AIR_DEFENCE.iter().any(|d| d.0 == a), "unknown air defence `{a}`");
        }
        if let Some((tank, ifv)) = &s.garrison {
            for (name, is_tank) in [(tank, true), (ifv, false)] {
                let Some(g) = GARRISON.iter().find(|g| g.0 == name) else {
                    return Err(anyhow!("unknown garrison armour `{name}`"));
                };
                ensure!(g.1 == is_tank, "`{name}` is no {}", if is_tank { "tank" } else { "IFV" });
            }
        }
        let r = SideRoster {
            fighter: planes(&s.fighter)?,
            strike: planes(&s.strike)?,
            recon: planes(&s.recon)?,
            helicopter: planes(&s.helicopter)?,
            cargo: planes(&s.cargo)?,
            awacs: planes(&s.awacs)?,
            radar_missile: missile(&s.radar_missile)?,
            ir_missile: missile(&s.ir_missile)?,
            manpads: s.manpads.as_deref().map(missile).transpose()?,
            air_defence: s.air_defence.clone(),
            garrison: s.garrison.clone(),
        };
        for (what, v) in [
            ("fighter", &r.fighter),
            ("strike", &r.strike),
            ("recon", &r.recon),
            ("helicopter", &r.helicopter),
            ("cargo", &r.cargo),
        ] {
            ensure!(!v.is_empty(), "no {what} aircraft");
        }
        Ok(r)
    };
    let roster =
        Roster { era, red: side(&d.roster.red)?, blue: side(&d.roster.blue)?, ciws: d.roster.ciws };
    Ok(EraVariant {
        era,
        date: d.date,
        world,
        patrol_fighter: d.patrol_fighter.clone(),
        swap,
        roster,
    })
}

/// Every unit an era variant uses, with what it is: (kind, id, years). For checking that an
/// era only fields its own time's units.
pub fn units_of(v: &EraVariant, x: &MissionTables) -> Vec<(&'static str, String, Years)> {
    let plane = |t: i16| {
        x.planes.get(t as usize).map_or((String::new(), Years::ANY), |p| (p.id.clone(), p.years))
    };
    let missile =
        |t: i16| x.missiles.get(t as usize).cloned().unwrap_or((String::new(), Years::ANY));
    let mut out = Vec::new();
    for f in &v.world.flights {
        let (id, y) = plane(f.plane_type);
        out.push(("aircraft", id, y));
        let (id, y) = missile(f.reserved[0]);
        out.push(("missile", id, y));
    }
    let n = (v.world.ground_unit_count as usize).min(v.world.objects.len());
    for o in &v.world.objects[..n] {
        if o.unit_type > 0 {
            let id = x.radars.get(o.unit_type as usize).cloned().unwrap_or_default();
            let year = x.radar_years.get(o.unit_type as usize).copied().unwrap_or(0);
            out.push(("radar", id, Years::since(year)));
        }
    }
    for &(_, b) in &v.swap {
        let (id, y) = plane(b);
        out.push(("aircraft", id, y));
    }
    if let Some(p) = &v.patrol_fighter {
        let y = x.planes.iter().find(|q| &q.id == p).map_or(Years::ANY, |q| q.years);
        out.push(("aircraft", p.clone(), y));
    }
    for s in [&v.roster.red, &v.roster.blue] {
        for &t in s
            .fighter
            .iter()
            .chain(&s.strike)
            .chain(&s.recon)
            .chain(&s.helicopter)
            .chain(&s.cargo)
            .chain(&s.awacs)
        {
            let (id, y) = plane(t);
            out.push(("aircraft", id, y));
        }
        for t in [s.radar_missile, s.ir_missile].into_iter().chain(s.manpads) {
            let (id, y) = missile(t);
            out.push(("missile", id, y));
        }
        for a in &s.air_defence {
            let y = AIR_DEFENCE.iter().find(|d| d.0 == a).map_or(Years::ANY, |d| d.1);
            out.push(("air defence", a.clone(), y));
        }
        for a in s.garrison.iter().flat_map(|(t, i)| [t, i]) {
            let y = GARRISON.iter().find(|g| g.0 == a).map_or(Years::ANY, |g| g.2);
            out.push(("armour", a.clone(), y));
        }
    }
    out
}

/// The SAM ladder steps (`MissionTables::threat_steps`) capped at an era: a site is not
/// upgraded to a radar newer than the era.
pub fn capped_steps(x: &MissionTables, era: Era) -> Vec<(i16, i16)> {
    x.threat_steps
        .iter()
        .enumerate()
        .map(|(i, &(up, down))| {
            let year = |t: i16| x.radar_years.get(t as usize).copied().unwrap_or(0);
            let up = if era.allows(Years::since(year(up))) { up } else { i as i16 };
            (up, down)
        })
        .collect()
}
