//! Realtime dynamic campaign (`SimOptions::campaign`). One simulation
//! runs for the whole session:
//!
//! * The player comes and goes: between sorties he is absent (nothing sees him, nothing
//!   happens to him) and a sortie respawns him on a friendly runway. A sortie's end (crash,
//!   ejection, landing) is a [`SimEvent::SortieEnded`], never the end of the simulation.
//! * Places change hands ([`Sim::set_side`]); destroyed objects are repaired
//!   ([`Sim::restore_object`]).
//! * The campaign launches aircraft ([`Sim::spawn_insertion`], [`Sim::spawn_fighter`]),
//!   tagged with its own ids; their losses and landings come back as events.
//! * The AI fights the AI: enemy SAM sites, guns and fighters engage the friendly helicopters,
//!   friendly guns and launchers the enemy aircraft, with missiles and tracers of their own
//!   (the classic projectile slots stay the player's business).
//! * Recon intelligence ([`Sim::set_intel`]) shortens a site's detection range and lets the
//!   player spot the object from twice as far.
//!
//! Everything lives in [`CampaignSim`] and draws from its own random stream, so the classic
//! behaviour is untouched while the option is off.

use serde::{Deserialize, Serialize};
use stealth_i18n::text;

use crate::aaa::{Fine, GroundKind, GroundUnit, M_PER_MAP, SamBattery, Shell, lead};
use crate::ai_loadout::{AiLoadout, FighterTask, Seeker};
use crate::csar::{BLACKHAWK, HIND};
use crate::era::Job;
use crate::math::{approx, s16};
use crate::rng::Rng;
use crate::types::*;
use crate::wingman::Shot;
use crate::{AircraftKind, ENEMY_SLOTS, Sim};

pub(crate) const M_PER_WU: f64 = M_PER_MAP / 32.0;
const G: f64 = 9.81;
/// A strike aircraft's missile keeps this high over the ground (m) on its way, until this far
/// from its target (m), where it dives at it.
const STRIKE_CLEAR_M: f64 = 30.0;
const STRIKE_DIVE_M: f64 = 1500.0;
/// Detection range factor of a site with recon intelligence against it (tenths).
pub const INTEL_DETECTION: i32 = 7;
/// Seconds between a site's launches at AI aircraft, and a fighter's.
const SITE_RELOAD: i32 = 25;
const FIGHTER_RELOAD: i32 = 12;
/// A fighter goes for enemy aircraft this close (80 km, its radar).
const FIGHTER_SEARCH: i32 = 0x1400;
/// How far (map units, 25 km) from the aircraft it escorts an escort engages the enemy.
const ESCORT_BUBBLE: i32 = 0x640;
/// A strike or recon aircraft watches the enemy's aircraft this close (32 km, its warning
/// receiver and the AWACS's picture) and shoots at them in reach; one this close and pointing
/// at it (or closer than `PRESS_CLOSE` whatever it does) presses it into a fight, which it
/// leaves once its enemy is `RELEASE` away (12 km).
const WATCH: i32 = 0x800;
const PRESS: i32 = 0x200;
const PRESS_CLOSE: i32 = 0x100;
const RELEASE: i32 = 0x300;
/// Cosine of how far off its nose an enemy points at what it presses (60°).
const PRESS_COS: f64 = 0.5;
/// Seconds a strike or recon aircraft fights at most before it breaks off.
const DEFEND_MAX: i32 = 120;
/// A missile is fired at this share of its lock range at most: at a target flying away, and
/// (more) at one coming on.
const SHOT_COLD: f64 = 0.45;
const SHOT_HOT: f64 = 0.8;
/// Closer than this (map units, 10 km) it fires whatever is in reach, a missile of its side
/// on the way at the target or not.
const CLOSE_FIGHT: i32 = 0x280;
/// A SAM site engages a helicopter this close at most (8 km): low and slow, it hides in the
/// terrain and the ground clutter from a far radar.
const HELO_SAM_REACH: i32 = 0x200;
/// A SAM site engages a strike aircraft on its low-level run in and out this close at most (16 km),
/// inside the reach of its anti-radiation missiles (`HARM`): a SEAD flight gets its shot off
/// at the site it goes for, the sites it passes on the way still shoot.
const STRIKE_SAM_REACH: i32 = 0x400;
/// A fighter's gun: muzzle velocity (m/s), reach (m), and how far off its nose (rad) the
/// target may be for it to fire.
const FIGHTER_GUN_V0: f64 = 1000.0;
const FIGHTER_GUN_REACH: f64 = 900.0;
const FIGHTER_GUN_CONE: f64 = 0.1;
/// A CAP fighter engages aircraft this close to its airfield (40 km), drops them once it is this
/// far from it itself (50 km: it does not chase into enemy territory), and lands after this long
/// (s) without a target.
pub const CAP_BUBBLE: i32 = 0xA00;
pub const CAP_LEASH: i32 = 0xC80;
pub const CAP_LINGER: i32 = 60;
/// Patriot: how far it engages (35 km: it guards the rear, the front stays the players' and
/// the CAPs') and its lowest target (m); seconds between a launcher's missiles (an empty one is
/// refilled from the battery's stockpile, `station`); missiles in the air at one aircraft at
/// most.
pub const PATRIOT_REACH: i32 = 0x8C0;
const PATRIOT_FLOOR: f64 = 60.0;
pub(crate) const PATRIOT_INTERVAL: i32 = 8;
const PATRIOT_SALVO: usize = 2;
pub const PATRIOT_ROUNDS: i32 = 4;
/// A launcher fires on the track of a radar this close (1 km); its fixed elevation (rad).
pub(crate) const PATRIOT_LINK: i32 = 0x40;
pub const PATRIOT_ELEVATION: f32 = 0.66;
/// NASAMS: how far it engages (30 km, inside the 40 km its AIM-120s reach from the console),
/// missiles on a launcher (six canisters) and the launchers' fixed elevation (rad, 30°).
pub const NASAMS_REACH: i32 = 0x780;
pub const NASAMS_ROUNDS: i32 = 6;
pub const NASAMS_ELEVATION: f32 = 0.52;
/// I-Hawk: how far it engages (30 km, inside its MIM-23B's 40 km), missiles on an M192
/// launcher and the launchers' fixed elevation (rad, 30°).
pub const HAWK_REACH: i32 = 0x780;
pub const HAWK_ROUNDS: i32 = 3;
pub const HAWK_ELEVATION: f32 = 0.52;
/// A Chaparral's launch station: how fast it turns and elevates (rad/s), its elevation limits
/// (rad), how close to the target line counts as on it (rad, 2 degrees), how long the seeker
/// takes to lock once it is (s), the seconds between its missiles, and the missile's mean
/// speed (m/s) the rails lead the target by.
const CHAPARRAL_TRAVERSE: f32 = 0.9;
const CHAPARRAL_ELEVATE: f32 = 0.6;
const CHAPARRAL_EL: (f32, f32) = (-0.05, 1.4);
const CHAPARRAL_ALIGNED: f32 = 0.035;
const CHAPARRAL_LOCK: f64 = 1.5;
const CHAPARRAL_INTERVAL: f64 = 6.0;
const CHAPARRAL_LEAD_SPEED: f64 = 500.0;
/// The Arleigh Burke escorts' Standard missiles: how far their AI engages an aircraft or a
/// cruise missile (map units: 35 km with the SM-2MR, 50 km with the SM-6; far inside the
/// missiles' own reach, as the Patriot's: the group defends itself, not the theater), their
/// lowest such target (m), and how far out they take on a sea-skimming missile (m).
pub const SM2_REACH: i32 = 0x8C0;
pub const SM6_REACH: i32 = 0xC80;
const SHIP_SAM_FLOOR: f64 = 30.0;
const SHIP_SAM_SEA_REACH: f64 = 20_000.0;
/// A missile's fuse (m) and the chance (per mille) it kills what it reaches.
const FUSE: f64 = 25.0;
/// Cosines of the angle off its path at which a missile's seeker has its target in view, and
/// past which one that had it has lost it for good: it has flown past and does not come round
/// again (60 degrees, as the realistic flight's gimbals, `guidance`). (It has it from 45 on: a
/// sluggish one turning over from its launcher may never point closer at a fast crosser.)
const SEEKER_SEES: f64 = 0.71;
const SEEKER_LOSES: f64 = 0.5;
/// Seconds a missile with nothing to steer for flies on before it destroys itself.
pub(crate) const SELF_DESTRUCT: f64 = 4.0;
const MISSILE_PK: i32 = 700;
/// That of the missiles without a realistic flight of their own (the AI aircraft's, the enemy's
/// sites'): they reach their target far more often than a real one, so fewer of them kill.
const SIMPLE_PK: i32 = 430;
/// A tracer this close to an aircraft hits it, with this chance (per mille).
const TRACER_RADIUS: f64 = 10.0;
const TRACER_HIT: i32 = 300;
pub(crate) const MAX_SHELLS: usize = 200;
/// Ground units in a campaign at most.
const MAX_UNITS: usize = crate::ground::MAX_GROUND;
/// A crashed pilot's aircraft below this (ft) leaves a burning wreck where it came down.
const CRASH_SITE_ALT: i32 = 200;
/// The attack drone's aircraft type (Geran-2), and the height it cruises at (~150 m).
const DRONE_ALT: i32 = 300;
/// A recalled AWACS this close to its base (map units, ~4 km) has landed.
const AWACS_HOME: i32 = 0x100;
/// The attack drone's aircraft type.
const GERAN: usize = 29;
/// What a campaign strike aircraft fires at its target and from how far (map units): a SAM
/// site's radar gets an anti-radiation missile from its lock range (20 km), anything else a
/// salvo of air-to-ground rockets (the AGM-65's flight, ~5 km).
const HARM: i32 = 24;
const ROCKETS: i32 = 27;
const ROCKET_RELEASE: i32 = 0x140;
/// A strike aircraft out of guided weapons drops free-fall bombs, flying over its target
/// (map units, ~1 km), with less chance of a hit (per mille).
const BOMBS: i32 = 30;
/// A wingman's laser-guided bomb: dropped as the free-fall ones, it hits as the missiles do.
const GUIDED_BOMB: i32 = 28;
/// A jet wingman fires its missile with its target this close to its nose (BAM, 15°).
const WING_AIMED: i32 = 0xAAA;
const BOMB_RELEASE: i32 = 0x40;
const BOMB_PK: i32 = 550;
/// CAS: rocket passes a flight's aircraft fly, seconds between two (flying out to the side of
/// its run in, `CAS_EGRESS` from its point, `CAS_EGRESS_TURN` rad round from where it fired; a
/// helicopter `CAS_EGRESS_HELI`), map units.
pub(crate) const CAS_PASSES: u8 = 3;
const CAS_REATTACK_S: i32 = 25;
const CAS_EGRESS: i32 = 0x180;
const CAS_EGRESS_HELI: i32 = 0xA0;
const CAS_EGRESS_TURN: f64 = 1.05;
/// The chance (per mille) a strike aircraft's weapon that reaches its target destroys it.
const GROUND_PK: i32 = 850;
/// Altitude (world units, ~590 m) a strike aircraft flies in at.
pub(crate) const STRIKE_ALT: i32 = 1200;

/// What a campaign aircraft is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// Helicopter with troops, landing at its goal object.
    Insertion,
    /// Fighter: patrols around its goal, goes for the other side's aircraft.
    Fighter,
    /// Strike aircraft: flies low to its goal, fires at the object there and flies home (an
    /// attack drone dives into it).
    Strike,
    /// AWACS: orbits its goal and fights nobody.
    Awacs,
    /// Helicopter bringing an air defence unit's stockpile up (`supply`): it flies to the
    /// unit, hovers low beside it, then flies back to its helipad and lands.
    Supply,
    /// Cargo aircraft: flies from its production base to its goal base (`home`) and lands
    /// there; it fights nobody.
    Transport,
    /// A drone command center's drone (`uav.rs` flies it).
    Uav,
    /// Reconnaissance: flies low to its goal, photographs the object there (`strike` until
    /// then) and flies home.
    Recon,
    /// A ballistic or cruise missile at a ground target (`strike_missiles.rs` flies it).
    Missile,
}

/// A campaign aircraft as a save keeps it ([`Sim::airborne_flights`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirborneFlight {
    pub unit: FlightUnit,
    pub flight: CampaignFlight,
}

/// An aircraft the campaign launched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignFlight {
    pub tag: u32,
    pub role: Role,
    pub blue: bool,
    /// Patrol point (map units).
    pub goal: (i32, i32),
    /// Flight unit it is going for.
    pub target: Option<usize>,
    pub cooldown: i32,
    /// Its missiles (the gun is always there).
    #[serde(default)]
    pub loadout: AiLoadout,
    #[serde(default)]
    pub task: FighterTask,
    /// The base it took off from (object index) and that base's position: a CAP defends it.
    #[serde(default)]
    pub home: i32,
    #[serde(default)]
    pub anchor: (i32, i32),
    /// CAP: seconds without anything to engage.
    #[serde(default)]
    pub quiet: i32,
    /// Gun: frames left of a burst, or (negative) until the next.
    #[serde(default)]
    pub burst: i32,
    /// Shot down by the AI (else by the player), and reported.
    pub killed_by_ai: bool,
    pub reported: bool,
    /// The pilot who shot it down.
    #[serde(default)]
    pub killed_by: Option<u8>,
    /// The SAM radar (AAA unit) whose missile shot it down.
    #[serde(default)]
    pub killed_by_radar: Option<u16>,
    /// The weapon (type index) of the pilot who shot it down.
    #[serde(default)]
    pub killed_with: Option<i16>,
    /// Strike aircraft: the object it attacks (None once it has fired).
    #[serde(default)]
    pub strike: Option<i32>,
    /// SEAD: `strike` is an air defence radar (AAA unit), not an object.
    #[serde(default)]
    pub strike_aaa: bool,
    /// An attack drone: it is destroyed with its target.
    #[serde(default)]
    pub kamikaze: bool,
    /// A resupply helicopter's run.
    #[serde(default)]
    pub supply: Option<crate::supply::SupplyRun>,
    /// CAS: `strike` is the other side's ground unit (`Sim::units`) nearest its goal, picked
    /// when it is in reach.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strike_unit: bool,
    /// A strike or recon aircraft pressed by the enemy aircraft it watches (`target`): it
    /// turns to fight it off, then flies on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub defending: bool,
    /// Seconds it has fought off its enemy: after `DEFEND_MAX` it breaks off and flies on, and
    /// fights again only once that enemy has been `RELEASE` away.
    #[serde(default)]
    pub fought: i32,
    /// CAS: rocket passes left (0: the one pass of an older flight), and frames until it turns
    /// in for the next (flying out of the fight till then).
    #[serde(default)]
    pub passes: u8,
    #[serde(default)]
    pub pass_wait: i32,
    /// A fighter after the other side's aircraft with this campaign tag (a cargo flight): its
    /// goal follows it once it is up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hunt: Option<u32>,
    /// A strike aircraft out of guided weapons: it drops iron bombs, flying over its target.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub iron: bool,
    /// A pilot's wingman ([`crate::wingman`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wing: Option<crate::wingman::Wing>,
    /// A missile's flight ([`crate::strike_missiles`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missile: Option<crate::strike_missiles::StrikeMissile>,
    /// A bomber's missiles, fired at its goal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salvo: Option<crate::strike_missiles::Salvo>,
}

impl CampaignFlight {
    /// The missile its flight unit's record names (what the classic AI fires at a pilot): a
    /// fighter's first, none for the others (they never go for the pilots).
    pub(crate) fn classic_missile(&self) -> i32 {
        if self.role == Role::Fighter { self.loadout.stores[0].missile } else { 0 }
    }
}

/// A missile of the AI against an AI aircraft (metres, x east, y north, z up).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AiMissile {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub spec: i32,
    /// Flight unit it chases.
    pub target: usize,
    /// Speed (m/s) and turn rate (rad/s).
    pub speed: f64,
    pub turn: f64,
    pub ttl: i32,
    pub blue: bool,
    /// A strike aircraft's weapon: the object it flies at (`target` is then its launcher).
    #[serde(default)]
    pub ground: Option<usize>,
    /// `ground` is an air defence unit (AAA index), not an object: a SEAD aircraft's
    /// anti-radiation missile.
    #[serde(default)]
    pub ground_aaa: bool,
    /// An anti-radiation missile whose radar went silent had its chance to lose it, and lost
    /// it (it flies on straight, `station::arm_lost`).
    #[serde(default)]
    pub arm_checked: bool,
    #[serde(default)]
    pub arm_lost: bool,
    /// A SAM's missile: the radar (AAA unit) guiding it, credited with what it shoots down.
    #[serde(default)]
    pub radar: Option<u16>,
    /// Fired from a manned Patriot console: how it is guided, the radar (AAA unit) guiding it,
    /// and whether its target's countermeasures had their chance at it.
    #[serde(default)]
    pub guidance: Option<crate::station::Guidance>,
    #[serde(default)]
    pub station: Option<u16>,
    #[serde(default)]
    pub spoof_checked: bool,
    /// The Patriot (PAC-3) flies the realistic missile flight (`guidance`): motor, drag, the
    /// speed every turn costs, proportional navigation (in world units: east, south, up).
    #[serde(default)]
    pub flight: Option<Projectile>,
    /// A flare or chaff of its target's fooled it: it flies on, unguided.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub decoyed: bool,
    /// It has had its target in view, and has lost it since (flown past it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub seen: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lost: bool,
    /// Its own number among the campaign's missiles (`CampaignSim::launch`), for what follows
    /// it from frame to frame (the drawn missile and its smoke).
    #[serde(default)]
    pub id: u32,
    /// A ship's missile at a sea-skimming missile on its way at the fleet: the enemy
    /// projectile slot it flies at (`target` is unused).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sea: Option<u8>,
}

impl CampaignSim {
    /// A missile goes on its way, numbered ([`AiMissile::id`]).
    pub(crate) fn launch(&mut self, mut m: AiMissile) {
        m.id = self.missile_seq;
        self.missile_seq = self.missile_seq.wrapping_add(1);
        self.missiles.push(m);
    }
}

/// A point of a vehicle's frame (m: x right, y forward, z up) turned to `heading` (rad,
/// clockwise from north): metres east, north, up.
pub(crate) fn turned(p: [f64; 3], heading: f64) -> [f64; 3] {
    let (s, c) = heading.sin_cos();
    [p[0] * c + p[1] * s, p[1] * c - p[0] * s, p[2]]
}

