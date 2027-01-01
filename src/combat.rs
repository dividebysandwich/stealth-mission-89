//! The combat simulation (crate stealth-sim, the game logic: radar and EMV, threats, AI,
//! missiles, weapons, damage, objectives) driving the flight.
//!
//! * On entering the flight a [`Sim`] is built from the active mission (`mission.rs` makes sure
//!   there is one) and the static tables in `assets/sim/units.ron`. The player starts at the
//!   simulation's start state.
//! * The simulation runs on sim frames at a fixed `fs` = 15 frames per (virtual) second:
//!   every tick gets a [`PlayerState`] built from the flight model and the one-shot commands
//!   (keys) collected since the previous tick. Time acceleration (Shift-Z) doubles the virtual
//!   clock: sim time = real time x accel.
//! * Its outputs are published every frame into the cockpit resources (HUD messages, stores,
//!   waypoints, cues, lights, EMV gauge, MFD contacts and camera data) and into the flight model
//!   (bay doors, damage effects, fuel transfers). World changes (destroyed tile objects) go to
//!   `world::TileOverrides`; moving objects are drawn by `sim_render.rs`.
//! * Mission end: a simple overlay with the outcome, then back to the menu.

use std::sync::Arc;

use stealth_i18n::{text, tf};

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use stealth_sim::{
    Commands as SimCommands, FlightUnit, HudMode as SimHud, LandingMode, MissionEnd, N_PROJ,
    PlayerState, Projectile, Sim, SimData, SimEvent, SimOptions, dmg, fflags, oflags,
};

use crate::camera::{View, ViewState};
use crate::explosions::Wreck;
use crate::flight::{
    Aircraft, FlightConstants, FlightDamage, FlightEnd, FlightSystems, Player, bam, to_bam,
};
use crate::hud::{
    Bay, HudCues, HudMessages, HudMode, HudState, Stores, TargetBox, Waypoint, Waypoints,
};
use crate::input::{Action, ActionEvent, FlightControls};
use crate::mfd::{
    Contact, ContactKind, ContactRef, Contacts, MfdState, MissionClock, MissionOrders,
    MissionTarget, TrackCam,
};
use crate::mission::{ActiveMission, PlannedRoute, clean_text};
use crate::net::{NetInbox, NetLink, SimMsg};
use crate::panel::{Countermeasures, Emv, Warnings};
use crate::settings::{AppState, MissionSetup, SetupSet, StartPose};
use crate::world::{TileOverrides, WU, WorldPos, bevy_to_wu, wu_to_bevy};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TimeAccel>()
            .add_message::<SelectStation>()
            .add_message::<JettisonStations>()
            .init_resource::<PlayerCollision>()
            .init_resource::<crate::hud::DamageFlash>()
            .add_systems(
                OnEnter(AppState::Flight),
                (
                    (crate::mission::ensure_mission, crate::mission::helicopter_mission)
                        .chain()
                        .in_set(SetupSet::Mission),
                    start_combat.in_set(SetupSet::World),
                )
                    .run_if(crate::recordings::not_playing),
            )
            .add_systems(OnExit(AppState::Flight), stop_combat.in_set(FlightTeardown))
            .add_systems(Update, apply_time_accel.run_if(crate::recordings::not_playing))
            .add_systems(Update, record_names.run_if(resource_exists::<Combat>))
            .add_systems(
                Update,
                (detect_collision, collect_commands, step_combat, publish)
                    .chain()
                    .in_set(CombatSystems)
                    .after(FlightSystems)
                    .run_if(in_state(AppState::Flight).and_then(resource_exists::<Combat>)),
            )
            .add_systems(
                Update,
                end_overlay.after(CombatSystems).run_if(in_state(AppState::Flight)),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CombatSystems;

/// Sim frames per (virtual) second.
pub const FS: u8 = 15;
/// At most this many sim frames per rendered frame (slow frames are dropped beyond it).
const MAX_STEPS: u32 = 30;

/// Static simulation tables (assets/sim/units.ron), loaded once.
#[derive(Resource, Clone)]
pub struct SimDataRes(pub Arc<SimData>);

pub(crate) fn load_sim_data() -> anyhow::Result<SimData> {
    stealth_host::theater::sim_tables()
}

/// The running simulation and its bookkeeping.
#[derive(Resource)]
pub struct Combat {
    pub sim: Sim,
    pub data: Arc<SimData>,
    /// Virtual seconds not yet simulated.
    accum: f32,
    /// One-shot commands collected since the last sim frame.
    pending: SimCommands,
    /// END MISSION was asked for (a campaign ends the sortie instead, `campaign.rs`).
    pub quit: bool,
    /// The pilot accepted the AWACS's divert (a campaign retasks the sortie).
    pub accept_tasking: bool,
    /// Flight units and projectiles before the last step, for render interpolation.
    pub prev_flights: Vec<FlightUnit>,
    /// The ground units' fine positions (vehicles) before the last step.
    pub prev_fine: Vec<Option<stealth_sim::aaa::Fine>>,
    pub prev_proj: [Projectile; N_PROJ],
    /// The other pilots' weapons in flight before the last step (or server frame).
    pub prev_remote: Vec<RemoteMissile>,
    /// Classic missiles' smoothed paths as drawn (`sim_render::smooth_projectiles`).
    pub proj_smooth: [Option<crate::sim_render::Smoothed>; N_PROJ],
    /// Fraction of a sim frame elapsed since the last step (0..1; a coop client's: of the
    /// gap between the server's last two frames).
    pub alpha: f32,
    /// Sim frames between the last two states (a coop client's server frames come a few
    /// frames apart).
    pub frame_gap: f32,
    /// The player's own rounds' alpha (a coop client flies them at his own pace).
    pub own_alpha: f32,
    /// A coop client's playout of the server's frames.
    playout: crate::net_interp::Playout,
    /// The other pilots' aircraft by their reports, as drawn.
    pub remote_track: crate::net_interp::RemoteTrack,
    /// The other pilots' weapons in flight: each one's kind, how far (world units: east, north,
    /// up) from the simulation's frame its aircraft was drawn when it left, and seconds since.
    launch_shift: std::collections::HashMap<(u8, u8), (i32, DVec3, f32)>,
    /// The own aircraft at the last frame, for the reports (`mark_report`).
    last_pose: Option<(DVec3, Quat)>,
    /// Frames stepped here (a listen server's samples of the other pilots).
    host_frame: u32,
    /// Explosions of the steps of this frame: (map x, map y, viewZ altitude, kind).
    pub explosions: Vec<(i32, i32, i32, i32)>,
    /// Gun rounds and shells that hit the ground in the steps of this frame (map x, map y).
    pub round_impacts: Vec<(f64, f64, crate::explosions::Calibre)>,
    /// Vehicles' rounds fired at the ground in the steps of this frame (`SimEvent::GroundShot`:
    /// from, to, gun, hit, kill, miss).
    pub ground_shots: Vec<GroundShotFx>,
    /// The CBU-105s' events this frame (drawn by `sfw`).
    pub sfw_fx: Vec<SimEvent>,
    /// Sounds made somewhere this frame: id, priority, where (Bevy world); heard when the
    /// sound gets to the ear (`sound::sounds_from_afar`).
    pub sounds_at: Vec<(u8, u8, bevy::math::DVec3)>,
    /// The JP233s' submunitions going off this frame (drawn by `jp233`).
    pub jp233_fx: Vec<SimEvent>,
    /// The rockets' launches and bursts this frame (drawn by `rockets`).
    pub rocket_fx: Vec<SimEvent>,
    /// The AI wingman's answers this frame (`radio_menu` says them).
    pub wing_replies: Vec<stealth_sim::wingman::WingReply>,
    /// The AWACS's answers to calls for help (`radio_menu`).
    pub awacs_replies: Vec<stealth_sim::awacs::ReinforceReply>,
    /// The AC-130s' guns firing and their shells landing this frame (drawn by `side_guns`).
    pub side_gun_fx: Vec<SimEvent>,
    /// The submarine hunt's splashes this frame (`asw::effects`).
    pub asw_fx: Vec<SimEvent>,
    /// Signal flares the downed pilot fired in the steps of this frame (map x, map y).
    pub signal_flares: Vec<(i32, i32)>,
    /// Missiles SAM sites launched in the steps of this frame (Bevy world, where they left).
    pub sam_launches: Vec<DVec3>,
    /// The campaign's AI missiles seen so far: the next new one's number
    /// (`stealth_sim::campaign::AiMissile::id`).
    ai_missiles_seen: u32,
    /// Tile objects destroyed in earlier missions of a tour, still to be shown destroyed.
    pub prior_tiles: Vec<stealth_sim::TileDamage>,
    /// Campaign: the simulation's events (all pilots') since the campaign last took them
    /// (`campaign/mod.rs`).
    pub campaign_events: Vec<stealth_sim::PilotEvent>,
    /// Campaign: the sky's clock (seconds of the day), replacing the mission clock, and its
    /// seconds per second.
    pub sky_seconds: Option<f32>,
    pub sky_ratio: f32,
    /// Things destroyed on the ground in the steps of this frame (they burn, fires.rs).
    pub kills: Vec<Kill>,
    /// What this player's own weapons destroyed since the kill camera last looked
    /// (`camera::kill_cam`).
    pub own_kills: Vec<Victim>,
    /// The same since the kill calls last looked (`kill_calls`).
    pub kill_feed: Vec<Victim>,
    /// Where the player's last kill was (world units: east, north, altitude), whether an
    /// aircraft, and when (wall clock s; None until `publish` sees it): marked on the HUD.
    kill_mark: Option<KillMark>,
    /// Map position of the falling wreck (it burns where it lands).
    wreck: Option<(i32, i32)>,
    /// Number of sim frames run this frame.
    pub steps: u32,
    sim_waypoint: i32,
    /// The selected missile's launch zone, the sim frame it was found in and what it was for.
    launch_zone: (i32, Option<stealth_sim::dlz::LaunchZone>, ZoneKey),
    pub end: Option<EndInfo>,
    flight_end_timer: f32,
    /// Carried on after the mission's (a campaign: the sortie's) end with the aircraft lost: the
    /// player only watches, from outside it (`camera::switch_view`).
    pub observing: bool,
    /// The stores the flight started with (stations, the selected one), for a rearm.
    start_loadout: (Vec<(i32, i32)>, usize),
    /// Names of the mission world (object type names) and their target roles.
    names: Vec<String>,
    roles: Vec<Option<stealth_mission::Role>>,
    /// Ground targets destroyed in this frame's steps (map units) and what they were: their
    /// kill explosions are as big (`explosions::Wreck`).
    wrecks: Vec<(i32, i32, crate::explosions::Wreck)>,
    log: bool,
    /// The flight so far, for the debrief and the Tacview export.
    pub record: crate::recorder::FlightRecord,
}

/// Something destroyed on the ground: map position and whether it was a vehicle (else a
/// building, installation or ship).
#[derive(Debug, Clone, Copy)]
pub struct Kill {
    pub x: i32,
    pub y: i32,
    pub vehicle: bool,
}

/// Where the player's last kill was, for the HUD's mark (`HudCues::kill`).
#[derive(Debug, Clone, Copy)]
struct KillMark {
    at: (f64, f64, f64),
    air: bool,
    since: Option<f64>,
}

/// Something this player's weapon destroyed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Victim {
    /// A flight unit (`Sim::flights`).
    Flight(usize),
    /// A world object (`Sim::objects`).
    Object(usize),
    /// A low-level air defence unit (`Sim::units`).
    Unit(usize),
}

/// Object type names of vehicles (small fires); everything else burns like a building.
/// The world's names, where a tile model's slot names it: the modern SAM models go unnamed in
/// the theater files (their names would crowd towns out of the name table) and are called by
/// their target role, like the classic SAM models.
fn shape_names(w: &stealth_mission::MissionWorld) -> Vec<String> {
    use stealth_mission::Role;
    let mut names = w.names.clone();
    for (n, role) in names.iter_mut().zip(&w.roles) {
        if n.is_empty() {
            *n = match role {
                Some(Role::SamRadar) => "SAM Radar",
                Some(Role::SamMissile) => "SA Missile",
                Some(Role::MobileSam) => "Mobile SAM",
                _ => continue,
            }
            .to_string();
        }
    }
    names
}

fn is_vehicle(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["mobile", "tanks", "boat", "airplane", "ss missile", "scud", "trawler", "trail"]
        .iter()
        .any(|k| n.contains(k))
        || n == "tank"
        || n == "missile"
}

/// What the end overlay shows.
#[derive(Debug, Clone)]
pub struct EndInfo {
    pub title: String,
    pub lines: Vec<String>,
}

/// The most the acceleration is multiplied by.
const ACCEL_LEVELS: u8 = 3;

/// Time acceleration (Shift-Z / Shift-X: x2) on top of `--time-scale`. `level` goes from 0 (off)
/// to `ACCEL_LEVELS`: level n runs n times faster than the plain acceleration. Shift-Z and the
/// cockpit's TIME button step it up and back to 0.
#[derive(Resource)]
pub struct TimeAccel {
    pub base: f32,
    pub level: u8,
}

impl TimeAccel {
    pub fn on(&self) -> bool {
        self.level > 0
    }

    /// The level the next press of the TIME button or of Shift-Z leads to.
    fn next_level(&self) -> u8 {
        (self.level + 1) % (ACCEL_LEVELS + 1)
    }
}

impl Default for TimeAccel {
    fn default() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let base = args
            .windows(2)
            .find(|w| w[0] == "--time-scale")
            .and_then(|w| w[1].parse::<f32>().ok())
            .unwrap_or(1.0);
        Self { base, level: 0 }
    }
}

fn apply_time_accel(
    accel: Res<TimeAccel>,
    mut time: ResMut<Time<Virtual>>,
    combat: Option<Res<Combat>>,
    link: Option<Res<NetLink>>,
    warm: Option<Res<crate::menu_scene::director::WarmSpeed>>,
) {
    // The menu's warm-up scenes play fast.
    if let Some(w) = warm {
        if time.relative_speed() != w.0 {
            time.set_relative_speed(w.0);
        }
        return;
    }
    // Waiting on the ground for the rescue goes faster; a campaign runs in real time, a coop
    // game (everybody's clock is the server's) without `--time-scale` either.
    let campaign = combat.as_ref().is_some_and(|c| c.sim.campaign().is_some());
    let fast = if combat.is_some_and(|c| c.sim.csar().is_some()) { 4.0 } else { 2.0 };
    let base = if link.is_some() { 1.0 } else { accel.base };
    let want = base * if accel.on() && !campaign { fast * accel.level as f32 } else { 1.0 };
    if time.relative_speed() != want {
        time.set_relative_speed(want);
    }
}

