//! Custom missions: a mission the player builds in the mission editor instead of the random
//! generator's. The theater, its date and time, which side each airfield belongs to, the
//! friendly and enemy aircraft and ground units with their routes, the unit the player flies
//! and the targets, saved as JSON ([`CustomMission`]).
//!
//! [`to_mission`] turns one into a [`Mission`]: a generated mission of the theater for its
//! briefing scaffolding and weather, with the theater's stock world (no generated targets,
//! no enemy fighters, by default no air defences), the airfields' sides, the player's start
//! and route, and the units in [`Mission::custom`] for the simulation to spawn and fly.

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use stealth_formats::{ALL_THEATERS, Era};

use crate::text::translated;
use crate::world::{MissionWorld, TheaterData, WorldObject, flags as F};
use crate::{
    Amount, Base, GameData, MapPoint, Mission, MissionKind, MissionSettings, OrdersLine, Seed, Sky,
    Target, WindLevel,
};

/// The file format's version ([`CustomMission::format`]).
/// 2: the SEAD task. 3: targets to defend.
pub const FORMAT: u32 = 3;
/// A target's `mission_type` in a custom mission: only the simulation's custom mission
/// evaluator marks it done ([`CustomSetup`]).
pub const CUSTOM_TARGET: i16 = 12;
/// Map units a kilometre.
pub const MAP_PER_KM: f64 = 64.0;
/// The most aircraft a unit of the editor stands for, and vehicles in a ground unit's column.
pub const MAX_COUNT: u8 = 4;
pub const MAX_VEHICLES: u8 = 8;
/// The most units in a mission, and waypoints in a route.
pub const MAX_UNITS: usize = 200;
pub const MAX_WAYPOINTS: usize = 32;

/// `GroundKind`'s name of a placed forward arming and refuelling point: a ground unit that is a
/// base of its side's helicopters.
pub const FARP: &str = "Farp";
/// A friendly soldier waiting for pickup: as a target, one to bring aboard.
pub const RESCUE: &str = "Rescue";

/// How a soldier waiting for pickup is animated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WaitingSoldier {
    #[default]
    #[serde(rename = "waiting-soldier-1")]
    Lookout,
    #[serde(rename = "waiting-soldier-2")]
    Kneeling,
    #[serde(rename = "waiting-soldier-3")]
    Waving,
}

impl WaitingSoldier {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// A base ([`Start`], [`Action::Land`]) from here on is a placed one: this + its unit's id. Below
/// it is an object of the theater's world.
pub const PLACED_BASE: i16 = 0x4000;
/// What the placed ones are called, in the order they were placed.
const FARP_NAMES: [&str; 26] = [
    "Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliett",
    "Kilo", "Lima", "Mike", "November", "Oscar", "Papa", "Quebec", "Romeo", "Sierra", "Tango",
    "Uniform", "Victor", "Whiskey", "X-ray", "Yankee", "Zulu",
];

/// A side of the war.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Side {
    #[default]
    Blue,
    Red,
}

impl Side {
    pub fn blue(self) -> bool {
        self == Side::Blue
    }

    pub fn other(self) -> Side {
        match self {
            Side::Blue => Side::Red,
            Side::Red => Side::Blue,
        }
    }
}

/// Who an airfield (or carrier, or forward arming and refuelling point) belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Owner {
    #[default]
    Blue,
    Red,
    Neutral,
}

impl Owner {
    pub fn side(self) -> Option<Side> {
        match self {
            Owner::Blue => Some(Side::Blue),
            Owner::Red => Some(Side::Red),
            Owner::Neutral => None,
        }
    }

    /// A world object's owner by its flags.
    pub fn of_flags(flags: i16) -> Owner {
        if flags & F::NEUTRAL != 0 {
            Owner::Neutral
        } else if flags & F::FRIENDLY != 0 {
            Owner::Blue
        } else {
            Owner::Red
        }
    }
}

/// An airfield's side, as the editor set it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseSide {
    /// Object index in the theater's world.
    pub object: i16,
    /// Its name when the mission was made (a theater rebuilt since may have moved it).
    #[serde(default)]
    pub name: String,
    pub owner: Owner,
}

/// One of the theater's SAM sites switched on, of a radar type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SamSite {
    /// Object index in the theater's world.
    pub object: i16,
    /// Radar id (`assets/sim/units.ron` `radars`).
    pub radar: String,
}

/// What a target of the player is: a unit of the mission, or an object of the theater (a
/// SAM site, an airfield, a bridge...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetRef {
    Unit(u32),
    Object(i16),
}

/// A target ([`CustomMission::primary`], [`CustomMission::secondary`]) to be kept alive instead of
/// destroyed: for `minutes` (from when it is there), or until everything that comes to attack it
/// is shot down, destroyed or gone home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Defend {
    pub target: TargetRef,
    pub minutes: u16,
}

/// How long a target is defended unless its author says otherwise (minutes), and at most.
pub const DEFEND_MIN: u16 = 10;
pub const DEFEND_MAX: u16 = 240;

/// What a unit does at a waypoint of its route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Action {
    /// Flies (drives) on to the next waypoint.
    #[default]
    Continue,
    /// Attacks a target (a ground unit, an aircraft, a theater object), then flies on.
    Attack(TargetRef),
    /// Combat air patrol round the waypoint for `minutes`: engages the enemy's aircraft within
    /// `radius_km`, then flies on.
    Cap { minutes: u16, radius_km: u16 },
    /// Armed reconnaissance round the waypoint for `minutes`: attacks the enemy's ground units
    /// it finds within `radius_km`, then flies on.
    ArmedRecon { minutes: u16, radius_km: u16 },
    /// Suppression of the air defences round the waypoint for `minutes`: fires anti-radiation
    /// missiles at the enemy's radars within `radius_km`, then flies on.
    Sead { minutes: u16, radius_km: u16 },
    /// Orbits the waypoint (a ground unit: halts there) for `minutes`.
    Hold { minutes: u16 },
    /// Lands at a base (object index) and stays there.
    Land { base: i16 },
}

impl Action {
    /// The kinds of action, in the editor's order.
    pub const KINDS: [&'static str; 7] =
        ["continue", "attack", "cap", "armed_recon", "sead", "hold", "land"];

    /// Its kind's name ([`Self::KINDS`]).
    pub fn kind(&self) -> &'static str {
        match self {
            Action::Continue => "continue",
            Action::Attack(_) => "attack",
            Action::Cap { .. } => "cap",
            Action::ArmedRecon { .. } => "armed_recon",
            Action::Sead { .. } => "sead",
            Action::Hold { .. } => "hold",
            Action::Land { .. } => "land",
        }
    }