/// A tracer of a gun firing at an AI aircraft.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AiShell {
    pub shell: Shell,
    pub target: usize,
    /// A manned Gepard's programmed airburst round (bursts at its time, sprays fragments).
    #[serde(default)]
    pub ahead: bool,
    /// A Gepard's round: the gun (AAA unit), credited with what it shoots down as a SAM
    /// radar is (its radar draws the enemy's SEAD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gun: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignSim {
    pub(crate) rng: Rng,
    /// Each object's radar type and shape as built (for repairs).
    pub(crate) original: Vec<(i32, i32)>,
    pub(crate) intel: Vec<bool>,
    /// Per flight unit: the campaign's aircraft.
    pub(crate) flights: Vec<Option<CampaignFlight>>,
    /// Per object: frames until a site may launch at an AI aircraft again.
    pub(crate) site_cool: Vec<i32>,
    /// Per AAA unit: friendly, and the flight unit it engages.
    pub(crate) aaa_blue: Vec<bool>,
    pub(crate) aaa_target: Vec<Option<usize>>,
    pub(crate) missiles: Vec<AiMissile>,
    /// The next missile's [`AiMissile::id`].
    #[serde(default)]
    pub(crate) missile_seq: u32,
    pub(crate) shells: Vec<AiShell>,
    /// Countermeasure and gun stores at the start (a respawn reloads them).
    pub(crate) stores_init: [i32; 4],
    pub(crate) gun_init: i32,
    /// The friendly air defence the players man, and its stocks.
    #[serde(default)]
    pub(crate) defence: crate::station::DefenceState,
    /// Convoys, and who sees which ground unit.
    #[serde(default)]
    pub(crate) ground: crate::ground::GroundState,
    /// The ground units (`Sim::units`) of a CAS flight's objective, by campaign tag: it fires
    /// at them first.
    #[serde(default)]
    pub(crate) cas_units: Vec<(u32, Vec<u16>)>,
    /// What the aircraft that landed brought back (the host takes it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) landed: Vec<crate::munitions::LandedLoad>,
    /// The enemy's SAM sites (per object) and guns (per AAA unit) fire from magazines.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) magazines: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) site_rounds: Vec<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) gun_rounds: Vec<i32>,
    /// Tanks and MANPADS teams each friendly place has beyond its usual garrison (an
    /// outnumbered friendly side's, `Sim::set_blue_garrison`).
    #[serde(default)]
    pub(crate) blue_garrison: u8,
    /// The friendly side's air picture ([`crate::air_picture`]).
    #[serde(default, skip_serializing_if = "crate::air_picture::AirPicture::is_empty")]
    pub(crate) air: crate::air_picture::AirPicture,
}

/// Metres (east, north, up) of a flight unit.
pub(crate) fn flight_metres(u: &FlightUnit) -> [f64; 3] {
    [u.wx as f64 * M_PER_WU, (0x10_0000 - u.wy) as f64 * M_PER_WU, u.alt.max(0) as f64 * M_PER_WU]
}