#[allow(clippy::too_many_arguments)]
fn start_combat(
    mut commands: Commands,
    mission: Option<Res<ActiveMission>>,
    data: Option<Res<SimDataRes>>,
    constants: Res<FlightConstants>,
    mut setup: ResMut<MissionSetup>,
    mut orders: ResMut<MissionOrders>,
    mut clock: ResMut<MissionClock>,
    mut wps: ResMut<Waypoints>,
    mut accel: ResMut<TimeAccel>,
    route: Option<Res<crate::mission::PlannedRoute>>,
    loadout: Option<Res<crate::loadout::PlannedLoadout>>,
    career: Option<Res<crate::career::CareerFlight>>,
    settings: Res<crate::settings::Settings>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mission_data: Option<Res<crate::mission::MissionData>>,
) {
    accel.level = 0;
    let Some(m) = mission else {
        warn!("no mission: flying without the combat simulation");
        return;
    };
    let m = &m.0;
    let data = match data {
        Some(d) => d.0.clone(),
        None => match load_sim_data() {
            Ok(d) => {
                let d = Arc::new(d);
                commands.insert_resource(SimDataRes(d.clone()));
                d
            }
            Err(e) => {
                warn!("no simulation data, flying without the combat simulation: {e:#}");
                return;
            }
        },
    };
    // Remake theaters have no tiles in the exported classic data: take them from the theater file.
    let data = if data.theaters.get(m.settings.theater).is_none() {
        let mut d = (*data).clone();
        let theater = crate::world::Theater::read(&m.theater_code.to_ascii_lowercase());
        let tiles = theater.sim_tiles();
        d.theaters.resize(m.settings.theater, tiles.clone());
        d.theaters.push(tiles);
        Arc::new(d)
    } else {
        data
    };
    let landing = match constants.landing {
        0 => LandingMode::NoCrashes,
        2 => LandingMode::Realistic,
        _ => LandingMode::Easy,
    };
    // A tour sortie starts with what the pilot destroyed earlier in the tour.
    let prior_damage = career
        .and_then(|c| crate::career::Pilot::load(&c.0))
        .and_then(|p| p.tour)
        .map(|t| t.damage);
    let prior_tiles = prior_damage.as_ref().map(|d| d.tiles.clone()).unwrap_or_default();
    // The stores chosen in the menu, else the briefed ones on this aircraft.
    let mut loadout = loadout
        .filter(|l| l.fits(m, settings.aircraft))
        .map(|l| l.clone())
        .unwrap_or_else(|| crate::loadout::PlannedLoadout::of(m, settings.aircraft));
    // Test aid `--stores 2,2,-,36`: the weapon on each station (`-` none), whatever fits.
    if let Some(list) = std::env::args().skip_while(|a| a != "--stores").nth(1) {
        for (s, w) in loadout.stores.iter_mut().zip(list.split(',')) {
            *s = w.trim().parse().ok();
        }
    }
    // (The F-35C carries its stores outside, giving up its small radar return, when its wing
    // pylons are loaded.)
    let external_stores = !settings.aircraft.spec().bomb_bay || loadout.on_pylons();
    // (The HMMWV is a helicopter to the simulation: it stops anywhere, judges its own
    // "landings", has no ejection seat; its M2 is a gunship's turret gun.)
    let humvee = settings.aircraft.humvee();
    let helicopter = settings.aircraft.spec().helicopter || humvee;
    let gunship = settings.aircraft.spec().turret;
    // (The F-111 flies as the Tornado in the simulation: low under the radars, two seats.)
    let aardvark = settings.aircraft == crate::aircraft::AircraftKind::F111;
    let phantom = settings.aircraft == crate::aircraft::AircraftKind::F4E;
    let strike_eagle = settings.aircraft == crate::aircraft::AircraftKind::F15E;
    let lightning = settings.aircraft == crate::aircraft::AircraftKind::F35C;
    let rafale = settings.aircraft == crate::aircraft::AircraftKind::Rafale;
    let typhoon = settings.aircraft == crate::aircraft::AircraftKind::Typhoon;
    let tornado = aardvark || settings.aircraft == crate::aircraft::AircraftKind::Tornado;
    let a10 = settings.aircraft == crate::aircraft::AircraftKind::A10;
    let comanche = settings.aircraft == crate::aircraft::AircraftKind::RAH66;
    let harrier = settings.aircraft == crate::aircraft::AircraftKind::AV8B;
    let kiowa = settings.aircraft == crate::aircraft::AircraftKind::OH58;
    let chinook = settings.aircraft == crate::aircraft::AircraftKind::CH47;
    let raptor = settings.aircraft == crate::aircraft::AircraftKind::F22;
    let galaxy = settings.aircraft == crate::aircraft::AircraftKind::C5;
    let spectre = settings.aircraft.spectre();
    let apache = settings.aircraft.apache();
    let seahawk = settings.aircraft.seahawk();
    let hornet = matches!(
        settings.aircraft,
        crate::aircraft::AircraftKind::FA18E | crate::aircraft::AircraftKind::EA18G
    );
    let growler = settings.aircraft == crate::aircraft::AircraftKind::EA18G;
    let intruder = settings.aircraft == crate::aircraft::AircraftKind::A6;
    let tomcat = settings.aircraft == crate::aircraft::AircraftKind::F14;
    let opts = match &campaign {
        // A campaign's rules are its host's (a coop server's for everybody).
        Some(c) => SimOptions {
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
            ..c.rules.sim_options()
        },
        None => SimOptions {
            landing,
            prior_damage,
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
            realistic_damage: settings.realistic_damage,
            realistic_guidance: settings.realistic_guidance,
            realistic_ai_flight: settings.realistic_ai_flight,
            air_defence: settings.air_defence,
            classic_terrain: !settings.realistic_terrain,
            apron_start: settings.apron_start,
            ..default()
        },
    };
    // No guns or vehicles in the sea (the theater's water is the mission data's).
    let water = match mission_data {
        Some(d) if d.0.theaters.get(m.settings.theater).is_some() => {
            let (d, theater) = (d.0.clone(), m.settings.theater);
            stealth_sim::aaa::Water::new(move |x, y| d.theaters[theater].is_water(x, y))
        }
        _ => default(),
    };
    let mut sim = Sim::with_water(&data, m, opts, water);
    let start_loadout = (loadout.stations(), loadout.first_choice(m));
    sim.set_loadout(&start_loadout.0);
    sim.select_bay(start_loadout.1);
    // AI wingmen of the same aircraft and stores (a campaign's come with its sortie).
    if settings.wingmen > 0 && campaign.is_none() {
        let spec = stealth_host::glue::ai_spec(crate::campaign::airframe_of(settings.aircraft));
        let me = sim.active_pilot();
        sim.request_wingmen(me, spec, settings.wingmen);
    }
    // Test aid (`--damage bits,hits`): start damaged (bits as in `stealth_sim::dmg`, 0x20 fire).
    let args: Vec<String> = std::env::args().collect();
    if let Some((bits, hits)) =
        args.windows(2).find(|w| w[0] == "--damage").and_then(|w| w[1].split_once(',')).and_then(
            |(b, h)| {
                let b = b.trim();
                let bits = match b.strip_prefix("0x") {
                    Some(hex) => u8::from_str_radix(hex, 16).ok()?,
                    None => b.parse().ok()?,
                };
                Some((bits, h.trim().parse::<i32>().ok()?))
            },
        )
    {
        sim.set_damage(bits, hits);
    }
    // The player starts at the sim's start state (the same formula as `mission::start_pose`).
    let st = sim.start_state();
    setup.start = Some(StartPose {
        east_wu: st.x as f64,
        north_wu: st.y as f64,
        heading: bam(st.heading as f32),
        carrier: m.takeoff.carrier && st.on_ground,
        catapult: st.catapult,
        airborne: (!st.on_ground).then(|| (st.altitude as f32, st.velocity as f32 / 27.0)),
    });
    orders.set(m.orders.lines.iter().map(|l| (l.color, clean_text(&l.text))).collect());
    // 1 clock tick = 2 s after 06:00 / 18:00.
    *clock = MissionClock {
        start_seconds: m.time.base_hour as f32 * 3600.0 + m.time.tod_ticks as f32 * 2.0,
        elapsed: Some(0.0),
        rate: 1.0,
    };
    // The route from the mission planner, else the mission's own waypoints.
    let route =
        route.filter(|r| r.fits(m)).map(|r| r.clone()).unwrap_or_else(|| PlannedRoute::of(m));
    *wps = Waypoints::planned(
        route
            .points
            .iter()
            .map(|p| Waypoint { east: p.x as f64 * 32.0, north: (0x8000 - p.y) as f64 * 32.0 })
            .collect(),
        route.anchors(),
    );
    let names = shape_names(&m.world);
    let roles = m.world.roles.clone();
    commands.insert_resource(Combat {
        prior_tiles,
        campaign_events: Vec::new(),
        sky_seconds: None,
        sky_ratio: 1.0,
        prev_flights: sim.flights().to_vec(),
        prev_fine: fines(&sim),
        prev_proj: *sim.projectiles(),
        prev_remote: remote_missiles(&sim),
        proj_smooth: [None; N_PROJ],
        sim,
        data,
        accum: 0.0,
        pending: SimCommands::default(),
        quit: false,
        accept_tasking: false,
        alpha: 0.0,
        frame_gap: 1.0,
        own_alpha: 0.0,
        playout: default(),
        remote_track: default(),
        launch_shift: default(),
        last_pose: None,
        host_frame: 0,
        explosions: Vec::new(),
        round_impacts: Vec::new(),
        ground_shots: Vec::new(),
        sfw_fx: Vec::new(),
        sounds_at: Vec::new(),
        jp233_fx: Vec::new(),
        rocket_fx: Vec::new(),
        wing_replies: Vec::new(),
        awacs_replies: Vec::new(),
        side_gun_fx: Vec::new(),
        asw_fx: Vec::new(),
        signal_flares: Vec::new(),
        sam_launches: Vec::new(),
        ai_missiles_seen: 0,
        kills: Vec::new(),
        own_kills: Vec::new(),
        kill_feed: Vec::new(),
        kill_mark: None,
        wreck: None,
        steps: 0,
        sim_waypoint: 0,
        launch_zone: (-1, None, ZoneKey::default()),
        end: None,
        flight_end_timer: 0.0,
        observing: false,
        start_loadout,
        names,
        roles,
        wrecks: Vec::new(),
        log: std::env::args().any(|a| a == "--log-flight" || a == "--log-sim"),
        record: default(),
    });
}

impl Combat {
    /// The pilot interrogated the aircraft ahead: the side's air picture learns the hostile
    /// ones (`Commands::iff`).
    pub fn interrogate(&mut self) {
        self.pending.iff = true;
    }

    /// What a victim of the player's weapon was: an aircraft's type, a ground object's type
    /// (else its place), a ground unit's system.
    pub fn victim_name(&self, v: Victim) -> String {
        let sim = &self.sim;
        match v {
            Victim::Flight(u) => sim.flights().get(u).map_or(String::new(), |f| sim.aircraft_name(f.spec)),
            Victim::Object(o) => {
                let kind = sim.objects().get(o).and_then(|ob| self.names.get((ob.shape & 0x7F) as usize));
                match kind.filter(|k| !k.is_empty()) {
                    Some(k) => k.clone(),
                    None => sim.place_name(o),
                }
            }
            Victim::Unit(k) => sim.units().get(k).map_or("", |u| u.kind.name()).to_string(),
        }
    }

    /// Drops the locks at the next simulation frame (the targeting pod's snowplow).
    pub fn clear_target(&mut self) {
        self.pending.clear_target = true;
    }

    /// Steps to the next weapon at the next simulation frame (the A-6's station switches).
    pub fn step_weapon(&mut self) {
        self.pending.next_bay = true;
    }

    /// The back seat's camera button: a frame from the camera aboard at the next simulation
    /// frame, whatever is selected.
    pub fn photo(&mut self) {
        self.pending.photo = true;
    }

    /// Designates a ground point (map units) at the next simulation frame.
    pub fn designate_at(&mut self, x: i32, y: i32) {
        (self.pending.designate_at, self.pending.designate_exact) = (Some((x, y)), false);
    }

    /// A saved game's simulation and flight record (`savegame.rs`) in place of the ones the
    /// mission started with: the tile objects it destroyed are drawn destroyed, and the waypoint
    /// its mission logic chose last is no news.
    pub fn restore(&mut self, mut sim: Sim, record: crate::recorder::FlightRecord) {
        sim.keep_relief_of(&self.sim);
        sim.keep_tables_of(&self.sim);
        self.prev_flights = sim.flights().to_vec();
        self.prev_fine = fines(&sim);
        self.prev_proj = *sim.projectiles();
        self.prev_remote = remote_missiles(&sim);
        self.prior_tiles.extend_from_slice(sim.tile_damage());
        self.sim_waypoint = sim.objectives().waypoint;
        self.sim = sim;
        self.record = record;
    }
}

/// Despawns the player aircraft (with everything parented to it) when leaving the flight.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FlightTeardown;

fn stop_combat(
    mut commands: Commands,
    players: Query<Entity, With<Player>>,
    mut accel: ResMut<TimeAccel>,
) {
    commands.remove_resource::<Combat>();
    commands.remove_resource::<ActiveMission>();
    for e in players.iter() {
        commands.entity(e).try_despawn();
    }
    accel.level = 0;
}

/// Jettison these stations' stores (bit k: station k): a cockpit's jettison control.
#[derive(Message, Debug, Clone, Copy)]
pub struct JettisonStations(pub u32);

/// The station after `from` (from the first without) that has stores to jettison.
fn next_jett_station(loaded: &[bool], from: Option<u8>) -> Option<usize> {
    let n = loaded.len();
    let start = from.map_or(0, |k| k as usize + 1);
    (0..n).map(|i| (start + i) % n).find(|&k| loaded[k])
}

/// The stations an emergency jettison empties (bit k: station k): every loaded one under the
/// wings and the fuselage, the fuel tanks too, but not the air-to-air missiles nor a bay's.
pub fn emergency_jettison(
    stores: &crate::hud::Stores,
    aircraft: crate::aircraft::AircraftKind,
) -> u32 {
    let points = crate::loadout::layout(aircraft).hardpoints;
    let mut mask = 0;
    for (k, &(g, n)) in stores.stations.iter().enumerate().take(32) {
        let bay = points.get(k).is_some_and(|h| h.bay);
        let Some(b) = g.and_then(|g| stores.bays.get(g)) else { continue };
        if n > 0 && !bay && !b.air_to_air {
            mask |= 1 << k;
        }
    }
    mask
}

/// Select the weapon on this station (the simulation's index; `stealth_sim::SELECT_GUN` the
/// cannon): a touch on the F-35C's stores page.
#[derive(Message, Debug, Clone, Copy)]
pub struct SelectStation(pub u8);

/// Keys -> one-shot simulation commands, collected until the next frame.
#[allow(clippy::too_many_arguments)]
fn collect_commands(
    mut actions: MessageReader<ActionEvent>,
    mut locks: MessageReader<crate::avionics::LockRequest>,
    mut pods: MessageReader<crate::avionics::PodDesignate>,
    mut tracks: MessageReader<crate::avionics::PodTrack>,
    mut unlocks: MessageReader<crate::avionics::Unlock>,
    mut by_radar: MessageReader<crate::avionics::RadarDesignate>,
    mut combat: ResMut<Combat>,
    mut accel: ResMut<TimeAccel>,
    settings: Res<crate::settings::Settings>,
    mut msgs: ResMut<HudMessages>,
    manning: Option<Res<crate::station::Manning>>,
    mut select: MessageReader<SelectStation>,
    mut mfd: Option<ResMut<crate::mfd::MfdState>>,
    stores: Res<crate::hud::Stores>,
    mut jettison: MessageReader<JettisonStations>,
    gates: Option<Res<crate::viper::power::Gates>>,
) {
    // The F-16's stores need its mission computer and stations powered (`viper::power`).
    let release = gates.as_ref().is_none_or(|g| g.release);
    // The helicopters, the C-5, the AC-130 and the HMMWV have no ejection seats.
    let no_seat = settings.aircraft.spec().helicopter
        || settings.aircraft.humvee()
        || settings.aircraft == crate::aircraft::AircraftKind::C5
        || settings.aircraft.spectre();
    let combat = &mut *combat;
    let c = &mut combat.pending;
    // (The ground map radar's designations see through the weather.)
    let by_radar = by_radar.read().count() > 0;
    for crate::avionics::PodDesignate(x, y, exact) in pods.read() {
        (c.designate_at, c.designate_exact) = (Some((*x, *y)), *exact);
        c.designate_radar = by_radar;
    }
    for crate::avionics::PodTrack(k) in tracks.read() {
        c.designate_unit = u16::try_from(*k).ok();
        c.designate_radar = by_radar;
    }
    if unlocks.read().count() > 0 {
        c.clear_target = true;
    }
    if let Some(SelectStation(s)) = select.read().last() {
        c.select = Some(*s);
    }
    for JettisonStations(mask) in jettison.read() {
        c.jettison |= mask;
    }
    for crate::avionics::LockRequest(target) in locks.read() {
        match *target {
            ContactRef::Unit(i) => c.lock_unit = u16::try_from(i).ok(),
            ContactRef::Pilot(k) => c.lock_pilot = Some(k),
            ContactRef::Object(i) => c.lock_object = u16::try_from(i).ok(),
            ContactRef::Point(x, y) => (c.designate_at, c.designate_exact) = (Some((x, y)), false),
        }
    }
    for ActionEvent(a) in actions.read() {
        match a {
            // Selective jettison: the next weapon key steps through the stations to jettison.
            Action::SelectWeapon if mfd.as_ref().is_some_and(|m| m.av.sms_jett) => {
                if let Some(m) = mfd.as_mut()
                    && let Some(k) = next_jett_station(&m.jett_stations, m.av.jett_station)
                {
                    m.av.jett_station = Some(k as u8);
                    let store = stores
                        .stations
                        .get(k)
                        .and_then(|&(g, _)| stores.bays.get(g?))
                        .map_or(String::new(), |b| b.name.clone());
                    msgs.show(text!("hud-jett-station", station = k as u32 + 1, store = store));
                }
            }
            Action::SelectWeapon => c.next_bay = true,
            Action::JettisonSelect => {
                if let Some(m) = mfd.as_mut() {
                    m.av.sms_jett = !m.av.sms_jett;
                    m.av.sms_ord = false;
                    m.av.jett_station = None;
                    msgs.show(if m.av.sms_jett {
                        text!("hud-jett-select")
                    } else {
                        text!("hud-jett-off")
                    });
                }
            }
            Action::EmergencyJettison => {
                c.jettison |= emergency_jettison(&stores, settings.aircraft);
            }
            // At a console the trigger is the Gepard's (`station`), not the parked aircraft's;
            // in another's gunner's cockpit his (`gunner::send_aim`).
            Action::FireWeapon
                if manning.as_deref().is_some_and(|m| m.console() || m.remote_gunner()) => {}
            // Selective jettison: the trigger lets the chosen station's stores go.
            Action::FireWeapon if mfd.as_ref().is_some_and(|m| m.av.sms_jett) => {
                let chosen = mfd.as_mut().and_then(|m| m.av.jett_station.take());
                match chosen {
                    Some(k) if k < 32 => c.jettison |= 1 << k,
                    _ => msgs.show(text!("hud-jett-select")),
                }
            }
            Action::FireWeapon if !release => {}
            Action::FireWeapon => c.fire = true,
            // In another's aircraft its dispensers are his (`gunner::send_aim`).
            Action::Flare | Action::Chaff
                if manning.as_deref().is_some_and(|m| m.remote_gunner()) => {}
            Action::Flare => c.flare = true,
            Action::Chaff => c.chaff = true,
            Action::Decoy => c.decoy = true,
            Action::IrJammer => c.toggle_irj ^= true,
            Action::Ecm => c.toggle_ecm ^= true,
            Action::BayDoors => c.toggle_bay ^= true,
            Action::DesignateTarget => c.designate = true,
            Action::SelectTarget => c.next_target = true,
            Action::CamAhead => c.camera_dir = Some(0),
            Action::NearestTarget => c.nearest_target = true,
            Action::ClearTarget => c.clear_target = true,
            Action::CamRight => c.camera_dir = Some(0x4000),
            Action::CamRear => c.camera_dir = Some(0x8000),
            Action::CamLeft => c.camera_dir = Some(0xC000),
            Action::Eject if no_seat => msgs.show(text!("hud-no-ejection-seat")),
            Action::Eject => c.eject = true,
            Action::Training => c.toggle_training ^= true,
            Action::Resupply => c.resupply = true,
            // A campaign runs in real time (`apply_time_accel`): no ACCEL on the HUD either.
            Action::TimeAccel if combat.sim.campaign().is_some() => {}
            Action::TimeAccel => accel.level = accel.next_level(),
            Action::TimeNormal => accel.level = 0,
            Action::Quit => combat.quit = true,
            Action::AcceptTasking => combat.accept_tasking = true,
            _ => {}
        }
    }
}

fn sim_hud_mode(m: HudMode) -> SimHud {
    match m {
        HudMode::Nav => SimHud::Nav,
        HudMode::Air => SimHud::Air,
        HudMode::Gnd => SimHud::Gnd,
    }
}

fn is_cockpit_view(v: View) -> bool {
    matches!(v, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear)
}

