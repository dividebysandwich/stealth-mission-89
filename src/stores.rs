//! The stores the flyable jets hang on their pylons and rails (`assets/models/stores.json`,
//! written by tools/models/aircraft.py with the models of the stores and their racks): drawn
//! on the own aircraft (outside and from the cockpit) as loaded, each round gone once it has
//! left. The simulation launches each from where it hangs (`Sim::set_hardpoints`), and a store
//! that has just left is drawn from its rail at first, going over to its flight path (no jump
//! as it changes from the aircraft's model to its own).

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy::math::Affine3A;
use bevy::prelude::*;
use serde::Deserialize;

use crate::combat::Combat;
use crate::flight::Player;
use crate::models::{ModelAssets, ModelLibrary, ModelState};
use crate::player::{AIRCRAFT_MODEL_SCALE, OwnModel, OwnModelInterior};
use crate::world::WorldPos;

/// Seconds a store that has left is drawn going over from its rail to its flight path.
const RELEASE_BLEND: f32 = 0.5;
/// State slot hiding the AI's own wingtip Sidewinders on the flyable F-16 (its stores are hung
/// here instead) and showing the flown A-6's TRIM pod; 1 on the own aircraft.
pub const STORES_SLOT: usize = 28;
/// The camera pod's and the fuel tank's weapon types: never released.
const CAMERA: i32 = 16;
const FUEL_TANK: i32 = 17;
/// The JP233 dispenser's: it stays on its pylon, empty, after dispensing.
const JP233: i32 = stealth_sim::jp233::JP233_WEAPON;
/// State slot of the bay doors (0 shut, 1 half open, 2 open): a bay station's stores show only
/// while they are open.
const BAY_SLOT: usize = 8;
/// State slot showing a missile's motor flame (`_s14v1`).
const MOTOR_SLOT: usize = 14;
/// A SLAM-ER's wings: folded on the pylon (0), open once it has dropped clear (1)
/// (tools/models/stores.py `WINGS_SLOT`).
const WINGS_SLOT: usize = 15;

#[derive(Deserialize)]
struct Table {
    /// Weapon type -> its store's model number.
    models: HashMap<u8, i32>,
    /// Jet model number -> its stations, in loadout order.
    jets: HashMap<i32, Vec<Station>>,
}

#[derive(Deserialize)]
struct Station {
    station: usize,
    /// Suffix of the model's `_lod0` node the stores hang from ("" the airframe, else a
    /// part's: the Tornado's pylons turning against the sweep).
    parent: String,
    /// Model units in the parent's frame (Blender's: x right, y forward, z up) and degrees
    /// (the store's top turned right).
    at: [f32; 3],
    roll: f32,
    /// "bay": in a weapon bay (the F-35C's), drawn while the bay doors are open.
    #[serde(default)]
    kind: String,
    /// Weapon type -> its rack's model and its rounds' lugs (x, y, z, roll), the last one
    /// first to leave.
    loads: HashMap<u8, Load>,
    /// Weapon type -> the jet's own model of that store (the Rafale's tanks).
    #[serde(default)]
    models: HashMap<u8, i32>,
}

#[derive(Deserialize)]
struct Load {
    rack: Option<i32>,
    rounds: Vec<[f32; 4]>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/models/stores.json"))
        .expect("assets/models/stores.json")
});

/// Every model the stores table draws: the stores, their racks and the jets they hang on.
#[cfg(test)]
pub fn table_models() -> Vec<i32> {
    let racks = TABLE.jets.values().flatten().flat_map(|s| s.loads.values().filter_map(|l| l.rack));
    let own = TABLE.jets.values().flatten().flat_map(|s| s.models.values().copied());
    TABLE
        .models
        .values()
        .copied()
        .chain(TABLE.jets.keys().copied())
        .chain(racks)
        .chain(own)
        .collect()
}