/// Seconds until something at `speed` (m/s) meets a target `to` away (m) that flies on at `tv`
/// (m/s); one it cannot catch is taken where it is in the time to where it is now.
fn meeting_secs(to: [f64; 3], tv: [f64; 3], speed: f64) -> f64 {
    let (a, b, c) = (dot(tv, tv) - speed * speed, dot(to, tv), dot(to, to));
    let direct = c.sqrt() / speed.max(1.0);
    if a >= -1.0 {
        return direct;
    }
    // |to + tv t| = speed t: the one root ahead.
    (-b - (b * b - a * c).sqrt()) / a
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(crate) fn mul(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn len(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// Radar horizon (map units) of a ground radar against a target at `alt_m` metres.
pub(crate) fn horizon(alt_m: f64) -> i32 {
    (4120.0 * (alt_m.max(0.0).sqrt() + 3.2) / M_PER_MAP) as i32
}

/// A single mission's escort: the tag the player flies under, its fighters' tags after it.
pub const ESCORT_TAG: u32 = 0xE5C0_0000;

impl Sim {
    pub(crate) fn init_campaign(&mut self, stores: [i32; 4], gun: i32) {
        // The mission's own aircraft are not used: the campaign launches its own.
        for (i, u) in self.flights.iter_mut().enumerate() {
            if i + 4 < self.mission_flights || i >= self.mission_flights {
                *u = FlightUnit::default();
            }
        }
        self.drones = None;
        self.pl.deadline = 0;
        let base = self.pl.targets[0].base;
        self.pl.targets = [TargetSlot { mission_type: 0, object: -1, base, code: 0 }; 2];
        self.campaign = Some(Box::new(self.campaign_state(stores, gun)));
        self.leave_world();
    }

    /// The campaign's bookkeeping, nothing launched yet.
    pub(crate) fn campaign_state(&self, stores: [i32; 4], gun: i32) -> CampaignSim {
        let n = self.objects.len();
        let seed = self.rng.hold ^ 0xCA4D_A1A1;
        CampaignSim {
            rng: Rng::new(seed),
            original: self.objects.iter().map(|o| (o.unit_type, o.shape)).collect(),
            intel: vec![false; n],
            flights: vec![None; self.flights.len()],
            site_cool: vec![0; n],
            aaa_blue: Vec::new(),
            aaa_target: Vec::new(),
            missiles: Vec::new(),
            missile_seq: 0,
            shells: Vec::new(),
            stores_init: stores,
            gun_init: gun,
            defence: Default::default(),
            ground: Default::default(),
            cas_units: Vec::new(),
            landed: Vec::new(),
            magazines: false,
            site_rounds: Vec::new(),
            gun_rounds: Vec::new(),
            blue_garrison: 0,
            air: Default::default(),
        }
    }

    /// A single mission's fighter escort: `n` friendly fighters take off from the player's
    /// base after him and follow him once he is up (the campaign's AI flights, hosted by its
    /// bookkeeping without making the mission a campaign).
    pub(crate) fn launch_escorts(&mut self, n: u8, stores: [i32; 4], gun: i32) {
        if n == 0 || self.opts.campaign {
            return;
        }
        if self.campaign.is_none() {
            self.campaign = Some(Box::new(self.campaign_state(stores, gun)));
        }
        let base = self.pl.targets[0].base;
        let Some(o) = usize::try_from(base).ok().and_then(|b| self.objects.get(b)).copied() else {
            return;
        };
        for k in 0..n as u32 {
            let i = self.spawn_fighter(
                base as usize,
                o.x,
                o.y,
                ESCORT_TAG + 1 + k,
                true,
                FighterTask::Patrol,
            );
            // Fuel for the whole mission (tankers on the way): the longest the timer runs.
            self.flights[i].timer = 0x7FFF;
            self.set_hunt(ESCORT_TAG + 1 + k, ESCORT_TAG);
        }
        let id = self.pl.id;
        self.set_cargo_tag(id, Some(ESCORT_TAG));
    }

    /// The active pilot is not in the world (campaign, between sorties).
    pub fn player_absent(&self) -> bool {
        self.opts.campaign && self.pl.absent
    }

    /// Pilot `id` is not in the world.
    pub fn pilot_absent(&self, id: u8) -> bool {
        let p = self.pilot_ref(id as usize);
        p.id != id || p.absent
    }

    /// The campaign (None in a single mission, even one hosting an escort's AI flights).
    pub fn campaign(&self) -> Option<&CampaignSim> {
        self.campaign.as_deref().filter(|_| self.opts.campaign)
    }

    /// The active pilot leaves the world: what was after him is called off.
    pub(crate) fn leave_world(&mut self) {
        let me = self.pl.id;
        self.pl.absent = true;
        let alone = self.present().is_empty();
        for s in Self::own_slots() {
            self.proj[s] = Projectile::default();
        }
        for s in 0..ENEMY_SLOTS {
            if alone || self.proj_pilot[s] == me {
                self.proj[s] = Projectile::default();
            }
        }
        let nb = if alone { self.bullets.len() } else { self.n_bullets };
        for b in self.bullets[..nb].iter_mut() {
            *b = Bullet::default();
        }
        if alone {
            self.alarm_timer = 0;
            self.aaa_shells.clear();
        } else {
            self.aaa_shells.retain(|s| s.pilot != me);
        }
        for (i, o) in self.objects.iter_mut().enumerate().take(self.ground_units) {
            if !alone && self.site_pilot.get(i).is_some_and(|&k| k == me) {
                o.flags &= !(oflags::PAINTED | oflags::TRACKING);
            }
        }
        self.pl.air_lock = -1;
        self.pl.gnd_lock = -1;
        self.pl.pilot_lock = None;
        self.end_csar();
        self.pl.eject = 0;
        self.pl.threat_count = 0;
        self.pl.tracking = 0;
        self.pl.egr = None;
        self.pl.ear = None;
        self.pl.arc = None;
        self.pl.aaa_track = None;
    }

    /// Campaign: ends the player's sortie from outside (abort, or the flight model's crash) with
    /// the mission outcome codes; nothing if he is not flying.
    pub fn end_sortie(&mut self, outcome: u8) {
        self.end_sortie_pilot(self.pl.id, outcome);
    }

    /// Campaign: ends pilot `id`'s sortie from outside.
    pub fn end_sortie_pilot(&mut self, id: u8, outcome: u8) {
        let back = self.pl.id as usize;
        self.activate(id as usize);
        if self.opts.campaign && self.pl.id == id && !self.player_absent() {
            let e = MissionEnd {
                outcome,
                landing_type: self.pl.landing_type,
                map_x: self.pl.p.mx,
                map_y: self.pl.p.my,
                damage: self.pl.damage,
                hits: self.pl.hits,
            };
            self.crash_site(outcome);
            self.emit(SimEvent::SortieEnded(e));
            self.leave_world();
        }
        self.activate(back);
    }

    /// Campaign `finalize`: the sortie ends, the simulation goes on.
    pub(crate) fn finalize_sortie(&mut self, e: MissionEnd) {
        self.log_event(8, 0);
        self.crash_site(e.outcome);
        self.emit(SimEvent::SortieEnded(e));
        self.leave_world();
    }

    /// A pilot who crashed into the ground (outcomes 1, 2) without ejecting leaves a burning
    /// wreck everyone sees, from the next step (one blown up in the air has had his explosion).
    fn crash_site(&mut self, outcome: u8) {
        let p = self.pl.p;
        if matches!(outcome, 1 | 2) && self.pl.eject == 0 && p.alt < CRASH_SITE_ALT {
            self.crash_sites.push((p.mx, p.my));
        }
    }

    /// Campaign: pilot `id` in the air takes another objective (mission type and object, as
    /// [`Sim::respawn_pilot`]); his home base stays.
    pub fn set_pilot_target(&mut self, id: u8, objective: Option<(i32, usize)>) {
        let was = self.pl.id;
        self.activate(id as usize);
        let t = &mut self.pl.targets[0];
        t.mission_type = objective.map_or(0, |o| o.0);
        t.object = objective.map_or(-1, |o| o.1 as i32);
        self.activate(was as usize);
    }

    /// Campaign: a new sortie from base object `base` with the objective (mission type 1
    /// photo or 2 destroy, object) in the primary slot. Returns the start state for the flight
    /// model.
    pub fn respawn_player(&mut self, base: usize, objective: Option<(i32, usize)>) -> PlayerState {
        let airframe = Airframe {
            lockheed: self.pl.lockheed,
            external_stores: self.pl.external_stores,
            helicopter: self.pl.helicopter,
            gunship: self.pl.gunship,
            humvee: self.pl.humvee,
            tornado: self.pl.tornado,
            a10: self.pl.a10,
            comanche: self.pl.comanche,
            harrier: self.pl.harrier,
            kiowa: self.pl.kiowa,
            chinook: self.pl.chinook,
            raptor: self.pl.raptor,
            galaxy: self.pl.galaxy,
            spectre: self.pl.spectre,
            apache: self.pl.apache,
            seahawk: self.pl.seahawk,
            hornet: self.pl.hornet,
            growler: self.pl.growler,
            intruder: self.pl.intruder,
            tomcat: self.pl.tomcat,
            aardvark: self.pl.aardvark,
            phantom: self.pl.phantom,
            strike_eagle: self.pl.strike_eagle,
            lightning: self.pl.lightning,
            rafale: self.pl.rafale,
            typhoon: self.pl.typhoon,
        };
        self.respawn_pilot(self.pl.id, base, objective, airframe)
    }

    /// Campaign: pilot `id`'s new sortie (as [`Sim::respawn_player`]) in an aircraft with or
    /// without a cannon (the real F-117A), with its weapons in a bay or outside, or a helicopter.
    pub fn respawn_pilot(
        &mut self,
        id: u8,
        base: usize,
        objective: Option<(i32, usize)>,
        airframe: Airframe,
    ) -> PlayerState {
        let Airframe {
            lockheed,
            external_stores,
            helicopter,
            gunship,
            humvee,
            tornado,
            a10,
            comanche,
            harrier,
            kiowa,
            chinook,
            raptor,
            galaxy,
            spectre,
            apache,
            seahawk,
            hornet,
            growler,
            intruder,
            tomcat,
            aardvark,
            phantom,
            strike_eagle,
            lightning,
            rafale,
            typhoon,
        } = airframe;
        if !self.opts.campaign {
            return self.start_state();
        }
        if id as usize >= self.pilot_count() {
            self.add_pilot(id);
        }
        let back = self.pl.id as usize;
        self.activate(id as usize);
        let Some(c) = &self.campaign else { return self.start_state() };
        let (stores, gun) = (c.stores_init, c.gun_init);
        self.pl.absent = false;
        self.pl.lockheed = lockheed;
        self.pl.external_stores = external_stores;
        self.pl.helicopter = helicopter;
        self.pl.gunship = gunship;
        self.pl.humvee = humvee;
        self.pl.tornado = tornado;
        self.pl.a10 = a10;
        self.pl.comanche = comanche;
        self.pl.harrier = harrier;
        self.pl.kiowa = kiowa;
        self.pl.chinook = chinook;
        self.pl.raptor = raptor;
        self.pl.galaxy = galaxy;
        self.pl.spectre = spectre;
        self.pl.apache = apache;
        self.pl.seahawk = seahawk;
        self.pl.hornet = hornet;
        self.pl.growler = growler;
        self.pl.intruder = intruder;
        self.pl.tomcat = tomcat;
        self.pl.aardvark = aardvark;
        self.pl.phantom = phantom;
        self.pl.strike_eagle = strike_eagle;
        self.pl.lightning = lightning;
        self.pl.rafale = rafale;
        self.pl.typhoon = typhoon;
        self.pl.cargo_tag = None;
        self.pl.unload = [0; 2];
        self.pl.damage = 0;
        self.pl.hits = 2;
        self.pl.control_fault = ControlFault::default();
        self.pl.fire_frames = 0;
        self.pl.breakup_frames = 0;
        self.pl.irj_heat = 0;
        self.pl.stores = stores;
        self.pl.gun_ammo = gun;
        self.pl.load_side_guns();
        self.pl.gun_firing = false;
        // Bay jets start with their doors shut, whatever the last sortie left them at.
        self.pl.pflags = 0;
        self.pl.bay_req = false;
        self.pl.bay_pending = false;
        self.pl.bay_close = 0;
        self.pl.door_anim = 0;
        if self.pl.doors_always_open() {
            self.pl.bay_req = true;
            self.pl.door_anim = 2;
            self.pl.pflags |= pflags::BAY_OPEN;
        }
        self.pl.eject = 0;
        self.pl.chute = (0, 0, 0);
        self.pl.landing_type = 1;
        self.pl.armed_landing = 0;
        self.pl.corridor = true;
        self.pl.photo_timer = 0;
        self.pl.photo_frames = 0;
        self.pl.sigint = crate::sigint::Collector::default();
        self.pl.cue_timers = [0; 2];
        self.pl.waypoint = 0;
        self.pl.targeting = TargetingState::default();
        self.pl.target_hold = false;
        self.wreck = Wreck::default();
        self.smoke_src = -1;
        self.pl.cms = [Countermeasure::default(); 4];
        self.pl.log.clear();
        self.pl.targets = [
            TargetSlot {
                mission_type: objective.map_or(0, |o| o.0),
                object: objective.map_or(-1, |o| o.1 as i32),
                base: base as i32,
                code: 0,
            },
            TargetSlot { mission_type: 0, object: -1, base: base as i32, code: 0 },
        ];
        self.leave_world();
        self.pl.absent = false;
        let st = self.start_state();
        self.pl.on_ground = true;
        self.pl.prev_on_ground = true;
        self.pl.last_input = st.clone();
        self.activate(back);
        st
    }

    /// Campaign: rearm and refuel on a friendly base (the game refuels the flight model).
    pub fn rearm(&mut self, stations: &[(i32, i32)]) {
        self.rearm_pilot(self.pl.id, stations);
    }

    /// Campaign: pilot `id` rearms.
    pub fn rearm_pilot(&mut self, id: u8, stations: &[(i32, i32)]) {
        let back = self.pl.id as usize;
        self.activate(id as usize);
        if let Some(c) = &self.campaign {
            self.pl.stores = c.stores_init;
            self.pl.gun_ammo = c.gun_init;
        }
        self.pl.load_side_guns();
        self.pl.damage = 0;
        self.pl.hits = 2;
        self.pl.control_fault = ControlFault::default();
        self.set_loadout(stations);
        self.pl.armed_landing = 0;
        self.emit(SimEvent::Resupplied);
        self.activate(back);
    }

    /// Pilot `id`'s stores (as [`Sim::set_loadout`]) and the selected station.
    pub fn set_pilot_loadout(&mut self, id: u8, stations: &[(i32, i32)], select: usize) {
        let back = self.pl.id as usize;
        self.activate(id as usize);
        self.set_loadout(stations);
        self.select_bay(select);
        self.activate(back);
    }

    /// Campaign: who holds object `i` (cities, airfields).
    pub fn set_side(&mut self, i: usize, friendly: bool, neutral: bool) {
        let Some(o) = self.objects.get_mut(i) else { return };
        o.flags &= !(oflags::FRIENDLY | oflags::NEUTRAL);
        if friendly {
            o.flags |= oflags::FRIENDLY;
        } else if neutral {
            o.flags |= oflags::NEUTRAL;
        }
        if self.traffic_base == i as i32 {
            self.traffic_base = -1;
        }
    }

    /// Campaign: object `i` is intact again (repaired, or taken over), with its tile object.
    pub fn restore_object(&mut self, i: usize) {
        let Some(&(unit_type, shape)) = self.campaign.as_ref().and_then(|c| c.original.get(i))
        else {
            return;
        };
        let o = self.objects[i];
        if o.flags & oflags::DESTROYED == 0 {
            return;
        }
        self.objects[i].flags &= !(oflags::DESTROYED | oflags::PAINTED | oflags::TRACKING);
        self.objects[i].unit_type = unit_type;
        self.objects[i].shape = shape;
        self.display_shape[i] = shape;
        self.destroyed_at.retain(|&p| p != (o.x, o.y));
        if let Some(k) = self.object_tile_damage(i) {
            let d = self.tile_damage.remove(k);
            self.emit(SimEvent::TileRestored(d));
        }
    }

    /// The damage entry of the tile object that is world object `i`: the one standing on its
    /// map point. (Not the nearest-tile search's: rubble is no target, so that passed a site's
    /// rubble by for a launcher round it, and a repaired SAM site stayed rubble.)
    fn object_tile_damage(&self, i: usize) -> Option<usize> {
        let o = self.objects.get(i)?;
        let at = [o.x as f64 * M_PER_MAP, (0x8000 - o.y) as f64 * M_PER_MAP];
        self.tile_damage
            .iter()
            .enumerate()
            .filter_map(|(k, t)| {
                let p = self.tile_metres(t)?;
                Some((k, (p[0] - at[0]).hypot(p[1] - at[1])))
            })
            // (The object's map point is its tile's, rounded to a map unit.)
            .filter(|&(_, d)| d < 2.0 * M_PER_MAP)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }

    /// Campaign: object `i` is gone for good (the defences of a place taken over).
    pub fn remove_object(&mut self, i: usize) {
        if i < 3 || i >= self.objects.len() || self.objects[i].flags & oflags::DESTROYED != 0 {
            return;
        }
        let o = self.objects[i];
        self.objects[i].flags |= oflags::DESTROYED;
        self.objects[i].unit_type = 0;
        let shape = self.wreck_shape(i as i32);
        self.display_shape[i] = shape;
        self.destroyed_at.push((o.x, o.y));
        self.emit(SimEvent::GroundDestroyed { object: i, shape, by: None });
        if self.tiles.is_some()
            && let Some(t) = self.find_nearest_tile(o.x << 5, (0x8000 - o.y) << 5)
        {
            self.set_tile_shape(t, shape);
        }
    }

    /// Campaign: recon intelligence on object `i`.
    pub fn set_intel(&mut self, i: usize, on: bool) {
        if let Some(v) = self.campaign.as_mut().and_then(|c| c.intel.get_mut(i)) {
            *v = on;
        }
    }

    pub fn has_intel(&self, i: usize) -> bool {
        self.campaign.as_ref().is_some_and(|c| c.intel.get(i).copied().unwrap_or(false))
    }

    /// How far enemy SAM site `i` launches at the friendly aircraft (map units): its missile's
    /// lock range, less once reconned (`campaign_acquire`).
    pub fn site_engage_reach(&self, i: usize) -> i32 {
        let o = self.objects[i];
        (self.site_lock_range(o.unit_type) << 6) * self.detection_tenths(i) / 10
    }

    /// Detection range factor of site `i` in tenths (10 = as built).
    pub(crate) fn detection_tenths(&self, i: usize) -> i32 {
        if self.has_intel(i) { INTEL_DETECTION } else { 10 }
    }

    /// Campaign: low-level air defences around a place. Enemy places get the guns and MANPADS
    /// of `SimOptions::air_defence`; friendly ones Gepards at airfields (a player can man them)
    /// and Stinger teams. Replaces the other side's guns there, in the wrecks' slots (the list
    /// does not grow with every capture until it is full and new units are cut off).
    /// Campaign: each friendly place's garrison gets `extra` more tanks and MANPADS teams from
    /// now on (its side outnumbered in the theater).
    pub fn set_blue_garrison(&mut self, extra: u8) {
        if let Some(c) = self.campaign.as_mut() {
            c.blue_garrison = extra;
        }
    }

    pub fn place_defences(&mut self, x: i32, y: i32, airfield: bool, blue: bool) {
        let Some(mut c) = self.campaign.take() else { return };
        let extra = if blue { c.blue_garrison as usize } else { 0 };
        let mut rng = c.rng;
        c.aaa_blue.resize(self.units.len(), false);
        c.aaa_target.resize(self.units.len(), None);
        c.ground.convoy_of.resize(self.units.len(), 0);
        // A convoy on the move is not part of the place (it may be the one that took it).
        let convoys: Vec<u32> = c.ground.convoys.iter().map(|v| v.tag).collect();
        let moving = |k: usize| convoys.contains(&c.ground.convoy_of[k]);
        for (k, u) in self.units.iter_mut().enumerate() {
            if !u.destroyed
                && c.aaa_blue[k] != blue
                && !moving(k)
                && approx(u.x - x, u.y - y) < 0x180
            {
                u.destroyed = true;
                u.burst = 0;
            }
        }
        // The wrecks here make room (not one a player still mans).
        let mut free: Vec<usize> = (0..self.units.len())
            .filter(|&k| {
                let u = &self.units[k];
                u.destroyed
                    && !moving(k)
                    && approx(u.x - x, u.y - y) < 0x180
                    && !c.defence.stations.iter().any(|s| s.unit as usize == k)
            })
            .rev()
            .collect();
        let war = self.roe;
        // A town's defenders round its edge, else round the place.
        let town = self.town_ring(x, y);
        let around = |lo, hi| town.unwrap_or((x, y, lo, hi));
        let water = self.water.clone();
        let span = self.span;
        let fielder = self.fielder(blue);
        let (tank, ifv) = self.garrison_kinds(blue);
        let mut put = |kind, spot: Option<(i32, i32, f64)>| {
            let Some((x, y, t)) = spot else { return };
            let Some(kind) = fielder.kind(kind) else { return };
            let (x, y) = crate::aaa::free_cell(&self.units, &water, span, (x, y));
            let mut unit = GroundUnit {
                kind,
                x,
                y,
                destroyed: false,
                tracking: false,
                aim_az: t as f32,
                aim_el: 0.3,
                burst: 0,
                cooldown: 0,
                rounds: crate::station::gun_rounds(kind),
                fine: None,
                gone: false,
                cut: 0,
            };
            // Armour faces out, its gun level.
            if kind.armour() {
                let [e, n] = crate::ground::metres_of(unit.x, unit.y);
                unit.fine = Some(Fine { e: e, n: n, heading: t as f32 });
                unit.aim_el = 0.0;
            }
            match free.pop() {
                Some(k) => {
                    self.units[k] = unit;
                    c.aaa_blue[k] = blue;
                    c.aaa_target[k] = None;
                    c.ground.convoy_of[k] = 0;
                    if let Some(s) = c.defence.stock.get_mut(k) {
                        *s = crate::station::initial_stock(kind);
                    }
                    if let Some(r) = c.defence.refill.get_mut(k) {
                        *r = 0.0;
                    }
                }
                None if self.units.len() < MAX_UNITS => {
                    self.units.push(unit);
                    c.aaa_blue.push(blue);
                    c.ground.convoy_of.push(0);
                }
                None => {}
            }
        };
        let spot = |rng: &mut Rng, x: i32, y: i32, lo: i32, hi: i32| {
            crate::aaa::ring_spot(rng, &water, span, (x, y), lo, hi)
        };
        // A town's MANPADS and guns together in a sandbagged position on its edge.
        let mut position = crate::aaa::Positions::default();
        match (blue, airfield) {
            (false, true) => {
                for _ in 0..1 + rng.random(war + 1) {
                    put(GroundKind::Zsu, spot(&mut rng, x, y, 26, 90));
                }
                if war > 0 {
                    let (bx, by) = (x + rng.random(120) - 60, y + rng.random(120) - 60);
                    let kind = fielder.flak_battery(bx, by);
                    for _ in 0..fielder.battery_guns(kind, 2 + rng.random(3)) {
                        put(kind, spot(&mut rng, bx, by, 3, 8));
                    }
                    if let Some(radar) = fielder.battery_director(kind) {
                        put(radar, spot(&mut rng, bx, by, 11, 16));
                    }
                }
                put(GroundKind::Manpads, spot(&mut rng, x, y, 15, 80));
                // An SA-9 or SA-13, in the eras that field one (no spot drawn otherwise).
                let ir = crate::aaa::ir_sam_vehicle(x, y);
                if fielder.kind(ir).is_some() {
                    put(ir, spot(&mut rng, x, y, 26, 90));
                }
            }
            (false, false) => {
                let (tx, ty, lo, hi) = around(15, 80);
                for _ in 0..1 + rng.random(war + 1) {
                    let cell = position.next(&mut rng, &water, span, (tx, ty), lo, hi);
                    put(GroundKind::Manpads, cell);
                }
                if rng.random(3) < war {
                    let cell = position.next(&mut rng, &water, span, (tx, ty), lo, hi);
                    put(GroundKind::Zsu, cell);
                }
                // A town's SA-9 or SA-13 now and then, in the eras that field one (no draw
                // otherwise).
                if town.is_some()
                    && fielder.kind(crate::aaa::ir_sam_vehicle(tx, ty)).is_some()
                    && rng.random(2) == 0
                {
                    put(crate::aaa::ir_sam_vehicle(tx, ty), spot(&mut rng, tx, ty, lo, hi));
                }
            }
            (true, true) => {
                for _ in 0..2 {
                    put(GroundKind::Gepard, spot(&mut rng, x, y, 26, 90));
                    put(GroundKind::Manpads, spot(&mut rng, x, y, 15, 80));
                }
                // A Chaparral beside them in the years it served (no spot drawn otherwise: the
                // other eras' placements stay as they were).
                if fielder.kind(GroundKind::Chaparral) == Some(GroundKind::Chaparral) {
                    put(GroundKind::Chaparral, spot(&mut rng, x, y, 26, 90));
                }
            }
            (true, false) => {
                let (tx, ty, lo, hi) = around(15, 60);
                let cell = position.next(&mut rng, &water, span, (tx, ty), lo, hi);
                put(GroundKind::Manpads, cell);
            }
        }
        // The garrison: two tanks (three at an airfield) and an infantry fighting vehicle, and
        // an outnumbered side's more tanks and MANPADS teams.
        let (tx, ty, lo, hi) = around(25, 80);
        for kind in [tank, tank, ifv].into_iter().chain(airfield.then_some(tank)) {
            put(kind, spot(&mut rng, tx, ty, lo, hi));
        }
        for _ in 0..extra {
            put(tank, spot(&mut rng, tx, ty, lo, hi));
            put(GroundKind::Manpads, spot(&mut rng, x, y, 15, 80));
        }
        c.rng = rng;
        c.aaa_target.resize(self.units.len(), None);
        self.campaign = Some(c);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
    }

    /// Campaign: a side took the place at (x, y) with its armour: the vehicles of its convoys
    /// that ended there leave the world (no wrecks; the place's garrison of
    /// [`Sim::place_defences`] takes over in their slots).
    pub fn convoys_hand_over(&mut self, x: i32, y: i32, blue: bool) {
        let Some(c) = self.campaign.as_ref() else { return };
        let moving: Vec<u32> = c.ground.convoys.iter().map(|v| v.tag).collect();
        let leave: Vec<usize> = (0..self.units.len())
            .filter(|&k| {
                let u = &self.units[k];
                let tag = c.ground.convoy_of.get(k).copied().unwrap_or(0);
                !u.destroyed
                    && tag != 0
                    && !moving.contains(&tag)
                    && c.aaa_blue.get(k).copied().unwrap_or(false) == blue
                    && approx(u.x - x, u.y - y) < 0x180
                    && self.manned_by(k).is_none()
            })
            .collect();
        for k in leave {
            let u = &mut self.units[k];
            u.destroyed = true;
            u.gone = true;
            u.burst = 0;
            u.tracking = false;
        }
    }

    /// Campaign: an enemy forward battery at (x, y): two Shilkas, an S-60 battery, a MANPADS
    /// team and in the eras that field one an SA-9 or SA-13, all within 80 map units of it.
    pub fn place_battery(&mut self, x: i32, y: i32) {
        let Some(mut c) = self.campaign.take() else { return };
        if self.units.len() + 8 <= MAX_UNITS {
            let mut rng = c.rng;
            let water = self.water.clone();
            let span = self.span;
            let fielder = self.fielder(false);
            let mut add = |rng: &mut Rng, kind, x: i32, y: i32, lo: i32, hi: i32| {
                let Some((x, y, t)) = crate::aaa::ring_spot(rng, &water, span, (x, y), lo, hi)
                else {
                    return;
                };
                let Some(kind) = fielder.kind(kind) else { return };
                // A KS-19 battery's two more guns and its radar may not all fit.
                if self.units.len() >= MAX_UNITS {
                    return;
                }
                let (x, y) = crate::aaa::free_cell(&self.units, &water, span, (x, y));
                self.units.push(GroundUnit {
                    kind,
                    x,
                    y,
                    aim_az: t as f32,
                    aim_el: 0.3,
                    ..Default::default()
                });
            };
            for _ in 0..2 {
                add(&mut rng, GroundKind::Zsu, x, y, 10, 50);
            }
            let (bx, by) = (x + rng.random(60) - 30, y + rng.random(60) - 30);
            let kind = fielder.flak_battery(bx, by);
            for _ in 0..fielder.battery_guns(kind, 2 + rng.random(2)) {
                add(&mut rng, kind, bx, by, 3, 8);
            }
            if let Some(radar) = fielder.battery_director(kind) {
                add(&mut rng, radar, bx, by, 11, 16);
            }
            add(&mut rng, GroundKind::Manpads, x, y, 15, 60);
            let ir = crate::aaa::ir_sam_vehicle(x, y);
            if fielder.kind(ir).is_some() {
                add(&mut rng, ir, x, y, 15, 60);
            }
            c.aaa_blue.resize(self.units.len(), false);
            c.aaa_target.resize(self.units.len(), None);
            c.rng = rng;
        }
        self.campaign = Some(c);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
    }

    /// Campaign: `n` of a side's live guns and MANPADS teams around a place are wrecks (lost
    /// before the simulation was built).
    pub fn wreck_defences(&mut self, x: i32, y: i32, blue: bool, n: usize) {
        let Some(c) = self.campaign.as_ref() else { return };
        let mut mine: Vec<usize> = (0..self.units.len())
            .filter(|&k| c.aaa_blue.get(k).copied().unwrap_or(false) == blue)
            .filter(|&k| !self.units[k].kind.unarmed())
            .filter(|&k| {
                !self.units[k].destroyed && approx(self.units[k].x - x, self.units[k].y - y) < 0x180
            })
            .collect();
        // A friendly airfield keeps one Gepard whatever it lost (the players' to man).
        if blue && let Some(i) = mine.iter().position(|&k| self.units[k].kind.blue_gun()) {
            mine.remove(i);
        }
        for k in mine.into_iter().rev().take(n) {
            self.units[k].destroyed = true;
            self.units[k].burst = 0;
        }
    }

    /// Campaign: `n` of the armour of a side's garrison of a place are wrecks (lost before the
    /// simulation was built).
    pub fn wreck_armour(&mut self, x: i32, y: i32, blue: bool, n: usize) {
        let mine = self.garrison(x, y, blue, false);
        for k in mine.into_iter().rev().take(n) {
            self.units[k].destroyed = true;
        }
    }

    /// Campaign: one of the destroyed armour of a side's garrison of a place is replaced.
    pub fn restore_armour(&mut self, x: i32, y: i32, blue: bool) {
        if let Some(&k) = self.garrison(x, y, blue, true).first() {
            self.units[k].destroyed = false;
            self.units[k].cooldown = 0;
        }
    }

    /// The armour of a side's garrison of the place at (x, y), destroyed or live (not a
    /// convoy's).
    fn garrison(&self, x: i32, y: i32, blue: bool, destroyed: bool) -> Vec<usize> {
        let Some(c) = self.campaign.as_ref() else { return Vec::new() };
        (0..self.units.len())
            .filter(|&k| {
                let u = &self.units[k];
                c.aaa_blue.get(k).copied().unwrap_or(false) == blue
                    && u.kind.armour()
                    && u.destroyed == destroyed
                    && !u.gone
                    && c.ground.convoy_of.get(k).copied().unwrap_or(0) == 0
                    && approx(u.x - x, u.y - y) < 0x180
            })
            .collect()
    }

    /// Campaign: one of a side's destroyed guns or MANPADS teams around a place is replaced.
    pub fn restore_defence(&mut self, x: i32, y: i32, blue: bool) {
        let Some(c) = self.campaign.as_ref() else { return };
        let k = (0..self.units.len()).find(|&k| {
            let u = &self.units[k];
            c.aaa_blue.get(k).copied().unwrap_or(false) == blue
                && !u.kind.unarmed()
                && u.destroyed
                && !u.gone
                && approx(u.x - x, u.y - y) < 0x180
        });
        if let Some(k) = k {
            let u = &mut self.units[k];
            u.destroyed = false;
            u.tracking = false;
            if u.kind.blue_gun() || u.kind.sam_vehicle() {
                u.rounds = crate::station::gun_rounds(u.kind);
            }
            u.cooldown = 0;
            u.burst = 0;
        }
    }

    /// Campaign: the friendly missile battery whose radar stands at (x, y) is back in action:
    /// its destroyed radar and launchers stand again, the launchers full.
    pub fn restore_battery(&mut self, x: i32, y: i32) {
        let Some(c) = self.campaign.as_ref() else { return };
        for k in 0..self.units.len() {
            let u = &mut self.units[k];
            if !c.aaa_blue.get(k).copied().unwrap_or(false)
                || u.kind.battery().is_none()
                || !u.destroyed
                || u.gone
                || approx(u.x - x, u.y - y) >= 0x30
            {
                continue;
            }
            u.destroyed = false;
            u.tracking = false;
            u.cooldown = 0;
            u.burst = 0;
            if let Some(b) = u.kind.battery_launcher() {
                u.rounds = b.rounds();
            }
        }
    }

    /// Campaign: a friendly Patriot battery at (x, y): its radar and three launchers around it.
    pub fn place_patriot(&mut self, x: i32, y: i32) {
        self.place_sam_battery(SamBattery::Patriot, x, y);
    }

    /// Campaign: a friendly NASAMS battery at (x, y): its Sentinel radar and three launchers
    /// around it.
    pub fn place_nasams(&mut self, x: i32, y: i32) {
        self.place_sam_battery(SamBattery::Nasams, x, y);
    }

    /// Campaign: a friendly missile battery at (x, y): its radar and three launchers around it.
    pub fn place_sam_battery(&mut self, b: SamBattery, x: i32, y: i32) {
        // The era's battery (a Hawk for a Patriot before its time).
        let Some(b) = self.fielder(true).kind(b.radar()).and_then(|k| k.battery_radar()) else {
            return;
        };
        let Some(mut c) = self.campaign.take() else { return };
        if self.units.len() + 4 <= MAX_UNITS {
            c.aaa_blue.resize(self.units.len(), false);
            let mut rng = c.rng;
            let facing = rng.random(0x4000) as f32 * 4.0 / 65536.0 * std::f32::consts::TAU;
            let unit = |kind: GroundKind, x: i32, y: i32| GroundUnit {
                kind,
                x: self.span.clamp_x(x, 0x40),
                y: self.span.clamp_y(y, 0x40),
                aim_az: facing,
                aim_el: b.elevation(),
                rounds: if kind == b.launcher() { b.rounds() } else { 0 },
                ..Default::default()
            };
            self.units.push(unit(b.radar(), x, y));
            for k in 0..3 {
                let t = facing as f64 + (k as f64 - 1.0) * 1.2 + std::f64::consts::PI;
                let r = (10 + rng.random(16)) as f64;
                let (lx, ly) = (x + (t.sin() * r) as i32, y - (t.cos() * r) as i32);
                self.units.push(unit(b.launcher(), lx, ly));
            }
            c.aaa_blue.resize(self.units.len(), true);
            c.aaa_target.resize(self.units.len(), None);
            c.rng = rng;
        }
        self.campaign = Some(c);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
    }

    /// Campaign: a friendly Gepard at (x, y) (a new site the players supplied).
    pub fn place_gepard(&mut self, x: i32, y: i32) {
        // The era's gun (an M163 before the Gepard's time).
        let Some(kind) = self.fielder(true).kind(GroundKind::Gepard) else {
            return;
        };
        let Some(mut c) = self.campaign.take() else { return };
        if self.units.len() < MAX_UNITS {
            c.aaa_blue.resize(self.units.len(), false);
            let facing = c.rng.random(0x4000) as f32 * 4.0 / 65536.0 * std::f32::consts::TAU;
            self.units.push(GroundUnit {
                kind,
                x: self.span.clamp_x(x, 0x40),
                y: self.span.clamp_y(y, 0x40),
                aim_az: facing,
                aim_el: 0.3,
                rounds: crate::station::gun_rounds(kind),
                ..Default::default()
            });
            c.aaa_blue.resize(self.units.len(), true);
            c.aaa_target.resize(self.units.len(), None);
        }
        self.campaign = Some(c);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
    }

    /// Campaign: a friendly Chaparral at (x, y) (a new site the players supplied); the era's
    /// gun in its place where it does not serve.
    pub fn place_chaparral(&mut self, x: i32, y: i32) {
        let Some(kind) = self.fielder(true).kind(GroundKind::Chaparral) else {
            return;
        };
        let Some(mut c) = self.campaign.take() else { return };
        if self.units.len() < MAX_UNITS {
            c.aaa_blue.resize(self.units.len(), false);
            let facing = c.rng.random(0x4000) as f32 * 4.0 / 65536.0 * std::f32::consts::TAU;
            let [e, n] =
                crate::ground::metres_of(self.span.clamp_x(x, 0x40), self.span.clamp_y(y, 0x40));
            self.units.push(GroundUnit {
                kind,
                x: self.span.clamp_x(x, 0x40),
                y: self.span.clamp_y(y, 0x40),
                aim_az: facing,
                aim_el: if kind.sam_vehicle() { 0.0 } else { 0.3 },
                rounds: crate::station::gun_rounds(kind),
                // The Chaparral's hull points the way its rails rest.
                fine: kind.sam_vehicle().then_some(Fine { e: e, n: n, heading: facing }),
                ..Default::default()
            });
            c.aaa_blue.resize(self.units.len(), true);
            c.aaa_target.resize(self.units.len(), None);
        }
        self.campaign = Some(c);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
    }

    /// Campaign: a friendly drone command center at (x, y) (a new site the players supplied),
    /// its launch ramp facing a random way.
    pub fn place_drone_center(&mut self, x: i32, y: i32) {
        let Some(mut c) = self.campaign.take() else { return };
        if self.units.len() < MAX_UNITS {
            c.aaa_blue.resize(self.units.len(), false);
            let facing = c.rng.random(0x4000) as f32 * 4.0 / 65536.0 * std::f32::consts::TAU;
            self.units.push(GroundUnit {
                kind: GroundKind::DroneCenter,
                x: self.span.clamp_x(x, 0x40),
                y: self.span.clamp_y(y, 0x40),
                aim_az: facing,
                ..Default::default()
            });
            c.aaa_blue.resize(self.units.len(), true);
            c.aaa_target.resize(self.units.len(), None);
        }
        self.campaign = Some(c);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
    }

    /// Campaign: a strategic facility's building of `kind` (a [`GroundKind::structure`]) of a
    /// side at (x, y), facing `heading` (rad, clockwise from north); its unit, None when the
    /// world is full.
    pub fn place_structure(
        &mut self,
        kind: GroundKind,
        x: i32,
        y: i32,
        blue: bool,
        heading: f32,
    ) -> Option<usize> {
        if !kind.structure() || self.units.len() >= MAX_UNITS {
            return None;
        }
        let c = self.campaign.as_mut()?;
        c.aaa_blue.resize(self.units.len(), false);
        self.units.push(GroundUnit {
            kind,
            x: self.span.clamp_x(x, 0x40),
            y: self.span.clamp_y(y, 0x40),
            aim_az: heading,
            ..Default::default()
        });
        c.aaa_blue.push(blue);
        c.aaa_target.resize(self.units.len(), None);
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
        self.level_structures();
        Some(self.units.len() - 1)
    }

    /// Campaign: strategic facility `k`'s building stands again (rebuilt), or lies in ruins.
    pub fn set_structure_destroyed(&mut self, k: usize, destroyed: bool) {
        if let Some(u) = self.units.get_mut(k).filter(|u| u.kind.structure()) {
            u.destroyed = destroyed;
        }
    }

    /// Campaign: strategic facility `k`'s building is to be built again at (x, y) (its place
    /// was overrun): it stands there in ruins until it is rebuilt.
    pub fn move_structure(&mut self, k: usize, x: i32, y: i32) {
        if let Some(u) = self.units.get_mut(k).filter(|u| u.kind.structure()) {
            u.x = self.span.clamp_x(x, 0x40);
            u.y = self.span.clamp_y(y, 0x40);
            u.destroyed = true;
        }
        self.level_structures();
    }

    /// Campaign: unit `k` changes sides (a facility of a place taken).
    pub fn set_unit_side(&mut self, k: usize, blue: bool) {
        if let Some(c) = self.campaign.as_mut()
            && k < self.units.len()
        {
            c.aaa_blue.resize(self.units.len(), false);
            c.aaa_blue[k] = blue;
        }
    }

    /// Campaign: air defence unit `k`'s supplies cut ([`crate::aaa::CUT_POWER`],
    /// [`crate::aaa::CUT_FUEL`]); with both cut it is offline, and its crew (a player) leaves.
    pub fn set_unit_cut(&mut self, k: usize, cut: u8) {
        if let Some(u) = self.units.get_mut(k) {
            u.cut = cut;
            if u.offline() {
                u.burst = 0;
                u.tracking = false;
            }
        }
    }

    /// Campaign: SAM site `i` (a world object) without power and fuel, or back on line.
    pub fn set_site_offline(&mut self, i: usize, offline: bool) {
        if let Some(o) = self.objects.get_mut(i) {
            if offline {
                o.flags |= oflags::OFFLINE;
                o.flags &= !(oflags::TRACKING | oflags::PAINTED);
            } else {
                o.flags &= !oflags::OFFLINE;
            }
        }
    }

    /// Campaign: the areas whose fuel depot is destroyed (a side's vehicles there stop).
    pub fn set_dry_areas(&mut self, dry: Vec<crate::ground::DryArea>) {
        if let Some(c) = self.campaign.as_mut() {
            c.ground.dry = dry;
        }
    }

    /// Campaign: a strike aircraft of a side takes off from base `from` to bomb ground unit
    /// `k` (a facility's building), then flies home and lands.
    pub fn spawn_unit_strike(&mut self, from: usize, k: usize, tag: u32, blue: bool) -> usize {
        let i = self.spawn_sead(from, k, tag, blue);
        if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
            f.iron = true;
        }
        i
    }

    /// Campaign: SAM site `i` fired at an aircraft lately (it gave itself away).
    pub fn site_engaging(&self, i: usize) -> bool {
        self.campaign.as_ref().is_some_and(|c| c.site_cool.get(i).is_some_and(|&t| t > 0))
    }

    /// Campaign: AAA unit `k` is engaging something (an AI aircraft or the player).
    pub fn aaa_engaging(&self, k: usize) -> bool {
        let busy = self.units.get(k).is_some_and(|u| !u.destroyed && (u.burst > 0 || u.tracking));
        busy || self
            .campaign
            .as_ref()
            .is_some_and(|c| c.aaa_target.get(k).is_some_and(Option::is_some))
    }

    /// Campaign: AAA unit `k` is friendly.
    pub fn aaa_blue(&self, k: usize) -> bool {
        self.campaign.as_ref().is_some_and(|c| c.aaa_blue.get(k).copied().unwrap_or(false))
    }

    /// Campaign: the AI's aircraft up now (flying, or rolling to take off), for a save that
    /// keeps them in the air ([`Self::restore_flight`]); not the missiles, nor the pilots'
    /// wingmen.
    pub fn airborne_flights(&self) -> Vec<AirborneFlight> {
        let Some(c) = self.campaign.as_ref() else { return Vec::new() };
        self.flights
            .iter()
            .zip(&c.flights)
            .filter_map(|(u, f)| {
                let f = (*f)?;
                let live = u.flags & fflags::EXISTS != 0 && u.flags & fflags::DESTROYED == 0;
                (live && f.role != Role::Missile && f.wing.is_none())
                    .then_some(AirborneFlight { unit: *u, flight: f })
            })
            .collect()
    }

    /// Campaign: an aircraft of a save back where it was, doing what it did (`airborne_flights`)
    /// in a free flight unit, which it returns. What it went for (another flight unit, a ground
    /// unit for CAS) it picks again.
    pub fn restore_flight(&mut self, a: &AirborneFlight) -> usize {
        let i = self.campaign_slot();
        let mut f = a.flight;
        f.target = None;
        if f.strike_unit {
            f.strike = Some(0);
        }
        self.flights[i] = a.unit;
        self.campaign.as_mut().expect("campaign").flights[i] = Some(f);
        i
    }

    /// A free flight unit for a campaign aircraft (reusing finished ones).
    pub(crate) fn campaign_slot(&mut self) -> usize {
        let c = self.campaign.as_ref().expect("campaign");
        let free = (self.mission_flights..self.flights.len()).find(|&i| {
            self.flights[i].flags == 0
                && c.flights.get(i).is_none_or(Option::is_none)
                && self.csar_of(i).is_none()
        });
        let i = free.unwrap_or_else(|| {
            self.flights.push(FlightUnit::default());
            self.flights.len() - 1
        });
        let c = self.campaign.as_mut().expect("campaign");
        c.flights.resize(self.flights.len(), None);
        i
    }

    /// Campaign: a friendly helicopter with troops lifts off from base `from` to land at
    /// object `target`. Returns its flight unit.
    pub fn spawn_insertion(&mut self, from: usize, target: usize, tag: u32, n: usize) -> usize {
        self.spawn_insertion_for(from, target, tag, n, true)
    }

    /// Campaign: a helicopter of a side with troops (a UH-60, an enemy Mi-24) lifts off from
    /// base `from` to land at object `target`. Returns its flight unit.
    pub fn spawn_insertion_for(
        &mut self,
        from: usize,
        target: usize,
        tag: u32,
        n: usize,
        blue: bool,
    ) -> usize {
        let i = self.campaign_slot();
        let o = self.objects[from];
        let t = self.objects[target];
        let mut u = FlightUnit {
            spec: self.era_type(blue, Job::Helicopter, if blue { BLACKHAWK } else { HIND }),
            wp: target as i32,
            x: o.x + 6 + 4 * n as i32,
            y: o.y + 3 * n as i32,
            alt: 0,
            speed: 1,
            timer: 0x7FFF,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
        u.flags = fflags::EXISTS | fflags::AIRBORNE | fflags::TAKEOFF | fflags::RTB;
        self.flights[i] = u;
        let c = self.campaign.as_mut().expect("campaign");
        c.flights[i] = Some(CampaignFlight {
            tag,
            role: Role::Insertion,
            blue,
            goal: (t.x, t.y),
            target: None,
            cooldown: 0,
            loadout: AiLoadout::default(),
            task: FighterTask::Patrol,
            home: from as i32,
            anchor: (0, 0),
            quiet: 0,
            burst: 0,
            killed_by_ai: false,
            killed_by: None,
            killed_by_radar: None,
            killed_with: None,
            reported: false,
            strike: None,
            kamikaze: false,
            strike_aaa: false,
            supply: None,
            strike_unit: false,
            defending: false,
            fought: 0,
            passes: 0,
            pass_wait: 0,
            hunt: None,
            iron: false,
            wing: None,
            missile: None,
            salvo: None,
        });
        self.emit(SimEvent::AircraftTakeoff { unit: i, base: from });
        i
    }

    /// Campaign: a strike aircraft of a side takes off from base `from` to bomb object
    /// `target`, then flies home and lands.
    pub fn spawn_striker(&mut self, from: usize, target: usize, tag: u32, blue: bool) -> usize {
        let to = self.objects.get(target).map_or((0, 0), |o| (o.x, o.y));
        let spec = self.strike_type(from, to, blue);
        self.spawn_strike(from, target, tag, blue, spec, false)
    }

    /// Campaign: a SEAD aircraft of a side takes off from base `from` to fire an
    /// anti-radiation missile at air defence radar `aaa` (AAA unit), then flies home and lands.
    pub fn spawn_sead(&mut self, from: usize, aaa: usize, tag: u32, blue: bool) -> usize {
        let to = self.units.get(aaa).map_or((0, 0), |u| (u.x, u.y));
        let spec = self.strike_type(from, to, blue);
        let i = self.spawn_strike(from, aaa, tag, blue, spec, false);
        if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i]) {
            f.goal = to;
            f.strike_aaa = true;
        }
        i
    }

    /// A side's strike aircraft type for a flight from base `from` to `to` (map units).
    fn strike_type(&mut self, from: usize, to: (i32, i32), blue: bool) -> i32 {
        if let Some(types) = self.era_types(blue, Job::Strike).filter(|v| !v.is_empty()) {
            return self.pick_reaching(&types, from, to);
        }
        if blue {
            self.pick_reaching(&[22, 24], from, to)
        } else if self.aircraft_types.len() > 32 && self.theater >= 9 {
            31
        } else {
            0
        }
    }

    /// One of the aircraft `types` that can fly from base `from` to `goal` (map units) and back
    /// on its fuel, at random; the one with the longest range when none can.
    pub(crate) fn pick_reaching(&mut self, types: &[i32], from: usize, goal: (i32, i32)) -> i32 {
        let base = self.objects.get(from).map_or(goal, |o| (o.x, o.y));
        let km = approx(goal.0 - base.0, goal.1 - base.1) as f64 * M_PER_MAP / 1000.0;
        let range = |t: i32| self.ac_type(t).range;
        let reaching: Vec<i32> =
            types.iter().copied().filter(|&t| range(t) as f64 >= 2.0 * km).collect();
        let longest = types.iter().copied().max_by_key(|&t| range(t)).unwrap_or(0);
        let c = self.campaign.as_mut().expect("campaign");
        match reaching.len() {
            0 => longest,
            n => reaching[c.rng.random(n as i32) as usize],
        }
    }

    /// Campaign: an attack drone (a Geran-2) of a side takes off from base `from` and dives
    /// into object `target`.
    pub fn spawn_drone(&mut self, from: usize, target: usize, tag: u32, blue: bool) -> usize {
        let spec = if self.aircraft_types.len() > GERAN { GERAN as i32 } else { 0 };
        self.spawn_strike(from, target, tag, blue, spec, true)
    }

    /// Campaign: an AWACS of a side takes off from base `from` to orbit (x, y).
    pub fn spawn_awacs(&mut self, from: usize, x: i32, y: i32, tag: u32, blue: bool) -> usize {
        let i = self.campaign_slot();
        let spec = self.era_type(blue, Job::Awacs, if blue { 18 } else { 5 });
        self.flights[i] = FlightUnit { spec, ..Default::default() };
        self.spawn(i, from);
        let base = self.objects.get(from).map_or((x, y), |o| (o.x, o.y));
        let c = self.campaign.as_mut().expect("campaign");
        c.flights[i] = Some(CampaignFlight {
            tag,
            role: Role::Awacs,
            blue,
            goal: (x, y),
            target: None,
            cooldown: 0,
            loadout: AiLoadout::default(),
            task: FighterTask::Patrol,
            home: from as i32,
            anchor: base,
            quiet: 0,
            burst: 0,
            killed_by_ai: false,
            killed_by: None,
            killed_by_radar: None,
            killed_with: None,
            reported: false,
            strike: None,
            kamikaze: false,
            strike_aaa: false,
            supply: None,
            strike_unit: false,
            defending: false,
            fought: 0,
            passes: 0,
            pass_wait: 0,
            hunt: None,
            iron: false,
            wing: None,
            missile: None,
            salvo: None,
        });
        i
    }

    /// Campaign: the aircraft with campaign tag `tag` flies home and lands.
    pub fn recall_flight(&mut self, tag: u32) {
        let Some(c) = self.campaign.as_ref() else { return };
        let Some(i) = c.flights.iter().position(|f| f.is_some_and(|f| f.tag == tag)) else {
            return;
        };
        let home = c.flights[i].map_or(0, |f| f.home);
        self.flights[i].flags |= fflags::RTB;
        self.flights[i].wp = home;
        // A resupply or cargo helicopter flies back to its pad with the load.
        if let Some(Some(f)) = self.campaign.as_mut().map(|c| &mut c.flights[i])
            && let Some(run) = f.supply.as_mut()
        {
            run.delivered = true;
        }
    }

    pub(crate) fn spawn_strike(
        &mut self,
        from: usize,
        target: usize,
        tag: u32,
        blue: bool,
        spec: i32,
        kamikaze: bool,
    ) -> usize {
        let i = self.campaign_slot();
        self.flights[i] = FlightUnit { spec, ..Default::default() };
        self.spawn(i, from);
        let loadout = if kamikaze || self.ac_type(spec).kind != AircraftKind::Plane {
            AiLoadout::default()
        } else {
            self.era_loadout(blue, AiLoadout::self_defence(spec, blue))
        };
        if kamikaze {
            // Launched at cruise height and speed, straight at the target (`fly_drone`).
            let t = self.ac_type(spec).max_speed as i32;
            let u = &mut self.flights[i];
            u.wp = target as i32;
            u.speed = t;
            u.alt = DRONE_ALT;
            u.flags &= !fflags::TAKEOFF;
            u.cat = 0;
        }
        let t = self.objects.get(target).map_or((0, 0), |o| (o.x, o.y));
        let base = self.objects.get(from).map_or(t, |o| (o.x, o.y));
        let c = self.campaign.as_mut().expect("campaign");
        c.flights[i] = Some(CampaignFlight {
            tag,
            role: Role::Strike,
            blue,
            goal: t,
            target: None,
            cooldown: 0,
            loadout,
            task: FighterTask::Patrol,
            home: from as i32,
            anchor: base,
            quiet: 0,
            burst: 0,
            killed_by_ai: false,
            killed_by: None,
            killed_by_radar: None,
            killed_with: None,
            reported: false,
            strike: Some(target as i32),
            kamikaze,
            strike_aaa: false,
            supply: None,
            strike_unit: false,
            defending: false,
            fought: 0,
            passes: 0,
            pass_wait: 0,
            hunt: None,
            iron: false,
            wing: None,
            missile: None,
            salvo: None,
        });
        i
    }

    /// Campaign: a fighter takes off from base `from` for `task`, orbiting (x, y).
    pub fn spawn_fighter(
        &mut self,
        from: usize,
        x: i32,
        y: i32,
        tag: u32,
        blue: bool,
        task: FighterTask,
    ) -> usize {
        let i = self.campaign_slot();
        let classic: &[i32] = if blue {
            &[21, 22]
        } else if self.aircraft_types.len() > 32 && self.theater >= 9 {
            use crate::ai_missions::{SU30, SU35};
            &[SU35, 31, 2, SU30]
        } else {
            &[0, 2, 4, 25]
        };
        let types = self.era_types(blue, Job::Fighter).filter(|v| !v.is_empty());
        let spec = self.pick_reaching(types.as_deref().unwrap_or(classic), from, (x, y));
        // Its missile: radar-guided air-to-air of its era (the Su-35's and Su-30SM's the R-77).
        let missile = match spec {
            0 | 25 => 19,
            21 | 22 => 31,
            crate::ai_missions::SU35 | crate::ai_missions::SU30
                if (crate::ai_loadout::AA12 as usize) < self.missile_types.len() =>
            {
                crate::ai_loadout::AA12
            }
            _ => 21,
        };
        let loadout = self.era_loadout(blue, AiLoadout::for_task(spec, missile, task));
        self.flights[i] =
            FlightUnit { spec, missile: loadout.stores[0].missile, ..Default::default() };
        self.spawn(i, from);
        let base = self.objects.get(from).map_or((x, y), |o| (o.x, o.y));
        let c = self.campaign.as_mut().expect("campaign");
        c.flights[i] = Some(CampaignFlight {
            tag,
            role: Role::Fighter,
            blue,
            goal: (x, y),
            target: None,
            cooldown: 0,
            loadout,
            task,
            home: from as i32,
            anchor: base,
            quiet: 0,
            burst: 0,
            killed_by_ai: false,
            killed_by: None,
            killed_by_radar: None,
            killed_with: None,
            reported: false,
            strike: None,
            kamikaze: false,
            strike_aaa: false,
            supply: None,
            strike_unit: false,
            defending: false,
            fought: 0,
            passes: 0,
            pass_wait: 0,
            hunt: None,
            iron: false,
            wing: None,
            missile: None,
            salvo: None,
        });
        i
    }

    /// Campaign: rearm fighter `i` with `loadout` (another task's, or none for its gun only).
    pub fn set_fighter_loadout(&mut self, i: usize, loadout: AiLoadout) {
        if let Some(Some(f)) = self.campaign.as_mut().and_then(|c| c.flights.get_mut(i)) {
            f.loadout = loadout;
        }
    }

    /// The campaign's aircraft of flight unit `i`.
    pub fn campaign_flight(&self, i: usize) -> Option<CampaignFlight> {
        self.campaign.as_ref().and_then(|c| c.flights.get(i).copied().flatten())
    }

    /// Whether flight unit `i` (of aircraft spec `spec`) is friendly: a campaign aircraft's
    /// side, a rescue's helicopters by their part in it (the Black Hawk's type counts as
    /// hostile), else its type's.
    pub fn friendly_unit(&self, i: usize, spec: i32) -> bool {
        if let Some(c) = self.csar_of(i) {
            return c.rescue == i;
        }
        self.campaign_flight(i).map_or_else(|| self.friendly_aircraft(spec), |f| f.blue)
    }

    /// Where a campaign fighter patrols (circling its goal) or a strike aircraft flies to,
    /// None for other aircraft.
    pub(crate) fn campaign_goal(&self, i: usize, u: &FlightUnit) -> Option<(i32, i32)> {
        let f = self.campaign_flight(i).filter(|f| {
            !matches!(f.role, Role::Insertion | Role::Supply | Role::Uav | Role::Transport)
        })?;
        let (gx, gy) = f.goal;
        if f.strike_unit && f.pass_wait > 0 && f.strike.is_some() {
            // Between CAS passes: out to the side of its run in, to turn in again.
            let heli = self.aircraft_kind(u.spec) == AircraftKind::Helicopter;
            let out = if heli { CAS_EGRESS_HELI } else { CAS_EGRESS } as f64;
            let (dx, dy) = ((u.x - gx) as f64, (u.y - gy) as f64);
            let d = dx.hypot(dy).max(1.0);
            let (s, c) = CAS_EGRESS_TURN.sin_cos();
            let (ex, ey) = ((dx * c - dy * s) / d, (dx * s + dy * c) / d);
            return Some((gx + (ex * out) as i32, gy + (ey * out) as i32));
        }
        if matches!(f.role, Role::Strike | Role::Recon) || f.wing.is_some() {
            return Some((gx, gy));
        }
        if approx(u.x - gx, u.y - gy) > 0x200 {
            return Some((gx, gy));
        }
        // On station: a wide circle around the point.
        let a = s16(u.heading + 0x2000);
        Some((u.x + self.trig.sin_mul(a, 0x100), u.y - self.trig.cos_mul(a, 0x100)))
    }

    /// A campaign strike aircraft on its way to the target (it comes in low).
    pub(crate) fn campaign_striking(&self, i: usize) -> bool {
        self.campaign_flight(i)
            .is_some_and(|f| matches!(f.role, Role::Strike | Role::Recon) && f.strike.is_some())
    }

    /// The aircraft a campaign fighter chases (map x, y and altitude), None for others.
    pub(crate) fn campaign_pursuit(&self, i: usize) -> Option<(i32, i32, i32)> {
        let u = self.flights.get(self.campaign_pursued(i)?)?;
        Some((u.x, u.y, u.alt))
    }

    /// The flight unit a campaign fighter chases (or a pressed strike aircraft fights off),
    /// in the air.
    pub(crate) fn campaign_pursued(&self, i: usize) -> Option<usize> {
        let f = self.campaign_flight(i)?;
        if f.role != Role::Fighter && !f.defending {
            return None;
        }
        let t = f.target?;
        let u = self.flights.get(t)?;
        (u.flags & fflags::DESTROYED == 0 && u.flags & fflags::AIRBORNE != 0).then_some(t)
    }

    /// A strike or recon aircraft fights off the enemy that presses it.
    pub(crate) fn campaign_defending(&self, i: usize) -> bool {
        self.campaign_flight(i).is_some_and(|f| f.defending)
    }

    /// Aircraft type `spec` has a gun (the F-117A has none).
    pub(crate) fn ai_has_gun(&self, spec: i32) -> bool {
        spec != crate::ai_missions::F117 && self.ac_type(spec).kind == AircraftKind::Plane
    }

    /// Side of an airborne aircraft (None for wrecks, parked and traffic).
    pub(crate) fn ai_side(&self, i: usize) -> Option<bool> {
        let u = self.flights.get(i)?;
        if u.flags & (fflags::EXISTS | fflags::AIRBORNE) != fflags::EXISTS | fflags::AIRBORNE
            || u.flags & fflags::DESTROYED != 0
            || u.speed == 0
            || self.is_traffic(i)
        {
            return None;
        }
        Some(self.friendly_unit(i, u.spec))
    }

    /// One frame of the campaign: its aircraft's fate, and the AI fighting the AI.
    pub(crate) fn update_campaign(&mut self) {
        let Some(mut c) = self.campaign.take() else { return };
        c.flights.resize(self.flights.len(), None);
        c.aaa_blue.resize(self.units.len(), false);
        c.aaa_target.resize(self.units.len(), None);
        c.site_cool.resize(self.objects.len(), 0);
        self.campaign = Some(c);
        self.magazine_sizes();
        self.campaign_hunts();
        self.campaign_bookkeeping();
        self.campaign_bombs();
        self.campaign_recon();
        let fs = self.fs.max(1);
        if self.frame % fs == 0 {
            self.campaign_acquire();
            self.air_look();
        }
        self.update_wingmen();
        self.update_strike_missiles();
        self.update_stations();
        self.update_uavs();
        self.update_ground();
        self.campaign_guns();
        self.campaign_sam_vehicles();
        self.campaign_fighter_guns();
        self.campaign_missiles();
        self.campaign_shells();
    }

    /// Campaign aircraft shot down or landed: report them and free their slot.
    fn campaign_bookkeeping(&mut self) {
        let mut ev = Vec::new();
        let mut landed = Vec::new();
        let c = self.campaign.as_mut().expect("campaign");
        for (i, slot) in c.flights.iter_mut().enumerate() {
            let Some(f) = slot.as_mut() else { continue };
            let u = &mut self.flights[i];
            if u.flags & fflags::DESTROYED != 0 && !f.reported {
                f.reported = true;
                ev.push(SimEvent::CampaignFlightDestroyed {
                    unit: i,
                    tag: f.tag,
                    by_player: !f.killed_by_ai,
                    by: if f.killed_by_ai { None } else { f.killed_by },
                    radar: f.killed_by_radar.map(usize::from),
                    weapon: if f.killed_by_ai { None } else { f.killed_with },
                });
            }
            // Down, or stopped at the end of its landing roll.
            let stopped = u.flags & fflags::ROLLOUT != 0 && u.speed <= 0;
            if u.flags & fflags::EXISTS == 0 || u.flags & fflags::AIRBORNE == 0 || stopped {
                if !f.reported {
                    ev.push(SimEvent::CampaignFlightLanded { unit: i, tag: f.tag, x: u.x, y: u.y });
                    landed.push((*f, u.x, u.y));
                }
                *u = FlightUnit::default();
                *slot = None;
            }
        }
        for (f, x, y) in landed {
            self.note_landed(&f, x, y);
        }
        for e in ev {
            self.emit(e);
        }
    }

    /// Strike aircraft in reach of their target fire at it (a SEAD aircraft its anti-radiation
    /// missile at an air defence radar) and turn for home; a recalled AWACS over its base
    /// lands. (Attack drones hit theirs in `drone_impact`.)
    fn campaign_bombs(&mut self) {
        // Per object: the weapon a strike aircraft fires at it, and from how far.
        let harm = (HARM, (self.missile(HARM).lock_range as i32) << 6);
        let weapon = |sim: &Sim, t: usize| {
            let o = sim.objects.get(t).copied().unwrap_or_default();
            if o.unit_type != 0 && o.flags & oflags::AIRFIELD == 0 {
                harm
            } else {
                (ROCKETS, ROCKET_RELEASE)
            }
        };
        let weapons: Vec<(i32, i32)> = (0..self.objects.len()).map(|t| weapon(self, t)).collect();
        // A wingman fires its lead's kind of anti-radiation missile (`Wing::arm`) from its reach.
        let arms: Vec<(i32, i32)> = [SHRIKE_SPEC, SIDEARM_SPEC]
            .into_iter()
            .map(|spec| (spec, (self.missile(spec).lock_range as i32) << 6))
            .collect();
        let helis: Vec<bool> = (0..self.flights.len())
            .map(|i| self.aircraft_kind(self.flights[i].spec) == AircraftKind::Helicopter)
            .collect();
        let c = self.campaign.as_mut().expect("campaign");
        let (mut shots, mut cas) = (Vec::new(), Vec::new());
        for (i, slot) in c.flights.iter_mut().enumerate() {
            let Some(f) = slot.as_mut() else { continue };
            let u = &mut self.flights[i];
            // A recalled AWACS over its base is down (too heavy for the AI's tight circuit).
            if f.role == Role::Awacs
                && u.flags & fflags::RTB != 0
                && approx(u.x - f.anchor.0, u.y - f.anchor.1) < AWACS_HOME
            {
                u.flags &= !fflags::AIRBORNE;
                continue;
            }
            // Attack drones dive all the way in (`drone_impact`); recon only looks.
            if f.role == Role::Recon {
                continue;
            }
            let Some(target) = f.strike.filter(|_| !f.kamikaze) else { continue };
            if u.flags & fflags::DESTROYED != 0 || u.flags & fflags::AIRBORNE == 0 {
                continue;
            }
            if f.strike_unit && f.pass_wait > 0 {
                f.pass_wait -= 1;
                continue;
            }
            let (spec, release) = if f.iron {
                (BOMBS, BOMB_RELEASE)
            } else if f.strike_aaa {
                harm
            } else if f.strike_unit {
                (ROCKETS, ROCKET_RELEASE)
            } else {
                weapons.get(target as usize).copied().unwrap_or((ROCKETS, ROCKET_RELEASE))
            };
            let (spec, release) = match f.wing.map(|w| (w.shot, w.arm)) {
                Some((Shot::Missile, _)) => (ROCKETS, ROCKET_RELEASE),
                Some((Shot::Guided, _)) => (GUIDED_BOMB, BOMB_RELEASE),
                Some((Shot::Bomb, _)) => (BOMBS, BOMB_RELEASE),
                Some((Shot::Arm, arm)) if spec == HARM => {
                    arms.iter().copied().find(|a| a.0 == arm).unwrap_or((spec, release))
                }
                _ => (spec, release),
            };
            // A jet wingman points at what it fires a missile at.
            let brg = crate::math::bearing(f.goal.0 - u.x, s16(u.y - f.goal.1));
            let aimed = f.wing.is_none_or(|w| w.shot != Shot::Missile)
                || helis[i]
                || crate::math::abs16(s16(brg - u.heading)) < WING_AIMED;
            if aimed && approx(u.x - f.goal.0, u.y - f.goal.1) < release {
                if f.strike_unit {
                    cas.push((i, spec));
                    continue;
                }
                f.strike = None;
                u.flags |= fflags::RTB;
                u.wp = f.home;
                shots.push((i, spec, target as usize, f.strike_aaa, f.blue));
            }
        }
        // CAS: rockets at a unit of its objective (else the other side's nearest its point);
        // passes left, it flies out and comes round again, else (or nothing left there) home.
        let fs = self.fs.max(1);
        let mut taken = Vec::new();
        for (i, spec) in cas {
            let Some(f) = self.campaign_flight(i) else { continue };
            let target = self.cas_target_for(f.tag, f.goal.0, f.goal.1, f.blue, &taken);
            taken.extend(target);
            let c = self.campaign.as_mut().expect("campaign");
            let Some(f) = c.flights[i].as_mut() else { continue };
            if target.is_some() && f.passes > 1 {
                f.passes -= 1;
                f.pass_wait = CAS_REATTACK_S * fs;
            } else {
                f.strike = None;
                self.flights[i].flags |= fflags::RTB;
                self.flights[i].wp = f.home;
            }
            if let Some(k) = target {
                shots.push((i, spec, k, true, f.blue));
            }
        }
        for (i, spec, target, aaa, blue) in shots {
            let u = self.flights[i];
            let mut m = self.ai_missile(spec, flight_metres(&u), direction(u.heading, 0), i, blue);
            m.ground = Some(target);
            m.ground_aaa = aaa;
            if let Some(c) = self.campaign.as_mut() {
                c.launch(m);
            }
        }
    }

    /// Once a second: sites, guns and fighters pick their AI targets; sites and fighters fire.
    fn campaign_acquire(&mut self) {
        let hills = self.hills();
        let fs = self.fs.max(1);
        let sides: Vec<Option<bool>> = (0..self.flights.len()).map(|i| self.ai_side(i)).collect();
        let pos: Vec<[f64; 3]> = self.flights.iter().map(flight_metres).collect();
        let xy: Vec<(i32, i32)> = self.flights.iter().map(|u| (u.x, u.y)).collect();
        // How close a SAM site engages each low flyer: helicopters, strike aircraft in and out.
        let low: Vec<Option<i32>> = (0..self.flights.len())
            .map(|i| {
                if self.aircraft_kind(self.flights[i].spec) == AircraftKind::Helicopter
                    || self.cruise_missile(i)
                {
                    Some(HELO_SAM_REACH)
                } else if matches!(
                    self.flights[i].spec,
                    crate::ai_missions::TORNADO | crate::ai_missions::F111
                ) || self.campaign_flight(i).is_some_and(|f| {
                    // A cargo aircraft flies its approach low, as the strike aircraft.
                    matches!(f.role, Role::Strike | Role::Recon | Role::Transport) && !f.kamikaze
                }) {
                    Some(STRIKE_SAM_REACH)
                } else {
                    None
                }
            })
            .collect();
        // A command center's small drones (their radar cross section tiny, their engines quiet):
        // every air defence finds them only this close (map units).
        let unseen: Vec<bool> = (0..self.flights.len())
            .map(|i| self.campaign_flight(i).is_some_and(|f| f.role == Role::Uav))
            .collect();
        let drone_reach = (crate::uav::DETECT_RANGE / M_PER_MAP) as i32;
        // Missiles: a ballistic one only a long range SAM engages; a cruise missile is seen late.
        let ballistic: Vec<bool> =
            (0..self.flights.len()).map(|i| self.ballistic_missile(i)).collect();
        let cruise: Vec<bool> = (0..self.flights.len()).map(|i| self.cruise_missile(i)).collect();
        let cruise_reach = (crate::strike_missiles::CRUISE_DETECT_M / M_PER_MAP) as i32;
        // Stealthy aircraft: radars find them this much closer (percent).
        let stealth: Vec<i32> =
            self.flights.iter().map(|u| self.ac_type(u.spec).stealth as i32).collect();
        // Sites a Growler jams: they find the friendly aircraft only much closer.
        let jammed: Vec<bool> = (0..self.ground_units).map(|i| self.site_jammed(i)).collect();
        // How far a gun crew or MANPADS team spots each helicopter by eye (m): closer the lower
        // it flies over the ground, as against the player's.
        let light_km = self.visual_light_km();
        let haze_km = if self.weather.any() { self.weather.vis_km } else { 0 };
        let heli_spot: Vec<Option<f64>> = (0..self.flights.len())
            .map(|i| {
                let u = &self.flights[i];
                (self.aircraft_kind(u.spec) == AircraftKind::Helicopter).then(|| {
                    let ground = self
                        .tiles
                        .as_ref()
                        .map_or(0, |t| t.relief.ground(u.x, u.y).max(t.hills.ground_alt(u.x, u.y)));
                    let ft = ((u.alt - ground) as f64 * M_PER_WU / 0.3048) as i32;
                    let rah66 = u.spec == crate::ai_missions::RAH66;
                    crate::aaa::heli_spot_m(light_km, ft, rah66, haze_km, false)
                })
            })
            .collect();
        // A custom mission's CAPs: their own reach.
        let cap_reach: Vec<Option<i32>> =
            (0..self.flights.len()).map(|i| self.custom_cap_radius(i)).collect();
        let Some(mut c) = self.campaign.take() else { return };
        let mut rng = c.rng;
        // The nearest aircraft of a side in reach (`low` for a SAM radar's low flyers).
        // `tbm`: it engages ballistic missiles too; `cm`: cruise missiles.
        #[allow(clippy::too_many_arguments)]
        let near = |x: i32,
                    y: i32,
                    blue: bool,
                    reach: i32,
                    sam: bool,
                    min_alt: f64,
                    tbm: bool,
                    cm: bool| {
            (0..sides.len())
                .filter(|&j| sides[j] == Some(blue) && pos[j][2] > min_alt)
                .filter(|&j| (tbm || !ballistic[j]) && (cm || !cruise[j]))
                .map(|j| (j, approx(xy[j].0 - x, xy[j].1 - y)))
                .filter(|&(j, d)| {
                    let reach = if sam { reach * stealth[j] / 100 } else { reach };
                    let reach = if unseen[j] { reach.min(drone_reach) } else { reach };
                    let reach = if cruise[j] { reach.min(cruise_reach) } else { reach };
                    d < low[j].filter(|_| sam).map_or(reach, |l| reach.min(l))
                })
                .min_by_key(|&(_, d)| d)
        };
        let mut launches: Vec<AiMissile> = Vec::new();
        // The air defences fight AI aircraft in the campaign only (a single mission's escort is
        // left to the fighters, as the player is to the classic air defence).
        // (A custom mission's side's too: its author set the sides.)
        let ground_fire = self.opts.campaign || self.custom.is_some();
        // Enemy SAM sites against the friendly aircraft (radar horizon, intelligence).
        for i in 0..self.ground_units * ground_fire as usize {
            let o = self.objects[i];
            c.site_cool[i] = (c.site_cool[i] - fs).max(0);
            if o.unit_type == 0
                || o.flags
                    & (oflags::DESTROYED | oflags::FRIENDLY | oflags::NEUTRAL | oflags::OFFLINE)
                    != 0
                || c.site_cool[i] > 0
                || (c.magazines && c.site_rounds.get(i).is_some_and(|&n| n <= 0))
            {
                continue;
            }
            let spec = self.site_missile(o.unit_type);
            let lock = (self.missile(spec).lock_range as i32) << 6;
            let reach = lock * if c.intel[i] { INTEL_DETECTION } else { 10 } / 10;
            let reach = if jammed[i] { reach * crate::jamming::JAM_SCORE_PCT / 100 } else { reach };
            let tbm = crate::munitions::long_range_sam(spec);
            // A cruise missile only the systems made for one engage.
            let cm = crate::munitions::cruise_capable(spec);
            let Some((j, d)) = near(o.x, o.y, true, reach, true, 15.0, tbm, cm) else {
                continue;
            };
            if d > horizon(pos[j][2]) || rng.random(100) > 40 + 15 * self.diff {
                continue;
            }
            // Salvo discipline (with magazines): one long range missile at a time at an
            // aircraft.
            let long = crate::munitions::long_range_sam;
            if c.magazines
                && long(spec)
                && c.missiles
                    .iter()
                    .chain(&launches)
                    .any(|m| m.target == j && !m.blue && m.ground.is_none() && long(m.spec))
            {
                continue;
            }
            c.site_cool[i] = SITE_RELOAD * fs;
            if c.magazines
                && let Some(n) = c.site_rounds.get_mut(i)
            {
                *n -= 1;
            }
            let from = [o.x as f64 * M_PER_MAP, (0x8000 - o.y) as f64 * M_PER_MAP, 5.0];
            launches.push(self.ai_missile(spec, from, [0.0, 0.0, 1.0], j, false));
        }
        // Guns pick a target in reach; MANPADS teams fire; Patriot radars track.
        for k in 0..self.units.len() * ground_fire as usize {
            let u = self.units[k];
            let blue = c.aaa_blue[k];
            let had = c.aaa_target[k];
            c.aaa_target[k] = None;
            // The missile teams reload here (the classic air defence only does it while it
            // fights a player). Launchers are refilled from their battery's stockpile
            // (`Sim::tick_refills`).
            let ir = u.kind == GroundKind::Manpads || u.kind.ir_vehicle();
            if (ir && (blue || !u.tracking)) || u.kind.unarmed() {
                let a = &mut self.units[k];
                a.cooldown = (a.cooldown - fs).max(0);
            }
            if u.destroyed
                || u.offline()
                || u.kind.structure()
                || (!blue && u.tracking)
                || u.kind.battery_launcher().is_some()
                || u.kind == GroundKind::DroneCenter
            {
                continue;
            }
            // A player mans it: his console aims and fires.
            if c.defence.stations.iter().any(|s| s.unit as usize == k) {
                continue;
            }
            if let Some(b) = u.kind.battery_radar() {
                let tbm = b == crate::aaa::SamBattery::Patriot;
                let track = near(u.x, u.y, !blue, b.reach(), true, PATRIOT_FLOOR, tbm, true)
                    .filter(|&(j, d)| d <= horizon(pos[j][2]));
                c.aaa_target[k] = track.map(|t| t.0);
                let a = &mut self.units[k];
                a.tracking = track.is_some();
                if let Some((j, _)) = track {
                    let d = sub(pos[j], u.metres_on(&hills));
                    a.aim_az = d[0].atan2(d[1]) as f32;
                }
                continue;
            }
            // A KS-19 battery's Fire Can tracks the nearest it finds (a stealthy one closer).
            if u.kind == GroundKind::FireCan {
                let track =
                    near(u.x, u.y, !blue, FIRE_CAN_REACH, true, FIRE_CAN_FLOOR, false, true)
                        .filter(|&(j, d)| d <= horizon(pos[j][2]));
                c.aaa_target[k] = track.map(|t| t.0);
                if let Some((j, _)) = track {
                    let d = sub(pos[j], u.metres_on(&hills));
                    let a = &mut self.units[k];
                    a.aim_az = d[0].atan2(d[1]) as f32;
                    a.aim_el = d[2].atan2(d[0].hypot(d[1])) as f32;
                }
                continue;
            }
            if u.kind == GroundKind::Technical {
                // Drones only, by slant range, down to the ground (an FP-2 diving at a truck).
                let me = u.metres_on(&hills);
                c.aaa_target[k] = (0..sides.len())
                    .filter(|&j| sides[j] == Some(!blue) && unseen[j] && pos[j][2] > me[2] + 3.0)
                    .map(|j| (j, len(sub(pos[j], me))))
                    .filter(|&(_, d)| d < TECHNICAL_REACH)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(j, _)| j);
                continue;
            }
            let (_, reach, ceiling) = gun_envelope(u.kind);
            let reach = (reach / M_PER_MAP) as i32;
            // The nearest in reach the crew sees: a helicopter only within its spotting range
            // (kept a little further once tracked) and over the hills between.
            let mut best: Option<(usize, i32)> = None;
            for j in 0..sides.len() {
                if sides[j] != Some(!blue) || pos[j][2] <= 15.0 || ballistic[j] {
                    continue;
                }
                let d = approx(xy[j].0 - u.x, xy[j].1 - u.y);
                let r = if unseen[j] { reach.min(drone_reach) } else { reach };
                let r = if cruise[j] { r.min(cruise_reach) } else { r };
                if d >= r || best.is_some_and(|b| b.1 <= d) {
                    continue;
                }
                if let Some(spot) = heli_spot[j] {
                    let spot = if had == Some(j) { spot * crate::aaa::HELI_KEEP } else { spot };
                    let to = (xy[j].0, xy[j].1, self.flights[j].alt);
                    if d as f64 * M_PER_MAP >= spot || !self.sight_from_ground(u.x, u.y, to) {
                        continue;
                    }
                }
                best = Some((j, d));
            }
            // A KS-19 fires at its battery's Fire Can's track when it reaches it.
            if u.kind == GroundKind::Ks19 {
                let same = |r: usize| c.aaa_blue[r] == blue;
                let radar = crate::aaa::fire_can_of(&self.units, k, same);
                if let Some(j) = radar.and_then(|r| c.aaa_target[r]).filter(|&j| {
                    sides[j] == Some(!blue) && approx(xy[j].0 - u.x, xy[j].1 - u.y) < reach
                }) {
                    best = Some((j, 0));
                }
            }
            let Some((j, _)) = best else {
                continue;
            };
            if pos[j][2] > ceiling {
                continue;
            }
            c.aaa_target[k] = Some(j);
            if (u.kind == GroundKind::Manpads || u.kind.ir_vehicle())
                && self.units[k].cooldown == 0
                && rng.random(100) < 50
            {
                // A missile vehicle (SA-9, SA-13) fires again sooner than a team.
                let vehicle = u.kind.ir_vehicle_missile();
                self.units[k].cooldown = if vehicle.is_some() { 20 } else { 45 } * fs;
                let from = add(u.metres_on(&hills), [0.0, 0.0, 1.5]);
                let d = sub(pos[j], from);
                let dir = mul(d, 1.0 / len(d).max(1.0));
                let missile = vehicle.unwrap_or_else(|| self.manpads_missile(blue));
                launches.push(self.ai_missile(missile, from, dir, j, blue));
            }
        }
        // Missile battery launchers fire on their battery radar's track.
        for k in 0..self.units.len() * ground_fire as usize {
            let u = self.units[k];
            let Some(b) = u.kind.battery_launcher().filter(|_| !u.destroyed && !u.offline()) else {
                continue;
            };
            let blue = c.aaa_blue[k];
            let track = (0..self.units.len()).find_map(|r| {
                let radar = self.units[r];
                (radar.kind == b.radar()
                    && !radar.destroyed
                    && c.aaa_blue[r] == blue
                    && approx(radar.x - u.x, radar.y - u.y) < PATRIOT_LINK)
                    .then_some(c.aaa_target[r])
                    .flatten()
                    .map(|j| (r, j))
            });
            self.units[k].tracking = track.is_some();
            let Some((radar, j)) = track else { continue };
            let from = add(u.metres_on(&hills), [0.0, 0.0, 3.0]);
            let d = sub(pos[j], from);
            let az = d[0].atan2(d[1]);
            self.units[k].aim_az = az as f32;
            let in_air = |m: &AiMissile| {
                m.target == j && m.spec == b.missile() && m.blue == blue && m.station.is_none()
            };
            let salvo = c.missiles.iter().chain(&launches).filter(|m| in_air(m)).count();
            // One launcher at a time: the battery empties the one it has begun first.
            if u.rounds == 0
                || u.cooldown > 0
                || salvo >= PATRIOT_SALVO
                || self.next_launcher(radar) != Some(k)
                || rng.random(100) >= 50
            {
                continue;
            }
            let a = &mut self.units[k];
            a.rounds -= 1;
            a.cooldown = PATRIOT_INTERVAL * fs;
            let el = b.elevation() as f64;
            let dir = [az.sin() * el.cos(), az.cos() * el.cos(), el.sin()];
            let mut m = self.ai_missile(b.missile(), from, dir, j, blue);
            m.radar = Some(radar as u16);
            launches.push(m);
        }
        // The carrier groups' Arleigh Burkes defend them with their Standard missiles: against
        // the sea-skimming missiles on their way at the ships first, then the enemy's aircraft
        // and cruise missiles in reach (the SM-6 its ballistic missiles too). One ship fires
        // at a time, one missile at each target.
        let ships = if ground_fire { self.burkes() } else { Vec::new() };
        if !ships.is_empty() {
            use crate::naval::{SHIP_SAM_INTERVAL, SHIP_SAM_RESTOCK, SHIP_SAM_ROUNDS, ShipSam};
            let spec = self.fleet_sam();
            let (reach, tbm) =
                if spec == crate::naval::SM6 { (SM6_REACH, true) } else { (SM2_REACH, false) };
            let key = |e: &crate::naval::Escort| (e.col, e.row, e.index);
            let mut sams = std::mem::take(&mut self.naval.sams);
            sams.retain(|s| ships.iter().any(|e| key(e) == s.ship));
            for e in &ships {
                if !sams.iter().any(|s| s.ship == key(e)) {
                    sams.push(ShipSam {
                        ship: key(e),
                        rounds: SHIP_SAM_ROUNDS,
                        cooldown: 0,
                        restock: 0,
                    });
                }
            }
            let skimmers: Vec<(u8, [f64; 3])> = self
                .threats()
                .into_iter()
                .filter_map(|t| match t {
                    crate::naval::Threat::Missile(k) => Some((k, self.threat_at(t)?.0)),
                    _ => None,
                })
                .collect();
            let mut fired = false;
            for (n, e) in ships.iter().enumerate() {
                let Some(s) = sams.iter_mut().find(|s| s.ship == key(e)) else { continue };
                s.cooldown = (s.cooldown - 1).max(0);
                s.restock += 1;
                if s.restock >= SHIP_SAM_RESTOCK {
                    s.restock = 0;
                    s.rounds = (s.rounds + 1).min(SHIP_SAM_ROUNDS);
                }
                if fired || s.cooldown > 0 || s.rounds <= 0 {
                    continue;
                }
                let from = self.vls_point(e, n);
                let fleet = |m: &&AiMissile| crate::naval::fleet_missile(m.spec) && m.blue;
                // A sea-skimmer no ship's missile is on its way to yet.
                let skimmer = skimmers
                    .iter()
                    .filter(|&&(k, at)| {
                        len(sub(at, from)) < SHIP_SAM_SEA_REACH
                            && !c
                                .missiles
                                .iter()
                                .chain(&launches)
                                .filter(fleet)
                                .any(|m| m.sea == Some(k))
                    })
                    .min_by(|a, b| len(sub(a.1, from)).total_cmp(&len(sub(b.1, from))))
                    .copied();
                let flight = near(e.x, e.y, false, reach, true, SHIP_SAM_FLOOR, tbm, true)
                    .filter(|&(j, d)| d <= horizon(pos[j][2]))
                    .map(|t| t.0)
                    .filter(|&j| {
                        !c.missiles
                            .iter()
                            .chain(&launches)
                            .filter(fleet)
                            .any(|m| m.sea.is_none() && m.target == j)
                    });
                let at = match (skimmer, flight) {
                    (Some((_, at)), _) => at,
                    (None, Some(j)) => pos[j],
                    (None, None) => continue,
                };
                if rng.random(100) >= 50 {
                    continue;
                }
                // Up out of its cell, leaning the target's way.
                let d = sub(at, from);
                let flat = d[0].hypot(d[1]).max(1.0);
                let dir = [0.2 * d[0] / flat, 0.2 * d[1] / flat, 0.96];
                let mut m = self.ai_missile(spec, from, dir, flight.unwrap_or(0), true);
                if let Some((k, _)) = skimmer {
                    // At a missile: it flies the simple pursuit (`campaign_missiles`).
                    m.sea = Some(k);
                    m.flight = None;
                    m.vel = mul(dir, m.speed * 0.5);
                }
                launches.push(m);
                s.rounds -= 1;
                s.cooldown = SHIP_SAM_INTERVAL;
                fired = true;
            }
            self.naval.sams = sams;
        }
        // Campaign fighters go for the other side's aircraft and fire when in reach. A CAP
        // stays over its airfield and lands when there is nothing left to engage. Strike and
        // recon jets watch the enemy's aircraft about them, shoot at those in reach on their
        // way and turn to fight the one that presses them.
        for i in 0..c.flights.len() {
            let Some(mut f) = c.flights[i] else { continue };
            let striker = matches!(f.role, Role::Strike | Role::Recon) && !f.kamikaze;
            if !(f.role == Role::Fighter || striker) || sides[i].is_none() {
                continue;
            }
            let u = self.flights[i];
            f.cooldown = (f.cooldown - fs).max(0);
            if striker {
                let armed = f.loadout.missiles() > 0 || self.ai_has_gun(u.spec);
                f.target = (0..sides.len())
                    .filter(|&j| sides[j] == Some(!f.blue) && pos[j][2] > 0.0 && !ballistic[j])
                    .map(|j| (j, approx(xy[j].0 - u.x, xy[j].1 - u.y)))
                    .filter(|&(_, d)| d < WATCH)
                    .min_by_key(|&(_, d)| d)
                    .map(|t| t.0)
                    .filter(|_| armed);
                let near = f.target.map(|j| approx(xy[j].0 - u.x, xy[j].1 - u.y));
                if f.fought >= DEFEND_MAX {
                    // Broken off: flying on until its enemy is well away.
                    f.defending = false;
                    if near.is_none_or(|d| d > RELEASE) {
                        f.fought = 0;
                    }
                } else {
                    f.defending = f.target.is_some_and(|j| {
                        let d = approx(xy[j].0 - u.x, xy[j].1 - u.y);
                        let landing = u.flags & (fflags::FINAL | fflags::ROLLOUT) != 0;
                        let pressing = d < PRESS_CLOSE
                            || d < PRESS && points_at(&self.flights[j], &u) > PRESS_COS;
                        !landing && (pressing || f.defending && d < RELEASE)
                    });
                    f.fought = if f.defending { f.fought + 1 } else { 0 };
                }
            } else {
                let cap = f.task == FighterTask::Cap;
                let (ax, ay) = f.anchor;
                let bubble = cap_reach.get(i).copied().flatten().unwrap_or(CAP_BUBBLE);
                let leash = cap_reach.get(i).copied().flatten().map_or(CAP_LEASH, |r| r + r / 4);
                let leashed = cap && approx(u.x - ax, u.y - ay) > leash;
                // A wingman: the enemies round its lead, the one it was told to engage first.
                let wing = f.wing.map(|w| self.wing_bubble(&w));
                // An escort keeps to the enemies near what it escorts (its goal follows it).
                let escort = f.blue && f.hunt.is_some();
                let (gx, gy) = f.goal;
                let in_bubble = |j: usize| {
                    (!cap || approx(xy[j].0 - ax, xy[j].1 - ay) < bubble)
                        && (!escort || approx(xy[j].0 - gx, xy[j].1 - gy) < ESCORT_BUBBLE)
                        && wing.is_none_or(|((wx, wy), r, _)| {
                            let d = approx(xy[j].0 - wx, xy[j].1 - wy);
                            d < r && f.wing.is_some_and(|w| self.wing_takes(&w, j, d))
                        })
                };
                f.target = (0..sides.len())
                    .filter(|&j| {
                        !leashed && sides[j] == Some(!f.blue) && pos[j][2] > 0.0 && !ballistic[j]
                    })
                    .filter(|&j| in_bubble(j))
                    .map(|j| (j, approx(xy[j].0 - u.x, xy[j].1 - u.y)))
                    .filter(|&(j, d)| d < FIGHTER_SEARCH * stealth[j] / 100)
                    .min_by_key(|&(_, d)| d)
                    .map(|t| t.0);
                if let Some((_, _, Some(j))) = wing {
                    f.target = Some(j);
                }
                // A helicopter wingman: only what comes close (or it was told to engage), and
                // only with missiles to fire.
                if f.wing.is_some() && self.aircraft_kind(u.spec) == AircraftKind::Helicopter {
                    let told = wing.and_then(|w| w.2);
                    f.target = f.target.filter(|&j| {
                        f.loadout.missiles() > 0
                            && (Some(j) == told
                                || approx(xy[j].0 - u.x, xy[j].1 - u.y)
                                    < crate::wingman::HELI_AIR_REACH)
                    });
                }
                if cap {
                    let landing = u.flags & (fflags::FINAL | fflags::ROLLOUT) != 0;
                    if f.target.is_some() {
                        f.quiet = 0;
                        // Called back to the fight on its way home.
                        if !landing {
                            self.flights[i].flags &= !fflags::RTB;
                        }
                    } else if u.flags & fflags::RTB == 0 {
                        f.quiet += 1;
                        if f.quiet >= CAP_LINGER || leashed && f.quiet >= CAP_LINGER / 2 {
                            self.flights[i].flags |= fflags::RTB;
                            self.flights[i].wp = f.home;
                        }
                    }
                }
            }
            // Shoot, look, shoot: one of the side's missiles at a time at a target (in the
            // close fight whatever is in reach).
            let in_flight = |j: usize| {
                approx(xy[j].0 - u.x, xy[j].1 - u.y) > CLOSE_FIGHT
                    && c.missiles.iter().chain(&launches).any(|m| {
                        m.target == j
                            && m.ground.is_none()
                            && m.blue == f.blue
                            && !m.decoyed
                            && !m.lost
                    })
            };
            if let Some(j) = f.target
                && f.cooldown == 0
                && !in_flight(j)
            {
                let t = self.flights[j];
                let range = len(sub(pos[j], pos[i]));
                let bearing = crate::math::bearing(t.x - u.x, s16(u.y - t.y));
                let off = bam(crate::math::abs16(s16(bearing - u.heading)));
                // Farther at a target coming on than at one flying away (its missile has it
                // to chase), and well inside the lock range (a shot at its end is wasted).
                let hot = (1.0 + points_at(&t, &u)) / 2.0;
                let share = SHOT_COLD + (SHOT_HOT - SHOT_COLD) * hot;
                let reach = |m: i32| self.missile(m).lock_range as f64 * 1000.0 * share;
                // A strike aircraft on its way keeps its Sidewinders for the fight it is
                // pressed into (its radar missiles it fires at what comes on).
                let mut loadout = f.loadout;
                if striker && !f.defending {
                    loadout
                        .stores
                        .iter_mut()
                        .filter(|s| s.seeker == Seeker::Ir)
                        .for_each(|s| s.count = 0);
                }
                if let Some(k) = loadout.choose(range, off, reach) {
                    let store = &mut f.loadout.stores[k];
                    store.count -= 1;
                    f.cooldown = FIGHTER_RELOAD * fs;
                    let dir = direction(u.heading, u.pitch);
                    launches.push(self.ai_missile(store.missile, pos[i], dir, j, f.blue));
                }
            }
            c.flights[i] = Some(f);
        }
        for m in launches {
            c.launch(m);
        }
        c.rng = rng;
        self.campaign = Some(c);
    }

    pub(crate) fn ai_missile(
        &self,
        spec: i32,
        from: [f64; 3],
        dir: [f64; 3],
        target: usize,
        blue: bool,
    ) -> AiMissile {
        // The batteries', the Chaparral's and the ships' missiles fly the realistic flight.
        let realistic = SamBattery::of_missile(spec).is_some()
            || spec == crate::aaa::MIM72
            || crate::naval::fleet_missile(spec);
        let flight = realistic.then(|| {
            let wu =
                [from[0] / M_PER_WU, 0x10_0000 as f64 - from[1] / M_PER_WU, from[2] / M_PER_WU];
            crate::guidance::launch_ai(spec, wu, [dir[0], -dir[1], dir[2]], self.fs)
        });
        let m = self.missile(spec);
        let speed = (m.max_speed as f64 * 0.5).clamp(300.0, 1200.0);
        let turn = 0.15 + 0.08 * m.turn as f64;
        // Long enough to fly its lock range and a little more.
        let range_m = (m.lock_range as f64 * 1000.0).clamp(3000.0, 120_000.0) * 1.2;
        AiMissile {
            pos: from,
            vel: mul(dir, speed * 0.3),
            spec,
            target,
            speed,
            turn,
            ttl: ((range_m / speed + 3.0) * self.fs as f64) as i32,
            blue,
            ground: None,
            ground_aaa: false,
            arm_checked: false,
            arm_lost: false,
            radar: None,
            guidance: None,
            station: None,
            spoof_checked: false,
            flight,
            decoyed: false,
            seen: false,
            lost: false,
            id: 0,
            sea: None,
        }
    }

    /// The Chaparrals turn and elevate their launch stations: onto the target they have
    /// (`campaign_acquire` picks it once a second), and back to their travel position without
    /// one. A missile leaves its rail only once the rails point at the target and have for a
    /// moment (the seeker's lock), and the next some seconds after it.
    fn campaign_sam_vehicles(&mut self) {
        use crate::aaa::{CHAPARRAL_MISSILES, CHAPARRAL_TRUNNION, CHAPARRAL_TURRET, MIM72};
        // The host's: a mirror gets the stations' aim with the world.
        if self.mirror || !self.units.iter().any(|u| u.kind.sam_vehicle()) {
            return;
        }
        let hills = self.hills();
        let fs = self.fs.max(1);
        let dt = 1.0 / fs as f32;
        let Some(mut c) = self.campaign.take() else { return };
        for k in 0..self.units.len() {
            let u = self.units[k];
            if !u.kind.sam_vehicle() || u.destroyed || u.gone {
                continue;
            }
            let heading = self.unit_heading(k);
            // The rails' trunnions: on the launch station's ring, which stands on the hull.
            let ring = turned(CHAPARRAL_TURRET, heading as f64);
            let hinge = turned(CHAPARRAL_TRUNNION, u.aim_az as f64);
            let pivot = add(add(u.metres_on(&hills), ring), hinge);
            let target = c.aaa_target.get(k).copied().flatten().filter(|&j| {
                !u.offline()
                    && self.flights.get(j).is_some_and(|t| {
                        t.flags & fflags::DESTROYED == 0 && t.flags & fflags::AIRBORNE != 0
                    })
            });
            // Where the rails should point: a little ahead of the target, or along the hull.
            let (az, el) = match target {
                Some(j) => {
                    let t = self.flights[j];
                    let vel = mul(direction(t.heading, t.pitch), t.speed as f64 * 0.514);
                    let (az, el, _) = lead(pivot, flight_metres(&t), vel, CHAPARRAL_LEAD_SPEED);
                    (az as f32, (el as f32).clamp(CHAPARRAL_EL.0, CHAPARRAL_EL.1))
                }
                None => (heading, 0.0),
            };
            let off = (az - u.aim_az + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            let (turn, lift) = (CHAPARRAL_TRAVERSE * dt, CHAPARRAL_ELEVATE * dt);
            let a = &mut self.units[k];
            a.aim_az = (a.aim_az + off.clamp(-turn, turn)).rem_euclid(std::f32::consts::TAU);
            a.aim_el += (el - a.aim_el).clamp(-lift, lift);
            a.cooldown = (a.cooldown - 1).max(0);
            let aligned = target.is_some()
                && off.abs() <= turn.max(CHAPARRAL_ALIGNED)
                && (el - a.aim_el).abs() <= CHAPARRAL_ALIGNED;
            // The seeker needs a moment on the target once the rails are on it.
            if aligned && !a.tracking {
                a.cooldown = a.cooldown.max((CHAPARRAL_LOCK * fs as f64) as i32);
            }
            a.tracking = aligned;
            let Some(j) = target.filter(|_| aligned && a.cooldown == 0 && a.rounds > 0) else {
                continue;
            };
            // The next missile in the rails' firing order leaves from where it hangs.
            let fired = (crate::station::CHAPARRAL_ROUNDS - a.rounds).clamp(0, 3) as usize;
            a.rounds -= 1;
            a.cooldown = (CHAPARRAL_INTERVAL * fs as f64) as i32;
            let (az, el) = (a.aim_az as f64, a.aim_el as f64);
            let [x, y, z] = CHAPARRAL_MISSILES[fired];
            let raised = [x, y * el.cos() - z * el.sin(), y * el.sin() + z * el.cos()];
            let from = add(pivot, turned(raised, az));
            let dir = [az.sin() * el.cos(), az.cos() * el.cos(), el.sin()];
            let mut m = self.ai_missile(MIM72, from, dir, j, c.aaa_blue.get(k) == Some(&true));
            m.radar = Some(k as u16);
            c.launch(m);
        }
        self.campaign = Some(c);
    }

    /// The way ground unit `k`'s hull points (rad, clockwise from north): a vehicle's own
    /// heading, else the way it stands (`crate::aaa::unit_heading`).
    pub fn unit_heading(&self, k: usize) -> f32 {
        self.units.get(k).and_then(|u| u.fine).map_or(crate::aaa::unit_heading(k), |f| f.heading)
    }

    /// A Chaparral's launch station is off its travel position (turned or raised).
    pub(crate) fn sam_vehicle_busy(&self, k: usize) -> bool {
        let Some(u) = self.units.get(k).filter(|u| u.kind.sam_vehicle()) else { return false };
        let off = (u.aim_az - self.unit_heading(k)).rem_euclid(std::f32::consts::TAU);
        u.cooldown > 0 || off.min(std::f32::consts::TAU - off) > 1e-3 || u.aim_el.abs() > 1e-3
    }

    /// Guns that have a target fire bursts of tracers at it.
    fn campaign_guns(&mut self) {
        let hills = self.hills();
        let fs = self.fs.max(1);
        let Some(mut c) = self.campaign.take() else { return };
        let mut rng = c.rng;
        let skill = 1.6 - 0.2 * self.diff as f64;
        for k in 0..self.units.len() {
            let Some(j) = c.aaa_target[k] else { continue };
            let u = &mut self.units[k];
            if u.destroyed
                || u.kind == GroundKind::Manpads
                || u.kind.ir_vehicle()
                || u.kind.unarmed()
                || u.kind.sam_vehicle()
            {
                continue;
            }
            // A Gepard fires what it has (its refill comes from the stockpile), an enemy gun
            // what its magazine holds.
            let gepard = u.kind.blue_gun();
            // A technical's machine gun has the convoy's ammunition boxes (no magazine).
            let technical = u.kind == GroundKind::Technical;
            let dry = c.magazines
                && !gepard
                && !technical
                && c.gun_rounds.get(k).is_some_and(|&n| n <= 0);
            if (gepard && u.rounds <= 0) || dry {
                u.burst = 0;
                continue;
            }
            let t = self.flights[j];
            let to = flight_metres(&t);
            let vel = mul(direction(t.heading, t.pitch), t.speed as f64 * 0.514);
            let from = u.metres_on(&hills);
            let (v0, reach, _) = gun_envelope(u.kind);
            let (az, el, time) = if u.kind == GroundKind::Ks19 {
                crate::aaa::director_lead(from, to, vel, v0)
            } else {
                lead(from, to, vel, v0)
            };
            u.aim_az = az as f32;
            u.aim_el = el as f32;
            u.cooldown = (u.cooldown - 1).max(0);
            if u.burst == 0 && u.cooldown == 0 {
                u.burst = fs * 3 / 2 + rng.random(fs);
            }
            if u.burst <= 0 {
                continue;
            }
            u.burst -= 1;
            let heavy = u.kind == GroundKind::Ks19;
            // A KS-19 laid on its Fire Can's track; by eye without it.
            let ks19 = heavy.then(|| {
                let same = |r: usize| c.aaa_blue.get(r) == c.aaa_blue.get(k);
                let radar = crate::aaa::fire_can_of(&self.units, k, same);
                let laid = radar.is_some_and(|r| c.aaa_target.get(r) == Some(&Some(j)));
                if laid { crate::aaa::KS19_LAID } else { crate::aaa::KS19_BY_EYE }
            });
            let u = &mut self.units[k];
            if u.burst == 0 {
                // The KS-19's 100 mm is loaded by hand: longer between its shots.
                u.cooldown = fs * 2 + rng.random(fs * 3) + if heavy { fs * 3 } else { 0 };
            }
            let flak = u.kind.flak();
            if (flak && u.burst % fs != 0) || (!flak && u.burst & 1 != 0) {
                continue;
            }
            let sigma = ks19.map_or(0.008, |e| e.0)
                * skill
                * if technical { TECHNICAL_SPREAD } else { 1.0 };
            let (a, e) = (az + jitter(&mut rng) * sigma, el + jitter(&mut rng) * sigma);
            let dir = [a.sin() * e.cos(), a.cos() * e.cos(), e.sin()];
            let ttl = match ks19 {
                Some((_, fuse_err)) => time * (1.0 + jitter(&mut rng) * fuse_err),
                None if flak => time,
                None => reach * 1.3 / v0,
            };
            if gepard {
                u.rounds = (u.rounds - 2).max(0);
            } else if technical {
            } else if c.magazines
                && let Some(n) = c.gun_rounds.get_mut(k)
            {
                let per =
                    if flak { crate::munitions::S60_ROUNDS } else { crate::munitions::ZSU_ROUNDS };
                *n = (*n - per).max(0);
            }
            if c.shells.len() < MAX_SHELLS {
                let shell = Shell {
                    pos: add(from, [0.0, 0.0, 1.5]),
                    vel: mul(dir, v0),
                    ttl: ((ttl * fs as f64) as i32).max(1),
                    flak,
                    pilot: 0,
                    heavy,
                };
                if self.record_shells {
                    self.new_ai_shells.push(shell);
                }
                let gun = gepard.then_some(k as u16);
                c.shells.push(AiShell { shell, target: j, ahead: false, gun });
            }
        }
        c.rng = rng;
        self.campaign = Some(c);
    }

    /// Fighters with their target close ahead fire bursts of their guns at it.
    fn campaign_fighter_guns(&mut self) {
        let fs = self.fs.max(1);
        let Some(mut c) = self.campaign.take() else { return };
        let mut rng = c.rng;
        let sigma = 0.006 * (1.6 - 0.2 * self.diff as f64);
        for i in 0..c.flights.len() {
            let Some(mut f) = c.flights[i] else { continue };
            let spec = self.flights[i].spec;
            if f.role != Role::Fighter && !(f.defending && self.ai_has_gun(spec)) {
                continue;
            }
            if f.burst < 0 {
                f.burst += 1;
                c.flights[i] = Some(f);
                continue;
            }
            let u = self.flights[i];
            let t = f.target.and_then(|j| self.flights.get(j).copied()).unwrap_or_default();
            let alive = u.flags & fflags::DESTROYED == 0
                && t.flags & fflags::DESTROYED == 0
                && t.flags & fflags::AIRBORNE != 0;
            let from = flight_metres(&u);
            let to = flight_metres(&t);
            let nose = direction(u.heading, u.pitch);
            let own = mul(nose, u.speed as f64 * 0.514);
            // Lead against the target's motion relative to the fighter.
            let rel = sub(mul(direction(t.heading, t.pitch), t.speed as f64 * 0.514), own);
            let (az, el, _) = lead(from, to, rel, FIGHTER_GUN_V0);
            let aim = [az.sin() * el.cos(), az.cos() * el.cos(), el.sin()];
            let cos = aim[0] * nose[0] + aim[1] * nose[1] + aim[2] * nose[2];
            let sight =
                alive && len(sub(to, from)) < FIGHTER_GUN_REACH && cos > FIGHTER_GUN_CONE.cos();
            if f.burst == 0 && sight {
                f.burst = fs + rng.random(fs);
            }
            if f.burst > 0 {
                let fire = sight && f.burst & 1 == 0;
                f.burst -= 1;
                if f.burst == 0 {
                    f.burst = -(fs * 2 + rng.random(fs * 2));
                }
                if fire && c.shells.len() < MAX_SHELLS {
                    let (a, e) = (az + jitter(&mut rng) * sigma, el + jitter(&mut rng) * sigma);
                    let dir = [a.sin() * e.cos(), a.cos() * e.cos(), e.sin()];
                    let ttl = FIGHTER_GUN_REACH * 1.5 / FIGHTER_GUN_V0;
                    let shell = Shell {
                        pos: add(from, mul(nose, 10.0)),
                        vel: add(mul(dir, FIGHTER_GUN_V0), own),
                        ttl: ((ttl * fs as f64) as i32).max(1),
                        flak: false,
                        pilot: 0,
                        heavy: false,
                    };
                    if self.record_shells {
                        self.new_ai_shells.push(shell);
                    }
                    let target = f.target.unwrap_or(0);
                    c.shells.push(AiShell { shell, target, ahead: false, gun: None });
                }
            }
            c.flights[i] = Some(f);
        }
        c.rng = rng;
        self.campaign = Some(c);
    }

    fn campaign_missiles(&mut self) {
        let dt = 1.0 / self.fs.max(1) as f64;
        let hills = self.hills();
        let terrain = self.terrain();
        let Some(mut c) = self.campaign.take() else { return };
        let mut rng = c.rng;
        // Aircraft hit, the SAM radar credited and the console that fired, where they were hit.
        let mut kills: Vec<(usize, Option<u16>, Option<u16>, i32, i32, i32)> = Vec::new();
        let mut pops: Vec<(i32, i32, i32)> = Vec::new();
        let mut ground_hits = Vec::new();
        // Sea-skimmers (enemy missile slots) a ship's missile brought down, and where.
        let mut sea_kills: Vec<(usize, [f64; 3])> = Vec::new();
        let silent: Vec<usize> =
            c.defence.stations.iter().filter(|s| s.radar_off).map(|s| s.unit as usize).collect();
        c.missiles.retain_mut(|m| {
            m.ttl -= 1;
            let start = m.pos;
            // A strike aircraft's weapon flies at its object (an anti-radiation missile at its
            // radar) and hits it there.
            if let Some(g) = m.ground {
                let at = if m.ground_aaa {
                    let u = self.units.get(g).copied().unwrap_or_default();
                    add(u.metres_on(&hills), [0.0, 0.0, 3.0])
                } else {
                    let o = self.objects.get(g).copied().unwrap_or_default();
                    let (e, n) = (o.x as f64 * M_PER_MAP, (0x8000 - o.y) as f64 * M_PER_MAP);
                    [e, n, hills.ground_m(e, n) as f64 + 5.0]
                };
                let to = sub(at, m.pos);
                if m.ground_aaa && !m.arm_checked && silent.contains(&g) {
                    m.arm_checked = true;
                    m.arm_lost = crate::station::arm_lost(&mut rng, &mut m.vel, len(to));
                }
                // One that lost its radar flies on unguided, falls and blows up where it
                // comes down.
                if m.arm_lost {
                    m.vel[2] -= 9.81 * dt;
                }
                let v = len(m.vel).max(1.0);
                let speed = (v + m.speed * dt * 1.5).min(m.speed);
                let k = if m.arm_lost { 0.0 } else { (m.turn * dt * 4.0).min(1.0) };
                let dir = add(mul(m.vel, (1.0 - k) / v), mul(to, k / len(to).max(1e-6)));
                let dir = mul(dir, 1.0 / len(dir).max(1e-9));
                let step = mul(dir, speed * dt);
                if crate::aaa::closest(sub(m.pos, at), step) < FUSE {
                    pops.push(metres_map(at));
                    let pk = if m.spec == BOMBS { BOMB_PK } else { GROUND_PK };
                    if rng.random(1000) < pk {
                        ground_hits.push((g, m.ground_aaa));
                    }
                    return false;
                }
                m.vel = mul(dir, speed);
                m.pos = add(m.pos, step);
                // Short of its target it keeps over the hills and mountains on the way.
                if !m.arm_lost && (at[0] - m.pos[0]).hypot(at[1] - m.pos[1]) > STRIKE_DIVE_M {
                    m.pos[2] = m.pos[2].max(terrain.ground_m(m.pos[0], m.pos[1]) + STRIKE_CLEAR_M);
                }
                if (m.arm_lost && m.pos[2] <= at[2] - 3.0) || terrain.struck(start, m.pos) {
                    pops.push(metres_map(m.pos));
                    return false;
                }
                return m.ttl > 0 && m.pos[2] > 0.0;
            }
            // A ship's missile at a sea-skimmer: it turns onto it and goes off beside it; with
            // its target gone it is destroyed.
            if let Some(slot) = m.sea {
                let Some((at, _)) = self.threat_at(crate::naval::Threat::Missile(slot)) else {
                    pops.push(metres_map(m.pos));
                    return false;
                };
                let to = sub(at, m.pos);
                let v = len(m.vel).max(1.0);
                let speed = (v + m.speed * dt * 1.5).min(m.speed);
                let k = (m.turn * dt * 8.0).min(1.0);
                let dir = add(mul(m.vel, (1.0 - k) / v), mul(to, k / len(to).max(1e-6)));
                let dir = mul(dir, 1.0 / len(dir).max(1e-9));
                let step = mul(dir, speed * dt);
                if crate::aaa::closest(sub(m.pos, at), step) < FUSE {
                    if rng.random(1000) < MISSILE_PK {
                        sea_kills.push((slot as usize, at));
                    } else {
                        pops.push(metres_map(at));
                    }
                    return false;
                }
                m.vel = mul(dir, speed);
                m.pos = add(m.pos, step);
                return m.ttl > 0 && m.pos[2] > 0.0;
            }
            let t = self.flights.get(m.target).copied().unwrap_or_default();
            let alive = t.flags & fflags::DESTROYED == 0 && t.flags & fflags::AIRBORNE != 0;
            let alive =
                alive && !m.decoyed && !m.lost && !Sim::spoofed(&mut rng, m, flight_metres(&t));
            // With nothing to steer for it destroys itself before long.
            let spent = (SELF_DESTRUCT / dt) as i32;
            // The Patriot: its own flight, steered while it has its target.
            if let Some(mut pm) = m.flight {
                let target = alive.then(|| self.unit_target(m.target));
                let vmax = self.guided_vmax(m.spec);
                let step = crate::guidance::flight_step(
                    &mut pm,
                    vmax,
                    FUSE / M_PER_WU,
                    self.fs,
                    target,
                    target,
                    0.0,
                );
                let f = pm.flight.unwrap_or_default();
                let q = |a: i32| a as f64 / ROUND_FINE as f64;
                m.pos = [
                    q(f.x) * M_PER_WU,
                    (0x10_0000 as f64 - q(f.y)) * M_PER_WU,
                    q(f.alt) * M_PER_WU,
                ];
                m.vel = [q(f.vx) * M_PER_WU, -q(f.vy) * M_PER_WU, q(f.vz) * M_PER_WU];
                m.lost |= f.lost;
                if !alive || m.lost {
                    pm.ttl = pm.ttl.min(spent);
                }
                m.flight = Some(pm);
                return match step {
                    crate::guidance::Step::Fused => {
                        let (x, y, alt) = metres_map(m.pos);
                        pops.push((x, y, alt));
                        if alive && rng.random(1000) < MISSILE_PK {
                            kills.push((m.target, m.radar, m.station, x, y, alt));
                        }
                        false
                    }
                    crate::guidance::Step::Ground => false,
                    crate::guidance::Step::Flying if terrain.struck(start, m.pos) => {
                        pops.push(metres_map(m.pos));
                        false
                    }
                    crate::guidance::Step::Flying if pm.ttl <= 0 => {
                        pops.push(metres_map(m.pos));
                        false
                    }
                    // Spent (too slow to catch anything): it falls and is gone.
                    crate::guidance::Step::Flying => !f.stalled,
                };
            }
            // Accelerate to speed, turn towards where it meets the target, else fly on.
            let v = len(m.vel).max(1.0);
            let speed = (v + m.speed * dt * 1.5).min(m.speed);
            let mut dir = mul(m.vel, 1.0 / v);
            let to = sub(flight_metres(&t), m.pos);
            if alive {
                let off = dot(dir, to) / len(to).max(1e-6);
                m.lost = m.seen && off < SEEKER_LOSES;
                m.seen |= off > SEEKER_SEES;
            }
            let alive = alive && !m.lost;
            let tv = if alive { self.flight_velocity(m.target) } else { [0.0; 3] };
            let tv = [tv[0] * M_PER_WU, -tv[1] * M_PER_WU, tv[2] * M_PER_WU];
            if alive {
                let want = add(to, mul(tv, meeting_secs(to, tv, speed.max(m.speed * 0.5))));
                let want = mul(want, 1.0 / len(want).max(1e-6));
                let k = (m.turn * dt * 4.0).min(1.0);
                dir = add(mul(dir, 1.0 - k), mul(want, k));
                dir = mul(dir, 1.0 / len(dir).max(1e-9));
            } else {
                m.ttl = m.ttl.min(spent);
            }
            let step = mul(dir, speed * dt);
            if alive {
                // (The target flies on during the step too.)
                if crate::aaa::closest(mul(to, -1.0), sub(step, mul(tv, dt))) < FUSE {
                    let (x, y, alt) = metres_map(m.pos);
                    pops.push((x, y, alt));
                    if rng.random(1000) < SIMPLE_PK {
                        kills.push((m.target, m.radar, m.station, x, y, alt));
                    }
                    return false;
                }
            }
            m.vel = mul(dir, speed);
            m.pos = add(m.pos, step);
            if terrain.struck(start, m.pos) {
                pops.push(metres_map(m.pos));
                return false;
            }
            if m.ttl <= 0 || m.pos[2] <= 0.0 {
                pops.push(metres_map(m.pos));
                return false;
            }
            true
        });
        c.rng = rng;
        self.campaign = Some(c);
        for (slot, at) in sea_kills {
            self.sea_missile_down(slot, at);
        }
        for (x, y, alt) in pops {
            self.emit(SimEvent::Explosion { x, y, alt, kind: -6 });
        }
        let hit: Vec<usize> = kills.iter().map(|k| k.0).collect();
        for j in self.small_survive(hit, crate::uav::MISSILE_HIT) {
            let k = kills.iter().find(|k| k.0 == j);
            let (radar, station) = (k.and_then(|k| k.1), k.and_then(|k| k.2));
            // A console's missile: the player manning it shot it down.
            let by = station.and_then(|s| self.manned_by(s as usize));
            self.ai_kill_by(j, radar, by);
        }
        for (g, aaa) in ground_hits {
            if aaa {
                self.aaa_struck(g);
            } else {
                self.remove_object(g);
            }
        }
    }

    fn campaign_shells(&mut self) {
        let dt = 1.0 / self.fs.max(1) as f64;
        let Some(mut c) = self.campaign.take() else { return };
        let mut rng = c.rng;
        let mut kills = Vec::new();
        let mut bursts = Vec::new();
        let mut down = Vec::new();
        let terrain = self.terrain();
        c.shells.retain_mut(|s| {
            let t = self.flights.get(s.target).copied().unwrap_or_default();
            let tp = flight_metres(&t);
            let step = mul(s.shell.vel, dt);
            let rel = sub(s.shell.pos, tp);
            let from = s.shell.pos;
            s.shell.pos = add(s.shell.pos, step);
            s.shell.vel[2] -= G * dt;
            s.shell.ttl -= 1;
            if s.shell.pos[2] < 0.0 || terrain.struck(from, s.shell.pos) {
                down.push(([s.shell.pos[0], s.shell.pos[1]], s.shell.flak));
                return false;
            }
            let alive = t.flags & fflags::DESTROYED == 0 && t.flags & fflags::AIRBORNE != 0;
            let near = crate::aaa::closest(rel, step);
            if s.shell.flak && s.shell.ttl <= 0 {
                // A programmed round bursts where its last stretch passes the target.
                let kill = if s.ahead {
                    let back = sub(s.shell.pos, step);
                    let k = (-dot(rel, step) / dot(step, step).max(1e-9)).clamp(0.0, 1.0);
                    bursts.push((metres_map(add(back, mul(step, k))), false));
                    Sim::ahead_kills(&mut rng, near)
                } else {
                    bursts.push((metres_map(s.shell.pos), s.shell.heavy));
                    let size = if s.shell.heavy { crate::aaa::HEAVY_FLAK } else { 1.0 };
                    len(sub(s.shell.pos, tp)) < 30.0 * size && rng.random(1000) < 400
                };
                if alive && kill {
                    kills.push((s.target, s.gun));
                }
                return false;
            }
            if !s.shell.flak && alive && near < TRACER_RADIUS && rng.random(1000) < TRACER_HIT {
                kills.push((s.target, s.gun));
                return false;
            }
            s.shell.ttl > 0
        });
        c.rng = rng;
        self.campaign = Some(c);
        self.shells_down(down);
        for ((x, y, alt), heavy) in bursts {
            self.emit(SimEvent::Flak { x, y, alt, heavy });
        }
        for (j, gun) in kills {
            if !self.small_survive(vec![j], crate::uav::SHELL_HIT).is_empty() {
                // A manned Gepard's round: its gunner's kill.
                let by = gun.and_then(|g| self.manned_by(g as usize));
                self.ai_kill_by(j, gun, by);
            }
        }
    }

    /// The AI's kills that stand: a command center's drone, a small target, is brought down
    /// only `per_mille` of the times an aircraft would be.
    fn small_survive(&mut self, kills: Vec<usize>, per_mille: i32) -> Vec<usize> {
        let small: Vec<bool> = kills
            .iter()
            .map(|&j| self.campaign_flight(j).is_some_and(|f| f.role == Role::Uav))
            .collect();
        let Some(c) = self.campaign.as_mut() else { return kills };
        kills
            .into_iter()
            .zip(small)
            .filter(|&(_, small)| !small || c.rng.random(1000) < per_mille)
            .map(|(j, _)| j)
            .collect()
    }

    /// An AI aircraft destroyed by the air defences or a drone, by a missile of SAM radar
    /// `radar` (AAA unit) if any; `by`: the player at the console that fired (his kill),
    /// else the AI's.
    pub(crate) fn ai_kill_by(&mut self, j: usize, radar: Option<u16>, by: Option<u8>) {
        let Some(u) = self.flights.get(j).copied() else { return };
        if u.flags & fflags::DESTROYED != 0 {
            return;
        }
        if let Some(Some(f)) = self.campaign.as_mut().and_then(|c| c.flights.get_mut(j)) {
            f.killed_by_ai = by.is_none();
            f.killed_by = by;
            f.killed_by_radar = radar;
        }
        self.flights[j].flags |= fflags::DESTROYED;
        let name = self.ac_type(u.spec).name.clone();
        self.msg(text!("sim-shot-down", target = name.to_string()));
        self.emit(SimEvent::Explosion { x: u.x, y: u.y, alt: u.alt, kind: 0x10 });
        self.emit(SimEvent::AircraftDestroyed { unit: j, spec: u.spec, by });
    }

    /// A SEAD aircraft's anti-radiation missile destroyed air defence unit `k`.
    pub(crate) fn aaa_struck(&mut self, k: usize) {
        let Some(a) = self.units.get(k).copied().filter(|a| !a.destroyed) else { return };
        let u = &mut self.units[k];
        u.destroyed = true;
        u.burst = 0;
        u.tracking = false;
        self.msg(text!("sim-destroyed", target = a.kind.name_on(self.aaa_blue(k)).to_string()));
        self.emit(SimEvent::Explosion { x: a.x, y: a.y, alt: 0, kind: 0x10 });
        self.emit(SimEvent::AaaDestroyed { unit: k, by: None });
    }

    /// The AI's missiles in flight (metres east, north, up; velocity).
    pub fn ai_missiles(&self) -> &[AiMissile] {
        self.campaign.as_ref().map_or(&[], |c| &c.missiles)
    }

    /// The AI's tracers and shells in flight.
    pub fn ai_shells(&self) -> impl Iterator<Item = &Shell> {
        self.campaign.as_ref().into_iter().flat_map(|c| c.shells.iter().map(|s| &s.shell))
    }

    /// Campaign: the ground units of CAS flight `tag`'s objective (`Sim::units` indices).
    pub fn set_cas_units(&mut self, tag: u32, units: &[u32]) {
        let Some(c) = self.campaign.as_mut() else { return };
        c.cas_units.retain(|(t, _)| *t != tag);
        if !units.is_empty() {
            c.cas_units.push((tag, units.iter().map(|&k| k as u16).collect()));
        }
        // The flights that are gone forget theirs.
        let flying: Vec<u32> = c.flights.iter().flatten().map(|f| f.tag).collect();
        c.cas_units.retain(|(t, _)| *t == tag || flying.contains(t));
    }

    /// The AI's tracers in the air: the flight unit each is fired at, and the gun (AAA unit)
    /// of a Gepard's round.
    pub fn ai_shell_targets(&self) -> impl Iterator<Item = (usize, Option<u16>)> + '_ {
        self.campaign.as_ref().into_iter().flat_map(|c| c.shells.iter().map(|s| (s.target, s.gun)))
    }

    /// Campaign frame without the player: the world goes on.
    pub(crate) fn step_absent(&mut self) {
        if self.frame & 7 == 0 {
            self.update_base_traffic();
        }
        if self.frame & 0x7F == 0x40 && self.traffic_base >= 0 {
            self.spawn_traffic();
        }
        self.update_aircraft(&[]);
        self.update_campaign();
        // The AI's submarine hunts go on with nobody in the air.
        self.update_asw(&[]);
        self.update_naval();
        self.update_effects();
        self.tick_frames += 1;
        if self.tick_frames >= self.fs {
            self.tick_frames = 0;
            self.mission_tick += 1;
        }
        self.frame = (self.frame + 1) & 0xFFFF;
        // A server sends the world by its steps (its players on the Ops screen see it move).
        self.steps = self.steps.wrapping_add(1);
    }
}