/// The flight model's state in the sim's variables.
#[allow(clippy::too_many_arguments)]
fn player_state(
    a: &Aircraft,
    pos: &WorldPos,
    gun: bool,
    trigger: bool,
    collided: bool,
    hud: &HudState,
    mfd: &MfdState,
    view: &ViewState,
    cmd: SimCommands,
) -> PlayerState {
    let (east, north, _) = bevy_to_wu(pos.0);
    let (h, p, r) = a.euler();
    PlayerState {
        x: east.round() as i32,
        y: north.round() as i32,
        altitude: a.altitude.clamp(0.0, 65535.0) as u16,
        height: (a.altitude - a.ground_altitude).clamp(0.0, 65535.0) as u16,
        heading: to_bam(h).round() as i32 as u16,
        pitch: to_bam(p).round() as i32 as i16,
        roll: to_bam(r).round() as i32 as i16,
        velocity: a.velocity.clamp(0.0, 65535.0) as u16,
        gear_up: !a.gear_down,
        flaps: a.flaps,
        brakes: a.brakes,
        on_ground: a.on_ground,
        autopilot: a.autopilot(),
        climb_rate: a.climb_rate as i32,
        fuel: a.fuel.max(0.0) as i32,
        collided,
        hud_mode: sim_hud_mode(hud.mode),
        // The gunship's pod is always up, its page shown or not: the target keys pick with it.
        camera_mfd: mfd.camera_shown() || mfd.av.sight_direction().is_some(),
        external_view: !is_cockpit_view(view.view),
        hud_visible: view.view == View::Cockpit,
        ccrp: hud.ccrp,
        ripple: mfd.ripple().0,
        ripple_ft: mfd.ripple().1,
        burst_ft: mfd.burst_ft(),
        pod: mfd.av.sight_direction().map(|d| sight_aim(d, mfd.av.sight_ground())),
        lgb_laser: mfd.av.f117.as_ref().and_then(crate::f117::IradsState::lgb_laser),
        sigint: mfd.av.f117.as_ref().and_then(crate::f117::IradsState::sigint_track),
        helmet: mfd.av.helmet.map(|d| sight_aim(d, None)),
        nozzle: a.nozzle.to_degrees().round().clamp(0.0, 255.0) as u8,
        sweep: (a.wing_sweep * 255.0).round().clamp(0.0, 255.0) as u8,
        catapult: a.catapult_report(),
        engine: [0; 3],
        stick: [0; 2],
        // Realistic avionics: each weapon in its own HUD mode, no automatic locks.
        mode_weapons: mfd.modern,
        radar: mfd.modern && mfd.av.radar_emitting(),
        slam: mfd.slam_input(),
        // The F-14's AWG-9 tracks and the next track to shoot at (`awg9::report`).
        support: Vec::new(),
        support_pilots: Vec::new(),
        launch_unit: None,
        launch_pilot: None,
        ph_active: false,
        jam: mfd.jam_input(to_bam(h).round() as i32 as u16),
        stalled: !a.on_ground && a.velocity < a.stall_speed,
        mark: Default::default(),
        cmd: SimCommands { gun, trigger, ..cmd },
    }
}

/// The targeting pod's line of sight for the sim: its direction in BAM and the ground point
/// (map units) it rests on.
pub(crate) fn pod_aim(tgp: &crate::avionics::TgpState) -> Option<stealth_sim::PodAim> {
    Some(sight_aim(tgp.los?, tgp.los_ground))
}

/// A line of sight (world direction) and its ground point for the sim.
pub(crate) fn sight_aim(d: Vec3, ground: Option<DVec3>) -> stealth_sim::PodAim {
    let heading = to_bam(d.x.atan2(-d.z)).round() as i32 as u16;
    let pitch = to_bam(d.y.clamp(-1.0, 1.0).asin()).round() as i32 as i16;
    let ground = ground.map(|p| {
        let (e, n, _) = bevy_to_wu(p);
        map_cell(e, n)
    });
    stealth_sim::PodAim { heading, pitch, ground }
}

/// The map unit (y south) a point (world units east, north) is in, for a designation: the
/// weapons aim at the middle of a map unit, where its explosions are drawn and judged. (Rounded
/// to the nearest map unit, every designation landed half a map unit, 11 m, south-east of the
/// point meant.)
pub(crate) fn map_cell(east: f64, north: f64) -> (i32, i32) {
    ((east / 32.0).floor() as i32, (0x8000 as f64 - north / 32.0).floor() as i32)
}

#[derive(SystemParam)]
struct StepParams<'w, 's> {
    time: Res<'w, Time>,
    player: Query<'w, 's, (&'static mut Aircraft, &'static WorldPos), With<Player>>,
    controls: Res<'w, FlightControls>,
    hud: Res<'w, HudState>,
    mfd: Res<'w, MfdState>,
    view: Res<'w, ViewState>,
    msgs: ResMut<'w, HudMessages>,
    accel: ResMut<'w, TimeAccel>,
    settings: Res<'w, crate::settings::Settings>,
    tiles: ResMut<'w, TileOverrides>,
    collision: Res<'w, PlayerCollision>,
    flash: ResMut<'w, crate::hud::DamageFlash>,
    sounds: MessageWriter<'w, crate::sound::PlaySound>,
    link: Option<ResMut<'w, NetLink>>,
    inbox: ResMut<'w, NetInbox>,
    awg9: Option<Res<'w, crate::awg9::Awg9>>,
}

/// The player is inside a world object (the "camera inside an object" test, feeding the
/// sim's collision rule).
#[derive(Resource, Default)]
pub struct PlayerCollision(pub bool);

/// How far round the aircraft's centre the scenery's buildings, trees and power lines are hit
/// (metres): less than the half span or the rotor's radius, so tight landing spots stay usable.
const SCENERY_REACH: f64 = 4.0;

/// Tests the pilot's eye (not the camera point, which the free and weapon views fly about)
/// against the models' plane hulls of visible tile objects, and the aircraft against the
/// generated scenery.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
fn detect_collision(
    mut collision: ResMut<PlayerCollision>,
    settings: Res<crate::settings::Settings>,
    origin: Res<crate::world::FloatingOrigin>,
    aircraft: Query<(&Aircraft, &WorldPos), With<crate::flight::Player>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    mut last: Local<Option<crate::scenery::Obstacle>>,
    hulls: Query<(
        &crate::models::CollisionHull,
        &crate::models::LodLevel,
        &crate::models::LodShown,
        &GlobalTransform,
        &InheritedVisibility,
    )>,
    tile_roots: Query<(), With<crate::world::TileObject>>,
) {
    collision.0 = false;
    let Ok((a, pos)) = aircraft.single() else { return };
    if let Some(scenery) = scenery {
        let p = pos.0;
        let hit = scenery.obstacle(
            bevy::math::DVec2::new(p.x, -p.z),
            p.y + SCENERY_REACH * 0.5,
            SCENERY_REACH,
        );
        if hit.is_some() && hit != *last {
            info!("collision with scenery: {hit:?}");
        }
        *last = hit;
        if hit.is_some() {
            collision.0 = true;
            return;
        }
    }
    let p = (pos.0 - origin.origin).as_vec3() + a.orientation * settings.cockpit_eye();
    for (hull, lod, shown, tf, vis) in &hulls {
        if !vis.get() || !shown.main || !tile_roots.contains(lod.root) {
            continue;
        }
        let scale = tf.scale().x.max(1e-6);
        // Quick reject in metres before the inverse transform.
        if p.distance(tf.translation()) > (hull.radius + 2.0) * scale {
            continue;
        }
        let local = tf.affine().inverse().transform_point3(p);
        if hull.contains(local) {
            collision.0 = true;
            return;
        }
    }
}

/// The campaign's pilot names for the flight record (Tacview).
fn record_names(
    mut combat: ResMut<Combat>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
) {
    let Some(campaign) = campaign else { return };
    let combat = &mut *combat;
    let mut ids: Vec<u8> = combat.sim.remote_pilots().iter().map(|p| p.id).collect();
    ids.push(combat.sim.active_pilot());
    for id in ids {
        if !combat.record.names.contains_key(&id)
            && let Some(name) = campaign.state().player_name(stealth_campaign::PlayerId(id))
        {
            combat.record.names.insert(id, name.to_string());
        }
    }
}

/// The player's exact pose for the flight record.
fn exact_pose(a: &Aircraft, pos: &WorldPos) -> crate::recorder::Pose {
    let (east, north, _) = bevy_to_wu(pos.0);
    let (heading, pitch, roll) = a.euler();
    crate::recorder::Pose {
        at: [east, north, a.altitude as f64],
        angles: [roll, pitch, heading].map(|v| (v as f64).to_degrees()),
    }
}

/// A report to the other players is of the simulation frame it stands for, not of the drawn
/// frame that comes a little (`late` seconds of its `dt`) after it: at 500 kt every
/// millisecond is a quarter of a metre, and they would see the aircraft shudder. To the
/// fraction of a unit, too.
fn mark_report(ps: &mut PlayerState, now: (DVec3, Quat), last: Option<(DVec3, Quat)>, k: f64) {
    /// Farther between two drawn frames (m): put there, not flown.
    const PUT: f64 = 200.0;
    let (at, rot) = match last {
        Some((at, rot)) if at.distance(now.0) < PUT => {
            (now.0.lerp(at, k), now.1.slerp(rot, k as f32))
        }
        _ => now,
    };
    let (east, north, alt) = bevy_to_wu(at);
    let (h, p, r) = Aircraft::angles(rot);
    (ps.x, ps.y) = (east.round() as i32, north.round() as i32);
    ps.altitude = alt.clamp(0.0, 65535.0) as u16;
    ps.heading = to_bam(h).round() as i32 as u16;
    ps.pitch = to_bam(p).round() as i32 as i16;
    ps.roll = to_bam(r).round() as i32 as i16;
    let whole = [ps.x, ps.y, ps.altitude as i32];
    ps.mark.rest = stealth_sim::ReportMark::rest_of([east, north, alt.max(0.0)], whole);
}

/// The player's aircraft for the flight record (Tacview).
fn telemetry(a: &Aircraft) -> crate::recorder::Telemetry {
    crate::recorder::Telemetry {
        agl: 0.0,
        fuel_lb: a.fuel,
        throttle: (a.set_thrust / 100.0).clamp(0.0, 1.0),
        afterburner: a.afterburner,
        gear_down: a.gear_down,
    }
}

fn step_combat(mut combat: ResMut<Combat>, p: StepParams) {
    let StepParams {
        time,
        mut player,
        controls,
        hud,
        mfd,
        view,
        mut msgs,
        mut accel,
        settings,
        mut tiles,
        collision,
        mut flash,
        mut sounds,
        mut link,
        mut inbox,
        awg9,
    } = p;
    let combat = &mut *combat;
    combat.explosions.clear();
    combat.wrecks.clear();
    combat.round_impacts.clear();
    combat.ground_shots.clear();
    combat.sfw_fx.clear();
    combat.jp233_fx.clear();
    combat.rocket_fx.clear();
    combat.side_gun_fx.clear();
    combat.asw_fx.clear();
    combat.signal_flares.clear();
    combat.sam_launches.clear();
    test_launch_missile(combat, time.elapsed_secs());
    for t in std::mem::take(&mut combat.prior_tiles) {
        tiles.set(t.level as usize, t.col, t.row, t.index, t.shape);
    }
    combat.kills.clear();
    combat.steps = 0;
    let Ok((mut a, pos)) = player.single_mut() else { return };
    let a = &mut *a;
    let campaign = combat.sim.campaign().is_some();
    if combat.quit && combat.end.is_none() && !campaign {
        let how = if combat.sim.carried_on() {
            // Carried on after the end: it stands, unless flown on since (an abort).
            combat.sim.quit();
            combat.sim.mission_end()
        } else {
            // Down and waiting for the rescue, an abort is a capture.
            if !combat.sim.surrender() {
                combat.sim.quit();
            }
            None
        };
        combat.end = Some(end_info(&combat.sim, how));
    }
    let dt = 1.0 / FS as f32;
    combat.accum += time.delta_secs();
    // The aircraft now and at the frame before, for the reports of the steps between.
    let pose_now = (pos.0.with_y(a.altitude as f64 * WU), a.orientation);
    let pose_last = combat.last_pose.replace(pose_now);
    let late = |accum: f32| (accum as f64 / time.delta_secs_f64().max(1e-6)).clamp(0.0, 1.0);
    // Where the player sits in another's aircraft (a gunner), it is drawn for that.
    let me = combat.sim.active_pilot();
    combat.remote_track.aboard =
        combat.sim.crew_of(me).map(|(owner, _)| owner).filter(|&owner| owner != me);
    let mut fx = Fx {
        msgs: &mut msgs,
        accel: &mut accel,
        keep_accel: settings.keep_time_accel,
        tiles: &mut tiles,
        flash: &mut flash,
        sounds: &mut sounds,
    };
    // A coop client flies on the server's simulation: its frames instead of steps.
    if let Some(NetLink::Client(client)) = link.as_deref_mut() {
        while combat.accum >= dt {
            combat.accum -= dt;
            let cmd = std::mem::take(&mut combat.pending);
            let mut ps = player_state(
                a,
                pos,
                controls.gun,
                controls.fire && !mfd.master_safe,
                collision.0,
                &hud,
                &mfd,
                &view,
                cmd,
            );
            ps.mode_weapons &= !settings.gunner_cockpit;
            ps.engine = a.engine_report(settings.aircraft.spec().helicopter);
            ps.stick = a.stick_report();
            if let Some(r) = awg9.as_deref() {
                crate::awg9::report(r, &combat.sim, &mut ps);
            }
            mark_report(&mut ps, pose_now, pose_last, late(combat.accum));
            client.send_input(&ps);
            // His own rounds fly here; what they hit on his screen he reports.
            combat.sim.set_local_player(&ps);
            for hit in combat.sim.fly_own_rounds(&ps) {
                client.send_hit(hit);
            }
        }
        let ps = player_state(a, pos, false, false, collision.0, &hud, &mfd, &view, default());
        combat.sim.set_local_player(&ps);
        // The server's frames play out a little behind, at a steady pace; what came between
        // them (changes, events) goes in order with them.
        let fs = FS as f64;
        combat.playout.advance(time.delta_secs() as f64, fs);
        combat.remote_track.advance(time.delta_secs() as f64, fs);
        follow_drawn(combat);
        // The other pilots are drawn where they are now: their reports count as they come.
        let way = stealth_net::one_way(client.rtt()) as f64 * fs;
        for m in &inbox.sim {
            if let SimMsg::Fast(step, w, ..) = m
                && combat.playout.received(*step, fs)
            {
                for p in w.pilots.iter().filter(|p| p.id != me) {
                    combat.remote_track.sample(p, way, fs);
                }
                combat.remote_track.retain(&about(w));
            }
        }
        let mut queue = std::mem::take(&mut inbox.sim).into_iter();
        while let Some(m) = queue.next() {
            match m {
                SimMsg::Slow(w) => {
                    let before: Vec<bool> =
                        combat.sim.units().iter().map(|u| u.destroyed).collect();
                    combat.sim.apply_world_slow(&w);
                    burn_aaa(combat, &before);
                }
                SimMsg::Events(events) => {
                    for e in events {
                        take_event(combat, e, a, &mut fx);
                    }
                }
                SimMsg::Fast(step, w, tick, mine) => {
                    if !combat.playout.due() {
                        inbox.sim.push(SimMsg::Fast(step, w, tick, mine));
                        inbox.sim.extend(queue);
                        break;
                    }
                    combat.prev_flights.clear();
                    combat.prev_flights.extend_from_slice(combat.sim.flights());
                    combat.prev_fine = fines(&combat.sim);
                    combat.prev_proj = *combat.sim.projectiles();
                    combat.prev_remote = remote_missiles(&combat.sim);
                    combat.sim.apply_world_fast(&w);
                    combat.sim.set_host_step(step);
                    if let Some(mine) = &mine {
                        combat.sim.apply_pilot_snap(mine);
                    }
                    combat.sim.apply_pilot_tick(&tick);
                    follow_drawn(combat);
                    let gap = combat.playout.applied(step);
                    let late = combat.playout.past() / fs;
                    for _ in 0..gap.min(MAX_STEPS) {
                        combat.sim.mirror_frame();
                    }
                    shell_strikes(combat);
                    combat.sim.set_local_player(&ps);
                    combat.steps += 1;
                    combat.record.skip(gap.clamp(1, 10 * FS as u32) - 1);
                    combat.record.telemetry = telemetry(a);
                    combat.record.pose = Some((exact_pose(a, pos), late));
                    combat.record.sample(&combat.sim);
                    wreck_fire(combat);
                }
            }
        }
    }
    while link.as_deref().is_none_or(|l| !l.is_client())
        && combat.accum >= dt
        && !combat.sim.halted()
    {
        if combat.steps >= MAX_STEPS {
            combat.accum = 0.0;
            break;
        }
        combat.accum -= dt;
        combat.steps += 1;
        let cmd = std::mem::take(&mut combat.pending);
        let mut ps = player_state(
            a,
            pos,
            controls.gun,
            controls.fire && !mfd.master_safe,
            collision.0,
            &hud,
            &mfd,
            &view,
            cmd,
        );
        // The AH-64's gunner fires whatever the pilot's master mode (`gunner`).
        ps.mode_weapons &= !settings.gunner_cockpit;
        ps.engine = a.engine_report(settings.aircraft.spec().helicopter);
        ps.stick = a.stick_report();
        if let Some(r) = awg9.as_deref() {
            crate::awg9::report(r, &combat.sim, &mut ps);
        }
        combat.prev_flights.clear();
        combat.prev_flights.extend_from_slice(combat.sim.flights());
        combat.prev_fine = fines(&combat.sim);
        combat.prev_proj = *combat.sim.projectiles();
        combat.prev_remote = remote_missiles(&combat.sim);
        let aaa_before: Vec<bool> = combat.sim.units().iter().map(|u| u.destroyed).collect();
        // A listen server steps the joined players' aircraft too.
        let mut inputs = Vec::new();
        if let Some(NetLink::Host(server)) = link.as_deref_mut() {
            inputs = server.inputs();
        }
        combat.host_frame = combat.host_frame.wrapping_add(1);
        if link.as_deref().is_some() {
            mark_report(&mut ps, pose_now, pose_last, late(combat.accum));
            ps.mark.frame = combat.host_frame;
        }
        inputs.push((0, ps));
        let events = combat.sim.step_pilots(&inputs, FS);
        shell_strikes(combat);
        if let Some(NetLink::Host(server)) = link.as_deref_mut() {
            server.after_step(&events);
        }
        burn_aaa(combat, &aaa_before);
        for e in events {
            if campaign {
                combat.campaign_events.push(e.clone());
            }
            // The other pilots' own messages, sounds and warnings are theirs.
            if e.event.is_private() && e.pilot != 0 {
                continue;
            }
            take_event(combat, e.event, a, &mut fx);
        }
        combat.record.telemetry = telemetry(a);
        combat.record.pose = Some((exact_pose(a, pos), combat.accum as f64));
        combat.record.sample(&combat.sim);
        wreck_fire(combat);
        // The other pilots as of this step (a listen server's).
        if link.as_deref().is_some() {
            let me = combat.sim.active_pilot();
            let others = combat.sim.remote_pilots();
            let ids: Vec<u8> = others.iter().map(|p| p.id).collect();
            for p in others.iter().filter(|p| p.id != me) {
                combat.remote_track.sample(p, 0.0, FS as f64);
            }
            combat.remote_track.retain(&ids);
        }
    }
    if link.as_deref().is_some_and(|l| l.is_client()) {
        combat.own_alpha = (combat.accum / dt).clamp(0.0, 1.0);
        combat.alpha = combat.playout.alpha();
        combat.frame_gap = combat.playout.span() as f32;
    } else {
        combat.alpha = (combat.accum / dt).clamp(0.0, 1.0);
        combat.own_alpha = combat.alpha;
        combat.frame_gap = 1.0;
        combat.remote_track.advance(time.delta_secs() as f64, FS as f64);
    }
    launch_shifts(combat, time.delta_secs());
    ai_missile_launches(combat);
    crate::sim_render::smooth_projectiles(combat, time.delta_secs());
    // The flight model can end the flight on its own (its ground and runway model differs in
    // detail); if the simulation does not follow within 3 s, end the mission anyway.
    // After an ejection the pilotless aircraft may crash: the parachute and the rescue go on.
    if let Some(end) = a.ended
        && combat.end.is_none()
        && combat.sim.chute().is_none()
        && !campaign
        && !combat.observing
    {
        combat.flight_end_timer += time.delta_secs();
        if combat.flight_end_timer > 3.0 {
            combat.sim.quit();
            combat.end = Some(end_info(&combat.sim, Some(end)));
        }
    }
}