    /// Minutes it lasts (the timed ones).
    pub fn minutes(&self) -> Option<u16> {
        match *self {
            Action::Cap { minutes, .. }
            | Action::ArmedRecon { minutes, .. }
            | Action::Sead { minutes, .. }
            | Action::Hold { minutes } => Some(minutes),
            _ => None,
        }
    }

    /// Kilometres round the waypoint it looks for something to do (CAP, armed recon, SEAD).
    pub fn radius_km(&self) -> Option<u16> {
        match *self {
            Action::Cap { radius_km, .. }
            | Action::ArmedRecon { radius_km, .. }
            | Action::Sead { radius_km, .. } => Some(radius_km),
            _ => None,
        }
    }

    /// Only an aircraft does it (a ground unit drives on, or halts).
    pub fn air_only(&self) -> bool {
        !matches!(self, Action::Continue | Action::Hold { .. })
    }
}

/// A point of a unit's route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waypoint {
    /// Map units (x east, y south).
    pub x: i32,
    pub y: i32,
    /// Altitude (feet) an aircraft flies to it at; none: its own choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_ft: Option<u32>,
    #[serde(default)]
    pub action: Action,
}

impl Waypoint {
    pub fn at(x: i32, y: i32) -> Self {
        Waypoint { x, y, alt_ft: None, action: Action::Continue }
    }
}

/// How an aircraft starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start {
    /// In the air where it is placed.
    Airborne { alt_ft: u32, kts: u16 },
    /// On the runway of an airfield (or the pad of a forward arming and refuelling point).
    Ground { base: i16 },
    /// On a carrier's deck.
    Carrier { base: i16 },
}

impl Default for Start {
    fn default() -> Self {
        Start::Airborne { alt_ft: 15000, kts: 420 }
    }
}

impl Start {
    /// The base it starts at.
    pub fn base(&self) -> Option<i16> {
        match *self {
            Start::Ground { base } | Start::Carrier { base } => Some(base),
            Start::Airborne { .. } => None,
        }
    }
}

/// What a unit is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitKind {
    /// AI aircraft of a type (`assets/sim/units.ron` `aircraft` id), `count` of them.
    Aircraft { ty: String, count: u8 },
    /// The aircraft the player flies (the game's aircraft name, `--aircraft`), with AI wingmen.
    Player { aircraft: String, wingmen: u8 },
    /// Ground vehicles or a building: the simulation's ground unit kind (`GroundKind`'s
    /// name), `count` of them in a column.
    Ground { kind: String, count: u8 },
}

impl UnitKind {
    pub fn is_air(&self) -> bool {
        !matches!(self, UnitKind::Ground { .. })
    }

    pub fn is_player(&self) -> bool {
        matches!(self, UnitKind::Player { .. })
    }
}

/// A unit placed in the editor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    /// Unique in its mission (targets and attacks refer to it).
    pub id: u32,
    pub side: Side,
    /// Map units (x east, y south). An aircraft starting at a base: the base's position.
    pub x: i32,
    pub y: i32,
    /// Degrees clockwise from north.
    #[serde(default)]
    pub heading: u16,
    pub kind: UnitKind,
    /// An aircraft's start.
    #[serde(default)]
    pub start: Start,
    /// Minutes after the mission's start it appears (takes off, sets off).
    #[serde(default)]
    pub delay_min: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub route: Vec<Waypoint>,
    /// Flies (drives) its route again and again (not the player's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub looped: bool,
    /// A waiting soldier's animation.
    #[serde(default, skip_serializing_if = "WaitingSoldier::is_default")]
    pub pose: WaitingSoldier,
}

impl Unit {
    /// It is a forward arming and refuelling point.
    pub fn is_soldier(&self) -> bool {
        matches!(&self.kind, UnitKind::Ground { kind, .. } if kind == RESCUE)
    }

    pub fn is_farp(&self) -> bool {
        matches!(&self.kind, UnitKind::Ground { kind, .. } if kind == FARP)
    }

    /// The base it is to the units that start and land there.
    pub fn as_base(&self) -> Option<i16> {
        self.is_farp().then(|| PLACED_BASE.saturating_add(self.id.min(0x3FFF) as i16))
    }
}

/// A base of a mission: the theater's, or a placed forward arming and refuelling point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseAt {
    pub x: i32,
    pub y: i32,
    pub owner: Owner,
    /// Object flags (`world::flags`).
    pub flags: i16,
}

/// A mission made in the editor (the saved and exported file).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMission {
    pub format: u32,
    pub name: String,
    /// The briefing's text, as the author wrote it.
    #[serde(default)]
    pub briefing: String,
    /// Theater code ([`ALL_THEATERS`]).
    pub theater: String,
    #[serde(default)]
    pub era: Era,
    /// Year, month, day.
    pub date: (u16, u8, u8),
    /// Hour and minute of the start.
    pub time: (u8, u8),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weather: Option<Sky>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_cover: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<WindLevel>,
    /// The theater's own SAM sites and the guns round the enemy's places, each site on the
    /// side of the airfield nearest it.
    #[serde(default)]
    pub theater_defences: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bases: Vec<BaseSide>,
    /// The theater's SAM sites switched on (enemy sites), beyond the theater defences.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sam_sites: Vec<SamSite>,
    #[serde(default)]
    pub units: Vec<Unit>,
    /// Everything of a target must be destroyed (or defended: `defend`).
    #[serde(default)]
    pub primary: Vec<TargetRef>,
    #[serde(default)]
    pub secondary: Vec<TargetRef>,
    /// The targets among them to defend.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defend: Vec<Defend>,
}

/// What is wrong with a mission (it cannot be flown).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Issue {
    /// No unit is the player's.
    NoPlayer,
    /// More than one is.
    TwoPlayers,
    /// There is no primary target.
    NoPrimary,
    /// A target or an attack refers to something gone (unit id, or object index).
    MissingTarget(TargetRef),
    /// A unit starts at a base that is no base of the theater (unit id).
    NoBase(u32),
    /// A unit starts at a base of the other side (unit id).
    EnemyBase(u32),
    /// The player's route loops.
    PlayerLoop,
    /// A soldier (unit id) is not one man of the player's side, waiting from the start, to be
    /// picked up.
    SoldierSettings(u32),
    /// The player's aircraft cannot pick a soldier up. Found by the game, which knows the
    /// aircraft: [`CustomMission::validate`] does not.
    SoldierNoHelicopter,
    /// Unknown theater code.
    Theater,
}

