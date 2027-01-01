pub mod aaa;
pub mod ai_loadout;
pub mod air_picture;
pub mod alarm;
pub mod apron;
pub mod asw;
pub mod awacs;
pub mod ballistics;
pub mod campaign;
pub mod carried;
mod cannon;
pub mod catapult;
pub mod claims;
pub mod custom;
pub mod data;
pub mod math;
pub mod rng;
pub mod types;
pub mod units;

mod ai;
pub mod ai_flight;
pub mod ai_missions;
pub mod crew;
pub mod csar;
mod damage;
pub mod dlz;
pub mod drones;
mod enemy_air;
pub mod era;
pub mod ground;
pub mod guidance;
pub mod gunship;
mod hitbox;
pub use hitbox::{aircraft_middle_m, aircraft_tail_m};
mod hitbox_table;
pub use stealth_mission::hills;
pub mod f117;
pub mod jamming;
pub mod jp233;
pub mod lights;
mod missiles;
pub mod munitions;
pub mod naval;
pub mod net;
mod objectives;
pub mod paradrop;
mod pilot;
mod radar;
mod sam_launchers;
pub mod relief;
pub mod rockets;
mod runway_damage;
pub mod score;
pub mod sead;
pub mod sfw;
// Public aliases preserve callers and recording/protocol compatibility.
pub use f117::sigint;
pub mod slam;
pub mod standoff;
pub mod station;
pub mod strike_missiles;
pub mod supply;
mod targeting;
pub mod terrain_follow;
mod tiles;
pub mod uav;
mod weapons;
mod weather;
mod wing_ground;
pub mod wing_sweep;
pub mod wingman;

pub use data::{
    AircraftKind, AircraftType, MissileType, Parking, Runway, SimData, TheaterTiles, ThreatType, Town,
    WeaponType,
};
pub use pilot::{Pilot, PilotEvent};
pub use radar::jammer_type;
pub use radar::{
    DetectCtx, F22_RCS, F117_RCS, LOW_LEVEL_FT, MAST, Pose, RADAR_EMV, TORNADO_LOW_LEVEL_FT,
    aspect_factor, aspect_lobes, comanche_signature, detect, emv,
};
pub use rng::Rng;
pub use targeting::{HELMET_SEEKER, SEEKER_GIMBAL};
pub use types::*;

use math::{s16, view_z};
use serde::{Deserialize, Serialize};
use stealth_mission::Mission;

/// Number of projectile slots (0..7 enemy, 8..13 the active pilot's: six, for an F-14's
/// Phoenix salvo).
pub const N_PROJ: usize = 14;
/// Enemy missile slots (shared by all the pilots they go for) and each pilot's own.
pub const ENEMY_SLOTS: usize = 8;
pub const PILOT_SLOTS: usize = N_PROJ - ENEMY_SLOTS;
/// Pilots a simulation takes at most (coop players).
pub const MAX_PILOTS: usize = 64;

/// Player-derived values of the current frame (in the sim's units).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    /// World units, y north.
    pub wx: i32,
    pub wy: i32,
    /// Map units, y south.
    pub mx: i32,
    pub my: i32,
    /// True altitude ft and compressed viewZ.
    pub alt: i32,
    pub view_z: i32,
    pub heading: i32,
    pub pitch: i32,
    pub roll: i32,
    /// knots * 27 and knots.
    pub velocity: i32,
    pub knots: i32,
    /// Climb rate (ft/s).
    #[serde(default)]
    pub climb: i32,
    /// Height above the ground (ft).
    #[serde(default)]
    pub height: i32,
}

fn no_objects(n: &usize) -> bool {
    *n == 0
}

/// An array that got longer since it was saved: what the save does not have at its end is empty.
pub(crate) fn padded<'de, D, T, const N: usize>(d: D) -> Result<[T; N], D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default + Copy,
{
    struct Padded<T, const N: usize>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de> + Default + Copy, const N: usize> serde::de::Visitor<'de>
        for Padded<T, N>
    {
        type Value = [T; N];

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "an array of at most {N}")
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<[T; N], A::Error> {
            let mut out = [T::default(); N];
            for slot in &mut out {
                let Some(v) = a.next_element()? else { break };
                *slot = v;
            }
            Ok(out)
        }
    }
    // (As serde reads any array: the other formats' bytes stay the same.)
    d.deserialize_tuple(N, Padded(std::marker::PhantomData))
}