/// A coop client's simulation learns where the other pilots' aircraft are drawn.
fn follow_drawn(combat: &mut Combat) {
    let track = &combat.remote_track;
    let shifts = (combat.sim.remote_pilots().iter())
        .map(|p| (p.id, track.shift(p).round().as_ivec3().into()))
        .collect();
    combat.sim.set_drawn_shifts(shifts);
}

/// The pilots a server's frame knows: those sent this time and those left out (far away).
fn about(w: &stealth_sim::net::WorldFast) -> Vec<u8> {
    w.present.iter().copied().chain(w.pilots.iter().map(|p| p.id)).collect()
}

/// The other pilots' weapons leave their aircraft where it is drawn, ahead of the frame the
/// weapons are shown at (`Combat::launch_shift`).
fn launch_shifts(combat: &mut Combat, dt: f32) {
    let me = combat.sim.active_pilot();
    let mut live = Vec::new();
    for p in combat.sim.remote_pilots().iter().filter(|p| p.id != me) {
        for &(slot, m) in &p.missiles {
            let key = (p.id, slot);
            live.push(key);
            let shift = combat.remote_track.shift(p);
            let e = combat.launch_shift.entry(key).or_insert((m.spec, shift, 0.0));
            if e.0 != m.spec {
                *e = (m.spec, shift, 0.0);
            }
            e.2 += dt;
        }
    }
    combat.launch_shift.retain(|k, _| live.contains(k));
}

/// How far (Bevy metres) another pilot's weapon in flight is drawn from where it is: from its
/// aircraft as drawn to its own path over its first seconds.
pub fn launch_offset(combat: &Combat, key: (u8, u8)) -> DVec3 {
    const SECS: f32 = 2.0;
    combat.launch_shift.get(&key).map_or(DVec3::ZERO, |&(_, s, age)| {
        let k = 1.0 - (age / SECS).clamp(0.0, 1.0);
        crate::world::wu_to_bevy(s.x, s.y, s.z) * (k * k * (3.0 - 2.0 * k)) as f64
    })
}

/// The AI's missiles drawn as missiles (a Chaparral's, a ship's: `sim_render::ai_missile_model`)
/// that left since the last frame: each one's launch flashes and sounds where it is, as a SAM
/// site's does.
fn ai_missile_launches(combat: &mut Combat) {
    let seen = combat.ai_missiles_seen;
    let mut next = seen;
    let mut launches = Vec::new();
    for m in combat.sim.ai_missiles() {
        if m.id >= seen && crate::sim_render::ai_missile_model(&combat.data, m.spec).is_some() {
            launches.push(crate::sim_render::metres_point(m.pos));
        }
        next = next.max(m.id.wrapping_add(1));
    }
    combat.ai_missiles_seen = next;
    combat.sam_launches.extend(launches);
}

/// One of the other pilots' weapons in flight: (pilot, slot) and its record.
pub type RemoteMissile = ((u8, u8), Projectile);

/// The other pilots' weapons in flight.
pub fn remote_missiles(sim: &Sim) -> Vec<RemoteMissile> {
    let me = sim.active_pilot();
    sim.remote_pilots()
        .iter()
        .filter(|p| p.id != me)
        .flat_map(|p| p.missiles.iter().map(move |&(s, m)| ((p.id, s), m)))
        .collect()
}

/// The player's radar burns through a jamming fighter's noise this close (map units, about
/// 26 km: a third of the range it sees a fighter at); the other friendly radars at this share
/// (percent) of their reach.
pub const BURN_THROUGH_MAP: i32 = 1664;
pub const BURN_THROUGH_PCT: i32 = 35;

/// `--log-flight` / `--log-sim`: simulation events on stdout (test automation).
fn log_event(data: &SimData, e: &SimEvent, t: f32) {
    match e {
        SimEvent::Sound { .. }
        | SimEvent::SoundAt { .. }
        | SimEvent::Rwr(_)
        | SimEvent::Log(_)
        | SimEvent::CancelTimeAccel
        | SimEvent::RoundImpact { .. } => {}
        SimEvent::MissileLaunched { slot, spec, launcher } => {
            println!("sim t={t:.1} launch slot {slot} {} by {launcher:?}", data.missile(*spec).name)
        }
        e => println!("sim t={t:.1} {e:?}"),
    }
}

/// Text for the end overlay (in [`stealth_i18n::flight_language`]: the VR end screen draws it
/// with the stroke font).
trait EndSource {
    fn describe(self) -> String;
}

impl EndSource for Option<MissionEnd> {
    fn describe(self) -> String {
        tf!(match self {
            Some(e) => match (e.outcome, e.landing_type) {
                (0, 2) => "outcome-ejected",
                (0, 4) => "outcome-rescued",
                (8, _) => "outcome-captured",
                (0, _) => "outcome-landed",
                (1, _) => "outcome-crashed",
                (2, _) => "outcome-collision",
                (5, _) => "outcome-bad-landing",
                (6, _) => "outcome-ejection-failed",
                _ => "outcome-aborted",
            },
            None => "outcome-aborted",
        })
        .into()
    }
}

impl EndSource for Option<FlightEnd> {
    fn describe(self) -> String {
        tf!(match self {
            Some(FlightEnd::Landed) => "outcome-landed",
            Some(FlightEnd::BadLanding) => "outcome-bad-landing",
            Some(FlightEnd::Crash) => "outcome-crashed",
            None => "outcome-aborted",
        })
        .into()
    }
}

fn end_info(sim: &Sim, how: impl EndSource) -> EndInfo {
    let o = sim.objectives();
    let done = |b: bool| tf!(if b { "end-accomplished" } else { "end-not-accomplished" });
    // Debrief log kinds: 1/12 world object, 2 tile object, LOG_UNIT ground unit, 3 aircraft.
    let (mut air, mut ground) = (0, 0);
    for e in sim.event_log() {
        match e.kind & 0x3F {
            3 => air += 1,
            1 | 2 | 12 | stealth_sim::score::LOG_UNIT => ground += 1,
            _ => {}
        }
    }
    let d = sim.damage_effects();
    let mut lines = vec![
        tf!("end-primary", result = done(o.primary_done)),
        tf!("end-kills", air = air, ground = ground),
        tf!(
            "end-time",
            time = format!("{}:{:02}", sim.mission_tick() / 60, sim.mission_tick() % 60)
        ),
    ];
    if sim.has_secondary() {
        lines.insert(1, tf!("end-secondary", result = done(o.secondary_done)));
    }
    if d.bits != 0 {
        lines.push(tf!("end-damage", hits = d.hits));
    }
    if sim.invulnerable() {
        lines.push(tf!("end-training").into());
    }
    EndInfo { title: how.describe(), lines }
}

#[derive(SystemParam)]
struct Outputs<'w, 's> {
    player: Query<'w, 's, (&'static mut Aircraft, &'static WorldPos), With<Player>>,
    stores: ResMut<'w, Stores>,
    wps: ResMut<'w, Waypoints>,
    msgs: ResMut<'w, HudMessages>,
    clock: ResMut<'w, MissionClock>,
    emv: ResMut<'w, Emv>,
    warnings: ResMut<'w, Warnings>,
    cm: ResMut<'w, Countermeasures>,
    contacts: ResMut<'w, Contacts>,
    iff: ResMut<'w, crate::iff::Iff>,
    cam: ResMut<'w, TrackCam>,
    cues: ResMut<'w, HudCues>,
    hud: Res<'w, HudState>,
    view: Res<'w, ViewState>,
    accel: Res<'w, TimeAccel>,
    settings: Res<'w, crate::settings::Settings>,
    emitters: ResMut<'w, crate::rwr::Emitters>,
    ships: Option<Res<'w, crate::world::Ships>>,
    tiles: Res<'w, TileOverrides>,
    time: Res<'w, Time>,
    mfd: Res<'w, MfdState>,
    orders: ResMut<'w, MissionOrders>,
    campaign: Option<Res<'w, crate::campaign::ActiveCampaign>>,
    theater: Option<Res<'w, crate::world::Theater>>,
    gunner: Option<Res<'w, crate::gunner::GunnerState>>,
}

/// Map units -> world units (east, north).
pub fn map_wu(x: i32, y: i32) -> (f64, f64) {
    (x as f64 * 32.0, (0x8000 - y) as f64 * 32.0)
}

/// Interpolated world position (wu east, wu north, viewZ) of a flight unit.
pub fn unit_position(prev: Option<&FlightUnit>, u: &FlightUnit, alpha: f32) -> (f64, f64, f64) {
    let cur = (u.wx as f64, (0x100000 - u.wy) as f64, u.alt as f64);
    let Some(p) = prev.filter(|p| (p.wx - u.wx).abs() < 0x4000 && (p.wy - u.wy).abs() < 0x4000)
    else {
        return cur;
    };
    let old = (p.wx as f64, (0x100000 - p.wy) as f64, p.alt as f64);
    let t = alpha as f64;
    (old.0 + (cur.0 - old.0) * t, old.1 + (cur.1 - old.1) * t, old.2 + (cur.2 - old.2) * t)
}

/// Another pilot's aircraft while airborne, as drawn: world position (wu east, north, alt),
/// velocity (Bevy metres per second along the nose) and type name.
pub fn remote_motion(combat: &Combat, id: u8) -> Option<((f64, f64, f64), DVec3, &'static str)> {
    let p = combat.sim.remote_pilots().into_iter().find(|p| p.id == id && !p.on_ground)?;
    let v = combat.remote_track.view(&p);
    let r = std::f64::consts::TAU / 65536.0;
    let (h, pitch) = ((v.heading as u16) as f64 * r, (v.pitch as i16) as f64 * r);
    let dir = DVec3::new(h.sin() * pitch.cos(), pitch.sin(), -h.cos() * pitch.cos());
    let name = if p.comanche {
        "RAH-66"
    } else if p.kiowa {
        "OH-58D"
    } else if p.chinook {
        "CH-47F"
    } else if p.seahawk {
        "MH-60R"
    } else if p.apache {
        "AH-64D"
    } else if p.gunship {
        "AH-1Z"
    } else if p.helicopter {
        "UH-60A"
    } else if p.aardvark {
        "F-111F"
    } else if p.phantom {
        "F-4E"
    } else if p.strike_eagle {
        "F-15E"
    } else if p.tornado {
        "Tornado"
    } else if p.a10 {
        "A-10"
    } else if p.harrier {
        "AV-8B"
    } else if p.raptor {
        "F-22A"
    } else if p.lightning {
        "F-35C"
    } else if p.rafale {
        "Rafale"
    } else if p.typhoon {
        "Typhoon"
    } else if p.growler {
        "EA-18G"
    } else if p.hornet {
        "F/A-18E"
    } else if p.intruder {
        "A-6C"
    } else if p.tomcat {
        "F-14B"
    } else if p.galaxy {
        "C-5"
    } else if p.spectre {
        "AC-130"
    } else if p.external_stores {
        "F-16"
    } else {
        "F-117A"
    };
    Some(((v.wx as f64, v.wy as f64, v.alt as f64), dir * v.knots as f64 * 0.514_444, name))
}

/// Projects a world point (wu east, north, viewZ) seen from the eye point (aircraft frame) into
/// the 320x200 cockpit screen (f = 256, vertical 0.75 f, centre (159, 52)); None behind the eye.
pub fn project_cockpit(
    a: &Aircraft,
    pos: &WorldPos,
    eye: Vec3,
    east: f64,
    north: f64,
    alt: f64,
) -> Option<(i32, i32)> {
    let eye = pos.0 + (a.orientation * eye).as_dvec3();
    let d: DVec3 = wu_to_bevy(east, north, alt) - eye;
    let l = a.orientation.inverse() * d.as_vec3();
    let z = -l.z;
    if z < 1.0 {
        return None;
    }
    let sx = (160.0 + crate::cockpit::FOCAL * l.x / z).floor();
    let sy = (52.0 - crate::cockpit::VSCALE * crate::cockpit::FOCAL * l.y / z).round();
    (sx.abs() < 10000.0 && sy.abs() < 10000.0).then_some((sx as i32, sy as i32))
}

/// Direction from the cockpit eye to a world point (wu east, north, viewZ) in the aircraft
/// frame (x right, y up, -z forward), normalised.
pub fn direction_cockpit(
    a: &Aircraft,
    pos: &WorldPos,
    eye: Vec3,
    east: f64,
    north: f64,
    alt: f64,
) -> Option<Vec3> {
    let eye = pos.0 + (a.orientation * eye).as_dvec3();
    let d: DVec3 = wu_to_bevy(east, north, alt) - eye;
    (a.orientation.inverse() * d.as_vec3()).try_normalize()
}

fn on_hud(p: Option<(i32, i32)>) -> Option<(i32, i32)> {
    p.filter(|&(x, y)| (0..320).contains(&x) && (0..91).contains(&y))
}

/// Tracking-camera zoom step (`mfd::CAM_ZOOMS`) for a range in map units.
/// ASSUMED: the target stays a few pixels to a quarter of the MFD wide, i.e. the magnification
/// grows with the range beyond 1 km, up to the last step.
pub fn camera_zoom(range: i32) -> u8 {
    crate::mfd::cam_zoom_for(range as f32 / 16.0)
}

/// Sim frames between launch zone searches (flying the missiles out takes a while).
const ZONE_EVERY: i32 = 3;
/// Seconds the drawn launch zone and range caret take to ease most of the way (63 %) to new
/// ones: the zone over a few searches, smoothing out their jitter.
const ZONE_EASE: f32 = 0.5;
const RANGE_EASE: f32 = 0.1;
/// A launch zone range (km) jumping by more than this from the one drawn (a share of it and
/// at least) is held back, and searches in a row that have to agree on it before it is drawn.
const ZONE_JUMP: (f32, f32) = (0.15, 1.5);
const ZONE_CONFIRM: usize = 4;
/// The range caret: km a frame it may move, frames in a row to agree on a jump.
const RANGE_JUMP: f32 = 1.0;
const RANGE_CONFIRM: usize = 8;

/// A value on the HUD that ignores sudden jumps: one far from the value drawn (or a value
/// appearing or going away) only counts once `confirm` updates in a row agree on it.
#[derive(Debug, Clone, Default)]
struct Steady {
    value: Option<f32>,
    /// The jump held back, one entry per update.
    pending: Vec<Option<f32>>,
}

impl Steady {
    fn reset(&mut self, v: Option<f32>) {
        self.value = v;
        self.pending.clear();
    }

    /// `jump`: the largest change from a value that is no jump.
    fn update(&mut self, v: Option<f32>, jump: impl Fn(f32) -> f32, confirm: usize) {
        let near = |a: Option<f32>, b: Option<f32>| match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() <= jump(a),
            (a, b) => a.is_none() && b.is_none(),
        };
        if near(self.value, v) {
            self.reset(v);
            return;
        }
        // Held back until it holds: each update near the last.
        if self.pending.last().is_some_and(|&p| !near(p, v)) {
            self.pending.clear();
        }
        self.pending.push(v);
        if self.pending.len() >= confirm {
            self.reset(v);
        }
    }
}

/// The launch zone and range caret as drawn: each range steady ([`Steady`]), the zone easing
/// toward it.
#[derive(Default)]
struct ZoneDisplay {
    /// Shortest, longest and no-escape range.
    steady: [Steady; 3],
    /// km: shortest, longest and no-escape range.
    shown: Option<(f32, f32, Option<f32>)>,
    range: Steady,
    range_shown: Option<f32>,
}

impl ZoneDisplay {
    /// A new search: `found` (km) for the target and store the last was for unless `fresh`.
    fn found(&mut self, found: Option<(f32, f32, Option<f32>)>, fresh: bool) {
        let values = [found.map(|z| z.0), found.map(|z| z.1), found.and_then(|z| z.2)];
        for (s, v) in self.steady.iter_mut().zip(values) {
            if fresh {
                s.reset(v);
            } else {
                s.update(v, |a| (a * ZONE_JUMP.0).max(ZONE_JUMP.1), ZONE_CONFIRM);
            }
        }
        if fresh {
            self.shown = None;
        }
    }

    /// Eases the zone drawn `dt` seconds toward the steady one.
    fn ease(&mut self, dt: f32) {
        let k = 1.0 - (-dt / ZONE_EASE).exp();
        let ease = |a: f32, b: f32| a + (b - a) * k;
        let [lo, hi, ne] = &self.steady;
        let target = lo.value.zip(hi.value).map(|(lo, hi)| (lo, hi, ne.value));
        self.shown = match (self.shown, target) {
            (Some(a), Some(b)) => Some((
                ease(a.0, b.0),
                ease(a.1, b.1),
                match (a.2, b.2) {
                    (Some(x), Some(y)) => Some(ease(x, y)),
                    (_, y) => y,
                },
            )),
            (_, b) => b,
        };
    }

    /// The range caret's range now (km), held back from sudden jumps and eased over `dt`
    /// seconds.
    fn range(&mut self, km: f32, fresh: bool, dt: f32) -> f32 {
        if fresh || self.range.value.is_none() {
            self.range.reset(Some(km));
            self.range_shown = None;
        } else {
            self.range.update(Some(km), |_| RANGE_JUMP, RANGE_CONFIRM);
        }
        let to = self.range.value.unwrap_or(km);
        let k = 1.0 - (-dt / RANGE_EASE).exp();
        let shown = self.range_shown.map_or(to, |a| a + (to - a) * k);
        self.range_shown = Some(shown);
        shown
    }
}

/// How near a friendly ship or carrier (map units) a theater ship counts as its escort (the
/// theaters place a carrier's escorts some 200-600 units out, other ships over 900).
const ESCORT_REACH: i32 = 768;

/// What a launch zone was found for: the HUD mode, the locks and the selected store.
type ZoneKey = (Option<HudMode>, Option<usize>, Option<usize>, Option<u8>, Option<usize>, bool);