/// Unit vector (east, north, up) of a heading and pitch (BAM).
pub(crate) fn direction(heading: i32, pitch: i32) -> [f64; 3] {
    let (h, p) = (bam(heading), bam(pitch));
    [h.sin() * p.cos(), h.cos() * p.cos(), p.sin()]
}

/// A gun's aiming error: roughly normal, about unit spread.
pub(crate) fn jitter(rng: &mut Rng) -> f64 {
    (0..3).map(|_| rng.random(1000) as f64 / 1000.0).sum::<f64>() * 1.15 - 1.73
}

/// The cosine of how far off its nose aircraft `a` has aircraft `b`.
fn points_at(a: &FlightUnit, b: &FlightUnit) -> f64 {
    let to = crate::math::bearing(b.x - a.x, s16(a.y - b.y));
    bam(s16(to - a.heading)).cos()
}

fn bam(a: i32) -> f64 {
    s16(a) as f64 / 65536.0 * std::f64::consts::TAU
}

/// A side's tank and infantry fighting vehicle.
pub fn garrison_kinds(blue: bool) -> (GroundKind, GroundKind) {
    if blue {
        (GroundKind::Leopard2, GroundKind::Bradley)
    } else {
        (GroundKind::T90, GroundKind::Bmp2)
    }
}