/// The complete simulation state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sim {
    // ---- static data ----
    pub(crate) threats: Vec<ThreatType>,
    /// Aircraft types, including the running kill counters.
    pub aircraft_types: Vec<AircraftType>,
    pub(crate) missile_types: Vec<MissileType>,
    pub(crate) weapon_types: Vec<WeaponType>,
    pub(crate) compat: Vec<[i8; 16]>,
    pub(crate) maneuver: Vec<i16>,
    pub(crate) trig: math::Trig,
    pub(crate) tiles: Option<TheaterTiles>,
    /// Where the ground units cannot stand (the host's terrain; not sent, not saved).
    #[serde(skip)]
    pub(crate) water: aaa::Water,
    /// The strategic facilities' grounds the hills are level under (metres east, north,
    /// radius: `level_structures`; not sent, not saved).
    #[serde(skip)]
    pub(crate) levelled: Vec<(f64, f64, f64)>,
    pub opts: SimOptions,

    // ---- mission settings ----
    pub(crate) diff: i32,
    pub(crate) roe: i32,
    pub(crate) night: bool,
    pub theater: usize,
    /// The aircraft and air defences of the era flown in when it is not the theater's own
    /// (`stealth_mission::eras`; none: the classic choices).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roster: Option<stealth_mission::eras::Roster>,
    /// Runway direction of the theater (+1 / -1).
    pub(crate) ns: i32,

    pub(crate) rng: Rng,
    /// Frame counter (16-bit).
    pub(crate) frame: i32,
    /// Mission clock (+1 every fs frames).
    pub(crate) mission_tick: i32,
    pub(crate) tick_frames: i32,
    pub(crate) fs: i32,

    // ---- player ----
    /// The pilot whose turn it is (one per player; see `pilot.rs`).
    pub(crate) pl: Pilot,
    /// All the pilots by id; the active one's entry is a placeholder.
    #[serde(default)]
    pub(crate) parked: Vec<Pilot>,
    /// The pilot each enemy missile slot, flight unit, ground site and AAA unit goes for.
    #[serde(default)]
    pub(crate) proj_pilot: [u8; ENEMY_SLOTS],
    #[serde(default)]
    pub(crate) flight_pilot: Vec<u8>,
    /// Each flight unit's velocity over its last frame (wu/s: east, south, up), as it really
    /// moved ([`Sim::flight_velocity`]).
    #[serde(skip)]
    pub(crate) flight_vel: Vec<[f32; 3]>,
    /// Realistic AI flight ([`ai_flight`]): each flight unit's flight model and pilot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) ai_flight: Vec<ai_flight::AiFlight>,
    /// The pilots' air-to-air missiles homing on flight units, as of the last frame.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) unit_threats: Vec<ai_flight::UnitThreat>,
    /// Tests: the AI's pilots ignore the missiles coming for them.
    #[serde(skip)]
    pub(crate) ai_no_evasion: bool,
    /// Tests: the AI's pilots release no flares or chaff.
    #[serde(skip)]
    pub(crate) ai_no_cms: bool,
    #[serde(default)]
    pub(crate) site_pilot: Vec<u8>,
    #[serde(default)]
    pub(crate) aaa_pilot: Vec<u8>,
    /// The pilot the theater alarm is about.
    #[serde(default)]
    pub(crate) alarm_pilot: u8,
    /// The pilot whose weapon is being flown (kills are his).
    #[serde(skip)]
    pub(crate) credit: Option<u8>,
    /// The weapon (type index) being flown for him, for the kills' record.
    #[serde(skip)]
    pub(crate) credit_weapon: Option<i16>,
    /// The local player's radar is switched off (standby): the friendly side's air picture
    /// leaves out what it would see (set by the client).
    #[serde(skip)]
    pub(crate) player_radar_off: bool,

    // ---- world ----
    pub(crate) objects: Vec<GroundObject>,
    pub(crate) ground_units: usize,
    /// How many of the objects, at their end, go with a custom mission's ground units
    /// (`carried.rs`).
    #[serde(default, skip_serializing_if = "no_objects")]
    pub(crate) placed: usize,
    pub(crate) woc: usize,
    /// Per shape; low nibble = weapon suitability class, 0 = not a tile target.
    pub(crate) shape_class: Vec<u8>,
    /// Tile objects destroyed, per base shape.
    pub(crate) tile_hits: Vec<u8>,
    pub(crate) grid: Vec<u8>,
    /// The theater's size (left out: classic).
    #[serde(default, skip_serializing_if = "stealth_formats::Span::is_classic")]
    pub span: stealth_formats::Span,
    pub(crate) names: Vec<String>,
    pub(crate) land_rubble: i32,
    pub(crate) water_rubble: i32,
    /// Shape to draw for each world object (changes when destroyed).
    pub(crate) display_shape: Vec<i32>,
    pub(crate) flights: Vec<FlightUnit>,
    /// Flight unit the escorts follow, -1 none.
    pub(crate) escort_leader: i32,
    /// A routine flight behind the lines (`Mission::quiet`): the enemy's fighters stay down.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) quiet: bool,
    /// An escorted airlift: how many more enemy fighters may scramble (no more than the
    /// escort can take on), None unlimited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) scrambles_left: Option<u8>,
    /// A single mission's choice of enemy aircraft ([`enemy_air`]).
    #[serde(default, skip_serializing_if = "stealth_mission::Amount::is_normal")]
    pub(crate) enemy_aircraft: stealth_mission::Amount,
    /// A single mission's SEAD package still to take off ([`sead`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) sead: Option<sead::SeadPackage>,
    #[serde(deserialize_with = "padded")]
    pub(crate) proj: [Projectile; N_PROJ],
    pub(crate) bullets: Vec<Bullet>,
    /// Number of player gun-round slots (enemy rounds follow them).
    pub(crate) n_bullets: usize,
    pub(crate) smoke: [Smoke; 16],
    /// Smoke source object (-1 aircraft / none).
    pub(crate) smoke_src: i32,
    pub(crate) wreck: Wreck,
    pub(crate) flash: Flash,
    pub(crate) tile_damage: Vec<TileDamage>,

    // ---- threat state ----
    /// Theater alarm timer, frames left.
    pub(crate) alarm_timer: i32,
    /// Alarm seen in the current 128-frame window / the previous one.
    pub(crate) alarm_window: i32,
    pub(crate) alarm_last: i32,
    /// Where the defences think the player is: map position, viewZ, heading.
    pub(crate) ref_x: i32,
    pub(crate) ref_y: i32,
    pub(crate) ref_alt: i32,
    pub(crate) ref_heading: i32,
    pub(crate) traffic_base: i32,
    pub(crate) traffic_toggle: bool,
    /// Flight units of the mission (its last 4 are the base traffic); units added later
    /// (drones, rescue helicopters) follow them.
    #[serde(default)]
    pub(crate) mission_flights: usize,
    /// Attack drones of the mission (their flight units follow the mission's own).
    #[serde(default)]
    pub(crate) drones: Option<drones::Drones>,
    /// Map positions of everything destroyed on the ground (campaign damage).
    #[serde(default)]
    pub(crate) destroyed_at: Vec<(i32, i32)>,
    /// Light for visual identification, 0 (moonless night) .. 255 (day), from the renderer's
    /// continuous time of day; None: the mission's day or night.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) visual_light: Option<u8>,
    /// Ground units: low-level air defences (`SimOptions::air_defence`) and the campaign's
    /// armour; then the shells and random stream.
    #[serde(default, rename = "aaa", skip_serializing_if = "Vec::is_empty")]
    pub(crate) units: Vec<aaa::GroundUnit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) aaa_shells: Vec<aaa::Shell>,
    /// Where shells came down on the ground (metres east, north) and if they were flak, since
    /// [`Sim::take_shell_impacts`] (only drawn).
    #[serde(skip)]
    pub(crate) shell_impacts: Vec<([f64; 2], bool)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) aaa_rng: Option<Rng>,
    /// The AC-130s' side gun shells in flight ([`gunship`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) side_shells: Vec<gunship::SideShell>,
    /// Damage gun rounds and the side guns did to each unit (`units` index; 100 destroys it,
    /// [`cannon`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) gun_wear: Vec<u8>,
    /// Damage gun rounds did to the objects they have not destroyed yet ([`cannon`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) object_wear: Vec<(cannon::WornObject, u8)>,
    /// A gunship mission's enemy column, until it sets off ([`gunship::MissionColumn`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) column: Option<gunship::MissionColumn>,
    /// The CBU-105s' submunitions and skeets on their way down.
    #[serde(default, skip_serializing_if = "sfw::Sfw::is_empty")]
    pub(crate) sfw: sfw::Sfw,
    /// The submarine hunt: the submarines, sonobuoys, sonars, torpedoes, the Seahawk crews'
    /// pictures ([`asw`]).
    #[serde(default, skip_serializing_if = "asw::Asw::is_empty")]
    pub(crate) asw: asw::Asw,
    /// The fleet's close-in defence and the sea-skimmers it fights ([`naval`]).
    #[serde(default, skip_serializing_if = "naval::Naval::is_empty")]
    pub(crate) naval: naval::Naval,
    /// Paratroopers in the air and on the ground ([`paradrop`]).
    #[serde(default, skip_serializing_if = "paradrop::Paradrop::is_empty")]
    pub(crate) paradrop: paradrop::Paradrop,
    /// The JP233s at work, their submunitions and mines ([`jp233`]).
    #[serde(default, skip_serializing_if = "jp233::Jp233::is_empty")]
    pub(crate) jp233: jp233::Jp233,
    /// The 70 mm rockets in flight ([`rockets`]).
    #[serde(default, skip_serializing_if = "rockets::Rockets::is_empty")]
    pub(crate) rockets: rockets::Rockets,
    /// Wingmen waiting for their leads to get up ([`wingman`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) pending_wing: Vec<wingman::PendingWing>,
    /// The tracks of the leads whose wingmen fly them (on the ground, landing).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) wing_paths: Vec<wing_ground::WingPath>,
    /// The wingmen's answers given between steps (pilot, answer), handed over with the next.
    #[serde(skip)]
    pub(crate) wing_replies: Vec<(u8, wingman::WingReply)>,
    /// The AWACS's answers to calls for help between steps (pilot, answer).
    #[serde(skip)]
    pub(crate) awacs_replies: Vec<(u8, awacs::ReinforceReply)>,
    /// Fighters scrambled for each pilot's calls for help in a single mission ([`awacs`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) scrambles: Vec<u8>,
    /// The TELs on their way to their firing points ([`strike_missiles`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) launchers: Vec<strike_missiles::Launcher>,
    /// The escorts' salvos leaving their launch cells one by one ([`Sim::fire_vls`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) vls: Vec<strike_missiles::FireOrder>,
    /// Apron parking spots for the parked base traffic: world x, y and heading;
    /// empty = parked on the base object (classic).
    #[serde(default)]
    pub(crate) parking: Vec<(i32, i32, i32)>,
    /// Realtime dynamic campaign (`SimOptions::campaign`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) campaign: Option<Box<campaign::CampaignSim>>,
    /// A custom mission's units and routes ([`custom`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) custom: Option<Box<custom::CustomRun>>,
    /// Per-frame seeker acquisition results (range / aim bearing).
    pub(crate) acq_range: i32,
    pub(crate) acq_aim: i32,

    // ---- targeting ----

    // ---- objectives / end ----
    pub(crate) ended: Option<MissionEnd>,
    /// The player carries on after the end (`carry_on`): `ended` stays the mission's result
    /// while the world goes on, until a new end replaces it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) going_on: bool,
    /// Clouds (clear = classic behaviour).
    #[serde(default)]
    pub(crate) weather: stealth_mission::Weather,

    #[serde(skip)]
    pub(crate) events: Vec<SimEvent>,
    /// Per event: the active pilot when it happened.
    #[serde(skip)]
    pub(crate) event_pilot: Vec<u8>,
    /// Per event: the pilot whose weapon caused it.
    #[serde(skip)]
    pub(crate) event_credit: Vec<Option<u8>>,
    /// A client's copy of a host's simulation (`net`), with the other pilots as the host
    /// sees them.
    #[serde(skip)]
    pub(crate) mirror: bool,
    #[serde(skip)]
    pub(crate) remote: Vec<net::RemotePilot>,
    /// A mirror's: the aircraft its player is crew in (`crew::CrewView`).
    #[serde(skip)]
    pub(crate) crew_view: Option<crew::CrewView>,
    /// A mirror's: the other pilots' gun rounds, flown here from their trigger (only drawn),
    /// with their age in frames.
    #[serde(skip)]
    pub(crate) remote_rounds: Vec<(Bullet, u16)>,
    /// A mirror's: how far the other pilots' aircraft are drawn from where the host's frame has
    /// them (`set_drawn_shifts`).
    #[serde(skip)]
    pub(crate) drawn_shifts: Vec<(u8, (i32, i32, i32))>,
    /// Steps run (a host's frame count for the network; a mirror's: the host's frame shown).
    #[serde(skip)]
    pub(crate) steps: u32,
    /// A host's: where the flight units were in the last steps, and the clients' reports of
    /// gun hits for the next step (`claims`).
    #[serde(skip)]
    #[allow(clippy::type_complexity)]
    pub(crate) flight_history: std::collections::VecDeque<(u32, Vec<(i32, i32, i32)>)>,
    #[serde(skip)]
    pub(crate) pending_claims: Vec<(u8, claims::GunHit)>,
    /// A mirror's: the own gun rounds' next slot, and the units and pilots already reported hit.
    #[serde(skip)]
    pub(crate) local_round: usize,
    #[serde(skip)]
    pub(crate) claimed: Vec<(u16, u32)>,
    #[serde(skip)]
    pub(crate) claimed_pilots: Vec<(u8, u32)>,
    /// Crash sites of pilots whose sortie ended, for the next step's events (a sortie can end
    /// between steps, whose events only the campaign host sees).
    #[serde(skip)]
    pub(crate) crash_sites: Vec<(i32, i32)>,
    /// The pilots' weapons' hits on other pilots this step, applied with each shooter's
    /// weapons back in their slots: victim, missile type (None: gunfire).
    #[serde(skip)]
    pub(crate) pilot_hits: Vec<(u8, Option<i32>)>,
    /// Pilots a missile of another pilot homes on this frame (for their warning lights), and
    /// whether it is close.
    #[serde(skip)]
    pub(crate) pilot_threats: Vec<(u8, bool)>,
    /// A host's: when a pilot's gunfire last damaged another (shooter, victim, step).
    #[serde(skip)]
    pub(crate) gun_damage_steps: Vec<(u8, u8, u32)>,
    /// A host's: where the pilots were in the last steps (`claims`).
    #[serde(skip)]
    pub(crate) pilot_history: std::collections::VecDeque<(u32, claims::PilotsAt)>,
    /// A host's: the shells fired since they were last taken.
    #[serde(skip)]
    pub(crate) record_shells: bool,
    #[serde(skip)]
    pub(crate) new_shells: Vec<aaa::Shell>,
    #[serde(skip)]
    pub(crate) new_ai_shells: Vec<aaa::Shell>,
}

