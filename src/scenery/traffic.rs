//! Civilian traffic: below a conventional war (ROE 0 and 1) cars, vans and lorries drive along
//! the highways, the country roads and the towns' streets near the eye, by night with their
//! headlights and tail lights on. Fewer in a limited war and at night, none in ruined towns.
//! Only for the look: nothing hits them, no sensor lists them.
//!
//! Where a car is follows from the time alone: each road's cars drive round it as a loop, out on
//! its right lane, back on the other one, a constant way apart, so they neither run into each
//! other nor appear on an open road, and nothing is kept per car. All of them are one mesh and
//! all their lamps another, made again every frame.

use std::f64::consts::PI;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{MeshTag, PrimitiveTopology};
use bevy::prelude::*;

use super::network::{Network, RoadKind, TownKind, hash, point_at};
use super::variety::CAR_PAINT;
use super::{Scenery, geom};
use crate::dots::{Glow, GlowKind, GlowTint, dot_batch_coloured, dot_batch_words, glow_word};
use crate::effects::HEAVY_EFFECTS_OFF;
use crate::mission::ActiveMission;
use crate::palette::{DetailLevel, Palette};
use crate::palette_material::{
    ATTRIBUTE_PALETTE_WORD, TAG_DOT, TAG_VERTEX_HAZE, TAG_WARM, mesh_tag,
};
use crate::settings::{AppState, Settings};
use crate::world::{WorldAnchor, WorldPos};

/// How far off cars are drawn (m), whole and as plain boxes, and their lamps at night.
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
    /// The cars' and the lamps' meshes, and whether the lamps glow.
    drawn: Option<[(Entity, Handle<Mesh>); 2]>,
    glows: bool,
}

