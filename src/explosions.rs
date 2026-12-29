//! Explosions (replacing the classic expanding balls): the fire and smoke of the big ones a
//! rolling cloud of its own (blast_cloud.rs), marched as a volume with the volumetric clouds'
//! detail or drawn as puffs, or as flat polygons (`Effects::polygon_blasts`); and a mix of
//! translucent puffs (flash, dust, small effects) drawn as one camera-facing particle batch
//! (assets/shaders/particle.wgsl),
//! and small solid meshes (sparks streaking along their flight, tumbling debris) drawn with the
//! palette material. Each impact kind of the simulation has its own recipe.
//!
//! Also turns the simulation's smoke slots (burning aircraft, the last ground kill) into rising
//! smoke puffs.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::math::DVec3;
use bevy::mesh::{
    Indices, MeshTag, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology,
};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    RenderPipelineDescriptor, SpecializedMeshPipelineError, VertexFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy_fast_clouds::{BlastCamera, BlastLevel, Blasts};
use stealth_sim::Smoke;

use crate::blast_cloud::polygons::{Facets, Polygons};
use crate::blast_cloud::{BlastCloud, Site, Sprite};
use crate::combat::{Combat, CombatSystems};
use crate::palette_material::{
    ATTRIBUTE_PALETTE_WORD, FLAG_LINE, LEVEL_AIRCRAFT, PaletteMaterial, PaletteParams, TAG_HOT,
    TAG_VERTEX_HAZE, TAG_WARM, WORD_PER_VERTEX, mesh_tag,
};
use crate::settings::AppState;
use crate::sim_render::{SimObject, map_point};
use crate::world::{FloatingOrigin, WorldPos};

const SHADER: &str = "shaders/particle.wgsl";

/// Corner (xy), radius and rotation (per vertex).
pub(crate) const ATTRIBUTE_CORNER: MeshVertexAttribute =
    MeshVertexAttribute::new("ParticleCorner", 0x7A12_0001, VertexFormat::Float32x4);
/// Linear colour and alpha (per vertex).
pub(crate) const ATTRIBUTE_COLOUR: MeshVertexAttribute =
    MeshVertexAttribute::new("ParticleColour", 0x7A12_0002, VertexFormat::Float32x4);
/// Glow and noise seed (per vertex).
pub(crate) const ATTRIBUTE_LOOK: MeshVertexAttribute =
    MeshVertexAttribute::new("ParticleLook", 0x7A12_0003, VertexFormat::Float32x2);

/// Most translucent puffs alive at once (the oldest smoke goes first).
const MAX_PUFFS: usize = 1000;
/// Most big blasts' clouds at once.
const MAX_CLOUDS: usize = 24;
/// Most solid particles alive at once.
const MAX_CHUNKS: usize = 260;
/// Gravity (m/s²).
const GRAVITY: f32 = 9.81;
/// Seconds without new sim smoke after which its emitters stop.
const SMOKE_TIMEOUT: f32 = 4.0;

pub struct ExplosionsPlugin;

impl Plugin for ExplosionsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<ParticleMaterial>::default(),
            crate::scorch::ScorchPlugin,
        ))
        .init_resource::<Explosions>()
        .init_resource::<Particles>()
        .init_resource::<TestBlast>()
        .init_resource::<VehicleDust>()
        .add_systems(OnExit(AppState::Flight), cleanup)
        .add_systems(OnExit(AppState::Menu), cleanup)
        .add_systems(
            Update,
            (scene_blasts, water_spray, simulate)
                .chain()
                .after(crate::menu_scene::ShotSet)
                .run_if(resource_exists::<crate::menu_scene::MenuScene>)
                .run_if(in_state(AppState::Menu)),
        )
        .add_systems(
            Update,
            (
                spawn_blasts.run_if(resource_exists::<Combat>),
                scene_blasts.run_if(
                    resource_exists::<crate::recordings::Playback>
                        .or_else(not(resource_exists::<Combat>)),
                ),
                test_blast,
                damage_trail.run_if(resource_exists::<Combat>),
                tyre_smoke.run_if(resource_exists::<Combat>),
                catapult_steam.run_if(resource_exists::<Combat>),
                downwash,
                water_spray,
                vehicle_dust,
                simulate,
            )
                .chain()
                .after(CombatSystems)
                .after(crate::sim_render::SimRenderSystems)
                .run_if(in_state(AppState::Flight)),
        )
        .add_systems(
            PostUpdate,
            (
                blast_cameras,
                show_clouds
                    .after(crate::world::apply_world_positions)
                    .before(bevy_fast_clouds::CloudSystems)
                    .run_if(crate::settings::world_shown),
            ),
        );
    }
}

#[derive(Asset, TypePath, Clone, Debug)]
pub struct ParticleMaterial {
    /// x: 1 for billboard clouds (`weather::billboard`), 2 with hard edges and flat shades
    /// (Pixelize), y: their haze distance (metres), z: the lightning's flash on them; zero for the
    /// explosions' puffs.
    pub params: Vec4,
    /// The puffs leave the sky's mark in the picture's alpha (`pixelize::mark_sky`): the
    /// billboard clouds, with the pixelize look on but for them.
    pub sky_mark: bool,
    globals: Handle<ShaderBuffer>,
}

/// `ParticleMaterial::sky_mark`: part of the pipeline (a blend state).
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct ParticleKey {
    sky_mark: bool,
}

impl From<&ParticleMaterial> for ParticleKey {
    fn from(m: &ParticleMaterial) -> Self {
        Self { sky_mark: m.sky_mark }
    }
}

impl ParticleMaterial {
    pub fn new(params: Vec4, globals: &Handle<ShaderBuffer>) -> Self {
        Self { params, sky_mark: false, globals: globals.clone() }
    }
}

crate::palette_material::globals_bind_group!(ParticleMaterial, params, ParticleKey);

impl Material for ParticleMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.sky_mark {
            crate::pixelize::mark_sky(descriptor);
        }
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            ATTRIBUTE_CORNER.at_shader_location(1),
            ATTRIBUTE_COLOUR.at_shader_location(2),
            ATTRIBUTE_LOOK.at_shader_location(3),
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// How heavy a round is, for its muzzle flash and the strike it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calibre {
    /// Machine guns and the 20 to 23 mm guns: a tiny puff.
    Small,
    /// 25 to 35 mm cannon: a puff of a few metres.
    Cannon,
    /// A tank's main gun: a fountain of dirt.
    Tank,
    /// The AC-130's 40 mm Bofors: a high explosive shell's sharp burst.
    Mm40,
    /// The AC-130's 105 mm howitzer: a big blast and a column of smoke.
    Mm105,
}

/// What a blast looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blast {
    /// Gun round hitting the player or the ground: sparks and a dust puff.
    GunHit,
    /// Missile or gun kill of an aircraft or ground target.
    Kill,
    /// A ground target destroyed, as big as what it was (`Wreck`).
    Destroyed(Wreck),
    /// A wreck's secondary explosion (`size`: the fireball's radius, m): its ammunition or
    /// fuel cooking off after the kill.
    Secondary(f32),
    /// Bomb or drone impact.
    Bomb,
    /// Aircraft crash, the wreck hitting the ground.
    Crash,
    /// An anti-aircraft shell bursting in the air: a flash and a black puff.
    Flak,
    /// A KS-19's 100 mm shell burst: a bigger flak puff.
    HeavyFlak,
    /// A round striking the ground: dust and clods (spray on water, a grey puff on concrete).
    Strike(Calibre),
    /// A round striking a vehicle without knocking it out: sparks.
    ArmourHit(Calibre),
    /// A vehicle's gun firing this way (Bevy world, unit): the flash, its smoke, and a tank's
    /// blast raising the dust around it.
    Muzzle(Calibre, Vec3),
    /// A gun on a moving aircraft firing this way (the AC-130's): its flash carried along at
    /// the aircraft's velocity (m/s), its smoke falling behind.
    AirMuzzle(Calibre, Vec3, Vec3),
    /// A small burst in the air: a flash and a few puffs `size` m across of the given darkness
    /// (0 black .. 1 light grey): a dispenser's skin cut away, a skeet destroying itself.
    Pop { size: f32, shade: f32 },
    /// Water thrown up from under the sea `height` m high (a sonobuoy's or torpedo's splash, a
    /// torpedo's warhead under a submarine or a ship): white puffs up a column, spray round it.
    SeaPlume { height: f32 },
    /// A gunship shell's tracer glowing on its way: one short bright puff of radius `size` (m)
    /// lasting `life` seconds, left behind each frame.
    Tracer { size: f32, life: f32 },
}

/// Explosion kind of an anti-aircraft shell burst (`Combat::explosions`; not a sim kind).
pub const FLAK: i32 = -2;
/// The KS-19's bigger one.
pub const HEAVY_FLAK: i32 = -3;
/// Strikes after which a ground object gun rounds wear down trails smoke, and seconds after
/// its last strike it goes on smoking.
const WORN_STRIKES: u8 = 3;
const WORN_SECS: f32 = 90.0;

/// Explosion kinds of a ground target's destruction by what it was (`Wreck::kind`; not sim
/// kinds): this one and the six below it (recordings keep them: new ones go at the end).
const WRECK_KIND: i32 = -100;

/// What a destroyed ground target was: how big its blast is and what follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wreck {
    /// A vehicle, a parked aircraft, a small boat.
    Vehicle,
    /// A radar or missile site's radar.
    Site,
    /// A building, a bridge, a plant: anything else.
    Structure,
    /// Ammunition, missiles, a supply dump: it goes up in many bangs.
    Ammo,
    /// Fuel and oil: a rolling fireball.
    Fuel,
    /// A ship.
    Ship,
    /// A factory, a power plant, a headquarters: a big blast, then its stores, tanks and
    /// boilers going up one after the other.
    Industry,
}

impl Wreck {
    const ALL: [Wreck; 7] = [
        Wreck::Vehicle,
        Wreck::Site,
        Wreck::Structure,
        Wreck::Ammo,
        Wreck::Fuel,
        Wreck::Ship,
        Wreck::Industry,
    ];

    /// What an object of this role (else of this type name, `vehicle`: a vehicle's) was.
    pub fn of(role: Option<stealth_mission::Role>, vehicle: bool) -> Self {
        use stealth_mission::Role::*;
        match role {
            Some(Refinery | TankFarm | OilRig | PumpingStation | ChemicalPlant) => Wreck::Fuel,
            Some(SupplyDump | SupplyDepot | SamMissile | ScudLauncher | MobileScud | SsMissile) => {
                Wreck::Ammo
            }
            Some(Carrier | Frigate | CargoShip | MissileSub | MissileBoat) => Wreck::Ship,
            Some(SamRadar | MobileSam | EarlyWarningRadar) => Wreck::Site,
            Some(Armour | ParkedAircraft | PatrolBoat | FishingBoat) => Wreck::Vehicle,
            Some(NuclearPlant | BioPlant | Headquarters | AirDefenceCommand) => Wreck::Industry,
            Some(_) => Wreck::Structure,
            None if vehicle => Wreck::Vehicle,
            None => Wreck::Structure,
        }
    }

    /// What a ground unit was, if its blast is another than a vehicle's: the campaign's
    /// strategic facilities and the ships.
    pub fn of_unit(kind: stealth_sim::aaa::GroundKind) -> Option<Self> {
        use stealth_sim::aaa::GroundKind::*;
        Some(match kind {
            DroneFactory | TankFactory | PowerPlant | Headquarters => Wreck::Industry,
            FuelDepot => Wreck::Fuel,
            AmmoDepot | Farp => Wreck::Ammo,
            k if k.ship() => Wreck::Ship,
            _ => return None,
        })
    }

    /// The radius (m) of its fireball.
    fn size(self) -> f32 {
        match self {
            Wreck::Vehicle => 12.0,
            Wreck::Site => 17.0,
            Wreck::Structure => 24.0,
            Wreck::Ammo => 28.0,
            Wreck::Fuel => 36.0,
            Wreck::Ship => 32.0,
            Wreck::Industry => 30.0,
        }
    }

    /// Its explosion kind (`Combat::explosions`).
    pub fn kind(self) -> i32 {
        WRECK_KIND - Wreck::ALL.iter().position(|&w| w == self).unwrap_or(0) as i32
    }

    fn from_kind(kind: i32) -> Option<Self> {
        Wreck::ALL.get(usize::try_from(WRECK_KIND - kind).ok()?).copied()
    }

    /// Big enough for a blast heard far off (`ShellBurst`'s 105 mm boom).
    pub fn boom(self) -> bool {
        !matches!(self, Wreck::Vehicle | Wreck::Site)
    }

    /// Its secondary explosions after the kill: seconds after it, where (m east, up and south of
    /// it), how big (fireball radius, m), never more than half its own. Strategic targets go on
    /// blowing up for some ten seconds, the first ones close together: ammunition in many small
    /// ones, fuel and industry in several from place to place; ships in a few, a site's missiles
    /// or a vehicle's ammunition (half the time) in one, a building now and then. From `seed`
    /// (the wreck's place), so every player sees the same.
    fn secondaries(self, seed: u32) -> Vec<(f32, Vec3, f32)> {
        let mut x = seed.wrapping_mul(0x9E37_79B9) | 1;
        let mut rnd = move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x >> 8) as f32 / 16_777_216.0
        };
        // (The least, how many more), when, how big, how far off, how high up.
        let ((n_lo, n_more), (t0, t1), (s0, s1), spread, high) = match self {
            Wreck::Ammo => ((5, 4), (0.6, 10.0), (6.0, 14.0), 26.0, 0.0),
            Wreck::Fuel => ((3, 3), (1.0, 10.0), (9.0, 18.0), 32.0, 6.0),
            Wreck::Industry => ((3, 3), (0.8, 9.0), (6.0, 12.0), 38.0, 12.0),
            Wreck::Ship => ((2, 2), (2.0, 10.0), (10.0, 16.0), 30.0, 0.0),
            Wreck::Site => ((1, 0), (1.0, 4.0), (6.0, 8.5), 8.0, 0.0),
            Wreck::Vehicle => ((0, 2), (1.5, 5.0), (4.0, 6.0), 2.0, 0.0),
            Wreck::Structure => ((0, 0), (1.0, 5.0), (8.0, 12.0), 12.0, 0.0),
        };
        let mut n = n_lo + (rnd() * n_more as f32) as usize;
        if self == Wreck::Structure && rnd() < 0.3 {
            n = 1;
        }
        let mut angle = rnd() * std::f32::consts::TAU;
        (0..n)
            .map(|i| {
                // Thinning out over the time; some way round from the one before.
                let k = (i as f32 + rnd()) / n as f32;
                let t = t0 + (t1 - t0) * k * k.sqrt();
                angle += std::f32::consts::TAU * (0.25 + 0.5 * rnd());
                let r = spread * (0.35 + 0.65 * rnd());
                // Every third or so up on a building or a tank.
                let y = if rnd() < 0.35 { high * rnd() } else { 0.0 };
                (t, Vec3::new(r * angle.cos(), y, r * angle.sin()), s0 + (s1 - s0) * rnd())
            })
            .collect()
    }
}