impl CustomMission {
    /// A new, empty mission on a theater (its era's date, 08:00).
    pub fn new(data: &GameData, theater: usize, era: Era) -> Self {
        let th = &data.theaters[theater.min(data.theaters.len() - 1)];
        let (m, d, y) = th.date_for(era);
        CustomMission {
            format: FORMAT,
            name: String::new(),
            briefing: String::new(),
            theater: ALL_THEATERS[theater.min(ALL_THEATERS.len() - 1)].to_string(),
            era,
            date: (y, m, d),
            time: (8, 0),
            weather: Some(Sky::Clear),
            cloud_cover: None,
            wind: None,
            theater_defences: false,
            bases: Vec::new(),
            sam_sites: Vec::new(),
            units: Vec::new(),
            primary: Vec::new(),
            secondary: Vec::new(),
            defend: Vec::new(),
        }
    }

    /// Read a saved or exported mission (newer formats refused).
    pub fn from_json(text: &str) -> Result<Self> {
        let mut m: CustomMission = serde_json::from_str(text).context("custom mission JSON")?;
        if m.format > FORMAT {
            bail!("custom mission format {} is newer than this game's ({FORMAT})", m.format);
        }
        if theater_index(&m.theater).is_none() {
            bail!("unknown theater {:?}", m.theater);
        }
        // (Saved again it is this game's.)
        m.format = FORMAT;
        Ok(m)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Index of its theater in [`ALL_THEATERS`].
    pub fn theater_index(&self) -> Option<usize> {
        theater_index(&self.theater)
    }

    pub fn unit(&self, id: u32) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id)
    }

    pub fn unit_mut(&mut self, id: u32) -> Option<&mut Unit> {
        self.units.iter_mut().find(|u| u.id == id)
    }

    /// The player's unit.
    pub fn player(&self) -> Option<&Unit> {
        self.units.iter().find(|u| u.kind.is_player())
    }

    /// An id no unit has.
    pub fn next_id(&self) -> u32 {
        self.units.iter().map(|u| u.id + 1).max().unwrap_or(1)
    }

    /// Who owns base object `i`: the editor's choice, else the theater's.
    pub fn owner(&self, world: &MissionWorld, i: usize) -> Owner {
        self.bases
            .iter()
            .find(|b| b.object as usize == i)
            .map(|b| b.owner)
            .or_else(|| world.objects.get(i).map(|o| Owner::of_flags(o.flags)))
            .unwrap_or(Owner::Neutral)
    }

    /// Set the owner of base object `i` (a choice that is the theater's own is dropped).
    pub fn set_owner(&mut self, world: &MissionWorld, i: usize, owner: Owner) {
        self.bases.retain(|b| b.object as usize != i);
        let Some(o) = world.objects.get(i) else { return };
        if Owner::of_flags(o.flags) != owner {
            self.bases.push(BaseSide {
                object: i as i16,
                name: world.name(o.name as i32).to_string(),
                owner,
            });
        }
    }

    /// Base `b` as the units refer to it (None: there is no such base).
    pub fn base_at(&self, world: &MissionWorld, b: i16) -> Option<BaseAt> {
        if b >= PLACED_BASE {
            let u = self.units.iter().find(|u| u.as_base() == Some(b))?;
            let owner = if u.side.blue() { Owner::Blue } else { Owner::Red };
            return Some(BaseAt { x: u.x, y: u.y, owner, flags: F::FARP });
        }
        let i = usize::try_from(b).ok()?;
        let o = world.objects.get(i).filter(|o| is_base(o.flags))?;
        Some(BaseAt { x: o.x, y: o.y, owner: self.owner(world, i), flags: o.flags })
    }

    /// All its bases: the theater's and the placed.
    pub fn bases(&self, world: &MissionWorld) -> Vec<i16> {
        let placed = self.units.iter().filter_map(Unit::as_base);
        bases(world).into_iter().map(|i| i as i16).chain(placed).collect()
    }

    /// The name of the forward arming and refuelling point unit `id` is ("Alpha").
    pub fn farp_name(&self, id: u32) -> Option<&'static str> {
        self.unit(id).filter(|u| u.is_farp())?;
        let before = self.units.iter().filter(|u| u.is_farp() && u.id < id).count();
        Some(FARP_NAMES[before % FARP_NAMES.len()])
    }

    /// Moves unit `id`; what starts and lands at it goes along.
    pub fn move_unit(&mut self, id: u32, x: i32, y: i32) {
        let Some(u) = self.unit_mut(id) else { return };
        (u.x, u.y) = (x, y);
        let Some(b) = u.as_base() else { return };
        for u in &mut self.units {
            if u.start.base() == Some(b) {
                (u.x, u.y) = (x, y);
            }
            for w in u.route.iter_mut().filter(|w| w.action == Action::Land { base: b }) {
                (w.x, w.y) = (x, y);
            }
        }
    }

    /// The placed bases as the objects they are in the mission's world (`carried`: unit id, its
    /// object).
    fn placed_bases_resolved(&self, carried: &[(u32, u16)]) -> Self {
        let mut m = self.clone();
        let object: Vec<(i16, i16)> = self
            .units
            .iter()
            .filter_map(|u| Some((u.as_base()?, carried.iter().find(|c| c.0 == u.id)?.1 as i16)))
            .collect();
        let at = |b: i16| object.iter().find(|o| o.0 == b).map(|o| o.1);
        for u in &mut m.units {
            if let Start::Ground { base } = &mut u.start
                && *base >= PLACED_BASE
            {
                *base = at(*base).unwrap_or(-1);
            }
            for w in &mut u.route {
                if let Action::Land { base } = w.action
                    && base >= PLACED_BASE
                {
                    // (Gone since: it flies on, home at the end.)
                    w.action = at(base).map_or(Action::Continue, |base| Action::Land { base });
                }
            }
        }
        m
    }

    /// Remove a unit and everything that refers to it.
    pub fn remove_unit(&mut self, id: u32) {
        let base = self.unit(id).and_then(Unit::as_base);
        self.units.retain(|u| u.id != id);
        let gone = TargetRef::Unit(id);
        self.primary.retain(|t| *t != gone);
        self.secondary.retain(|t| *t != gone);
        self.defend.retain(|d| d.target != gone);
        for u in &mut self.units {
            for w in &mut u.route {
                let landing = base.is_some_and(|base| w.action == Action::Land { base });
                if w.action == Action::Attack(gone) || landing {
                    w.action = Action::Continue;
                }
            }
        }
    }

    /// How long target `t` is to be defended (minutes); None: it is to be destroyed.
    pub fn defended(&self, t: TargetRef) -> Option<u16> {
        self.defend.iter().find(|d| d.target == t).map(|d| d.minutes)
    }

    /// Target `t` is to be defended for `minutes`, or (None) destroyed.
    pub fn set_defended(&mut self, t: TargetRef, minutes: Option<u16>) {
        self.defend.retain(|d| d.target != t);
        if let Some(minutes) = minutes {
            self.defend.push(Defend { target: t, minutes: minutes.clamp(1, DEFEND_MAX) });
        }
    }

    /// A target exists (a unit of the mission, an object of the world).
    pub fn target_exists(&self, world: &MissionWorld, t: TargetRef) -> bool {
        match t {
            TargetRef::Unit(id) => self.unit(id).is_some_and(|u| !u.kind.is_player()),
            TargetRef::Object(i) => i >= 3 && (i as usize) < world.objects.len(),
        }
    }

    /// What keeps it from being flown, in `world` (its theater's world in its era).
    pub fn validate(&self, world: &MissionWorld) -> Vec<Issue> {
        let mut issues = Vec::new();
        if self.theater_index().is_none() {
            issues.push(Issue::Theater);
        }
        match self.units.iter().filter(|u| u.kind.is_player()).count() {
            0 => issues.push(Issue::NoPlayer),
            1 => {}
            _ => issues.push(Issue::TwoPlayers),
        }
        if self.primary.is_empty() {
            issues.push(Issue::NoPrimary);
        }
        let mut refs: Vec<TargetRef> =
            self.primary.iter().chain(&self.secondary).copied().collect();
        for u in &self.units {
            refs.extend(u.route.iter().filter_map(|w| match w.action {
                Action::Attack(t) => Some(t),
                _ => None,
            }));
            if u.kind.is_player() && u.looped {
                issues.push(Issue::PlayerLoop);
            }
            if u.kind.is_air()
                && let Some(b) = u.start.base()
            {
                match self.base_at(world, b) {
                    Some(at) => {
                        if at.owner.side().is_some_and(|s| s != u.side) {
                            issues.push(Issue::EnemyBase(u.id));
                        }
                    }
                    None => issues.push(Issue::NoBase(u.id)),
                }
            }
        }
        let side = self.player().map_or(Side::Blue, |p| p.side);
        for u in self.units.iter().filter(|u| u.is_soldier()) {
            let alone = matches!(u.kind, UnitKind::Ground { count: 1, .. });
            let defended = self.defended(TargetRef::Unit(u.id)).is_some();
            if u.side != side || !alone || u.delay_min != 0 || !u.route.is_empty() || defended {
                issues.push(Issue::SoldierSettings(u.id));
            }
        }
        refs.sort_by_key(|t| match *t {
            TargetRef::Unit(id) => (0, id as i64),
            TargetRef::Object(i) => (1, i as i64),
        });
        refs.dedup();
        for t in refs {
            if !self.target_exists(world, t) {
                issues.push(Issue::MissingTarget(t));
            }
        }
        issues
    }
}

