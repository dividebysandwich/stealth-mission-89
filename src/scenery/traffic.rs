//! Civilian traffic: below a conventional war (ROE 0 and 1) cars, vans and lorries drive along
//! the highways, the country roads and the towns' streets near the eye, by night with their
//! headlights and tail lights on. Fewer in a limited war and at night, none in ruined towns.
//! Only for the look: nothing hits them, no sensor lists them.
//!
//! Where a car is follows from the time alone: each road's cars drive round it as a loop, out on
//! its right lane, back on the other one, a constant way apart, so they neither run into each
//! other nor appear on an open road, and nothing is kept per car. A road across an airfield has
//! a loop on either side of it. All of them are one mesh and all their lamps another, made
//! again every frame.

use std::collections::HashMap;
use std::f64::consts::PI;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{MeshTag, PrimitiveTopology};
use bevy::prelude::*;

use super::network::{Network, RoadKind, TownKind, hash, point_at};
use super::vehicle::{CAR_PAINT, Detail, Kind, Shape, Tone};
use super::{Scenery, airfield, geom};
use crate::dots::{Glow, GlowKind, GlowTint, dot_batch_coloured, dot_batch_words, glow_word};
use crate::effects::HEAVY_EFFECTS_OFF;
use crate::mission::ActiveMission;
use crate::palette::{DetailLevel, Palette};
use crate::palette_material::{
    ATTRIBUTE_PALETTE_WORD, TAG_DOT, TAG_VERTEX_HAZE, TAG_WARM, mesh_tag,
};
use crate::settings::{AppState, Settings};
use crate::world::{StreamSites, WorldAnchor, WorldPos};

/// How far off cars are drawn (m): with their small parts, with their wheels and lamps, and
/// their bodies alone; and their lights at night.
const CLOSE: f64 = 160.0;
const NEAR: f64 = 700.0;
const FAR: f64 = if HEAVY_EFFECTS_OFF { 1800.0 } else { 3200.0 };
const LAMPS: f64 = if HEAVY_EFFECTS_OFF { 4000.0 } else { 7000.0 };
/// The most cars at once (the nearest), and the most with lamps.
const MOST: usize = if HEAVY_EFFECTS_OFF { 90 } else { 300 };
const MOST_LIT: usize = if HEAVY_EFFECTS_OFF { 200 } else { 700 };
/// Seconds between looks at which cars are near, and how much further than they are drawn
/// those are kept (m).
const GATHER_S: f32 = 0.7;
const MARGIN: f64 = 250.0;
/// Shares of the cars in a limited war, and at night.
const LIMITED_WAR: f64 = 0.55;
const NIGHT: f64 = 0.4;
/// No traffic in a town this much in ruins.
const RUINED: f64 = 0.25;
/// Shorter streets have none (m).
const SHORTEST: f64 = 150.0;
/// Cars turn this far outside an airfield's fence, and roads are looked at in these steps (m).
const FENCE: f64 = 40.0;
const STEP: f64 = 10.0;
/// The palette's red (a tail light) and white (a headlight).
const RED: u8 = 0x92;
const WHITE: u8 = super::content::LAMP;

pub(super) struct TrafficPlugin;

impl Plugin for TrafficPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Traffic>().add_systems(OnExit(AppState::Flight), teardown).add_systems(
            Update,
            drive.run_if(in_state(AppState::Flight)).run_if(resource_exists::<Scenery>),
        );
    }
}

#[derive(Component)]
struct TrafficObject;

#[derive(Resource, Default)]
struct Traffic {
    cars: Vec<Car>,
    next: f32,
    /// Each road's open stretches, found when it first comes near.
    open: HashMap<u32, Vec<Stretch>>,
    /// The cars' and the lamps' meshes, and whether the lamps glow.
    drawn: Option<[(Entity, Handle<Mesh>); 2]>,
    glows: bool,
}

/// The part of a road its cars drive on: from and to along it (m).
type Stretch = (f64, f64);

/// A car of a road's stretch: its way round the loop at time 0 (m).
#[derive(Clone, Copy, Debug)]
struct Car {
    road: u32,
    on: Stretch,
    start: f64,
    seed: u64,
}

fn teardown(
    mut commands: Commands,
    mut traffic: ResMut<Traffic>,
    q: Query<Entity, With<TrafficObject>>,
) {
    *traffic = Traffic::default();
    for e in &q {
        commands.entity(e).despawn();
    }
}