impl Sim {
    /// Build the runtime world from a generated mission (the mission-generator hand-off).
    pub fn new(data: &SimData, m: &Mission) -> Self {
        Self::with_options(data, m, SimOptions::default())
    }

    pub fn with_options(data: &SimData, m: &Mission, opts: SimOptions) -> Self {
        Self::with_water(data, m, opts, aaa::Water::default())
    }

    /// As [`Self::with_options`], with the theater's water: no air defence unit or vehicle is
    /// placed in it.
    pub fn with_water(data: &SimData, m: &Mission, opts: SimOptions, water: aaa::Water) -> Self {
        let s = &m.settings;
        let w = &m.world;
        let objects: Vec<GroundObject> = w
            .objects
            .iter()
            .map(|o| GroundObject {
                name: o.name as i32,
                x: o.x,
                y: o.y,
                unit_type: o.unit_type as i32,
                flags: o.flags as u16 as i32,
                alert: o.occupant_type as i32,
                timer: o.patrol_count as i32,
                shape: o.object_idx as i32,
            })
            .collect();
        let flights: Vec<FlightUnit> = w
            .flights
            .iter()
            .map(|f| FlightUnit {
                wp: f.waypoint as i32,
                x: f.x,
                y: f.y,
                alt: f.alt as i32,
                wx: f.xp,
                wy: f.yp,
                heading: f.heading as i32,
                pitch: f.pitch as i32,
                bank: f.roll as i32,
                spec: f.plane_type as i32,
                flags: f.flags as u16 as i32,
                speed: f.speed as i32,
                timer: f.fuel as i32,
                missile: f.reserved[0] as i32,
                reserved: f.reserved[1] as i32,
                heat: f.reserved[2] as i32,
                mode: 0,
                cat: 0,
            })
            .collect();
        let lockheed = s.plane == stealth_mission::Plane::Lockheed;
        let n_bays = if lockheed { 2 } else { 4 };
        let bays =
            m.loadout.bays.iter().take(n_bays).map(|b| (b.weapon as i32, b.count as i32)).collect();
        let display_shape = objects.iter().map(|o| o.shape).collect();
        let theater = s.theater;
        let seed = opts.seed.unwrap_or(m.rng.holdrand_exit);
        let external_stores = opts.external_stores;
        let helicopter = opts.helicopter;
        let gunship = opts.gunship;
        let humvee = opts.humvee;
        let tornado = opts.tornado;
        let a10 = opts.a10;
        let comanche = opts.comanche;
        let harrier = opts.harrier;
        let kiowa = opts.kiowa;
        let chinook = opts.chinook;
        let raptor = opts.raptor;
        let galaxy = opts.galaxy;
        let spectre = opts.spectre;
        let apache = opts.apache;
        let seahawk = opts.seahawk;
        let hornet = opts.hornet;
        let growler = opts.growler;
        let intruder = opts.intruder;
        let tomcat = opts.tomcat;
        let aardvark = opts.aardvark;
        let phantom = opts.phantom;
        let strike_eagle = opts.strike_eagle;
        let lightning = opts.lightning;
        let rafale = opts.rafale;
        let typhoon = opts.typhoon;
        let mut sim = Self {
            threats: data.threats.clone(),
            aircraft_types: data.aircraft.clone(),
            missile_types: data.missiles.clone(),
            weapon_types: data.weapons.clone(),
            compat: data.compat.clone(),
            maneuver: data.maneuver.clone(),
            trig: data.trig.clone(),
            tiles: data.theaters.get(theater).cloned(),
            water,
            opts,
            diff: s.opponents.min(3) as i32,
            roe: s.roe.min(2) as i32,
            night: m.night,
            theater,
            roster: m.roster.clone(),
            // Remake theaters use the classic airbase models, laid out like Central Europe's.
            ns: data.start_dir.get(theater).copied().unwrap_or(1) as i32,
            rng: Rng::new(seed),
            frame: 0,
            mission_tick: 0,
            tick_frames: 0,
            fs: 15,
            parked: vec![Pilot::default()],
            proj_pilot: [0; ENEMY_SLOTS],
            flight_pilot: Vec::new(),
            flight_vel: Vec::new(),
            ai_flight: Vec::new(),
            unit_threats: Vec::new(),
            ai_no_evasion: false,
            ai_no_cms: false,
            site_pilot: Vec::new(),
            aaa_pilot: Vec::new(),
            alarm_pilot: 0,
            credit: None,
            credit_weapon: None,
            player_radar_off: false,
            pl: Pilot {
                id: 0,
                absent: false,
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
                side_guns: Default::default(),
                cargo_tag: None,
                unload: [0; 2],
                scratch0: GroundObject::default(),
                spi: None,
                spi_unit: None,
                rounds: Vec::new(),
                missiles: Default::default(),
                last_input: PlayerState::default(),
                lockheed,
                seen: None,
                p: PlayerView::default(),
                pflags: if m.invulnerable { pflags::TRAINING } else { 0 },
                emv: 0,
                damage: 0,
                hits: 2,
                control_fault: ControlFault::default(),
                fire_frames: 0,
                breakup_frames: 0,
                irj_heat: 0,
                door_anim: 0,
                ramp: 0,
                bay_req: false,
                bay_pending: false,
                hardpoints: Vec::new(),
                bay_close: 0,
                bays,
                cur_bay: 0,
                gun_selected: false,
                gun_pod: false,
                stores: [
                    data.stores_init[0] as i32,
                    data.stores_init[1] as i32,
                    data.stores_init[2] as i32,
                    data.stores_init[3] as i32,
                ],
                gun_ammo: data.gun_ammo_init as i32,
                gun_firing: false,
                gun_blocked: false,
                gun_aim: None,
                fire_cooldown: 0,
                prev_fire: false,
                ccrp_last: None,
                ripple: None,
                rocket_ripple: 0,
                prev_hud_mode: HudMode::Nav,
                hud_mode: HudMode::Nav,
                camera_mfd: false,
                external_view: false,
                prev_on_ground: true,
                on_ground: true,
                cms: [Countermeasure::default(); 4],
                last_tile: None,
                sweep_anim: -1,
                threat_count_last: 0,
                threat_count: 0,
                tracking: 0,
                radar_ids: 0,
                visual_ids: 0,
                nearest_base: -1,
                nearest_base_dist: 0x7FFF,
                aaa_track: None,
                chaff_lamp: 0,
                flare_lamp: 0,
                emv_lamp: 0,
                egr: None,
                ear: None,
                arc: None,
                lights: Lights::default(),
                launches: 0,
                air_lock: -1,
                pilot_lock: None,
                launch: (None, None, false),
                helmet_seeker: None,
                sidearm_seeker: None,
                gnd_lock: -1,
                targeting: TargetingState::default(),
                gnd_cooldown: 0,
                nearest_req: 0,
                target_hold: false,
                select_req: false,
                cam_dir: 0,
                last_missile_slot: -1,
                maverick_view: false,
                targets: [m.primary.clone(), m.secondary.clone()].map(|t| TargetSlot {
                    mission_type: t.mission_type as i32,
                    object: t.object_index as i32,
                    base: t.base_index as i32,
                    code: t.code as i32,
                }),
                waypoint: 0,
                deadline: m.time.deadline_ticks as i32,
                cue_timers: [0; 2],
                photo_timer: 0,
                photo_frames: 0,
                sigint: sigint::Collector::default(),
                deadline_done: [false; 2],
                time_expired_shown: false,
                target_escaped: false,
                corridor: true,
                armed_landing: 0,
                eject: 0,
                chute: (0, 0, 0),
                csar: None,
                landing_type: 1,
                log: Vec::new(),
                client_rounds: false,
                fired_step: 0,
                claims: (0, 0),
                crew_aim: Default::default(),
                crew_cmd: Commands::default(),
                crew_fire: None,
                crew_gun: false,
                crew_sight: None,
                crew_pod: None,
                crew_panel: None,
                crew_steer: None,
                crew_jam: None,
                crew_launch: None,
                crew_rounds: Vec::new(),
            },
            weather: m.weather,
            // (Objects that a custom mission placed are sites too; the theater's in between
            // have no radar.)
            ground_units: if w.placed > 0 {
                objects.len()
            } else {
                (w.ground_unit_count as usize).min(objects.len())
            },
            placed: (w.placed as usize).min(objects.len()),
            woc: (w.world_object_count as usize).min(objects.len()),
            objects,
            shape_class: w.shape_class.clone(),
            tile_hits: vec![0; w.shape_class.len()],
            grid: w.grid.clone(),
            span: w.span,
            names: w.names.clone(),
            land_rubble: w.land_rubble as i32,
            water_rubble: w.water_rubble as i32,
            display_shape,
            flights,
            escort_leader: m.escort as i32,
            quiet: m.quiet,
            scrambles_left: (m.escorts > 0).then_some(m.escorts),
            enemy_aircraft: stealth_mission::Amount::Normal,
            sead: None,
            proj: [Projectile::default(); N_PROJ],
            bullets: Vec::new(),
            n_bullets: 0,
            smoke: [Smoke::default(); 16],
            smoke_src: -1,
            wreck: Wreck::default(),
            flash: Flash::default(),
            tile_damage: Vec::new(),
            alarm_timer: 0,
            alarm_window: 0,
            alarm_last: 0,
            ref_x: 0,
            ref_y: 0,
            ref_alt: 0,
            ref_heading: 0,
            traffic_base: -1,
            traffic_toggle: false,
            mission_flights: w.flights.len()
                - m.drones.as_ref().map_or(0, |d| d.count.min(w.flights.len())),
            destroyed_at: Vec::new(),
            visual_light: None,
            units: Vec::new(),
            levelled: Vec::new(),
            aaa_shells: Vec::new(),
            shell_impacts: Vec::new(),
            aaa_rng: None,
            side_shells: Vec::new(),
            gun_wear: Vec::new(),
            object_wear: Vec::new(),
            column: None,
            sfw: sfw::Sfw::default(),
            asw: asw::Asw::default(),
            naval: naval::Naval::default(),
            paradrop: paradrop::Paradrop::default(),
            jp233: jp233::Jp233::default(),
            rockets: rockets::Rockets::default(),
            pending_wing: Vec::new(),
            wing_paths: Vec::new(),
            wing_replies: Vec::new(),
            awacs_replies: Vec::new(),
            scrambles: Vec::new(),
            launchers: Vec::new(),
            vls: Vec::new(),
            drones: m.drones.as_ref().map(|d| drones::Drones {
                defend: d.defend,
                target: d.target as i32,
                nuclear: d.nuclear,
                first: d.first_unit,
                count: d.count,
                allowance: d.allowance as i32,
                ..Default::default()
            }),
            parking: Vec::new(),
            campaign: None,
            custom: None,
            acq_range: 0,
            acq_aim: 0,
            ended: None,
            going_on: false,
            events: Vec::new(),
            event_pilot: Vec::new(),
            event_credit: Vec::new(),
            mirror: false,
            remote: Vec::new(),
            crew_view: None,
            remote_rounds: Vec::new(),
            drawn_shifts: Vec::new(),
            steps: 0,
            flight_history: Default::default(),
            pending_claims: Vec::new(),
            local_round: 0,
            claimed: Vec::new(),
            claimed_pilots: Vec::new(),
            pilot_hits: Vec::new(),
            pilot_threats: Vec::new(),
            gun_damage_steps: Vec::new(),
            pilot_history: Default::default(),
            crash_sites: Vec::new(),
            record_shells: false,
            new_shells: Vec::new(),
            new_ai_shells: Vec::new(),
        };
        sim.set_fs(15);
        if sim.opts.classic_terrain {
            sim.flatten_hills();
        }
        if let Some(d) = sim.opts.prior_damage.clone() {
            sim.apply_damage(&d);
        }
        if sim.pl.doors_always_open() {
            sim.pl.bay_req = true;
            sim.pl.door_anim = 2;
            sim.pl.pflags |= pflags::BAY_OPEN;
        }
        sim.pl.load_side_guns();
        if sim.opts.campaign {
            let st = data.stores_init.map(|v| v as i32);
            sim.init_campaign(st, data.gun_ammo_init as i32);
        } else if sim.opts.air_defence && m.settings.air_defences != stealth_mission::Amount::None {
            sim.place_aaa(m);
        }
        if sim.quiet && !sim.opts.campaign {
            // No enemy aircraft about, only the bases' traffic.
            for i in 0..sim.mission_flights.min(sim.flights.len()) {
                if !sim.is_traffic(i) {
                    sim.flights[i] = FlightUnit::default();
                }
            }
            sim.escort_leader = -1;
        }
        if !sim.quiet {
            sim.set_enemy_aircraft(m.settings.enemy_aircraft, m.rng.holdrand_exit);
        }
        if m.escorts > 0 {
            let st = data.stores_init.map(|v| v as i32);
            sim.launch_escorts(m.escorts, st, data.gun_ammo_init as i32);
        }
        if m.settings.sead && !m.settings.free_flight {
            let st = data.stores_init.map(|v| v as i32);
            sim.plan_sead(m, st, data.gun_ammo_init as i32);
        }
        if !sim.opts.campaign {
            sim.column = gunship::MissionColumn::of(m);
            if let Some(s) = asw::AswSetup::of(m) {
                sim.start_asw(&s);
            }
        }
        if let Some(setup) = m.custom.as_ref().filter(|_| !sim.opts.campaign) {
            let st = data.stores_init.map(|v| v as i32);
            sim.setup_custom(setup, st, data.gun_ammo_init as i32);
        }
        // The fleet's Phalanx mounts stand from the start (seen before any threat).
        if !sim.fleet().is_empty() {
            sim.arm_fleet();
        }
        let st = sim.start_state();
        if !st.on_ground {
            // A custom mission's start in the air.
            sim.pl.on_ground = false;
            sim.pl.prev_on_ground = false;
            sim.pl.armed_landing = 1;
        }
        sim.ingest(&st);
        sim.find_nearest_base();
        sim.log_event(8, 0);
        sim.events.clear();
        sim.event_pilot.clear();
        sim.event_credit.clear();
        sim
    }

