//! Plays a recording: the flight's world without a flight in it. What was recorded is drawn from
//! its tracks (`acmi::Recording`) at the time shown, whichever way that got there; the blasts
//! and the smoke, which live on their own, come up as the time runs over them and go when it
//! jumps. The camera goes with one of the aircraft or flies free.

use std::collections::HashMap;

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::math::DVec3;
use bevy::prelude::*;

use super::acmi::{Kind, Object, PLAYER, Recording, Tile, nose};
use crate::aircraft::AircraftKind;
use crate::explosions::{AircraftSize, Blast, Breakup, Explosions};
use crate::models::{LodRange, ModelAssets, ModelLibrary, ModelState};
use crate::palette_material::{LEVEL_AIRCRAFT, PaletteMaterial, TAG_DOT_FAR};
use crate::player::AIRCRAFT_MODEL_SCALE;
use crate::settings::{AppState, MissionSetup, SetupSet};
use crate::sim_render::{self as draw, SimObject};
use crate::world::{Theater, TileOverrides, WU, WorldAnchor, WorldPos, wu_to_bevy};

pub(super) struct PlayPlugin;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct PlaySystems;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Flight),
            enter.in_set(SetupSet::Spawn).run_if(resource_exists::<Playback>),
        )
        .add_systems(
            Update,
            (advance, tiles, objects, camera)
                .chain()
                .in_set(PlaySystems)
                .after(crate::camera::RigSystems)
                .before(crate::sim_render::SimRenderSystems)
                .run_if(in_state(AppState::Flight))
                .run_if(resource_exists::<Playback>),
        )
        .add_systems(
            Update,
            super::sounds::sounds
                .after(PlaySystems)
                .before(crate::sound::FlightSounds)
                .run_if(in_state(AppState::Flight))
                .run_if(resource_exists::<Playback>),
        )
        .add_systems(OnExit(AppState::Flight), leave.run_if(resource_exists::<Playback>));
    }
}

/// How fast a recording plays (times real time).
pub(super) const SPEEDS: [f32; 6] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
pub(super) const FASTEST: f32 = 16.0;

/// A soldier waiting for pickup, as a recording shows him.
#[derive(Clone, Copy)]
struct Pickup {
    id: u32,
    at: DVec3,
    heading: f32,
    scale: f32,
}

/// The recording being played.
#[derive(Resource)]
pub(crate) struct Playback {
    pub(super) rec: Recording,
    /// The time shown (s), and where it was a frame ago.
    pub(super) t: f64,
    before: f64,
    /// It has just jumped there: what was in the air and on its way to the ear is not here.
    pub(super) jumped: bool,
    pub(super) playing: bool,
    pub(super) speed: f32,
    /// The time to jump to.
    pub(super) seek: Option<f64>,
    /// The bar is put away (`flight_menu` brings it back with Esc).
    pub(crate) hidden: bool,
    /// The pointer is on the bar: the camera leaves the mouse alone.
    pub(super) pointer_taken: bool,
    /// The object the camera goes with, and how it stands to it.
    pub(super) followed: Option<usize>,
    /// A pickup recording opens on a soldier. Page Up/Down cycles through those waiting too.
    rescue: Vec<Pickup>,
    /// The soldier (of `rescue`) the view is on, as long as he waits.
    watching: Option<usize>,
    pub(super) free: bool,
    /// Turned (rad) about the object, or in the free view where it looks.
    yaw: f32,
    pitch: f32,
    /// The distance to the object, times what suits its size.
    zoom: f32,
    /// The object's course the camera is behind (rad), None: taken at once.
    course: Option<f32>,
    /// What was destroyed, when and of which side: the bar's marks.
    pub(super) losses: Vec<(f64, bool)>,
    /// The tile objects as the theater has them, and the changes applied so far.
    built: Option<HashMap<Tile, i32>>,
    applied: usize,
}

const CHASE_PITCH: f32 = -0.2;

impl Playback {
    pub(super) fn new(rec: Recording) -> Self {
        let followable = |o: &&(usize, &Object)| matches!(o.1.kind, Kind::Pilot | Kind::Aircraft);
        let all: Vec<(usize, &Object)> = rec.objects.iter().enumerate().collect();
        let followed = all
            .iter()
            .find(|o| o.1.id == PLAYER)
            .or_else(|| all.iter().find(followable))
            .map(|o| o.0);
        let losses = rec
            .objects
            .iter()
            .filter(|o| o.destroyed && !matches!(o.kind, Kind::Round | Kind::Missile | Kind::Bomb))
            .map(|o| (o.gone, o.blue))
            .collect();
        Self {
            rec,
            t: 0.0,
            before: 0.0,
            jumped: false,
            playing: true,
            speed: 1.0,
            seek: None,
            hidden: false,
            pointer_taken: false,
            followed,
            rescue: Vec::new(),
            watching: None,
            free: followed.is_none(),
            yaw: 0.0,
            pitch: CHASE_PITCH,
            zoom: 1.0,
            course: None,
            losses,
            built: None,
            applied: 0,
        }
    }

    /// The time that went by in this frame (from, to).
    pub(crate) fn span(&self) -> (f64, f64) {
        (self.before, self.t)
    }

    /// Nothing of it was shown before.
    pub(super) fn just_started(&self) -> bool {
        self.before == 0.0
    }