/// Publishes the simulation state into the cockpit and the flight model (every frame).
fn publish(
    mut combat: ResMut<Combat>,
    mut zone: Local<ZoneDisplay>,
    mut drops: Local<DropWatch>,
    out: Outputs,
) {
    let o = combat.sim.objectives();
    let waypoint_changed = o.waypoint != combat.sim_waypoint;
    combat.sim_waypoint = o.waypoint;
    // The launch zone, found every few sim frames, at once for another target or store. The
    // drawn one holds back sudden jumps and eases toward it (ZoneDisplay), but starts afresh
    // for another target or store.
    let frame = combat.sim.frame();
    let t = combat.sim.targeting();
    let key = (
        Some(out.hud.mode),
        t.ground,
        t.air,
        t.pilot,
        combat.sim.weapon_groups().1,
        combat.sim.gun_selected(),
    );
    let fresh = key != combat.launch_zone.2;
    if fresh || (frame - combat.launch_zone.0).rem_euclid(0x10000) >= ZONE_EVERY {
        combat.launch_zone = (frame, combat.sim.launch_zone(), key);
        let found = combat.launch_zone.1.and_then(|z| {
            let km = |mu: i32| mu as f32 * 32.0 * WU as f32 / 1000.0;
            z.zone.map(|(lo, hi)| (km(lo), km(hi), z.no_escape.map(km)))
        });
        zone.found(found, fresh);
    }
    let dt = out.time.delta_secs();
    let wall = out.time.elapsed_secs_f64();
    zone.ease(dt);
    // The last kill's mark: from now, for its moment.
    if let Some(m) = combat.kill_mark.as_mut() {
        let since = *m.since.get_or_insert(wall);
        if wall - since > crate::hud::KILL_MARK_SECS as f64 {
            combat.kill_mark = None;
        }
    }
    // A radar in standby adds nothing to the friendly side's air picture.
    let radar_off = out.mfd.modern && out.mfd.av.radar_off();
    // A radar jet's picture of the enemy's jamming fighters: only inside a radar's burn-through.
    let jam_aware = out.mfd.modern && out.mfd.av.radar;
    combat.sim.set_player_radar_off(radar_off);
    let combat = &*combat;
    let Outputs {
        mut player,
        mut stores,
        mut wps,
        mut msgs,
        mut clock,
        mut emv,
        mut warnings,
        mut cm,
        mut contacts,
        mut iff,
        mut cam,
        mut cues,
        hud,
        view,
        accel,
        settings,
        mut emitters,
        ships,
        tiles,
        time: _,
        mfd,
        mut orders,
        campaign,
        theater,
        gunner,
    } = out;
    let gun_on_pod = crate::gunner::gun_on_pod(&combat.sim, gunner.as_deref());
    // Achieved stays achieved (a campaign sortie's objective is ticked by the campaign).
    for (k, done) in [o.primary_done, o.secondary_done].into_iter().enumerate() {
        if done && !orders.done[k] {
            orders.done[k] = true;
        }
    }
    let eye = settings.cockpit_eye();
    let sim = &combat.sim;
    let data = &combat.data;
    let Ok((mut a, pos)) = player.single_mut() else { return };

    // Flight model: bay doors and damage.
    a.bay_open = sim.bay_doors_open();
    let d = sim.damage_effects();
    let damage = FlightDamage {
        throttle_cap: d.throttle_cap.map(|c| c as f32),
        stick_jitter: d.stick_jitter as f32,
        autopilot_failed: d.autopilot_failed,
        fuel_leak: d.fuel_leak as f32,
        heavy_stall: d.heavy_stall,
        fragile: d.fragile,
        roll_trim: d.controls.roll as f32 / 1000.0,
        pitch_trim: d.controls.pitch as f32 / 1000.0,
        roll_swing: d.controls.roll_swing as f32 / 1000.0,
        pitch_swing: d.controls.pitch_swing as f32 / 1000.0,
        swing_period: d.controls.period as f32 / 10.0,
    };
    if a.damage != damage {
        a.damage = damage;
    }

    // The external tanks' fuel (filled as they are hung, lost with them).
    a.hang_tanks(sim.fuel_tanks().min(u8::MAX as usize) as u8);

    // Stores (one entry per weapon carried) and gun. In another's aircraft (his gunner) the
    // stores are his as the crew is told (the player's own aircraft waits parked, empty): the
    // weapon selected is the gunner's own in a gunner's cockpit, else the owner's.
    let me = sim.active_pilot();
    let ridden = sim.crew_view(me).filter(|v| v.owner != me);
    let crew_station = gunner.as_deref().and_then(|g| g.crew_station()).flatten();
    let own_choice = ridden.is_some() && settings.gunner_cockpit;
    let (bays, groups, cur) = match &ridden {
        Some(v) => {
            let bays: Vec<(i32, i32)> =
                v.stores.iter().map(|&(w, n)| (w as i32, n as i32)).collect();
            let mut groups: Vec<(i32, i32)> = Vec::new();
            for &(w, n) in bays.iter().filter(|b| b.0 >= 0) {
                match groups.iter_mut().find(|g| g.0 == w) {
                    Some(g) => g.1 += n,
                    None => groups.push((w, n)),
                }
            }
            let kind = if own_choice {
                crew_station.and_then(|s| bays.get(s as usize)).map(|b| b.0)
            } else {
                v.weapon.map(|w| w.0 as i32)
            };
            let cur = kind.and_then(|k| groups.iter().position(|g| g.0 == k));
            (bays, groups, cur)
        }
        None => {
            let (groups, cur) = sim.weapon_groups();
            (sim.bays().0.to_vec(), groups, cur)
        }
    };
    let cur = cur.unwrap_or(crate::hud::NO_STORE);
    let new_bays: Vec<Bay> = groups
        .iter()
        .map(|&(w, count)| {
            let wt = &data.weapons[(w.max(0) as usize).min(data.weapons.len() - 1)];
            Bay {
                name: crate::f117::store_name(&mfd.av, wt.spec, false)
                    .map_or_else(|| wt.long_name.clone(), str::to_owned),
                short: crate::f117::store_name(&mfd.av, wt.spec, true)
                    .map_or_else(|| wt.short_name.clone(), str::to_owned),
                count: count.max(0) as u32,
                picture: wt.picture.max(0) as usize,
                air_to_air: wt.spec > 0 && data.missile(wt.spec as i32).class == 7,
                range_km: if wt.spec > 0 {
                    data.missile(wt.spec as i32).lock_range.max(0) as f32
                } else {
                    0.0
                },
                sfw: wt.spec as i32 == stealth_sim::CBU105_SPEC,
                weapon: w,
                fuel_tank: sim.fuel_tank(w),
            }
        })
        .collect();
    let turret = settings.aircraft.spec().turret;
    let (gun, gun_selected) = match &ridden {
        Some(v) => (
            (turret || v.gun_ammo > 0).then_some(v.gun_ammo.max(0) as u32),
            if own_choice { turret && crew_station.is_none() } else { v.weapon.is_none() },
        ),
        None => (sim.has_gun().then(|| sim.gun_ammo().max(0) as u32), sim.gun_selected()),
    };
    let gun_slave = turret.then_some(if gun_on_pod { "TGP" } else { "HMS" });
    let stations: Vec<(Option<usize>, u32)> = bays
        .iter()
        .map(|&(w, n)| (groups.iter().position(|g| g.0 == w && w >= 0), n.max(0) as u32))
        .collect();
    if stores.selected != cur
        || stores.stations != stations
        || stores.gun_selected != gun_selected
        || stores.gun_slave != gun_slave
        || stores.gun_rounds != gun
        || stores.bays.len() != new_bays.len()
        || stores
            .bays
            .iter()
            .zip(&new_bays)
            .any(|(a, b)| a.count != b.count || a.name != b.name || a.weapon != b.weapon)
    {
        stores.bays = new_bays;
        stores.selected = cur;
        stores.gun_rounds = gun;
        stores.gun_selected = gun_selected;
        stores.gun_slave = gun_slave;
        stores.stations = stations;
    }

    // Waypoints: the mission logic switches to the next one when an objective is done.
    if waypoint_changed {
        let w = wps.for_mission_waypoint(o.waypoint.max(0) as usize);
        wps.current = w;
        wps.mission_current = w;
    }
    msgs.training = sim.invulnerable();
    msgs.accel = accel.level;
    match combat.sky_seconds {
        Some(s) => {
            *clock = MissionClock { start_seconds: 0.0, elapsed: Some(s), rate: combat.sky_ratio }
        }
        None => clock.elapsed = Some(sim.mission_tick() as f32),
    }

    // Panel: EMV gauge, lights, countermeasures.
    let (egr, ear) = sim.signal_bars();
    *emv = Emv {
        emv: sim.emv().clamp(0, 99) as f32 / 99.0,
        egr: egr.map_or(0.0, |b| b.length.clamp(0, 99) as f32 / 99.0),
        ear: ear.map_or(0.0, |b| b.length.clamp(0, 99) as f32 / 99.0),
    };
    // In another's aircraft (his crew): its lights and damage as the crew is told.
    let me = sim.active_pilot();
    let (l, bits, radar_track) = match sim.crew_view(me).filter(|v| v.owner != me) {
        Some(v) => (v.lights, v.damage, v.radar_track),
        None => (sim.lights(), d.bits, sim.identification().2 != 0),
    };
    // With the modern avionics the TRACK light (flashing) and the radar track caution go by
    // the radar warning receiver: a radar on its scope tracks the aircraft (a gun's fire
    // control radar too). The classic TRAK count also holds radars that have dropped off the
    // scope (out of their range, or until its next count), with nothing on it to say whose.
    let own = sim.crew_view(me).is_none_or(|v| v.owner == me);
    let (tracked, radar_track) = if mfd.modern && own {
        let rwr = emitters.list.iter().any(|e| e.tracking);
        (rwr && sim.frame() & 1 != 0, rwr)
    } else {
        (l.trak, radar_track)
    };
    *warnings = Warnings {
        radar_missile: l.rad,
        ir_missile: l.ir,
        tracked,
        lock: l.lock,
        radar_track,
        missile_warning: bits & dmg::MW != 0,
        engine: bits & dmg::ENG != 0,
        fire_control: bits & dmg::FC != 0,
        jammer: bits & dmg::JAM != 0,
        fire: bits & dmg::FIRE != 0,
        fuel: false,
        bay_doors: bits & dmg::BD != 0,
        avionics: bits & dmg::AV != 0,
        emv_warning: l.emv_warning,
    };
    // In another's aircraft (his gunner): its dispensers as the crew is told.
    let (flares, chaff, decoys) = match sim.crew_view(me).filter(|v| v.owner != me) {
        Some(v) => {
            let (f, c, d) = v.countermeasures;
            (f as i32, c as i32, d as i32)
        }
        None => sim.stores(),
    };
    let lamp = |on: bool| if on { 1.0 } else { 0.0 };
    *cm = Countermeasures {
        chaff: chaff.max(0) as u32,
        flares: flares.max(0) as u32,
        decoys: decoys.max(0) as u32,
        ecm: sim.ecm(),
        ir_jammer: sim.ir_jammer(),
        active: [lamp(l.chaff), lamp(l.flare), lamp(l.decoy)],
    };

    // MFD contacts: aircraft, missiles, ground radars and the mission targets.
    contacts.list.clear();
    contacts.radar_arc =
        sim.radar_arc().filter(|a| a.frames_left > 0).map(|a| crate::mfd::MapArc {
            x: a.x as f64,
            y: a.y as f64,
            radius: a.radius_km as f64 * 64.0,
            arc: a.arc.map(|(s, e)| (s as u8, e as u8)),
            colour: a.colour,
        });
    // With the radar in standby the displays show the aircraft the other friendly radars see.
    let eyes = radar_off.then(|| {
        crate::campaign::picture::friendly_eyes(campaign.as_ref().map(|c| c.state()), sim)
    });
    let mut jam_eyes: Option<Vec<(i32, i32, i32)>> = None;
    for (i, u, _) in sim.active_aircraft() {
        if u.flags & fflags::AIRBORNE == 0 || u.flags & fflags::DESTROYED != 0 {
            continue;
        }
        let (east, north, alt) = unit_position(combat.prev_flights.get(i), &u, combat.alpha);
        let kind = if sim.drones().is_some_and(|d| d.contains(i)) {
            ContactKind::Drone
        } else {
            ContactKind::Aircraft
        };
        let friendly = sim.friendly_unit(i, u.spec);
        let jammer = !friendly && kind == ContactKind::Aircraft && stealth_sim::jammer_type(u.spec);
        // Friendly aircraft and the drones are on the datalink. A jamming fighter: only where
        // a radar burns through its noise (the player's own, unless in standby, and the other
        // friendly radars, much closer in than they see a fighter).
        let seen = if jammer && jam_aware {
            let p = sim.player();
            let own = !radar_off
                && crate::campaign::picture::near(u.x, u.y, p.mx, p.my, BURN_THROUGH_MAP);
            own || jam_eyes
                .get_or_insert_with(|| {
                    crate::campaign::picture::friendly_eyes(
                        campaign.as_ref().map(|c| c.state()),
                        sim,
                    )
                })
                .iter()
                .any(|&(ex, ey, r)| {
                    crate::campaign::picture::near(u.x, u.y, ex, ey, r * BURN_THROUGH_PCT / 100)
                })
        } else {
            friendly
                || kind == ContactKind::Drone
                || eyes.as_ref().is_none_or(|e| crate::campaign::picture::seen_by(e, u.x, u.y))
        };
        contacts.list.push(Contact {
            kind,
            east,
            north,
            alt: alt as f32,
            heading: u.heading as u16,
            friendly,
            identity: None,
            target: Some(ContactRef::Unit(i)),
            threat: None,
            seen,
            own: false,
            jammer,
            speed: (u.speed as f64 * crate::world::WU) as f32,
        });
    }
    // The other players: friendly aircraft, and their weapons in flight.
    let me = sim.active_pilot();
    for p in sim.remote_pilots().iter().filter(|p| p.id != me && p.chute.is_none()) {
        if !p.on_ground {
            let v = combat.remote_track.view(p);
            contacts.list.push(Contact {
                kind: ContactKind::Aircraft,
                east: v.wx as f64,
                north: v.wy as f64,
                alt: v.view_z as f32,
                heading: v.heading as u16,
                friendly: true,
                identity: None,
                target: Some(ContactRef::Pilot(p.id)),
                threat: None,
                seen: true,
                own: false,
                jammer: false,
                speed: (v.knots as f64 * 0.514_444) as f32,
            });
        }
        for (_, m) in &p.missiles {
            let (east, north) = map_wu(m.x, m.y);
            contacts.list.push(Contact {
                kind: ContactKind::Missile,
                east,
                north,
                alt: m.alt as f32,
                heading: m.heading as u16,
                friendly: true,
                identity: None,
                target: None,
                threat: None,
                seen: true,
                own: false,
                jammer: false,
                speed: 0.0,
            });
        }
    }
    // The simulation's projectiles: the enemy's, and the player's own from slot 8 on.
    for (s, m, _, _) in sim.active_projectiles() {
        let (east, north) = map_wu(m.x, m.y);
        let own = s >= 8;
        contacts.list.push(Contact {
            kind: ContactKind::Missile,
            east,
            north,
            alt: m.alt as f32,
            heading: m.heading as u16,
            friendly: own,
            identity: None,
            target: None,
            threat: None,
            seen: true,
            own,
            jammer: false,
            speed: 0.0,
        });
    }
    let objects = sim.objects();
    // A campaign shows the rings of the enemy sites friendly aircraft have detected (or recon
    // has mapped) only.
    let spotted = |i: usize| {
        campaign.as_ref().is_none_or(|c| c.state().site(i as u16).is_some_and(|s| s.spotted))
    };
    for (i, ob) in objects.iter().enumerate().take(sim.ground_unit_count()).skip(3) {
        if ob.unit_type > 0
            && ob.flags & (oflags::DESTROYED | oflags::NEUTRAL) == 0
            && i < objects.len()
            && !sim.object_is_ship(i)
        {
            let friendly = ob.flags & oflags::FRIENDLY != 0;
            let (east, north) = map_wu(ob.x, ob.y);
            let label = crate::rwr::rwr_label(sim.threat_name(ob.unit_type), false);
            let mut sym = [0u8; 3];
            for (d, s) in sym.iter_mut().zip(label.bytes()) {
                *d = s;
            }
            let threat = Some(crate::mfd::Threat {
                km: crate::rwr::km(sim.site_lock_range(ob.unit_type)),
                label: sym,
                doppler: sim.radar_doppler(ob.unit_type),
                ring: friendly || spotted(i),
            });
            contacts.list.push(Contact {
                kind: ContactKind::GroundRadar,
                east,
                north,
                alt: 0.0,
                heading: 0,
                friendly,
                identity: None,
                target: Some(ContactRef::Object(i)),
                threat,
                seen: true,
                own: false,
                jammer: false,
                speed: 0.0,
            });
        }
    }
    // Ships (on the datalink): the world's ship objects (armed ones with their threat ring)
    // and the theater's ships among the tile objects, friendly ones lockable too.
    let mut ship_at = Vec::new();
    for (i, ob) in objects.iter().enumerate().skip(3) {
        if ob.flags & oflags::DESTROYED != 0 || !sim.object_is_ship(i) || (ob.x, ob.y) == (0, 0) {
            continue;
        }
        let (east, north) = map_wu(ob.x, ob.y);
        let friendly = ob.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0;
        let armed = ob.unit_type > 0 && i < sim.ground_unit_count() && !friendly;
        let threat = armed.then(|| crate::mfd::Threat {
            km: crate::rwr::km(sim.site_lock_range(ob.unit_type)),
            label: [0; 3],
            doppler: sim.radar_doppler(ob.unit_type),
            ring: true,
        });
        let target = Some(ContactRef::Object(i));
        contacts.list.push(Contact {
            kind: ContactKind::Ship,
            east,
            north,
            alt: 0.0,
            heading: 0,
            friendly,
            identity: None,
            target,
            threat,
            seen: true,
            own: false,
            jammer: false,
            speed: 0.0,
        });
        ship_at.push((ob.x, ob.y));
    }
    for s in ships.iter().flat_map(|s| s.0.iter()) {
        let (x, y) = s.map_xy();
        if ship_at.iter().any(|&(ox, oy)| (ox - x).abs() < 2 && (oy - y).abs() < 2)
            || tiles.shapes.get(&s.key).is_some_and(|&sh| sh != s.shape as i32)
        {
            continue;
        }
        // Friendly where the world has a friendly or neutral object (a carrier), or near a
        // friendly or neutral ship (a carrier's escorts).
        let friendly = objects.iter().enumerate().any(|(i, o)| {
            let ship = sim.object_is_ship(i) || o.flags & oflags::CARRIER != 0;
            let reach = if ship { ESCORT_REACH } else { 2 };
            (o.x - x).abs() < reach
                && (o.y - y).abs() < reach
                && o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0
        });
        let target = Some(ContactRef::Point(x, y));
        contacts.list.push(Contact {
            kind: ContactKind::Ship,
            east: s.east,
            north: s.north,
            alt: 0.0,
            heading: 0,
            friendly,
            identity: None,
            target,
            threat: None,
            seen: true,
            own: false,
            jammer: false,
            speed: 0.0,
        });
    }
    let heading_bam = to_bam(a.euler().0);
    // The radars heard lately (forgotten after a while, and when the mission clock restarts).
    let now = sim.mission_tick();
    let mut heard = std::mem::take(&mut emitters.heard);
    heard.retain(|_, t| *t <= now && now - *t < crate::rwr::HEARD_SECONDS);
    emitters.list = sim
        .emitters()
        .iter()
        .map(|e| {
            let name = match e.source {
                stealth_sim::EmitterSource::Site(_) => sim.threat_name(e.radar_type).to_string(),
                stealth_sim::EmitterSource::Aircraft(i) => sim.aircraft_name(sim.flights()[i].spec),
                stealth_sim::EmitterSource::Gun(i) => {
                    sim.units().get(i).map_or("ZSU-23-4", |u| u.kind.name()).to_string()
                }
            };
            if e.signal >= crate::rwr::HEARD_SIGNAL {
                heard.insert(e.source, now);
            }
            let mut v = crate::rwr::view(e, &name, heading_bam);
            v.heard = heard.contains_key(&e.source);
            v.receiving =
                heard.get(&e.source).is_some_and(|&t| now - t < crate::rwr::RECEIVING_SECONDS);
            v
        })
        .collect();
    emitters.heard = heard;
    emitters.pulse = sim.radar_arc().filter(|a| a.frames_left > 0).map(|a| {
        let source = if a.source >= 0 {
            stealth_sim::EmitterSource::Site(a.source as usize)
        } else {
            stealth_sim::EmitterSource::Aircraft((-1 - a.source) as usize)
        };
        // The sweeps colour the arc yellow (sites) or white (aircraft) when the signature and
        // the signal pass 100.
        (source, a.frames_left, matches!(a.colour, 15 | 17))
    });
    let done = [o.primary_done, o.secondary_done];
    for (k, t) in sim.target_slots().iter().enumerate() {
        if done[k] || !matches!(t.mission_type, 1..=3 | 9) {
            continue;
        }
        if let Some((i, ob)) =
            usize::try_from(t.object).ok().and_then(|i| Some((i, objects.get(i)?)))
            && ob.flags & oflags::DESTROYED == 0
            && (ob.x, ob.y) != (0, 0)
        {
            let (east, north) = map_wu(ob.x, ob.y);
            contacts.list.push(Contact {
                kind: ContactKind::Target,
                east,
                north,
                alt: 0.0,
                heading: 0,
                friendly: false,
                identity: None,
                target: Some(ContactRef::Object(i)),
                threat: None,
                seen: true,
                own: false,
                jammer: false,
                speed: 0.0,
            });
        }
    }
    // IFF: what the displays show the aircraft as (`crate::iff`).
    let (own_east, own_north, _) = bevy_to_wu(pos.0);
    let side = sim.air_picture().map(|p| p.hostile.as_slice());
    iff.apply(&mut contacts, own_east, own_north, a.euler().0, side);
    let locks = sim.targeting();
    let air = locks.air.map(ContactRef::Unit).or(locks.pilot.map(ContactRef::Pilot));
    contacts.locked = air.or(locks.ground.map(|g| {
        // A ship tile object locked by its point: the lock box goes on its symbol.
        let o = objects.get(g).copied().unwrap_or_default();
        let near = |k: &Contact| matches!(k.target, Some(ContactRef::Point(x, y)) if (x - o.x).abs() <= 1 && (y - o.y).abs() <= 1);
        contacts.list.iter().find(|k| near(k)).and_then(|k| k.target).unwrap_or(ContactRef::Object(g))
    }));
    contacts.ground_lock = locks.ground.and_then(|g| objects.get(g)).map(|o| map_wu(o.x, o.y));

    // Tracking camera data and HUD cues.
    let t = sim.targeting();
    let player_view = sim.player();
    let (h, _, _) = a.euler();
    let heading = to_bam(h) as i32;
    let mut info = TrackCam { live: cam.live, ..default() };
    let mut new_cues = HudCues::default();
    let cockpit = view.view == View::Cockpit;
    // The Sidearm's seeker in its visual mode: its circle on the HUD.
    new_cues.sidearm_seeker = sim
        .sidearm_seeker()
        .filter(|_| cockpit)
        .map(|[e, n, u]| a.orientation.inverse() * Vec3::new(e as f32, u as f32, -n as f32));
    // The last kill, marked where it was.
    new_cues.kill = combat.kill_mark.filter(|_| cockpit).and_then(|m| {
        let (e, n, alt) = m.at;
        let dir = direction_cockpit(&a, pos, eye, e, n, alt)?;
        let age = (wall - m.since.unwrap_or(wall)) as f32;
        Some(crate::hud::KillCue { dir, air: m.air, age })
    });
    let spec = groups.get(cur).map_or(0, |&(w, _)| {
        data.weapons[(w.max(0) as usize).min(data.weapons.len() - 1)].spec as i32
    });
    if let Some(g) = t.ground.filter(|&g| g < objects.len()) {
        let ob = objects[g];
        let place = sim.place_name(g);
        let kind = combat.names.get((ob.shape & 0x7F) as usize).cloned().unwrap_or_default();
        // A point designated with the targeting pod away from any object.
        info.name = if g == 0 && ob.shape == 0 {
            ["GROUND POINT".to_string(), String::new()]
        } else if place.eq_ignore_ascii_case(&kind) || place.is_empty() {
            [kind, String::new()]
        } else {
            [place, kind]
        };
        // With the classic avionics the mission's own targets (the ones the TAC shows by their
        // symbol) say which they are.
        info.mission_target = sim
            .target_slots()
            .iter()
            .position(|s| g > 2 && s.object == g as i32 && matches!(s.mission_type, 1..=3 | 9))
            .filter(|_| !mfd.modern)
            .map(|k| if k == 0 { MissionTarget::Primary } else { MissionTarget::Secondary });
        // (The scratch object 0, a tile's or a designated point, says nothing.)
        info.destroyed = g > 0 && ob.flags & oflags::DESTROYED != 0;
        info.range_km = Some(t.range as f32 * 32.0 * WU as f32 / 1000.0);
        info.bearing = Some(((t.bearing as u16) as u32 * 360 / 65536) as i32);
        info.zoom = camera_zoom(t.range) + 1;
        let (east, north) = map_wu(ob.x, ob.y);
        if is_cockpit_view(view.view) {
            new_cues.helmet_lock =
                direction_cockpit(&a, pos, eye, east, north, 0.0).map(|d| (d, false));
        }
        if cockpit && hud.mode == HudMode::Gnd && t.box_size > 0 {
            new_cues.target_dir = direction_cockpit(&a, pos, eye, east, north, 0.0);
            new_cues.target_box =
                on_hud(project_cockpit(&a, pos, eye, east, north, 0.0)).map(|(x, y)| TargetBox {
                    x,
                    y,
                    size: t.box_size,
                    colour: t.box_colour,
                    oval: t.lock_valid,
                    red: t.in_range,
                });
        }
        if cockpit && hud.mode == HudMode::Gnd && spec == 28 {
            // Flight-path guide: 128 map units beyond the target along the heading, own altitude.
            let hr = bam(heading as f32);
            let (qx, qy) =
                (ob.x as f64 + hr.sin() as f64 * 128.0, ob.y as f64 - hr.cos() as f64 * 128.0);
            new_cues.diamond_dir = direction_cockpit(
                &a,
                pos,
                eye,
                qx * 32.0,
                (0x8000 as f64 - qy) * 32.0,
                player_view.view_z as f64,
            );
            new_cues.diamond = on_hud(project_cockpit(
                &a,
                pos,
                eye,
                qx * 32.0,
                (0x8000 as f64 - qy) * 32.0,
                player_view.view_z as f64,
            ));
        }
    } else if let Some((name, (east, north, alt))) = t
        .air
        .and_then(|i| sim.flights().get(i).map(|u| (i, *u)))
        .map(|(i, u)| {
            let ty =
                &sim.aircraft_types[(u.spec.max(0) as usize).min(sim.aircraft_types.len() - 1)];
            let at = unit_position(combat.prev_flights.get(i), &u, combat.alpha);
            ([ty.name.clone(), ty.nato.clone()], at)
        })
        .or_else(|| {
            let (at, _, name) = remote_motion(combat, t.pilot?)?;
            Some(([name.to_string(), "FRIENDLY".to_string()], at))
        })
    {
        info.name = name;
        let (pe, pn, _) = bevy_to_wu(pos.0);
        let range_mu = ((east - pe).hypot(north - pn) / 32.0) as i32;
        info.range_km = Some(range_mu as f32 * 32.0 * WU as f32 / 1000.0);
        let brg = to_bam(((east - pe) as f32).atan2((north - pn) as f32)) as i32;
        info.bearing = Some(((brg as u16) as u32 * 360 / 65536) as i32);
        info.zoom = camera_zoom(range_mu) + 1;
        if is_cockpit_view(view.view) {
            new_cues.helmet_lock =
                direction_cockpit(&a, pos, eye, east, north, alt).map(|d| (d, true));
        }
        if cockpit && hud.mode == HudMode::Air {
            new_cues.target_dir = direction_cockpit(&a, pos, eye, east, north, alt);
            new_cues.target_box =
                on_hud(project_cockpit(&a, pos, eye, east, north, alt)).map(|(x, y)| TargetBox {
                    x,
                    y,
                    size: 9,
                    colour: t.box_colour,
                    oval: t.lock_valid,
                    red: t.in_range,
                });
        }
    }
    if cockpit {
        if hud.mode == HudMode::Gnd
            && !sim.gun_selected()
            && let Some(cue) = bomb_cue(
                &a,
                pos,
                eye,
                spec,
                sim.opts.fix_classic_bugs,
                hud.ccrp,
                sim.ccrp_aim().map(|aim| (aim, sim.ripple_stick_ft() / 2.0)),
                &mut new_cues,
            )
        {
            new_cues.bomb = Some(cue);
        }
        if hud.mode == HudMode::Gnd {
            new_cues.shrike = spec == stealth_sim::SHRIKE_SPEC && !sim.gun_selected();
            new_cues.sfw = sim.sfw_solution();
        }
        new_cues.ranging_bar = t.ranging_bar;
        new_cues.recon = t.photo.map(|p| {
            let km = |mu: i32| mu as f32 * 32.0 * WU as f32 / 1000.0;
            crate::hud::ReconCue {
                range_km: km(p.range),
                max_km: (p.aim < p.limit).then(|| km(p.limit - p.aim)),
                in_view: p.range + p.aim < p.limit,
                needs: p.needs,
            }
        });
        new_cues.lock = t.lock_valid;
        new_cues.in_range = t.in_range;
        new_cues.launch_zone = combat.launch_zone.1.filter(|_| hud.mode != HudMode::Nav).map(|z| {
            let air = hud.mode == HudMode::Air;
            // The range now (the zone is a few frames old), as the HUD shows it; to the pod's
            // ground point when the zone is against it.
            let spi_km = z.range as f32 * 32.0 * WU as f32 / 1000.0;
            let km = info.range_km.filter(|_| z.at_lock).unwrap_or(spi_km);
            let range_km = zone.range(km, fresh, dt);
            let zone = zone.shown;
            crate::hud::LaunchZoneCue {
                range_km,
                zone_km: zone.map(|z| (z.0, z.1)),
                no_escape_km: zone.and_then(|z| z.2),
                // An air-to-air missile homes on the target fired outside the oval too, a
                // Hellfire on the pod's spot.
                shoot: zone.is_some_and(|z| (z.0..=z.1).contains(&range_km))
                    && (air || (t.lock_valid && z.at_lock) || spec == stealth_sim::HELLFIRE_SPEC),
                too_close: zone.is_some_and(|z| range_km < z.0),
                at_lock: z.at_lock,
            }
        });
    }
    // The gun pipper: on the HUD with the gun selected; a turret gun's also on the helmet
    // display, in every cockpit view, as a fixed gun's with a full helmet display (the OH-58D's
    // gun pods) while it is selected.
    let turret = settings.aircraft.spec().turret;
    let helmet_gun = turret || (settings.aircraft.spec().hmd.full() && sim.gun_selected());
    let hud_gun = cockpit && sim.gun_selected();
    if hud_gun || (helmet_gun && is_cockpit_view(view.view)) {
        // The locked aircraft (position and velocity over the last sim frame) or ground
        // object, else a target 1000 m ahead flying along with the aircraft.
        let pilot = t.pilot.and_then(|k| remote_motion(combat, k));
        let air = t.air.is_some_and(|i| i < sim.flights().len()) || pilot.is_some();
        let target = if let Some(((e, n, alt), v, _)) = pilot {
            Some((wu_to_bevy(e, n, alt), v))
        } else if let Some(i) = t.air.filter(|&i| i < sim.flights().len()) {
            let u = sim.flights()[i];
            let (e, n, alt) = unit_position(combat.prev_flights.get(i), &u, combat.alpha);
            let v = combat.prev_flights.get(i).map_or(DVec3::ZERO, |p| {
                let (e0, n0, alt0) = unit_position(None, p, 0.0);
                let (e1, n1, alt1) = unit_position(None, &u, 0.0);
                (wu_to_bevy(e1, n1, alt1) - wu_to_bevy(e0, n0, alt0)) * FS as f64
            });
            Some((wu_to_bevy(e, n, alt), v))
        } else {
            t.ground.and_then(|g| objects.get(g)).map(|ob| {
                let (e, n) = map_wu(ob.x, ob.y);
                (wu_to_bevy(e, n, 0.0), DVec3::ZERO)
            })
        };
        let ground = crate::avionics::Terrain {
            y: if a.over_deck { wu_to_bevy(0.0, 0.0, a.ground_altitude as f64).y } else { 0.0 },
            hills: theater.as_ref().map(|t| t.hills.clone()).unwrap_or_default(),
        };
        // The turret along the sight the gun is slaved to (as `Sim::turret_aim`).
        let sight = if gun_on_pod { mfd.av.tgp.los } else { mfd.av.helmet.or(mfd.av.tgp.los) };
        let barrel = sight.filter(|_| settings.aircraft.spec().turret);
        let barrel = barrel.map(|d| {
            a.orientation * turret_dir(a.orientation.inverse() * d, settings.aircraft.humvee())
        });
        let cue = gun_cue(&a, pos, eye, target, air, &ground, barrel);
        if hud_gun {
            new_cues.gun = Some(cue);
        }
        if helmet_gun {
            new_cues.turret_gun = Some(cue);
        }
    }
    // The rocket reticle: on the HUD in the AG mode, on a full helmet display in every
    // cockpit view.
    let helmet_rockets = settings.aircraft.spec().hmd.full() && is_cockpit_view(view.view);
    if stealth_sim::rockets::rocket_spec(spec)
        && !sim.gun_selected()
        && ((cockpit && hud.mode == HudMode::Gnd) || helmet_rockets)
    {
        let ground = crate::avionics::Terrain {
            y: if a.over_deck { wu_to_bevy(0.0, 0.0, a.ground_altitude as f64).y } else { 0.0 },
            hills: theater.as_ref().map(|t| t.hills.clone()).unwrap_or_default(),
        };
        new_cues.rocket = rocket_cue(stealth_sim::rockets::spec_motor(spec), &a, pos, eye, &ground);
    }
    if settings.aircraft.apache() || settings.aircraft.humvee() {
        // The chin gun (the HMMWV's turret) along the sight it is slaved to (as
        // `Sim::turret_aim`), the TADS along the pod's line of sight.
        let humvee = settings.aircraft.humvee();
        let body = |d: Vec3| a.orientation.inverse() * d;
        let sight = if gun_on_pod { mfd.av.tgp.los } else { mfd.av.helmet.or(mfd.av.tgp.los) };
        new_cues.chin_gun = sight.map(|d| crate::avionics::pod_angles(turret_dir(body(d), humvee)));
        new_cues.tads_azimuth = mfd.av.tgp.los.map(|d| crate::avionics::pod_angles(body(d)).0);
    }
    *cam = info;
    if let Some(g) = sim.side_guns() {
        new_cues.side_guns = Some(crate::hud::SideGunCue {
            gun: g.gun,
            rounds: g.rounds,
            in_gimbal: !g.out_of_gimbal,
            tof: (g.tof > 0).then(|| g.tof as f32 / 10.0),
            range: g.range as f32,
            ready: g.reload[g.gun as usize] == 0,
        });
    }
    if settings.aircraft.airlifter() {
        let run = campaign.as_ref().and_then(|c| {
            let st = c.state();
            let r = st.flown_cargo(c.me)?;
            let to = st.site(r.to).map(|s| s.name.clone());
            let lines = r.load.iter().map(|&(m, n)| format!("{n} {}", m.name().tr())).collect();
            Some((lines, to))
        });
        new_cues.drop = Some(drop_cue(&a, pos, eye, sim, &mut drops, wall, run));
    }
    *cues = new_cues;
}