    /// The player's start state: at the takeoff base, on the ground.
    /// On the apron (`SimOptions::apron_start`) when the base has a free spot there.
    pub fn start_state(&self) -> PlayerState {
        if let Some(st) = self.custom_start() {
            return st;
        }
        let b = self.pl.targets[0].base.clamp(0, self.objects.len() as i32 - 1).max(0) as usize;
        if self.opts.apron_start
            && let Some(st) = self.apron_start_at(b, self.pl.id)
        {
            return st;
        }
        self.start_state_at(b)
    }

    /// Which way the theater's runways and carriers point: 1 north, -1 south.
    pub fn ns(&self) -> i32 {
        self.ns
    }

    /// The start state on the runway (or carrier deck, or a forward arming and refuelling
    /// point's middle pad) of base object `b`.
    pub fn start_state_at(&self, b: usize) -> PlayerState {
        let o = self.objects.get(b).copied().unwrap_or_default();
        let t = self.ns;
        let mut x = (o.x << 5) + 2;
        let mut y = (0x8000 - o.y) << 5;
        let mut heading = if t == 1 { 0 } else { 0x8000 };
        let carrier = o.flags & oflags::CARRIER != 0;
        let mut catapult = 0;
        if carrier {
            // On a free catapult, held back for the launch (queued behind one when none is).
            (x, y, heading, catapult) = self.catapult_start(b, self.pl.id);
        } else if o.flags & oflags::FARP != 0 {
            // (The object is its middle pad.)
            x = o.x << 5;
        } else {
            y -= t * 0x708;
        }
        PlayerState {
            x,
            y,
            altitude: if carrier { catapult::DECK_ALT as u16 } else { 0 },
            heading: heading as u16,
            catapult,
            on_ground: true,
            fuel: 10000,
            hud_visible: true,
            ..Default::default()
        }
    }

    /// Update the fs-derived constants.
    fn set_fs(&mut self, fs: i32) {
        let fs = fs.clamp(1, 60);
        self.fs = fs;
        let nb = (2 * fs + 2).clamp(3, 64) as usize;
        if nb != self.n_bullets {
            self.n_bullets = nb;
            self.bullets = vec![Bullet::default(); nb + 4];
        }
    }

    pub(crate) fn alarm_init(&self) -> i32 {
        250 * self.fs
    }

    pub(crate) fn alarm_recent(&self) -> i32 {
        200 * self.fs
    }

    pub(crate) fn decoy_active(&self) -> bool {
        self.pl.cms[0].ttl > 0
    }

    pub(crate) fn ecm_on(&self) -> bool {
        self.pl.pflags & pflags::ECM != 0
    }

    pub(crate) fn irj_on(&self) -> bool {
        self.pl.pflags & pflags::IRJ != 0
    }

    pub(crate) fn training(&self) -> bool {
        self.pl.pflags & pflags::TRAINING != 0
    }

    pub(crate) fn emit(&mut self, e: SimEvent) {
        let kill = match e {
            SimEvent::AaaDestroyed { unit, by: Some(by) } => Some((unit, by)),
            _ => None,
        };
        self.events.push(e);
        self.event_pilot.push(self.pl.id);
        self.event_credit.push(self.credit);
        if let Some((unit, by)) = kill {
            self.log_unit_kill(unit, by);
        }
    }

    /// A HUD message, translated where it is shown.
    pub(crate) fn msg(&mut self, t: stealth_i18n::Text) {
        self.emit(SimEvent::Message(t));
    }

    pub(crate) fn sound(&mut self, id: u8, priority: u8) {
        self.emit(SimEvent::Sound { id, priority });
    }

    /// A sound made at world point (wx, wy) (map << 5, y growing south), `alt` altitude units
    /// up.
    pub(crate) fn sound_at(&mut self, id: u8, priority: u8, (wx, wy, alt): (i32, i32, i32)) {
        self.emit(SimEvent::SoundAt { id, priority, wx, wy, alt });
    }

    /// Append an event to the debrief log.
    pub(crate) fn log_event(&mut self, kind: i32, arg: i32) {
        let e = self.log_entry(kind, arg);
        self.pl.log.push(e);
        self.emit(SimEvent::Log(e));
    }

    /// An entry of the debrief log: now, where the active pilot is.
    pub(crate) fn log_entry(&self, kind: i32, arg: i32) -> LogEvent {
        LogEvent {
            tick: self.mission_tick,
            x: (self.pl.p.mx >> 7) as i16,
            y: (self.pl.p.my >> 7) as i16,
            kind: kind as u8,
            arg: arg as u8,
        }
    }

    /// World name of object i.
    pub fn place_name(&self, i: usize) -> String {
        let o = match self.objects.get(i) {
            Some(o) => *o,
            None => return String::new(),
        };
        let idx =
            if i == 0 || o.shape & 0x100 != 0 && o.name == 0 { o.shape & 0x7F } else { o.name };
        self.names.get(idx.max(0) as usize).cloned().unwrap_or_default()
    }

