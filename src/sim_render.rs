//! Draws the combat simulation's moving objects (the per-frame draw list):
//! aircraft (aircraft.glb models by `aircraftTypes[spec].model`), projectiles (`sams[spec].model`),
//! countermeasure cartridges, gun rounds, the falling wreck and the parachute (explosions and
//! smoke: explosions.rs). Positions are interpolated between the 15 Hz simulation frames.
//!
//! Also drives the model state slots of the world: lights (10/11) from the palette, the turning
//! antennas (15/16) and the per-object aircraft slots (8, 12, 13, 14, 18-20).

use std::collections::{HashMap, HashSet};

use bevy::math::DVec3;
use bevy::prelude::*;
use stealth_sim::{N_PROJ, fflags};

use crate::combat::{Combat, CombatSystems, unit_position};
use crate::flight::{Aircraft, Player, bam};
use crate::models::{ModelAssets, ModelGlobals, ModelLibrary, ModelState};
use crate::palette_material::{
    FLAG_LINE, LEVEL_AIRCRAFT, PaletteMaterial, PaletteParams, TAG_DOT_FAR, dot_size_tenths,
    mesh_tag, spot_size,
};
use crate::player::{AIRCRAFT_MODEL_SCALE, OwnLights, OwnModel};
use crate::settings::AppState;
use crate::world::{TileObject, WorldPos, wu_to_bevy};

pub struct SimRenderPlugin;

impl Plugin for SimRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SimVisuals>()
            .init_resource::<AaaVisuals>()
            .init_resource::<DrawnUnits>()
            .init_resource::<crate::ground_fire::GroundRounds>()
            .init_resource::<crate::sfw::SfwVisuals>()
            .init_resource::<crate::alarm::AlarmChutes>()
            .init_resource::<crate::jp233::Jp233Visuals>()
            .init_resource::<crate::rockets::RocketVisuals>()
            .init_resource::<RemoteVisuals>()
            .init_resource::<crate::pallet_chute::PalletChutes>()
            .add_systems(OnExit(AppState::Flight), cleanup)
            .add_systems(
                Update,
                (
                    sync_objects.run_if(resource_exists::<Combat>),
                    sync_aaa.run_if(resource_exists::<Combat>),
                    crate::ground_fire::ground_fire
                        .after(sync_aaa)
                        .run_if(resource_exists::<Combat>),
                    crate::sfw::sync_sfw.run_if(resource_exists::<Combat>),
                    crate::alarm::sync_alarm_chutes
                        .after(sync_objects)
                        .run_if(resource_exists::<Combat>),
                    crate::jp233::sync_jp233.run_if(resource_exists::<Combat>),
                    crate::rockets::sync_rockets.run_if(resource_exists::<Combat>),
                    sync_remote_pilots.run_if(resource_exists::<Combat>),
                    crate::pallet_chute::sync_pallet_chutes
                        .after(sync_objects)
                        .after(sync_remote_pilots)
                        .run_if(resource_exists::<Combat>),
                    own_muzzle_flash.before(sync_objects).run_if(resource_exists::<Combat>),
                    hide_near_missile_dots.after(sync_objects),
                    own_shadow,
                )
                    .in_set(SimRenderSystems)
                    .after(CombatSystems)
                    .run_if(in_state(AppState::Flight)),
            )
            // Also the lights of the scene behind the menu.
            .add_systems(
                Update,
                world_model_state
                    .in_set(SimRenderSystems)
                    .after(CombatSystems)
                    .run_if(crate::settings::world_shown),
            );
    }
}

/// The systems placing the simulation's objects.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimRenderSystems;

/// Marks entities spawned for simulation objects.
#[derive(Component)]
pub struct SimObject;

/// Palette colours of the effects.
pub(crate) const FLARE: u8 = 15;
pub(crate) const CHAFF: u8 = 7;
pub(crate) const DECOY: u8 = 13;
pub const TRACER: u8 = 17;
pub const ENEMY_TRACER: u8 = 41;
/// The other players' rounds: the same ammunition as ours.
const FRIENDLY_TRACER: u8 = TRACER;
/// A coasting missile (motor burnt out): black by day, white at night (in every flight
/// palette), so it stands out against the sky.
pub(crate) const COASTING: u8 = 5;
pub(crate) const COASTING_NIGHT: u8 = 15;
/// The spotting dot of another aircraft far away: dark grey by day, light grey at night (a
/// little fainter than a coasting missile's). `SPOT_OFF`: hidden while its lights are on.
pub(crate) const SPOT: u8 = 8;
pub(crate) const SPOT_NIGHT: u8 = 7;
const SPOT_OFF: u8 = 0;
/// Size in metres of the aircraft a spotting dot stands for: a fighter, a helicopter's rotor,
/// a Geran drone.
pub(crate) const SPOT_METRES: f32 = 12.0;
pub(crate) const SPOT_HELICOPTER_METRES: f32 = 17.0;
pub(crate) const SPOT_DRONE_METRES: f32 = 3.0;
/// A spotting dot and its current look.
pub(crate) type SpotDot = (Entity, u8);
/// A tracer's streak behind the round: this many sim frames of its travel.
const TRACER_FRAMES: f64 = 0.6;
/// A turret's own rounds are drawn out of its barrel over this far from where the sim starts
/// them (m).
const TURRET_TRACER_FADE: f64 = 150.0;
const CHUTE: u8 = 15;
/// The canopy's gores (alternating orange and white) and its suspension lines.
const CANOPY_COLOURS: [u8; 2] = [0xCC, 0xE0];
pub(crate) const CANOPY_LINES: u8 = 0xE6;
/// A canopy's rigging lines meet this far above its origin (m, at scale 1).
pub(crate) const CANOPY_RISERS: f32 = 2.3;
const SIGNAL_FLARE: u8 = 41;
/// Seconds a signal flare burns.
const SIGNAL_FLARE_LIFE: f32 = 25.0;
/// Model of the falling wreck (tools/models/aircraft.py).
const WRECK_MODEL: i32 = 44;
/// The Mi-24's aircraft type points at model 15, a missile shape with a motor flame (the
/// data has no Hind model); drawn as the remake's own Hind (`drones_102`, tools/models/mi24.py).
const HIND_DATA_MODEL: i32 = 15;
const HIND_MODEL: i32 = 102;
/// The UH-60.
const HELICOPTER_MODEL: i32 = 25;
/// The Mi-8MT Hip (`drones_107`, tools/models/mi8.py).
const HIP_MODEL: i32 = 107;

/// The AI's helicopter models: rotors stir the water, a larger spotting dot.
pub(crate) fn helicopter_model(model: i32) -> bool {
    matches!(model, HELICOPTER_MODEL | HIND_MODEL | HIP_MODEL)
}

/// The remake's own aircraft models (the Geran drones, the Hind) are numbered from here, in
/// `models/drones.glb` (tools/models/drones.py).
pub(crate) const REMAKE_MODELS: i32 = 100;
/// The speed of sound (knots) the AI's swing wings are scheduled by: the AI's height is not
/// worth the atmosphere's for this, its middle heights' is near enough.
pub(crate) const AI_SOUND_KNOTS: f32 = 620.0;

/// The swing wing of an AI aircraft model with one (the F-14's, the Tornado's).
pub(crate) fn swing_wing_of(model: i32) -> Option<crate::flight::modern::SwingWing> {
    use crate::aircraft::AircraftKind;
    let kind = match model {
        5 => AircraftKind::F14,
        45 => AircraftKind::Tornado,
        29 => AircraftKind::F111,
        _ => return None,
    };
    kind.spec().flight().aero.swing_wing
}
/// The low-level air defences' models (ZSU-23-4, S-60, MANPADS team) are numbered from here,
/// in `models/aaa.glb` (tools/models/air_defence.py).
const AAA_MODELS: i32 = 110;
/// Their state slots: turret (or crew) azimuth and gun (or launcher) elevation.
const AAA_TURRET_SLOT: usize = 21;
const AAA_GUN_SLOT: usize = 22;
/// A missile launcher's missiles gone off its erector (tools/models/air_defence.py).
const LAUNCHER_FIRED_SLOT: usize = 25;
/// Detail level range multiplier of the guns (seen from further than an aircraft's parts).
pub(crate) const AAA_LOD_RANGE: f32 = 4.0;
/// The sandbag wall round a defensive position (in `models/aaa.glb`), its radius as built (m),
/// and how far outside the units in it it stands (m: a Shilka's half length and room).
const POSITION_MODEL: i32 = AAA_MODELS + 13;
/// The naval models in `models/aaa.glb` after the catapult officer: a ship's Phalanx mount, an
/// attack boat, a submarine up on the surface.
pub const PHALANX_MODEL: i32 = AAA_MODELS + 15;
const USV_MODEL: i32 = AAA_MODELS + 16;
pub const SUB_MODEL: i32 = AAA_MODELS + 17;
const PARATROOPER_MODEL: i32 = AAA_MODELS + 18;
/// The Phalanx on its pedestal alone, on a carrier's own sponsons.
const PHALANX_DECK_MODEL: i32 = AAA_MODELS + 26;
/// A paratrooper's canopy against the pilot's, and the seconds it takes to blossom.
const TROOP_CANOPY: f32 = 0.8;
const TROOP_OPEN_SECS: f32 = 1.0;

/// The model of a ground unit of kind `k`.
pub(crate) fn unit_model(k: stealth_sim::aaa::GroundKind) -> i32 {
    use stealth_sim::aaa::GroundKind as K;
    match k {
        // After the models that are not units (tools/models/air_defence.py).
        K::IskanderTel => AAA_MODELS + 19,
        K::Fp7Launcher => AAA_MODELS + 20,
        K::FlamingoLauncher => AAA_MODELS + 21,
        K::CivTruck => AAA_MODELS + 22,
        K::ArmyTruck => AAA_MODELS + 23,
        K::Technical => AAA_MODELS + 24,
        K::Zsu572 => AAA_MODELS + 25,
        // The campaign's strategic facilities (tools/models/facilities.py).
        K::AmmoDepot => AAA_MODELS + 27,
        K::FuelDepot => AAA_MODELS + 28,
        K::PowerPlant => AAA_MODELS + 29,
        K::DroneFactory => AAA_MODELS + 30,
        K::TankFactory => AAA_MODELS + 31,
        K::Headquarters => AAA_MODELS + 32,
        // The eras' units, after the blast deflector (tools/models/air_defence.py).
        K::Ks19 => AAA_MODELS + 34,
        K::M163 => AAA_MODELS + 35,
        K::HawkLauncher => AAA_MODELS + 36,
        K::HawkRadar => AAA_MODELS + 37,
        K::T55 => AAA_MODELS + 38,
        K::Btr60 => AAA_MODELS + 39,
        K::T72 => AAA_MODELS + 40,
        K::M48 => AAA_MODELS + 41,
        K::M113 => AAA_MODELS + 42,
        K::FireCan => AAA_MODELS + 43,
        K::Chaparral => AAA_MODELS + 44,
        // The towns' infrared missile vehicles.
        K::Sa9 => AAA_MODELS + 45,
        K::Sa13 => AAA_MODELS + 46,
        stealth_sim::aaa::GroundKind::Usv => USV_MODEL,
        k => AAA_MODELS + k as i32,
    }
}

/// The model a ground unit is drawn with: its file, root node and what its size is drawn times
/// (the shared SAM models are the theaters' level 1 tile models, a world unit to theirs).
/// `radar`: of a SAM battery's launcher, its radar.
pub(crate) fn unit_node(
    k: stealth_sim::aaa::GroundKind,
    radar: Option<stealth_sim::aaa::GroundKind>,
    desert: bool,
) -> (&'static str, String, f64) {
    if let Some(n) = crate::sam_models::vehicle(k, radar, desert) {
        return (crate::sam_models::FILE, format!("sams_{n:03}"), crate::world::WU);
    }
    if let Some(n) = placed_model(k) {
        return ("placed", format!("placed_{n:03}"), AIRCRAFT_MODEL_SCALE);
    }
    ("aaa", crate::model_files::node_of(unit_model(k)), AIRCRAFT_MODEL_SCALE)
}

/// What only a custom mission places: its number in placed.glb (tools/models/placed.py).
fn placed_model(k: stealth_sim::aaa::GroundKind) -> Option<u16> {
    use stealth_sim::aaa::GroundKind as K;
    Some(match k {
        K::Burke => 0,
        K::Destroyer => 1,
        K::Frigate => 2,
        K::MissileBoat => 3,
        K::CargoShip => 4,
        K::Tanker => 5,
        K::Farp => 6,
        _ => return None,
    })
}

/// A ship's state slot: 1 under way (its wake shows).
pub(crate) const UNDER_WAY_SLOT: usize = 26;

/// How far off a bridge's road (m) a supply vehicle still drives on its deck.
pub(crate) const VEHICLE_DECK_REACH: f64 = 20.0;
const POSITION_WALL_M: f64 = 10.0;
const POSITION_ROOM_M: f64 = 7.0;

/// Aircraft model drawn for an aircraft type's model number.
pub(crate) fn aircraft_model(model: i32) -> i32 {
    if model == HIND_DATA_MODEL { HIND_MODEL } else { model }
}

/// How large an aircraft model is, for the pieces it breaks up into.
pub(crate) fn aircraft_size(model: i32) -> crate::explosions::AircraftSize {
    use crate::explosions::AircraftSize as S;
    match model {
        // An-72, Il-28, A-50, E-767 / Tu-95, C-5, AC-130.
        4 | 6 | 9 | 14 | 30 | 76 => S::Large,
        m if helicopter_model(m) => S::Helicopter,
        m if (REMAKE_MODELS..AAA_MODELS).contains(&m) => S::Drone,
        _ => S::Fighter,
    }
}

/// Model file (stem) holding a model number.
pub(crate) fn model_file(model: i32) -> &'static str {
    crate::model_files::file_of(model)
}

struct Cartridge {
    entity: Entity,
    key: (i32, i32, i32),
    alt: f32,
}

/// A destroyed aircraft's model on its way down: the sim's wreck (`Sim::wreck`, which falls
/// straight down after a hop up) gives its height once below where it was hit; until then it
/// drops like a stone, and it drifts on along its last course, slowing down.
struct Falling {
    entity: Entity,
    /// The wreck it follows (map x, y), and its height (wu) when it was hit.
    wreck: (i32, i32),
    alt: f64,
    /// From the wreck's point to the model where it was hit (Bevy metres), its velocity then
    /// (horizontal) and attitude, and seconds since.
    offset: DVec3,
    vel: DVec3,
    rot: Quat,
    t: f32,
}

/// Seconds a falling aircraft's forward drift takes to slow down; its tumble (rad/s) and how
/// far its nose drops (rad, at rad/s).
const FALL_DRIFT_SECS: f64 = 1.5;
const FALL_SPIN: f32 = 2.2;
const FALL_NOSE_DOWN: f32 = 1.2;
const FALL_NOSE_RATE: f32 = 0.5;