/// Index of theater `code` in [`ALL_THEATERS`] (case ignored).
pub fn theater_index(code: &str) -> Option<usize> {
    ALL_THEATERS.iter().position(|c| c.eq_ignore_ascii_case(code))
}

/// An object with these flags is a base: an airfield, a carrier, a forward arming and
/// refuelling point (not a disabled airstrip, too short to start from).
pub fn is_base(flags: i16) -> bool {
    flags & (F::AIRFIELD | F::CARRIER | F::FARP) != 0 && flags & F::DISABLED == 0
}

/// The bases of a world (object indices).
pub fn bases(world: &MissionWorld) -> Vec<usize> {
    (3..world.objects.len()).filter(|&i| is_base(world.objects[i].flags)).collect()
}

/// The theater's SAM site slots (object indices): where a SAM site stands in the scenery.
pub fn site_slots(world: &MissionWorld) -> Vec<usize> {
    let n = (world.ground_unit_count as usize).min(world.objects.len());
    (3..n).filter(|&i| world.objects[i].flags & (F::SHIP | F::CARRIER) == 0).collect()
}

/// Squared distance in map units.
fn d2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dy) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    dx * dx + dy * dy
}

/// What a ground start may snap to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapTo {
    /// An airfield (a helicopter: or a forward arming and refuelling point).
    Field {
        farp: bool,
    },
    Carrier,
}

/// The base nearest (x, y) to start from ([`CustomMission::base_at`]), preferring one of
/// `side`'s (or a neutral one): None when the theater has no such base at all. The second
/// value: it is the other side's (none of the side's own was found).
pub fn snap_to_base(
    m: &CustomMission,
    world: &MissionWorld,
    x: i32,
    y: i32,
    side: Side,
    to: SnapTo,
) -> Option<(i16, bool)> {
    let fits = |f: i16| match to {
        SnapTo::Carrier => f & F::CARRIER != 0,
        SnapTo::Field { farp } => {
            f & F::AIRFIELD != 0 && f & F::CARRIER == 0 || farp && f & F::FARP != 0
        }
    };
    m.bases(world)
        .into_iter()
        .filter_map(|b| Some((b, m.base_at(world, b).filter(|at| fits(at.flags))?)))
        .map(|(b, at)| (at.owner.side() == Some(side.other()), d2((at.x, at.y), (x, y)), b))
        .min()
        .map(|(other, _, b)| (b, other))
}

/// A unit's spawn and route, resolved for the simulation (aircraft and ground units, not the
/// player).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupUnit {
    pub id: u32,
    pub blue: bool,
    /// Map units.
    pub x: i32,
    pub y: i32,
    pub heading: u16,
    pub kind: SetupKind,
    pub start: Start,
    pub delay_s: u32,
    pub route: Vec<Waypoint>,
    pub looped: bool,
    /// A waiting soldier's animation.
    #[serde(default, skip_serializing_if = "WaitingSoldier::is_default")]
    pub pose: WaitingSoldier,
    /// The world object of its first vehicle ([`carried`]), the others' following it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetupKind {
    /// AI aircraft type index (`units.ron` `aircraft`).
    Aircraft { spec: i32, count: u8 },
    /// `GroundKind`'s name.
    Ground { kind: String, count: u8 },
}

/// What the simulation spawns and judges in a custom mission ([`Mission::custom`]).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CustomSetup {
    pub units: Vec<SetupUnit>,
    pub primary: Vec<TargetRef>,
    pub secondary: Vec<TargetRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defend: Vec<Defend>,
    /// The player starts in the air: (altitude ft, knots, heading degrees, map x, map y).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airborne: Option<(u32, u16, u16, i32, i32)>,
    /// The guns round the enemy's places stand (theater defences).
    #[serde(default)]
    pub defences: bool,
    /// The player's route (map units), as the author drew it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub route: Vec<(i32, i32)>,
}

impl SetupUnit {
    pub fn is_soldier(&self) -> bool {
        matches!(&self.kind, SetupKind::Ground { kind, .. } if kind == RESCUE)
    }
}