impl Blast {
    /// The simulation's explosion kind (`SimEvent::Explosion`).
    pub(crate) fn from_kind(kind: i32) -> Self {
        match kind {
            -1 => Blast::GunHit,
            0x10 => Blast::Kill,
            -6 => Blast::Bomb,
            FLAK => Blast::Flak,
            HEAVY_FLAK => Blast::HeavyFlak,
            k => Wreck::from_kind(k).map_or(Blast::Crash, Blast::Destroyed),
        }
    }
}

/// Blasts requested by other modules this frame (the falling wreck's impact), and aircraft
/// breaking up in the air.
#[derive(Resource, Default)]
pub struct Explosions {
    pub pending: Vec<(DVec3, Blast)>,
    pub breakups: Vec<Breakup>,
    /// A menu scene ended: its puffs, sparks and flashes go (`scene_blasts`).
    pub clear: bool,
}

/// An aircraft shot down in the air coming apart: pieces thrown off with its velocity
/// (Bevy world, m/s), as many and as large as its size makes them.
#[derive(Clone, Copy, Debug)]
pub struct Breakup {
    pub pos: DVec3,
    pub vel: Vec3,
    pub size: AircraftSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AircraftSize {
    Drone,
    Helicopter,
    Fighter,
    Large,
}

impl AircraftSize {
    /// Pieces and their size (m).
    fn pieces(self) -> (usize, (f32, f32)) {
        match self {
            AircraftSize::Drone => (3, (0.4, 0.9)),
            AircraftSize::Helicopter => (5, (1.0, 2.2)),
            AircraftSize::Fighter => (7, (1.2, 2.8)),
            AircraftSize::Large => (12, (2.0, 5.0)),
        }
    }
}

/// Aircraft wreckage: the speed (m/s) it falls at in the end, at the least and most, the
/// larger pieces the faster. Quadratic drag brings it there: off a jet at 250 m/s it sheds
/// most of that speed within a couple of seconds. Seconds between its smoke puffs, and seconds
/// it lies on the ground before it goes.
const WRECKAGE_FALL: (f32, f32) = (30.0, 65.0);
const WRECKAGE_SMOKE_EVERY: f32 = 0.1;
const WRECKAGE_REST: f32 = 4.0;

#[derive(Clone, Copy, PartialEq)]
enum PuffLook {
    /// Fireball: white -> yellow -> orange -> dark red, glowing.
    Fire,
    /// Short bright flash.
    Flash,
    /// Gun round impact: a short bright yellow flash.
    GunFlash,
    /// Smoke of the given darkness (0 black .. 1 light grey).
    Smoke(f32),
    /// Smoke trailing from a damaged aircraft: like `Smoke`, without the fire's glow.
    Trail(f32),
    /// A big blast's orange glare round its white core.
    Glare,
    /// Brown dust thrown up by ground impacts.
    Dust,
    /// The paler dust a big blast drives out along the ground.
    PaleDust,
    /// Darker earth thrown up by a heavy round.
    Dirt,
    /// A spark of a high energy blast's shower: a small white-hot point cooling through yellow
    /// to orange as it falls.
    Ember,
}

struct Puff {
    pos: DVec3,
    vel: Vec3,
    age: f32,
    life: f32,
    /// Radius at birth and at the end.
    size: (f32, f32),
    look: PuffLook,
    rot: f32,
    spin: f32,
    seed: f32,
    /// Velocity damping per second and upward acceleration (m/s²).
    drag: f32,
    lift: f32,
    /// Peak opacity.
    opacity: f32,
}

impl Puff {
    fn colour(&self, t: f32) -> (Vec3, f32, f32) {
        // Fade in quickly, out over the last part of the life.
        let fade_in = (self.age / 0.06).min(1.0);
        match self.look {
            PuffLook::Fire => {
                let stops = [
                    (0.0, Vec3::new(4.0, 3.6, 2.6)),
                    (0.15, Vec3::new(3.2, 2.0, 0.5)),
                    (0.4, Vec3::new(1.8, 0.6, 0.08)),
                    (0.7, Vec3::new(0.5, 0.12, 0.03)),
                    (1.0, Vec3::new(0.08, 0.06, 0.05)),
                ];
                let c = gradient(&stops, t);
                let a = self.opacity * fade_in * (1.0 - smooth(0.55, 1.0, t));
                (c, a, 1.0 - smooth(0.5, 0.95, t))
            }
            PuffLook::Flash => (Vec3::new(6.0, 5.5, 4.5), self.opacity * (1.0 - t).powi(2), 1.0),
            PuffLook::Glare => (Vec3::new(4.0, 1.9, 0.5), self.opacity * (1.0 - t).powi(2), 1.0),
            PuffLook::GunFlash => (Vec3::new(2.6, 2.1, 0.2), self.opacity * (1.0 - t * t), 1.0),
            PuffLook::Smoke(shade) => {
                let g = 0.04 + 0.32 * shade;
                // Young smoke is lit from inside by the fire.
                let warm = (1.0 - t * 8.0).max(0.0);
                let c = Vec3::splat(g) + Vec3::new(0.6, 0.25, 0.05) * warm;
                (c, self.opacity * fade_in * (1.0 - smooth(0.35, 1.0, t)), warm * 0.6)
            }
            PuffLook::Trail(shade) => (
                Vec3::splat(0.04 + 0.32 * shade),
                self.opacity * fade_in * (1.0 - smooth(0.3, 1.0, t)),
                0.0,
            ),
            PuffLook::Dust => (
                Vec3::new(0.30, 0.24, 0.17),
                self.opacity * fade_in * (1.0 - smooth(0.3, 1.0, t)),
                0.0,
            ),
            PuffLook::PaleDust => (
                Vec3::new(0.52, 0.45, 0.36),
                self.opacity * (self.age / 0.5).min(1.0) * (1.0 - smooth(0.35, 1.0, t)),
                0.0,
            ),
            PuffLook::Dirt => (
                Vec3::new(0.17, 0.13, 0.09),
                self.opacity * fade_in * (1.0 - smooth(0.4, 1.0, t)),
                0.0,
            ),
            PuffLook::Ember => {
                let stops = [
                    (0.0, Vec3::new(7.0, 5.2, 2.2)),
                    (0.12, Vec3::new(4.5, 2.3, 0.4)),
                    (0.65, Vec3::new(4.0, 1.4, 0.2)),
                    (1.0, Vec3::new(1.2, 0.25, 0.04)),
                ];
                // A little flicker as it tumbles.
                let flicker = 0.75 + 0.25 * (self.age * 37.0 + self.seed * 50.0).sin();
                let a = self.opacity * fade_in * (1.0 - smooth(0.7, 1.0, t)) * flicker;
                (gradient(&stops, t), a, 1.0)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ChunkKind {
    Spark,
    /// A gun round's spark: yellow, cooling to red.
    GunSpark,
    Debris,
    /// A large piece of a broken-up aircraft: falls to the ground trailing smoke.
    Wreckage,
}

struct Chunk {
    entity: Entity,
    kind: ChunkKind,
    pos: DVec3,
    vel: Vec3,
    rot: Quat,
    spin: Vec3,
    age: f32,
    life: f32,
    size: f32,
    /// Seconds until the next smoke puff (burning debris), negative: none.
    smoke: f32,
    /// Palette colour index drawn last (sparks cool down).
    colour: u8,
    /// Wreckage: quadratic drag (1/m), g over its falling speed squared.
    drag: f32,
}

#[derive(Resource, Default)]
pub struct Particles {
    puffs: Vec<Puff>,
    chunks: Vec<Chunk>,
    /// Hidden solid particles ready for reuse.
    free: Vec<(Entity, ChunkKind)>,
    batch: Option<(Entity, Handle<Mesh>)>,
    /// The marched blasts as puffs for the cameras making pictures (the headset's renderer).
    picture_batch: Option<(Entity, Handle<Mesh>)>,
    /// The big blasts are drawn as flat polygons (`Effects::polygon_blasts`): the fire's mesh
    /// and the smoke's.
    polygons: bool,
    fire_facets: Option<(Entity, Handle<Mesh>)>,
    smoke_facets: Option<(Entity, Handle<Mesh>)>,
    material: Option<Handle<ParticleMaterial>>,
    meshes: Option<(Handle<Mesh>, Handle<Mesh>)>,
    colours: Vec<(u8, Handle<PaletteMaterial>)>,
    /// Sim smoke: last slots seen and seconds since they changed; per-slot emitter clocks.
    smoke_state: [Smoke; 16],
    smoke_age: f32,
    smoke_clock: [f32; 16],
    /// Flash lights: entity, age, life, strength.
    lights: Vec<(Entity, f32, f32, f32)>,
    /// The damaged aircraft's trails (the player's: None, the other pilots' by id): last
    /// emitter point and the puffs owed (smoke, fire).
    trails: std::collections::HashMap<Option<u8>, (DVec3, (f32, f32))>,
    /// The big blasts' fire and smoke, and whether each is marched (else drawn as puffs).
    clouds: Vec<(BlastCloud, bool)>,
    rng: u32,
    /// Wrecks' secondary explosions to come: seconds until each, where (Bevy world), whether
    /// on the ground, its size (`Blast::Secondary`).
    secondaries: Vec<(f32, DVec3, bool, f32)>,
    /// Ground objects gun rounds struck and did not destroy (map units): strikes, seconds
    /// since the last, seconds to their next puff of smoke once hurt (`WORN_STRIKES`).
    worn: std::collections::HashMap<(i32, i32), (u8, f32, f32)>,
}

impl Particles {
    /// A wreck's secondaries to come (`Wreck::secondaries`), the same for everyone (from where
    /// it was).
    fn queue_secondaries(
        &mut self,
        pos: DVec3,
        blast: Blast,
        ground: bool,
        hill: impl Fn(DVec3) -> f64,
    ) {
        let Blast::Destroyed(w) = blast else { return };
        let (x, y) = ((pos.x / 16.0).round() as i32, (pos.z / 16.0).round() as i32);
        let seed = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663);
        for (t, at, size) in w.secondaries(seed) {
            let mut q = pos + at.as_dvec3();
            if ground {
                q.y = hill(q) + at.y as f64;
            }
            self.secondaries.push((t, q, ground, size));
        }
    }

    /// The secondaries going off within `dt` seconds.
    fn due_secondaries(&mut self, dt: f32) -> Vec<(DVec3, Blast, bool)> {
        let mut due = Vec::new();
        self.secondaries.retain_mut(|(t, at, ground, size)| {
            *t -= dt;
            if *t <= 0.0 {
                debug!("secondary {size:.0} m at {at:.0}");
                due.push((*at, Blast::Secondary(*size), *ground));
            }
            *t > 0.0
        });
        due
    }

    fn rand(&mut self) -> f32 {
        // xorshift32
        let mut x = self.rng.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand()
    }

    /// A random direction, flattened towards the upper half by `up` (0 sphere .. 1 hemisphere).
    fn dir(&mut self, up: f32) -> Vec3 {
        let z = self.range(-1.0 + up, 1.0);
        let a = self.range(0.0, std::f32::consts::TAU);
        let r = (1.0 - z * z).max(0.0).sqrt();
        Vec3::new(r * a.cos(), z, r * a.sin())
    }

    /// The big blasts whose fire is still burning (flashes.rs lights the ground by them).
    pub fn fires(&self) -> impl Iterator<Item = &BlastCloud> {
        self.clouds.iter().map(|(c, _)| c).filter(|c| c.fire() > 0.02)
    }

    /// A big blast's fire and smoke, its fireball `size` m in radius.
    fn cloud(&mut self, pos: DVec3, site: Site, size: f32) {
        if self.clouds.len() >= MAX_CLOUDS {
            // The one nearest its end goes.
            let last = |c: &(BlastCloud, bool)| c.0.fade() - 0.001 * c.0.age;
            let i = (0..self.clouds.len())
                .min_by(|&a, &b| last(&self.clouds[a]).total_cmp(&last(&self.clouds[b])));
            self.clouds.swap_remove(i.unwrap_or(0));
        }
        let seed = (self.rand() * 16_777_216.0) as u32;
        self.clouds.push((BlastCloud::new(pos, site, size, Vec3::ZERO, seed), false));
    }

    #[allow(clippy::too_many_arguments)]
    fn puff(
        &mut self,
        pos: DVec3,
        vel: Vec3,
        life: f32,
        size: (f32, f32),
        look: PuffLook,
        drag: f32,
        lift: f32,
        opacity: f32,
    ) {
        if self.puffs.len() >= MAX_PUFFS {
            // Drop the oldest smoke (relative to its life) first.
            if let Some(i) = (0..self.puffs.len()).max_by(|&a, &b| {
                let (pa, pb) = (&self.puffs[a], &self.puffs[b]);
                (pa.age / pa.life).total_cmp(&(pb.age / pb.life))
            }) {
                self.puffs.swap_remove(i);
            }
        }
        let rot = self.range(0.0, std::f32::consts::TAU);
        let spin = self.range(-0.6, 0.6);
        let seed = self.rand();
        self.puffs.push(Puff {
            pos,
            vel,
            age: 0.0,
            life,
            size,
            look,
            rot,
            spin,
            seed,
            drag,
            lift,
            opacity,
        });
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn gradient(stops: &[(f32, Vec3)], t: f32) -> Vec3 {
    for w in stops.windows(2) {
        if t <= w[1].0 {
            return w[0].1.lerp(w[1].1, (t - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    stops[stops.len() - 1].1
}

/// The menu scenes' blasts (`Explosions::pending`, on the ground where they ask; no scorch
/// marks), and at a scene's end the particles cleared.
#[allow(clippy::too_many_arguments)]
fn scene_blasts(
    mut commands: Commands,
    mut ex: ResMut<Explosions>,
    mut p: ResMut<Particles>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    palette: Res<crate::palette::Palette>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    mut booms: MessageWriter<crate::sound::ShellBurst>,
) {
    // The new scene's blasts stay.
    let pending = std::mem::take(&mut ex.pending);
    if std::mem::take(&mut ex.clear) {
        clear(&mut commands, &mut p, &mut ex);
    }
    let p = &mut *p;
    if p.rng == 0 {
        p.rng = 0x9E37_79B9 ^ (time.elapsed_secs() * 1000.0) as u32;
    }
    if p.meshes.is_none() {
        let spark = meshes.add(Cuboid::new(0.12, 0.12, 1.0));
        let debris = meshes.add(Tetrahedron::default());
        p.meshes = Some((spark, debris));
    }
    let hill = |q: DVec3| theater.as_ref().map_or(0.0, |t| t.hills.ground_m(q.x, -q.z) as f64);
    for b in std::mem::take(&mut ex.breakups) {
        breakup(&mut commands, p, &mut materials, &palette.globals, b);
    }
    let mut blasts: Vec<(DVec3, Blast, bool)> = Vec::new();
    for (pos, blast) in pending {
        let ground = pos.y <= hill(pos) + GROUND_BLAST_M;
        p.queue_secondaries(pos, blast, ground, hill);
        blasts.push((pos, blast, ground));
    }
    for due in p.due_secondaries(time.delta_secs()) {
        if let Blast::Secondary(size) = due.1 {
            booms.write(secondary_boom(due.0, size));
        }
        blasts.push(due);
    }
    for (pos, blast, ground) in blasts {
        if let Blast::Strike(calibre) = blast {
            let surface = crate::scenery::Surface::Land;
            strike(&mut commands, p, &mut materials, &palette.globals, pos, calibre, surface);
            continue;
        }
        let site = site(scenery.as_deref(), pos, blast, ground);
        spawn_blast(&mut commands, p, &mut materials, &palette.globals, pos, blast, site);
    }
}

/// A secondary's bang: a heavy one's boom, else a sharp crack.
fn secondary_boom(at: DVec3, size: f32) -> crate::sound::ShellBurst {
    let calibre = if size >= 12.0 { Calibre::Mm105 } else { Calibre::Mm40 };
    crate::sound::ShellBurst { at, calibre }
}

/// What a blast at `pos` goes off on; what burns on the water (a ship, a rig) keeps its fire.
fn site(scenery: Option<&crate::scenery::Scenery>, pos: DVec3, blast: Blast, ground: bool) -> Site {
    if !ground {
        return Site::Air;
    }
    let water = scenery.is_some_and(|s| {
        s.surface(bevy::math::DVec2::new(pos.x, -pos.z)) == crate::scenery::Surface::Water
    });
    match blast {
        _ if !water => Site::Land,
        // On the wreck's deck: no water thrown up again, no dust.
        Blast::Secondary(_) => Site::Air,
        Blast::Destroyed(_) => Site::Ship,
        _ => Site::Water,
    }
}

fn cleanup(mut commands: Commands, mut p: ResMut<Particles>, mut ex: ResMut<Explosions>) {
    clear(&mut commands, &mut p, &mut ex);
}

fn clear(commands: &mut Commands, p: &mut Particles, ex: &mut Explosions) {
    for c in &p.chunks {
        commands.entity(c.entity).try_despawn();
    }
    for &(e, _) in &p.free {
        commands.entity(e).try_despawn();
    }
    for &(e, ..) in &p.lights {
        commands.entity(e).try_despawn();
    }
    let batches = [&mut p.batch, &mut p.picture_batch, &mut p.fire_facets, &mut p.smoke_facets];
    for (e, _) in batches.into_iter().filter_map(Option::take) {
        commands.entity(e).try_despawn();
    }
    // Keep the meshes; the materials are bound to this flight's palette globals (the next
    // flight gets new ones).
    *p = Particles { meshes: p.meshes.take(), ..default() };
    ex.pending.clear();
    ex.breakups.clear();
}

/// A blast this close above the ground (metres) is on it.
const GROUND_BLAST_M: f64 = 1.0;

/// Starts this frame's blasts and the sim smoke.
#[allow(clippy::too_many_arguments)]
fn spawn_blasts(
    mut commands: Commands,
    combat: Res<Combat>,
    mut ex: ResMut<Explosions>,
    mut p: ResMut<Particles>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    palette: Res<crate::palette::Palette>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    theater: Option<Res<crate::world::Theater>>,
    mut scorch: ResMut<crate::scorch::Scorch>,
    mut booms: MessageWriter<crate::sound::ShellBurst>,
    (origin, eye): (Res<FloatingOrigin>, Query<&GlobalTransform, With<crate::camera::EyeCamera>>),
) {
    let p = &mut *p;
    // The eye (Bevy world), for how far off a gun hit is.
    let eye = eye.single().ok().map(|t| origin.origin + t.translation().as_dvec3());
    if p.rng == 0 {
        p.rng = 0x9E37_79B9 ^ (time.elapsed_secs() * 1000.0) as u32;
    }
    if p.meshes.is_none() {
        // Spark: a thin bar along +Z; debris: a small irregular chunk.
        let spark = meshes.add(Cuboid::new(0.12, 0.12, 1.0));
        let debris = meshes.add(Tetrahedron::default());
        p.meshes = Some((spark, debris));
    }
    // The rolling hills' ground (Bevy y) under a point.
    let hill = |p: DVec3| theater.as_ref().map_or(0.0, |t| t.hills.ground_m(p.x, -p.z) as f64);
    // (Requested on the ground, but for the kill of `--blast air` and the player's own crash.)
    let on_ground = |p: DVec3, b| {
        !matches!(b, Blast::Kill | Blast::Destroyed(_)) || p.y <= hill(p) + GROUND_BLAST_M
    };
    let mut blasts: Vec<(DVec3, Blast, bool)> =
        ex.pending.drain(..).map(|(pos, b)| (pos, b, on_ground(pos, b))).collect();
    for &(pos, blast, ground) in &blasts {
        p.queue_secondaries(pos, blast, ground, hill);
    }
    for &(x, y, alt, kind) in &combat.explosions {
        let mut pos = map_point(x as f64 + 0.5, y as f64 + 0.5, alt.max(0) as f64);
        let ground_y = hill(pos);
        let ground = pos.y <= ground_y + GROUND_BLAST_M;
        if ground {
            pos.y = ground_y;
        }
        let blast = Blast::from_kind(kind);
        // Gun rounds wearing an object down; destroyed, its fire takes over.
        match blast {
            Blast::GunHit if alt <= 0 => {
                let w = p.worn.entry((x, y)).or_insert((0, 0.0, 0.0));
                w.0 = w.0.saturating_add(1);
                w.1 = 0.0;
            }
            Blast::Kill | Blast::Destroyed(_) => {
                p.worn.remove(&(x, y));
            }
            _ => {}
        }
        p.queue_secondaries(pos, blast, ground, hill);
        blasts.push((pos, blast, ground));
    }
    // Rounds strike the hills or a mountain's side.
    let relief = combat.sim.relief();
    for &(x, y, calibre) in &combat.round_impacts {
        let p = map_point(x, y, 0.0);
        let ground = hill(p).max(relief.surface_m(x, y));
        blasts.push((p + DVec3::Y * ground, Blast::Strike(calibre), true));
    }
    blasts.extend(p.due_secondaries(time.delta_secs()));
    for b in std::mem::take(&mut ex.breakups) {
        breakup(&mut commands, p, &mut materials, &palette.globals, b);
    }
    for (pos, blast, ground) in blasts {
        // What it leaves on the ground (water takes none).
        let mark = match blast {
            Blast::Kill | Blast::Destroyed(_) => Some(crate::scorch::Mark::Burn),
            Blast::Bomb => Some(crate::scorch::Mark::Crater),
            Blast::Crash => Some(crate::scorch::Mark::Crash),
            Blast::Strike(Calibre::Mm105) => Some(crate::scorch::Mark::Shell),
            _ => None,
        };
        if let Some(mark) = mark
            && ground
        {
            scorch.add(pos, mark);
        }
        // A big target's blast: the heavy boom over the simulation's explosion sound.
        if let Blast::Destroyed(w) = blast
            && w.boom()
        {
            booms.write(crate::sound::ShellBurst { at: pos, calibre: Calibre::Mm105 });
        }
        // A gun round striking a target on the ground: a dark puff and a flash big enough to
        // be seen from afar (as large as a few pixels wherever the eye is).
        if blast == Blast::GunHit
            && ground
            && let Some(eye) = eye
        {
            let far = (pos.distance(eye) as f32 / 250.0).clamp(1.0, 8.0);
            let life = p.range(2.0, 3.0);
            let shade = p.range(0.05, 0.2);
            p.puff(
                pos + DVec3::Y,
                Vec3::Y * 2.0,
                life,
                (1.2 * far, 3.5 * far),
                PuffLook::Smoke(shade),
                0.5,
                0.6,
                0.8,
            );
            p.puff(
                pos + DVec3::Y * 0.5,
                Vec3::ZERO,
                0.12,
                (2.0 * far, 3.0 * far),
                PuffLook::GunFlash,
                0.0,
                0.0,
                1.0,
            );
        }
        // A wreck hitting the ground: the simulation makes no sound of it (a heavy boom).
        if blast == Blast::Crash {
            booms.write(crate::sound::ShellBurst { at: pos, calibre: Calibre::Mm105 });
        }
        if let Blast::Secondary(size) = blast {
            booms.write(secondary_boom(pos, size));
        }
        if let Blast::Strike(calibre) = blast {
            let surface = scenery.as_ref().map_or(crate::scenery::Surface::Land, |s| {
                s.surface(bevy::math::DVec2::new(pos.x, -pos.z))
            });
            strike(&mut commands, p, &mut materials, &palette.globals, pos, calibre, surface);
            continue;
        }
        let site = site(scenery.as_deref(), pos, blast, ground);
        spawn_blast(&mut commands, p, &mut materials, &palette.globals, pos, blast, site);
    }

    // Objects hurt by gun rounds trail thin smoke for a while.
    let dt_worn = time.delta_secs();
    let mut smoking = Vec::new();
    p.worn.retain(|&(x, y), (n, since, clock)| {
        *since += dt_worn;
        if *n >= WORN_STRIKES {
            *clock -= dt_worn;
            if *clock <= 0.0 {
                *clock = 0.35;
                smoking.push((x, y));
            }
        }
        *since < WORN_SECS
    });
    for (x, y) in smoking {
        let mut at = map_point(x as f64 + 0.5, y as f64 + 0.5, 0.0);
        at.y = hill(at) + 2.0;
        let shade = p.range(0.15, 0.4);
        let life = p.range(4.0, 6.0);
        let v = Vec3::Y * p.range(1.5, 3.0) + p.dir(0.0) * 0.4;
        p.puff(at, v, life, (1.5, 6.0), PuffLook::Smoke(shade), 0.3, 1.0, 0.55);
    }

    // Sim smoke slots: each live slot emits a rising dark puff every so often.
    let dt = time.delta_secs();
    let smoke = *combat.sim.smoke();
    if smoke != p.smoke_state {
        p.smoke_state = smoke;
        p.smoke_age = 0.0;
    } else {
        p.smoke_age += dt;
    }
    if p.smoke_age < SMOKE_TIMEOUT {
        for (i, s) in smoke.iter().enumerate() {
            if s.x == 0 || !(0..16).contains(&s.age) {
                continue;
            }
            p.smoke_clock[i] -= dt;
            if p.smoke_clock[i] > 0.0 {
                continue;
            }
            p.smoke_clock[i] = p.range(0.25, 0.45);
            let pos = map_point(s.x as f64 + 0.5, s.y as f64 + 0.5, s.alt as f64)
                + (p.dir(0.0) * 4.0).as_dvec3();
            let shade = p.range(0.05, 0.35);
            let r = 6.0 + 1.5 * ((s.age & 0xE) >> 1) as f32;
            let life = p.range(5.0, 8.0);
            p.puff(pos, Vec3::Y * 2.0, life, (r, r * 3.0), PuffLook::Smoke(shade), 0.3, 1.5, 0.75);
        }
    }
}

/// Rotor downwash (`Effects::vapour`): below this height (m) a helicopter's rotor whips up the
/// ground, strongest touching it; puffs a second at full strength; the ring's radius (m).
const DOWNWASH_HEIGHT: f32 = 25.0;
const DOWNWASH_RATE: f32 = 40.0;
const DOWNWASH_RADIUS: f32 = 7.0;

/// A hovering helicopter's downwash, or a V/STOL type's jet blast with its nozzles down: a ring
/// of dust thrown out over land (sand coloured in the deserts, that is the dust's colour
/// everywhere), spray over water, a faint haze over concrete.
#[allow(clippy::too_many_arguments)]
fn downwash(
    mut p: ResMut<Particles>,
    mut owed: Local<f32>,
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    player: Query<(&crate::flight::Aircraft, &crate::world::WorldPos), With<crate::flight::Player>>,
    theater: Option<Res<crate::world::Theater>>,
) {
    use crate::scenery::Surface;
    let Ok((a, pos)) = player.single() else { return };
    let wu = crate::world::WU as f32;
    let height = (a.altitude - a.ground_altitude) * wu;
    let spec = settings.aircraft.spec();
    // The rotor at speed; the nozzles pointing down at high thrust.
    let blast = if spec.vtol {
        a.nozzle.sin().max(0.0).powi(2) * ((a.thrust - 50.0) / 40.0).clamp(0.0, 1.0)
    } else {
        ((a.rotor_speed() - 0.6) / 0.4).clamp(0.0, 1.0)
    };
    let k = (1.0 - height / DOWNWASH_HEIGHT).clamp(0.0, 1.0) * blast;
    if !settings.effects.vapour || !(spec.helicopter || spec.vtol) || a.ended.is_some() || k <= 0.0
    {
        *owed = 0.0;
        return;
    }
    *owed += DOWNWASH_RATE * k * time.delta_secs();
    // The deck under the aircraft, or the ground at each puff (the rolling hills).
    let deck = a.over_deck.then_some(a.ground_altitude as f64 * crate::world::WU);
    let ground = |q: DVec3| {
        deck.unwrap_or_else(|| theater.as_ref().map_or(0.0, |t| t.hills.ground_m(q.x, -q.z) as f64))
    };
    while *owed >= 1.0 {
        *owed -= 1.0;
        let angle = p.range(0.0, std::f32::consts::TAU);
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        let r = DOWNWASH_RADIUS * p.range(0.6, 1.3);
        let flat = pos.0 + (out * r).as_dvec3();
        let here = ground(flat);
        let at = DVec3::new(flat.x, here + 0.5, flat.z);
        // Thrown out along the ground: up a slope, down one.
        let slope = (ground(flat + out.as_dvec3()) - here) as f32;
        let surface = scenery
            .as_ref()
            .map_or(Surface::Land, |s| s.surface(bevy::math::DVec2::new(at.x, -at.z)));
        let (look, opacity) = match surface {
            Surface::Water => (PuffLook::Smoke(1.0), 0.45),
            Surface::Concrete => (PuffLook::Smoke(0.8), 0.15),
            Surface::Land => (PuffLook::Dust, 0.4),
        };
        let speed = p.range(6.0, 11.0);
        let vel = out * speed + Vec3::Y * (slope * speed + p.range(0.5, 2.0));
        let life = p.range(1.0, 1.8);
        p.puff(at, vel, life, (1.5, 5.0), look, 1.5, 0.3, opacity * k);
    }
}

/// Spray off the water under aircraft low over it (`Effects::vapour`, `rotor_blur::Downwash`):
/// below these many radii (a rotor's) or half spans (a jet's) up, puffs a second at full
/// strength.
const SPRAY_ROTOR_REACH: f32 = 2.5;
const SPRAY_JET_REACH: f32 = 2.0;
const SPRAY_RATE: f32 = 50.0;

/// Spray thrown off the water by the aircraft low over it: a hovering rotor's ring of it (the
/// own helicopter's comes from `downwash`), and behind anything flying on fast (a jet, a
/// helicopter in forward flight) a rooster tail of it kicked up from the wake. All aircraft:
/// the own, the AI's, the other pilots', the menu scenes'.
fn water_spray(
    mut p: ResMut<Particles>,
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    wash: Option<Res<crate::rotor_blur::Downwash>>,
) {
    let dt = time.delta_secs();
    let Some(wash) = wash else { return };
    if !settings.effects.vapour || dt <= 0.0 {
        return;
    }
    for s in &wash.sources {
        let height = s.at.y as f32;
        let reach = if s.rotor { SPRAY_ROTOR_REACH } else { SPRAY_JET_REACH } * s.radius;
        let k = (1.0 - height / reach).clamp(0.0, 1.0);
        if k <= 0.0 {
            continue;
        }
        let flat = Vec3::new(s.vel.x, 0.0, s.vel.z);
        let speed = flat.length();
        let ring = if s.rotor && !s.own { 1.0 - smoothstep(8.0, 25.0, speed) } else { 0.0 };
        let trail = smoothstep(15.0, 80.0, speed);
        // Puffs this frame (the fraction left over by chance).
        let count = |p: &mut Particles, rate: f32| {
            let n = rate * dt;
            n.floor() as usize + (p.range(0.0, 1.0) < n.fract()) as usize
        };
        for _ in 0..count(&mut p, SPRAY_RATE * k * ring) {
            // Blown out along the water from under the rotor's tips.
            let angle = p.range(0.0, std::f32::consts::TAU);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            let at = s.at.with_y(0.5) + (out * s.radius * p.range(0.6, 1.3)).as_dvec3();
            let vel = out * p.range(6.0, 11.0) + Vec3::Y * p.range(0.5, 2.0);
            let life = p.range(1.0, 1.8);
            p.puff(at, vel, life, (1.5, 5.0), PuffLook::Smoke(1.0), 1.5, 0.3, 0.45 * k * ring);
        }
        if trail <= 0.0 {
            continue;
        }
        let fwd = flat / speed;
        let side = Vec3::new(-fwd.z, 0.0, fwd.x);
        for _ in 0..count(&mut p, SPRAY_RATE * 2.5 * k * trail) {
            // Kicked up off the wake just behind it, carried a little way along, falling back.
            let behind = p.range(0.3, 2.5) * s.radius;
            let across = p.range(-0.6, 0.6) * s.radius;
            let at = s.at.with_y(0.5) + (side * across - fwd * behind).as_dvec3();
            let vel = flat * p.range(0.15, 0.35)
                + side * across.signum() * p.range(1.0, 4.0)
                + Vec3::Y * p.range(3.0, 7.0) * (0.5 + 0.5 * k);
            let life = p.range(1.2, 2.2);
            let size = (p.range(0.8, 1.5), p.range(3.0, 5.0) + s.radius * 0.3);
            p.puff(at, vel, life, size, PuffLook::Smoke(1.0), 0.8, -2.5, 0.5 * k * trail);
        }
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The vehicles on the move this frame (`sim_render` fills it): unit index, the ground behind
/// the hull (Bevy world), the way it drives (unit, flat) and its speed (m/s).
#[derive(Resource, Default)]
pub struct VehicleDust(pub Vec<(usize, DVec3, Vec3, f32)>);

/// Metres driven per dust puff.
const DUST_SPACING: f32 = 5.0;

/// A vehicle on the move (`Effects::vapour`) raises a little dust behind it, billowing and
/// settling over a few seconds.
fn vehicle_dust(
    mut p: ResMut<Particles>,
    mut owed: Local<std::collections::HashMap<usize, f32>>,
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    dust: Res<VehicleDust>,
) {
    let dt = time.delta_secs();
    owed.retain(|k, _| dust.0.iter().any(|d| d.0 == *k));
    if !settings.effects.vapour || dt <= 0.0 {
        return;
    }
    for &(k, at, dir, speed) in &dust.0 {
        let o = owed.entry(k).or_insert(0.0);
        *o += speed * dt / DUST_SPACING;
        while *o >= 1.0 {
            *o -= 1.0;
            let across = Vec3::new(-dir.z, 0.0, dir.x) * p.range(-1.2, 1.2);
            let pos = at + (across + Vec3::Y * 0.4).as_dvec3();
            let vel =
                -dir * speed * p.range(0.05, 0.2) + across * 0.4 + Vec3::Y * p.range(0.4, 1.2);
            let life = p.range(1.8, 3.0);
            let size = (p.range(0.7, 1.1), p.range(2.2, 3.2) + speed * 0.03);
            p.puff(pos, vel, life, size, PuffLook::Dust, 0.8, 0.15, 0.25);
        }
    }
}

/// The touchdown's tyre smoke: the least ground speed for any (knots), half the main gear's
/// track and how far it stands aft of the aircraft's origin (metres).
const TYRE_SMOKE_KNOTS: f32 = 50.0;
const MAIN_GEAR: (f32, f32) = (2.0, 1.0);

/// A wheeled touchdown (`Effects::vapour`; not a helicopter's, not a slow one) puffs smoke off
/// the main wheels as they spin up: a few light grey puffs left behind on the runway, more and
/// bigger the faster the aircraft. The own aircraft's and the other pilots'.
fn tyre_smoke(
    combat: Res<Combat>,
    mut p: ResMut<Particles>,
    player: Query<(&crate::flight::Aircraft, &WorldPos), With<crate::flight::Player>>,
    k: Option<Res<crate::flight::FlightConstants>>,
    settings: Res<crate::settings::Settings>,
    // On the ground last frame: the own aircraft (None), the other pilots by id.
    mut was: Local<std::collections::HashMap<Option<u8>, bool>>,
) {
    // The main wheels (Bevy world), the aircraft's forward unit and ground speed (knots).
    let mut touched: Vec<(DVec3, Quat, f32)> = Vec::new();
    if let Ok((a, pos)) = player.single()
        && a.ended.is_none()
    {
        let before = was.insert(None, a.on_ground).unwrap_or(true);
        let heli = k.as_deref().is_some_and(|k| k.heli.is_some());
        if a.on_ground && !before && a.has_flown && !heli {
            // The model stands on its position (`AircraftSpec::model_lift` above it).
            touched.push((pos.0, a.orientation, a.velocity / 27.0));
        }
    }
    let me = combat.sim.active_pilot();
    let pilots = combat.sim.remote_pilots();
    was.retain(|id, _| id.is_none_or(|id| pilots.iter().any(|o| o.id == id)));
    for o in pilots.iter().filter(|o| o.id != me) {
        let before = was.insert(Some(o.id), o.on_ground).unwrap_or(true);
        if o.on_ground && !before && !o.helicopter && o.chute.is_none() {
            let (pos, rot) = crate::sim_render::remote_pose(&combat, o);
            touched.push((pos, rot, o.view.knots as f32));
        }
    }
    if !settings.effects.vapour {
        return;
    }
    for (at, rot, knots) in touched {
        if knots < TYRE_SMOKE_KNOTS {
            continue;
        }
        let k = ((knots - TYRE_SMOKE_KNOTS) / 100.0).clamp(0.2, 1.0);
        let forward = rot * Vec3::NEG_Z;
        let speed = knots * 0.514;
        for side in [-1.0, 1.0] {
            let wheel = at
                + (rot * Vec3::new(side * MAIN_GEAR.0, 0.0, MAIN_GEAR.1)).as_dvec3()
                // Clear of the runway's surface (its markings stand up to 0.9 m).
                + DVec3::Y * 1.2;
            for _ in 0..3 + (k * 4.0) as usize {
                // Thrown up and back off the tyre, then left behind as the aircraft rolls on
                // (a little of its speed carried along).
                let vel = forward * speed * p.range(0.1, 0.3)
                    + p.dir(0.0) * 1.5
                    + Vec3::Y * p.range(0.5, 1.5);
                let o = wheel + (forward * p.range(-3.0, 0.0)).as_dvec3();
                let life = p.range(2.0, 3.5);
                let size = (p.range(0.3, 0.6), p.range(2.0, 3.5) * (0.6 + k));
                let look = PuffLook::Trail(p.range(0.8, 0.95));
                p.puff(o, vel, life, size, look, 1.5, 0.3, 0.55);
            }
        }
    }
}

/// Steam puffs a second off each catapult's track while an aircraft is held on it for the launch.
const STEAM_RATE: f32 = 14.0;
/// Carriers farther than this from the aircraft (m) do not steam.
const STEAM_RANGE: f64 = 8000.0;

/// While an aircraft waits on a carrier's catapult (the engines running up, the shooter's
/// signal), small white puffs of steam leak from the track's groove along its length and drift
/// up (`Effects::vapour`).
fn catapult_steam(
    combat: Res<Combat>,
    mut p: ResMut<Particles>,
    time: Res<Time>,
    player: Query<(&crate::flight::Aircraft, &WorldPos), With<crate::flight::Player>>,
    theater: Option<Res<crate::world::Theater>>,
    decks: Res<crate::sea::Decks>,
    settings: Res<crate::settings::Settings>,
) {
    use stealth_sim::catapult::{CATAPULTS, Phase};
    let dt = time.delta_secs();
    if !settings.effects.vapour || dt <= 0.0 {
        return;
    }
    let Ok((own, at)) = player.single() else { return };
    let sim = &combat.sim;
    let deck_list = theater.as_deref().map_or(&[][..], |t| &t.decks[..]);
    let deck = crate::sea::DECK_WU as f64;
    for b in 0..sim.objects().len() {
        if sim.objects()[b].flags & stealth_sim::oflags::CARRIER == 0 {
            continue;
        }
        let o = sim.objects()[b];
        if map_point(o.x as f64, o.y as f64, 0.0).with_y(0.0).distance(at.0.with_y(0.0))
            > STEAM_RANGE
        {
            continue;
        }
        for cat in 0..CATAPULTS {
            let phase = crate::catapult_crew::launch_phase(sim, Some(own), b, cat);
            if !matches!(phase, Some(Phase::Tension | Phase::Shoot)) {
                continue;
            }
            let track = sim.catapult(b, cat);
            // Whole puffs this frame, the fraction by chance.
            let due = STEAM_RATE * dt;
            let n = due.floor() as usize + (p.rand() < due.fract()) as usize;
            for _ in 0..n {
                // Along the groove, from the shuttle under the aircraft to the track's end,
                // most of it near the aircraft.
                let r = p.rand();
                let (e, north) = track.along(12.0 + (track.length - 12.0) * (r * r) as f64);
                let mut pos = crate::world::wu_to_bevy(e, north, deck);
                if let Some((lift, _)) = crate::sea::on_deck(deck_list, &decks.motion, pos) {
                    pos.y += lift;
                }
                pos.y += 0.5;
                let vel = Vec3::Y * p.range(0.8, 1.8) + p.dir(0.8) * 0.6;
                let life = p.range(1.5, 3.0);
                let size = (p.range(0.5, 0.9), p.range(2.0, 3.2));
                p.puff(pos, vel, life, size, PuffLook::Trail(0.97), 1.5, 0.3, 0.6);
            }
        }
    }
}

/// Metres flown per smoke puff and per flame puff.
const SMOKE_SPACING: f32 = 4.0;
const FIRE_SPACING: f32 = 2.5;

/// The player's aircraft trails smoke once it is damaged, and flames while it is on fire. The
/// smoke puffs billow for a few seconds and fade into the long smoke ribbon
/// ([`crate::trails`]) that carries the trail on for kilometres. So do the other pilots'.
fn damage_trail(
    combat: Res<Combat>,
    mut p: ResMut<Particles>,
    time: Res<Time>,
    player: Query<(&crate::flight::Aircraft, &WorldPos), With<crate::flight::Player>>,
    settings: Res<crate::settings::Settings>,
) {
    let p = &mut *p;
    p.polygons = settings.effects.polygon_blasts;
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    // Emitter point, severity 0 (light) .. 1 (heavy), on fire.
    let mut emitters: Vec<(Option<u8>, DVec3, f32, bool)> = Vec::new();
    let d = combat.sim.damage_effects();
    if let Ok((a, pos)) = player.single()
        && d.bits != 0
        && a.ended.is_none()
    {
        let fire = d.bits & stealth_sim::dmg::FIRE != 0;
        // Severity 0 (one hit; the count starts at 2) .. 1 (eight or more).
        let sev = ((d.hits - 3) as f32 / 7.0).clamp(0.0, 1.0);
        let at = pos.0 + (a.orientation * settings.aircraft.spec().exhaust).as_dvec3();
        emitters.push((None, at, if fire { 1.0 } else { sev }, fire));
    }
    let me = combat.sim.active_pilot();
    for o in combat.sim.remote_pilots().iter().filter(|o| o.id != me) {
        if o.smoke == 0 || o.chute.is_some() {
            continue;
        }
        let (pos, rot) = crate::sim_render::remote_pose(&combat, o);
        let at =
            pos + (rot * crate::aircraft::AircraftKind::of_remote(o).spec().exhaust).as_dvec3();
        let fire = o.smoke >= 3 || o.burning;
        let heavy = if fire { 1.0 } else { [0.0, 0.1, 0.6][o.smoke as usize] };
        emitters.push((Some(o.id), at, heavy, fire));
    }
    p.trails.retain(|k, _| emitters.iter().any(|e| e.0 == *k));
    for (key, at, heavy, fire) in emitters {
        // A jump (a respawn, the floating origin) starts a new trail.
        let (last, owed) = p
            .trails
            .get(&key)
            .copied()
            .filter(|(l, _)| l.distance(at) < 400.0)
            .unwrap_or((at, (0.0, 0.0)));
        let owed = emit_damage_trail(p, last, at, dt, heavy, fire, owed);
        p.trails.insert(key, (at, owed));
    }
}

/// One aircraft's damage trail from `last` to `at` over `dt` seconds (severity `heavy`); the
/// puffs still owed after it.
fn emit_damage_trail(
    p: &mut Particles,
    last: DVec3,
    at: DVec3,
    dt: f32,
    heavy: f32,
    fire: bool,
    mut owed: (f32, f32),
) -> (f32, f32) {
    let seg = at - last;
    let vel = (seg / dt as f64).as_vec3();
    let len = seg.length() as f32;

    // Smoke: drifts in the air where it was left, growing and fading; light grey and thin at
    // first, darker and thicker with more damage or a fire.
    owed.0 += len / SMOKE_SPACING + dt * 4.0;
    let n = owed.0.floor();
    owed.0 -= n;
    for i in 0..n as usize {
        let k = (i as f64 + p.rand() as f64) / n as f64;
        let o = last + seg * k + (p.dir(0.0) * 0.6).as_dvec3();
        let shade = (0.75 - 0.7 * heavy) * p.range(0.7, 1.1);
        let life = p.range(4.0, 6.0);
        let r = 1.2 + 1.3 * heavy;
        let v = vel * 0.1 + p.dir(0.0) * 1.5;
        let opacity = 0.25 + 0.45 * heavy;
        p.puff(o, v, life, (r, r * 5.0), PuffLook::Trail(shade), 0.8, 0.3, opacity);
    }

    // Flames: short lived glowing puffs streaming back from the engines.
    if fire {
        owed.1 += len / FIRE_SPACING + dt * 30.0;
        let n = owed.1.floor();
        owed.1 -= n;
        for i in 0..n as usize {
            let k = (i as f64 + p.rand() as f64) / n as f64;
            let o = last + seg * k + (p.dir(0.0) * 0.4).as_dvec3();
            // Most of the aircraft's speed, so the flame stays close behind it.
            let v = vel * p.range(0.75, 0.9) + p.dir(0.0) * 1.5;
            let life = p.range(0.15, 0.3);
            let s = p.range(0.7, 1.2);
            p.puff(o, v, life, (s, s * 1.8), PuffLook::Fire, 1.5, 1.0, 0.85);
        }
    }
    owed
}

fn colour_material(
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    idx: u8,
) -> Handle<PaletteMaterial> {
    // Made with another palette (a new theater's): made again.
    if p.colours
        .first()
        .is_some_and(|(_, m)| !crate::palette_material::current(materials, m, globals))
    {
        p.colours.clear();
    }
    if let Some((_, m)) = p.colours.iter().find(|(c, _)| *c == idx) {
        return m.clone();
    }
    let m = materials.add(PaletteMaterial {
        params: PaletteParams { word: 0xFF00 | idx as u32, flags: FLAG_LINE, ..default() },
        globals: globals.clone(),
        ..default()
    });
    p.colours.push((idx, m.clone()));
    m
}

/// Palette colours: sparks cool from white through yellow to red, gun sparks from yellow;
/// debris is dark.
const SPARK_COLOURS: [u8; 3] = [15, 17, 41];
const GUN_SPARK_COLOURS: [u8; 3] = [17, 17, 41];
const DEBRIS_COLOURS: [u8; 2] = [5, 8];

#[allow(clippy::too_many_arguments)]
fn spawn_chunk(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    kind: ChunkKind,
    pos: DVec3,
    vel: Vec3,
    life: f32,
    size: f32,
    smoke: bool,
) {
    if p.chunks.len() >= MAX_CHUNKS {
        return;
    }
    let colour = match kind {
        ChunkKind::Spark => SPARK_COLOURS[0],
        ChunkKind::GunSpark => GUN_SPARK_COLOURS[0],
        ChunkKind::Debris | ChunkKind::Wreckage => DEBRIS_COLOURS[(p.rand() * 2.0) as usize % 2],
    };
    let material = colour_material(p, materials, globals, colour);
    let entity = match p.free.iter().position(|&(_, k)| k == kind) {
        Some(i) => {
            let (e, _) = p.free.swap_remove(i);
            commands.entity(e).insert(MeshMaterial3d(material));
            e
        }
        None => {
            let (spark, debris) = p.meshes.clone().unwrap();
            let solid = matches!(kind, ChunkKind::Debris | ChunkKind::Wreckage);
            let mesh = if solid { debris } else { spark };
            commands
                .spawn((
                    SimObject,
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    MeshTag(mesh_tag(LEVEL_AIRCRAFT, 0, true)),
                    WorldPos(pos),
                    Transform::from_scale(Vec3::ZERO),
                    Visibility::Hidden,
                    bevy::light::NotShadowCaster,
                ))
                .id()
        }
    };
    let rot = Quat::from_scaled_axis(p.dir(0.0) * p.range(0.0, 3.0));
    let spin = p.dir(0.0) * p.range(2.0, 10.0);
    let smoke = if smoke { p.range(0.0, 0.1) } else { -1.0 };
    p.chunks.push(Chunk {
        entity,
        kind,
        pos,
        vel,
        rot,
        spin,
        age: 0.0,
        life,
        size,
        smoke,
        colour,
        drag: 0.0,
    });
}

/// Embers of a high energy blast's spark shower: how many (none for a small one).
fn shower_count(blast: Blast) -> usize {
    match blast {
        Blast::Bomb => 60,
        Blast::Crash => 55,
        Blast::Destroyed(Wreck::Ammo) => 120,
        Blast::Destroyed(Wreck::Ship) => 80,
        Blast::Destroyed(Wreck::Structure) => 55,
        Blast::Destroyed(Wreck::Fuel) => 40,
        Blast::Secondary(size) => (size * 2.5) as usize,
        _ => 0,
    }
}

/// A shower of `n` bright sparks thrown out of a blast of radius `r` m at `at` (Bevy world):
/// glowing points on ballistic arcs (up and out on the ground), born over its first moment,
/// cooling as they fall.
fn spark_shower(p: &mut Particles, at: DVec3, r: f32, n: usize, ground: bool) {
    let up = if ground { 0.55 } else { 0.0 };
    for _ in 0..n {
        let v = p.dir(up) * p.range(r * 1.5, r * 4.5);
        let life = p.range(1.2, 3.2);
        let s = p.range(0.8, 1.7) * (r / 20.0).sqrt();
        p.puff(at, v, life, (s, s * 0.35), PuffLook::Ember, 0.35, -9.8, 1.0);
        // Born over the blast's first 0.3 s: a crackle, not one burst.
        let last = p.puffs.len() - 1;
        p.puffs[last].age = -p.range(0.0, 0.3);
    }
}

/// One blast's particles: on the ground debris and dust are thrown up, not around.
#[allow(clippy::too_many_arguments)]
fn spawn_blast(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    pos: DVec3,
    blast: Blast,
    site: Site,
) {
    let ground = site != Site::Air;
    // (fireball radius, sparks, debris, flash light strength)
    let (r, sparks, debris, light) = match blast {
        Blast::GunHit => (0.0, 9, 0, 0.0),
        Blast::Kill => (14.0, 28, 14, 2.5),
        Blast::Destroyed(w) => {
            let (sparks, debris, light) = match w {
                Wreck::Vehicle => (26, 16, 2.2),
                Wreck::Site => (30, 20, 2.8),
                Wreck::Structure => (30, 28, 3.0),
                Wreck::Ammo => (64, 30, 3.5),
                Wreck::Fuel => (24, 12, 4.5),
                Wreck::Ship => (36, 26, 4.0),
                Wreck::Industry => (40, 32, 3.8),
            };
            (w.size(), sparks, debris, light)
        }
        Blast::Secondary(size) => (size, 14, 6, 1.8),
        Blast::Bomb => (28.0, 40, 22, 3.5),
        Blast::Crash => (30.0, 40, 30, 3.5),
        Blast::Flak | Blast::HeavyFlak => (0.0, 0, 0, 0.0),
        Blast::Muzzle(calibre, dir) => {
            muzzle(commands, p, pos, calibre, dir, Vec3::ZERO);
            return;
        }
        Blast::AirMuzzle(calibre, dir, carry) => {
            muzzle(commands, p, pos, calibre, dir, carry);
            return;
        }
        Blast::Tracer { size, life } => {
            p.puff(pos, Vec3::ZERO, life, (size, size * 0.6), PuffLook::GunFlash, 0.0, 0.0, 1.0);
            return;
        }
        Blast::SeaPlume { height } => {
            sea_plume(p, pos, height);
            return;
        }
        Blast::Pop { size, shade } => {
            p.puff(pos, Vec3::ZERO, 0.08, (size * 0.4, size), PuffLook::Flash, 0.0, 0.0, 0.9);
            for _ in 0..4 {
                let d = p.dir(0.0);
                let o = (d * p.range(0.0, size * 0.3)).as_dvec3();
                let life = p.range(2.0, 4.0);
                let v = d * p.range(0.3, 1.5);
                let s = shade + p.range(0.0, 0.1);
                p.puff(
                    pos + o,
                    v,
                    life,
                    (size * 0.5, size * 1.6),
                    PuffLook::Trail(s),
                    0.4,
                    0.2,
                    0.8,
                );
            }
            return;
        }
        Blast::ArmourHit(calibre) => {
            armour_hit(commands, p, materials, globals, pos, calibre);
            return;
        }
        Blast::Strike(calibre) => {
            strike(commands, p, materials, globals, pos, calibre, crate::scenery::Surface::Land);
            return;
        }
    };
    let up = if ground { 0.7 } else { 0.0 };
    // Ground blasts sit on the ground (their middle a little above it).
    let centre = if ground { pos + DVec3::Y * (r as f64 * 0.4) } else { pos };

    if matches!(blast, Blast::Flak | Blast::HeavyFlak) {
        // A short flash, then a ragged black puff that hangs in the air and slowly spreads (a
        // KS-19's half as large again, with more of it).
        let (k, n) = if blast == Blast::HeavyFlak { (1.5, 9) } else { (1.0, 6) };
        p.puff(pos, Vec3::ZERO, 0.12 * k, (3.0 * k, 8.0 * k), PuffLook::Flash, 0.0, 0.0, 0.9);
        for _ in 0..n {
            let d = p.dir(0.0);
            let o = (d * p.range(0.0, 3.0 * k)).as_dvec3();
            let life = p.range(5.0, 8.0) * k.sqrt();
            let shade = p.range(0.0, 0.12);
            let v = d * p.range(0.5, 2.5) * k;
            p.puff(pos + o, v, life, (3.0 * k, 11.0 * k), PuffLook::Trail(shade), 0.4, 0.3, 0.9);
        }
        return;
    }
    if blast == Blast::GunHit {
        // A small bright yellow flash with yellow sparks.
        let at = pos + DVec3::Y * 0.5;
        for _ in 0..sparks {
            let v = p.dir(if ground { 0.5 } else { 0.0 }) * p.range(15.0, 45.0);
            let life = p.range(0.2, 0.45);
            spawn_chunk(
                commands,
                p,
                materials,
                globals,
                ChunkKind::GunSpark,
                at,
                v,
                life,
                1.2,
                false,
            );
        }
        let look = if ground { PuffLook::Dust } else { PuffLook::Smoke(0.6) };
        let life = p.range(1.2, 2.0);
        p.puff(pos, Vec3::Y * 1.5, life, (1.0, 4.0), look, 1.0, 0.5, 0.7);
        p.puff(at, Vec3::ZERO, 0.18, (6.0, 9.0), PuffLook::GunFlash, 0.0, 0.0, 1.0);
        return;
    }

    // The flash, then the rolling cloud of fire and smoke. (As polygons it brings its own flash
    // and dust, and no soft puffs go with it.)
    let soft = !p.polygons;
    if soft {
        p.puff(centre, Vec3::ZERO, 0.22, (r * 1.3, r * 2.4), PuffLook::Glare, 0.0, 0.0, 0.5);
    }
    p.cloud(pos, site, r);
    // High energy blasts throw a shower of bright sparks.
    let shower = shower_count(blast);
    if shower > 0 {
        spark_shower(p, centre, r, shower, ground);
    }
    // Sparks: fast, thin, falling streaks.
    for _ in 0..sparks {
        let v = p.dir(up * 0.6) * p.range(r * 2.5, r * 6.5);
        let life = p.range(0.5, 1.4);
        let size = p.range(1.0, 2.0);
        spawn_chunk(
            commands,
            p,
            materials,
            globals,
            ChunkKind::Spark,
            centre,
            v,
            life,
            size,
            false,
        );
    }
    // Debris: tumbling chunks thrown out on ballistic paths, some trailing smoke.
    for _ in 0..debris {
        let v =
            p.dir(up) * p.range(r * 0.8, r * 2.8) + Vec3::Y * if ground { r * 0.8 } else { 0.0 };
        let life = p.range(3.0, 6.0);
        let smoking = p.rand() < 0.35 && soft;
        let size = p.range(0.4, 1.5) * (r / 14.0).sqrt();
        spawn_chunk(
            commands,
            p,
            materials,
            globals,
            ChunkKind::Debris,
            centre,
            v,
            life,
            size,
            smoking,
        );
    }
    if site == Site::Land && soft {
        // Dust driven out along the ground: a ring, and pale patches left lying low.
        for i in 0..22 {
            let a = p.range(0.0, std::f32::consts::TAU);
            let d = Vec3::new(a.cos(), 0.02, a.sin());
            let s = r * p.range(0.22, 0.4);
            let life = p.range(5.0, 11.0);
            let out = if i < 10 { p.range(2.4, 3.4) } else { p.range(3.4, 6.5) };
            p.puff(
                pos + DVec3::Y * (s as f64 * 0.35),
                d * r * out,
                life,
                (s * 0.4, s * 1.5),
                PuffLook::PaleDust,
                1.7,
                0.05,
                0.5,
            );
        }
    }
    if light > 0.0 {
        let e = commands
            .spawn((SimObject, WorldPos(centre), Transform::default(), Visibility::Inherited))
            .id();
        p.lights.push((e, 0.0, 1.4, light));
    }
}

/// An aircraft coming apart in the air: its pieces fly on with its velocity and a little
/// more thrown out by the blast, tumbling and trailing smoke, until drag has slowed them to
/// their falling speed.
fn breakup(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    b: Breakup,
) {
    let (n, (small, large)) = b.size.pieces();
    for _ in 0..n {
        let k = p.rand();
        let size = small + (large - small) * k;
        let fall = WRECKAGE_FALL.0 + (WRECKAGE_FALL.1 - WRECKAGE_FALL.0) * k;
        let vel = b.vel + p.dir(0.0) * p.range(5.0, 25.0);
        let at = b.pos + (p.dir(0.0) * size).as_dvec3();
        // Long enough to reach the ground from any height; it ends there.
        spawn_chunk(
            commands,
            p,
            materials,
            globals,
            ChunkKind::Wreckage,
            at,
            vel,
            300.0,
            size,
            true,
        );
        let Some(c) = p.chunks.last_mut().filter(|c| c.kind == ChunkKind::Wreckage) else {
            return;
        };
        c.drag = GRAVITY / (fall * fall);
        c.spin = c.spin.normalize_or_zero() * (2.0 + 4.0 / size);
    }
}

/// A short flash light at `at` (Bevy world) of `strength`, for `life` seconds.
fn flash_light(commands: &mut Commands, p: &mut Particles, at: DVec3, strength: f32, life: f32) {
    let e =
        commands.spawn((SimObject, WorldPos(at), Transform::default(), Visibility::Inherited)).id();
    p.lights.push((e, 0.0, life, strength));
}

/// A vehicle's gun firing from `at` along `dir`: a tank's flash and fire thrown out of the
/// barrel, its blast rolling the dust out around the hull and a cloud of grey smoke; an
/// autocannon's quick flash and a wisp of smoke.
fn muzzle(
    commands: &mut Commands,
    p: &mut Particles,
    at: DVec3,
    calibre: Calibre,
    dir: Vec3,
    carry: Vec3,
) {
    match calibre {
        Calibre::Tank => {
            p.puff(at, dir * 20.0, 0.12, (1.5, 4.5), PuffLook::Flash, 0.0, 0.0, 1.0);
            for _ in 0..5 {
                let v = dir * p.range(25.0, 60.0) + p.dir(0.0) * 4.0;
                let life = p.range(0.12, 0.25);
                let o = at + (dir * p.range(0.0, 2.0)).as_dvec3();
                p.puff(o, v, life, (0.8, 2.5), PuffLook::Fire, 6.0, 0.0, 0.95);
            }
            for _ in 0..6 {
                let v = dir * p.range(6.0, 16.0) + p.dir(0.0) * 2.0;
                let life = p.range(2.5, 4.0);
                let shade = p.range(0.65, 0.85);
                p.puff(at, v, life, (1.2, 5.5), PuffLook::Trail(shade), 1.2, 0.4, 0.6);
            }
            // The blast's dust ring on the ground below the barrel.
            let ground = at - DVec3::Y * 2.2;
            for _ in 0..10 {
                let a = p.range(0.0, std::f32::consts::TAU);
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let o = ground + (out * 2.0 + dir * 3.0).as_dvec3() + DVec3::Y * 0.5;
                let v = out * p.range(6.0, 12.0) + dir * 4.0 + Vec3::Y * p.range(0.3, 1.2);
                let life = p.range(1.8, 3.0);
                p.puff(o, v, life, (1.0, 4.0), PuffLook::Dust, 1.5, 0.2, 0.45);
            }
            flash_light(commands, p, at, 1.2, 0.3);
        }
        Calibre::Cannon => {
            p.puff(at, dir * 5.0, 0.07, (0.5, 1.3), PuffLook::GunFlash, 0.0, 0.0, 1.0);
            let v = dir * p.range(3.0, 6.0);
            let life = p.range(0.8, 1.4);
            p.puff(at, v, life, (0.3, 1.6), PuffLook::Trail(0.8), 1.5, 0.3, 0.35);
            flash_light(commands, p, at, 0.3, 0.08);
        }
        Calibre::Small => {
            p.puff(at, dir * 4.0, 0.05, (0.3, 0.8), PuffLook::GunFlash, 0.0, 0.0, 1.0);
        }
        // The gunship's guns (their flash lights the fuselage: `side_guns`): the Bofors' sharp
        // flash and a few grey puffs, the howitzer's tongue of fire and a cloud of grey smoke.
        Calibre::Mm40 => {
            p.puff(at, dir * 10.0 + carry, 0.12, (1.0, 2.6), PuffLook::Flash, 0.0, 0.0, 1.0);
            for _ in 0..2 {
                let v = dir * p.range(20.0, 35.0) + carry;
                let o = at + (dir * p.range(0.0, 0.8)).as_dvec3();
                let life = p.range(0.06, 0.12);
                p.puff(o, v, life, (0.4, 1.2), PuffLook::Fire, 6.0, 0.0, 0.9);
            }
            for _ in 0..4 {
                let v = dir * p.range(4.0, 10.0) + p.dir(0.0) * 1.0 + carry * 0.7;
                let life = p.range(1.2, 2.2);
                let shade = p.range(0.35, 0.5);
                p.puff(at, v, life, (0.6, 2.8), PuffLook::Trail(shade), 2.5, 0.3, 0.55);
            }
        }
        Calibre::Mm105 => {
            p.puff(at, dir * 15.0 + carry, 0.18, (2.0, 5.5), PuffLook::Flash, 0.0, 0.0, 1.0);
            for _ in 0..6 {
                let v = dir * p.range(30.0, 70.0) + p.dir(0.0) * 4.0 + carry;
                let life = p.range(0.12, 0.25);
                let o = at + (dir * p.range(0.0, 2.0)).as_dvec3();
                p.puff(o, v, life, (0.8, 2.6), PuffLook::Fire, 6.0, 0.0, 0.95);
            }
            for _ in 0..9 {
                let v = dir * p.range(6.0, 18.0) + p.dir(0.0) * 2.5 + carry * 0.7;
                let life = p.range(2.5, 4.5);
                let shade = p.range(0.3, 0.5);
                p.puff(at, v, life, (1.2, 6.0), PuffLook::Trail(shade), 2.5, 0.4, 0.6);
            }
        }
    }
}

/// A round striking a vehicle without knocking it out: sparks off the armour, a flash, and a
/// tank round's dark smoke.
fn armour_hit(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    at: DVec3,
    calibre: Calibre,
) {
    let (sparks, flash, speed) = match calibre {
        Calibre::Tank => (16, (2.0, 4.0), (20.0, 50.0)),
        Calibre::Cannon => (6, (0.8, 1.8), (12.0, 35.0)),
        Calibre::Small => (3, (0.4, 0.9), (10.0, 25.0)),
        Calibre::Mm40 => (10, (1.2, 2.6), (15.0, 40.0)),
        Calibre::Mm105 => (24, (3.0, 7.0), (25.0, 60.0)),
    };
    for _ in 0..sparks {
        let v = p.dir(0.2) * p.range(speed.0, speed.1);
        let life = p.range(0.2, 0.5);
        spawn_chunk(commands, p, materials, globals, ChunkKind::GunSpark, at, v, life, 1.0, false);
    }
    p.puff(at, Vec3::ZERO, 0.1, flash, PuffLook::GunFlash, 0.0, 0.0, 1.0);
    if matches!(calibre, Calibre::Mm40 | Calibre::Mm105) {
        // High explosive on the armour: the burst's dust and smoke as on the ground.
        strike_burst(commands, p, materials, globals, at, calibre, true);
    }
    if matches!(calibre, Calibre::Tank | Calibre::Mm105) {
        for _ in 0..3 {
            let v = p.dir(0.6) * 1.5 + Vec3::Y;
            let life = p.range(2.5, 4.0);
            p.puff(at, v, life, (1.0, 4.0), PuffLook::Smoke(0.15), 0.6, 0.8, 0.7);
        }
        flash_light(commands, p, at, 0.8, 0.25);
    }
}

/// A round striking the ground at `at`: a machine gun's tiny puff, a cannon's puff with a few
/// clods, a tank round's fountain of dirt; spray from the water, a grey puff from concrete.
#[allow(clippy::too_many_arguments)]
fn strike(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    at: DVec3,
    calibre: Calibre,
    surface: crate::scenery::Surface,
) {
    use crate::scenery::Surface;
    let (dust, dirt) = match surface {
        Surface::Land => (PuffLook::Dust, PuffLook::Dirt),
        Surface::Concrete => (PuffLook::Smoke(0.7), PuffLook::Smoke(0.55)),
        Surface::Water => (PuffLook::Smoke(1.0), PuffLook::Smoke(1.0)),
    };
    let land = surface != Surface::Water;
    let up = at + DVec3::Y * 0.3;
    if matches!(calibre, Calibre::Mm40 | Calibre::Mm105) {
        if land {
            strike_burst(commands, p, materials, globals, up, calibre, surface == Surface::Land);
        } else {
            // The water thrown up in a column, a 105 mm's high.
            let (n, h) = if calibre == Calibre::Mm105 { (14, 26.0) } else { (6, 12.0) };
            for _ in 0..n {
                let v = Vec3::Y * p.range(0.5 * h, h) + p.dir(0.0) * p.range(0.5, 2.5);
                let life = p.range(1.8, 3.2);
                let s = p.range(1.0, 2.0) * if calibre == Calibre::Mm105 { 1.6 } else { 1.0 };
                p.puff(up, v, life, (s, s * 3.0), PuffLook::Smoke(1.0), 1.8, -1.0, 0.8);
            }
            p.puff(up, Vec3::ZERO, 0.08, (1.0, 3.0), PuffLook::Flash, 0.0, 0.0, 0.7);
        }
        return;
    }
    match calibre {
        Calibre::Small => {
            let life = p.range(0.7, 1.1);
            let v = Vec3::Y * p.range(1.0, 2.0) + p.dir(0.0) * 0.3;
            p.puff(up, v, life, (0.35, 1.5), dust, 1.2, 0.3, 0.7);
            if land {
                for _ in 0..2 {
                    let v = p.dir(0.6) * p.range(8.0, 20.0);
                    let life = p.range(0.1, 0.25);
                    spawn_chunk(
                        commands,
                        p,
                        materials,
                        globals,
                        ChunkKind::GunSpark,
                        up,
                        v,
                        life,
                        0.7,
                        false,
                    );
                }
            }
        }
        Calibre::Cannon => {
            p.puff(up, Vec3::ZERO, 0.08, (0.8, 1.8), PuffLook::GunFlash, 0.0, 0.0, 0.9);
            for _ in 0..4 {
                let v = Vec3::Y * p.range(2.0, 5.0) + p.dir(0.0) * 1.2;
                let life = p.range(1.6, 2.6);
                p.puff(up, v, life, (0.8, 4.0), dust, 1.2, 0.4, 0.7);
            }
            if land {
                for _ in 0..3 {
                    let v = p.dir(0.7) * p.range(4.0, 9.0) + Vec3::Y * 4.0;
                    let life = p.range(1.0, 2.0);
                    let size = p.range(0.12, 0.25);
                    spawn_chunk(
                        commands,
                        p,
                        materials,
                        globals,
                        ChunkKind::Debris,
                        up,
                        v,
                        life,
                        size,
                        false,
                    );
                }
            }
        }
        Calibre::Tank => {
            p.puff(up, Vec3::ZERO, 0.1, (1.5, 3.5), PuffLook::Flash, 0.0, 0.0, 0.8);
            // The fountain: earth thrown high, then slumping and drifting off.
            for _ in 0..12 {
                let v = Vec3::Y * p.range(8.0, 20.0) + p.dir(0.0) * p.range(1.0, 4.0);
                let life = p.range(2.5, 4.5);
                let s = p.range(1.2, 2.0);
                p.puff(up, v, life, (s, s * 3.5), dirt, 1.6, -1.0, 0.8);
            }
            // The ring rolling out along the ground.
            for _ in 0..8 {
                let a = p.range(0.0, std::f32::consts::TAU);
                let out = Vec3::new(a.cos(), 0.05, a.sin());
                let life = p.range(2.5, 4.0);
                let v = out * p.range(6.0, 12.0);
                p.puff(up, v, life, (1.5, 5.5), dust, 1.4, 0.3, 0.6);
            }
            if land {
                for _ in 0..12 {
                    let v = p.dir(0.8) * p.range(5.0, 12.0) + Vec3::Y * p.range(6.0, 14.0);
                    let life = p.range(2.0, 3.5);
                    let size = p.range(0.2, 0.5);
                    spawn_chunk(
                        commands,
                        p,
                        materials,
                        globals,
                        ChunkKind::Debris,
                        up,
                        v,
                        life,
                        size,
                        false,
                    );
                }
            }
        }
        // Burst above (`strike_burst`).
        Calibre::Mm40 | Calibre::Mm105 => {}
    }
}

/// A gunship shell's high explosive burst at `at` (on the ground, `dirt`: on soft earth): the
/// 40 mm's flash, the dust and earth thrown up, the clods; the 105 mm's is
/// [`howitzer_burst`].
#[allow(clippy::too_many_arguments)]
fn strike_burst(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    at: DVec3,
    calibre: Calibre,
    dirt: bool,
) {
    let (dust, earth) = if dirt {
        (PuffLook::Dust, PuffLook::Dirt)
    } else {
        (PuffLook::Smoke(0.7), PuffLook::Smoke(0.55))
    };
    if calibre == Calibre::Mm105 {
        howitzer_burst(commands, p, materials, globals, at, dust, earth, dirt);
        return;
    }
    p.puff(at, Vec3::ZERO, 0.1, (1.2, 3.0), PuffLook::Flash, 0.0, 0.0, 0.95);
    for _ in 0..2 {
        let v = p.dir(0.3) * p.range(4.0, 10.0);
        let life = p.range(0.1, 0.2);
        p.puff(at, v, life, (0.6, 1.6), PuffLook::Fire, 4.0, 0.0, 0.9);
    }
    // The burst's dirt thrown up and slumping.
    for _ in 0..6 {
        let v = Vec3::Y * p.range(4.0, 11.0) + p.dir(0.0) * p.range(1.0, 3.0);
        let life = p.range(2.0, 3.5);
        let s = p.range(0.8, 1.4);
        p.puff(at, v, life, (s, s * 3.5), earth, 1.6, -1.0, 0.8);
    }
    for _ in 0..5 {
        let a = p.range(0.0, std::f32::consts::TAU);
        let out = Vec3::new(a.cos(), 0.08, a.sin());
        let life = p.range(2.0, 3.5);
        let v = out * p.range(5.0, 10.0);
        p.puff(at, v, life, (1.0, 3.5), dust, 1.4, 0.3, 0.6);
    }
    flash_light(commands, p, at + DVec3::Y * 1.5, 0.7, 0.12);
    if dirt {
        for _ in 0..5 {
            let v = p.dir(0.7) * p.range(4.0, 11.0) + Vec3::Y * p.range(4.0, 12.0);
            let life = p.range(1.5, 3.0);
            let size = p.range(0.15, 0.4);
            spawn_chunk(
                commands,
                p,
                materials,
                globals,
                ChunkKind::Debris,
                at,
                v,
                life,
                size,
                false,
            );
        }
    }
}

/// The 105 mm shell's burst: about 2 kg of high explosive, a blast between a missile's kill and
/// a bomb's. A flash and a short fireball tens of metres across, earth thrown up in a fountain
/// some 30 m high, the base surge rolling out along the ground, clods, then a dark column of
/// smoke that climbs and spreads and a low pall of dust that hangs over the spot for half a
/// minute (seen from the orbit, kilometres off, through the pod).
#[allow(clippy::too_many_arguments)]
fn howitzer_burst(
    commands: &mut Commands,
    p: &mut Particles,
    materials: &mut Assets<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
    at: DVec3,
    dust: PuffLook,
    earth: PuffLook,
    dirt: bool,
) {
    let centre = at + DVec3::Y * 2.0;
    p.puff(centre, Vec3::ZERO, 0.16, (10.0, 24.0), PuffLook::Flash, 0.0, 0.0, 0.95);
    p.cloud(at, Site::Land, 10.0);
    // Sparks: the casing's fragments.
    for _ in 0..24 {
        let v = p.dir(0.3) * p.range(40.0, 90.0);
        let life = p.range(0.4, 1.0);
        let size = p.range(0.8, 1.4);
        spawn_chunk(
            commands,
            p,
            materials,
            globals,
            ChunkKind::Spark,
            centre,
            v,
            life,
            size,
            false,
        );
    }
    // The fountain: earth thrown high, slumping back.
    for _ in 0..26 {
        let v = Vec3::Y * p.range(10.0, 30.0) + p.dir(0.0) * p.range(2.0, 8.0);
        let life = p.range(3.0, 5.5);
        let s = p.range(2.0, 3.5);
        p.puff(at, v, life, (s, s * 3.2), earth, 1.2, -1.2, 0.85);
    }
    // The base surge: a ring of dust rolling out along the ground.
    for _ in 0..18 {
        let a = p.range(0.0, std::f32::consts::TAU);
        let out = Vec3::new(a.cos(), 0.06, a.sin());
        let life = p.range(4.0, 7.0);
        let v = out * p.range(12.0, 26.0);
        let s = p.range(2.5, 4.0);
        p.puff(at + DVec3::Y * 1.5, v, life, (s, s * 3.5), dust, 1.3, 0.3, 0.7);
    }
    // Smoke hanging over the spot when its cloud has gone.
    for i in 0..5 {
        let v = Vec3::Y * p.range(3.0, 7.0) + p.dir(0.0) * 1.5;
        let life = p.range(18.0, 32.0);
        let shade = p.range(0.12, 0.3);
        let s = p.range(4.0, 7.0);
        p.puff(centre, v, life, (s, s * 4.0), PuffLook::Trail(shade), 0.45, 0.7, 0.4);
        let last = p.puffs.len() - 1;
        p.puffs[last].age = -2.0 - 0.8 * i as f32;
    }
    // The pall of dust left hanging low over the spot.
    for _ in 0..6 {
        let a = p.range(0.0, std::f32::consts::TAU);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let v = out * p.range(1.0, 3.0) + Vec3::Y * p.range(0.3, 1.0);
        let life = p.range(20.0, 30.0);
        let s = p.range(6.0, 9.0);
        p.puff(at + DVec3::Y * 3.0, v, life, (s, s * 3.0), dust, 0.3, 0.1, 0.55);
    }
    flash_light(commands, p, at + DVec3::Y * 6.0, 4.0, 0.45);
    if dirt {
        for _ in 0..30 {
            let v = p.dir(0.6) * p.range(8.0, 20.0) + Vec3::Y * p.range(8.0, 22.0);
            let life = p.range(2.5, 4.5);
            let size = p.range(0.25, 0.7);
            spawn_chunk(
                commands,
                p,
                materials,
                globals,
                ChunkKind::Debris,
                at,
                v,
                life,
                size,
                false,
            );
        }
    }
}

/// Moves the particles, rebuilds the puff batch and places the solid ones.
#[allow(clippy::too_many_arguments)]
fn simulate(
    mut commands: Commands,
    mut p: ResMut<Particles>,
    time: Res<Time>,
    origin: Res<FloatingOrigin>,
    palette: Option<Res<crate::palette::Palette>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut puff_materials: ResMut<Assets<ParticleMaterial>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    cams: Query<&GlobalTransform, With<crate::camera::EyeCamera>>,
    mut q: Query<(&mut WorldPos, &mut Transform, &mut Visibility)>,
    theater: Option<Res<crate::world::Theater>>,
    (settings, weather, lighting): (
        Res<crate::settings::Settings>,
        Option<Res<crate::weather::WeatherState>>,
        Res<crate::lighting::LightingState>,
    ),
) {
    let Some(palette) = palette else { return };
    // The rolling hills' ground (Bevy y) under a point.
    let hill = |p: DVec3| theater.as_ref().map_or(0.0, |t| t.hills.ground_m(p.x, -p.z) as f64);
    let p = &mut *p;
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    // --- solid particles
    let mut spawn_smoke = Vec::new();
    let mut i = 0;
    while i < p.chunks.len() {
        let c = &mut p.chunks[i];
        c.age += dt;
        if c.age >= c.life {
            let c = p.chunks.swap_remove(i);
            if let Ok((_, _, mut v)) = q.get_mut(c.entity) {
                v.set_if_neq(Visibility::Hidden);
            }
            p.free.push((c.entity, c.kind));
            continue;
        }
        if c.kind == ChunkKind::Wreckage {
            // Quadratic drag (implicit, stable however fast), gravity; on the ground it lies
            // still a few seconds.
            if c.vel != Vec3::ZERO || c.smoke >= 0.0 {
                let v = c.vel - Vec3::Y * GRAVITY * dt;
                c.vel = v / (1.0 + c.drag * v.length() * dt);
                c.pos += (c.vel * dt).as_dvec3();
                let floor = hill(c.pos);
                if c.pos.y <= floor {
                    c.pos.y = floor;
                    c.vel = Vec3::ZERO;
                    c.spin = Vec3::ZERO;
                    c.smoke = -1.0;
                    c.life = c.age + WRECKAGE_REST;
                }
            }
            c.rot = (Quat::from_scaled_axis(c.spin * dt) * c.rot).normalize();
            if c.smoke >= 0.0 {
                c.smoke -= dt;
                if c.smoke < 0.0 {
                    c.smoke = WRECKAGE_SMOKE_EVERY;
                    spawn_smoke.push((c.pos, c.size, true));
                }
            }
            let t = c.age / c.life;
            if let Ok((mut pos, mut tf, mut v)) = q.get_mut(c.entity) {
                pos.0 = c.pos;
                tf.rotation = c.rot;
                tf.scale = Vec3::splat(c.size * (1.0 - smooth(0.9, 1.0, t)));
                v.set_if_neq(Visibility::Inherited);
            }
            i += 1;
            continue;
        }
        let drag = if c.kind == ChunkKind::Debris { 0.25 } else { 1.2 };
        c.vel.y -= GRAVITY * dt;
        c.vel *= (-drag * dt).exp();
        c.pos += (c.vel * dt).as_dvec3();
        let floor = 0.0;
        if c.pos.y < floor {
            c.pos.y = floor;
            if c.kind == ChunkKind::Debris {
                c.vel = Vec3::new(c.vel.x * 0.4, (-c.vel.y * 0.3).max(0.0), c.vel.z * 0.4);
                c.spin *= 0.5;
                if c.vel.length() < 2.0 {
                    c.vel = Vec3::ZERO;
                    c.spin = Vec3::ZERO;
                }
            } else {
                c.age = c.life;
            }
        }
        c.rot = (Quat::from_scaled_axis(c.spin * dt) * c.rot).normalize();
        if c.smoke >= 0.0 && c.age < c.life * 0.7 {
            c.smoke -= dt;
            if c.smoke < 0.0 {
                c.smoke = 0.06;
                spawn_smoke.push((c.pos, c.size, false));
            }
        }
        let t = c.age / c.life;
        let (rot, scale) = match c.kind {
            ChunkKind::Spark | ChunkKind::GunSpark => {
                let speed = c.vel.length();
                let dir = c.vel.try_normalize().unwrap_or(Vec3::Y);
                let w = c.size * 0.6 * (1.0 - t * 0.5);
                (
                    Quat::from_rotation_arc(Vec3::Z, dir),
                    Vec3::new(w, w, (speed * 0.05).clamp(0.4, 6.0) * c.size),
                )
            }
            // Debris shrinks away at the end of its life.
            ChunkKind::Debris | ChunkKind::Wreckage => {
                (c.rot, Vec3::splat(c.size * (1.0 - smooth(0.8, 1.0, t))))
            }
        };
        if let Ok((mut pos, mut tf, mut v)) = q.get_mut(c.entity) {
            pos.0 = c.pos;
            tf.rotation = rot;
            tf.scale = scale;
            v.set_if_neq(Visibility::Inherited);
        }
        if !matches!(c.kind, ChunkKind::Debris | ChunkKind::Wreckage) {
            let colours =
                if c.kind == ChunkKind::Spark { SPARK_COLOURS } else { GUN_SPARK_COLOURS };
            let want = colours[((t * 3.0) as usize).min(2)];
            if want != c.colour {
                c.colour = want;
                let e = c.entity;
                let m = colour_material(p, &mut materials, &palette.globals, want);
                commands.entity(e).insert(MeshMaterial3d(m));
            }
        }
        i += 1;
    }
    for (pos, size, wreckage) in spawn_smoke {
        if wreckage {
            // A dark trail hanging where the piece fell through.
            let s = 0.8 + size * 0.6;
            let life = p.range(3.0, 4.5);
            let shade = p.range(0.0, 0.15);
            let v = p.dir(0.0) * 0.8;
            p.puff(pos, v, life, (s, s * 4.0), PuffLook::Trail(shade), 0.8, 0.4, 0.7);
            continue;
        }
        let s = size * 1.5;
        let life = p.range(2.0, 3.5);
        p.puff(pos, Vec3::Y, life, (s, s * 4.0), PuffLook::Smoke(0.1), 0.5, 1.0, 0.6);
    }

    // --- flash lights
    p.lights.retain_mut(|(e, age, life, k)| {
        *age += dt;
        if *age >= *life {
            commands.entity(*e).try_despawn();
            return false;
        }
        let t = *age / *life;
        let s = (1.0 - t).powi(2) * *k;
        commands.entity(*e).insert(crate::lighting::LightEmitter {
            color: Vec3::new(1.0, 0.75 - 0.4 * t, 0.45 - 0.4 * t) * s,
            range: 250.0,
        });
        true
    });

    // --- translucent puffs
    p.puffs.retain_mut(|f| {
        f.age += dt;
        if f.age < 0.0 {
            return true;
        }
        if f.age >= f.life {
            return false;
        }
        f.vel *= (-f.drag * dt).exp();
        f.vel.y += f.lift * dt;
        f.pos += (f.vel * dt).as_dvec3();
        f.rot += f.spin * dt;
        true
    });

    if p.material.is_none() {
        p.material = Some(puff_materials.add(ParticleMaterial::new(Vec4::ZERO, &palette.globals)));
    }
    let eye =
        cams.single().map(|g| origin.origin + g.translation().as_dvec3()).unwrap_or(origin.origin);
    let anchor = eye;
    // The big blasts' clouds: the largest in view marched, the others as puffs.
    p.clouds.retain_mut(|(c, _)| {
        let wind = weather.as_ref().map_or(Vec3::ZERO, |w| w.mean_air(150.0));
        c.step(dt, wind)
    });
    let most = blast_level(&settings)
        .filter(|_| bevy_fast_clouds::layered::noise::ready())
        .map_or(0, |l| l.blasts);
    p.clouds.sort_by(|a, b| b.0.seen(eye).total_cmp(&a.0.seen(eye)));
    let mut sprites = Vec::new();
    let mut faces = Polygons::default();
    for (k, (c, marched)) in p.clouds.iter_mut().enumerate() {
        *marched = k < most;
        if p.polygons {
            c.polygons(anchor, lighting.daylight, &mut faces);
        } else if !*marched {
            c.sprites(&mut sprites);
        }
    }
    for f in p.puffs.iter().filter(|f| f.age >= 0.0) {
        let t = f.age / f.life;
        let (mut rgb, alpha, glow) = f.colour(t);
        if matches!(f.look, PuffLook::PaleDust) {
            // (The shader's least light by night is too much for something this pale.)
            rgb *= 0.25 + 0.75 * lighting.daylight;
        }
        sprites.push(Sprite {
            pos: f.pos,
            size: f.size.0 + (f.size.1 - f.size.0) * (1.0 - (1.0 - t).powi(3)),
            rgb,
            alpha,
            glow,
            rot: f.rot,
            seed: f.seed,
        });
    }
    // Back to front.
    let far = |s: &Sprite| (s.pos - eye).length_squared();
    sprites.sort_by(|a, b| far(b).total_cmp(&far(a)));

    show_facets(p, &faces, anchor, &palette, &mut commands, &mut meshes, &mut materials, &mut q);
    let material = p.material.clone().unwrap_or_default();
    show_batch(&mut p.batch, &sprites, anchor, None, &material, &mut commands, &mut meshes, &mut q);
    // The headset's own renderer marches them for the eyes only: the targeting pod's and the
    // recon cameras' pictures show them as puffs.
    let mut pictured = Vec::new();
    if crate::weather::gl_vr() {
        for (c, _) in p.clouds.iter().filter(|c| c.1) {
            c.sprites(&mut pictured);
        }
        pictured.sort_by(|a, b| far(b).total_cmp(&far(a)));
    }
    let layer = Some(crate::camera::TRACKCAM_LOD_LAYER);
    let batch = &mut p.picture_batch;
    show_batch(batch, &pictured, anchor, layer, &material, &mut commands, &mut meshes, &mut q);
}

/// Shows `sprites` (back to front) as the one mesh of `batch`, seen by the cameras of `layer`
/// (None: all), about `anchor`.
#[allow(clippy::too_many_arguments)]
fn show_batch(
    batch: &mut Option<(Entity, Handle<Mesh>)>,
    sprites: &[Sprite],
    anchor: DVec3,
    layer: Option<usize>,
    material: &Handle<ParticleMaterial>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    q: &mut Query<(&mut WorldPos, &mut Transform, &mut Visibility)>,
) {
    let fill = |m: &mut Mesh| {
        let n = sprites.len();
        let mut pos = Vec::with_capacity(4 * n);
        let mut corner = Vec::with_capacity(4 * n);
        let mut colour = Vec::with_capacity(4 * n);
        let mut look = Vec::with_capacity(4 * n);
        let mut idx = Vec::with_capacity(6 * n);
        for f in sprites {
            let (rgb, size, a, glow) = (f.rgb, f.size, f.alpha, f.glow);
            let local = (f.pos - anchor).as_vec3();
            let k = pos.len() as u32;
            for (cx, cy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                pos.push(local);
                corner.push([cx, cy, size, f.rot]);
                colour.push([rgb.x, rgb.y, rgb.z, a.clamp(0.0, 1.0)]);
                look.push([glow, f.seed]);
            }
            idx.extend_from_slice(&[k, k + 1, k + 2, k, k + 2, k + 3]);
        }
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(ATTRIBUTE_CORNER, corner);
        m.insert_attribute(ATTRIBUTE_COLOUR, colour);
        m.insert_attribute(ATTRIBUTE_LOOK, look);
        m.insert_indices(Indices::U32(idx));
    };
    let new = show_mesh(batch, !sprites.is_empty(), fill, anchor, commands, meshes, q);
    if let Some(e) = new {
        let mut e = commands.entity(e);
        e.insert(MeshMaterial3d(material.clone()));
        if let Some(layer) = layer {
            e.insert(bevy::camera::visibility::RenderLayers::layer(layer));
        }
    }
}

/// Shows the big blasts' faces, about `anchor`: the fire shining by itself (hot in the FLIR
/// picture), the smoke lit as the scenery is.
#[allow(clippy::too_many_arguments)]
fn show_facets(
    p: &mut Particles,
    faces: &Polygons,
    anchor: DVec3,
    palette: &crate::palette::Palette,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<PaletteMaterial>,
    q: &mut Query<(&mut WorldPos, &mut Transform, &mut Visibility)>,
) {
    let fill = |f: &Facets, m: &mut Mesh| {
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, f.positions.clone());
        m.insert_attribute(ATTRIBUTE_PALETTE_WORD, f.words.clone());
    };
    let f = &faces.fire;
    let there = !f.words.is_empty();
    let new = show_mesh(&mut p.fire_facets, there, |m| fill(f, m), anchor, commands, meshes, q);
    if let Some(e) = new {
        let material = materials.add(PaletteMaterial {
            params: PaletteParams { word: WORD_PER_VERTEX, flags: FLAG_LINE, ..default() },
            globals: palette.globals.clone(),
            ..default()
        });
        let tag = MeshTag(mesh_tag(LEVEL_AIRCRAFT, 0, true) | TAG_WARM | TAG_HOT);
        commands.entity(e).insert((MeshMaterial3d(material), tag));
    }
    let f = &faces.smoke;
    let there = !f.words.is_empty();
    let new = show_mesh(&mut p.smoke_facets, there, |m| fill(f, m), anchor, commands, meshes, q);
    if let Some(e) = new {
        let tag = MeshTag(mesh_tag(2, 2, false) | TAG_VERTEX_HAZE);
        commands.entity(e).insert((MeshMaterial3d(palette.per_vertex.clone()), tag));
    }
}

/// Shows the one mesh of `batch` as `fill` makes it, about `anchor`, or hides it (not `there`).
/// The mesh is created with its first triangles (an empty mesh upsets the render world's mesh
/// allocator) and left alone while there is nothing to draw. The entity if it is new: it wants
/// its material.
fn show_mesh(
    batch: &mut Option<(Entity, Handle<Mesh>)>,
    there: bool,
    fill: impl Fn(&mut Mesh),
    anchor: DVec3,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    q: &mut Query<(&mut WorldPos, &mut Transform, &mut Visibility)>,
) -> Option<Entity> {
    let mut drawn = false;
    if there {
        match &*batch {
            Some((_, mesh)) => drawn = meshes.get_mut(mesh).map(|mut m| fill(&mut m)).is_some(),
            None => {
                let mut m =
                    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
                fill(&mut m);
                let mesh = meshes.add(m);
                let e = commands
                    .spawn((
                        SimObject,
                        Mesh3d(mesh.clone()),
                        WorldPos(anchor),
                        Transform::default(),
                        Visibility::Inherited,
                        NoFrustumCulling,
                        bevy::light::NotShadowCaster,
                    ))
                    .id();
                *batch = Some((e, mesh));
                return Some(e);
            }
        }
    }
    let (e, _) = batch.as_ref()?;
    if let Ok((mut pos, _, mut v)) = q.get_mut(*e) {
        pos.0 = anchor;
        v.set_if_neq(if drawn { Visibility::Inherited } else { Visibility::Hidden });
    }
    None
}

/// How finely the big blasts are marched, by the clouds' quality; None: drawn as puffs
/// (billboard clouds, classic shading) or polygons.
fn blast_level(settings: &crate::settings::Settings) -> Option<BlastLevel> {
    if !settings.modern_shading || settings.effects.polygon_blasts {
        return None;
    }
    settings.cloud_quality.blast_level(settings.vr)
}

/// Hands the marched clouds to the renderer, at the places of this frame's render world.
fn show_clouds(
    p: Res<Particles>,
    settings: Res<crate::settings::Settings>,
    origin: Res<FloatingOrigin>,
    hud: Option<Res<crate::hud::HudState>>,
    tube: Option<Res<crate::goggles::Tube>>,
    lighting: Res<crate::lighting::LightingState>,
    eye: Query<&GlobalTransform, With<crate::camera::EyeCamera>>,
    mut blasts: ResMut<Blasts>,
) {
    let level = blast_level(&settings);
    let b = blasts.bypass_change_detection();
    if level.is_none() && b.level.is_none() {
        return;
    }
    b.level = level;
    b.volumes.clear();
    if let Some(level) = level {
        let nvg = hud.is_some_and(|h| h.nvg) && !tube.is_some_and(|t| t.0);
        b.goggles = nvg.then(|| lighting.daylight.clamp(0.0, 1.0));
        let marched = p.clouds.iter().filter(|c| c.1);
        b.volumes.extend(marched.map(|(c, _)| c.volume(origin.origin, level.lobes)));
        // Far to near.
        let eye = eye.iter().next().map_or(Vec3::ZERO, |t| t.translation());
        let far = |v: &bevy_fast_clouds::blast::BlastVolume| v.centre.distance_squared(eye);
        b.volumes.sort_by(|x, y| far(y).total_cmp(&far(x)));
    }
    blasts.set_changed();
}

/// The cameras the marched blasts are drawn for: those of the clouds, and the ones making
/// pictures (the targeting pod's, thermal or not, the recon cameras').
#[allow(clippy::type_complexity)]
fn blast_cameras(
    mut commands: Commands,
    eyes: Query<Entity, (With<bevy_fast_clouds::CloudCamera>, Without<BlastCamera>)>,
    pictures: Query<
        (
            Entity,
            Option<&BlastCamera>,
            Has<crate::trackcam::TrackCamera>,
            Has<crate::menu_scene::pod::PodCamera>,
        ),
        With<crate::camera::OffscreenCamera>,
    >,
    mfd: Option<Res<crate::mfd::MfdState>>,
    scene: Option<Res<crate::menu_scene::SceneFlir>>,
) {
    for e in &eyes {
        commands.entity(e).insert(BlastCamera::Eye);
    }
    let flir = mfd.is_some_and(|m| m.flir_on());
    let scene_flir = scene.is_some_and(|s| s.0.is_some());
    for (e, there, pod, scene_pod) in &pictures {
        let thermal = (pod && flir) || (scene_pod && scene_flir);
        let want = if thermal { BlastCamera::Flir } else { BlastCamera::Picture };
        if there != Some(&want) {
            commands.entity(e).insert(want);
        }
    }
}

/// When the first test blast went off (seconds of the app's time), for `--shots`.
#[derive(Resource, Default)]
pub struct TestBlast(pub Option<f32>);

/// `--blast <kind>[,<m>]` (testing): that blast `m` metres ahead of the camera (300), again
/// every `TEST_EVERY` seconds, always the same: on the ground, or `air` where it looks.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn test_blast(
    mut ex: ResMut<Explosions>,
    mut first: ResMut<TestBlast>,
    mut state: Local<Option<(Option<(Blast, bool, f32)>, f32)>>,
    mut p: ResMut<Particles>,
    time: Res<Time>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    origin: Res<FloatingOrigin>,
    cams: Query<&GlobalTransform, With<bevy_fast_clouds::CloudCamera>>,
) {
    const TEST_EVERY: f32 = 20.0;
    const FIRST: f32 = 8.0;
    let (test, clock) = state.get_or_insert_with(|| {
        let args: Vec<String> = std::env::args().collect();
        let spec = args.iter().position(|a| a == "--blast").and_then(|i| args.get(i + 1));
        let test = spec.and_then(|s| {
            let (kind, m) = s.split_once(',').unwrap_or((s, "300"));
            let blast = match kind {
                "bomb" | "water" => Blast::Bomb,
                "kill" | "air" => Blast::Kill,
                "crash" => Blast::Crash,
                "shell" => Blast::Strike(Calibre::Mm105),
                "vehicle" => Blast::Destroyed(Wreck::Vehicle),
                "site" => Blast::Destroyed(Wreck::Site),
                "structure" => Blast::Destroyed(Wreck::Structure),
                "ammo" => Blast::Destroyed(Wreck::Ammo),
                "fuel" => Blast::Destroyed(Wreck::Fuel),
                "ship" => Blast::Destroyed(Wreck::Ship),
                "industry" => Blast::Destroyed(Wreck::Industry),
                _ => {
                    warn!("--blast: no {kind}");
                    return None;
                }
            };
            Some((blast, kind == "air", m.parse().ok()?))
        });
        (test, TEST_EVERY - FIRST)
    });
    let Some((blast, air, m)) = *test else { return };
    // (The scenery there first: it tells the water.)
    if scenery.is_none() {
        return;
    }
    *clock += time.delta_secs();
    if *clock < TEST_EVERY {
        return;
    }
    let Some(cam) = cams.iter().next() else { return };
    *clock = 0.0;
    p.rng = 0x9E37_79B9;
    let forward = cam.forward().as_vec3();
    let eye = origin.origin + cam.translation().as_dvec3();
    let mut at = eye + (forward * m).as_dvec3();
    if !air {
        at = eye + (forward.with_y(0.0).normalize_or(Vec3::NEG_Z) * m).as_dvec3();
        at.y = theater.as_ref().map_or(0.0, |t| t.hills.ground_m(at.x, -at.z) as f64);
    }
    info!("test blast {blast:?} at {at:.0} t={:.2}", time.elapsed_secs());
    first.0.get_or_insert(time.elapsed_secs());
    ex.pending.push((at, blast));
}

/// A column of water `height` m high and its spray (`Blast::SeaPlume`).
fn sea_plume(p: &mut Particles, pos: DVec3, height: f32) {
    let n = (height * 0.8).clamp(4.0, 60.0) as usize;
    let width = (height * 0.12).clamp(0.6, 8.0);
    for k in 0..n {
        // Up the column at speeds spread so it stands tall, the fastest thrown highest.
        let up = height * (0.6 + 1.2 * k as f32 / n as f32) * p.range(0.85, 1.15);
        let v = Vec3::Y * up + p.dir(0.0).with_y(0.0) * p.range(0.1, 0.6) * width;
        let life = p.range(3.0, 5.0) * (height / 20.0).clamp(0.6, 1.6);
        let s = p.range(0.6, 1.2) * width;
        p.puff(pos + DVec3::Y * 0.3, v, life, (s, s * 3.0), PuffLook::Smoke(1.0), 0.9, -1.0, 0.9);
    }
    // The spray thrown out round its foot, low.
    for _ in 0..n / 2 {
        let d = p.dir(0.0).with_y(0.0).normalize_or(Vec3::X);
        let v = d * p.range(0.2, 0.5) * height * 0.4 + Vec3::Y * p.range(0.5, 2.0);
        let life = p.range(2.0, 3.5);
        let s = p.range(0.8, 1.6) * width;
        p.puff(pos + DVec3::Y * 0.3, v, life, (s, s * 2.0), PuffLook::Smoke(0.95), 0.6, 0.0, 0.7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wreck_kinds_round_trip() {
        for w in Wreck::ALL {
            assert_eq!(Blast::from_kind(w.kind()), Blast::Destroyed(w));
        }
        assert_eq!(Blast::from_kind(0x10), Blast::Kill);
        assert_eq!(Blast::from_kind(FLAK), Blast::Flak);
    }

    /// Everyone sees the same secondaries for the same wreck, all after the kill, near it and
    /// at most half as big; the strategic targets go up in several.
    #[test]
    fn secondaries_follow_the_wreck() {
        for seed in [1, 77, 123_456, 9_999_999, u32::MAX] {
            for w in Wreck::ALL {
                let all = w.secondaries(seed);
                assert_eq!(all, w.secondaries(seed));
                let count = match w {
                    Wreck::Ammo => 5..=8,
                    Wreck::Fuel | Wreck::Industry => 3..=5,
                    Wreck::Ship => 2..=3,
                    Wreck::Site => 1..=1,
                    Wreck::Vehicle | Wreck::Structure => 0..=1,
                };
                assert!(count.contains(&all.len()), "{w:?}: {all:?}");
                for (t, at, size) in all {
                    assert!((0.6..=10.0).contains(&t), "{w:?} {t}");
                    assert!(at.with_y(0.0).length() <= 38.0 && (0.0..=12.0).contains(&at.y));
                    assert!(size <= 0.5 * w.size() + 0.01, "{w:?} {size}");
                }
            }
        }
        assert_ne!(Wreck::Ammo.secondaries(1), Wreck::Ammo.secondaries(2));
        // Some vehicles cook off, some do not.
        let cooked = (0..100).filter(|&s| !Wreck::Vehicle.secondaries(s).is_empty()).count();
        assert!((20..80).contains(&cooked), "{cooked}");
    }

    #[test]
    fn strategic_targets_blow_up_in_several() {
        use stealth_mission::Role;
        use stealth_sim::aaa::GroundKind;
        for role in [
            Role::OilRig,
            Role::Refinery,
            Role::TankFarm,
            Role::ChemicalPlant,
            Role::NuclearPlant,
            Role::BioPlant,
            Role::Headquarters,
            Role::SupplyDepot,
            Role::PumpingStation,
            Role::AirDefenceCommand,
        ] {
            assert!(Wreck::of(Some(role), false).secondaries(5).len() >= 3, "{role:?}");
        }
        for kind in [
            GroundKind::DroneFactory,
            GroundKind::TankFactory,
            GroundKind::PowerPlant,
            GroundKind::Headquarters,
            GroundKind::FuelDepot,
            GroundKind::AmmoDepot,
        ] {
            assert!(Wreck::of_unit(kind).unwrap().secondaries(5).len() >= 3, "{kind:?}");
        }
        assert_eq!(Wreck::of_unit(GroundKind::ArmyTruck), None);
        // Old recordings' kinds.
        assert_eq!(Wreck::Vehicle.kind(), -100);
        assert_eq!(Wreck::Ship.kind(), -105);
    }
}