    /// The blasts of this frame and where they are, on the ground (its height at a place) or
    /// over it.
    pub(super) fn new_blasts(
        &self,
        ground: impl Fn(DVec3) -> f64,
    ) -> impl Iterator<Item = (DVec3, Blast)> {
        let first = self.rec.blasts.partition_point(|b| b.t <= self.before);
        self.rec.blasts[first..].iter().take_while(|b| b.t <= self.t).map(move |b| {
            let (x, y, alt) = b.at;
            let mut at = draw::map_point(x as f64 + 0.5, y as f64 + 0.5, alt.max(0) as f64);
            at.y = at.y.max(ground(at));
            (at, Blast::from_kind(b.kind))
        })
    }

    /// Soldier `id` is aboard at the time shown (not yet after a backward seek).
    pub(crate) fn aboard(&self, id: u32) -> bool {
        self.rec.pickups.iter().any(|&(i, t)| i == id && t <= self.t)
    }

    /// The soldier the view is on.
    fn watched(&self) -> Option<Pickup> {
        self.watching.map(|k| self.rescue[k]).filter(|s| !self.aboard(s.id))
    }

    pub(super) fn jump(&mut self, t: f64) {
        self.seek = Some(t.clamp(0.0, self.rec.end));
    }

    /// The camera goes with the next (`step` 1) or the previous (-1) aircraft in the air or on
    /// the ground now.
    pub(super) fn follow_next(&mut self, step: i32) {
        let there: Vec<usize> = (0..self.rec.objects.len())
            .filter(|&i| {
                let o = &self.rec.objects[i];
                matches!(o.kind, Kind::Pilot | Kind::Aircraft) && o.there(self.t)
            })
            .collect();
        // The soldiers still waiting come before the aircraft.
        let waiting: Vec<usize> =
            (0..self.rescue.len()).filter(|&k| !self.aboard(self.rescue[k].id)).collect();
        let n = (waiting.len() + there.len()) as i32;
        if n == 0 {
            return;
        }
        let current =
            self.watching.and_then(|k| waiting.iter().position(|&w| w == k)).or_else(|| {
                let f = self.followed?;
                there.iter().position(|&i| i == f).map(|i| i + waiting.len())
            });
        let at = match current {
            Some(k) => (k as i32 + step).rem_euclid(n),
            None if step > 0 => 0,
            None => n - 1,
        } as usize;
        self.watching = waiting.get(at).copied();
        if self.watching.is_none() {
            self.followed = Some(there[at - waiting.len()]);
        }
        if !waiting.is_empty() {
            self.yaw = 0.0;
            self.pitch = CHASE_PITCH;
            self.zoom = 1.0;
        }
        self.course = None;
        self.free = false;
    }

    /// The followed object, as long as the view is on it.
    pub(super) fn object(&self) -> Option<&Object> {
        self.followed
            .filter(|_| !(self.free || self.watched().is_some()))
            .and_then(|i| self.rec.objects.get(i))
    }

    pub(super) fn step_speed(&mut self, step: i32) {
        let all: Vec<f32> = SPEEDS.into_iter().chain([FASTEST]).collect();
        let i = all.iter().position(|&s| s == self.speed).unwrap_or(2) as i32 + step;
        self.speed = all[i.clamp(0, all.len() as i32 - 1) as usize];
    }
}

/// Goes over to the flight's state to play `rec` in the world of `mission`.
pub(crate) fn start(
    commands: &mut Commands,
    setup: &mut MissionSetup,
    start_dir: &[i16],
    next: &mut NextState<AppState>,
    rec: Recording,
    mission: stealth_mission::Mission,
) {
    *setup = crate::mission::setup_from_mission(&mission, start_dir);
    // No aircraft of the player's.
    setup.freecam = true;
    let mut playback = Playback::new(rec);
    if let Some(setup) = mission.custom.as_ref() {
        playback.rescue = setup
            .soldiers()
            .map(|u| Pickup {
                id: u.id,
                at: draw::map_point(u.x as f64, u.y as f64, 0.0),
                heading: (u.heading as f32).to_radians(),
                // Frame a kneeling figure at the same apparent size as a standing one.
                scale: match u.pose {
                    stealth_mission::custom::WaitingSoldier::Kneeling => 0.76,
                    _ => 1.0,
                },
            })
            .collect();
        playback.watching = (!playback.rescue.is_empty()).then_some(0);
    }
    commands.insert_resource(crate::mission::ActiveMission(mission));
    commands.insert_resource(playback);
    commands.remove_resource::<crate::career::CareerFlight>();
    next.set(AppState::Flight);
}

/// The camera, and nothing left of a flight before.
fn enter(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<crate::palette::Palette>,
    mut view: ResMut<crate::camera::ViewState>,
) {
    commands.insert_resource(Drawn::default());
    commands.insert_resource(crate::sound::Recorded::default());
    // (Not a cockpit's: the sounds are not muffled and nothing magnifies.)
    view.view = crate::camera::View::Chase;
    let cam = commands
        .spawn((
            Camera3d::default(),
            crate::camera::EyeCamera,
            bevy_fast_clouds::CloudCamera,
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            Projection::Perspective(PerspectiveProjection {
                near: 0.5,
                far: 600_000.0,
                ..default()
            }),
            bevy::render::camera::MipBias(crate::camera::DESKTOP_MIP_BIAS),
            crate::water_ssr::WaterMirror,
            crate::vga::VgaPicture,
            WorldAnchor,
            WorldPos::default(),
            Transform::default(),
            DespawnOnExit(AppState::Flight),
        ))
        .id();
    crate::camera::spawn_background(
        &mut commands,
        cam,
        &mut meshes,
        &palette,
        crate::camera::MAIN_BACKGROUND_LAYER,
    );
    commands.entity(cam).insert(bevy::camera::visibility::RenderLayers::from_layers(&[
        0,
        crate::camera::MAIN_BACKGROUND_LAYER,
        crate::camera::MAIN_LOD_LAYER,
    ]));
}