/// Test aid: `--launch-missile kind,secs[,km]` (iskander, kh101, fp7, flamingo, tomahawk): that
/// long into the flight a strike missile leaves the ground `km` (3) ahead of the aircraft, for
/// a point 80 km on along its heading: a Kh-101 straight off the ground, a Tomahawk straight
/// up as out of a ship's launch cell, the others from their launcher standing there across the
/// aircraft's way (it raises its erector first).
fn test_launch_missile(combat: &mut Combat, now: f32) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use stealth_sim::strike_missiles::MissileKind;
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.load(Ordering::Relaxed) {
        return;
    }
    let Some(arg) = std::env::args().skip_while(|a| a != "--launch-missile").nth(1) else {
        DONE.store(true, Ordering::Relaxed);
        return;
    };
    let mut it = arg.split(',');
    let kind = match it.next().unwrap_or("") {
        "iskander" => MissileKind::Iskander,
        "kh101" => MissileKind::Kh101,
        "fp7" => MissileKind::Fp7,
        "tomahawk" => MissileKind::Tomahawk,
        _ => MissileKind::Flamingo,
    };
    let secs: f32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let km: f64 = it.next().and_then(|s| s.parse().ok()).unwrap_or(3.0);
    if now < secs {
        return;
    }
    DONE.store(true, Ordering::Relaxed);
    let p = combat.sim.player();
    let h = (p.heading as u16) as f64 * std::f64::consts::TAU / 65536.0;
    let mu = |m: f64| m / stealth_sim::aaa::M_PER_MAP;
    let at = |m: f64| (p.mx + (h.sin() * mu(m)) as i32, p.my - (h.cos() * mu(m)) as i32);
    let (from, aim) = (at(km * 1000.0), at(km * 1000.0 + 80_000.0));
    let launcher = match kind {
        MissileKind::Iskander => Some(stealth_sim::aaa::GroundKind::IskanderTel),
        MissileKind::Fp7 => Some(stealth_sim::aaa::GroundKind::Fp7Launcher),
        MissileKind::Flamingo => Some(stealth_sim::aaa::GroundKind::FlamingoLauncher),
        MissileKind::Kh101 | MissileKind::Tomahawk => None,
    };
    let Some(l) = launcher else {
        if kind == MissileKind::Tomahawk {
            combat.sim.launch_strike_missile_up(kind, from, aim, 0x7F00_0000);
        } else {
            combat.sim.launch_strike_missile(kind, from, None, aim, None, 0x7F00_0000);
        }
        return;
    };
    let unit = combat.sim.spawn_launcher(l, from, from, kind.blue(), true);
    // Side on to the aircraft, its rail (a cruise missile's) pointing to its right.
    if let Some(f) = combat.sim.units_mut()[unit].fine.as_mut() {
        f.heading = (h + std::f64::consts::FRAC_PI_2) as f32;
    }
    combat.sim.fire_launcher(
        unit,
        kind,
        &[(aim, None), (aim, None)][..kind_count(kind)],
        0x7F00_0000,
    );
}