    /// The SAM system object `i` stands for ("SA-2"), also once it is destroyed (None: no SAM
    /// site, or a ship's).
    pub fn sam_name(&self, i: usize) -> Option<&str> {
        let built = self.built(i)?.0;
        let t = self.threat_type(built)?;
        // (The aircraft's and the early warning radars have no missile.)
        let sam = t.missile.is_some() && !self.object_is_ship(i);
        sam.then_some(t.name.as_str())
    }

    /// What object `i` is ("Airbase", "Bridge"), not the place it is named after
    /// ([`Self::place_name`], where its model has no name).
    pub fn object_kind_name(&self, i: usize) -> String {
        let kind = self.built(i).and_then(|(_, s)| self.names.get((s & 0x7F) as usize));
        match kind.filter(|n| !n.is_empty() && !n.starts_with("Special Object")) {
            Some(n) => n.clone(),
            None => self.place_name(i),
        }
    }

    /// Object `i`'s radar type and shape as built (a campaign's keeps them when destroyed).
    fn built(&self, i: usize) -> Option<(i32, i32)> {
        let was = self.campaign.as_ref().and_then(|c| c.original.get(i)).copied();
        was.or_else(|| self.objects.get(i).map(|o| (o.unit_type, o.shape)))
    }

    pub(crate) fn obj(&self, i: i32) -> GroundObject {
        if i >= 0 {
            self.objects.get(i as usize).copied().unwrap_or_default()
        } else {
            GroundObject::default()
        }
    }

    /// Weapon category of an object (`shape_class[shape & 0x7F] & 0xF`).
    pub(crate) fn category(&self, i: i32) -> i32 {
        let o = self.obj(i);
        self.shape_class.get((o.shape & 0x7F) as usize).map_or(0, |&b| (b & 0xF) as i32)
    }

    /// Weapon category of object `i` (assets/sim/units.ron's target classes: 1 a runway).
    pub fn object_category(&self, i: usize) -> i32 {
        self.category(i as i32)
    }

    /// Effectiveness of weapon `w` against object `obj`.
    pub(crate) fn compat(&self, w: i32, obj: i32) -> i32 {
        let cat = self.category(obj);
        self.compat.get(w.max(0) as usize).map_or(0, |r| r[cat as usize] as i32)
    }

    pub(crate) fn is_water(&self, i: i32) -> bool {
        matches!(self.category(i), 9 | 11 | 12 | 13)
    }

    pub(crate) fn is_ship(&self, i: i32) -> bool {
        matches!(self.category(i), 12 | 13)
    }

    pub(crate) fn missile(&self, spec: i32) -> &MissileType {
        &self.missile_types[(spec.max(0) as usize).min(self.missile_types.len() - 1)]
    }

    pub(crate) fn ac_type(&self, spec: i32) -> &AircraftType {
        &self.aircraft_types[(spec.max(0) as usize).min(self.aircraft_types.len() - 1)]
    }

    /// Sets the apron parking spots (world x, y, heading) and re-places the base traffic.
    pub fn set_parking(&mut self, spots: Vec<(i32, i32, i32)>) {
        if self.parking != spots {
            self.parking = spots;
            self.traffic_base = -1;
        }
    }

    pub fn has_parking(&self) -> bool {
        !self.parking.is_empty()
    }

    /// How aircraft spec `spec` flies (plane, helicopter, drone).
    pub fn aircraft_kind(&self, spec: i32) -> AircraftKind {
        self.ac_type(spec).kind
    }

    /// Whether aircraft spec `spec` is friendly (radar type -1).
    pub fn friendly_aircraft(&self, spec: i32) -> bool {
        self.ac_type(spec).radar == -1
    }

    pub(crate) fn threat_type(&self, t: i32) -> Option<&ThreatType> {
        if t <= 0 { None } else { self.threats.get(t as usize) }
    }

    /// Missile type fired by a site of unit type `t`.
    pub fn site_missile(&self, t: i32) -> i32 {
        self.threat_type(t).and_then(|th| th.missile).map_or(t, i32::from)
    }

    /// Copy the flight model's state into the per-frame player view and flags.
    pub(crate) fn ingest(&mut self, ps: &PlayerState) {
        self.pl.launch = (ps.launch_unit, ps.launch_pilot, ps.ph_active);
        let alt = ps.altitude as i32;
        self.pl.p = PlayerView {
            wx: ps.x,
            wy: ps.y,
            mx: (ps.x >> 5),
            my: 0x8000 - (ps.y >> 5),
            alt,
            view_z: view_z(ps.altitude),
            heading: s16(ps.heading as i32),
            pitch: ps.pitch as i32,
            roll: ps.roll as i32,
            velocity: ps.velocity as i32,
            knots: ps.velocity as i32 / 27,
            climb: ps.climb_rate,
            height: ps.height as i32,
        };
        let keep = pflags::BAY_OPEN
            | pflags::ECM
            | pflags::IRJ
            | pflags::DESIGNATE
            | pflags::CAMERA_VIEW
            | pflags::TRAINING
            | pflags::PRIMARY_DONE
            | pflags::SECONDARY_DONE;
        let mut f = self.pl.pflags & keep;
        if ps.gear_up {
            f |= pflags::GEAR_UP;
        }
        if ps.flaps {
            f |= pflags::FLAPS;
        }
        if ps.brakes {
            f |= pflags::BRAKES;
        }
        if ps.radar && !ps.on_ground {
            f |= pflags::RADAR;
        }
        self.pl.pflags = f;
        self.pl.prev_on_ground = self.pl.on_ground;
        self.pl.on_ground = ps.on_ground;
        self.pl.prev_hud_mode = self.pl.hud_mode;
        self.pl.hud_mode = ps.hud_mode;
        self.pl.camera_mfd = ps.camera_mfd;
        self.pl.external_view = ps.external_view;
    }

    /// Advance one frame. `fs` = nominal frames per sim second (normally 15).
    pub fn step(&mut self, ps: &PlayerState, fs: u8) -> Vec<SimEvent> {
        let id = self.pl.id;
        self.step_pilots(&[(id, ps.clone())], fs).into_iter().map(|e| e.event).collect()
    }

    /// Advance one frame with every pilot in the world: `inputs` are their flight models'
    /// reports (a pilot without one this frame flies on with his last). Each pilot takes his
    /// turn in each phase, so with one pilot this is the classic frame.
    pub fn step_pilots(&mut self, inputs: &[(u8, PlayerState)], fs: u8) -> Vec<PilotEvent> {
        self.events.clear();
        self.event_pilot.clear();
        self.event_credit.clear();
        for (pilot, reply) in std::mem::take(&mut self.wing_replies) {
            self.events.push(SimEvent::WingReply { reply });
            self.event_pilot.push(pilot);
            self.event_credit.push(None);
        }
        for (pilot, reply) in std::mem::take(&mut self.awacs_replies) {
            self.events.push(SimEvent::AwacsReply { reply });
            self.event_pilot.push(pilot);
            self.event_credit.push(None);
        }
        if self.halted() {
            return Vec::new();
        }
        if fs as i32 != self.fs {
            self.set_fs(fs as i32);
        }
        for (x, y) in std::mem::take(&mut self.crash_sites) {
            self.emit(SimEvent::Explosion { x, y, alt: 0, kind: -16 });
        }
        self.tidy_crews();
        let present = self.present();
        if present.is_empty() {
            self.step_absent();
            return self.take_pilot_events();
        }
        let first = present[0];
        let input = |sim: &Sim, k: usize| -> PlayerState {
            match inputs.iter().find(|(id, _)| *id as usize == k) {
                Some((_, ps)) => ps.clone(),
                None => PlayerState { cmd: Commands::default(), ..sim.pl.last_input.clone() },
            }
        };
        for &k in &present {
            self.activate(k);
            let mut ps = input(self, k);
            self.crew_input(k, &mut ps);
            self.ingest(&ps);
            // Key commands and per-frame systems.
            self.handle_keys(&ps);
            self.update_systems();
            self.handle_fire(&ps);
            // EMV every frame.
            self.compute_emv();
            self.pl.last_input = ps;
        }
        if self.frame & 7 == 0 {
            for &k in &present {
                self.activate(k);
                self.find_nearest_base();
            }
            self.activate(first);
            self.update_base_traffic();
        }
        if self.frame & 0x7F == 0 {
            self.alarm_last = self.alarm_window;
            self.alarm_window = 0;
        }
        if self.fs > 0 && self.frame % (4 * self.fs) == 0 {
            for &k in &present {
                self.activate(k);
                self.rebuild_tracking();
            }
        }
        self.activate(first);
        if self.frame & 0x7F == 0x40 && self.traffic_base >= 0 {
            self.spawn_traffic();
        }
        // Sites, aircraft, projectiles, countermeasures, gun rounds, lamps.
        self.update_sites(&present);
        if self.aaa_rng.is_some() {
            self.update_aaa(&present);
        }
        self.update_aircraft(&present);
        self.update_sead();
        if self.campaign.is_some() {
            self.activate(first);
            self.update_campaign();
            if self.custom.is_some() {
                self.update_custom();
            }
        }
        self.update_missiles(&present);
        self.update_sfw();
        self.update_asw(&present);
        self.update_naval();
        self.update_paradrop(&present);
        self.update_jp233(&present);
        self.update_rockets(&present);
        for &k in &present {
            self.activate(k);
            self.update_cm_timers();
        }
        for &k in &present {
            self.activate(k);
            let ps = self.pl.last_input.clone();
            self.update_own_rounds(&ps);
            self.update_side_guns(&ps);
        }
        self.activate(first);
        self.update_side_shells();
        self.update_column(&present);
        self.apply_claims(&present);
        self.apply_pilot_hits();
        self.update_enemy_rounds(&present);
        if self.aaa_rng.is_some() {
            self.aaa_damage();
        }
        self.sea_strikes();
        for &k in &present {
            self.activate(k);
            self.update_light_timers();
            self.update_damage();
        }
        if self.alarm_timer > 0 {
            self.alarm_timer -= 1;
            // The alarm over, nobody is where he was seen any more.
            if self.alarm_timer == 0 {
                for &k in &present {
                    self.activate(k);
                    self.pl.seen = None;
                }
            }
        }
        // Draw-list pass and HUD overlay.
        for &k in &present {
            self.activate(k);
            let ps = self.pl.last_input.clone();
            self.update_targeting(&ps);
        }
        self.activate(first);
        self.update_effects();
        for &k in &present {
            self.activate(k);
            let ps = self.pl.last_input.clone();
            self.update_objectives(&ps);
        }
        // Clock.
        self.tick_frames += 1;
        if self.tick_frames >= self.fs {
            self.tick_frames = 0;
            self.mission_tick += 1;
        }
        self.frame = (self.frame + 1) & 0xFFFF;
        self.steps = self.steps.wrapping_add(1);
        self.record_flights();
        self.activate(0);
        self.take_pilot_events()
    }