fn leave(
    mut commands: Commands,
    mut time: ResMut<Time<Virtual>>,
    mut setup: ResMut<MissionSetup>,
    mut view: ResMut<crate::camera::ViewState>,
    mut clock: ResMut<crate::mfd::MissionClock>,
    mut window: ResMut<super::RecordingsWindow>,
) {
    commands.remove_resource::<Playback>();
    commands.remove_resource::<Drawn>();
    commands.remove_resource::<crate::sound::Recorded>();
    commands.remove_resource::<crate::mission::ActiveMission>();
    time.set_relative_speed(1.0);
    setup.freecam = false;
    view.view = crate::camera::View::Cockpit;
    *clock = default();
    window.show();
}

/// The time goes on at the speed chosen (the flight's own clock, so that the smoke and the
/// flames go with it), or jumps.
#[allow(clippy::too_many_arguments)]
fn advance(
    mut commands: Commands,
    mut p: ResMut<Playback>,
    mut time: ResMut<Time<Virtual>>,
    mut clock: ResMut<crate::mfd::MissionClock>,
    mut explosions: ResMut<Explosions>,
    mut trails: ResMut<crate::trails::Trails>,
    mut block: ResMut<crate::input::InputBlock>,
    theater: Option<Res<Theater>>,
) {
    // The keys are the playback's (`bar`), but for the menu's.
    if !block.0 {
        block.0 = true;
    }
    let p = &mut *p;
    let speed = if p.playing { p.speed } else { 0.0 };
    if time.relative_speed() != speed {
        time.set_relative_speed(speed);
    }
    p.before = p.t;
    p.jumped = false;
    if let Some(t) = p.seek.take() {
        // What was in the air there and then is not here.
        if t < p.t || t - p.t > 1.0 {
            trails.clear(&mut commands);
            explosions.clear = true;
            p.course = None;
            p.jumped = true;
        }
        (p.t, p.before) = (t, t);
    } else {
        p.t += time.delta_secs_f64();
        if p.t >= p.rec.end {
            p.t = p.rec.end;
            p.playing = false;
        }
        blasts(p, &mut explosions, theater.as_deref());
    }
    let seconds = p.rec.seconds_of_day(p.t) as f32;
    clock.start_seconds = 0.0;
    clock.elapsed = Some(seconds);
}

/// This high (m) over the ground an aircraft destroyed comes apart in the air.
const IN_THE_AIR_M: f64 = 30.0;

/// The blasts and the aircraft lost since the last frame.
fn blasts(p: &Playback, explosions: &mut Explosions, theater: Option<&Theater>) {
    let ground = |at: DVec3| theater.map_or(0.0, |t| t.hills.ground_m(at.x, -at.z) as f64);
    let (from, to) = (p.before, p.t);
    explosions.pending.extend(p.new_blasts(ground));
    for o in &p.rec.objects {
        let lost = o.destroyed && o.gone > from && o.gone <= to;
        if lost && matches!(o.kind, Kind::Pilot | Kind::Aircraft) {
            let (pos, _, vel) = o.pose(o.gone);
            if pos.y > ground(pos) + IN_THE_AIR_M {
                explosions.breakups.push(Breakup { pos, vel: vel.as_vec3(), size: size_of(o) });
            }
        }
    }
}

/// The tile objects destroyed (and repaired) by the time shown.
fn tiles(mut p: ResMut<Playback>, mut overrides: ResMut<TileOverrides>) {
    let p = &mut *p;
    let fresh = p.built.is_none();
    let built = p.built.get_or_insert_with(|| overrides.shapes.clone());
    // What the first frame says was so from the start.
    let start = p.rec.tiles.first().map_or(0.0, |c| c.0);
    let due = p.rec.tiles.partition_point(|c| c.0 <= p.t.max(start));
    if due == p.applied && !fresh {
        return;
    }
    let mut set = |(lod, col, row, index): Tile, shape: Option<i32>| match shape {
        Some(s) => overrides.set(lod, col, row, index, s),
        None => overrides.clear(lod, col, row, index),
    };
    if due > p.applied {
        for &(_, tile, shape) in &p.rec.tiles[p.applied..due] {
            set(tile, shape);
        }
    } else {
        // Back in time: as they were by then, whatever changed since.
        let mut then = built.clone();
        for &(_, tile, shape) in &p.rec.tiles[..due] {
            match shape {
                Some(s) => then.insert(tile, s),
                None => then.remove(&tile),
            };
        }
        for (_, tile, _) in &p.rec.tiles[due..p.applied] {
            set(*tile, then.get(tile).copied());
        }
    }
    p.applied = due;
}

/// The models drawn, by object.
#[derive(Resource, Default)]
struct Drawn {
    objects: HashMap<usize, Visual>,
    materials: HashMap<u8, Handle<PaletteMaterial>>,
    /// The names' models, for a recording that does not say them.
    data: Option<Option<stealth_sim::SimData>>,
}