/// The model drawn for a store of weapon type `w` that has left a station.
pub fn weapon_model(w: i32) -> Option<i32> {
    u8::try_from(w).ok().and_then(|w| TABLE.models.get(&w).copied())
}

/// The stations of aircraft model `model` (e.g. "aircraft_023"), if it hangs stores.
fn stations(model: &str) -> Option<&'static [Station]> {
    let n: i32 = model.strip_prefix("aircraft_")?.parse().ok()?;
    TABLE.jets.get(&n).map(Vec::as_slice)
}

/// Blender's frame (x right, y forward, z up) to the models' glTF frame (x right, y up, z aft).
fn gltf(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

/// A store's attitude rolled `roll` degrees (its top to the right) about its axis.
fn rolled(roll: f32) -> Quat {
    Quat::from_rotation_z(-roll.to_radians())
}

pub struct StoresPlugin;

impl Plugin for StoresPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                aim_hardpoints
                    .before(crate::combat::CombatSystems)
                    .run_if(resource_exists::<Combat>),
                (
                    (own_loads, hang_stores.after(crate::sim_render::sync_remote_pilots)).chain(),
                    // After the loads are this frame's: the round that left is the one past
                    // those still on its station.
                    release_stores
                        .after(own_loads)
                        .after(crate::sim_render::sync_objects)
                        .after(crate::sim_render::sync_remote_pilots),
                    fall,
                )
                    .in_set(crate::sim_render::SimRenderSystems)
                    .after(crate::combat::CombatSystems)
                    .run_if(resource_exists::<Combat>),
            )
                .run_if(in_state(crate::settings::AppState::Flight)),
        );
    }
}

/// The stores a jet's model hangs (the own aircraft's, outside and seen from the cockpit, and
/// the other pilots'): its model, and per station the weapon type (-1 none) and the rounds
/// left on it.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct StoreLoads {
    pub model: &'static str,
    pub loads: Vec<(i32, i32)>,
}

impl StoreLoads {
    /// Another pilot's, as sent (`RemotePilot::stores`); None if his model hangs none or none
    /// were sent (an older game's).
    pub fn remote(model: &'static str, stores: &[(u8, u8)]) -> Option<Self> {
        if stores.is_empty() {
            return None;
        }
        stations(model)?;
        let loads = stores.iter().map(|&(w, n)| (if w == 255 { -1 } else { w as i32 }, n as i32));
        Some(Self { model, loads: loads.collect() })
    }
}

/// What a model has hung: per station, the weapon type, its rounds' and its rack's entities.
#[derive(Component, Default)]
pub struct Hung {
    #[allow(clippy::type_complexity)]
    stations: Vec<Option<(i32, Vec<Entity>, Option<Entity>)>>,
    /// Frames spent looking for a station's node not spawned yet.
    waited: u32,
    /// The model's world position a moment ago (and when: elapsed seconds) and its velocity
    /// (m/s) since, which jettisoned stores fall away with.
    world: Option<(bevy::math::DVec3, f64)>,
    vel: Vec3,
}

/// A jettisoned store (or its rack) falling away unarmed until it reaches the ground.
#[derive(Component)]
struct Falling {
    /// m/s, Bevy axes.
    vel: Vec3,
    age: f32,
}

/// Faster than this (m/s) a model is flying: stores emptied from its stations were jettisoned
/// and fall (on the ground they were unloaded).
const FLYING: f32 = 20.0;
/// Seconds over which a model's velocity is measured.
const VEL_SPAN: f64 = 0.25;
/// Horizontal drag of a falling store (1/s).
const FALL_DRAG: f32 = 0.12;