impl CustomSetup {
    /// The soldiers waiting for pickup.
    pub fn soldiers(&self) -> impl Iterator<Item = &SetupUnit> {
        self.units.iter().filter(|u| u.is_soldier())
    }

    /// Every target is a soldier to pick up: the mission ends with the last one aboard.
    pub fn only_pickups(&self) -> bool {
        let soldier = |t: &TargetRef| match *t {
            TargetRef::Unit(id) => self.soldiers().any(|u| u.id == id),
            TargetRef::Object(_) => false,
        };
        !self.primary.is_empty() && self.primary.iter().chain(&self.secondary).all(soldier)
    }
}

/// English month abbreviations (the briefing's date, which the sky reads back).
const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The text `id` in the player's language, else `english`.
pub(crate) fn say(id: &str, english: &str, vars: &[(&str, &str)]) -> String {
    translated(id, vars).unwrap_or_else(|| {
        vars.iter().fold(english.to_string(), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
    })
}

/// The name of a world object (a base: "FARP" before a forward point's).
pub(crate) fn object_name(w: &MissionWorld, i: usize) -> String {
    let Some(o) = w.objects.get(i) else { return String::new() };
    let k = if o.name != 0 { o.name as i32 } else { (o.object_idx & 0x7F) as i32 };
    if o.flags & F::FARP != 0 && o.name != 0 {
        return format!("FARP {}", w.name(k));
    }
    w.name(k).to_string()
}

impl CustomMission {
    /// What waiting soldier `id` is called: numbered where there are several.
    pub fn soldier_name(&self, id: u32) -> String {
        let name = say("cust-soldier", "Waiting soldier", &[]);
        let soldiers: Vec<u32> =
            self.units.iter().filter(|u| u.is_soldier()).map(|u| u.id).collect();
        match soldiers.iter().position(|&i| i == id) {
            Some(n) if soldiers.len() > 1 => format!("{name} {}", n + 1),
            _ => name,
        }
    }

    /// Target `t` is a soldier to pick up.
    pub fn is_pickup(&self, t: TargetRef) -> bool {
        matches!(t, TargetRef::Unit(id) if self.unit(id).is_some_and(Unit::is_soldier))
    }
}

/// What a target is called in the briefing.
pub fn target_name(
    cm: &CustomMission,
    w: &MissionWorld,
    tables: &crate::MissionTables,
    t: TargetRef,
) -> String {
    match t {
        TargetRef::Unit(id) => match cm.unit(id).map(|u| &u.kind) {
            Some(UnitKind::Aircraft { ty, .. }) => tables
                .planes
                .iter()
                .find(|p| p.id == *ty)
                .map_or_else(|| ty.clone(), |p| p.name.clone()),
            Some(UnitKind::Ground { kind, .. }) => {
                if kind == RESCUE
                    && let TargetRef::Unit(id) = t
                {
                    return cm.soldier_name(id);
                }
                let farp = cm.units.iter().find(|u| TargetRef::Unit(u.id) == t && u.is_farp());
                match farp.and_then(|u| cm.farp_name(u.id)) {
                    Some(name) => format!("FARP {name}"),
                    None => carried(kind).map_or_else(|| kind.clone(), |c| c.name.to_string()),
                }
            }
            Some(UnitKind::Player { .. }) | None => String::new(),
        },
        TargetRef::Object(i) => {
            let i = i.max(0) as usize;
            let shape = w.objects.get(i).map_or(0, |o| o.shape());
            let place = object_name(w, i);
            let kind = w.name(shape as i32);
            if kind.is_empty() || kind == place { place } else { format!("{kind} - {place}") }
        }
    }
}

/// Position (map units) of a target.
fn target_pos(cm: &CustomMission, w: &MissionWorld, t: TargetRef) -> Option<(i32, i32)> {
    match t {
        TargetRef::Unit(id) => cm.unit(id).map(|u| (u.x, u.y)),
        TargetRef::Object(i) => w.objects.get(i.max(0) as usize).map(|o| (o.x, o.y)),
    }
}

/// What a placed ground unit has in the theater's world: an object that goes where it goes, so
/// that everything that knows the theater's radar sites and ships knows it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carried {
    pub name: &'static str,
    /// Its radar (`assets/sim/units.ron` `radars` id), "none" without.
    pub radar: &'static str,
    /// What the weapons take it for (`TARGET_CLASSES`: 3 a building, 8 a radar, 12 and 13 a
    /// small and a large ship).
    pub class: u8,
    pub flags: i16,
}

/// The world object of ground unit kind `kind` (`GroundKind`'s name), if it has one.
pub fn carried(kind: &str) -> Option<Carried> {
    let vehicle = |name, radar| Carried { name, radar, class: 8, flags: 0 };
    let ship = |name, radar, class| Carried { name, radar, class, flags: F::SHIP };
    Some(match kind {
        "Sa8" => vehicle("SA-8", "sa8"),
        "Sa15" => vehicle("SA-15", "sa15"),
        "SiteSa2" => vehicle("SA-2", "sa2"),
        "SiteSa3" => vehicle("SA-3", "sa3"),
        "SiteSa5" => vehicle("SA-5", "sa5"),
        "SiteSa6" => vehicle("SA-6", "sa6"),
        "SiteSa10" => vehicle("SA-10", "sa10"),
        "SiteSa11" => vehicle("SA-11", "sa11"),
        "SiteSa12" => vehicle("SA-12", "sa12"),
        "SiteSa17" => vehicle("SA-17", "sa17"),
        "SiteSa21" => vehicle("SA-21", "sa21"),
        "SiteSa22" => vehicle("SA-22", "sa22"),
        "SiteHawk" => vehicle("Hawk", "hawk"),
        "Burke" => ship("Arleigh Burke", "none", 13),
        "Destroyer" => ship("Destroyer", "san7", 13),
        "Frigate" => ship("Krivak", "san4", 13),
        "MissileBoat" => ship("Missile boat", "san5", 12),
        "CargoShip" => ship("Cargo ship", "none", 13),
        "Tanker" => ship("Tanker", "none", 13),
        FARP => Carried { name: "FARP", radar: "none", class: 3, flags: F::FARP },
        _ => return None,
    })
}