    /// The events so far with their pilots.
    pub fn take_pilot_events(&mut self) -> Vec<PilotEvent> {
        let pilots = std::mem::take(&mut self.event_pilot);
        self.event_credit.clear();
        let mut out: Vec<PilotEvent> = std::mem::take(&mut self.events)
            .into_iter()
            .enumerate()
            .map(|(i, event)| PilotEvent { pilot: pilots.get(i).copied().unwrap_or(0), event })
            .collect();
        // Another player in an aircraft's crew hears what its pilot hears: the cockpit's
        // sounds and the radar warning tones (the owner's private events); not the MH-60R's
        // sensor operator, in the cabin behind.
        if !self.mirror && self.crews().iter().any(|c| c.gunner.is_some()) {
            let shared: Vec<PilotEvent> = out
                .iter()
                .filter(|e| {
                    matches!(
                        e.event,
                        SimEvent::Sound { .. } | SimEvent::SoundAt { .. } | SimEvent::Rwr(_)
                    )
                })
                .filter(|e| !self.pilot_ref(e.pilot as usize).seahawk)
                .filter_map(|e| {
                    let g = self.gunner_of(e.pilot).filter(|&g| g != e.pilot)?;
                    Some(PilotEvent { pilot: g, event: e.event.clone() })
                })
                .collect();
            out.extend(shared);
        }
        out
    }

    // ---------------------------------------------------------------- accessors

    /// Player EMV.
    pub fn emv(&self) -> i32 {
        self.pl.emv
    }

    /// EMV gauge bar lengths: (blue from the left, red from the right), rows 187..197.
    pub fn emv_gauge(&self) -> (i32, i32) {
        let e = self.pl.emv.clamp(0, 99);
        ((100 - e) / 2, e / 2)
    }

    /// Ground (EGR) and air (EAR) signal bars of the sweep being displayed.
    pub fn signal_bars(&self) -> (Option<SignalBar>, Option<SignalBar>) {
        (self.pl.egr, self.pl.ear)
    }

    /// MAP radar arc of the sweep being displayed.
    pub fn radar_arc(&self) -> Option<RadarArc> {
        self.pl.arc
    }

    /// The local pilot's id (`SimEvent`s' `by`).
    pub fn pilot_id(&self) -> u8 {
        self.pl.id
    }

    /// Missile launches against the player.
    pub fn launches(&self) -> i32 {
        self.pl.launches
    }

    pub fn lights(&self) -> Lights {
        self.pl.lights
    }

    /// World objects (sites, bases, ships, targets) with their live state.
    pub fn objects(&self) -> &[GroundObject] {
        &self.objects
    }

    /// Shape to draw for each world object (`| 0x100` = the model's wreck state).
    pub fn object_shapes(&self) -> &[i32] {
        &self.display_shape
    }

    /// World object `i` is a ship.
    pub fn object_is_ship(&self, i: usize) -> bool {
        self.is_ship(i as i32)
    }

    /// Number of radar/SAM ground units (objects 0..n processed by the site loop).
    pub fn ground_unit_count(&self) -> usize {
        self.ground_units
    }

    /// Object `i` is a hostile radar standing and on the air now: what an anti-radiation missile
    /// homes on.
    pub fn radar_emitting(&self, i: usize) -> bool {
        self.objects.get(i).is_some_and(|o| {
            i < self.ground_units
                && o.unit_type != 0
                && o.flags & (oflags::DESTROYED | oflags::FRIENDLY | oflags::NEUTRAL) == 0
        }) && !self.site_silent(i)
    }

    /// Site alert 0..255 (sites only).
    pub fn site_alert(&self, i: usize) -> i32 {
        self.objects.get(i).map_or(0, |o| if i < self.ground_units { o.alert } else { 0 })
    }

    /// Detection score a site would produce against the player right now (no side effects).
    pub fn site_score(&self, i: usize) -> i32 {
        let o = self.obj(i as i32);
        if o.flags & oflags::DESTROYED != 0 {
            return 0;
        }
        self.detect_pure(o.x, o.y, 0, o.unit_type).0
    }

    /// The theater made flat: no rolling hills (test set-ups that move things anywhere).
    pub fn flatten_hills(&mut self) {
        self.set_hills(Default::default());
    }

    /// Other rolling hills for the theater (test set-ups).
    pub fn set_hills(&mut self, hills: crate::hills::Hills) {
        if let Some(t) = self.tiles.as_mut() {
            t.hills = hills;
        }
        self.levelled.clear();
        self.level_structures();
    }

    /// The grounds of the strategic facilities' buildings (standing or in ruins): metres east,
    /// north and the radius.
    pub fn structure_grounds(&self) -> Vec<(f64, f64, f64)> {
        self.units
            .iter()
            .filter_map(|u| {
                let r = u.kind.grounds_m()?;
                let [e, n, _] = u.metres();
                Some((e, n, r))
            })
            .collect()
    }

    /// The hills are level under the strategic facilities' grounds (as the scenery draws them:
    /// the buildings stand on their ground, and what hits them comes down on it). Again when
    /// the facilities stand somewhere else.
    pub fn level_structures(&mut self) {
        let grounds = self.structure_grounds();
        if grounds == self.levelled {
            return;
        }
        if let Some(t) = self.tiles.as_mut() {
            t.hills = t.hills.with_pads(&grounds);
        }
        self.levelled = grounds;
    }

    /// The theater's rolling hills (flat without).
    pub fn hills(&self) -> crate::hills::Hills {
        self.tiles.as_ref().map(|t| t.hills.clone()).unwrap_or_default()
    }

    /// The theater's mountains (flat without).
    pub fn relief(&self) -> crate::relief::Relief {
        self.tiles.as_ref().map(|t| t.relief.clone()).unwrap_or_default()
    }

    /// A loaded state takes the relief and hills (not saved) of a sim made for the same
    /// theater.
    pub fn keep_relief_of(&mut self, fresh: &Sim) {
        if let (Some(t), Some(f)) = (self.tiles.as_mut(), fresh.tiles.as_ref()) {
            t.relief = f.relief.clone();
            t.hills = f.hills.clone();
        }
        self.levelled.clear();
        self.level_structures();
    }

    /// A state saved by an older game takes the tables of types (threats, aircraft, missiles,
    /// weapons) of a sim made for the same mission: they only ever got longer. The aircraft
    /// types keep their kills.
    pub fn keep_tables_of(&mut self, fresh: &Sim) {
        self.threats.clone_from(&fresh.threats);
        self.missile_types.clone_from(&fresh.missile_types);
        self.weapon_types.clone_from(&fresh.weapon_types);
        self.compat.clone_from(&fresh.compat);
        let saved = std::mem::replace(&mut self.aircraft_types, fresh.aircraft_types.clone());
        for (t, old) in self.aircraft_types.iter_mut().zip(saved) {
            t.kills = old.kills;
        }
    }

    pub fn flights(&self) -> &[FlightUnit] {
        &self.flights
    }

    /// Active aircraft for drawing: (unit index, record, aircraft model index).
    pub fn active_aircraft(&self) -> Vec<(usize, FlightUnit, i32)> {
        self.flights
            .iter()
            .enumerate()
            .filter(|(_, u)| {
                u.flags & fflags::EXISTS != 0 && (u.flags & fflags::AIRBORNE != 0 || u.speed == 0)
            })
            .map(|(i, u)| (i, *u, self.ac_type(u.spec).model as i32))
            .collect()
    }

    pub fn projectiles(&self) -> &[Projectile; N_PROJ] {
        &self.proj
    }

    /// Live projectiles: (slot, record, model, class).
    pub fn active_projectiles(&self) -> Vec<(usize, Projectile, i32, i32)> {
        self.proj
            .iter()
            .enumerate()
            .filter(|(_, m)| m.ttl != 0)
            .map(|(s, m)| {
                let t = self.missile(m.spec);
                (s, *m, t.model as i32, t.class as i32)
            })
            .collect()
    }

    /// Gun rounds (0..n player, n..n+3 enemy); x == 0 = free.
    pub fn bullets(&self) -> (&[Bullet], usize) {
        (&self.bullets, self.n_bullets)
    }

    /// The other pilots' gun rounds in flight (a host's: theirs; a mirror's: as flown from
    /// their trigger).
    pub fn other_rounds(&self) -> Vec<Bullet> {
        if self.mirror {
            return self.remote_rounds.iter().map(|(b, _)| *b).collect();
        }
        let me = self.pl.id as usize;
        self.present()
            .into_iter()
            .filter(|&k| k != me)
            .flat_map(|k| self.pilot_ref(k).rounds.iter().copied())
            .filter(|b| b.x != 0)
            .collect()
    }