struct Visual {
    entity: Entity,
    /// An aircraft's dot far away; a missile's glow and a round's dot (their looks).
    dot: Option<draw::SpotDot>,
    /// A swinging wing's schedule, a helicopter, how high its middle is over its place.
    model: i32,
    lift: f32,
}

/// Seconds a missile's motor burns.
const MOTOR_SECS: f64 = 6.0;
/// A round's streak: seconds of its flight.
const STREAK_SECS: f64 = 0.04;
/// Contrails form above this (m, as drawn; `trails::CONTRAIL_VIEW_Z`).
const CONTRAIL_M: f64 = crate::trails::CONTRAIL_VIEW_Z as f64 * WU;
/// At most this many models come up in a frame (a jump in time).
const SPAWNS: usize = 150;

pub(super) fn flyable(o: &Object) -> Option<AircraftKind> {
    AircraftKind::ALL.into_iter().find(|k| o.kind == Kind::Pilot && k.name() == o.name)
}

fn size_of(o: &Object) -> AircraftSize {
    match flyable(o) {
        Some(k) => draw::aircraft_size(k.spec().model_number()),
        None => draw::aircraft_size(draw::aircraft_model(o.model.unwrap_or(1))),
    }
}

/// The model of an AI aircraft or a weapon the recording only has the name of.
fn model_by_name(o: &Object, data: &stealth_sim::SimData) -> Option<i32> {
    match o.kind {
        Kind::Missile | Kind::Bomb => {
            data.missiles.iter().find(|m| m.name == o.name).map(|m| m.model as i32)
        }
        _ => data.aircraft.iter().find(|a| a.name == o.name).map(|a| a.model as i32),
    }
}

fn unit_by_name(o: &Object) -> Option<stealth_sim::aaa::GroundKind> {
    crate::reference::UNITS.iter().map(|u| u.0).find(|k| k.name_on(o.blue) == o.name)
}