/// The mission's ground units' own world objects ([`carried`]) appended to `w`, one a vehicle:
/// (unit id, its first object).
fn add_carried(
    w: &mut MissionWorld,
    cm: &CustomMission,
    tables: &crate::MissionTables,
) -> Vec<(u32, u16)> {
    let mut out = Vec::new();
    for u in &cm.units {
        let UnitKind::Ground { kind, count } = &u.kind else { continue };
        let Some(c) = carried(kind) else { continue };
        // A shape of the theater's that the weapons take for the same (some have no large ships).
        let of = |class: u8| w.shape_class.iter().position(|s| s & 0xF == class);
        let small = || (c.class == 13).then(|| of(12)).flatten();
        let Some(shape) = of(c.class).or_else(small) else { continue };
        let radar = tables.radars.iter().position(|r| r == c.radar && !u.side.blue()).unwrap_or(0);
        w.names.resize(w.names.len().max(crate::world::TABLE), String::new());
        w.names.push(cm.farp_name(u.id).unwrap_or(c.name).to_string());
        let mut o = WorldObject {
            name: (w.names.len() - 1) as i16,
            x: u.x,
            y: u.y,
            // (A site of the theater's is the enemy's.)
            unit_type: radar as i16,
            flags: c.flags,
            object_idx: shape as i16,
            ..Default::default()
        };
        set_owner_flags(&mut o.flags, if u.side.blue() { Owner::Blue } else { Owner::Red });
        out.push((u.id, w.objects.len() as u16));
        for _ in 0..(*count).clamp(1, MAX_VEHICLES) {
            w.objects.push(o);
            w.placed += 1;
        }
    }
    out
}