/// The missiles a test launcher of `kind` fires.
fn kind_count(kind: stealth_sim::strike_missiles::MissileKind) -> usize {
    if kind == stealth_sim::strike_missiles::MissileKind::Flamingo { 1 } else { 2 }
}

/// Watches the C-5's pallets go: how many it had, when the last one went.
#[derive(Default)]
struct DropWatch {
    pallets: u32,
    released: Option<f64>,
}

/// The airdrop's drop zone: what a pallet released within this of it (map units) supplies
/// (`stealth_sim` missiles.rs, the supply drop's rule).
const DROP_RADIUS_MU: f64 = 256.0;

/// The C-5's cargo and airdrop (`crate::hud::DropCue`): the ramp and the pallets from the
/// simulation, and on an airdrop the drop zone (the first airdrop objective still open) with
/// the release solution of a pallet (a supply pod under its chute, `stealth_sim::ballistics`
/// as the simulation drops it): where one released now lands, the time to the release point
/// and whether it lands in the zone.
fn drop_cue(
    a: &Aircraft,
    pos: &WorldPos,
    eye: Vec3,
    sim: &stealth_sim::Sim,
    watch: &mut DropWatch,
    now: f64,
    run: Option<(Vec<String>, Option<String>)>,
) -> crate::hud::DropCue {
    use stealth_sim::ballistics;
    let (ramp, lowering) = sim.ramp();
    let pallets: u32 = sim
        .bays()
        .0
        .iter()
        .filter(|b| b.0 == stealth_sim::SPECIAL_EQUIPMENT)
        .map(|b| b.1.max(0) as u32)
        .sum();
    if pallets < watch.pallets {
        watch.released = Some(now);
    }
    watch.pallets = pallets;
    let (manifest, destination) = run.unwrap_or_default();
    let mut cue = crate::hud::DropCue {
        ramp,
        lowering,
        pallets,
        capacity: stealth_mission::airlift::PALLET_COUNT as u32,
        since_release: watch.released.map(|t| (now - t) as f32).filter(|&s| s >= 0.0),
        manifest,
        destination,
        ..Default::default()
    };
    let o = sim.objectives();
    let open = |k: usize| if k == 0 { !o.primary_done } else { !o.secondary_done };
    let Some(zone) = sim
        .target_slots()
        .iter()
        .enumerate()
        .find(|&(k, t)| t.mission_type == 3 && open(k))
        .and_then(|(_, t)| sim.objects().get(t.object.max(0) as usize).copied())
    else {
        return cue;
    };
    let (te, tn) = map_wu(zone.x, zone.y);
    let (east, north, _) = bevy_to_wu(pos.0);
    cue.zone_dir = direction_cockpit(a, pos, eye, te, tn, 0.0);
    cue.zone_km = Some(((te - east).hypot(tn - north) * WU / 1000.0) as f32);
    let Some(k) = ballistics::drag(38, sim.opts.fix_classic_bugs) else { return cue };
    let heading = to_bam(a.euler().0) as i32;
    let v = ballistics::release_velocity(heading, a.velocity as i32, a.climb_rate as i32);
    let Some((d, fall)) =
        ballistics::impact(v, k, a.altitude as f64 - ballistics::RELEASE_DROP, 1.0 / FS as f64)
    else {
        return cue;
    };
    // The offset is east and south.
    let (ie, inn) = (east + d[0], north - d[1]);
    cue.impact_dir = direction_cockpit(a, pos, eye, ie, inn, 0.0);
    cue.fall_secs = fall as f32;
    let vh = v[0].hypot(v[1]);
    if vh > 1.0 {
        // Along the track (east, north) and across it (right).
        let (te_rel, tn_rel) = (te - ie, tn - inn);
        let (ux, uy) = (v[0] / vh, -v[1] / vh);
        let along = te_rel * ux + tn_rel * uy;
        let across = te_rel * uy - tn_rel * ux;
        cue.release_secs = Some((along / vh) as f32);
        cue.cross_m = Some((-across * WU) as f32);
    }
    cue.in_zone = (te - ie).hypot(tn - inn) < DROP_RADIUS_MU * 32.0;
    cue
}

/// Gun pipper: the direction in which the target (position, velocity; Bevy frame) has to be
/// for the rounds fired now to hit it. A round leaves along the nose at the muzzle speed plus
/// the aircraft's speed and falls (`stealth_sim` gun), so with the target at range R the
/// pipper is D(t) = (u - v) t + g t^2 / 2 with |D(t)| = R.
///
/// Unless an aircraft is locked (`air`), when the rounds reach the ground
/// within `GROUND_RANGE` the pipper is where they hit it, with the range to that point.
/// A turret's barrel (aircraft frame) pointed as near `d` as it turns
/// (`stealth_sim::TURRET_*`).
fn turret_dir(d: Vec3, humvee: bool) -> Vec3 {
    let bam = |b: i32| b as f32 * std::f32::consts::TAU / 65536.0;
    let (az, el) = crate::avionics::pod_angles(d);
    let (az_max, depression, elevation) = stealth_sim::turret_limits(humvee);
    let az = az.clamp(-bam(az_max), bam(az_max));
    let el = el.clamp(-bam(depression), bam(elevation));
    crate::avionics::pod_dir(az, el)
}

/// `barrel`: a turret's (world direction), else the cannon fires along the nose.
fn gun_cue(
    a: &Aircraft,
    pos: &WorldPos,
    eye: Vec3,
    target: Option<(DVec3, DVec3)>,
    air: bool,
    ground: &crate::avionics::Terrain,
    barrel: Option<Vec3>,
) -> crate::hud::GunCue {
    const DEFAULT_RANGE: f64 = 1000.0;
    /// Range the rounds are effective to (m).
    const GUN_RANGE: f64 = 2000.0;
    /// Farthest ground impact the pipper shows (m).
    const GROUND_RANGE: f64 = 4000.0;
    let from = pos.0 + (a.orientation * eye).as_dvec3();
    let nose = (a.orientation * Vec3::NEG_Z).as_dvec3();
    let speed = a.knots() as f64 * 0.514_444;
    let u = match barrel {
        Some(b) => b.as_dvec3() * stealth_sim::GUN_MUZZLE_SPEED + nose * speed,
        None => nose * (stealth_sim::GUN_MUZZLE_SPEED + speed),
    };
    let g = DVec3::new(0.0, -stealth_sim::GUN_GRAVITY, 0.0);
    let cue = |d: DVec3, range: f64, range_m: Option<f32>, in_range: bool| {
        let dir = d.normalize_or_zero();
        let (e, n, alt) = bevy_to_wu(from + dir * range);
        crate::hud::GunCue {
            dir: a.orientation.inverse() * dir.as_vec3(),
            screen: project_cockpit(a, pos, eye, e, n, alt),
            range_m,
            in_range,
        }
    };
    if !air && let Some(d) = ground_impact(from, u, ground).filter(|d| d.length() <= GROUND_RANGE) {
        let range = d.length();
        return cue(d, range, Some(range as f32), target.is_some() && range < GUN_RANGE);
    }
    let (range, v) = match target {
        Some((p, v)) => ((p - from).length(), v),
        None => (DEFAULT_RANGE, a.path_dir().as_dvec3() * speed),
    };
    let rel = u - v;
    let mut t = range / rel.length().max(1.0);
    let mut d = rel * t + g * (0.5 * t * t);
    for _ in 0..4 {
        t *= range / d.length().max(1e-6);
        d = rel * t + g * (0.5 * t * t);
    }
    cue(d, range, target.map(|_| range as f32), target.is_some() && range < GUN_RANGE)
}

/// The CCIP rocket reticle: where a rocket with `motor` fired now along the nose lands (as the
/// simulation flies it, `stealth_sim::rockets`), seen from the eye.
fn rocket_cue(
    motor: &stealth_sim::rockets::Motor,
    a: &Aircraft,
    pos: &WorldPos,
    eye: Vec3,
    ground: &crate::avionics::Terrain,
) -> Option<crate::hud::RocketCue> {
    use stealth_sim::rockets;
    // Bevy (x east, y up, -z north) to east, north, up and back.
    let enu = |p: DVec3| [p.x, -p.z, p.y];
    let speed = a.knots() as f64 * 0.514_444;
    let nose = (a.orientation * Vec3::NEG_Z).as_dvec3();
    let v = a.path_dir().as_dvec3() * speed + nose * motor.launch;
    let from = pos.0;
    let (hit, tof) = rockets::impact(motor, enu(from), enu(v), |e, n| ground.at(e, -n))?;
    let at = DVec3::new(hit[0], hit[2], -hit[1]);
    let eye_at = pos.0 + (a.orientation * eye).as_dvec3();
    let dir = (at - eye_at).normalize_or_zero();
    let (e, n, alt) = bevy_to_wu(at);
    let range = (at - eye_at).length();
    Some(crate::hud::RocketCue {
        dir: a.orientation.inverse() * dir.as_vec3(),
        screen: project_cockpit(a, pos, eye, e, n, alt),
        range_m: range as f32,
        tof: tof as f32,
        in_range: range <= motor.reach,
    })
}

/// Bombsight for an unguided bomb (`stealth_sim::ballistics`, as the simulation releases it):
/// CCIP puts the pipper (`cues.ccip_dir`, `cues.ccip`) where a bomb released now lands; CCRP
/// gives the time to the release point on the `aim` point (map units: the targeting pod's
/// ground point or the lock), a ripple's first bomb going the half stick (ft) short of it, and
/// steers at it.
#[allow(clippy::too_many_arguments)]
fn bomb_cue(
    a: &Aircraft,
    pos: &WorldPos,
    eye: Vec3,
    spec: i32,
    fix_classic_bugs: bool,
    ccrp: bool,
    aim: Option<((f64, f64), f64)>,
    cues: &mut HudCues,
) -> Option<crate::hud::BombCue> {
    use stealth_sim::ballistics;
    let k = ballistics::drag(spec, fix_classic_bugs)?;
    let heading = to_bam(a.euler().0) as i32;
    let v = ballistics::release_velocity(heading, a.velocity as i32, a.climb_rate as i32);
    let (d, fall) =
        ballistics::impact(v, k, a.altitude as f64 - ballistics::RELEASE_DROP, 1.0 / FS as f64)?;
    let (east, north, _) = bevy_to_wu(pos.0);
    // The offset is east and south.
    let (ie, inn) = (east + d[0], north - d[1]);
    let mut cue =
        crate::hud::BombCue { ccrp, fall_secs: fall as f32, range_m: None, release_secs: None };
    if ccrp {
        let vh = v[0].hypot(v[1]);
        if let Some(((x, y), half_stick)) = aim.filter(|_| vh > 1.0) {
            let (te, tn) = (x * 32.0, (0x8000 as f64 - y) * 32.0);
            let along = ((te - ie) * v[0] - (tn - inn) * v[1]) / vh - half_stick;
            cue.release_secs = Some((along / vh) as f32);
            // The designator box and the steering line on the aim point (the SPI).
            cues.target_dir = direction_cockpit(a, pos, eye, te, tn, 0.0);
            cue.range_m =
                Some(((te - east).hypot(tn - north).hypot(a.altitude as f64) * WU) as f32);
        }
    } else {
        cues.ccip_dir = direction_cockpit(a, pos, eye, ie, inn, 0.0);
        cues.ccip =
            Some(on_hud(project_cockpit(a, pos, eye, ie, inn, 0.0)).unwrap_or((0xA0, 0x5A)));
        cue.range_m = Some(((ie - east).hypot(inn - north).hypot(a.altitude as f64) * WU) as f32);
    }
    Some(cue)
}

/// Where rounds fired from `from` with velocity `u` hit the ground, relative to `from` (None
/// from below it): where they cross the height of the ground under the last guess, a few times
/// over (the hills are gentle).
fn ground_impact(from: DVec3, u: DVec3, ground: &crate::avionics::Terrain) -> Option<DVec3> {
    let g = stealth_sim::GUN_GRAVITY;
    let mut y = ground.at(from.x, from.z);
    let mut hit = None;
    for _ in 0..if ground.hills.is_flat() { 1 } else { 4 } {
        let h = from.y - y;
        if h <= 0.0 {
            return hit;
        }
        let t = (u.y + (u.y * u.y + 2.0 * g * h).sqrt()) / g;
        let d = u * t + DVec3::new(0.0, -0.5 * g * t * t, 0.0);
        y = ground.at(from.x + d.x, from.z + d.z);
        hit = Some(d);
    }
    hit
}

/// Real seconds from the mission's end to its MISSION OVER page (the end seen first).
const OVER_DELAY: f32 = 1.5;

/// Test aid: `--end-choice continue|rearm|end` takes that choice at once when the mission is
/// over (`--shot-debrief` ends it); None puts up the MISSION OVER page.
pub fn test_end_choice() -> Option<crate::flight_menu::OverChoice> {
    use crate::flight_menu::OverChoice;
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--shot-debrief") {
        return Some(OverChoice::End);
    }
    let choice = args.iter().position(|a| a == "--end-choice").and_then(|i| args.get(i + 1))?;
    Some(match choice.as_str() {
        "continue" => OverChoice::Continue,
        "rearm" => OverChoice::Rearm,
        _ => OverChoice::End,
    })
}

/// The aircraft came through the mission's end intact: landed (as the simulation or only the
/// flight model has it), not ejected.
fn intact(end: Option<MissionEnd>, a: &Aircraft) -> bool {
    match end {
        Some(e) if e.outcome == 0 => e.landing_type == 3,
        Some(e) if e.outcome == 7 => a.ended == Some(FlightEnd::Landed),
        _ => false,
    }
}