/// The share of the cars that drive in a situation (0 Cold War, 1 Limited War, 2 Conventional
/// War: none).
fn peace(roe: u8) -> f64 {
    match roe {
        0 => 1.0,
        1 => LIMITED_WAR,
        _ => 0.0,
    }
}

/// A road's cars: their speed (m/s), the middle of their lane from the road's (m), the way
/// between two (m).
fn flow(net: &Network, road: usize) -> (f64, f64, f64) {
    let r = &net.roads[road];
    let own = hash(road as u64, 0, 0, 61) % 100;
    let (speed, apart) = match r.kind {
        RoadKind::Highway => (25.0, 420.0),
        RoadKind::Road => (18.0, 700.0),
        RoadKind::Street => {
            let kind = net.town_at(r.pts[r.pts.len() / 2], 1.0).map(|t| t.kind);
            (11.0, if kind == Some(TownKind::City) { 170.0 } else { 260.0 })
        }
    };
    (speed * (0.88 + own as f64 * 0.0024), r.width * 0.25, apart)
}

/// The stretches of a road outside the `closed` ground, the short ones left out.
fn open_stretches(net: &Network, road: usize, closed: impl Fn(DVec2) -> bool) -> Vec<Stretch> {
    let r = &net.roads[road];
    let total = *r.arc.last().unwrap();
    let n = (total / STEP).ceil().max(1.0) as usize;
    let mut out = Vec::new();
    let mut from = None;
    for k in 0..=n {
        let s = k as f64 * total / n as f64;
        if closed(point_at(r, s).0) {
            out.extend(from.take().map(|a| (a, s - total / n as f64)));
        } else {
            from.get_or_insert(s);
        }
    }
    out.extend(from.map(|a| (a, total)));
    out.retain(|(a, b)| b - a >= SHORTEST);
    out
}

/// The length of a stretch's loop: out, the turn, back, the turn.
fn loop_length((from, to): Stretch, lane: f64) -> f64 {
    2.0 * (to - from + PI * lane)
}

/// Where a car `s` metres round its stretch's loop is, and which way it points.
fn on_loop(net: &Network, road: usize, on: Stretch, lane: f64, s: f64) -> (DVec2, DVec2) {
    let r = &net.roads[road];
    let total = on.1 - on.0;
    let turn = PI * lane;
    let s = s.rem_euclid(loop_length(on, lane));
    let right = |d: DVec2| DVec2::new(d.y, -d.x);
    // The road's direction, turning gently where its line bends.
    let along = |s: f64| {
        let s = on.0 + s;
        let p = point_at(r, s).0;
        let (a, b) = (point_at(r, (s - 5.0).max(on.0)).0, point_at(r, (s + 5.0).min(on.1)).0);
        (p, (b - a).normalize_or_zero())
    };
    let turning = |p: DVec2, d: DVec2, a: f64| {
        let (sin, cos) = a.sin_cos();
        (p + (right(d) * cos + d * sin) * lane, d * cos - right(d) * sin)
    };
    if s < total {
        let (p, d) = along(s);
        (p + right(d) * lane, d)
    } else if s < total + turn {
        let (p, d) = along(total);
        turning(p, d, (s - total) / lane)
    } else if s < 2.0 * total + turn {
        let (p, d) = along(2.0 * total + turn - s);
        (p - right(d) * lane, -d)
    } else {
        let (p, d) = along(0.0);
        turning(p, -d, (s - 2.0 * total - turn) / lane)
    }
}