impl Falling {
    /// Where it is (Bevy metres) and its attitude, with the wreck at `w`.
    fn pose(&self, w: &stealth_sim::Wreck) -> (DVec3, Quat) {
        let t = self.t as f64;
        let drop = 0.5 * 9.81 * t * t / crate::world::WU;
        let alt = (w.alt as f64).min(self.alt - drop);
        let drift = self.vel * FALL_DRIFT_SECS * (1.0 - (-t / FALL_DRIFT_SECS).exp());
        let pos = map_point(w.x as f64 + 0.5, w.y as f64 + 0.5, alt) + self.offset + drift;
        let right = self.rot * Vec3::X;
        let nose = Quat::from_axis_angle(right, -(self.t * FALL_NOSE_RATE).min(FALL_NOSE_DOWN));
        (pos, nose * self.rot * Quat::from_rotation_z(self.t * FALL_SPIN))
    }
}

#[derive(Resource, Default)]
pub(crate) struct SimVisuals {
    /// Aircraft model, its key and its spotting dot with the dot's current look.
    aircraft: HashMap<usize, (Entity, (i32, bool), SpotDot, Entity)>,
    /// Projectile model, spec and missile dot with its current look: the motor's glow
    /// (`TRACER`), black by day (`COASTING`) or white at night (`COASTING_NIGHT`).
    #[allow(clippy::type_complexity)]
    pub(crate) proj: [Option<(Entity, i32, Option<(Entity, u8)>)>; N_PROJ],
    /// Flares, chaff and decoys: the player's by slot (unit `usize::MAX`), the AI aircraft's by
    /// flight unit and slot.
    cms: HashMap<(usize, usize), Cartridge>,
    /// Gun rounds: the dot at the round and its tracer line.
    bullets: Vec<(Entity, Entity)>,
    /// The own turret gun's muzzle as drawn and where the sim starts its rounds (Bevy world):
    /// the own rounds are drawn out of the barrel.
    own_gun: Option<(DVec3, DVec3)>,
    /// The other pilots' rounds (as many as were ever in flight at once).
    other_bullets: Vec<(Entity, Entity)>,
    wreck: Option<Entity>,
    /// The last aircraft destroyed in the air, its own model falling with the wreck (in place
    /// of the wreck model).
    falling: Option<Falling>,
    chute: Option<Entity>,
    canopy: Option<Entity>,
    /// Signal flares of the downed pilot: (dot, seconds since fired, map x, map y).
    signal_flares: Vec<(Entity, f32, i32, i32)>,
    /// Solid palette-colour materials (word 0xFF00 | index).
    materials: HashMap<u8, Handle<PaletteMaterial>>,
}

impl SimVisuals {
    fn material(
        &mut self,
        materials: &mut Assets<PaletteMaterial>,
        globals: &Handle<bevy::render::storage::ShaderBuffer>,
        idx: u8,
    ) -> Handle<PaletteMaterial> {
        solid_material(&mut self.materials, materials, globals, idx)
    }
}

/// The solid palette-colour material (word 0xFF00 | index) of `cache`, made on first use.
pub(crate) fn solid_material(
    cache: &mut HashMap<u8, Handle<PaletteMaterial>>,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<bevy::render::storage::ShaderBuffer>,
    idx: u8,
) -> Handle<PaletteMaterial> {
    cache
        .entry(idx)
        .or_insert_with(|| {
            materials.add(PaletteMaterial {
                params: PaletteParams { word: 0xFF00 | idx as u32, flags: FLAG_LINE, ..default() },
                globals: globals.clone(),
                ..default()
            })
        })
        .clone()
}

#[allow(clippy::too_many_arguments)]
fn cleanup(
    mut commands: Commands,
    q: Query<Entity, With<SimObject>>,
    mut vis: ResMut<SimVisuals>,
    mut aaa: ResMut<AaaVisuals>,
    mut remote: ResMut<RemoteVisuals>,
    mut rounds: ResMut<crate::ground_fire::GroundRounds>,
    mut sfw: ResMut<crate::sfw::SfwVisuals>,
    mut alarm: ResMut<crate::alarm::AlarmChutes>,
    mut jp233: ResMut<crate::jp233::Jp233Visuals>,
    mut rockets: ResMut<crate::rockets::RocketVisuals>,
    mut chutes: ResMut<crate::pallet_chute::PalletChutes>,
) {
    *aaa = AaaVisuals::default();
    *chutes = Default::default();
    *rounds = Default::default();
    *sfw = Default::default();
    *alarm = Default::default();
    *jp233 = Default::default();
    *rockets = Default::default();
    *remote = RemoteVisuals::default();
    for e in &q {
        commands.entity(e).try_despawn();
    }
    *vis = SimVisuals::default();
}

/// A Bevy world point raised by the ground under it (the rolling hills there): a height over
/// the ground made one over the flat world.
pub fn on_ground(hills: &stealth_sim::hills::Hills, p: DVec3) -> DVec3 {
    DVec3::new(p.x, p.y + hills.ground_m(p.x, -p.z) as f64, p.z)
}

/// World position (Bevy metres) of a map point at a viewZ altitude.
pub fn map_point(x: f64, y: f64, alt: f64) -> bevy::math::DVec3 {
    wu_to_bevy(x * 32.0, (0x8000 as f64 - y) * 32.0, alt)
}

/// A projectile's position (Bevy world) and attitude as drawn: interpolated between the last two
/// simulation frames, a classic missile on its smoothed path. None when the slot is free.
pub fn projectile_pose(combat: &Combat, s: usize) -> Option<(DVec3, Quat)> {
    let m = *combat.sim.projectiles().get(s)?;
    if m.ttl == 0 {
        return None;
    }
    if let Some(sm) = combat.proj_smooth[s] {
        let v = sm.vel;
        let rot = if v.length() > 1.0 {
            let heading = v.x.atan2(-v.z);
            let pitch = v.y.atan2(v.x.hypot(v.z));
            Aircraft::from_euler(heading as f32, pitch as f32, 0.0)
        } else {
            attitude(m.heading, m.pitch, 0)
        };
        return Some((sm.pos, rot));
    }
    let p = combat.prev_proj[s];
    let mut at = drawn_point(combat, s, &m);
    if p.ttl != 0 && p.spec == m.spec && (p.x - m.x).abs() < 0x400 && (p.y - m.y).abs() < 0x400 {
        let before = drawn_point(combat, s, &p);
        at = before.lerp(at, combat.alpha as f64);
    }
    Some((at, attitude(m.heading, m.pitch, m.roll)))
}

/// A classic missile as drawn. The simulation moves it in whole map units (32 world units, some
/// 8 of them a frame) and turns it a step at a time, rolling it by twice each correction: its
/// raw path zigzags by several degrees and it rocks from side to side. It is drawn on a
/// smoothed path instead (position and velocity following the simulation's, without lag at a
/// steady velocity), pointing along it with its wings level. Only the picture changes: where
/// the simulation has it, its locks and its fuse stay as they are.
#[derive(Clone, Copy, Debug)]
pub struct Smoothed {
    pos: DVec3,
    vel: DVec3,
}

/// Smoothing time constants (s) of the drawn position and velocity.
const SMOOTH_POS: f64 = 0.12;
const SMOOTH_VEL: f64 = 0.3;
/// Drawn this far (m) from the simulation's point, a missile starts its smoothed path afresh.
const SMOOTH_RESET: f64 = 300.0;
/// Enemy missiles: from this far (m) to this close, their altitude goes from the launcher's
/// frame to the player's (see `drawn_point`).
const TRUE_ALT_FROM: f64 = 8000.0;
const TRUE_ALT_TO: f64 = 1000.0;

/// Missiles under classic guidance are drawn smoothed.
fn smoothed(m: &stealth_sim::Projectile) -> bool {
    m.flight.is_none() && m.fall.is_none() && crate::trails::is_missile(m.spec)
}

/// Where a projectile record is drawn (Bevy world). The simulation flies everything at viewZ,
/// its compressed altitude, and draws the aircraft at that number, but the player flies at the
/// true altitude: above 8192 ft an enemy missile would fly below the player and the hit would
/// show beneath it. Closing on the player, its altitude goes over to the true one.
fn drawn_point(combat: &Combat, s: usize, m: &stealth_sim::Projectile) -> DVec3 {
    let (x, y, mut z) = m.map_pos();
    if s < 8 && m.flight.is_none() && z > 8192.0 {
        let p = combat.sim.player();
        let d = (x - p.mx as f64).hypot(y - p.my as f64) * 32.0 * crate::world::WU;
        let w = ((TRUE_ALT_FROM - d) / (TRUE_ALT_FROM - TRUE_ALT_TO)).clamp(0.0, 1.0);
        let w = w * w * (3.0 - 2.0 * w);
        z += (true_altitude(z) - z) * w;
    }
    map_point(x, y, z)
}

/// The altitude (ft) of a viewZ (`stealth_sim::math::view_z` inverted).
fn true_altitude(z: f64) -> f64 {
    if z < 8192.0 {
        z
    } else if z < 12288.0 {
        8192.0 + (z - 8192.0) * 2.0
    } else {
        16384.0 + (z - 12288.0) * 4.0
    }
}

/// Moves the classic missiles' smoothed paths on by `dt` seconds (after the simulation steps).
pub fn smooth_projectiles(combat: &mut Combat, dt: f32) {
    let dt = dt as f64;
    for s in 0..N_PROJ {
        let m = combat.sim.projectiles()[s];
        if m.ttl == 0 || !smoothed(&m) {
            combat.proj_smooth[s] = None;
            continue;
        }
        let p = combat.prev_proj[s];
        let mut target = drawn_point(combat, s, &m);
        let fresh = p.ttl == 0 || p.spec != m.spec;
        // The simulation's velocity: its last step, else the record's speed along its nose.
        let raw_vel = if fresh {
            attitude(m.heading, m.pitch, 0).as_dquat()
                * DVec3::NEG_Z
                * (m.speed as f64 * 128.0 * crate::world::WU)
        } else {
            let before = drawn_point(combat, s, &p);
            target = before.lerp(target, combat.alpha as f64);
            (drawn_point(combat, s, &m) - before) * crate::combat::FS as f64
        };
        let sm = match combat.proj_smooth[s] {
            Some(sm) if !fresh && sm.pos.distance(target) < SMOOTH_RESET => sm,
            _ => Smoothed { pos: target, vel: raw_vel },
        };
        combat.proj_smooth[s] = Some(sm.step(target, raw_vel, dt));
    }
}