    pub fn countermeasures(&self) -> &[Countermeasure; 4] {
        &self.pl.cms
    }

    /// Flare, chaff, decoy stores left.
    pub fn stores(&self) -> (i32, i32, i32) {
        (self.pl.stores[1], self.pl.stores[2], self.pl.stores[3])
    }

    pub fn gun_ammo(&self) -> i32 {
        self.pl.gun_ammo
    }

    pub fn gun_firing(&self) -> bool {
        self.pl.gun_firing
    }

    /// The aircraft has a cannon (the real F-117A, the A-6 and the transport helicopter have
    /// none), or
    /// a helicopter without a turret a machine gun pod on a pylon.
    /// The active pilot carries stores outside (pylons; the F-35C when its wing pylons are
    /// loaded).
    pub fn external_stores(&self) -> bool {
        self.pl.external_stores
    }

    pub fn has_gun(&self) -> bool {
        !self.pl.lockheed
            && !self.pl.galaxy
            && !self.pl.spectre
            && !self.pl.intruder
            && !self.pl.aardvark
            && (!self.pl.helicopter
                || self.pl.gunship
                || self.pl.bays.iter().any(|b| self.gun_pod(b.0)))
    }

    /// Weapon type `w` is fired as the cannon (a machine gun pod), not from its station.
    /// External fuel tanks: not weapons (never selected nor fired), their fuel is burnt first
    /// by the flight model.
    pub fn fuel_tank(&self, w: i32) -> bool {
        w >= 0 && self.weapon_types.get(w as usize).is_some_and(|t| t.spec == -2)
    }

    /// External fuel tanks hanging on the stations.
    pub fn fuel_tanks(&self) -> usize {
        self.pl.bays.iter().filter(|b| b.1 > 0 && self.fuel_tank(b.0)).count()
    }

    pub fn gun_pod(&self, w: i32) -> bool {
        // (The paratroopers and the jammer pods fire nothing either: they are not guns.)
        w >= 0
            && w != paradrop::PARA_WEAPON
            && w != jp233::JP233_WEAPON
            && w != jamming::ALQ99_WEAPON
            && self.weapon_types.get(w as usize).is_some_and(|t| t.spec == 0)
    }

    /// The OH-58D's left and right weapons pylon as its model shows them (state slots 26 and
    /// 27, `bays` its two stations): 0 none, else the store (1 Hellfires, 2 Stingers, 3 a gun
    /// pod, 4 a rocket pod) plus 4 for each of the two missiles fired.
    pub fn pylon_looks(&self, bays: &[(i32, i32)]) -> [u8; 2] {
        let look = |b: Option<&(i32, i32)>| {
            let &(w, n) = b?;
            let spec = self.weapon_types.get(usize::try_from(w).ok()?)?.spec as i32;
            let fired = 4 * (2 - n.clamp(0, 2)) as u8;
            match spec {
                0 => Some(3),
                rockets::HYDRA_SPEC | rockets::APKWS_SPEC => Some(4),
                HELLFIRE_SPEC => Some(1 + fired),
                STINGER_SPEC => Some(2 + fired),
                _ => None,
            }
        };
        [look(bays.first()).unwrap_or(0), look(bays.get(1)).unwrap_or(0)]
    }

    /// The cannon is the selected weapon.
    pub fn gun_selected(&self) -> bool {
        self.pl.gun_selected
    }

    /// A gunship's turret is slaved to the targeting pod (else to the helmet sight).
    pub fn gun_on_pod(&self) -> bool {
        self.pl.gunship && self.pl.gun_pod
    }

    /// Bays or stations (weapon index, count; -1 empty) and the selected one.
    pub fn bays(&self) -> (&[(i32, i32)], usize) {
        (&self.pl.bays, self.pl.cur_bay)
    }

    /// The weapons carried (weapon index, rounds on all stations), in station order, and the
    /// selected one's index in this list (None: nothing carried, the gun or only tanks).
    pub fn weapon_groups(&self) -> (Vec<(i32, i32)>, Option<usize>) {
        let mut groups: Vec<(i32, i32)> = Vec::new();
        let mut selected = None;
        for (i, &(w, n)) in self.pl.bays.iter().enumerate() {
            if w < 0 {
                continue;
            }
            match groups.iter().position(|g| g.0 == w) {
                Some(k) => groups[k].1 += n,
                None => {
                    if i == self.pl.cur_bay && !self.pl.gun_selected && !self.fuel_tank(w) {
                        selected = Some(groups.len());
                    }
                    groups.push((w, n));
                }
            }
        }
        (groups, selected)
    }

    /// Where a CCRP release aims (map units, the middle of the cell): the targeting pod's
    /// ground point, else the ground lock.
    pub fn ccrp_aim(&self) -> Option<(f64, f64)> {
        self.ccrp_aim_of(&self.pl.last_input)
    }

    /// Length of the stick (ft) a release of the selected bombs lays down with the last
    /// report's ripple (0 for one bomb); CCRP centres it on the aim point.
    pub fn ripple_stick_ft(&self) -> f64 {
        let (n, spacing) = self.ripple(&self.pl.last_input);
        (n - 1) as f64 * spacing
    }

    /// Replaces the mission's bays with these stations (weapon index, count; -1 empty), e.g.
    /// the player's loadout or an aircraft's pylons.
    pub fn set_loadout(&mut self, stations: &[(i32, i32)]) {
        self.pl.bays =
            stations.iter().map(|&(w, n)| if w < 0 { (-1, 0) } else { (w, n.max(0)) }).collect();
        // Machine gun pods: the gun, their rounds its ammunition.
        let pods = self.pl.bays.iter().filter(|b| self.gun_pod(b.0)).count() as i32;
        if pods > 0 && self.pl.helicopter && !self.pl.gunship {
            self.pl.gun_ammo = GUN_POD_ROUNDS * pods;
        }
        let first = self
            .pl
            .bays
            .iter()
            .position(|b| b.0 >= 0 && !self.gun_pod(b.0) && !self.fuel_tank(b.0));
        self.pl.cur_bay = first.unwrap_or(0);
        self.pl.gun_selected = self.has_gun() && first.is_none();
    }

    /// Where the stations of [`Self::set_loadout`] hang (m: right, forward, up of the aircraft's
    /// origin), so stores leave from there.
    pub fn set_hardpoints(&mut self, points: &[[f32; 3]]) {
        self.pl.hardpoints = points.to_vec();
    }

    pub fn weapon_types(&self) -> &[WeaponType] {
        &self.weapon_types
    }

    pub fn bay_doors_open(&self) -> bool {
        self.pl.pflags & pflags::BAY_OPEN != 0
    }

    /// Door animation 0 (closed) .. 2 (open).
    pub fn bay_door_anim(&self) -> i32 {
        self.pl.door_anim
    }

    /// The C-5's cargo ramp: 0 shut .. 1 down, and whether it is on its way down (else up or
    /// still).
    pub fn ramp(&self) -> (f32, bool) {
        let down = (crate::weapons::RAMP_SECS * self.fs).max(1);
        (self.pl.ramp as f32 / down as f32, self.pl.bay_req && self.pl.ramp < down)
    }

    pub fn ecm(&self) -> bool {
        self.ecm_on()
    }

    pub fn ir_jammer(&self) -> bool {
        self.irj_on()
    }

    pub fn smoke(&self) -> &[Smoke; 16] {
        &self.smoke
    }

    pub fn wreck(&self) -> Wreck {
        self.wreck
    }

    pub fn tile_damage(&self) -> &[TileDamage] {
        &self.tile_damage
    }

    /// World position (wu, y north) of the intact targetable tile object nearest world point
    /// (`x`, `y`).
    pub fn target_tile_near(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let t = self.find_nearest_tile(x, y);
        t.filter(|_| self.tile_is_intact(&t)).map(|t| (t.wx, t.wy))
    }

    pub fn targeting(&self) -> TargetingState {
        self.pl.targeting
    }

    /// Where the helmet-slaved Sidewinder seeker looks (unit vector east, north, up), None unless it
    /// follows the helmet sight: as far as its gimbals turn (`SEEKER_GIMBAL`), locking the
    /// aircraft nearest the middle of its circle (`HELMET_SEEKER`) and losing it when it
    /// leaves.
    pub fn helmet_seeker(&self) -> Option<[f64; 3]> {
        self.pl.helmet_seeker
    }

    /// Whether the helmet seeker looks at a lock made on purpose (the HSD cursor, the HARM
    /// display, the nearest target) rather than along the helmet sight.
    pub fn helmet_seeker_held(&self) -> bool {
        self.pl.helmet_seeker.is_some()
            && self.pl.target_hold
            && (self.air_lock_point().is_some()
                || (self.pl.sidearm_seeker.is_some() && self.valid_gnd().is_some()))
    }

    /// Where the Sidearm's seeker looks in its visual mode (unit vector east, north, up): with
    /// Sidearms selected in GND, along the helmet sight (then [`Self::helmet_seeker`] too) or
    /// the HUD's boresight, locking the radar on the air nearest the middle of its circle
    /// (`HELMET_SEEKER`); None otherwise.
    pub fn sidearm_seeker(&self) -> Option<[f64; 3]> {
        self.pl.sidearm_seeker
    }

    /// The right MFD should show the Maverick seeker of this slot.
    pub fn maverick_view_slot(&self) -> Option<usize> {
        let s = self.pl.last_missile_slot;
        (self.pl.maverick_view
            && s > 8
            && (s as usize) < N_PROJ
            && self.proj[s as usize].ttl != 0
            && self.proj[s as usize].spec == 27)
            .then_some(s as usize)
    }