/// The mission a custom mission is flown as. `pilot`: the pilot's name for the briefing.
pub fn to_mission(data: &GameData, cm: &CustomMission, pilot: &str) -> Result<Mission> {
    let theater = cm.theater_index().ok_or_else(|| anyhow!("unknown theater {:?}", cm.theater))?;
    let th: &TheaterData = data.theaters.get(theater).context("theater data")?;
    let era = if th.offers(cm.era) { cm.era } else { Era::Native };
    let stock = th.world_for(era).clone();
    let issues = cm.validate(&stock);
    if let Some(i) = issues.first() {
        bail!("the mission cannot be flown: {i:?}");
    }
    let (hour, minute) = (cm.time.0.min(23), cm.time.1.min(59));
    let settings = MissionSettings {
        theater,
        roe: 2,
        kind: MissionKind::Strike,
        opponents: 1,
        pilot: pilot.to_string(),
        weather: cm.weather,
        cloud_cover: cm.cloud_cover,
        wind: cm.wind,
        month: Some(cm.date.1.clamp(1, 12)),
        start_hour: Some(hour),
        air_defences: if cm.theater_defences { Amount::Normal } else { Amount::None },
        enemy_aircraft: Amount::None,
        era,
        any_aircraft: true,
        ..Default::default()
    };
    // A stable seed per mission name: the same weather each time it is flown.
    let seed = cm.name.bytes().fold(0x5EEDu16, |h, b| h.rotate_left(5) ^ b as u16);
    let mut m = crate::generate(data, &settings, Seed::Srand(seed))?;
    m.world = stock;
    apply_world(&mut m.world, cm, &data.tables);
    let carried = add_carried(&mut m.world, cm, &data.tables);
    let cm = &cm.placed_bases_resolved(&carried);
    let player = cm.player().expect("validated");
    // The player's start: the base he starts at, else (in the air) the nearest of his side's.
    let w = &m.world;
    let blue_base_near = |x: i32, y: i32| {
        bases(w)
            .into_iter()
            .filter(|&i| w.objects[i].flags & (F::FRIENDLY | F::NEUTRAL) != 0)
            .min_by_key(|&i| {
                // (A helicopters' forward point only where there is nothing else.)
                let o = &w.objects[i];
                (o.flags & F::FARP != 0, d2((o.x, o.y), (x, y)))
            })
    };
    let start = match player.start.base() {
        Some(b) => b.max(0) as usize,
        None => blue_base_near(player.x, player.y)
            .or_else(|| bases(w).first().copied())
            .context("the theater has no base")?,
    };
    let last = player.route.last().map_or((player.x, player.y), |p| (p.x, p.y));
    let land = player
        .route
        .iter()
        .rev()
        .find_map(|p| match p.action {
            Action::Land { base } if base >= 0 => Some(base as usize),
            _ => None,
        })
        .or_else(|| player.start.base().map(|b| b.max(0) as usize))
        .or_else(|| blue_base_near(last.0, last.1))
        .unwrap_or(start);
    let base = |i: usize| -> Base {
        let o = w.objects.get(i).copied().unwrap_or_default();
        Base {
            object_index: i as i16,
            name: object_name(w, i),
            position: MapPoint { x: o.x, y: o.y },
            carrier: o.flags & F::CARRIER != 0,
            neutral: o.flags & F::NEUTRAL != 0,
            distance: 0,
        }
    };
    let (old_takeoff, old_landing) = (m.takeoff.name.clone(), m.landing.name.clone());
    m.takeoff = base(start);
    m.landing = base(land);
    m.exit_code = if m.takeoff.carrier { 0x0D } else { 0x0C };
    m.start_position = crate::WorldPoint {
        x: (m.takeoff.position.x << 5) + 2,
        y: (0x8000 - m.takeoff.position.y) << 5,
    };

    // The targets.
    let tables = &data.tables;
    let names = |list: &[TargetRef]| -> Vec<String> {
        list.iter()
            .map(|&t| target_name(cm, &m.world, tables, t))
            .filter(|s| !s.is_empty())
            .collect()
    };
    let (primary_names, secondary_names) = (names(&cm.primary), names(&cm.secondary));
    let target = |list: &[TargetRef], names: &[String], old: &Target| -> Target {
        let pos = list.iter().find_map(|&t| target_pos(cm, &m.world, t));
        let object = list.iter().find_map(|t| match *t {
            TargetRef::Object(i) => Some(i),
            _ => None,
        });
        Target {
            mission_type: if list.is_empty() { 0 } else { CUSTOM_TARGET },
            type_name: "custom".into(),
            template: old.template,
            template_id: String::new(),
            code: 0,
            has_deadline: false,
            area_target: false,
            rubble_at_deadline: false,
            special_model: None,
            object_index: object.unwrap_or(-1),
            base_index: start as i16,
            place_name: names.join(", "),
            shape: 0,
            shape_name: String::new(),
            placed_by_generator: false,
            position: pos.map_or(MapPoint { x: 0, y: 0 }, |(x, y)| MapPoint { x, y }),
            role: None,
            weapon_class: 0,
            onc: old.onc.clone(),
            onc_bytes: old.onc_bytes,
            dist: 0,
            intelligence: String::new(),
            objective: String::new(),
        }
    };
    m.primary = target(&cm.primary, &primary_names, &m.primary);
    m.secondary = target(&cm.secondary, &secondary_names, &m.secondary);

    // The route: the player's waypoints, the targets, the landing base.
    let first = player.route.first().map_or(m.primary.position, |p| MapPoint { x: p.x, y: p.y });
    let secondary_at =
        if cm.secondary.is_empty() { m.primary.position } else { m.secondary.position };
    m.waypoints = [first, m.primary.position, secondary_at, m.landing.position];
    let mut at = (m.takeoff.position.x, m.takeoff.position.y);
    let mut length = 0.0;
    for p in player
        .route
        .iter()
        .map(|p| (p.x, p.y))
        .chain([(m.landing.position.x, m.landing.position.y)])
    {
        length += (d2(at, p) as f64).sqrt();
        at = p;
    }
    m.route_length = (length / MAP_PER_KM) as i16;

    // No enemy of the generator's: only the bases' traffic, no deadline.
    m.quiet = true;
    m.escort = -1;
    m.escorts = 0;
    m.special_aircraft = None;
    m.drones = None;
    m.column = None;
    m.hunt = None;
    m.hostile_concentrations = false;
    m.invulnerable = false;
    m.settings.kind = MissionKind::Strike;
    m.time.base_hour = hour;
    m.time.tod_ticks = minute as i32 * 30;
    m.time.has_deadline = false;
    m.time.deadline_ticks = i16::MAX;
    let depart = format!("{hour:02}:{minute:02}");
    let old_depart = m.time.depart.clone();
    m.time.depart = depart.clone();
    m.night = !(6..19).contains(&hour);

    // The briefing.
    let (y, mo, d) = cm.date;
    let mo = mo.clamp(1, 12);
    let english_date = format!("{} {}, {}", MONTHS[mo as usize - 1], d.clamp(1, 31), y);
    let month = say(&format!("bt-month-{mo}"), MONTHS[mo as usize - 1], &[]);
    let (day, year) = (d.clamp(1, 31).to_string(), y.to_string());
    let local_date = translated("bt-date", &[("month", &month), ("day", &day), ("year", &year)])
        .unwrap_or_else(|| english_date.clone());
    let home = m.takeoff.name.clone();
    let landing = m.landing.name.clone();
    let none = say("cust-briefing-none", "None", &[]);
    let named = |list: &[TargetRef], defended: bool| -> Vec<String> {
        list.iter()
            .filter(|&&t| cm.defended(t).is_some() == defended && !cm.is_pickup(t))
            .map(|&t| {
                let name = target_name(cm, &m.world, tables, t);
                match cm.defended(t) {
                    Some(minutes) => format!("{name} ({minutes} min)"),
                    None => name,
                }
            })
            .collect()
    };
    let (destroy, defend) = (named(&cm.primary, false), named(&cm.primary, true));
    let (destroy2, defend2) = (named(&cm.secondary, false), named(&cm.secondary, true));
    let pickups = |list: &[TargetRef]| -> Vec<String> {
        list.iter()
            .filter(|&&t| cm.is_pickup(t))
            .map(|&t| target_name(cm, &m.world, tables, t))
            .collect()
    };
    let (rescue, rescue2) = (pickups(&cm.primary), pickups(&cm.secondary));
    let only_pickups =
        !cm.primary.is_empty() && cm.primary.iter().chain(&cm.secondary).all(|&t| cm.is_pickup(t));
    let rescue_line =
        |v: &[String]| say("cb-rescue", "Rescue - {place}", &[("place", &v.join(", "))]);
    let defend_line = |v: &[String]| {
        say("cust-briefing-defend", "Defend: {targets}", &[("targets", &v.join(", "))])
    };
    let b = &mut m.briefing;
    // (The sky reads the date back in English.)
    b.date = english_date;
    b.title = if cm.name.trim().is_empty() {
        say("cust-briefing-title", "Custom Mission", &[])
    } else {
        cm.name.trim().to_string()
    };
    b.base_date_line = format!("{home} - {local_date}");
    b.primary_summary = cm.briefing.trim().to_string();
    let destroy_line = |v: &[String]| {
        let v = if v.is_empty() { none.clone() } else { v.join(", ") };
        say("cust-briefing-primary", "Destroy: {targets}", &[("targets", &v)])
    };
    let mut lines = Vec::new();
    if !destroy.is_empty() {
        lines.push(destroy_line(&destroy));
    }
    if !defend.is_empty() {
        lines.push(defend_line(&defend));
    }
    if !rescue.is_empty() {
        lines.push(rescue_line(&rescue));
    }
    if lines.is_empty() {
        lines.push(destroy_line(&destroy));
    }
    b.primary_objective = lines.join(". ");
    b.secondary_summary = String::new();
    b.secondary_objective = if secondary_names.is_empty() {
        String::new()
    } else {
        let mut what = Vec::new();
        if !destroy2.is_empty() {
            what.push(destroy2.join(", "));
        }
        if !defend2.is_empty() {
            what.push(defend_line(&defend2));
        }
        if !rescue2.is_empty() {
            what.push(rescue_line(&rescue2));
        }
        let what = what.join(". ");
        say("cust-briefing-secondary", "Secondary: {targets}", &[("targets", &what)])
    };
    b.depart_line = b.depart_line.replace(&old_takeoff, &home).replace(&old_depart, &depart);
    b.land_line = b.land_line.replace(&old_landing, &landing);
    if only_pickups {
        b.land_line.clear();
    }
    b.roe_text = String::new();
    briefing_lines(b, &data.briefings.labels);
    let upper = |destroy: &[String], defend: &[String], rescue: &[String]| {
        let part = |verb: &str, v: &[String]| {
            (!v.is_empty()).then(|| format!("{verb} {}", v.join(", ").to_uppercase()))
        };
        [part("DESTROY", destroy), part("DEFEND", defend), part("RESCUE", rescue)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" / ")
    };
    let o = &mut m.orders;
    o.lines = vec![OrdersLine { text: m.briefing.title.clone(), color: 0x11 }];
    for (verb, list) in [
        ("Destroy", &destroy),
        ("Defend", &defend),
        ("Rescue", &rescue),
        ("Then", &destroy2),
        ("Then defend", &defend2),
        ("Then rescue", &rescue2),
    ] {
        for n in list {
            o.lines.push(OrdersLine { text: format!("{verb} {n}"), color: 0x29 });
        }
    }
    o.lines.push(OrdersLine { text: format!("Return to {landing}"), color: 0x29 });
    o.primary = upper(&destroy, &defend, &rescue);
    o.secondary = upper(&destroy2, &defend2, &rescue2);
    o.return_to = format!("RETURN TO {}", landing.to_uppercase());

    if only_pickups {
        o.lines.pop();
        o.return_to.clear();
    }

    // The units for the simulation.
    let mut units = Vec::new();
    for u in cm.units.iter().filter(|u| !u.kind.is_player()) {
        let kind = match &u.kind {
            UnitKind::Aircraft { ty, count } => {
                let spec = tables
                    .planes
                    .iter()
                    .position(|p| p.id == *ty)
                    .ok_or_else(|| anyhow!("unknown aircraft type {ty:?}"))?;
                SetupKind::Aircraft { spec: spec as i32, count: (*count).clamp(1, MAX_COUNT) }
            }
            UnitKind::Ground { kind, count } => {
                SetupKind::Ground { kind: kind.clone(), count: (*count).clamp(1, MAX_VEHICLES) }
            }
            UnitKind::Player { .. } => continue,
        };
        units.push(SetupUnit {
            id: u.id,
            blue: u.side.blue(),
            x: u.x,
            y: u.y,
            heading: if u.is_farp() { 0 } else { u.heading % 360 },
            kind,
            start: u.start,
            // (A base is there from the start.)
            delay_s: if u.is_farp() { 0 } else { u.delay_min as u32 * 60 },
            route: u.route.iter().take(MAX_WAYPOINTS).copied().collect(),
            looped: u.looped && u.route.len() >= 2,
            pose: u.pose,
            object: carried.iter().find(|c| c.0 == u.id).map(|c| c.1),
        });
    }
    let airborne = match player.start {
        Start::Airborne { alt_ft, kts } => {
            Some((alt_ft, kts, player.heading % 360, player.x, player.y))
        }
        _ => None,
    };
    m.custom = Some(CustomSetup {
        units,
        primary: cm.primary.clone(),
        secondary: cm.secondary.clone(),
        defend: cm.defend.clone(),
        airborne,
        defences: cm.theater_defences,
        route: player.route.iter().take(MAX_WAYPOINTS).map(|p| (p.x, p.y)).collect(),
    });
    Ok(m)
}