impl Smoothed {
    /// `dt` seconds on: the velocity follows the simulation's, the position moves with it and
    /// is drawn toward the simulation's point.
    fn step(self, target: DVec3, raw_vel: DVec3, dt: f64) -> Self {
        let vel = self.vel + (raw_vel - self.vel) * (1.0 - (-dt / SMOOTH_VEL).exp());
        let pos = self.pos + vel * dt;
        Self { pos: pos + (target - pos) * (1.0 - (-dt / SMOOTH_POS).exp()), vel }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dug-in units in neighbouring cells share one wall; a lone one gets its own; a tank
    /// and a Shilka driving with a convoy get none.
    #[test]
    fn defensive_positions_group_neighbours() {
        use stealth_sim::aaa::{Fine, GroundKind, GroundUnit};
        let unit = |kind, x, y| GroundUnit { kind, x, y, ..Default::default() };
        let mut driving = unit(GroundKind::Zsu, 500, 500);
        driving.fine = Some(Fine::default());
        let units = [
            unit(GroundKind::Manpads, 100, 100),
            unit(GroundKind::Manpads, 101, 100),
            unit(GroundKind::Zsu, 101, 101),
            unit(GroundKind::Manpads, 300, 300),
            unit(GroundKind::T90, 301, 300),
            driving,
        ];
        let p = defensive_positions(&units);
        assert_eq!(p.len(), 2);
        let (x, y, r, first) = p[0];
        assert_eq!((x, y, first), (101.0, 101.0, 0));
        let half_diagonal = std::f64::consts::FRAC_1_SQRT_2 * stealth_sim::aaa::M_PER_MAP;
        assert!((r - (half_diagonal + POSITION_ROOM_M)).abs() < 1e-9);
        assert_eq!(p[1], (300.5, 300.5, POSITION_ROOM_M, 3));
    }

    /// A missile flying straight at 10 degrees off a map axis at 1200 m/s, the simulation's
    /// way (whole 15.6 m map units at 15 Hz), drawn at 60 Hz: the raw interpolated path changes
    /// direction by degrees from one simulation frame to the next, the smoothed one by a
    /// fraction of that, staying as close to the true path as the simulation's points.
    #[test]
    fn smoothed_missile_path_is_straight() {
        let unit = 32.0 * crate::world::WU;
        let dir = DVec3::new(10f64.to_radians().sin(), 0.0, -10f64.to_radians().cos());
        let sim_at = |k: i32| {
            let p = dir * 1200.0 * k as f64 / 15.0;
            DVec3::new((p.x / unit).floor() * unit, 0.0, (p.z / unit).floor() * unit)
        };
        let angle = |a: DVec3, b: DVec3| a.angle_between(b).to_degrees();
        let (mut sm, mut raw_prev, mut sm_prev) =
            (Smoothed { pos: DVec3::ZERO, vel: dir * 1200.0 }, None, None);
        let off = |p: DVec3| (p - dir * p.dot(dir)).length();
        let (mut raw_turn, mut sm_turn, mut raw_off, mut sm_off): (f64, f64, f64, f64) =
            (0.0, 0.0, 0.0, 0.0);
        for f in 0..60 * 4 {
            let k = f / 4;
            let alpha = (f % 4) as f64 / 4.0;
            let raw = sim_at(k).lerp(sim_at(k + 1), alpha);
            let raw_vel = (sim_at(k + 1) - sim_at(k)) * 15.0;
            sm = sm.step(raw, raw_vel, 1.0 / 60.0);
            if f > 30 {
                if let Some(v) = raw_prev {
                    raw_turn = raw_turn.max(angle(v, raw_vel));
                }
                if let Some(v) = sm_prev {
                    sm_turn = sm_turn.max(angle(v, sm.vel));
                }
                raw_off = raw_off.max(off(raw));
                sm_off = sm_off.max(off(sm.pos));
            }
            raw_prev = Some(raw_vel);
            sm_prev = Some(sm.vel);
        }
        assert!(raw_turn > 3.0, "the raw path zigzags: {raw_turn}");
        assert!(sm_turn < raw_turn / 5.0, "smoothed {sm_turn} raw {raw_turn}");
        // No farther off the true path than the simulation's own whole map units.
        assert!(sm_off <= raw_off, "off the true path: smoothed {sm_off} m, raw {raw_off} m");
    }
}

pub fn attitude(heading: i32, pitch: i32, roll: i32) -> Quat {
    Aircraft::from_euler(
        bam(heading as u16 as f32),
        bam(pitch as i16 as f32),
        bam(roll as i16 as f32),
    )
}

/// Anti-collision lights (tools/models/anticollision.py), each a flash pattern on a state slot:
/// (slot, period s, flashes as (start s, length s)). White strobes flash once a second
/// (fighters) or twice in quick succession (transports, like airliner strobes); red beacons at
/// about 50 a minute, as their rotating mirrors look from outside.
#[allow(clippy::type_complexity)]
const ANTICOLLISION: [(usize, f32, &[(f32, f32)]); 3] = [
    (18, 1.0, &[(0.0, 0.07)]),
    (19, 1.2, &[(0.0, 0.06), (0.14, 0.06)]),
    (20, 1.15, &[(0.55, 0.13)]),
];

/// Anti-collision light slots of an aircraft at `t` seconds, all dark unless `on`. `phase`
/// (0..1) puts aircraft out of step with each other.
pub fn anticollision(t: f32, phase: f32, on: bool) -> [(usize, i16); 3] {
    ANTICOLLISION.map(|(slot, period, flashes)| {
        let at = (t / period + phase).fract() * period;
        (slot, (on && flashes.iter().any(|&(start, len)| at >= start && at < start + len)) as i16)
    })
}

/// Friendly aircraft: last detail level range multiplier (32769 model units x 40 = 80 km).
pub(crate) const FRIENDLY_LOD_RANGE: f32 = 40.0;

/// `no_fog`: no distance haze (friendly aircraft stay visible from far away).
pub(crate) fn spawn_model(
    commands: &mut Commands,
    assets: &ModelAssets,
    file: &Handle<bevy::gltf::Gltf>,
    model: i32,
    no_fog: bool,
) -> Option<Entity> {
    spawn_node(
        commands,
        assets,
        file,
        &crate::model_files::node_of(model),
        AIRCRAFT_MODEL_SCALE,
        no_fog,
    )
}

/// Root node `node` of a model file, drawn `scale` times its size.
pub(crate) fn spawn_node(
    commands: &mut Commands,
    assets: &ModelAssets,
    file: &Handle<bevy::gltf::Gltf>,
    node: &str,
    scale: f64,
    no_fog: bool,
) -> Option<Entity> {
    let e = assets.spawn(commands, file, node, LEVEL_AIRCRAFT, no_fog)?;
    commands.entity(e).insert((
        SimObject,
        WorldPos::default(),
        Transform::from_scale(Vec3::splat(scale as f32)),
        Visibility::Inherited,
    ));
    Some(e)
}

/// The low-level air defences as drawn: a model per unit, a tracer per Shilka shell.
#[derive(Resource, Default)]
struct AaaVisuals {
    units: Vec<Entity>,
    /// What each was spawned as (a unit's slot is reused for another kind on a capture).
    kinds: Vec<stealth_sim::aaa::GroundKind>,
    tracers: Vec<Entity>,
    /// The sandbag walls round the dug-in guns and MANPADS teams (hidden when spare).
    positions: Vec<Entity>,
    /// Campaign: the AI's missiles at AI aircraft (a glowing dot each).
    ai_missiles: Vec<Entity>,
    /// Those drawn as missiles too ([`ai_missile_model`]): the missile's number (none: spare,
    /// hidden), its model and the model's entity.
    missile_models: Vec<(Option<u32>, i32, Entity)>,
    /// The ships' Phalanx mounts, and the submarines up on the surface (hidden when spare).
    mounts: Vec<Entity>,
    subs: Vec<Entity>,
    /// The paratroopers: each one's figure and his canopy.
    troops: Vec<(Entity, Entity)>,
    material: Option<Handle<PaletteMaterial>>,
}

/// The ground units as drawn this frame: on the ground (Bevy world), hull heading (rad,
/// clockwise from north).
#[derive(Resource, Default)]
pub struct DrawnUnits(pub Vec<(DVec3, f32)>);

/// How far behind a vehicle's centre its dust rises (m).
const VEHICLE_REAR: f32 = 3.6;

/// Bevy world position of a point in the simulation's metres (east, north, up): the ships'
/// Phalanx mounts'.
pub fn metres_point(p: [f64; 3]) -> DVec3 {
    aaa_point(p)
}

/// Bevy world position of a point in the air defences' metres (east, north, up).
pub(crate) fn aaa_point(p: [f64; 3]) -> DVec3 {
    let wu = crate::world::WU;
    wu_to_bevy(p[0] / wu, p[1] / wu, p[2] / 0.3048)
}

/// A 16-bit angle of radians (clockwise).
fn bam16(a: f32) -> i16 {
    (a / std::f32::consts::TAU * 65536.0).round() as i32 as i16
}

/// Half the span over which a vehicle's slope is measured (metres).
pub(crate) const VEHICLE_SLOPE_SPAN: f64 = 3.0;

/// Dug in behind sandbags: the guns and MANPADS teams that stand where they were placed (not
/// armour, nor a Shilka or Gepard driving with a convoy).
fn dug_in(u: &stealth_sim::aaa::GroundUnit) -> bool {
    use stealth_sim::aaa::GroundKind as K;
    !u.gone && u.emplaced() && matches!(u.kind, K::Manpads | K::Zsu | K::Gepard | K::M163)
}

/// The defensive positions: each group of dug-in units in neighbouring map cells (the
/// simulation fills a 2x2 block of cells per position), as its centre in map units and the
/// radius of the wall round it (m), and its first unit.
fn defensive_positions(units: &[stealth_sim::aaa::GroundUnit]) -> Vec<(f64, f64, f64, usize)> {
    let dug: Vec<usize> = (0..units.len()).filter(|&i| dug_in(&units[i])).collect();
    // Groups by flood fill over neighbouring cells.
    let mut group = vec![usize::MAX; dug.len()];
    let mut out = Vec::new();
    for start in 0..dug.len() {
        if group[start] != usize::MAX {
            continue;
        }
        let g = out.len();
        group[start] = g;
        let mut members = vec![start];
        let mut k = 0;
        while k < members.len() {
            let a = &units[dug[members[k]]];
            for (j, &i) in dug.iter().enumerate() {
                let b = &units[i];
                if group[j] == usize::MAX && (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1 {
                    group[j] = g;
                    members.push(j);
                }
            }
            k += 1;
        }
        let cells = members.iter().map(|&j| &units[dug[j]]);
        let (x0, x1) =
            cells.clone().fold((i32::MAX, i32::MIN), |(lo, hi), u| (lo.min(u.x), hi.max(u.x)));
        let (y0, y1) =
            cells.clone().fold((i32::MAX, i32::MIN), |(lo, hi), u| (lo.min(u.y), hi.max(u.y)));
        let (cx, cy) = ((x0 + x1) as f64 / 2.0 + 0.5, (y0 + y1) as f64 / 2.0 + 0.5);
        let reach =
            cells.map(|u| (u.x as f64 + 0.5 - cx).hypot(u.y as f64 + 0.5 - cy)).fold(0.0, f64::max);
        let first = members.iter().map(|&j| dug[j]).min().unwrap_or(0);
        out.push((cx, cy, reach * stealth_sim::aaa::M_PER_MAP + POSITION_ROOM_M, first));
    }
    out
}

/// The guns and MANPADS teams turn towards the player as they aim (each placed at its own
/// heading), show their wreck once destroyed; the Shilkas' shells are yellow tracer streaks like
/// the player's gun rounds, without a dot at the head.
#[allow(clippy::too_many_arguments)]
fn sync_aaa(
    mut commands: Commands,
    combat: Res<Combat>,
    mut av: ResMut<AaaVisuals>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    mut q: Query<
        (&mut WorldPos, &mut Transform, Option<&mut ModelState>, &mut Visibility),
        With<SimObject>,
    >,
    origin: Option<Res<crate::world::FloatingOrigin>>,
    hulls: Query<(&crate::models::CollisionHull, &GlobalTransform, &InheritedVisibility)>,
    mut dust: ResMut<crate::explosions::VehicleDust>,
    mut drawn: ResMut<DrawnUnits>,
    theater: Option<Res<crate::world::Theater>>,
    palette: Option<Res<crate::palette::Palette>>,
) {
    dust.0.clear();
    drawn.0.clear();
    let sim = &combat.sim;
    let units = sim.units();
    let kinds: Vec<_> = units.iter().map(|u| u.kind).collect();
    if av.units.len() != units.len() || av.kinds != kinds {
        for e in av.units.drain(..) {
            commands.entity(e).try_despawn();
        }
        av.kinds = kinds;
        let desert = theater
            .as_ref()
            .is_some_and(|t| crate::sam_models::desert(crate::models::library_of(&t.id)));
        for (i, u) in units.iter().enumerate() {
            let radar = sim.site_radar_of(i).map(|r| units[r].kind);
            let (file, node, scale) = unit_node(u.kind, radar, desert);
            let file = library.load(&server, file);
            let Some(e) = spawn_node(&mut commands, &assets, &file, &node, scale, false) else {
                break;
            };
            let k = crate::camera::Observable::Unit(av.units.len());
            commands.entity(e).insert((crate::models::LodRange(AAA_LOD_RANGE), k));
            if let Some(w) = crate::livery::Wearer::ground(&node) {
                commands.entity(e).insert(w);
            }
            av.units.push(e);
        }
        // Not loaded yet: again next frame.
        if av.units.len() != units.len() {
            for e in av.units.drain(..) {
                commands.entity(e).try_despawn();
            }
            return;
        }
    }
    // The mountains' surfaces the vehicles drive over (relative to the floating origin).
    let origin = origin.map_or(DVec3::ZERO, |o| o.origin);
    let mountains: Vec<_> = hulls
        .iter()
        .filter(|(h, _, vis)| h.surface.is_some() && vis.get())
        .map(|(h, tf, _)| {
            let c = tf.translation();
            let inv = tf.affine().inverse();
            (h, Vec2::new(c.x, c.z), (h.radius + 2.0) * tf.scale().x.max(1e-6), inv)
        })
        .collect();
    let hills = theater.as_ref().map(|t| &t.hills).filter(|h| !h.is_flat());
    let ground = |p: DVec3| {
        let q = (p - origin).as_vec3();
        let q2 = Vec2::new(q.x, q.z);
        let hill = hills.map_or(0.0, |h| h.ground_m(p.x, -p.z));
        mountains
            .iter()
            .filter(|(_, c, r, _)| c.distance(q2) < *r)
            .filter_map(|(h, _, _, inv)| {
                let o = inv.transform_point3(Vec3::new(q.x, -origin.y as f32, q.z));
                h.top(o, inv.transform_vector3(Vec3::Y))
            })
            .fold(hill, f32::max) as f64
    };
    // A hull at its heading on the hills' slope there (pitch up the slope ahead, the side the
    // ground rises on up).
    let on_slope = |at: DVec3, heading: f32| {
        let turn = Quat::from_rotation_y(-heading);
        let Some(h) = hills else { return turn };
        let fwd = DVec3::new(heading.sin() as f64, 0.0, -heading.cos() as f64);
        let right = DVec3::new(-fwd.z, 0.0, fwd.x);
        let rise = |d: DVec3| {
            let (a, b) = (at + d * VEHICLE_SLOPE_SPAN, at - d * VEHICLE_SLOPE_SPAN);
            (h.ground_m(a.x, -a.z) - h.ground_m(b.x, -b.z)) / (2.0 * VEHICLE_SLOPE_SPAN) as f32
        };
        turn * Quat::from_rotation_x(rise(fwd).atan()) * Quat::from_rotation_z(-rise(right).atan())
    };
    let lights = palette.is_some_and(|p| p.lights_on());
    drawn.0.resize(units.len(), (DVec3::ZERO, 0.0));
    for (i, (u, &e)) in units.iter().zip(&av.units).enumerate() {
        let Ok((mut pos, mut tf, state, mut vis)) = q.get_mut(e) else { continue };
        let ship = u.kind.ship();
        let mut under_way = false;
        let (at, heading) = match u.fine {
            // A vehicle where it drives (between the last two frames), on the ground.
            Some(f) => {
                let a = combat.alpha as f64;
                let (e0, n0, h0) = match combat.prev_fine.get(i).copied().flatten() {
                    Some(p) if (p.e - f.e).abs() + (p.n - f.n).abs() < 100.0 => {
                        (p.e, p.n, p.heading)
                    }
                    _ => (f.e, f.n, f.heading),
                };
                let e = e0 as f64 + (f.e - e0) as f64 * a;
                let n = n0 as f64 + (f.n - n0) as f64 * a;
                let turn = (f.heading - h0 + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                let flat = aaa_point([e, n, 0.0]);
                // A supply truck on a bridge drives on its deck.
                let deck = theater
                    .as_ref()
                    .filter(|_| u.kind.supply())
                    .and_then(|t| t.roads.deck_height(e, n, VEHICLE_DECK_REACH));
                // (A ship is on the water: no hill's skin under it.)
                let up = if ship { 0.0 } else { deck.unwrap_or_else(|| ground(flat)) };
                let at = flat + DVec3::Y * up;
                let heading = h0 + turn * a as f32;
                // Driving (a frame's move, at the simulation's rate): dust behind the hull.
                let gap = combat.frame_gap.max(1.0) / crate::combat::FS as f32;
                let speed = (f.e - e0).hypot(f.n - n0) as f32 / gap;
                under_way = !u.destroyed && speed > 1.0;
                if under_way && !ship && u.kind != stealth_sim::aaa::GroundKind::Usv {
                    let dir = Vec3::new(heading.sin(), 0.0, -heading.cos());
                    dust.0.push((i, at - (dir * VEHICLE_REAR).as_dvec3(), dir, speed));
                }
                (at, heading)
            }
            // Each unit stands at its own heading (golden-angle spread), on the hills.
            None => {
                let flat = map_point(u.x as f64 + 0.5, u.y as f64 + 0.5, 0.0);
                let at =
                    flat + DVec3::Y * hills.map_or(0.0, |h| h.ground_m(flat.x, -flat.z) as f64);
                (at, (i as f32 * 2.399_963).rem_euclid(std::f32::consts::TAU))
            }
        };
        pos.0 = at;
        drawn.0[i] = (at, heading);
        let on_deck = u.fine.is_some()
            && u.kind.supply()
            && theater.as_ref().is_some_and(|t| {
                let m = u.metres();
                t.roads.deck_height(m[0], m[1], VEHICLE_DECK_REACH).is_some()
            });
        tf.rotation =
            if on_deck || ship { Quat::from_rotation_y(-heading) } else { on_slope(at, heading) };
        vis.set_if_neq(if u.gone { Visibility::Hidden } else { Visibility::Inherited });
        if let Some(mut s) = state {
            s.0[1] = u.destroyed as i16;
            if ship || u.kind.radar_sam() || u.kind.sam_battery() {
                // (These models have lights of their own, as the scenery's.)
                let on = (lights && !u.destroyed) as i16;
                (s.0[10], s.0[11]) = (on, on);
            }
            if ship {
                s.0[UNDER_WAY_SLOT] = under_way as i16;
                continue;
            }
            // A missile launcher's erector is fixed along its hull (no turret).
            s.0[AAA_TURRET_SLOT] =
                if u.kind.missile_launcher() { 0 } else { bam16(u.aim_az - heading) };
            // A missile battery's launcher fires at a fixed elevation.
            let el = u.kind.battery_launcher().map_or(u.aim_el, |b| b.elevation());
            s.0[AAA_GUN_SLOT] = bam16(-el);
            // A missile launcher: its missiles gone off the erector.
            if let Some(er) = stealth_sim::strike_missiles::erector(u.kind) {
                s.0[LAUNCHER_FIRED_SLOT] = (er.missiles.len() as i32 - u.rounds).max(0) as i16;
            }
            // A Chaparral: the missiles gone off its rails.
            if u.kind.sam_vehicle() {
                let full = stealth_sim::station::gun_rounds(u.kind);
                s.0[LAUNCHER_FIRED_SLOT] = (full - u.rounds).max(0) as i16;
            }
        }
    }

    // The sandbag walls round the dug-in units, on the ground and its slope.
    let positions = defensive_positions(units);
    if av.positions.len() < positions.len() {
        let file = library.load(&server, "aaa");
        while av.positions.len() < positions.len() {
            let Some(e) = spawn_model(&mut commands, &assets, &file, POSITION_MODEL, false) else {
                break;
            };
            commands.entity(e).insert(crate::models::LodRange(AAA_LOD_RANGE));
            av.positions.push(e);
        }
    }
    for (k, &e) in av.positions.iter().enumerate() {
        let Ok((mut pos, mut tf, _, mut vis)) = q.get_mut(e) else { continue };
        let Some(&(x, y, r, first)) = positions.get(k) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let flat = map_point(x, y, 0.0);
        pos.0 = flat + DVec3::Y * ground(flat);
        // The way in at a heading of its own (golden-angle spread like the units').
        let heading = (first as f32 * 2.399_963 + 1.0).rem_euclid(std::f32::consts::TAU);
        tf.rotation = on_slope(pos.0, heading);
        let across = (r / POSITION_WALL_M) as f32;
        tf.scale = AIRCRAFT_MODEL_SCALE as f32 * Vec3::new(across, 1.0, across);
        vis.set_if_neq(Visibility::Inherited);
    }

    // The fleet's Phalanx mounts, their guns at the threat they fight.
    let naval = sim.naval();
    let surfaced = &sim.asw().surfaced;
    if av.mounts.len() < naval.mounts.len() || av.subs.len() < surfaced.len() {
        let file = library.load(&server, "aaa");
        while av.mounts.len() < naval.mounts.len() {
            let on_carrier = sim
                .objects()
                .get(naval.mounts[av.mounts.len()].ship as usize)
                .is_some_and(|o| o.flags & stealth_sim::oflags::CARRIER != 0);
            let model = if on_carrier { PHALANX_DECK_MODEL } else { PHALANX_MODEL };
            let Some(e) = spawn_model(&mut commands, &assets, &file, model, false) else {
                break;
            };
            commands.entity(e).insert(crate::models::LodRange(AAA_LOD_RANGE));
            av.mounts.push(e);
        }
        while av.subs.len() < surfaced.len() {
            let Some(e) = spawn_model(&mut commands, &assets, &file, SUB_MODEL, false) else {
                break;
            };
            commands.entity(e).insert(crate::models::LodRange(AAA_LOD_RANGE));
            av.subs.push(e);
        }
    }
    for (k, &e) in av.mounts.iter().enumerate() {
        let Ok((mut pos, mut tf, state, mut vis)) = q.get_mut(e) else { continue };
        let Some(m) = naval.mounts.get(k) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let gone = sim
            .objects()
            .get(m.ship as usize)
            .is_none_or(|o| o.flags & stealth_sim::oflags::DESTROYED != 0);
        pos.0 = aaa_point(m.at);
        tf.rotation = Quat::from_rotation_y(-m.out);
        vis.set_if_neq(if gone { Visibility::Hidden } else { Visibility::Inherited });
        if let Some(mut s) = state {
            s.0[AAA_TURRET_SLOT] = bam16(m.az - m.out);
            s.0[AAA_GUN_SLOT] = bam16(-m.el);
        }
    }
    // A submarine on the surface: its hull and fin, sinking out of sight as it dives.
    for (k, &e) in av.subs.iter().enumerate() {
        let Ok((mut pos, mut tf, _, mut vis)) = q.get_mut(e) else { continue };
        let Some(s) = surfaced.get(k) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        pos.0 = aaa_point([s.at[0], s.at[1], -s.depth as f64]);
        tf.rotation = Quat::from_rotation_y(-s.heading);
        vis.set_if_neq(Visibility::Inherited);
    }

    // The paratroopers: falling, hanging under their canopies, standing where they landed.
    let jumpers = &sim.paradrop().jumpers;
    if av.troops.len() < jumpers.len() {
        let file = library.load(&server, "aaa");
        while av.troops.len() < jumpers.len() {
            let Some(man) = spawn_model(&mut commands, &assets, &file, PARATROOPER_MODEL, false)
            else {
                break;
            };
            let canopy = spawn_canopy(&mut commands, &assets);
            av.troops.push((man, canopy));
        }
    }
    for (k, &(man, canopy)) in av.troops.iter().enumerate() {
        let j = jumpers.get(k).filter(|j| j.alive || j.landed.is_none());
        if let Ok((mut pos, mut tf, _, mut vis)) = q.get_mut(man) {
            match j {
                Some(j) => {
                    pos.0 = aaa_point(j.p);
                    let h = j.v[0].atan2(j.v[1]) as f32;
                    tf.rotation = Quat::from_rotation_y(-h);
                    vis.set_if_neq(Visibility::Inherited);
                }
                None => {
                    vis.set_if_neq(Visibility::Hidden);
                }
            }
        }
        if let Ok((mut pos, mut tf, _, mut vis)) = q.get_mut(canopy) {
            match j.filter(|j| j.open() && j.landed.is_none()) {
                Some(j) => {
                    pos.0 = aaa_point(j.p);
                    let grow = ((j.t - stealth_sim::paradrop::STATIC_LINE as f32)
                        / TROOP_OPEN_SECS)
                        .clamp(0.15, 1.0);
                    tf.scale = Vec3::splat(TROOP_CANOPY * grow);
                    vis.set_if_neq(Visibility::Inherited);
                }
                None => {
                    vis.set_if_neq(Visibility::Hidden);
                }
            }
        }
    }

    // Tracers: every gun's shells (the flak's too, until they burst), also those the guns
    // fire at AI aircraft in a campaign, friendly and enemy, and the ships' Phalanx rounds.
    let shells: Vec<_> =
        sim.aaa_shells().iter().chain(sim.ai_shells()).chain(&sim.naval().shells).collect();
    let material = av
        .material
        .get_or_insert_with(|| {
            let globals = assets.palette.globals.clone();
            materials.add(PaletteMaterial {
                params: PaletteParams {
                    word: 0xFF00 | TRACER as u32,
                    flags: FLAG_LINE,
                    ..default()
                },
                globals,
                ..default()
            })
        })
        .clone();
    while av.tracers.len() < shells.len() {
        let line = spawn_tracer(&mut commands, material.clone());
        av.tracers.push(line);
    }
    let dt = 1.0 / crate::combat::FS as f64;
    let back = (1.0 - combat.alpha as f64) * dt;
    for (k, &line) in av.tracers.iter().enumerate() {
        let Ok((mut pos, mut tf, _, mut vis)) = q.get_mut(line) else { continue };
        let Some(s) = shells.get(k) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let at = |t: f64| aaa_point(std::array::from_fn(|a| s.pos[a] - s.vel[a] * t));
        let head = at(back);
        pos.0 = head;
        let streak = (at(back + TRACER_FRAMES * dt) - head).as_vec3();
        tf.rotation = Quat::from_rotation_arc(Vec3::Z, streak.normalize_or(Vec3::Z));
        tf.scale = Vec3::new(1.0, 1.0, streak.length().max(0.01));
        vis.set_if_neq(Visibility::Inherited);
    }

    // The AI's missiles: the motor's glow.
    let missiles = sim.ai_missiles();
    while av.ai_missiles.len() < missiles.len() {
        let dot = spawn_dot(&mut commands, &assets, material.clone(), &[Vec3::ZERO]);
        av.ai_missiles.push(dot);
    }
    for (k, &dot) in av.ai_missiles.iter().enumerate() {
        let Ok((mut pos, _, _, mut vis)) = q.get_mut(dot) else { continue };
        let Some(m) = missiles.get(k) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        pos.0 = aaa_point(std::array::from_fn(|a| m.pos[a] - m.vel[a] * back));
        vis.set_if_neq(Visibility::Inherited);
    }

    // Those with a model of their own: the missile along its flight, its motor's flame. Each
    // keeps its model while it flies (the list's order changes as others go).
    let modelled: Vec<(u32, i32, usize)> = missiles
        .iter()
        .enumerate()
        .filter_map(|(k, m)| Some((m.id, ai_missile_model(&combat.data, m.spec)?, k)))
        .collect();
    for slot in av.missile_models.iter_mut() {
        if slot.0.is_some_and(|id| !modelled.iter().any(|m| m.0 == id)) {
            slot.0 = None;
        }
    }
    for &(id, model, _) in &modelled {
        if av.missile_models.iter().any(|s| s.0 == Some(id)) {
            continue;
        }
        if let Some(spare) = av.missile_models.iter_mut().find(|s| s.0.is_none() && s.1 == model) {
            spare.0 = Some(id);
            continue;
        }
        let file = library.load(&server, model_file(model));
        if let Some(e) = spawn_model(&mut commands, &assets, &file, model, false) {
            av.missile_models.push((Some(id), model, e));
        }
    }
    for &(id, _, e) in &av.missile_models {
        let Ok((mut pos, mut tf, state, mut vis)) = q.get_mut(e) else { continue };
        let Some(m) = id.and_then(|id| modelled.iter().find(|m| m.0 == id)).map(|m| &missiles[m.2])
        else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        pos.0 = aaa_point(std::array::from_fn(|a| m.pos[a] - m.vel[a] * back));
        // The model's nose is its -z; a missile going straight up has no heading to keep.
        let dir =
            Vec3::new(m.vel[0] as f32, m.vel[2] as f32, -m.vel[1] as f32).normalize_or(Vec3::Y);
        let up = if dir.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
        tf.rotation = Transform::IDENTITY.looking_to(dir, up).rotation;
        vis.set_if_neq(Visibility::Inherited);
        if let Some(mut s) = state {
            let burning = m.flight.is_none_or(|f| f.motor_visible()) as i16;
            if s.0[14] != burning {
                s.0[14] = burning;
            }
        }
    }
}

/// The model an AI missile of type `spec` is drawn with besides its motor's glow: the missile
/// table's model when it is one of the stores' or the missiles' own (the Chaparral's MIM-72,
/// the ships' Standard missiles, the enemy fighters' R-77); none for the rest, which share the
/// classic missile shapes (models 1, 10, 11, 12 and 15) and stay a glow.
pub(crate) fn ai_missile_model(data: &stealth_sim::SimData, spec: i32) -> Option<i32> {
    let model = data.missile(spec).model as i32;
    (model >= 50 || model == R77_MODEL).then_some(model)
}

/// The R-77's own model (tools/models/stores.py `r77`, in the old unused aircraft.glb slot).
const R77_MODEL: i32 = 41;

/// A camera-facing dot of constant screen size (a parent carrying the position).
pub(crate) fn spawn_dot(
    commands: &mut Commands,
    assets: &ModelAssets,
    material: Handle<PaletteMaterial>,
    offsets: &[Vec3],
) -> Entity {
    spawn_dot_scaled(commands, assets, material, offsets, 0)
}

/// [`spawn_dot`] with more mesh tag bits (`dot_size_tenths`, `TAG_DOT_FAR`).
pub(crate) fn spawn_dot_scaled(
    commands: &mut Commands,
    assets: &ModelAssets,
    material: Handle<PaletteMaterial>,
    offsets: &[Vec3],
    tag: u32,
) -> Entity {
    let parent = commands
        .spawn((SimObject, WorldPos::default(), Transform::default(), Visibility::Hidden))
        .id();
    for &o in offsets {
        let dot = commands
            .spawn((
                crate::dots::DotLight::bundle(
                    o,
                    &assets.dots,
                    mesh_tag(LEVEL_AIRCRAFT, 0, true) | tag,
                ),
                MeshMaterial3d(material.clone()),
            ))
            .id();
        commands.entity(parent).add_child(dot);
    }
    parent
}

/// A spotting dot on an aircraft model, so it can be seen far away without its lights (the
/// shader drops it once the model is big enough to make out); its look is set by `spot_look`.
pub(crate) fn spawn_spot_dot(
    commands: &mut Commands,
    assets: &ModelAssets,
    aircraft: Entity,
    metres: f32,
) -> SpotDot {
    let tag = mesh_tag(LEVEL_AIRCRAFT, 0, true) | spot_size(metres);
    let dot = commands
        .spawn((crate::dots::DotLight::bundle(Vec3::ZERO, &assets.dots, tag), Visibility::Hidden))
        .id();
    commands.entity(aircraft).add_child(dot);
    (dot, SPOT_OFF)
}

/// Gives a spotting dot its look (`SPOT`, `SPOT_NIGHT` or hidden: `SPOT_OFF`) when it changes.
pub(crate) fn spot_look(
    commands: &mut Commands,
    (dot, cur): &mut SpotDot,
    look: u8,
    material: impl FnOnce(u8) -> Handle<PaletteMaterial>,
) {
    if *cur == look {
        return;
    }
    *cur = look;
    let mut d = commands.entity(*dot);
    if look == SPOT_OFF {
        d.insert(Visibility::Hidden);
    } else {
        d.insert((Visibility::Inherited, MeshMaterial3d(material(look))));
    }
}

/// Puts a round's dot and tracer line where the round is, `gap` sim frames (the last step's)
/// behind (hidden for a free slot).
fn place_tracer(
    b: &stealth_sim::Bullet,
    dot: Entity,
    line: Entity,
    alpha: f32,
    gap: f64,
    q: &mut Query<
        (&mut WorldPos, &mut Transform, Option<&mut ModelState>, &mut Visibility),
        With<SimObject>,
    >,
) {
    let fine = stealth_sim::ROUND_FINE as f64;
    let (x, y, alt) = b.map_pos();
    let step = (b.vx as f64 / (32.0 * fine), b.vy as f64 / (32.0 * fine), b.vz as f64 / fine);
    let back = (1.0 - alpha as f64) * gap;
    let head = map_point(x - step.0 * back, y - step.1 * back, alt - step.2 * back);
    let tail = map_point(
        x - step.0 * (back + TRACER_FRAMES),
        y - step.1 * (back + TRACER_FRAMES),
        alt - step.2 * (back + TRACER_FRAMES),
    );
    let streak = (tail - head).as_vec3();
    for e in [dot, line] {
        if let Ok((mut pos, mut tf, _, mut v)) = q.get_mut(e) {
            if b.x != 0 {
                pos.0 = head;
                if e == line {
                    tf.rotation = Quat::from_rotation_arc(Vec3::Z, streak.normalize_or(Vec3::Z));
                    tf.scale = Vec3::new(1.0, 1.0, streak.length().max(0.01));
                }
                v.set_if_neq(Visibility::Inherited);
            } else {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// A tracer line: a unit segment along +Z from the round, scaled to the streak.
pub(crate) fn spawn_tracer(commands: &mut Commands, material: Handle<PaletteMaterial>) -> Entity {
    let e = commands
        .spawn((
            SimObject,
            WorldPos::default(),
            Transform::default(),
            Visibility::Hidden,
            MeshMaterial3d(material),
            bevy::mesh::MeshTag(mesh_tag(LEVEL_AIRCRAFT, 0, true)),
            bevy::light::NotShadowCaster,
            bevy::camera::visibility::NoFrustumCulling,
        ))
        .id();
    commands.queue(move |world: &mut World| {
        let mut mesh = Mesh::new(
            bevy::mesh::PrimitiveTopology::LineList,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![Vec3::ZERO, Vec3::Z]);
        let h = world.resource_mut::<Assets<Mesh>>().add(mesh);
        if let Ok(mut ent) = world.get_entity_mut(e) {
            ent.insert(Mesh3d(h));
        }
    });
    e
}

/// The parachute canopy over the pilot (origin at their feet, metres): a round canopy of 24
/// gores in two colours, open underneath, and the suspension lines down to the risers above
/// the pilot's head.
pub(crate) fn spawn_canopy(commands: &mut Commands, assets: &ModelAssets) -> Entity {
    spawn_canopy_in(commands, &assets.palette, CANOPY_COLOURS)
}

/// [`spawn_canopy`] with its gores in `colours`.
pub(crate) fn spawn_canopy_in(
    commands: &mut Commands,
    palette: &crate::palette::Palette,
    colours: [u8; 2],
) -> Entity {
    const GORES: usize = 24;
    const RISERS: f32 = CANOPY_RISERS;
    const SKIRT: (f32, f32) = (3.4, 8.6);
    const CROWN: f32 = 2.6;
    // Rings from the skirt up to the apex vent: (radius, height).
    let rings: Vec<(f32, f32)> = [0.0f32, 25.0, 50.0, 70.0, 85.0]
        .iter()
        .map(|d| (SKIRT.0 * d.to_radians().cos(), SKIRT.1 + CROWN * d.to_radians().sin()))
        .collect();
    let point = |(r, h): (f32, f32), k: usize| {
        let a = k as f32 / GORES as f32 * std::f32::consts::TAU;
        Vec3::new(r * a.cos(), h, r * a.sin())
    };
    let mut gores = [Vec::new(), Vec::new()];
    for k in 0..GORES {
        let tris = &mut gores[k % 2];
        for w in rings.windows(2) {
            let (a, b, c, d) =
                (point(w[0], k), point(w[0], k + 1), point(w[1], k + 1), point(w[1], k));
            // Both sides: it is seen from below as much as from outside.
            for q in [[a, c, b, a, d, c], [a, b, c, a, c, d]] {
                tris.extend_from_slice(&q);
            }
        }
    }
    let lines: Vec<Vec3> =
        (0..GORES).flat_map(|k| [Vec3::Y * RISERS, point(rings[0], k)]).collect();
    let root = commands
        .spawn((SimObject, WorldPos::default(), Transform::default(), Visibility::Hidden))
        .id();
    let parts = [
        (
            bevy::mesh::PrimitiveTopology::TriangleList,
            std::mem::take(&mut gores[0]),
            palette.material(colours[0]),
        ),
        (
            bevy::mesh::PrimitiveTopology::TriangleList,
            std::mem::take(&mut gores[1]),
            palette.material(colours[1]),
        ),
        (bevy::mesh::PrimitiveTopology::LineList, lines, palette.line_material(CANOPY_LINES)),
    ];
    for (topology, positions, material) in parts {
        let part = commands
            .spawn((
                Transform::default(),
                MeshMaterial3d(material),
                bevy::mesh::MeshTag(mesh_tag(LEVEL_AIRCRAFT, 0, false)),
                bevy::light::NotShadowCaster,
            ))
            .id();
        commands.entity(root).add_child(part);
        commands.queue(move |world: &mut World| {
            let mut mesh = Mesh::new(topology, bevy::asset::RenderAssetUsages::RENDER_WORLD);
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            let h = world.resource_mut::<Assets<Mesh>>().add(mesh);
            if let Ok(mut e) = world.get_entity_mut(part) {
                e.insert(Mesh3d(h));
            }
        });
    }
    root
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_objects(
    mut commands: Commands,
    combat: Res<Combat>,
    mut vis: ResMut<SimVisuals>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    time: Res<Time>,
    mut q: Query<
        (&mut WorldPos, &mut Transform, Option<&mut ModelState>, &mut Visibility),
        With<SimObject>,
    >,
    mut explosions: ResMut<crate::explosions::Explosions>,
    mut landing_lights: crate::landing_lights::Lights,
    landing: Res<crate::landing_lights::LandingAssets>,
    sea: (Option<Res<crate::world::Theater>>, Res<crate::sea::Decks>),
) {
    let (theater, deck_motion) = sea;
    let decks = theater.as_deref().map_or(&[][..], |t| &t.decks[..]);
    let vis = &mut *vis;
    let sim = &combat.sim;
    let alpha = combat.alpha;
    let lights = assets.palette.lights_on();
    let globals = assets.palette.globals.clone();
    let dt = time.delta_secs();

    // --- aircraft
    let mut seen = HashSet::new();
    for (i, u, model) in sim.active_aircraft() {
        let model = aircraft_model(model);
        // Just shot down in the air: its model goes on with the falling wreck.
        let w = sim.wreck();
        if u.flags & fflags::DESTROYED != 0
            && w.alt > 0
            && (w.x, w.y) == (u.x, u.y)
            && vis.falling.as_ref().is_none_or(|f| f.wreck != (w.x, w.y))
            && let Some((e, ..)) = vis.aircraft.remove(&i)
        {
            let prev = combat.prev_flights.get(i);
            let (east, north, alt) = unit_position(prev, &u, alpha);
            let pos = wu_to_bevy(east, north, alt);
            let vel3 = prev.map_or(DVec3::ZERO, |p| {
                let (e0, n0, a0) = unit_position(None, p, 1.0);
                let (e1, n1, a1) = unit_position(None, &u, 1.0);
                (wu_to_bevy(e1, n1, a1) - wu_to_bevy(e0, n0, a0)) * crate::combat::FS as f64
            });
            let vel3 = if vel3.length() < 1000.0 { vel3 } else { DVec3::ZERO };
            let vel = DVec3::new(vel3.x, 0.0, vel3.z);
            explosions.breakups.push(crate::explosions::Breakup {
                pos,
                vel: vel3.as_vec3(),
                size: aircraft_size(model),
            });
            let rot = q.get(e).map_or(Quat::IDENTITY, |(_, tf, ..)| tf.rotation);
            if let Some(old) = vis.falling.take() {
                commands.entity(old.entity).try_despawn();
            }
            vis.falling = Some(Falling {
                entity: e,
                wreck: (w.x, w.y),
                alt: w.alt as f64,
                offset: pos - map_point(w.x as f64 + 0.5, w.y as f64 + 0.5, w.alt as f64),
                vel: if vel.length() < 1000.0 { vel } else { DVec3::ZERO },
                rot,
                t: 0.0,
            });
        }
        if u.flags & fflags::DESTROYED != 0 || (u.wx == 0 && u.wy == 0) {
            continue;
        }
        let friendly = sim.friendly_unit(i, u.spec);
        let key = (model, friendly);
        if vis.aircraft.get(&i).is_some_and(|&(_, k, ..)| k != key)
            && let Some((e, ..)) = vis.aircraft.remove(&i)
        {
            commands.entity(e).try_despawn();
        }
        if let std::collections::hash_map::Entry::Vacant(slot) = vis.aircraft.entry(i) {
            let file = library.load(&server, model_file(model));
            let Some(e) = spawn_model(&mut commands, &assets, &file, model, friendly) else {
                continue;
            };
            commands.entity(e).insert((
                crate::camera::Observable::Flight(i),
                crate::livery::Wearer::side(crate::model_files::node_of(model), friendly),
            ));
            // Fixed-wing aircraft (and strike missiles, the drones the size of one) leave a
            // wake low over the water; helicopters' rotors stir it instead.
            if !helicopter_model(model) {
                let half_span = if model >= REMAKE_MODELS { 2.5 } else { 6.0 };
                commands.entity(e).insert(crate::rotor_blur::WaterWake(half_span));
            }
            if friendly {
                commands.entity(e).insert(crate::models::LodRange(FRIENDLY_LOD_RANGE));
            }
            let helicopter = helicopter_model(model);
            let metres = if helicopter {
                SPOT_HELICOPTER_METRES
            } else if model >= REMAKE_MODELS {
                SPOT_DRONE_METRES
            } else {
                SPOT_METRES
            };
            let dot = spawn_spot_dot(&mut commands, &assets, e, metres);
            let scale = AIRCRAFT_MODEL_SCALE as f32;
            let at = crate::aircraft::landing_light(model);
            let landing =
                crate::landing_lights::spawn(&mut commands, &landing, e, at, scale, helicopter);
            slot.insert((e, key, dot, landing));
        }
        seen.insert(i);
        let nav = sim.aircraft_lights(i);
        let look = if nav {
            SPOT_OFF
        } else if lights {
            SPOT_NIGHT
        } else {
            SPOT
        };
        let Some((e, _, dot, landing)) = vis.aircraft.get_mut(&i) else { continue };
        let e = *e;
        // A helicopter has no gear to go by: its landing lights go with its position lights.
        let helicopter = helicopter_model(model);
        let on = if helicopter { nav } else { sim.aircraft_landing_lights(i) };
        crate::landing_lights::set(&mut landing_lights, *landing, on);
        spot_look(&mut commands, dot, look, |c| {
            solid_material(&mut vis.materials, &mut materials, &globals, c)
        });
        let prev = combat.prev_flights.get(i);
        let (east, north, alt) = unit_position(prev, &u, alpha);
        let rot = attitude(u.heading, u.pitch, u.bank);
        let rot = prev.map_or(rot, |p| attitude(p.heading, p.pitch, p.bank).slerp(rot, alpha));
        if let Ok((mut pos, mut tf, state, _)) = q.get_mut(e) {
            pos.0 = wu_to_bevy(east, north, alt);
            // The sim holds aircraft on the ground (and on a deck) 12 units over it: those with a
            // gear stand on their wheels, eased down over the end of a landing.
            if let Some(depth) = crate::aircraft::gear_depth(model) {
                let settle =
                    if u.speed == 0 { 1.0 } else { (1.0 - (alt - 12.0) / 48.0).clamp(0.0, 1.0) };
                pos.0.y -= settle * (12.0 * crate::world::WU - depth as f64);
            }
            // On a carrier's deck it rides the sea with it.
            let rot = match crate::sea::on_deck(decks, &deck_motion.motion, pos.0) {
                Some((lift, tilt)) => {
                    pos.0.y += lift;
                    tilt * rot
                }
                None => rot,
            };
            tf.rotation = rot;
            if let Some(mut s) = state {
                // Slots 5 (gear down: on the ground, taking off, landing), 12 (nav lights), 13
                // (gear up), 14 (models 1/10/15) and 18-20 (anti-collision lights, with the nav
                // lights near home airfields).
                let special = matches!(model, 1 | 10 | 15);
                let intact = !special && u.flags & fflags::DESTROYED == 0;
                let gear = stealth_sim::lights::gear_down(&u);
                let [s18, s19, s20] =
                    anticollision(time.elapsed_secs(), (i as f32 * 0.618).fract(), nav);
                // A strike missile: its motor's flame (slot 14) and its booster dropped (15).
                let (flame, dropped) = match sim.strike_missile_motor(i) {
                    Some((motor, booster)) => (motor, !booster),
                    None => (special, false),
                };
                let v = [
                    (5, (intact && gear) as i16),
                    (10, lights as i16),
                    (11, lights as i16),
                    (12, nav as i16),
                    (13, (intact && !gear) as i16),
                    (14, flame as i16),
                    (15, dropped as i16),
                    s18,
                    s19,
                    s20,
                ];
                if v.iter().any(|&(k, x)| s.0[k] != x) {
                    for (k, x) in v {
                        s.0[k] = x;
                    }
                }
                // A swing-wing model (the F-14, the Tornado) swept as its schedule puts it for
                // its speed (forward with its gear down).
                if let Some(w) = swing_wing_of(model) {
                    let knots = u.speed.max(0) as f32 * crate::world::WU as f32 / 0.514_444;
                    let at = w.scheduled(knots / AI_SOUND_KNOTS, gear);
                    let (r, l) = crate::aircraft::wing_slot_values(at, w.forward, w.back);
                    let (sr, sl) = crate::aircraft::WING_SLOTS;
                    if (s.0[sr], s.0[sl]) != (r, l) {
                        (s.0[sr], s.0[sl]) = (r, l);
                    }
                }
            }
        }
    }
    vis.aircraft.retain(|i, (e, ..)| {
        let keep = seen.contains(i);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });

    // --- projectiles (missiles, bombs, equipment)
    let projs = sim.projectiles();
    for s in 0..N_PROJ {
        let m = projs[s];
        let model = if m.ttl != 0 { projectile_model(&combat, &m) } else { -1 };
        if vis.proj[s].is_some_and(|(_, sp, _)| m.ttl == 0 || sp != m.spec)
            && let Some((e, ..)) = vis.proj[s].take()
        {
            commands.entity(e).try_despawn();
        }
        if m.ttl == 0 {
            continue;
        }
        if vis.proj[s].is_none() {
            let file = library.load(&server, model_file(model));
            let Some(e) = spawn_model(&mut commands, &assets, &file, model, false) else {
                continue;
            };
            // A dot on missiles (not on bombs / equipment), so they can be followed: the
            // rocket motor's glow, then a dark dot once it burns out.
            let mut dot = None;
            if crate::trails::is_missile(m.spec) {
                // At its tail, where its motor burns (the model's own units).
                let tail = missile_tail_m(model) / AIRCRAFT_MODEL_SCALE as f32;
                let d = commands
                    .spawn(crate::dots::DotLight::bundle(
                        tail,
                        &assets.dots,
                        mesh_tag(LEVEL_AIRCRAFT, 0, true),
                    ))
                    .id();
                commands.entity(e).add_child(d);
                dot = Some((d, 0));
            }
            vis.proj[s] = Some((e, m.spec, dot));
        }
        // The dot's look: glowing while the motor burns, then black by day, white at night.
        let look = if m.motor_visible() {
            TRACER
        } else if lights {
            COASTING_NIGHT
        } else {
            COASTING
        };
        if let Some((_, _, Some((dot, cur)))) = vis.proj[s]
            && cur != look
        {
            let material = vis.material(&mut materials, &globals, look);
            let mut d = commands.entity(dot);
            d.insert(MeshMaterial3d(material));
            if look == TRACER {
                d.insert(crate::lighting::LightEmitter {
                    color: Vec3::new(1.6, 0.9, 0.4),
                    range: 60.0,
                });
            } else {
                d.remove::<crate::lighting::LightEmitter>();
            }
            if let Some((_, _, Some((_, cur)))) = vis.proj[s].as_mut() {
                *cur = look;
            }
        }
        let Some((e, ..)) = vis.proj[s] else { continue };
        if let (Ok((mut pos, mut tf, _, _)), Some((p, rot))) =
            (q.get_mut(e), projectile_pose(&combat, s))
        {
            pos.0 = p;
            tf.rotation = rot;
        }
    }

    // --- countermeasure cartridges: flares and chaff fall slowly from the release point
    // (the simulation keeps them at the player's altitude, or the AI aircraft's), the decoy
    // hangs in the air.
    let view_z = sim.player().view_z as f32;
    #[allow(clippy::type_complexity)]
    let live: Vec<((usize, usize), (i32, i32, i32), f32)> = sim
        .countermeasures()
        .iter()
        .enumerate()
        .filter(|(_, c)| c.ttl > 0)
        .map(|(k, c)| ((usize::MAX, k), (c.x, c.y, c.kind), view_z))
        .chain(sim.ai_countermeasures().map(|(i, k, c)| ((i, k), (c.x, c.y, c.kind), c.alt as f32)))
        // The other pilots' (released at their altitude when first seen).
        .chain(sim.remote_pilots().into_iter().filter(|p| p.id != sim.active_pilot()).flat_map(
            |p| {
                let alt = p.view.view_z as f32;
                p.cms.into_iter().enumerate().filter(|(_, c)| c.ttl > 0).map(move |(k, c)| {
                    ((usize::MAX - 1 - p.id as usize, k), (c.x, c.y, c.kind), alt)
                })
            },
        ))
        .collect();
    vis.cms.retain(|id, v| {
        let keep = live.iter().any(|(k, key, _)| k == id && *key == v.key);
        if !keep {
            commands.entity(v.entity).try_despawn();
        }
        keep
    });
    for &(id, key, alt) in &live {
        let (x, y, kind) = key;
        if !vis.cms.contains_key(&id) {
            let (colour, offsets): (u8, Vec<Vec3>) = match kind {
                1 => (FLARE, vec![Vec3::ZERO]),
                2 => (
                    CHAFF,
                    vec![
                        Vec3::ZERO,
                        Vec3::new(6.0, 2.0, 3.0),
                        Vec3::new(-5.0, -3.0, 4.0),
                        Vec3::new(2.0, 4.0, -6.0),
                    ],
                ),
                _ => (DECOY, vec![Vec3::ZERO]),
            };
            let material = vis.materials.get(&colour).cloned().unwrap_or_else(|| {
                let h = materials.add(PaletteMaterial {
                    params: PaletteParams {
                        word: 0xFF00 | colour as u32,
                        flags: FLAG_LINE,
                        ..default()
                    },
                    globals: globals.clone(),
                    ..default()
                });
                vis.materials.insert(colour, h.clone());
                h
            });
            let entity = spawn_dot(&mut commands, &assets, material, &offsets);
            if kind == 1 {
                commands.entity(entity).insert(crate::lighting::LightEmitter {
                    color: Vec3::new(2.0, 1.8, 1.4),
                    range: 150.0,
                });
            }
            vis.cms.insert(id, Cartridge { entity, key, alt });
        }
        let Some(cart) = vis.cms.get_mut(&id) else { continue };
        let fall = match kind {
            1 => 60.0,
            2 => 15.0,
            _ => 0.0,
        };
        cart.alt = (cart.alt - fall * dt).max(0.0);
        if let Ok((mut pos, _, _, mut v)) = q.get_mut(cart.entity) {
            pos.0 = map_point(x as f64 + 0.5, y as f64 + 0.5, cart.alt as f64);
            *v = Visibility::Inherited;
        }
    }

    // --- gun rounds: a bright line along the path of each round (tracers), drawn one sim
    // frame behind like everything else
    let (bullets, n) = sim.bullets();
    if vis.bullets.len() != bullets.len() {
        for &(dot, line) in &vis.bullets {
            commands.entity(dot).try_despawn();
            commands.entity(line).try_despawn();
        }
        vis.bullets.clear();
    }
    while vis.bullets.len() < bullets.len() {
        let colour = if vis.bullets.len() < n { TRACER } else { ENEMY_TRACER };
        let material = vis.material(&mut materials, &globals, colour);
        let dot =
            spawn_dot_scaled(&mut commands, &assets, material.clone(), &[Vec3::ZERO], TAG_DOT_FAR);
        let line = spawn_tracer(&mut commands, material);
        vis.bullets.push((dot, line));
    }
    for (k, (b, &(dot, line))) in bullets.iter().zip(&vis.bullets).enumerate() {
        // The own rounds at his pace, the enemy's with the world.
        let (a, gap) =
            if k < n { (combat.own_alpha, 1.0) } else { (alpha, combat.frame_gap as f64) };
        place_tracer(b, dot, line, a, gap, &mut q);
        // The sim starts a turret's rounds under the aircraft's middle: draw them out of the
        // barrel, the shift fading out over their first metres.
        if k < n
            && b.x != 0
            && let Some((muzzle, origin)) = vis.own_gun
        {
            let shift = muzzle - origin;
            let mut head = None;
            for e in [dot, line] {
                if let Ok((mut pos, mut tf, _, _)) = q.get_mut(e) {
                    let h = *head.get_or_insert(pos.0);
                    let fade = 1.0 - ((h - origin).length() / TURRET_TRACER_FADE).min(1.0);
                    pos.0 += shift * fade;
                    // The streak's tail is nearer the gun: shifted further, it turns a little.
                    // A round just fired streaks back no further than the gun.
                    if e == line {
                        let dir = tf.rotation * Vec3::Z;
                        let back = (origin - h).as_vec3().dot(dir);
                        let len = if back >= 0.0 && fade > 0.0 {
                            tf.scale.z.min(back)
                        } else {
                            tf.scale.z
                        };
                        let tail = h + (dir * len).as_dvec3();
                        let fade_t = 1.0 - ((tail - origin).length() / TURRET_TRACER_FADE).min(1.0);
                        let streak = (tail + shift * fade_t - pos.0).as_vec3();
                        tf.rotation = Quat::from_rotation_arc(Vec3::Z, streak.normalize_or(dir));
                        tf.scale.z = streak.length().max(0.01);
                    }
                }
            }
        }
    }
    // The other pilots' rounds (theirs on the host, flown from their trigger on a client).
    let others = sim.other_rounds();
    while vis.other_bullets.len() < others.len() {
        let material = vis.material(&mut materials, &globals, FRIENDLY_TRACER);
        let dot = spawn_dot_scaled(
            &mut commands,
            &assets,
            material.clone(),
            &[Vec3::ZERO],
            dot_size_tenths(OTHER_GUN_DOT_TENTHS) | TAG_DOT_FAR,
        );
        let line = spawn_tracer(&mut commands, material);
        vis.other_bullets.push((dot, line));
    }
    let none = stealth_sim::Bullet::default();
    // A coop client flies them on by the server's frames, a few at a time.
    let gap = combat.frame_gap as f64;
    for (k, &(dot, line)) in vis.other_bullets.iter().enumerate() {
        place_tracer(others.get(k).unwrap_or(&none), dot, line, alpha, gap, &mut q);
    }

    // --- falling wreck (model 11) until it hits the ground
    let w = sim.wreck();
    // A destroyed aircraft's own model instead (while it is this wreck's).
    if vis.falling.as_ref().is_some_and(|f| w.alt <= 0 || f.wreck != (w.x, w.y))
        && let Some(f) = vis.falling.take()
    {
        let (pos, _) = f.pose(&w);
        commands.entity(f.entity).try_despawn();
        if f.wreck == (w.x, w.y) {
            let ground = map_point(w.x as f64 + 0.5, w.y as f64 + 0.5, 0.0);
            let at = DVec3::new(pos.x, ground.y, pos.z);
            explosions.pending.push((at, crate::explosions::Blast::Crash));
        }
    }
    if let Some(f) = vis.falling.as_mut() {
        f.t += dt;
        let (p, r) = f.pose(&w);
        if let Ok((mut pos, mut tf, _, _)) = q.get_mut(f.entity) {
            pos.0 = p;
            tf.rotation = r;
        }
        if let Some(e) = vis.wreck.take() {
            commands.entity(e).try_despawn();
        }
    } else if w.alt > 0 && w.x != 0 {
        if vis.wreck.is_none() {
            let file = library.load(&server, model_file(WRECK_MODEL));
            vis.wreck = spawn_model(&mut commands, &assets, &file, WRECK_MODEL, false);
        }
        if let Some(e) = vis.wreck
            && let Ok((mut pos, mut tf, _, _)) = q.get_mut(e)
        {
            pos.0 = map_point(w.x as f64 + 0.5, w.y as f64 + 0.5, w.alt as f64);
            tf.rotation =
                Quat::from_rotation_y(time.elapsed_secs() * 3.0) * Quat::from_rotation_x(-0.6);
        }
    } else if let Some(e) = vis.wreck.take() {
        commands.entity(e).try_despawn();
        explosions
            .pending
            .push((map_point(w.x as f64, w.y as f64, 0.0), crate::explosions::Blast::Crash));
    }

    // --- parachute: the pilot as a dot, the canopy over them until they land
    match sim.chute() {
        Some((x, y, alt)) => {
            if vis.chute.is_none() {
                let material = vis.material(&mut materials, &globals, CHUTE);
                vis.chute = Some(spawn_dot(&mut commands, &assets, material, &[Vec3::ZERO]));
            }
            if alt > 0 && vis.canopy.is_none() {
                vis.canopy = Some(spawn_canopy(&mut commands, &assets));
            } else if alt <= 0
                && let Some(e) = vis.canopy.take()
            {
                commands.entity(e).try_despawn();
            }
            let at = map_point(x as f64 + 0.5, y as f64 + 0.5, alt as f64);
            for e in [vis.chute, vis.canopy].into_iter().flatten() {
                if let Ok((mut pos, _, _, mut v)) = q.get_mut(e) {
                    pos.0 = at;
                    *v = Visibility::Inherited;
                }
            }
        }
        None => {
            for e in [vis.chute.take(), vis.canopy.take()].into_iter().flatten() {
                commands.entity(e).try_despawn();
            }
        }
    }

    // --- signal flares: a red star climbing to 150 m, then sinking slowly
    for &(x, y) in &combat.signal_flares {
        let material = vis.material(&mut materials, &globals, SIGNAL_FLARE);
        let e = spawn_dot(&mut commands, &assets, material, &[Vec3::ZERO]);
        vis.signal_flares.push((e, 0.0, x, y));
    }
    vis.signal_flares.retain_mut(|(e, age, x, y)| {
        *age += dt;
        if *age > SIGNAL_FLARE_LIFE {
            commands.entity(*e).try_despawn();
            return false;
        }
        // World units: up at 60 per second to 300, then down at 5 per second.
        let alt = if *age < 5.0 { *age * 60.0 } else { 300.0 - (*age - 5.0) * 5.0 };
        if let Ok((mut pos, _, _, mut v)) = q.get_mut(*e) {
            pos.0 = map_point(*x as f64 + 0.5, *y as f64 + 0.5, alt as f64);
            v.set_if_neq(Visibility::Inherited);
        }
        commands.entity(*e).insert(crate::lighting::LightEmitter {
            color: Vec3::new(2.0, 0.2, 0.1),
            range: 400.0,
        });
        true
    });
}

fn sim_missile_model(combat: &Combat, spec: i32) -> i32 {
    combat.data.missile(spec).model as i32
}

/// The tail of a missile drawn with model `model` (its frame, m: up, and aft along +z): where
/// its motor burns, its smoke starts and its glow sits.
pub(crate) fn missile_tail_m(model: i32) -> Vec3 {
    stealth_sim::aircraft_tail_m(model).map_or(Vec3::ZERO, |[up, aft]| Vec3::new(0.0, up, aft))
}

/// The tail of the simulation's projectile in slot `s` as drawn (Bevy world).
pub(crate) fn projectile_tail(combat: &Combat, s: usize) -> Option<DVec3> {
    let m = *combat.sim.projectiles().get(s)?;
    let (pos, rot) = projectile_pose(combat, s)?;
    Some(pos + (rot * missile_tail_m(projectile_model(combat, &m))).as_dvec3())
}

/// The tail of another pilot's missile `m` drawn at `pos`, turned `rot` (Bevy world).
pub(crate) fn remote_missile_tail(
    combat: &Combat,
    m: &stealth_sim::Projectile,
    pos: DVec3,
    rot: Quat,
) -> DVec3 {
    pos + (rot * missile_tail_m(sim_missile_model(combat, m.spec))).as_dvec3()
}

/// A missile's glowing dot is hidden while the camera is this close (m): the missile's own
/// motor flame shows there, and a big flat quad in front of it does not.
const MISSILE_DOT_NEAR: f32 = 40.0;

/// Hides the missiles' dots near the camera (the missile view, a missile passing close by).
fn hide_near_missile_dots(
    vis: Res<SimVisuals>,
    camera: Query<&GlobalTransform, With<crate::camera::EyeCamera>>,
    dots: Query<&GlobalTransform, With<crate::dots::DotLight>>,
    mut visibility: Query<&mut Visibility, With<crate::dots::DotLight>>,
) {
    let Some(eye) = camera.iter().next().map(|c| c.translation()) else { return };
    for (_, _, dot) in vis.proj.iter().flatten() {
        let Some((d, _)) = *dot else { continue };
        let Ok(at) = dots.get(d) else { continue };
        let near = at.translation().distance(eye) < MISSILE_DOT_NEAR;
        if let Ok(mut v) = visibility.get_mut(d) {
            v.set_if_neq(if near { Visibility::Hidden } else { Visibility::Inherited });
        }
    }
}

/// The model of a projectile: a store that left a station its own (`stores::weapon_model`),
/// else its type's.
fn projectile_model(combat: &Combat, m: &stealth_sim::Projectile) -> i32 {
    m.station
        .and_then(|_| crate::stores::weapon_model(m.weapon))
        .unwrap_or_else(|| sim_missile_model(combat, m.spec))
}

/// Lights (slots 10/11) for the world and the own aircraft, the antenna angles (15/16) and the
/// own aircraft's (model 24) gear (5/6), brakes (7), bay doors (8), navigation (12) and
/// anti-collision lights (18-20, the AI aircraft's rule), a swing wing's sweep (21/22), the C-5's
/// flaps (29).
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
fn world_model_state(
    time: Res<Time>,
    palette: Option<Res<crate::palette::Palette>>,
    combat: Option<Res<Combat>>,
    mut globals: ResMut<ModelGlobals>,
    mut last_lights: Local<Option<bool>>,
    mut angles: Local<[f32; 2]>,
    mut gear: Local<f32>,
    mut tiles: ParamSet<(
        Query<(&TileObject, &mut ModelState)>,
        Query<(&TileObject, &mut ModelState), Added<TileObject>>,
    )>,
    mut own: Query<
        &mut ModelState,
        (Or<(With<OwnModel>, With<OwnLights>, With<crate::player::OwnPart>)>, Without<TileObject>),
    >,
    player: Query<&Aircraft, With<Player>>,
    flight: Option<Res<crate::flight::FlightConstants>>,
    settings: Res<crate::settings::Settings>,
    cues: Option<Res<crate::hud::HudCues>>,
) {
    // Slot 15 += 1152 and slot 16 += 1024 per sim frame time unit, ~15 per second.
    let dt = time.delta_secs() * crate::combat::FS as f32;
    angles[0] = (angles[0] + 1152.0 * dt).rem_euclid(65536.0);
    angles[1] = (angles[1] + 1024.0 * dt).rem_euclid(65536.0);
    let a16 = angles[1] as u16 as i16;
    globals.angles = [angles[0] as u16 as i16, a16, a16.wrapping_mul(4)];

    let Some(palette) = palette else { return };
    let lights = palette.lights_on();
    let all = *last_lights != Some(lights);
    *last_lights = Some(lights);
    let set = |t: &TileObject, s: &mut Mut<ModelState>| {
        let v = (lights && !t.destroyed) as i16;
        if s.0[10] != v || s.0[11] != v {
            s.0[10] = v;
            s.0[11] = v;
        }
    };
    if all {
        for (t, mut s) in tiles.p0().iter_mut() {
            set(t, &mut s);
        }
    } else {
        for (t, mut s) in tiles.p1().iter_mut() {
            set(t, &mut s);
        }
    }
    // In another's aircraft (his gunner): its doors and stores as he is told.
    let ridden = combat.as_ref().and_then(|c| {
        let me = c.sim.active_pilot();
        c.sim.crew_view(me).filter(|v| v.owner != me)
    });
    let door = combat.as_ref().map_or(0, |c| match ridden {
        Some(v) => {
            c.sim.remote_pilots().iter().find(|p| p.id == v.owner).map_or(0, |p| p.door_anim.min(2))
        }
        None => c.sim.bay_door_anim(),
    }) as i16;
    // The RAH-66's doors show what is left on them (slots 23 left, 24 right): 0 Hellfires,
    // 1 Stingers, 2 none, 3 a Sidearm.
    let door_stores = |i: usize| {
        let bay = match ridden {
            Some(v) => v.stores.get(i).map(|&(w, n)| (w as i32, n as i32)),
            None => combat.as_ref().and_then(|c| c.sim.bays().0.get(i).copied()),
        };
        bay.map_or(2, |(w, n)| {
            if n <= 0 || w < 0 {
                2
            } else if w == crate::loadout::STINGER as i32 {
                1
            } else if w == crate::loadout::SIDEARM as i32 {
                3
            } else {
                0
            }
        })
    };
    let (left_stores, right_stores) = (door_stores(0), door_stores(1));
    // The OH-58D's pylons and what is left on them (slots 26 left, 27 right); in another's, his
    // as his gunner is told.
    let pylons = combat.as_ref().map_or([0; 2], |c| {
        let me = c.sim.active_pilot();
        match c.sim.crew_view(me).filter(|v| v.owner != me) {
            Some(v) => {
                let bays: Vec<(i32, i32)> =
                    v.stores.iter().map(|&(w, n)| (w as i32, n as i32)).collect();
                c.sim.pylon_looks(&bays)
            }
            None => c.sim.pylon_looks(c.sim.bays().0),
        }
    });
    let (left_pylon, right_pylon) = crate::aircraft::PYLON_SLOTS;
    // The F-35C's wing pylons (slot 26) when they are loaded.
    let pylons = if settings.aircraft == crate::aircraft::AircraftKind::F35C {
        [combat.as_ref().is_some_and(|c| c.sim.external_stores()) as u8, 0]
    } else {
        pylons
    };
    // The AH-64's stores on its stations, its chin gun and TADS as they point.
    let apache = settings.aircraft.apache().then(|| {
        // In another's: his, as his gunner is told.
        let crew = combat.as_ref().and_then(|c| {
            let me = c.sim.active_pilot();
            c.sim.crew_view(me).filter(|v| v.owner != me)
        });
        let stores = match crew {
            Some(v) => crate::aircraft::apache_store_values(
                v.stores.iter().map(|&(w, n)| (w as i32, n as i32)),
            ),
            None => crate::aircraft::apache_store_values(
                combat.as_ref().map_or(&[][..], |c| c.sim.bays().0).iter().copied(),
            ),
        };
        let (az, el) = cues.as_ref().and_then(|c| c.chin_gun).unwrap_or((0.0, 0.0));
        let gun = crate::aircraft::apache_gun_values(az, el);
        let tads = cues.as_ref().and_then(|c| c.tads_azimuth).unwrap_or(0.0);
        (stores, gun, crate::aircraft::apache_gun_values(tads, 0.0).0)
    });
    // The HMMWV's turret and M2 where the gunner points them, its wheels rolling.
    let humvee = settings.aircraft.humvee().then(|| {
        let (az, el) = cues.as_ref().and_then(|c| c.chin_gun).unwrap_or((0.0, 0.0));
        crate::aircraft::humvee_turret_values(az, el)
    });
    // The MH-60R's MAD body towed, its dipping sonar down (the crew's: his in another's).
    let seahawk_sensors = settings.aircraft.seahawk().then(|| {
        combat.as_ref().map_or((0, 0), |c| {
            let me = c.sim.active_pilot();
            let owner = c.sim.crew_view(me).map_or(me, |v| v.owner);
            seahawk_sensor_values(&c.sim, owner)
        })
    });
    // The MH-60R's stores (in another's: his, as his crew is told).
    let seahawk = settings.aircraft.seahawk().then(|| {
        let crew = combat.as_ref().and_then(|c| {
            let me = c.sim.active_pilot();
            c.sim.crew_view(me).filter(|v| v.owner != me)
        });
        match crew {
            Some(v) => crate::aircraft::seahawk_store_values(
                v.stores.iter().map(|&(w, n)| (w as i32, n as i32)),
            ),
            None => crate::aircraft::seahawk_store_values(
                combat.as_ref().map_or(&[][..], |c| c.sim.bays().0).iter().copied(),
            ),
        }
    });
    let Ok(a) = player.single() else { return };
    // Gear position counts 0 (up) .. 3 (down), one step per ~0.2 s (key 6).
    let target = if a.gear_down { 3.0 } else { 0.0 };
    let step = time.delta_secs() * 5.0;
    *gear = if *gear < target { (*gear + step).min(target) } else { (*gear - step).max(target) };
    let c072 = gear.floor() as i16;
    let brakes = (a.velocity != 0.0 && a.on_ground && a.brakes) as i16;
    let nav = combat.as_ref().is_some_and(|c| c.sim.player_lights());
    let [s18, s19, s20] = anticollision(time.elapsed_secs(), 0.0, nav);
    // A helicopter's rotors turn with its rotor speed: its angle less the global spin added to
    // every model's.
    let rotor = flight.as_ref().is_some_and(|k| k.heli.is_some()).then(|| {
        let bam = (a.rotor_angle() / std::f32::consts::TAU * 65536.0) as i32 as u16 as i16;
        bam.wrapping_sub(globals.angles[2])
    });
    // A swing wing's outer wings, swept as the flight model has them.
    let wings = flight
        .as_ref()
        .and_then(|k| k.aero.swing_wing)
        .map(|w| crate::aircraft::wing_slot_values(a.wing_sweep, w.forward, w.back));
    // Vectored thrust: the nozzles as far down as the flight model has them.
    let nozzle = flight
        .as_ref()
        .and_then(|k| k.aero.vtol)
        .map(|_| crate::aircraft::nozzle_slot_value(a.nozzle));
    // The C-5's flaps, as far down as the flight model has them.
    let flaps = (settings.aircraft == crate::aircraft::AircraftKind::C5).then(|| {
        crate::aircraft::flap_slot_value(a.flap_extension() * crate::aircraft::C5_FLAP_ANGLE)
    });
    for mut s in &mut own {
        if let Some(f) = flaps
            && s.0[crate::aircraft::FLAP_SLOT] != f
        {
            s.0[crate::aircraft::FLAP_SLOT] = f;
        }
        if let Some(r) = rotor {
            s.0[17] = r;
        }
        if let Some(n) = nozzle
            && s.0[crate::aircraft::NOZZLE_SLOT] != n
        {
            s.0[crate::aircraft::NOZZLE_SLOT] = n;
        }
        if let Some((r, l)) = wings {
            let (sr, sl) = crate::aircraft::WING_SLOTS;
            if (s.0[sr], s.0[sl]) != (r, l) {
                (s.0[sr], s.0[sl]) = (r, l);
            }
        }
        let mut v = vec![
            (5, (c072 != 0) as i16),
            (6, c072 - 1),
            (7, brakes),
            (8, door),
            (10, lights as i16),
            (11, lights as i16),
            (12, nav as i16),
            s18,
            s19,
            s20,
            (23, left_stores),
            (24, right_stores),
            (crate::stores::STORES_SLOT, 1),
            (left_pylon, pylons[0] as i16),
            (right_pylon, pylons[1] as i16),
        ];
        if let Some((stores, (gun_az, gun_el), tads)) = apache {
            v.retain(|&(k, _)| !crate::aircraft::APACHE_STORE_SLOTS.contains(&k));
            v.extend(crate::aircraft::APACHE_STORE_SLOTS.into_iter().zip(stores));
            let (az, el) = crate::aircraft::APACHE_GUN_SLOTS;
            v.extend([(az, gun_az), (el, gun_el), (crate::aircraft::APACHE_TADS_SLOT, tads)]);
        }
        if let Some((turret, gun)) = humvee {
            let wheels = (a.wheel_angle() / std::f32::consts::TAU * 65536.0) as i32 as u16 as i16;
            let (az, el) = crate::aircraft::HUMVEE_TURRET_SLOTS;
            v.extend([(az, turret), (el, gun), (crate::aircraft::HUMVEE_WHEEL_SLOT, wheels)]);
        }
        if let Some(stores) = seahawk {
            v.retain(|&(k, _)| !crate::aircraft::SEAHAWK_STORE_SLOTS.contains(&k));
            v.extend(crate::aircraft::SEAHAWK_STORE_SLOTS.into_iter().zip(stores));
        }
        if let Some((mad, dip)) = seahawk_sensors {
            v.extend([
                (crate::aircraft::SEAHAWK_MAD_SLOT, mad),
                (crate::aircraft::SEAHAWK_DIP_SLOT, dip),
            ]);
        }
        if v.iter().any(|&(k, x)| s.0[k] != x) {
            for (k, x) in v {
                s.0[k] = x;
            }
        }
    }
}

/// The own aircraft's shadow: its exterior model squashed flat on the ground under it, by
/// day below 1000 ft.
#[derive(Component)]
pub struct OwnShadow;

/// Colour of the shadow.
const SHADOW_COLOUR: u8 = 239;

#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
fn own_shadow(
    mut commands: Commands,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    player: Query<(&Aircraft, &WorldPos), (With<Player>, Without<OwnShadow>)>,
    mut shadow: Query<(&mut WorldPos, &mut Transform, &mut Visibility), With<OwnShadow>>,
    settings: Res<crate::settings::Settings>,
    view: Res<crate::camera::ViewState>,
    manning: Option<Res<crate::station::Manning>>,
    crash: Res<crate::own_crash::OwnCrash>,
) {
    let Ok((a, pos)) = player.single() else { return };
    let Ok((mut spos, mut tf, mut vis)) = shadow.single_mut() else {
        let spec = settings.aircraft.spec();
        let file = library.load(&server, crate::model_files::file_of_node(spec.model));
        // The exterior model squashed flat, in the shadow colour.
        let Some(mesh) = assets.flattened(&file, &format!("{}_lod0", spec.model)) else {
            return;
        };
        let material = assets.palette.material(SHADOW_COLOUR);
        let e = commands
            .spawn((
                OwnShadow,
                SimObject,
                WorldPos::default(),
                Transform::from_scale(Vec3::splat(AIRCRAFT_MODEL_SCALE as f32)),
                Visibility::Hidden,
                MeshMaterial3d(material),
                bevy::mesh::MeshTag(
                    mesh_tag(LEVEL_AIRCRAFT, 0, false)
                        | crate::scenery::projection::tag(crate::scenery::projection::SHADOW),
                ),
                bevy::light::NotShadowCaster,
            ))
            .id();
        commands.queue(move |world: &mut World| {
            let h = world.resource_mut::<Assets<Mesh>>().add(mesh);
            if let Ok(mut e) = world.get_entity_mut(e) {
                e.insert(Mesh3d(h));
            }
        });
        return;
    };
    // With real shadows the visible own model casts its own (external views).
    let external = matches!(
        view.view,
        crate::camera::View::Chase
            | crate::camera::View::Side
            | crate::camera::View::Tactical
            | crate::camera::View::InverseTactical
            | crate::camera::View::Weapon
            | crate::camera::View::Free
            | crate::camera::View::Observe
            | crate::camera::View::FlyBy
    );
    // At an air defence console the aircraft waits unseen (`player::own_model_visibility`).
    let show = a.altitude < 1000.0
        && !assets.palette.lights_on()
        && !(settings.shadows && external)
        && !crash.wrecked()
        && !manning.as_deref().is_some_and(|m| m.console());
    vis.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    if show {
        let (e, n, _) = crate::world::bevy_to_wu(pos.0);
        spos.0 = wu_to_bevy(e, n, a.ground_altitude as f64);
        let (h, _, _) = a.euler();
        tf.rotation = Aircraft::from_euler(h, 0.0, 0.0);
    }
}

/// The other pilots' aircraft (coop) as drawn: per pilot the entity, its model, its spotting
/// dot and its muzzle flash; their weapons in flight by (pilot, slot): the model, its spec and
/// its dot with the dot's look.
#[derive(Resource, Default)]
pub struct RemoteVisuals {
    planes: HashMap<u8, (Entity, &'static str, SpotDot, Entity, Entity)>,
    missiles: HashMap<(u8, u8), RemoteMissileVisual>,
    /// The own cannon's muzzle flash, as the others see it (external views only).
    own_muzzle: Option<Entity>,
    /// Solid palette-colour materials (word 0xFF00 | index).
    materials: HashMap<u8, Handle<PaletteMaterial>>,
}

impl RemoteVisuals {
    /// Pilot `id`'s aircraft model.
    pub(crate) fn plane(&self, id: u8) -> Option<Entity> {
        self.planes.get(&id).map(|v| v.0)
    }

    /// The model of a pilot's weapon in flight (pilot, slot).
    pub(crate) fn missile(&self, key: (u8, u8)) -> Option<Entity> {
        self.missiles.get(&key).map(|v| v.0)
    }
}

/// Another pilot's weapon in flight: its model, its spec, and its dot with the dot's look.
type RemoteMissileVisual = (Entity, i32, Option<(Entity, u8)>);

/// The muzzle flash of another pilot's cannon: a glowing dot at the nose (metres ahead of the
/// aircraft's middle), seen from far away.
const MUZZLE_AHEAD: f32 = 9.0;
/// The other pilots' gun rounds and muzzle flashes are drawn this much bigger than the own
/// rounds (in tenths).
const OTHER_GUN_DOT_TENTHS: u32 = 14;

/// The muzzle flash flickers while the cannon fires: shown in this frame.
fn muzzle_flash_on(time: &Time, id: u8) -> bool {
    !((time.elapsed_secs() * 25.0) as u32 + id as u32).is_multiple_of(3)
}

/// The own cannon's muzzle flash in the external views, as the other pilots see it.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::type_complexity)]
fn own_muzzle_flash(
    mut commands: Commands,
    combat: Res<Combat>,
    mut vis: ResMut<RemoteVisuals>,
    assets: ModelAssets,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    time: Res<Time>,
    view: Res<crate::camera::ViewState>,
    settings: Res<crate::settings::Settings>,
    player: Query<(&Aircraft, &WorldPos), (With<Player>, Without<SimObject>)>,
    mut q: Query<(&mut WorldPos, &mut Visibility), With<SimObject>>,
    mut sim_vis: ResMut<SimVisuals>,
    cues: Res<crate::hud::HudCues>,
) {
    let vis = &mut *vis;
    let sim = &combat.sim;
    sim_vis.own_gun = None;
    let Ok((a, pos)) = player.single() else { return };
    // At the nose of the model as drawn (lifted off the flight model's point), or the turret:
    // the AH-64's barrel tip where its chin gun points.
    let spec = settings.aircraft.spec();
    let nose = match cues.chin_gun {
        Some((az, el)) if settings.aircraft.apache() => crate::aircraft::apache_muzzle(az, el),
        Some((az, el)) if settings.aircraft.humvee() => crate::aircraft::humvee_muzzle(az, el),
        _ => spec.muzzle.unwrap_or(Vec3::new(0.0, spec.model_lift, -MUZZLE_AHEAD)),
    };
    let muzzle = pos.0 + (a.orientation * nose).as_dvec3();
    if spec.turret && spec.muzzle.is_some() {
        // The sim's rounds leave 2 units under the aircraft's point (`Sim::gun_round`).
        let origin = pos.0 - DVec3::Y * 2.0 * stealth_sim::WU_METRES;
        sim_vis.own_gun = Some((muzzle, origin));
    }
    let e = *vis.own_muzzle.get_or_insert_with(|| {
        let globals = assets.palette.globals.clone();
        let material = solid_material(&mut vis.materials, &mut materials, &globals, TRACER);
        let e = spawn_dot_scaled(
            &mut commands,
            &assets,
            material,
            &[Vec3::ZERO],
            dot_size_tenths(OTHER_GUN_DOT_TENTHS),
        );
        commands
            .entity(e)
            .insert(crate::lighting::LightEmitter { color: Vec3::new(2.0, 1.5, 0.8), range: 80.0 });
        e
    });
    let firing = sim.gun_firing() && sim.has_gun() && !view.first_person();
    let flash = firing && muzzle_flash_on(&time, sim.active_pilot());
    if let Ok((mut wp, mut v)) = q.get_mut(e) {
        wp.0 = muzzle;
        v.set_if_neq(if flash { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Another pilot's aircraft as drawn: its middle and attitude (`net_interp::RemoteTrack`).
pub fn remote_pose(combat: &Combat, p: &stealth_sim::net::RemotePilot) -> (DVec3, Quat) {
    let s = combat.remote_track.shown(p);
    (wu_to_bevy(s.at.x, s.at.y, s.at.z), s.rot)
}

/// One of the other pilots' weapons in flight as drawn: between its last two frames.
pub fn remote_missile_pose(
    combat: &Combat,
    key: (u8, u8),
    m: &stealth_sim::Projectile,
) -> (DVec3, Quat) {
    let (x, y, z) = m.map_pos();
    let mut at = map_point(x, y, z);
    if let Some((_, p)) = combat.prev_remote.iter().find(|(k, _)| *k == key)
        && p.spec == m.spec
        && (p.x - m.x).abs() < 0x400
        && (p.y - m.y).abs() < 0x400
    {
        let (px, py, pz) = p.map_pos();
        at = map_point(px, py, pz).lerp(at, combat.alpha as f64);
    }
    let at = at + crate::combat::launch_offset(combat, key);
    (at, attitude(m.heading, m.pitch, m.roll))
}

/// The other pilots' aircraft, interpolated between the simulation's frames like the AI's,
/// their cannon's muzzle flash, and their missiles and bombs.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_remote_pilots(
    mut commands: Commands,
    combat: Res<Combat>,
    mut vis: ResMut<RemoteVisuals>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    time: Res<Time>,
    mut q: Query<(&mut WorldPos, &mut Transform, Option<&mut ModelState>), With<SimObject>>,
    mut muzzles: Query<
        &mut Visibility,
        (Without<SimObject>, Without<crate::landing_lights::LandingLight>),
    >,
    mut landing_lights: crate::landing_lights::Lights,
    landing: Res<crate::landing_lights::LandingAssets>,
    stores: Query<Option<&crate::stores::StoreLoads>>,
    manning: Option<Res<crate::station::Manning>>,
) {
    let vis = &mut *vis;
    let sim = &combat.sim;
    let lights = assets.palette.lights_on();
    let globals = assets.palette.globals.clone();
    let me = sim.active_pilot();
    // In another's AH-64's front cockpit his aircraft is the player's own model (`station`); at
    // another's AC-130's console, in its closed hold, it isn't drawn at all (its skin, guns and
    // wings round the eye cut into the booth).
    let ridden = manning.filter(|m| m.remote_gunner()).map(|m| m.unit as u8);
    let others: Vec<_> =
        sim.remote_pilots().into_iter().filter(|p| p.id != me && Some(p.id) != ridden).collect();
    vis.planes.retain(|id, (e, ..)| {
        let keep = others.iter().any(|p| p.id == *id && p.chute.is_none());
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    for p in &others {
        if p.chute.is_some() {
            continue;
        }
        let spec = crate::aircraft::AircraftKind::of_remote(p).spec();
        if vis.planes.get(&p.id).is_some_and(|v| v.1 != spec.model)
            && let Some((e, ..)) = vis.planes.remove(&p.id)
        {
            commands.entity(e).try_despawn();
        }
        if !vis.planes.contains_key(&p.id) {
            let file = library.load(&server, crate::model_files::file_of_node(spec.model));
            let Some(e) = assets.spawn(&mut commands, &file, spec.model, LEVEL_AIRCRAFT, true)
            else {
                continue;
            };
            commands.entity(e).insert((
                SimObject,
                WorldPos::default(),
                Transform::from_scale(Vec3::splat(AIRCRAFT_MODEL_SCALE as f32)),
                Visibility::Inherited,
                crate::models::LodRange(FRIENDLY_LOD_RANGE),
            ));
            let dot = spawn_spot_dot(&mut commands, &assets, e, SPOT_METRES);
            let tag = mesh_tag(LEVEL_AIRCRAFT, 0, true) | dot_size_tenths(OTHER_GUN_DOT_TENTHS);
            let nose =
                spec.muzzle.map_or(Vec3::NEG_Z * MUZZLE_AHEAD, |m| m - Vec3::Y * spec.model_lift)
                    / AIRCRAFT_MODEL_SCALE as f32;
            let material = solid_material(&mut vis.materials, &mut materials, &globals, TRACER);
            let muzzle = commands
                .spawn((
                    crate::dots::DotLight::bundle(nose, &assets.dots, tag),
                    MeshMaterial3d(material),
                    Visibility::Hidden,
                    crate::lighting::LightEmitter { color: Vec3::new(2.0, 1.5, 0.8), range: 80.0 },
                ))
                .id();
            commands.entity(e).add_child(muzzle);
            let scale = AIRCRAFT_MODEL_SCALE as f32;
            let at = crate::aircraft::landing_light(spec.model_number());
            let landing = crate::landing_lights::spawn(
                &mut commands,
                &landing,
                e,
                at,
                scale,
                spec.helicopter,
            );
            commands.entity(e).insert((
                crate::camera::Observable::Remote(p.id),
                crate::livery::Wearer::new(spec.model, crate::livery::Who::Remote(p.id)),
            ));
            if let Some(wake) =
                crate::rotor_blur::WaterWake::of(crate::aircraft::AircraftKind::of_remote(p))
            {
                commands.entity(e).insert(wake);
            }
            vis.planes.insert(p.id, (e, spec.model, dot, muzzle, landing));
        }
        let look = if lights { SPOT_NIGHT } else { SPOT };
        let Some(v) = vis.planes.get_mut(&p.id) else { continue };
        spot_look(&mut commands, &mut v.2, look, |c| {
            solid_material(&mut vis.materials, &mut materials, &globals, c)
        });
        // The muzzle flash flickers while the cannon fires.
        let firing = p.gun_firing && !p.lockheed;
        let flash = firing && muzzle_flash_on(&time, p.id);
        if let Ok(mut m) = muzzles.get_mut(v.3) {
            m.set_if_neq(if flash { Visibility::Inherited } else { Visibility::Hidden });
        }
        // Gear down (a helicopter: near a friendly airfield), not parked.
        let parked = p.on_ground && p.view.knots == 0;
        // His stores, hung on his model (`stores::hang_stores`).
        let loads = crate::stores::StoreLoads::remote(spec.model, &p.stores);
        if let Some(l) = &loads
            && stores.get(v.0).ok().flatten() != Some(l)
        {
            commands.entity(v.0).insert(l.clone());
        }
        let wanted = if spec.helicopter {
            sim.friendly_lights_at(p.view.mx, p.view.my)
        } else {
            !p.gear_up || p.on_ground
        };
        crate::landing_lights::set(&mut landing_lights, v.4, wanted && !parked);
        let (pos, rot) = remote_pose(&combat, p);
        if let Ok((mut wp, mut tf, state)) = q.get_mut(v.0) {
            wp.0 = pos + (rot * Vec3::Y * spec.model_lift).as_dvec3();
            tf.rotation = rot;
            if let Some(mut s) = state {
                // As the own model: the gear (slots 5, 6: down 3 .. up 0), the bay doors, the
                // lights.
                let gear = if p.gear_up && !p.on_ground { 0 } else { 3 };
                // (The A-6's slot 28 group is its TRIM pod, the F-14's its LANTIRN pod: on every
                // flown one, stores or not.)
                let hung = loads.is_some() || p.intruder || p.tomcat || p.aardvark;
                let v = [
                    (5, (gear != 0) as i16),
                    (6, gear - 1),
                    (8, p.door_anim.min(2) as i16),
                    (10, lights as i16),
                    (11, lights as i16),
                    (crate::stores::STORES_SLOT, hung as i16),
                ];
                if v.iter().any(|&(k, x)| s.0[k] != x) {
                    for (k, x) in v {
                        s.0[k] = x;
                    }
                }
                // A swing wing where his schedule puts it for his speed (forward with the
                // gear down: his flaps are out); the F-14's as he sweeps it (he may sweep it
                // back by hand).
                if let Some(w) = spec.swing_wing.then(|| spec.flight().aero.swing_wing).flatten() {
                    let (_, sound) = crate::flight::modern::atmosphere(p.view.alt as f32);
                    let mach = p.view.knots as f32 * 27.0 / 16.0 / sound;
                    let at = if p.tomcat || p.aardvark {
                        p.sweep as f32 / 255.0
                    } else {
                        w.scheduled(mach, !p.gear_up || p.on_ground)
                    };
                    let (r, l) = crate::aircraft::wing_slot_values(at, w.forward, w.back);
                    let (sr, sl) = crate::aircraft::WING_SLOTS;
                    if (s.0[sr], s.0[sl]) != (r, l) {
                        (s.0[sr], s.0[sl]) = (r, l);
                    }
                }
                // A C-5's flaps: down with his gear (the flaps aren't sent).
                if p.galaxy {
                    let down = !p.gear_up || p.on_ground && p.view.knots > 40;
                    let f = crate::aircraft::flap_slot_value(if down {
                        crate::aircraft::C5_FLAP_ANGLE
                    } else {
                        0.0
                    });
                    if s.0[crate::aircraft::FLAP_SLOT] != f {
                        s.0[crate::aircraft::FLAP_SLOT] = f;
                    }
                }
                // An F-35C's wing pylons when they are loaded.
                if p.lightning {
                    let (l, _) = crate::aircraft::PYLON_SLOTS;
                    let v = p.external_stores as i16;
                    if s.0[l] != v {
                        s.0[l] = v;
                    }
                }
                // His pylons and what is left on them.
                if p.kiowa {
                    let (l, r) = crate::aircraft::PYLON_SLOTS;
                    let v = (p.pylons[0] as i16, p.pylons[1] as i16);
                    if (s.0[l], s.0[r]) != v {
                        (s.0[l], s.0[r]) = v;
                    }
                }
                // An AH-64's stores, and its chin gun where it fires (else straight ahead).
                if p.apache {
                    let stations = p
                        .stores
                        .iter()
                        .map(|&(w, n)| (if w == 255 { -1 } else { w as i32 }, n as i32));
                    let stores = crate::aircraft::apache_store_values(stations);
                    let bam = |b: i32| (b as i16) as f32 / 65536.0 * std::f32::consts::TAU;
                    let (az, el) = p.gun_aim.map_or((0.0, 0.0), |(h, e)| {
                        (bam(h - p.view.heading), bam(e - p.view.pitch))
                    });
                    let (gun_az, gun_el) = crate::aircraft::apache_gun_values(az, el);
                    let (sa, se) = crate::aircraft::APACHE_GUN_SLOTS;
                    for (k, x) in crate::aircraft::APACHE_STORE_SLOTS
                        .into_iter()
                        .zip(stores)
                        .chain([(sa, gun_az), (se, gun_el)])
                    {
                        if s.0[k] != x {
                            s.0[k] = x;
                        }
                    }
                }
                // An MH-60R's stores.
                if p.seahawk {
                    let stations = p
                        .stores
                        .iter()
                        .map(|&(w, n)| (if w == 255 { -1 } else { w as i32 }, n as i32));
                    let stores = crate::aircraft::seahawk_store_values(stations);
                    let (mad, dip) = seahawk_sensor_values(sim, p.id);
                    for (k, x) in
                        crate::aircraft::SEAHAWK_STORE_SLOTS.into_iter().zip(stores).chain([
                            (crate::aircraft::SEAHAWK_MAD_SLOT, mad),
                            (crate::aircraft::SEAHAWK_DIP_SLOT, dip),
                        ])
                    {
                        if s.0[k] != x {
                            s.0[k] = x;
                        }
                    }
                }
                // His nozzles, as his flight model has them.
                if spec.vtol {
                    let n = crate::aircraft::nozzle_slot_value((p.nozzle as f32).to_radians());
                    if s.0[crate::aircraft::NOZZLE_SLOT] != n {
                        s.0[crate::aircraft::NOZZLE_SLOT] = n;
                    }
                }
            }
        }
    }
    // Their weapons in flight (the ridden aircraft's too: a gunner's missiles fly as its), with
    // a dot on the missiles like the own: the motor's glow, then black by day, white at night.
    let missiles: Vec<((u8, u8), stealth_sim::Projectile)> = sim
        .remote_pilots()
        .into_iter()
        .filter(|p| p.id != me)
        .flat_map(|p| p.missiles.iter().map(|&(s, m)| ((p.id, s), m)).collect::<Vec<_>>())
        .collect();
    vis.missiles.retain(|key, (e, spec, _)| {
        let keep = missiles.iter().any(|(k, m)| k == key && m.spec == *spec);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    for (key, m) in &missiles {
        if !vis.missiles.contains_key(key) {
            let model = projectile_model(&combat, m);
            let file = library.load(&server, model_file(model));
            let Some(e) = spawn_model(&mut commands, &assets, &file, model, true) else { break };
            let mut dot = None;
            if crate::trails::is_missile(m.spec) {
                let d = commands
                    .spawn(crate::dots::DotLight::bundle(
                        Vec3::ZERO,
                        &assets.dots,
                        mesh_tag(LEVEL_AIRCRAFT, 0, true),
                    ))
                    .id();
                commands.entity(e).add_child(d);
                dot = Some((d, 0));
            }
            vis.missiles.insert(*key, (e, m.spec, dot));
        }
        let look = if m.motor_visible() {
            TRACER
        } else if lights {
            COASTING_NIGHT
        } else {
            COASTING
        };
        let Some((e, _, dot)) = vis.missiles.get_mut(key) else { continue };
        if let Some((d, cur)) = dot
            && *cur != look
        {
            *cur = look;
            let material = solid_material(&mut vis.materials, &mut materials, &globals, look);
            let mut d = commands.entity(*d);
            d.insert(MeshMaterial3d(material));
            if look == TRACER {
                d.insert(crate::lighting::LightEmitter {
                    color: Vec3::new(1.6, 0.9, 0.4),
                    range: 60.0,
                });
            } else {
                d.remove::<crate::lighting::LightEmitter>();
            }
        }
        if let Ok((mut wp, mut tf, _)) = q.get_mut(*e) {
            let (pos, rot) = remote_missile_pose(&combat, *key, m);
            wp.0 = pos;
            tf.rotation = rot;
        }
    }
}

/// The MH-60R crew `owner`'s MAD body (1 towed) and dipping sonar (1 down) for its model.
fn seahawk_sensor_values(sim: &stealth_sim::Sim, owner: u8) -> (i16, i16) {
    sim.asw().crew(owner).map_or((0, 0), |c| (c.mad_down as i16, c.dip.wet() as i16))
}