/// Puts everything there is at the time shown in its place.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn objects(
    mut commands: Commands,
    p: Res<Playback>,
    drawn: ResMut<Drawn>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    theater: Option<Res<Theater>>,
    deck_motion: Res<crate::sea::Decks>,
    mut q: Query<
        (&mut WorldPos, &mut Transform, Option<&mut ModelState>, &mut Visibility),
        With<SimObject>,
    >,
    smoking: Query<(Has<crate::trails::SceneSmoke>, Has<crate::trails::Contrails>)>,
) {
    let Some(theater) = theater else { return };
    let drawn = drawn.into_inner();
    let lights = assets.palette.lights_on();
    let globals = assets.palette.globals.clone();
    let t = p.t;
    // A vehicle knocked out stays as a wreck.
    let shown = |o: &Object| {
        o.kind != Kind::Unseen
            && (o.there(t) || (o.kind == Kind::Ground && o.destroyed && t >= o.from()))
    };
    drawn.objects.retain(|&i, v| {
        let keep = p.rec.objects.get(i).is_some_and(shown);
        if !keep {
            commands.entity(v.entity).try_despawn();
        }
        keep
    });
    let mut room = SPAWNS;
    for (i, o) in p.rec.objects.iter().enumerate().filter(|(_, o)| shown(o)) {
        if !drawn.objects.contains_key(&i) {
            if room == 0 {
                continue;
            }
            let mut spawn = Spawn {
                commands: &mut commands,
                library: &mut library,
                server: &server,
                assets: &assets,
                materials: &mut materials,
                theater: &theater,
            };
            let Some(v) = spawn.object(o, drawn) else { continue };
            drawn.objects.insert(i, v);
            room -= 1;
            // (There from the next frame on.)
            continue;
        }
        let Some(v) = drawn.objects.get_mut(&i) else { continue };
        let Ok((mut pos, mut tf, state, mut vis)) = q.get_mut(v.entity) else { continue };
        let (mut at, mut rot, vel) = o.pose(t);
        let age = t - o.from();
        let speed = vel.length();
        match o.kind {
            Kind::Pilot | Kind::Aircraft => {
                let helicopter = flyable(o)
                    .map_or_else(|| draw::helicopter_model(v.model), |k| k.spec().helicopter);
                let gear = !helicopter && o.gear_down(t).unwrap_or(false);
                // (The AI's stand on their wheels as in the flight, `sim_render::sync_objects`.)
                if o.kind == Kind::Aircraft
                    && let Some(depth) = crate::aircraft::gear_depth(v.model)
                {
                    let alt = at.y / WU;
                    let settle =
                        if speed < 0.5 { 1.0 } else { (1.0 - (alt - 12.0) / 48.0).clamp(0.0, 1.0) };
                    at.y -= settle * (12.0 * WU - depth as f64);
                }
                if let Some((lift, tilt)) =
                    crate::sea::on_deck(&theater.decks, &deck_motion.motion, at)
                {
                    at.y += lift;
                    rot = tilt * rot;
                }
                at += (rot * Vec3::Y * v.lift).as_dvec3();
                if let Some(dot) = v.dot.as_mut() {
                    let look = if lights { draw::SPOT_NIGHT } else { draw::SPOT };
                    draw::spot_look(&mut commands, dot, look, |c| {
                        draw::solid_material(&mut drawn.materials, &mut materials, &globals, c)
                    });
                }
                if let Some(mut s) = state {
                    aircraft_state(&mut s, o, v.model, gear, lights, speed as f32);
                }
                let trail = !helicopter && at.y > CONTRAIL_M && speed > 50.0;
                if smoking.get(v.entity).is_ok_and(|s| s.1 != trail) {
                    let mut e = commands.entity(v.entity);
                    if trail {
                        e.insert(crate::trails::Contrails(vec![Vec3::new(0.0, 0.0, 8.0)]));
                    } else {
                        e.remove::<crate::trails::Contrails>();
                    }
                }
            }
            Kind::Missile => {
                let burning = age < MOTOR_SECS;
                if let Some(dot) = v.dot.as_mut() {
                    let look = match (burning, lights) {
                        (true, _) => draw::TRACER,
                        (false, true) => draw::COASTING_NIGHT,
                        (false, false) => draw::COASTING,
                    };
                    draw::spot_look(&mut commands, dot, look, |c| {
                        draw::solid_material(&mut drawn.materials, &mut materials, &globals, c)
                    });
                }
                if smoking.get(v.entity).is_ok_and(|s| s.0 != burning) {
                    let mut e = commands.entity(v.entity);
                    if burning {
                        let tail = draw::missile_tail_m(v.model);
                        e.insert(crate::trails::SceneSmoke(vec![tail]));
                    } else {
                        e.remove::<crate::trails::SceneSmoke>();
                    }
                }
                if let Some(mut s) = state
                    && s.0[14] != burning as i16
                {
                    s.0[14] = burning as i16;
                }
            }
            Kind::Ground => {
                let wreck = o.destroyed && t >= o.gone;
                let (place, turned) = on_the_ground(o, at, rot, &theater);
                (at, rot) = (place, turned);
                if let Some(mut s) = state {
                    let ship = o.unit.is_some_and(|k| k.ship());
                    let on = lights && !wreck;
                    let want = [
                        (1, wreck),
                        (10, on),
                        (11, on),
                        (draw::UNDER_WAY_SLOT, ship && speed > 1.0),
                    ];
                    if want.iter().any(|&(k, x)| s.0[k] != x as i16) {
                        for (k, x) in want {
                            s.0[k] = x as i16;
                        }
                    }
                }
            }
            Kind::Round => {
                let streak = (vel * STREAK_SECS).as_vec3();
                rot = Quat::from_rotation_arc(Vec3::Z, -streak.normalize_or(Vec3::NEG_Z));
                tf.scale = Vec3::new(1.0, 1.0, streak.length().max(0.01));
            }
            // They fall from where they were let go.
            Kind::Flare => at.y -= 60.0 * WU * age,
            Kind::Chaff => at.y -= 15.0 * WU * age,
            Kind::Bomb | Kind::Unseen => {}
        }
        pos.0 = at;
        tf.rotation = rot;
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// An aircraft's moving parts and lights (`sim_render`'s slots).
fn aircraft_state(
    s: &mut ModelState,
    o: &Object,
    model: i32,
    gear: bool,
    lights: bool,
    speed: f32,
) {
    let on = lights as i16;
    let mut want = vec![(10, on), (11, on)];
    let swing = match flyable(o) {
        Some(k) => {
            let spec = k.spec();
            // (What hangs on these is part of the pod's pylon.)
            let hung = matches!(k, AircraftKind::A6 | AircraftKind::F14 | AircraftKind::F111);
            want.extend([
                (5, gear as i16),
                (6, if gear { 2 } else { -1 }),
                (12, on),
                (crate::stores::STORES_SLOT, hung as i16),
            ]);
            spec.swing_wing.then(|| spec.flight().aero.swing_wing).flatten()
        }
        None => {
            let special = matches!(model, 1 | 10 | 15);
            want.extend([
                (5, (gear && !special) as i16),
                (13, (!gear && !special) as i16),
                (12, on),
                (14, special as i16),
            ]);
            draw::swing_wing_of(model)
        }
    };
    if let Some(w) = swing {
        let at = w.scheduled(speed / 0.514_444 / draw::AI_SOUND_KNOTS, gear);
        let (r, l) = crate::aircraft::wing_slot_values(at, w.forward, w.back);
        let (sr, sl) = crate::aircraft::WING_SLOTS;
        want.extend([(sr, r), (sl, l)]);
    }
    if want.iter().any(|&(k, x)| s.0[k] != x) {
        for (k, x) in want {
            s.0[k] = x;
        }
    }
}

/// A ground unit on the ground drawn (a ship on the sea, a truck on a bridge's deck), leaning
/// with its slope.
fn on_the_ground(o: &Object, at: DVec3, rot: Quat, theater: &Theater) -> (DVec3, Quat) {
    let level = |y: f64| DVec3::new(at.x, y, at.z);
    if o.unit.is_some_and(|k| k.ship()) {
        return (level(0.0), rot);
    }
    if o.unit.is_some_and(|k| k.supply())
        && let Some(deck) = theater.roads.deck_height(at.x, -at.z, draw::VEHICLE_DECK_REACH)
    {
        return (level(deck), rot);
    }
    let ground = |p: DVec3| theater.hills.ground_m(p.x, -p.z) as f64;
    let slope = |axis: Vec3| {
        let d = (rot * axis).as_dvec3() * draw::VEHICLE_SLOPE_SPAN;
        ((ground(at + d) - ground(at - d)) / (2.0 * draw::VEHICLE_SLOPE_SPAN)).atan() as f32
    };
    let lean = Quat::from_rotation_x(slope(Vec3::NEG_Z)) * Quat::from_rotation_z(slope(Vec3::X));
    (level(ground(at)), rot * lean)
}

/// What models are spawned with.
struct Spawn<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    library: &'a mut ModelLibrary,
    server: &'a AssetServer,
    assets: &'a ModelAssets<'a>,
    materials: &'a mut Assets<PaletteMaterial>,
    theater: &'a Theater,
}

impl Spawn<'_, '_, '_> {
    /// Spawns an object's model, None while its file is loading.
    fn object(&mut self, o: &Object, drawn: &mut Drawn) -> Option<Visual> {
        match o.kind {
            Kind::Pilot => self.pilot(o),
            Kind::Aircraft | Kind::Missile | Kind::Bomb => self.model(o, drawn),
            Kind::Ground => self.unit(o),
            Kind::Round | Kind::Flare | Kind::Chaff => Some(self.dot(o, drawn)),
            Kind::Unseen => None,
        }
    }

    fn pilot(&mut self, o: &Object) -> Option<Visual> {
        let spec = flyable(o).unwrap_or_default().spec();
        let file = self.library.load(self.server, crate::model_files::file_of_node(spec.model));
        let e = self.assets.spawn(self.commands, &file, spec.model, LEVEL_AIRCRAFT, true)?;
        let who = match o.id {
            PLAYER => crate::livery::Who::Own,
            id => crate::livery::Who::Remote((id & 0xFF) as u8),
        };
        self.commands.entity(e).insert((
            SimObject,
            WorldPos::default(),
            Transform::from_scale(Vec3::splat(AIRCRAFT_MODEL_SCALE as f32)),
            Visibility::Hidden,
            LodRange(draw::FRIENDLY_LOD_RANGE),
            crate::livery::Wearer::new(spec.model, who),
        ));
        let dot = draw::spawn_spot_dot(self.commands, self.assets, e, draw::SPOT_METRES);
        Some(Visual {
            entity: e,
            dot: Some(dot),
            model: spec.model_number(),
            lift: spec.model_lift,
        })
    }

    /// An AI aircraft or a weapon.
    fn model(&mut self, o: &Object, drawn: &mut Drawn) -> Option<Visual> {
        let model = o.model.or_else(|| {
            let data = drawn.data.get_or_insert_with(|| crate::combat::load_sim_data().ok());
            model_by_name(o, data.as_ref()?)
        });
        let aircraft = o.kind == Kind::Aircraft;
        // (Nothing known: some fighter, some missile.)
        let model = model.unwrap_or(if aircraft { 1 } else { 50 });
        let model = if aircraft { draw::aircraft_model(model) } else { model };
        let file = self.library.load(self.server, draw::model_file(model));
        let friendly = aircraft && o.blue;
        let e = draw::spawn_model(self.commands, self.assets, &file, model, friendly)?;
        self.commands.entity(e).insert(Visibility::Hidden);
        let dot = match o.kind {
            Kind::Aircraft => {
                let node = crate::model_files::node_of(model);
                self.commands.entity(e).insert(crate::livery::Wearer::side(node, o.blue));
                if friendly {
                    self.commands.entity(e).insert(LodRange(draw::FRIENDLY_LOD_RANGE));
                }
                let metres = if draw::helicopter_model(model) {
                    draw::SPOT_HELICOPTER_METRES
                } else if model >= draw::REMAKE_MODELS {
                    draw::SPOT_DRONE_METRES
                } else {
                    draw::SPOT_METRES
                };
                Some(draw::spawn_spot_dot(self.commands, self.assets, e, metres))
            }
            Kind::Missile => {
                // Its motor's glow, at its tail.
                let tail = draw::missile_tail_m(model) / AIRCRAFT_MODEL_SCALE as f32;
                let tag = crate::palette_material::mesh_tag(LEVEL_AIRCRAFT, 0, true);
                let d = self
                    .commands
                    .spawn((
                        crate::dots::DotLight::bundle(tail, &self.assets.dots, tag),
                        Visibility::Hidden,
                    ))
                    .id();
                self.commands.entity(e).add_child(d);
                Some((d, 0))
            }
            _ => None,
        };
        Some(Visual { entity: e, dot, model, lift: 0.0 })
    }

    fn unit(&mut self, o: &Object) -> Option<Visual> {
        let kind = o.unit.or_else(|| unit_by_name(o))?;
        let desert = crate::sam_models::desert(crate::models::library_of(&self.theater.id));
        let (file, node, scale) = draw::unit_node(kind, None, desert);
        let file = self.library.load(self.server, file);
        let e = draw::spawn_node(self.commands, self.assets, &file, &node, scale, false)?;
        self.commands.entity(e).insert((LodRange(draw::AAA_LOD_RANGE), Visibility::Hidden));
        if let Some(w) = crate::livery::Wearer::ground(&node) {
            self.commands.entity(e).insert(w);
        }
        Some(Visual { entity: e, dot: None, model: 0, lift: 0.0 })
    }

    /// A round's streak, a flare, a cloud of chaff.
    fn dot(&mut self, o: &Object, drawn: &mut Drawn) -> Visual {
        let colour = match o.kind {
            Kind::Flare => draw::FLARE,
            Kind::Chaff => draw::CHAFF,
            _ if o.blue => draw::TRACER,
            _ => draw::ENEMY_TRACER,
        };
        let globals = &self.assets.palette.globals;
        let material = draw::solid_material(&mut drawn.materials, self.materials, globals, colour);
        let entity = if o.kind == Kind::Round {
            draw::spawn_tracer(self.commands, material)
        } else {
            let puffs = [Vec3::ZERO, Vec3::new(6.0, 2.0, 3.0), Vec3::new(-5.0, -3.0, 4.0)];
            let n = if o.kind == Kind::Flare { 1 } else { puffs.len() };
            let far = if o.kind == Kind::Flare { TAG_DOT_FAR } else { 0 };
            let e = draw::spawn_dot_scaled(self.commands, self.assets, material, &puffs[..n], far);
            if o.kind == Kind::Flare {
                self.commands.entity(e).insert(crate::lighting::LightEmitter {
                    color: Vec3::new(2.0, 1.8, 1.4),
                    range: 150.0,
                });
            }
            e
        };
        Visual { entity, dot: None, model: 0, lift: 0.0 }
    }
}