/// A single mission's end: after `OVER_DELAY` the in-flight menu's MISSION OVER page (CONTINUE,
/// REARM, END MISSION), carried out here; END MISSION (there or on the main page) goes to the
/// debrief.
#[allow(clippy::too_many_arguments)]
fn end_overlay(
    mut commands: Commands,
    combat: Option<ResMut<Combat>>,
    real: Res<Time<Real>>,
    mut since: Local<f32>,
    mut next: ResMut<NextState<AppState>>,
    mission: Option<Res<ActiveMission>>,
    mut menu: ResMut<crate::flight_menu::FlightMenu>,
    constants: Res<FlightConstants>,
    mut player: Query<&mut Aircraft, With<Player>>,
    mut msgs: ResMut<HudMessages>,
    crash: Res<crate::own_crash::OwnCrash>,
) {
    use crate::flight_menu::{MissionOver, OverChoice};
    let Some(mut c) = combat else { return };
    if c.sim.campaign().is_some() {
        return;
    }
    let Some(end) = c.end.clone() else {
        *since = 0.0;
        return;
    };
    if *since == 0.0 {
        info!("mission end: {} / {}", end.title, end.lines.join(" / "));
        if c.log {
            println!("mission end: {} / {}", end.title, end.lines.join(" / "));
        }
    }
    *since += real.delta_secs().max(1e-6);
    let Ok(mut a) = player.single_mut() else { return };
    let intact = intact(c.sim.mission_end(), &a);
    let choice = if menu.exiting {
        Some(OverChoice::End)
    } else if let Some(choice) = menu.over_choice.take() {
        Some(choice)
    } else if *since > OVER_DELAY && !crash.watching() && menu.over.is_none() {
        match test_end_choice() {
            Some(choice) => Some(choice),
            None => {
                let (title, lines) = (end.title.clone(), end.lines.clone());
                menu.over = Some(MissionOver { title, lines, intact });
                None
            }
        }
    } else {
        None
    };
    let Some(choice) = choice else { return };
    let c = &mut *c;
    match choice {
        OverChoice::End => {
            commands.insert_resource(crate::debrief::Debrief {
                title: end.title,
                report: c.sim.mission_report(),
                damage: Some(c.sim.world_damage()),
                mission: mission.as_ref().map(|m| m.0.clone()),
                career: Vec::new(),
                record: c.record.clone(),
            });
            next.set(AppState::Debrief);
            return;
        }
        OverChoice::Rearm if intact => {
            c.sim.carry_on(false);
            let stores = c.data.stores_init.map(|v| v as i32);
            let (stations, select) = &c.start_loadout;
            c.sim.rearm_landed(stations, *select, stores, c.data.gun_ammo_init as i32);
            a.refuel(constants.fuel);
            a.damage = FlightDamage::default();
            a.fly_on();
            msgs.show(text!("hud-rearmed"));
        }
        OverChoice::Continue | OverChoice::Rearm if intact => {
            c.sim.carry_on(false);
            a.fly_on();
        }
        OverChoice::Continue | OverChoice::Rearm => {
            c.sim.carry_on(true);
            c.observing = true;
            msgs.show(text!("hud-observing"));
        }
    }
    info!("mission over: {choice:?} (aircraft intact: {intact})");
    c.end = None;
    c.flight_end_timer = 0.0;
    *since = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pod designates the map unit its point is in, whose middle the weapons aim at: a
    /// point near a map unit's south-east corner stays in it (rounding took the next one).
    #[test]
    fn the_pod_designates_the_map_unit_its_point_is_in() {
        // Map unit (100, 200): east 3200..3232 wu, north (0x8000 - 201) * 32 .. that + 32.
        let (east, north) = (100.0 * 32.0 + 30.0, (0x8000 - 201) as f64 * 32.0 + 2.0);
        assert_eq!(map_cell(east, north), (100, 200));
        let p = crate::world::wu_to_bevy(east, north, 0.0);
        let aim = sight_aim(Vec3::NEG_Y, Some(p));
        assert_eq!(aim.ground, Some((100, 200)));
    }

    /// Clicking TIME (or pressing Shift-Z) goes ACCEL, x2, x3, then back to normal time.
    #[test]
    fn the_time_button_loops_through_the_levels() {
        let mut accel = TimeAccel { base: 1.0, level: 0 };
        let mut seen = Vec::new();
        for _ in 0..=ACCEL_LEVELS {
            accel.level = accel.next_level();
            seen.push(accel.level);
        }
        assert_eq!(seen, [1, 2, 3, 0]);
        assert!(!accel.on());
    }

    #[test]
    fn steady_values_hold_back_sudden_jumps() {
        let jump = |a: f32| (a * ZONE_JUMP.0).max(ZONE_JUMP.1);
        let mut s = Steady::default();
        s.reset(Some(10.0));
        // Small steps go through.
        s.update(Some(10.8), jump, 4);
        assert_eq!(s.value, Some(10.8));
        // A jump, or the value going away, is held back, and alternating ones never count.
        for v in [Some(60.0), Some(10.9), None, Some(60.0), Some(61.0), Some(11.0)] {
            s.update(v, jump, 4);
            assert!(s.value.is_some_and(|v| v < 12.0), "{v:?}: {:?}", s.value);
        }
        // Until enough in a row agree.
        for k in 0..4 {
            assert!(s.value.is_some_and(|v| v < 12.0), "{k}");
            s.update(Some(60.0 + k as f32), jump, 4);
        }
        assert_eq!(s.value, Some(63.0));
        for _ in 0..4 {
            s.update(None, jump, 4);
        }
        assert_eq!(s.value, None);
    }

    #[test]
    fn zone_display_eases_and_starts_afresh() {
        let mut z = ZoneDisplay::default();
        z.found(Some((7.0, 60.0, Some(30.0))), true);
        z.ease(0.01);
        assert_eq!(z.shown, Some((7.0, 60.0, Some(30.0))));
        // The near end cut short once: drawn as before.
        z.found(Some((50.0, 60.0, None)), false);
        z.ease(1.0);
        assert_eq!(z.shown, Some((7.0, 60.0, Some(30.0))));
        // Another target: at once.
        z.found(Some((3.0, 20.0, None)), true);
        z.ease(0.01);
        assert_eq!(z.shown, Some((3.0, 20.0, None)));
    }

    fn level(knots: f32) -> (Aircraft, WorldPos) {
        let mut a = Aircraft::new_on_runway(5000.0);
        a.velocity = knots * 27.0;
        (a, WorldPos(DVec3::new(0.0, 1000.0, 0.0)))
    }

    /// Mils of a direction off the boresight: (right, up).
    fn mils(d: Vec3) -> (f32, f32) {
        ((d.x / -d.z).atan() * 1000.0, (d.y / -d.z).atan() * 1000.0)
    }

    #[test]
    fn pipper_drops_with_range() {
        let (a, pos) = level(400.0);
        let v = DVec3::new(0.0, 0.0, -400.0 * 0.514_444);
        let at = |m: f64| {
            gun_cue(
                &a,
                &pos,
                Vec3::ZERO,
                Some((pos.0 + DVec3::new(0.0, 0.0, -m), v)),
                true,
                &crate::avionics::Terrain::flat(0.0),
                None,
            )
        };
        let (near, far) = (mils(at(500.0).dir), mils(at(1500.0).dir));
        // A target flying along: the rounds' drop only (g t / 2 v at 1050 m/s).
        let want = |m: f32| 0.5 * 9.81 * (m / 1050.0) / 1050.0 * 1000.0;
        assert!(near.0.abs() < 0.01 && (near.1 + want(500.0)).abs() < 0.2, "{near:?}");
        assert!((far.1 + want(1500.0)).abs() < 0.3, "{far:?}");
        assert!(at(1500.0).in_range && !at(2500.0).in_range);
        assert_eq!(at(1500.0).range_m.map(|r| r.round()), Some(1500.0));
    }

    #[test]
    fn pipper_leads_a_crossing_target() {
        let (a, pos) = level(400.0);
        // 1000 m ahead crossing left to right at 200 m/s: the target has to be left of where
        // the rounds go, by its travel during their flight.
        let cue = gun_cue(
            &a,
            &pos,
            Vec3::ZERO,
            Some((pos.0 + DVec3::new(0.0, 0.0, -1000.0), DVec3::new(200.0, 0.0, 0.0))),
            true,
            &crate::avionics::Terrain::flat(0.0),
            None,
        );
        let (right, _) = mils(cue.dir);
        let t = 1000.0 / (1050.0 + 400.0 * 0.514_444);
        let want = -(200.0f32 * t / 1000.0).atan() * 1000.0;
        assert!((right - want).abs() < 3.0, "{right} mils, want {want}");
        // No target: a target 1000 m ahead flying along.
        // No target, the ground far below the rounds' reach: a target 1000 m ahead flying along.
        let free =
            gun_cue(&a, &pos, Vec3::ZERO, None, false, &crate::avionics::Terrain::flat(0.0), None);
        assert!(free.range_m.is_none() && !free.in_range);
        assert!(mils(free.dir).0.abs() < 0.01 && mils(free.dir).1 < 0.0);
    }

    #[test]
    fn pipper_on_the_ground_in_a_dive() {
        let (mut a, pos) = level(400.0);
        a.orientation = Quat::from_rotation_x(-30f32.to_radians());
        // 1000 m up in a 30 degree dive: the rounds hit the ground about 2000 m away, a little
        // short of the boresight.
        let cue =
            gun_cue(&a, &pos, Vec3::ZERO, None, false, &crate::avionics::Terrain::flat(0.0), None);
        let range = cue.range_m.expect("ground impact") as f64;
        assert!((1900.0..2000.0).contains(&range), "{range}");
        let hit = pos.0 + (a.orientation * cue.dir).as_dvec3() * range;
        assert!(hit.y.abs() < 0.5, "{hit}");
        assert!(mils(cue.dir).1 < 0.0 && !cue.in_range);
        // A ground target locked: SHOOT within the gun's range.
        let target = Some((hit, DVec3::ZERO));
        assert!(
            gun_cue(
                &a,
                &pos,
                Vec3::ZERO,
                target,
                false,
                &crate::avionics::Terrain::flat(0.0),
                None
            )
            .in_range
        );
        // The ground 600 m higher: the impact is that much nearer.
        assert!(
            gun_cue(
                &a,
                &pos,
                Vec3::ZERO,
                None,
                false,
                &crate::avionics::Terrain::flat(600.0),
                None
            )
            .range_m
            .unwrap()
                < 900.0
        );
    }
}

/// Where the step's events go besides the simulation's own bookkeeping.
struct Fx<'a, 'w> {
    msgs: &'a mut HudMessages,
    accel: &'a mut TimeAccel,
    /// `Settings::keep_time_accel`: the simulation's cancel requests are ignored.
    keep_accel: bool,
    tiles: &'a mut TileOverrides,
    flash: &'a mut crate::hud::DamageFlash,
    sounds: &'a mut MessageWriter<'w, crate::sound::PlaySound>,
}

/// A destroyed gun or launcher burns like a vehicle.
fn burn_aaa(combat: &mut Combat, before: &[bool]) {
    let fires: Vec<Kill> = combat
        .sim
        .units()
        .iter()
        .zip(before)
        .filter(|(u, was)| u.destroyed && !u.gone && !**was)
        .map(|(u, _)| Kill { x: u.x, y: u.y, vehicle: true })
        .collect();
    combat.kills.extend(fires);
}

/// The falling wreck burns where it lands.
fn wreck_fire(combat: &mut Combat) {
    let w = combat.sim.wreck();
    if w.alt > 0 && w.x != 0 {
        combat.wreck = Some((w.x, w.y));
    } else if let Some((x, y)) = combat.wreck.take() {
        combat.kills.push(Kill { x, y, vehicle: true });
    }
}

/// One of this player's simulation events: messages, sounds, effects, fires, the end.
fn take_event(combat: &mut Combat, e: SimEvent, a: &mut Aircraft, fx: &mut Fx) {
    if combat.log {
        log_event(&combat.data, &e, a.time);
    }
    combat.record.event(&combat.sim, &e);
    match e {
        SimEvent::Message(s) => fx.msgs.show(s.clone()),
        SimEvent::CancelTimeAccel => {
            if !fx.keep_accel {
                fx.accel.level = 0;
            }
        }
        SimEvent::DamageFlash => fx.flash.0 = 1,
        SimEvent::Sound { id, priority } => {
            fx.sounds.write(crate::sound::PlaySound { id, priority });
        }
        SimEvent::SoundAt { id, priority, wx, wy, alt } => {
            let at = crate::sim_render::map_point(wx as f64 / 32.0, wy as f64 / 32.0, alt as f64);
            combat.sounds_at.push((id, priority, at));
        }
        SimEvent::Rwr(tone) => {
            fx.sounds
                .write(crate::sound::PlaySound { id: crate::sound::rwr_id(tone), priority: 1 });
        }
        SimEvent::Resupplied => a.refuel(5000.0),
        SimEvent::Jettisoned { station, .. } => {
            fx.msgs.show(text!("hud-jettisoned", station = station as u32 + 1));
        }
        SimEvent::CollisionBounce => {
            a.altitude += 500.0;
            a.autopilot_alt = 0.0;
        }
        SimEvent::Explosion { x, y, alt, kind } => {
            // A ground target's kill: as big as what it was.
            let wreck = combat.wrecks.iter().find(|w| (w.0, w.1) == (x, y)).map(|w| w.2);
            // A strategic facility's building, a ship: a unit of the simulation.
            let wreck = wreck.or_else(|| {
                let unit = combat.sim.units().iter().find(|u| {
                    u.destroyed && (u.x, u.y) == (x, y) && Wreck::of_unit(u.kind).is_some()
                })?;
                Wreck::of_unit(unit.kind)
            });
            let kind = wreck.filter(|_| kind == 0x10).map_or(kind, |w| w.kind());
            combat.explosions.push((x, y, alt, kind));
            // Crashed aircraft leave a burning wreck.
            if kind == -16 {
                combat.kills.push(Kill { x, y, vehicle: true });
            }
        }
        // A JSOW or a MALD shot down: a kill's fireball where it was hit.
        SimEvent::WeaponShotDown { x, y, alt, .. } => {
            combat.explosions.push((x, y, alt, 0x10));
        }
        // An S-60 shell burst: a black puff where it went off (true altitude, ft).
        SimEvent::Flak { x, y, alt, heavy } => {
            let kind = if heavy { crate::explosions::HEAVY_FLAK } else { crate::explosions::FLAK };
            combat.explosions.push((x, y, alt, kind));
            let p = combat.sim.player();
            if (x - p.mx).abs() + (y - p.my).abs() < 100 {
                fx.sounds
                    .write(crate::sound::PlaySound { id: crate::sound::AIRBURST, priority: 1 });
            }
        }
        SimEvent::RoundImpact { x, y, heavy } => {
            let fine = (32 * stealth_sim::ROUND_FINE) as f64;
            let calibre = if heavy {
                crate::explosions::Calibre::Cannon
            } else {
                crate::explosions::Calibre::Small
            };
            combat.round_impacts.push((x as f64 / fine, y as f64 / fine, calibre));
        }
        // Armour firing: drawn by `ground_fire` (the flash, the tracer, the strike).
        SimEvent::GroundShot { from, to, gun, hit, kill, miss } => {
            combat.ground_shots.push(GroundShotFx { from, to, gun, hit, kill, miss });
        }
        // The CBU-105's dispenser opening and its skeets: drawn by `sfw`; a skeet's kill burns.
        SimEvent::SfwDispense { x, y, .. } | SimEvent::SkeetBurst { x, y, .. } => {
            let fine = 32 * stealth_sim::ROUND_FINE;
            let p = combat.sim.player();
            if (x / fine - p.mx).abs() + (y / fine - p.my).abs() < 100 {
                fx.sounds
                    .write(crate::sound::PlaySound { id: crate::sound::AIRBURST, priority: 1 });
            }
            combat.sfw_fx.push(e);
        }
        // A JP233 submunition going off: drawn and heard by `jp233`; a kill burns.
        SimEvent::Jp233Burst { at, kill, .. } => {
            if kill {
                let fine = 32 * stealth_sim::ROUND_FINE;
                combat.kills.push(Kill { x: at.0 / fine, y: at.1 / fine, vehicle: true });
            }
            combat.jp233_fx.push(e);
        }
        // A rocket off its pod or its warhead going off: drawn by `rockets`; a kill burns.
        SimEvent::RocketFired { .. } => combat.rocket_fx.push(e),
        SimEvent::WingReply { reply } => combat.wing_replies.push(reply),
        SimEvent::AwacsReply { reply } => combat.awacs_replies.push(reply),
        SimEvent::RocketBurst { at, kill, .. } => {
            if kill {
                let fine = 32 * stealth_sim::ROUND_FINE;
                combat.kills.push(Kill { x: at.0 / fine, y: at.1 / fine, vehicle: true });
            }
            combat.rocket_fx.push(e);
        }
        SimEvent::SkeetFire { to, kill, .. } => {
            if kill {
                let fine = 32 * stealth_sim::ROUND_FINE;
                combat.kills.push(Kill { x: to.0 / fine, y: to.1 / fine, vehicle: true });
            }
            combat.sfw_fx.push(e);
        }
        SimEvent::SideGunFired { .. } | SimEvent::SideShellImpact { .. } => {
            combat.side_gun_fx.push(e);
        }
        SimEvent::AswSplash { .. } => combat.asw_fx.push(e),
        SimEvent::SignalFlare { x, y } => combat.signal_flares.push((x, y)),
        SimEvent::MissileLaunched { slot, launcher: stealth_sim::Launcher::Site(_), .. } => {
            // Launched from the ground, so its viewZ is its altitude in feet.
            if let Some(m) = combat.sim.projectiles().get(slot).filter(|m| m.ttl != 0) {
                let (x, y, alt) = m.map_pos();
                combat.sam_launches.push(crate::sim_render::map_point(x, y, alt));
            }
        }
        // A drone that got through sets its target area on fire.
        SimEvent::DroneImpact { x, y, .. } => combat.kills.push(Kill { x, y, vehicle: false }),
        SimEvent::TileDestroyed(t) => {
            fx.tiles.set(t.level as usize, t.col, t.row, t.index, t.shape)
        }
        SimEvent::TileRestored(t) => fx.tiles.clear(t.level as usize, t.col, t.row, t.index),
        SimEvent::GroundDestroyed { object, by, .. } => {
            if by == Some(combat.sim.pilot_id()) {
                combat.own_kills.push(Victim::Object(object));
                combat.kill_feed.push(Victim::Object(object));
                if let Some(o) = combat.sim.objects().get(object) {
                    let (e, n) = map_wu(o.x, o.y);
                    combat.kill_mark = Some(KillMark { at: (e, n, 0.0), air: false, since: None });
                }
            }
            if let Some(o) = combat.sim.objects().get(object) {
                let slot = (o.shape & 0x7F) as usize;
                let name = combat.names.get(slot).map_or("", |n| n.as_str());
                let vehicle = object != 0 && is_vehicle(name);
                combat.kills.push(Kill { x: o.x, y: o.y, vehicle });
                let role = combat.roles.get(slot).copied().flatten();
                let wreck = crate::explosions::Wreck::of(role, is_vehicle(name));
                combat.wrecks.push((o.x, o.y, wreck));
            }
        }
        // Aircraft on the ground burn at once, airborne ones where the wreck lands.
        SimEvent::AircraftDestroyed { unit, by, .. } => {
            if by == Some(combat.sim.pilot_id()) {
                combat.own_kills.push(Victim::Flight(unit));
                combat.kill_feed.push(Victim::Flight(unit));
                if let Some(u) = combat.sim.flights().get(unit) {
                    let at = unit_position(None, u, 1.0);
                    combat.kill_mark = Some(KillMark { at, air: u.alt > 8, since: None });
                }
            }
            if let Some(u) = combat.sim.flights().get(unit).filter(|u| u.alt <= 8 && u.x != 0) {
                combat.kills.push(Kill { x: u.x, y: u.y, vehicle: true });
            }
        }
        SimEvent::AaaDestroyed { unit, by } if by == Some(combat.sim.pilot_id()) => {
            combat.own_kills.push(Victim::Unit(unit));
            combat.kill_feed.push(Victim::Unit(unit));
            if let Some(u) = combat.sim.units().get(unit) {
                let (x, y) = u.map_xy();
                let at = (x * 32.0, (0x8000 as f64 - y) * 32.0, 0.0);
                combat.kill_mark = Some(KillMark { at, air: false, since: None });
            }
        }
        SimEvent::MissionEnd(e) => {
            combat.end = Some(end_info(&combat.sim, Some(e)));
            if a.ended.is_none() {
                a.ended = Some(match e.outcome {
                    0 => FlightEnd::Landed,
                    5 => FlightEnd::BadLanding,
                    _ => FlightEnd::Crash,
                });
            }
        }
        _ => {}
    }
}

/// A vehicle's round at another (`SimEvent::GroundShot`).
#[derive(Clone, Copy, Debug)]
pub struct GroundShotFx {
    pub from: usize,
    pub to: usize,
    pub gun: stealth_sim::ground::GroundGun,
    pub hit: bool,
    pub kill: bool,
    /// Where it lands from the target (metres east, north).
    pub miss: (i16, i16),
}

/// The shells that came down on the ground since the last call, as round impacts.
fn shell_strikes(combat: &mut Combat) {
    let m = stealth_sim::aaa::M_PER_MAP;
    for ([e, n], flak) in combat.sim.take_shell_impacts() {
        let calibre = if flak {
            crate::explosions::Calibre::Cannon
        } else {
            crate::explosions::Calibre::Small
        };
        combat.round_impacts.push((e / m, 0x8000 as f64 - n / m, calibre));
    }
}

/// The ground units' fine positions (vehicles; None for the others).
pub fn fines(sim: &Sim) -> Vec<Option<stealth_sim::aaa::Fine>> {
    sim.units().iter().map(|u| u.fine).collect()
}