    pub fn objectives(&self) -> Objectives {
        Objectives {
            primary_done: self.pl.pflags & pflags::PRIMARY_DONE != 0,
            secondary_done: self.pl.pflags & pflags::SECONDARY_DONE != 0,
            waypoint: self.pl.waypoint,
            tick: self.mission_tick,
            deadline: self.pl.deadline,
            target_escaped: self.pl.target_escaped,
        }
    }

    pub fn damage_effects(&self) -> DamageEffects {
        let d = self.pl.damage;
        DamageEffects {
            bits: d,
            hits: self.pl.hits,
            throttle_cap: if self.pl.breakup_frames > 0 {
                Some(0)
            } else {
                (d & dmg::ENG != 0).then(|| ((25 - self.pl.hits) * 4).max(0))
            },
            stick_jitter: if d & dmg::FC != 0 { (self.pl.hits * 4).clamp(0, 32) } else { 0 },
            autopilot_failed: d & dmg::AV != 0,
            doors_jammed: d & dmg::BD != 0,
            fuel_leak: if d & dmg::FIRE != 0 { self.pl.hits } else { 0 },
            jammers_failed: d & dmg::JAM != 0,
            heavy_stall: self.pl.hits > 8,
            fragile: self.pl.hits > 4,
            controls: self.pl.control_fault,
            destroyed: self.pl.breakup_frames > 0,
        }
    }

    /// Everything destroyed on the ground so far, earlier missions included.
    pub fn world_damage(&self) -> WorldDamage {
        WorldDamage {
            tiles: self.tile_damage.clone(),
            objects: (3..self.objects.len())
                .filter(|&i| self.objects[i].flags & oflags::DESTROYED != 0)
                .map(|i| i as u16)
                .collect(),
            positions: self.destroyed_at.clone(),
        }
    }

    /// Starts the mission with earlier missions' damage.
    fn apply_damage(&mut self, d: &WorldDamage) {
        self.tile_damage = d.tiles.clone();
        for &i in &d.objects {
            let i = i as usize;
            if (3..self.objects.len()).contains(&i) {
                self.objects[i].flags |= oflags::DESTROYED;
                self.objects[i].unit_type = 0;
                self.display_shape[i] = self.wreck_shape(i as i32);
            }
        }
        self.destroyed_at = d.positions.clone();
    }

    /// Events raised outside a step (by the campaign's calls), handed over once.
    pub fn take_events(&mut self) -> Vec<SimEvent> {
        self.event_pilot.clear();
        self.event_credit.clear();
        std::mem::take(&mut self.events)
    }

    /// Debrief event log (for END).
    pub fn event_log(&self) -> &[LogEvent] {
        &self.pl.log
    }

    pub fn mission_end(&self) -> Option<MissionEnd> {
        self.ended
    }

    /// The mission has ended and the world stands still (not carried on, `carry_on`).
    pub fn halted(&self) -> bool {
        self.ended.is_some() && !self.going_on
    }

    /// The player carries on after the mission's end (`carry_on`).
    pub fn carried_on(&self) -> bool {
        self.ended.is_some() && self.going_on
    }

    /// A single mission goes on after its end: the end stays its result until a new one (the
    /// next landing, a crash) replaces it. `observe`: the aircraft is lost and the player only
    /// watches, absent from the world, as a campaign's between sorties.
    pub fn carry_on(&mut self, observe: bool) {
        if self.ended.is_none() || self.opts.campaign {
            return;
        }
        self.going_on = true;
        // A new landing counts once the aircraft has flown again.
        self.pl.armed_landing = 0;
        if observe {
            self.leave_world();
        }
    }

    /// A single mission carried on after a landing: the aircraft standing on the base is
    /// rearmed with `stations`, refuelled and repaired, its countermeasures and gun as at the
    /// start (`stores`, `gun`).
    pub fn rearm_landed(
        &mut self,
        stations: &[(i32, i32)],
        select: usize,
        stores: [i32; 4],
        gun: i32,
    ) {
        self.pl.stores = stores;
        self.pl.gun_ammo = gun;
        self.pl.load_side_guns();
        self.pl.damage = 0;
        self.pl.hits = 2;
        self.pl.control_fault = ControlFault::default();
        self.pl.fire_frames = 0;
        self.pl.breakup_frames = 0;
        self.set_loadout(stations);
        self.select_bay(select);
        self.pl.armed_landing = 0;
        self.emit(SimEvent::Resupplied);
    }

    /// Theater alarm timer (frames) and whether it is fresh (< 50 s old).
    pub fn alarm_state(&self) -> (i32, bool) {
        (self.alarm_timer, self.alarm_timer > self.alarm_recent())
    }

    /// Where the defences think the player is (map x, map y, viewZ).
    pub fn threat_reference(&self) -> (i32, i32, i32) {
        (self.ref_x, self.ref_y, self.ref_alt)
    }

    /// Radar IDs / visual IDs held against the player and the TRAK count.
    pub fn identification(&self) -> (i32, i32, i32) {
        (self.pl.radar_ids, self.pl.visual_ids, self.pl.tracking)
    }

    /// Parachute position (map x, map y, alt) while ejected.
    pub fn chute(&self) -> Option<(i32, i32, i32)> {
        (self.pl.eject != 0).then_some(self.pl.chute)
    }

    pub fn frame(&self) -> i32 {
        self.frame
    }

    pub fn mission_tick(&self) -> i32 {
        self.mission_tick
    }

    /// Sets the light for visual identification ([`Sim::visual_range`]); None: the mission's
    /// day or night.
    pub fn set_visual_light(&mut self, light: Option<u8>) {
        self.visual_light = light;
    }

    /// Range (km) at which enemy pilots identify the player by sight: 8 km by day, 4 by
    /// night (classic), or with a light level from 2 km on a moonless night to 8 by day;
    /// halved in a storm.
    pub fn visual_range(&self) -> i32 {
        self.visual_light_km() >> self.visual_shift()
    }

    /// [`Sim::visual_range`] in a clear sky: the light alone.
    pub(crate) fn visual_light_km(&self) -> i32 {
        match self.visual_light {
            None => 8 >> self.night as i32,
            Some(l) => 2 + l as i32 * 6 / 255,
        }
    }

    pub fn player(&self) -> PlayerView {
        self.pl.p
    }

    /// The local player's radar is switched off (`set_player_radar_off`).
    pub fn player_radar_off(&self) -> bool {
        self.player_radar_off
    }

    /// Whether the local player's radar is switched off (the client's avionics).
    pub fn set_player_radar_off(&mut self, off: bool) {
        self.player_radar_off = off;
    }

    pub fn invulnerable(&self) -> bool {
        self.training()
    }

    /// Convert a map position to player-style world units (x east, y north).
    pub fn map_to_world(x: i32, y: i32) -> (i32, i32) {
        (x << 5, (0x8000 - y) << 5)
    }

    /// Test / tool hook: mutable access to the world objects.
    pub fn objects_mut(&mut self) -> &mut Vec<GroundObject> {
        &mut self.objects
    }

    /// Test / tool hook: mutable access to the flight units.
    pub fn flights_mut(&mut self) -> &mut Vec<FlightUnit> {
        &mut self.flights
    }

    /// Test / tool hook: set the damage bits and hit counter.
    pub fn set_damage(&mut self, bits: u8, hits: i32) {
        self.pl.damage = bits;
        self.pl.hits = hits;
    }

    /// Test / tool hook: load a bay.
    pub fn set_bay(&mut self, bay: usize, weapon: i32, count: i32) {
        if bay < self.pl.bays.len() {
            self.pl.bays[bay] = (weapon, count);
        }
    }

    /// Test / tool hook: select the current bay.
    pub fn select_bay(&mut self, bay: usize) {
        self.pl.cur_bay = bay.min(self.pl.bays.len().saturating_sub(1));
        self.pl.gun_selected = false;
        // A gun pod's station: its gun, unless a missile station is loaded.
        if self.pl.bays.get(self.pl.cur_bay).is_some_and(|b| self.gun_pod(b.0)) {
            match self.pl.bays.iter().position(|b| b.0 >= 0 && !self.gun_pod(b.0)) {
                Some(i) => self.pl.cur_bay = i,
                None => self.pl.gun_selected = self.has_gun(),
            }
        }
    }

    /// Test / tool hook: set the ground lock.
    pub fn set_ground_lock(&mut self, obj: Option<usize>) {
        self.pl.gnd_lock = obj.map_or(-1, |o| o as i32);
        self.pl.spi = None;
    }

    /// Test / tool hook: switch invulnerability.
    /// Tests: whether the AI's pilots defend against missiles (realistic AI flight).
    #[doc(hidden)]
    pub fn set_ai_evasion(&mut self, on: bool) {
        self.ai_no_evasion = !on;
    }

    /// Tests: whether the AI's pilots release flares and chaff (realistic AI flight).
    #[doc(hidden)]
    pub fn set_ai_countermeasures(&mut self, on: bool) {
        self.ai_no_cms = !on;
    }

    pub fn set_training(&mut self, on: bool) {
        if on {
            self.pl.pflags |= pflags::TRAINING;
        } else {
            self.pl.pflags &= !pflags::TRAINING;
        }
    }

    /// Test / tool hook: the objective slots.
    pub fn target_slots(&self) -> [TargetSlot; 2] {
        self.pl.targets
    }

    pub fn target_slots_mut(&mut self) -> &mut [TargetSlot; 2] {
        &mut self.pl.targets
    }

    /// Test / tool hook: set the mission deadline (ticks).
    pub fn set_deadline(&mut self, ticks: i32) {
        self.pl.deadline = ticks;
    }

    /// Test / tool hook: raise the theater alarm now.
    pub fn raise_alarm(&mut self) {
        self.alarm();
    }
}