/// A car of a road: its way round the loop at time 0 (m).
#[derive(Clone, Copy, Debug)]
struct Car {
    road: u32,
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

/// The length of a road's loop: out, the turn, back, the turn.
fn loop_length(total: f64, lane: f64) -> f64 {
    2.0 * (total + PI * lane)
}

/// Where a car `s` metres round its road's loop is, and which way it points.
fn on_loop(net: &Network, road: usize, lane: f64, s: f64) -> (DVec2, DVec2) {
    let r = &net.roads[road];
    let total = *r.arc.last().unwrap();
    let turn = PI * lane;
    let s = s.rem_euclid(loop_length(total, lane));
    let right = |d: DVec2| DVec2::new(d.y, -d.x);
    // The road's direction, turning gently where its line bends.
    let along = |s: f64| {
        let p = point_at(r, s).0;
        let (a, b) = (point_at(r, (s - 5.0).max(0.0)).0, point_at(r, (s + 5.0).min(total)).0);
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
fn gather(sc: &Scenery, eye: DVec2, r: f64, t: f64, share: f64) -> Vec<Car> {
    let net = &sc.net;
    let d = DVec2::splat(r);
    let mut roads: Vec<u32> =
        net.segment_index.around(eye - d, eye + d).map(|i| net.segments[i as usize].0).collect();
    roads.sort_unstable();
    roads.dedup();
    let mut out: Vec<(f64, Car)> = Vec::new();
    for road in roads {
        let line = &net.roads[road as usize];
        let total = *line.arc.last().unwrap();
        let mid = line.pts[line.pts.len() / 2];
        if total < SHORTEST || net.town_at(mid, 1.0).is_some_and(|t| t.ruined > RUINED) {
            continue;
        }
        let (speed, lane, apart) = flow(net, road as usize);
        let length = loop_length(total, lane);
        let n = (length / apart).round().max(1.0) as i64;
        let apart = length / n as f64;
        for k in 0..n {
            let seed = hash(road as u64, k, 0, 62);
            if (seed >> 40) as f64 / (1u64 << 24) as f64 >= share {
                continue;
            }
            let jitter = (seed % 1000) as f64 / 1000.0 * 0.7;
            let start = (k as f64 + jitter) * apart;
            let (p, _) = on_loop(net, road as usize, lane, start + speed * t);
            let dist = p.distance(eye);
            // (Not across a river or an anchorage, nor over a unit's cleared ground.)
            if dist < r && !sc.is_water(p) && !sc.cleared(p) {
                out.push((dist, Car { road, start, seed }));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.truncate(MOST_LIT);
    out.into_iter().map(|c| c.1).collect()
}

/// The parts of a vehicle: boxes from and to (forward, up) with half their width and colour
/// (None: the car's paint).
type Part = ([f32; 2], [f32; 2], f32, Option<u8>);

/// A vehicle by its seed: its length and parts.
fn vehicle(seed: u64) -> (f32, &'static [Part]) {
    const DARK: Option<u8> = Some(0xEE);
    match (seed >> 8) % 20 {
        // A lorry, a van, a car with a long cabin, and the rest.
        0 | 1 => (
            8.4,
            &[([2.2, 0.5], [4.2, 2.7], 1.15, None), ([-4.2, 0.7], [1.9, 3.3], 1.2, Some(0xE3))],
        ),
        2..=4 => (
            5.3,
            &[([-2.65, 0.35], [1.5, 2.1], 0.95, None), ([1.5, 0.35], [2.65, 1.2], 0.95, None)],
        ),
        5..=8 => {
            (4.4, &[([-2.2, 0.3], [2.2, 0.95], 0.9, None), ([-2.1, 0.95], [0.9, 1.5], 0.8, DARK)])
        }
        _ => {
            (4.2, &[([-2.1, 0.3], [2.1, 0.9], 0.88, None), ([-1.4, 0.9], [0.8, 1.42], 0.78, DARK)])
        }
    }
}

/// The triangles of a vehicle at `at`, its axes given, each vertex with its colour byte.
fn put(
    out: &mut Vec<Vec3>,
    colours: &mut Vec<u8>,
    at: Vec3,
    axes: [Vec3; 3],
    paint: u8,
    parts: &[Part],
) {
    let [along, up, across] = axes;
    for &([x0, y0], [x1, y1], w, colour) in parts {
        let p = |x: f32, y: f32, z: f32| at + along * x + up * y + across * z;
        let c = colour.unwrap_or(paint);
        // Each face's corners counter-clockwise from outside; the roof in the paint.
        let faces = [
            ([p(x0, y1, -w), p(x0, y1, w), p(x1, y1, w), p(x1, y1, -w)], up, paint),
            ([p(x0, y0, w), p(x1, y0, w), p(x1, y1, w), p(x0, y1, w)], across, c),
            ([p(x1, y0, -w), p(x0, y0, -w), p(x0, y1, -w), p(x1, y1, -w)], -across, c),
            ([p(x1, y0, w), p(x1, y0, -w), p(x1, y1, -w), p(x1, y1, w)], along, c),
            ([p(x0, y0, -w), p(x0, y0, w), p(x0, y1, w), p(x0, y1, -w)], -along, c),
        ];
        for ([a, b, c, d], n, colour) in faces {
            out.extend([a, b, c, a, c, d]);
            colours.extend([geom::shaded(colour, n); 6]);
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
    mut q: Query<(&mut WorldPos, &mut Visibility), With<TrafficObject>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let tr = &mut *traffic;
    let Ok(eye) = anchor.single().map(|p| p.0) else { return };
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
            tr.cars = gather(&scenery, ground, reach + MARGIN, t, share);
        }
    }

    let (mut tris, mut colours) = (Vec::new(), Vec::new());
    let (mut points, mut words, mut plain) = (Vec::new(), Vec::new(), Vec::new());
    for (i, car) in tr.cars.iter().enumerate() {
        let (speed, lane, _) = flow(&scenery.net, car.road as usize);
        let (p, d) = on_loop(&scenery.net, car.road as usize, lane, car.start + speed * t);
        let height = |p: DVec2| scenery.hills.height_m(p.x, p.y) as f64;
        let at = (DVec3::new(p.x, height(p), -p.y) - eye).as_vec3();
        let dist = at.length() as f64;
        let (length, parts) = vehicle(car.seed);
        // Its nose up or down with the ground.
        let slope = (height(p + d * 2.0) - height(p - d * 2.0)) / 4.0;
        let along = DVec3::new(d.x, slope, -d.y).as_vec3().normalize_or(Vec3::X);
        let across = along.cross(Vec3::Y).normalize_or(Vec3::Z);
        let axes = [along, across.cross(along), across];
        if i < MOST && dist < FAR {
            let paint = CAR_PAINT[(car.seed >> 16) as usize % CAR_PAINT.len()];
            let parts = if dist < NEAR { parts } else { &parts[..1] };
            put(&mut tris, &mut colours, at, axes, paint, parts);
        }
        if lit && dist < reach {
            // The headlights from ahead, the tail lights from behind (both abeam), two of each
            // up close.
            let ahead = -at.normalize_or_zero().dot(along);
            let mut lamp = |end: f32, colour: u8, level: u8, tint: GlowTint| {
                let sides: &[f32] = if dist < 1200.0 { &[-0.65, 0.65] } else { &[0.0] };
                for &side in sides {
                    let q =
                        at + along * (end * (length * 0.5 + 0.1)) + axes[1] * 0.7 + across * side;
                    points.push(q);
                    words.push(glow_word(colour, level, GlowKind::Lamp, tint, car.seed as u32));
                    plain.push(colour);
                }
            };
            if ahead > -0.1 {
                // (Brightest seen from the front.)
                let level = 5 + (ahead.max(0.0) * 7.0) as u8;
                lamp(1.0, WHITE, level, GlowTint::WarmWindow);
            }
            if ahead < 0.1 {
                lamp(-1.0, RED, 5, GlowTint::Palette);
            }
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
            let length = loop_length(total, lane);
            let steps = (length / 0.5) as usize;
            let mut last = on_loop(&net, i, lane, 0.0).0;
            for k in 1..=steps + 1 {
                let (p, d) = on_loop(&net, i, lane, k as f64 * length / steps as f64);
                assert!(p.distance(last) < 2.0, "road {i}: {} m", p.distance(last));
                assert!((d.length() - 1.0).abs() < 1e-6);
                last = p;
            }
            let s = total * 0.5;
            let (out, d) = on_loop(&net, i, lane, s);
            let mid = point_at(road, s).0;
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

    /// The faces of a vehicle look outwards.
    #[test]
    fn vehicles_face_outwards() {
        for seed in 0..20u64 {
            let (_, parts) = vehicle(seed << 8);
            for part in parts {
                let (mut tris, mut colours) = (Vec::new(), Vec::new());
                put(
                    &mut tris,
                    &mut colours,
                    Vec3::ZERO,
                    [Vec3::X, Vec3::Y, Vec3::Z],
                    0xE1,
                    &[*part],
                );
                assert_eq!(tris.len(), colours.len());
                let centre = tris.iter().sum::<Vec3>() / tris.len() as f32;
                for t in tris.chunks(3) {
                    let n = (t[1] - t[0]).cross(t[2] - t[0]);
                    assert!(n.dot(t[0] - centre) > 0.0, "{seed}: {t:?}");
                }
            }
        }
    }
}