/// Jettisoned stores fall (gravity, a little drag, a slow nose-down tumble) until they reach
/// the ground or have fallen for a minute and a half.
fn fall(
    mut commands: Commands,
    time: Res<Time>,
    theater: Option<Res<crate::world::Theater>>,
    mut q: Query<(Entity, &mut Falling, &mut WorldPos, &mut Transform)>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    for (e, mut f, mut p, mut tf) in &mut q {
        f.age += dt;
        f.vel.y -= 9.81 * dt;
        let keep = 1.0 - FALL_DRAG * dt;
        f.vel.x *= keep;
        f.vel.z *= keep;
        p.0 += (f.vel * dt).as_dvec3();
        tf.rotate_local_x(-0.25 * dt);
        let ground = theater.as_ref().map_or(0.0, |t| t.hills.ground_m(p.0.x, -p.0.z) as f64);
        if p.0.y <= ground || f.age > 90.0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// Frames to wait for a model's nodes before giving up on the stations hung from them.
const NODE_WAIT: u32 = 600;

/// The own aircraft's models hang what the simulation has loaded.
#[allow(clippy::type_complexity)]
fn own_loads(
    mut commands: Commands,
    combat: Res<Combat>,
    settings: Res<crate::settings::Settings>,
    mut holders: Query<
        (Entity, Option<&mut StoreLoads>),
        Or<(With<OwnModel>, With<OwnModelInterior>)>,
    >,
) {
    let model = settings.aircraft.spec().model;
    if stations(model).is_none() {
        return;
    }
    let loads = combat.sim.bays().0.to_vec();
    for (e, has) in &mut holders {
        match has {
            Some(mut l) => {
                if l.model != model || l.loads != loads {
                    *l = StoreLoads { model, loads: loads.clone() };
                }
            }
            None => {
                commands.entity(e).insert(StoreLoads { model, loads: loads.clone() });
            }
        }
    }
}

/// The stores hung on the models as loaded, each round shown while it is still on its station.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
fn hang_stores(
    mut commands: Commands,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut holders: Query<(
        Entity,
        &StoreLoads,
        Option<&mut Hung>,
        Has<OwnModelInterior>,
        Option<&ModelState>,
    )>,
    names: Query<(Entity, &Name)>,
    parents: Query<&ChildOf>,
    mut shown: Query<&mut Visibility>,
    (globals, origin, time): (
        Query<&GlobalTransform>,
        Res<crate::world::FloatingOrigin>,
        Res<Time>,
    ),
) {
    let file = library.load(&server, "aircraft");
    for (holder, loads, hung, interior, state) in &mut holders {
        let bay_open = state.is_some_and(|s| s.0[BAY_SLOT] != 0);
        let Some(stations) = stations(loads.model) else { continue };
        let Some(mut hung) = hung else {
            commands.entity(holder).insert(Hung::default());
            continue;
        };
        // How fast the model flies: from its world position over a quarter of a second (frame
        // to frame its fixed-step motion jitters).
        if let Ok(g) = globals.get(holder) {
            let at = origin.origin + g.translation().as_dvec3();
            let now = time.elapsed_secs_f64();
            match hung.world {
                Some((was, then)) if now - then >= VEL_SPAN => {
                    let v = ((at - was) / (now - then)).as_vec3();
                    hung.vel = if v.length() < 1500.0 { v } else { hung.vel };
                    hung.world = Some((at, now));
                }
                Some(_) => {}
                None => hung.world = Some((at, now)),
            }
        }
        let flying = !interior && hung.vel.length() > FLYING;
        hung.stations.resize_with(stations.len(), || None);
        for (k, st) in stations.iter().enumerate() {
            let (w, left) = loads.loads.get(st.station).copied().unwrap_or((-1, 0));
            let load = u8::try_from(w).ok().and_then(|w| st.loads.get(&w));
            if hung.stations[k].as_ref().map(|h| h.0) != load.map(|_| w) {
                if let Some((_, rounds, rack)) = hung.stations[k].take() {
                    // Jettisoned in flight: what still hung there falls away.
                    let jettisoned = flying && w < 0;
                    for e in rounds.into_iter().chain(rack) {
                        let hidden = shown.get(e).is_ok_and(|v| *v == Visibility::Hidden);
                        match globals.get(e) {
                            Ok(g) if jettisoned && !hidden => {
                                let (scale, rotation, translation) =
                                    g.to_scale_rotation_translation();
                                commands
                                    .spawn((
                                        Falling { vel: hung.vel, age: 0.0 },
                                        WorldPos(origin.origin + translation.as_dvec3()),
                                        Transform { translation, rotation, scale },
                                        Visibility::Inherited,
                                        DespawnOnExit(crate::settings::AppState::Flight),
                                    ))
                                    .add_child(e);
                                commands.entity(e).insert(Transform::IDENTITY);
                            }
                            _ => {
                                commands.entity(e).try_despawn();
                            }
                        }
                    }
                }
                let Some(load) = load else { continue };
                if hung.waited > NODE_WAIT {
                    continue;
                }
                // The node the station hangs from (the cockpit view's airframe is the holder).
                let node = format!("{}_lod0{}", loads.model, st.parent);
                let parent = if interior && st.parent.is_empty() {
                    Some(holder)
                } else {
                    names.iter().find_map(|(e, n)| {
                        (n.as_str() == node && parents.iter_ancestors(e).any(|a| a == holder))
                            .then_some(e)
                    })
                };
                // Not spawned yet: next frame.
                let Some(parent) = parent else {
                    hung.waited += 1;
                    continue;
                };
                let mut spawn = |model: i32, at: [f32; 3], roll: f32| {
                    let e = assets.spawn(
                        &mut commands,
                        &file,
                        &format!("aircraft_{model:03}"),
                        crate::palette_material::LEVEL_AIRCRAFT,
                        true,
                    )?;
                    commands.entity(e).insert((
                        Transform::from_translation(gltf(at)).with_rotation(rolled(roll)),
                        Visibility::Inherited,
                    ));
                    commands.entity(parent).add_child(e);
                    Some(e)
                };
                // The jet's own model of the store (the Rafale's tanks), else the store's.
                let model = st.models.get(&(w as u8)).copied().unwrap_or(TABLE.models[&(w as u8)]);
                let rounds: Option<Vec<Entity>> =
                    load.rounds.iter().map(|r| spawn(model, [r[0], r[1], r[2]], r[3])).collect();
                let Some(rounds) = rounds else { continue };
                let rack = load.rack.and_then(|m| spawn(m, st.at, st.roll));
                hung.stations[k] = Some((w, rounds, rack));
            }
            // The rounds still there: the first `left` of them (the camera pod, a tank used up,
            // an empty JP233 and a rocket pod, a round its rockets, stay on).
            let stays =
                matches!(w, CAMERA | FUEL_TANK | JP233) || stealth_sim::rockets::rocket_weapon(w);
            let shut = st.kind == "bay" && !bay_open;
            if let Some((_, rounds, _)) = &hung.stations[k] {
                for (i, &e) in rounds.iter().enumerate() {
                    if let Ok(mut v) = shown.get_mut(e) {
                        v.set_if_neq(if !shut && (stays || (i as i32) < left) {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        });
                    }
                }
            }
        }
    }
}

/// Where each station's next store hangs on the own aircraft (from the model as last drawn),
/// for the simulation to launch it from there.
#[allow(clippy::type_complexity)]
fn aim_hardpoints(
    mut combat: ResMut<Combat>,
    settings: Res<crate::settings::Settings>,
    model: Query<(&GlobalTransform, &Hung), (With<OwnModel>, Without<OwnModelInterior>)>,
    rounds: Query<&GlobalTransform>,
) {
    let spec = settings.aircraft.spec();
    let Some(stations) = stations(spec.model) else { return };
    let Ok((root, hung)) = model.single() else { return };
    let to_model = root.affine().inverse();
    let lift = spec.model_lift;
    let s = AIRCRAFT_MODEL_SCALE as f32;
    let (bays, _) = combat.sim.bays();
    let mut points = vec![[0.0, 0.0, 0.0]; bays.len()];
    for (k, st) in stations.iter().enumerate() {
        let Some(point) = points.get_mut(st.station) else { continue };
        let left = bays[st.station].1;
        let next = hung.stations.get(k).and_then(|h| h.as_ref()).and_then(|(_, r, _)| {
            // A rocket pod's rockets all leave its one store.
            let i = usize::try_from(left - 1).ok()?.min(r.len().checked_sub(1)?);
            rounds.get(*r.get(i)?).ok()
        });
        let p = next.map_or(gltf(st.at), |g| to_model.transform_point3(g.translation()));
        *point = [p.x * s, -p.z * s, p.y * s + lift];
    }
    combat.sim.set_hardpoints(&points);
}

/// A store that has left: drawn from where it hung on the aircraft (in the model's frame),
/// going over to its flight path.
struct Release {
    entity: Entity,
    /// The model it left (the own aircraft's or another pilot's).
    holder: Entity,
    hung: Affine3A,
    age: f32,
}

/// The stores that have just left (their models taking over from the hung rounds), the own and
/// the other pilots', and the motor flames of those in flight.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn release_stores(
    combat: Res<Combat>,
    time: Res<Time>,
    vis: Res<crate::sim_render::SimVisuals>,
    remote: Res<crate::sim_render::RemoteVisuals>,
    own: Query<Entity, (With<OwnModel>, Without<OwnModelInterior>)>,
    holders: Query<(&GlobalTransform, &Hung, &StoreLoads)>,
    player: Query<(&WorldPos, &Transform), (With<Player>, Without<crate::sim_render::SimObject>)>,
    settings: Res<crate::settings::Settings>,
    rounds: Query<&GlobalTransform, Without<crate::sim_render::SimObject>>,
    mut proj: Query<
        (&mut WorldPos, &mut Transform, Option<&mut ModelState>),
        (With<crate::sim_render::SimObject>, Without<Player>),
    >,
    mut releases: Local<Vec<Release>>,
    mut seen: Local<HashMap<(u8, u8), Entity>>,
) {
    // Every store in flight that left a station: (key, its model, the model it left).
    let own_model = own.single().ok();
    let me = combat.sim.active_pilot();
    let mut flying: Vec<((u8, u8), Entity, Option<Entity>, stealth_sim::Projectile)> = Vec::new();
    for (s, m) in combat.sim.projectiles().iter().enumerate() {
        if let Some((e, ..)) = vis.proj[s] {
            flying.push(((me, s as u8), e, own_model, *m));
        }
    }
    for p in combat.sim.remote_pilots().iter().filter(|p| p.id != me) {
        let holder = remote.plane(p.id);
        for &(slot, m) in &p.missiles {
            if let Some(e) = remote.missile((p.id, slot)) {
                flying.push(((p.id, slot), e, holder, m));
            }
        }
    }
    let mut fresh = Vec::new();
    for &(key, e, holder, m) in &flying {
        if m.station.is_none() {
            continue;
        }
        if let Ok((_, _, Some(mut state))) = proj.get_mut(e) {
            let v = (crate::trails::is_missile(m.spec) && m.motor_visible()) as i16;
            if state.0[MOTOR_SLOT] != v {
                state.0[MOTOR_SLOT] = v;
            }
            let wings = ((m.slam.is_some() || m.glide.is_some()) && m.drop == 0) as i16;
            if state.0[WINGS_SLOT] != wings {
                state.0[WINGS_SLOT] = wings;
            }
        }
        if seen.get(&key) != Some(&e) {
            fresh.push((key, e, holder, m));
        }
    }
    seen.clear();
    seen.extend(flying.iter().map(|&(key, e, ..)| (key, e)));
    // Rounds of each model's station gone this frame (a ripple can release several at once).
    let mut gone: HashMap<(Entity, u8), i32> = HashMap::new();
    for (_, e, holder, m) in fresh {
        let (Some(holder), Some(st)) = (holder, m.station) else { continue };
        let Ok((root, hung, loads)) = holders.get(holder) else { continue };
        // The round that left: the one after those still on the station.
        let n = gone.entry((holder, st)).or_insert(0);
        let round = loads.loads.get(st as usize).map_or(0, |l| l.1) + *n;
        *n += 1;
        let Some(k) =
            stations(loads.model).and_then(|sts| sts.iter().position(|x| x.station == st as usize))
        else {
            continue;
        };
        let Some(g) = hung
            .stations
            .get(k)
            .and_then(|h| h.as_ref())
            .and_then(|(_, r, _)| r.get(usize::try_from(round).ok()?.min(r.len().checked_sub(1)?)))
            .and_then(|&r| rounds.get(r).ok())
        else {
            continue;
        };
        // The round in the model's frame.
        let hung = root.affine().inverse() * g.affine();
        releases.push(Release { entity: e, holder, hung, age: 0.0 });
    }
    let dt = time.delta_secs();
    let lift = settings.aircraft.spec().model_lift;
    let own_pose = player
        .single()
        .ok()
        .map(|(p, tf)| (p.0 + (tf.rotation * Vec3::Y * lift).as_dvec3(), tf.rotation));
    releases.retain_mut(|r| {
        // The model it left where it is now (the own: on the flight model's pose).
        let pose = if Some(r.holder) == own_model {
            own_pose
        } else {
            proj.get(r.holder).ok().map(|(p, tf, _)| (p.0, tf.rotation))
        };
        let Some((origin, attitude)) = pose else { return false };
        let Ok((mut p, mut drawn, _)) = proj.get_mut(r.entity) else {
            // Not spawned yet.
            return r.age == 0.0;
        };
        let (_, rot, at) = r.hung.to_scale_rotation_translation();
        let hung = origin + (attitude * at * AIRCRAFT_MODEL_SCALE as f32).as_dvec3();
        let t = (r.age / RELEASE_BLEND).clamp(0.0, 1.0);
        let w = 1.0 - t * t * (3.0 - 2.0 * t);
        p.0 = p.0.lerp(hung, w as f64);
        drawn.rotation = drawn.rotation.slerp(attitude * rot, w);
        r.age += dt;
        r.age < RELEASE_BLEND
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aircraft::AircraftKind;

    /// Every station of the jets hanging stores, and every store it takes, is hung somewhere
    /// (tools/models/aircraft.py rebuilt after a change to src/loadout.rs).
    #[test]
    fn every_station_hangs_its_stores() {
        for kind in [
            AircraftKind::F16,
            AircraftKind::FA18E,
            AircraftKind::EA18G,
            AircraftKind::A6,
            AircraftKind::F14,
            AircraftKind::F111,
            AircraftKind::F4E,
            AircraftKind::F15E,
            AircraftKind::Tornado,
            AircraftKind::A10,
            AircraftKind::AV8B,
            AircraftKind::F35C,
        ] {
            let hung = stations(kind.spec().model).unwrap_or_else(|| panic!("{kind:?}"));
            let lay = crate::loadout::layout(kind);
            assert_eq!(hung.len(), lay.hardpoints.len(), "{kind:?}");
            for (i, (h, st)) in lay.hardpoints.iter().zip(hung).enumerate() {
                assert_eq!(st.station, i, "{kind:?}");
                for w in h.loads {
                    let load = st.loads.get(w).unwrap_or_else(|| panic!("{kind:?} {} {w}", h.name));
                    // A rocket pod is hung as one store.
                    let n = if crate::loadout::rocket_pod(*w) { 1 } else { h.rounds(*w) };
                    assert_eq!(load.rounds.len(), n as usize, "{kind:?} {} {w}", h.name);
                    assert!(weapon_model(*w as i32).is_some());
                }
            }
        }
    }
}