/// The briefing's lines from its parts (no secondary target's heading: there may be none).
pub(crate) fn briefing_lines(b: &mut crate::Briefing, l: &crate::text::BriefingLabels) {
    let mut lines = vec![
        b.header.clone(),
        b.title.clone(),
        b.pilot_line.clone(),
        b.base_date_line.clone(),
        b.primary_summary.clone(),
        crate::text::label("bt-label-objective", &l.objective),
        b.primary_objective.clone(),
        b.secondary_objective.clone(),
        crate::text::label("bt-label-flight-plan", &l.flight_plan),
        b.depart_line.clone(),
        b.land_line.clone(),
        crate::text::label("bt-label-armament", &l.armament),
    ];
    lines.extend(b.armament.iter().cloned());
    lines.push(b.fuel_line.clone());
    lines.push(b.weather_line.clone());
    lines.push(b.wind_line.clone());
    lines.retain(|l| !l.is_empty());
    b.lines = lines;
}

/// The theater's stock world as the custom mission has it: the bases' sides, every other
/// place on its nearest airfield's side, the territory by the airfields, the SAM sites.
pub fn apply_world(w: &mut MissionWorld, cm: &CustomMission, tables: &crate::MissionTables) {
    // No generator's scratch targets, no enemy fighters based anywhere.
    for o in w.objects.iter_mut().take(3) {
        *o = Default::default();
    }
    for o in &mut w.objects {
        o.occupant_type = 0;
        o.patrol_count = 0;
    }
    let base_list = bases(w);
    for &i in &base_list {
        let o = &mut w.objects[i];
        let owner = cm.owner_of_stock(o.flags, i);
        set_owner_flags(&mut o.flags, owner);
    }
    // The places' sides: their nearest (not neutral) airfield's.
    let sided: Vec<(i32, i32, bool)> = base_list
        .iter()
        .map(|&i| &w.objects[i])
        .filter(|o| o.flags & F::NEUTRAL == 0 && o.flags & F::CARRIER == 0)
        .map(|o| (o.x, o.y, o.flags & F::FRIENDLY != 0))
        .collect();
    let blue_at = |x: i32, y: i32| -> Option<bool> {
        sided.iter().min_by_key(|s| d2((s.0, s.1), (x, y))).map(|s| s.2)
    };
    let n = w.objects.len();
    let sites = (w.ground_unit_count as usize).min(n);
    for i in 3..n {
        let o = &mut w.objects[i];
        if is_base(o.flags) || o.flags & F::NEUTRAL != 0 || o.flags & (F::SHIP | F::CARRIER) != 0 {
            continue;
        }
        if let Some(blue) = blue_at(o.x, o.y) {
            set_owner_flags(&mut o.flags, if blue { Owner::Blue } else { Owner::Red });
        }
        // SAM sites: the theater's on its defences, else switched off.
        if i < sites {
            o.flags &= !(F::UNDER_REPAIR | F::OFF_THE_AIR | F::DISABLED);
            if !cm.theater_defences {
                o.unit_type = 0;
            }
        }
    }
    // Enemy ships' radars belong to the theater's defences.
    if !cm.theater_defences {
        for o in w.objects.iter_mut().skip(3) {
            if o.flags & F::SHIP != 0 && o.flags & (F::FRIENDLY | F::NEUTRAL) == 0 {
                o.unit_type = 0;
            }
        }
    }
    // The sites switched on: enemy sites of their radar type.
    for s in &cm.sam_sites {
        let Some(t) = tables.radars.iter().position(|r| *r == s.radar) else { continue };
        let i = s.object.max(0) as usize;
        if !(3..sites).contains(&i) {
            continue;
        }
        let o = &mut w.objects[i];
        o.unit_type = t as i16;
        set_owner_flags(&mut o.flags, Owner::Red);
    }
    // Territory: the nearest airfield's side, no hostile concentrations.
    let span = w.span;
    let dim = (w.grid.len() as f64).sqrt() as usize;
    if dim > 0 {
        let size = span.side() / dim as i32;
        for row in 0..dim {
            for col in 0..dim {
                let (x, y) =
                    (col as i32 * size + size / 2, span.top() + row as i32 * size + size / 2);
                let g = &mut w.grid[row * dim + col];
                *g &= !0x13;
                if blue_at(x, y).unwrap_or(false) {
                    *g |= 1;
                }
            }
        }
    }
}

impl CustomMission {
    /// The owner of base `i` whose stock flags are `flags`.
    fn owner_of_stock(&self, flags: i16, i: usize) -> Owner {
        self.bases
            .iter()
            .find(|b| b.object as usize == i)
            .map_or_else(|| Owner::of_flags(flags), |b| b.owner)
    }
}

fn set_owner_flags(flags: &mut i16, owner: Owner) {
    *flags &= !(F::FRIENDLY | F::NEUTRAL);
    match owner {
        Owner::Blue => *flags |= F::FRIENDLY,
        Owner::Neutral => *flags |= F::NEUTRAL,
        Owner::Red => {}
    }
}