/// A KS-19 battery's Fire Can tracks an aircraft this far (map units, ~25 km) and this high
/// above the ground clutter (m).
const FIRE_CAN_REACH: i32 = 1600;
const FIRE_CAN_FLOOR: f64 = 60.0;

/// Muzzle velocity (m/s), slant range (m) and highest target (m) of a gun.
fn gun_envelope(kind: GroundKind) -> (f64, f64, f64) {
    match kind {
        GroundKind::Zsu => (970.0, 2500.0, 2000.0),
        GroundKind::S60 | GroundKind::Zsu572 => (1000.0, 6000.0, 4500.0),
        GroundKind::Manpads => (0.0, 5000.0, 3500.0),
        GroundKind::Gepard => (1175.0, 3500.0, 3000.0),
        GroundKind::Technical => (840.0, TECHNICAL_REACH, 500.0),
        GroundKind::Ks19 => (1000.0, 12_500.0, 9_000.0),
        GroundKind::M163 => (1030.0, M163_REACH, 1500.0),
        GroundKind::Chaparral => (0.0, 6000.0, 3000.0),
        GroundKind::Sa9 => (0.0, 4200.0, 3500.0),
        GroundKind::Sa13 => (0.0, 5000.0, 3500.0),
        _ => (0.0, 0.0, 0.0),
    }
}

/// A supply convoy's technical: its heavy machine gun fires at drones (only) this close (m,
/// slant range), this many times less accurately than an air defence gun.
pub const TECHNICAL_REACH: f64 = 600.0;
/// The M163's Vulcan: its reach at an aircraft (m, slant range; some 1.2 km effective).
pub const M163_REACH: f64 = 2000.0;
const TECHNICAL_SPREAD: f64 = 4.0;

/// How far a gun or a MANPADS team engages (map units).
pub fn gun_reach(kind: GroundKind) -> f32 {
    (gun_envelope(kind).1 / M_PER_MAP) as f32
}

/// Metres (east, north, up) to map x, y and altitude (world units).
pub(crate) fn metres_map(p: [f64; 3]) -> (i32, i32, i32) {
    ((p[0] / M_PER_MAP) as i32, 0x8000 - (p[1] / M_PER_MAP) as i32, (p[2] / M_PER_WU) as i32)
}