/// The cars within `r` of the eye at time `t`, the nearest first: `share` of them all.
fn gather(
    sc: &Scenery,
    open: &mut HashMap<u32, Vec<Stretch>>,
    eye: DVec2,
    r: f64,
    t: f64,
    share: f64,
) -> Vec<Car> {
    let net = &sc.net;
    let d = DVec2::splat(r);
    let mut roads: Vec<u32> =
        net.segment_index.around(eye - d, eye + d).map(|i| net.segments[i as usize].0).collect();
    roads.sort_unstable();
    roads.dedup();
    let mut fences: Option<Vec<airfield::Grounds>> = None;
    let mut out: Vec<(f64, Car)> = Vec::new();
    for road in roads {
        let line = &net.roads[road as usize];
        let mid = line.pts[line.pts.len() / 2];
        if net.town_at(mid, 1.0).is_some_and(|t| t.ruined > RUINED) {
            continue;
        }
        let stretches = open.entry(road).or_insert_with(|| {
            // Nobody drives across an airfield, nor over the theater's other concrete.
            let fences = fences.get_or_insert_with(|| {
                sc.airfields.iter().map(|a| airfield::Grounds::new(a, FENCE)).collect()
            });
            open_stretches(net, road as usize, |p| {
                sc.surface(p) == super::Surface::Concrete || fences.iter().any(|f| f.contains(p))
            })
        });
        let (speed, lane, apart) = flow(net, road as usize);
        for &on in stretches.iter() {
            let length = loop_length(on, lane);
            let n = (length / apart).round().max(1.0) as i64;
            let apart = length / n as f64;
            for k in 0..n {
                let seed = hash(road as u64, k, on.0 as i64, 62);
                if (seed >> 40) as f64 / (1u64 << 24) as f64 >= share {
                    continue;
                }
                let jitter = (seed % 1000) as f64 / 1000.0 * 0.7;
                let start = (k as f64 + jitter) * apart;
                let (p, _) = on_loop(net, road as usize, on, lane, start + speed * t);
                let dist = p.distance(eye);
                // (Not across a river or an anchorage, nor over a unit's cleared ground.)
                if dist < r && !sc.is_water(p) && !sc.cleared(p) {
                    out.push((dist, Car { road, on, start, seed }));
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.truncate(MOST_LIT);
    out.into_iter().map(|c| c.1).collect()
}

/// The colour of a vehicle's face. The night palettes turn the greys round (white is black
/// there, and the road's grey among the lightest), so the light paints take others by night,
/// of a ramp that stays the right way round (0x14 .. 0x21), a step darker on the sides.
fn tint(tone: Tone, paint: u8, normal: Vec3, lit: bool) -> u8 {
    let night = match (tone, paint) {
        _ if !lit => None,
        (Tone::Head, _) => return WHITE,
        (Tone::Tail, _) => return RED,
        (Tone::Glass | Tone::Dark, _) => return 0x05,
        (Tone::Hub, _) => return 0x21,
        (Tone::Load, _) | (Tone::Paint, 0xE0) => Some(0x1B),
        (_, 0xE1..=0xE3) => Some(0x1D),
        (_, 0xE4..=0xEF) => Some(0x20),
        _ => None,
    };
    match night {
        Some(c) => c + u8::from(normal.y < 0.5),
        None => geom::shaded(tone.colour(paint), normal),
    }
}

/// The triangles of a vehicle at `at`, its axes (along, up, to the right) given, each vertex
/// with its colour byte.
#[allow(clippy::too_many_arguments)]
fn put(
    out: &mut Vec<Vec3>,
    colours: &mut Vec<u8>,
    at: Vec3,
    axes: [Vec3; 3],
    paint: u8,
    shape: &Shape,
    detail: Detail,
    lit: bool,
) {
    let axes = Mat3::from_cols_array_2d(&axes.map(|a| a.to_array()));
    for face in shape.faces(detail) {
        let colour = tint(face.tone, paint, axes * face.normal, lit);
        let p = |i: usize| at + axes * face.pts[i];
        for i in 1..face.pts.len() - 1 {
            out.extend([p(0), p(i), p(i + 1)]);
            colours.extend([colour; 3]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    time: Res<Time>,
    scenery: Res<Scenery>,
    mission: Option<Res<ActiveMission>>,
    settings: Res<Settings>,
    detail: Res<DetailLevel>,
    lighting: Res<crate::lighting::LightingState>,
    palette: Res<Palette>,
    mut traffic: ResMut<Traffic>,
    anchor: Query<&WorldPos, (With<WorldAnchor>, Without<TrafficObject>)>,
    sites: Res<StreamSites>,
    mut q: Query<(&mut WorldPos, &mut Visibility), With<TrafficObject>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let tr = &mut *traffic;
    // (The free view's camera while it is out, however far from the aircraft.)
    let Ok(eye) = anchor.single().map(|p| sites.eye(p.0)) else { return };
    let war = mission.map_or(0.0, |m| peace(m.0.settings.roe));
    let on = war > 0.0 && detail.0 >= 2 && scenery.style.is_some();
    let lit = palette.lights_on();
    let t = time.elapsed_secs_f64();
    let reach = if lit { LAMPS } else { FAR };
    let ground = DVec2::new(eye.x, -eye.z);
    let above = eye.y - scenery.hills.height_m(ground.x, ground.y) as f64;
    if !on || above > reach {
        tr.cars.clear();
        tr.next = 0.0;
    } else {
        tr.next -= time.delta_secs();
        if tr.next <= 0.0 {
            tr.next = GATHER_S;
            let day = lighting.daylight.clamp(0.0, 1.0) as f64;
            let share = war * (NIGHT + (1.0 - NIGHT) * day);
            tr.cars = gather(&scenery, &mut tr.open, ground, reach + MARGIN, t, share);
        }
    }

    let (mut tris, mut colours) = (Vec::new(), Vec::new());
    let (mut points, mut words, mut plain) = (Vec::new(), Vec::new(), Vec::new());
    for (i, car) in tr.cars.iter().enumerate() {
        let (speed, lane, _) = flow(&scenery.net, car.road as usize);
        let (p, d) = on_loop(&scenery.net, car.road as usize, car.on, lane, car.start + speed * t);
        let height = |p: DVec2| scenery.hills.height_m(p.x, p.y) as f64;
        let at = (DVec3::new(p.x, height(p), -p.y) - eye).as_vec3();
        let dist = at.length() as f64;
        let shape = Kind::of(car.seed).shape();
        // Its nose up or down with the ground.
        let slope = (height(p + d * 2.0) - height(p - d * 2.0)) / 4.0;
        let along = DVec3::new(d.x, slope, -d.y).as_vec3().normalize_or(Vec3::X);
        let across = along.cross(Vec3::Y).normalize_or(Vec3::Z);
        let axes = [along, across.cross(along), across];
        if i < MOST && dist < FAR {
            let paint = CAR_PAINT[(car.seed >> 16) as usize % CAR_PAINT.len()];
            let detail = match dist {
                d if d < CLOSE => Detail::Full,
                d if d < NEAR => Detail::Middle,
                _ => Detail::Far,
            };
            put(&mut tris, &mut colours, at, axes, paint, shape, detail, lit);
        }
        if lit && dist < reach {
            // Two headlights and two tail lights, each pair brightest from its own end; the
            // body hides what is behind it.
            let ahead = -at.normalize_or_zero().dot(along);
            let mut pair = |p: Vec3, level: f32, colour: u8, tint: GlowTint| {
                for side in [-1.0, 1.0] {
                    points.push(at + axes[0] * p.x + axes[1] * p.y + axes[2] * (p.z * side));
                    let level = level as u8;
                    words.push(glow_word(colour, level, GlowKind::Lamp, tint, car.seed as u32));
                    plain.push(colour);
                }
            };
            pair(shape.head, 3.0 + ahead.max(0.0) * 9.0, WHITE, GlowTint::WarmWindow);
            pair(shape.tail, 3.0 + (-ahead).max(0.0) * 3.0, RED, GlowTint::Palette);
        }
    }
    if tr.drawn.is_none() && tris.is_empty() && points.is_empty() {
        return;
    }

    let [solid, lamps] = tr.drawn.get_or_insert_with(|| {
        let mut spawn = |mesh: Mesh, material, tag: u32| {
            let mesh = meshes.add(mesh);
            let e = commands
                .spawn((
                    TrafficObject,
                    WorldPos(eye),
                    Transform::default(),
                    Visibility::Hidden,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    MeshTag(tag),
                    bevy::light::NotShadowCaster,
                    NoFrustumCulling,
                ))
                .id();
            (e, mesh)
        };
        let base = mesh_tag(1, 6, false);
        let cars = super::mesh(PrimitiveTopology::TriangleList, vec![Vec3::ZERO; 3])
            .with_inserted_attribute(ATTRIBUTE_PALETTE_WORD, vec![0u32; 3]);
        [
            spawn(cars, palette.per_vertex.clone(), base | TAG_VERTEX_HAZE | TAG_WARM),
            spawn(
                dot_batch_coloured(&[Vec3::ZERO], &[0]),
                palette.line_material(WHITE),
                base | TAG_DOT,
            ),
        ]
    });
    let mut show = |e: Entity, on: bool| {
        if let Ok((mut pos, mut vis)) = q.get_mut(e) {
            pos.0 = eye;
            vis.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        }
    };
    show(solid.0, !tris.is_empty());
    if !tris.is_empty()
        && let Some(mut m) = meshes.get_mut(&solid.1)
    {
        let words: Vec<u32> = colours.iter().map(|&c| palette.word(c) as u32).collect();
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, tris);
        m.insert_attribute(ATTRIBUTE_PALETTE_WORD, words);
    }
    show(lamps.0, !points.is_empty());
    let glows = crate::palette_material::city_lights(&settings);
    if glows != tr.glows {
        tr.glows = glows;
        let mut e = commands.entity(lamps.0);
        if glows {
            e.insert(Glow);
        } else {
            e.remove::<Glow>();
        }
    }
    if !points.is_empty()
        && let Some(mut m) = meshes.get_mut(&lamps.1)
    {
        *m = if glows {
            dot_batch_words(&points, &words)
        } else {
            dot_batch_coloured(&points, &plain)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::ground::Ground;
    use super::super::style::Style;
    use super::*;

    fn net() -> Network {
        let mut style = Style::for_theater("central_europe", 8).unwrap();
        style.towns = 0.0;
        let site = |x, y, r, kind| crate::world::TownSite { x, y, r, kind, ruined: 0.0 };
        let sites = [site(50_000.0, 50_000.0, 1200.0, 2), site(56_000.0, 52_000.0, 600.0, 1)];
        Network::build(&Ground::default(), &style, &sites, &Default::default())
    }

    /// A car goes round its road's loop without a jump, on the road, on its right hand side.
    #[test]
    fn cars_drive_round_without_a_jump() {
        let net = net();
        let mut checked = 0;
        for (i, road) in net.roads.iter().enumerate().step_by(7) {
            let total = *road.arc.last().unwrap();
            if total < SHORTEST {
                continue;
            }
            checked += 1;
            let (_, lane, _) = flow(&net, i);
            // The whole road, and one with a closed middle's second part.
            let on = if i % 2 == 0 { (0.0, total) } else { (total * 0.4, total) };
            let length = loop_length(on, lane);
            let steps = (length / 0.5) as usize;
            let mut last = on_loop(&net, i, on, lane, 0.0).0;
            for k in 1..=steps + 1 {
                let (p, d) = on_loop(&net, i, on, lane, k as f64 * length / steps as f64);
                assert!(p.distance(last) < 2.0, "road {i}: {} m", p.distance(last));
                assert!((d.length() - 1.0).abs() < 1e-6);
                last = p;
            }
            let s = (on.1 - on.0) * 0.5;
            let (out, d) = on_loop(&net, i, on, lane, s);
            let mid = point_at(road, on.0 + s).0;
            assert!((out - mid).dot(DVec2::new(d.y, -d.x)) > 0.0);
        }
        assert!(checked > 3);
    }

    #[test]
    fn nobody_drives_in_a_conventional_war() {
        assert!(peace(0) > peace(1) && peace(1) > 0.0);
        assert_eq!(peace(2), 0.0);
        assert_eq!(stealth_mission::ROE_NAMES[2], "Conventional War");
    }

    /// The cars turn round before closed ground, on either side of it.
    #[test]
    fn closed_ground_splits_a_road() {
        let net = net();
        let long = |r: &super::super::network::Road| *r.arc.last().unwrap() > 1500.0;
        let i = net.roads.iter().position(long).unwrap();
        let road = &net.roads[i];
        let total = *road.arc.last().unwrap();
        assert_eq!(open_stretches(&net, i, |_| false), [(0.0, total)]);
        assert!(open_stretches(&net, i, |_| true).is_empty());
        let middle = point_at(road, total * 0.5).0;
        let closed = |p: DVec2| p.distance(middle) < 200.0;
        let open = open_stretches(&net, i, closed);
        assert_eq!(open.len(), 2, "{open:?}");
        for on in open {
            let (_, lane, _) = flow(&net, i);
            for k in 0..200 {
                let s = loop_length(on, lane) * k as f64 / 200.0;
                let p = on_loop(&net, i, on, lane, s).0;
                assert!(p.distance(middle) > 200.0 - 2.0 * lane - STEP, "{on:?} {s}");
            }
        }
    }

    /// The faces drawn wind the way the shape's do, whichever way the vehicle points.
    #[test]
    fn driving_vehicles_face_outwards() {
        let (along, across) = (Vec3::new(0.6, 0.0, 0.8), Vec3::new(-0.8, 0.0, 0.6));
        let axes = [along, Vec3::Y, across];
        let shape = Kind::Van.shape();
        let (mut tris, mut colours) = (Vec::new(), Vec::new());
        put(&mut tris, &mut colours, Vec3::ZERO, axes, 0xE0, shape, Detail::Far, false);
        assert_eq!(tris.len(), colours.len());
        let top = tris.chunks(3).filter(|t| t.iter().all(|p| p.y > 2.1)).collect::<Vec<_>>();
        assert!(!top.is_empty());
        assert!(top.iter().all(|t| (t[1] - t[0]).cross(t[2] - t[0]).y > 0.0));
    }
}