/// How far (m) the camera is from what it goes with.
fn distance(size: AircraftSize) -> f32 {
    match size {
        AircraftSize::Drone => 14.0,
        AircraftSize::Helicopter | AircraftSize::Fighter => 32.0,
        AircraftSize::Large => 95.0,
    }
}

/// How the free camera flies (m/s; faster with Shift, slower with Ctrl).
const FREE_SPEED: f64 = 150.0;
/// How quickly (1/s) the camera comes round behind a turning aircraft.
const COME_ROUND: f32 = 2.5;
/// The lowest over the ground (m).
const FLOOR_M: f64 = 1.5;

/// The camera: turned with a mouse button held, nearer and further with the wheel, flown with
/// W A S D Q E when free. It goes on by the clock on the wall, playing or not.
#[allow(clippy::too_many_arguments)]
fn camera(
    mut p: ResMut<Playback>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    real: Res<Time<Real>>,
    time: Res<Time<Virtual>>,
    theater: Option<Res<Theater>>,
    menu: Res<crate::flight_menu::FlightMenu>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    mut cam: Query<(&mut WorldPos, &mut Transform), With<crate::camera::EyeCamera>>,
    mut placed: Local<bool>,
) {
    let Ok((mut pos, mut tf)) = cam.single_mut() else { return };
    let p = &mut *p;
    let mine = !menu.open;
    let look =
        mine && !p.pointer_taken && buttons.any_pressed([MouseButton::Left, MouseButton::Right]);
    if look {
        p.yaw -= motion.delta.x * 0.004;
        p.pitch = (p.pitch - motion.delta.y * 0.004).clamp(-1.5, 1.5);
    }
    let notches =
        if mine && !p.pointer_taken { crate::key_guide::wheel_notches(&wheel) } else { 0.0 };
    // Nothing to go with (yet): the camera looks at where it will be.
    if p.before == 0.0 && p.t == 0.0 {
        *placed = false;
    }
    let dt = real.delta_secs().min(0.1);
    let mut clearance = FLOOR_M;
    if let Some(Pickup { at, heading, scale, .. }) = p.watched().filter(|_| !p.free) {
        // Scale the camera floor too, otherwise it pushes a low view above its orbit.
        clearance *= f64::from(scale);
        let foot = theater.as_ref().map_or(at, |t| draw::on_ground(&t.hills, at));
        let course = heading + std::f32::consts::PI + 0.22;
        p.course = Some(course);
        p.zoom = (p.zoom * 0.88f32.powf(notches)).clamp(0.3, 200.0);
        tf.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw - course, p.pitch, 0.0);
        pos.0 = foot + DVec3::Y * (0.88 * f64::from(scale))
            - (tf.forward() * (2.9 * scale * p.zoom)).as_dvec3();
        *placed = true;
    } else if let Some(o) = p.followed.filter(|_| !p.free).and_then(|i| p.rec.objects.get(i)) {
        let (at, rot, vel) = o.pose(p.t.clamp(o.from(), o.gone));
        let ahead = if vel.length() > 5.0 { vel.as_vec3() } else { nose(rot) };
        // (Straight up or down there is no course: the last stays.)
        let level = Vec2::new(ahead.x, ahead.z);
        let wanted = (level.length() > 0.2 * ahead.length()).then(|| level.x.atan2(-level.y));
        let course = match (p.course, wanted) {
            (Some(c), Some(w)) => {
                let turn = (w - c + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                c + turn * (1.0 - (-COME_ROUND * time.delta_secs()).exp())
            }
            (None, Some(w)) => w,
            (c, None) => c.unwrap_or(0.0),
        };
        let far = distance(size_of(o)) * p.zoom;
        p.course = Some(course);
        p.zoom = (p.zoom * 0.88f32.powf(notches)).clamp(0.3, 200.0);
        tf.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw - course, p.pitch, 0.0);
        pos.0 = at + DVec3::Y * 2.0 - (tf.forward() * far).as_dvec3();
        *placed = true;
    } else {
        if !std::mem::replace(&mut *placed, true) {
            // No aircraft in it at all: over the middle of the world.
            pos.0 = wu_to_bevy(524_288.0, 524_288.0, 4000.0);
        }
        tf.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw, p.pitch, 0.0);
        let mut dir = Vec3::ZERO;
        for (k, d) in crate::camera::FREE_KEYS.into_iter().zip([
            tf.forward().as_vec3(),
            -tf.forward().as_vec3(),
            -tf.right().as_vec3(),
            tf.right().as_vec3(),
            Vec3::NEG_Y,
            Vec3::Y,
        ]) {
            if mine && keys.pressed(k) {
                dir += d;
            }
        }
        let mut speed = FREE_SPEED;
        if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            speed *= 10.0;
        }
        if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
            speed *= 0.1;
        }
        pos.0 += (dir.normalize_or_zero() * dt).as_dvec3() * speed;
        pos.0 += (tf.forward() * notches * 60.0).as_dvec3();
    }
    if let Some(t) = theater {
        let floor = t.hills.ground_m(pos.0.x, -pos.0.z) as f64 + clearance;
        pos.0.y = pos.0.y.max(floor);
    }
    viewpoint.altitude_wu = (pos.0.y / WU) as f32;
}

impl Playback {
    /// The free camera starts where the camera is, looking the same way; back at the aircraft
    /// it is behind it again.
    pub(super) fn set_free(&mut self, free: bool) {
        if free == self.free {
            return;
        }
        if free {
            self.yaw -= self.course.unwrap_or(0.0);
        } else {
            (self.yaw, self.pitch) = (0.0, CHASE_PITCH);
            self.course = None;
        }
        self.free = free && !self.rec.objects.is_empty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recording() -> Recording {
        let (lon, lat) = crate::world::geo_origin("cuba");
        let text = format!(
            "FileType=text/acmi/tacview\nFileVersion=2.2\n0,ReferenceLongitude={lon}\n\
             0,ReferenceLatitude={lat}\n#0\n100,T=1|1|900|0|0|0,Type=Air+FixedWing,Name=Rafale C\n\
             1001,T=1|1|900|0|0|0,Type=Air+FixedWing,Name=MiG-29,Color=Red\n\
             //SM89 tile 1 2 3 4 5\n#10\n//SM89 tile 1 2 3 4 6\n//SM89 tile 0 0 0 0 7\n\
             #20\n0,Event=Destroyed|1001|\n-1001\n//SM89 tile 1 2 3 4\n\
             1002,T=1|1|900|0|0|0,Type=Air+FixedWing,Name=MiG-29,Color=Red\n#30\n"
        );
        super::super::acmi::parse(text.as_bytes(), &Default::default()).unwrap()
    }

    #[test]
    fn the_camera_goes_from_one_aircraft_to_the_next() {
        let mut p = Playback::new(recording());
        let id = |p: &Playback| p.object().unwrap().id;
        assert_eq!(id(&p), PLAYER);
        assert_eq!(flyable(p.object().unwrap()), Some(AircraftKind::Rafale));
        p.follow_next(1);
        assert_eq!(id(&p), 0x1001);
        p.follow_next(1);
        assert_eq!(id(&p), PLAYER);
        p.t = 25.0;
        p.follow_next(-1);
        assert_eq!(id(&p), 0x1002);
        p.set_free(true);
        assert!(p.object().is_none());
        assert_eq!(p.losses, [(20.0, false)]);
    }

    #[test]
    fn rescue_view_follows_the_playhead() {
        let mut p = Playback::new(recording());
        p.rescue = vec![Pickup { id: 2, at: DVec3::ZERO, heading: 0.0, scale: 1.0 }];
        p.watching = Some(0);
        p.rec.pickups = vec![(2, 12.0)];
        assert!(p.object().is_none());
        p.t = 12.0;
        assert_eq!(p.object().unwrap().id, PLAYER);
        p.t = 3.0;
        assert!(p.object().is_none());
        p.follow_next(1);
        assert_eq!(p.object().unwrap().id, PLAYER);
        p.follow_next(-1);
        assert!(p.object().is_none());
        p.follow_next(-1);
        assert_eq!(p.object().unwrap().id, 0x1001);
        p.follow_next(1);
        assert!(p.object().is_none());
    }

    /// The tile objects are the same at a time whichever way it was reached.
    #[test]
    fn tiles_go_back_in_time() {
        let mut app = App::new();
        let mut overrides = TileOverrides::default();
        overrides.set(0, 0, 0, 0, 1);
        app.insert_resource(Playback::new(recording()))
            .insert_resource(overrides)
            .add_systems(Update, tiles);
        let mut at = |t: f64| {
            app.world_mut().resource_mut::<Playback>().t = t;
            app.update();
            let shapes = &app.world().resource::<TileOverrides>().shapes;
            (shapes.get(&(1, 2, 3, 4)).copied(), shapes.get(&(0, 0, 0, 0)).copied())
        };
        let (start, middle, end) = ((Some(5), Some(1)), (Some(6), Some(7)), (None, Some(7)));
        assert_eq!([at(0.0), at(12.0), at(22.0)], [start, middle, end]);
        assert_eq!([at(12.0), at(1.0), at(29.0)], [middle, start, end]);
    }

    #[test]
    fn speeds_step_up_and_down() {
        let mut p = Playback::new(recording());
        p.step_speed(1);
        assert_eq!(p.speed, 2.0);
        for _ in 0..9 {
            p.step_speed(1);
        }
        assert_eq!(p.speed, FASTEST);
        for _ in 0..9 {
            p.step_speed(-1);
        }
        assert_eq!(p.speed, 0.25);
    }
}
