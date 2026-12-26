//! Icons over the units in the world (the GAME options' unit icons, off by default): what an
//! aircraft, a vehicle or a ship in sight is, whose it is (blue ours, red the enemy's), its
//! type and how far off it is, so that it is found on a screen too coarse to show it. Each is
//! a small sign facing the eye, as large on the screen at any distance (the player labels'
//! size setting; never too few pixels to read), drawn in the headset alike. Only what the eye
//! could see: nothing behind hills or mountains or in cloud, nor far beyond what a sharp eye
//! makes out.
//!
//! The other pilots' aircraft keep their player labels; with those off they get icons too.

use std::collections::HashMap;

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::image::ImageSampler;
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::transform::TransformSystems;
use stealth_sim::AircraftKind;
use stealth_sim::aaa::{Fine, GroundKind};
use stealth_sim::types::{fflags, oflags};

use crate::camera::EyeCamera;
use crate::canvas::Canvas;
use crate::combat::{Combat, unit_position};
use crate::font::{Align, stroke_text_at, stroke_width};
use crate::settings::Settings;
use crate::world::{FloatingOrigin, WU, wu_to_bevy};

/// How far off (m) an icon shows: aircraft, helicopters and drones, vehicles, ships.
const REACH_JET: f64 = 18_000.0;
const REACH_SLOW: f64 = 10_000.0;
const REACH_GROUND: f64 = 8_000.0;
const REACH_SHIP: f64 = 25_000.0;
/// The most icons at once (the nearest).
const MOST: usize = 48;
/// A sign's height seen from the eye (radians) at 100% label size, and its least pixels on a
/// flat screen.
const ANGLE: f32 = 0.06;
const LEAST_PX: f32 = 26.0;
/// A sign's middle over the unit: metres, and shares of its height.
const LIFT_AIR: f64 = 6.0;
const LIFT_GROUND: f64 = 4.0;
const LIFT_HEIGHTS: f64 = 0.7;
/// Seconds between looks at whether a unit is in sight, and a sign unused for this long goes
/// from the cache.
const LOOK_S: f32 = 0.4;
const KEEP_S: f32 = 5.0;
/// New signs drawn a frame at most (the others keep their last one until then).
const DRAWN_A_FRAME: usize = 4;

/// The sign's drawing: units high (the icon's box over the line of text), its margin, the
/// dark outline's width.
const ICON: f32 = 30.0;
const TEXT: f32 = 15.0;
const PAD: f32 = 3.0;
const HEIGHT: f32 = ICON + TEXT + 4.0 * PAD;
const OUTLINE: f32 = 1.7;
/// Texels drawn a finished one is averaged from, each way.
const FINE: usize = 3;
const SHADE: u8 = 1;
const INK: u8 = 2;
/// Ours and the enemy's (sRGB).
const BLUE: [u8; 3] = [130, 210, 255];
const RED: [u8; 3] = [255, 104, 84];
const DARK: [u8; 3] = [8, 10, 16];

pub struct UnitIconsPlugin;

impl Plugin for UnitIconsPlugin {
    fn build(&self, app: &mut App) {
        // After the transforms are propagated: the eye is where it is drawn this frame.
        app.add_systems(
            PostUpdate,
            icons
                .run_if(resource_exists::<Combat>)
                .after(TransformSystems::Propagate)
                .before(VisibilitySystems::CheckVisibility),
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Shape {
    Jet,
    Helicopter,
    Drone,
    Tank,
    Carrier,
    Truck,
    Gun,
    Sam,
    Infantry,
    Ship,
}

/// Which unit a sign is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Who {
    Flight(usize),
    Pilot(u8),
    Unit(usize),
    Object(usize),
    /// A ship among the contacts, by its place (map x, y).
    Ship(i32, i32),
}

/// A unit to put a sign over.
struct Mark {
    who: Who,
    at: DVec3,
    air: bool,
    shape: Shape,
    blue: bool,
    name: String,
    dist: f64,
}

/// What a sign shows, and how many pixels high it is drawn.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Key {
    shape: Shape,
    blue: bool,
    text: String,
    px: u32,
}

#[derive(Clone)]
struct Sign {
    material: Handle<StandardMaterial>,
    aspect: f32,
    used: f32,
}

#[derive(Component)]
struct IconSlot;

#[derive(Default)]
struct Signs {
    quad: Option<Handle<Mesh>>,
    signs: HashMap<Key, Sign>,
    slots: Vec<Entity>,
    /// The last sign drawn for a unit, shown while its next one waits.
    last: HashMap<Who, Key>,
    /// Whether a unit was in sight, and when that was looked at.
    sight: HashMap<Who, (bool, f32)>,
}

fn vehicle_shape(k: GroundKind) -> Option<Shape> {
    use GroundKind as K;
    Some(match k {
        // Places, not units; ships are the contacts'.
        K::AmmoDepot
        | K::FuelDepot
        | K::PowerPlant
        | K::DroneFactory
        | K::TankFactory
        | K::Headquarters
        | K::Farp => return None,
        k if k.ship() => return None,
        K::Usv => Shape::Ship,
        K::Manpads => Shape::Infantry,
        K::DroneCenter | K::CivTruck | K::ArmyTruck | K::Technical => Shape::Truck,
        K::Sa9 | K::Sa13 | K::Chaparral => Shape::Sam,
        k if k.tank() => Shape::Tank,
        k if k.carrier() => Shape::Carrier,
        k if k.battery().is_some() || k.sam_battery() || k.radar_sam() || k.missile_launcher() => {
            Shape::Sam
        }
        _ => Shape::Gun,
    })
}

/// How far off a unit is as its sign says it: kilometres, in steps coarser farther away (a
/// new text is a new picture).
fn distance_text(m: f64) -> String {
    let km = m / 1000.0;
    if km < 5.0 { format!("{km:.1}") } else { format!("{km:.0}") }
}

/// The units near the eye, nearest first.
fn marks(
    combat: &Combat,
    contacts: Option<&crate::mfd::Contacts>,
    hills: &stealth_sim::hills::Hills,
    eye: DVec3,
    pilots: bool,
) -> Vec<Mark> {
    let sim = &combat.sim;
    let mut out = Vec::new();
    let mut add = |who, at: DVec3, air, shape, blue, name: String, reach: f64| {
        let dist = at.distance(eye);
        if dist < reach {
            out.push(Mark { who, at, air, shape, blue, name, dist });
        }
    };
    for (i, u, _) in sim.active_aircraft() {
        // (Parked: speed 0, the AI never stops in the air.)
        if u.flags & fflags::DESTROYED != 0 || u.wx == 0 && u.wy == 0 || u.speed == 0 {
            continue;
        }
        let (shape, reach) = match sim.aircraft_kind(u.spec) {
            AircraftKind::Plane => (Shape::Jet, REACH_JET),
            AircraftKind::Helicopter => (Shape::Helicopter, REACH_SLOW),
            AircraftKind::Drone => (Shape::Drone, REACH_SLOW),
        };
        let (east, north, alt) = unit_position(combat.prev_flights.get(i), &u, combat.alpha);
        let blue = sim.friendly_unit(i, u.spec);
        let at = wu_to_bevy(east, north, alt);
        add(Who::Flight(i), at, true, shape, blue, sim.aircraft_name(u.spec), reach);
    }
    let me = sim.active_pilot();
    for p in sim.remote_pilots().iter().filter(|p| pilots && p.id != me && p.chute.is_none()) {
        let Some((_, _, name)) = crate::combat::remote_motion(combat, p.id) else { continue };
        let shape = if p.helicopter { Shape::Helicopter } else { Shape::Jet };
        let (at, _) = crate::sim_render::remote_pose(combat, p);
        add(Who::Pilot(p.id), at, true, shape, true, name.to_string(), REACH_JET);
    }
    for (k, u) in sim.units().iter().enumerate() {
        if u.destroyed || u.gone {
            continue;
        }
        let Some(shape) = vehicle_shape(u.kind) else { continue };
        // A vehicle between its last two places, as drawn.
        let [mut e, mut n, _] = u.metres();
        if let (Some(f), Some(Some(Fine { e: e0, n: n0, .. }))) = (u.fine, combat.prev_fine.get(k))
        {
            let t = combat.alpha as f64;
            (e, n) = (e0 + (f.e - e0) * t, n0 + (f.n - n0) * t);
        }
        let blue = sim.aaa_blue(k);
        let at = DVec3::new(e, hills.height_m(e, n) as f64, -n);
        add(Who::Unit(k), at, false, shape, blue, u.kind.name_on(blue).into(), REACH_GROUND);
    }
    // The radar sites (a SAM vehicle's site is the vehicle).
    for (i, o) in sim.objects().iter().enumerate().skip(1).take(sim.ground_unit_count()) {
        let gone = o.flags & (oflags::DESTROYED | oflags::SHIP | oflags::AIRFIELD) != 0;
        if o.unit_type <= 0 || gone || o.x == 0 && o.y == 0 || sim.object_carried(i) {
            continue;
        }
        let (e, n) = (o.x as f64 * 32.0 * WU, (0x8000 - o.y) as f64 * 32.0 * WU);
        let blue = o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0;
        let at = DVec3::new(e, hills.height_m(e, n) as f64, -n);
        let name = sim.threat_name(o.unit_type).to_string();
        add(Who::Object(i), at, false, Shape::Sam, blue, name, REACH_GROUND);
    }
    for c in contacts.iter().flat_map(|c| &c.list) {
        if c.kind == crate::mfd::ContactKind::Ship {
            let who = Who::Ship((c.east / 32.0) as i32, (c.north / 32.0) as i32);
            let at = wu_to_bevy(c.east, c.north, 0.0);
            add(who, at, false, Shape::Ship, c.friendly, String::new(), REACH_SHIP);
        }
    }
    out.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    out
}

/// Nothing stands between the eye and a unit: hills, mountains, cloud.
fn in_sight(
    sim: &stealth_sim::Sim,
    hills: &stealth_sim::hills::Hills,
    eye: DVec3,
    mark: &Mark,
) -> bool {
    let to = mark.at + DVec3::Y * 3.0;
    let map = |p: DVec3| {
        let (e, n, alt) = crate::world::bevy_to_wu(p);
        ((e / 32.0) as i32, 0x8000 - (n / 32.0) as i32, alt as i32)
    };
    // The rolling hills between them, a sample every 150 m or so (not right at the unit: it
    // stands on one).
    let steps = ((eye.distance(to) / 150.0) as usize).clamp(4, 60);
    let hidden = (1..steps).any(|i| {
        let p = eye.lerp(to, i as f64 / steps as f64);
        p.distance(to) > 60.0 && hills.height_m(p.x, -p.z) as f64 > p.y + 1.0
    });
    !hidden && sim.clear_sight(map(eye), map(to))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn icons(
    mut commands: Commands,
    time: Res<Time<Real>>,
    combat: Res<Combat>,
    settings: Res<Settings>,
    contacts: Option<Res<crate::mfd::Contacts>>,
    theater: Option<Res<crate::world::Theater>>,
    origin: Res<FloatingOrigin>,
    eye: Query<(&GlobalTransform, &Camera, &Projection), (With<EyeCamera>, Without<IconSlot>)>,
    mut q: Query<
        (
            &mut Transform,
            &mut GlobalTransform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<IconSlot>,
    >,
    mut state: Local<Signs>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let s = &mut *state;
    // (Slots of a flight ended are gone with it.)
    s.slots.retain(|&e| q.contains(e) || !settings.unit_icons);
    let eye = eye.iter().next().filter(|_| settings.unit_icons && combat.end.is_none());
    let Some((eye_tf, camera, projection)) = eye else {
        for e in s.slots.drain(..) {
            commands.entity(e).try_despawn();
        }
        *s = Signs::default();
        return;
    };
    let now = time.elapsed_secs();
    let eye = eye_tf.translation().as_dvec3() + origin.origin;
    let hills = theater.as_ref().map(|t| t.hills.clone()).unwrap_or_default();

    // The signs' size: an angle, no less than a few pixels on a flat screen.
    let px_per_rad = match (projection, camera.physical_target_size()) {
        (Projection::Perspective(p), Some(size)) => Some(size.y as f32 * 0.5 / (p.fov * 0.5).tan()),
        _ => None,
    };
    let mut angle = ANGLE * settings.player_label_size;
    if let Some(k) = px_per_rad {
        angle = angle.max(LEAST_PX / k);
    }
    // Drawn about as many texels high as pixels it covers, in steps.
    let px = px_per_rad.map_or(64.0, |k| angle * k).clamp(LEAST_PX, 120.0);
    let px = ((px / 8.0).ceil() * 8.0) as u32;

    let mut shown = marks(&combat, contacts.as_deref(), &hills, eye, !settings.player_labels);
    shown.truncate(4 * MOST);
    shown.retain(|m| {
        let look = s.sight.get(&m.who).copied();
        // (Not every unit in the same frame.)
        let wait = LOOK_S * (0.8 + 0.4 * ((m.dist * 7.3).fract() as f32));
        match look {
            Some((seen, t)) if now - t < wait => seen,
            _ => {
                let seen = in_sight(&combat.sim, &hills, eye, m);
                s.sight.insert(m.who, (seen, now));
                seen
            }
        }
    });
    shown.truncate(MOST);
    s.sight.retain(|_, (_, t)| now - *t < 4.0 * LOOK_S);
    s.last.retain(|who, _| shown.iter().any(|m| m.who == *who));

    let quad = s.quad.get_or_insert_with(|| meshes.add(Rectangle::new(1.0, 1.0))).clone();
    // Where the signs with text are (across and up from the eye, in sign heights; half their
    // width): one behind another keeps its icon alone.
    let mut texts: Vec<(Vec2, f32)> = Vec::new();
    let mut drawn = 0;
    let mut used = 0;
    for m in &shown {
        let dist = distance_text(m.dist);
        let mut text = if m.name.is_empty() { dist } else { format!("{} {dist}", m.name) };
        let d = (m.at - eye).as_vec3();
        let place = Vec2::new(d.x.atan2(-d.z), (d.y / d.length().max(1.0)).asin()) / angle;
        let half = stroke_width(&text, TEXT) / HEIGHT / 2.0;
        let flat = (place.y * angle).cos();
        let hidden = texts.iter().any(|(q, w)| {
            let across = crate::ground_radar::angle_diff(place.x * angle, q.x * angle) / angle;
            (across * flat).abs() < half + w && (place.y - q.y).abs() < 0.8
        });
        if hidden {
            text.clear();
        } else {
            texts.push((place, half));
        }
        let mut key = Key { shape: m.shape, blue: m.blue, text, px };
        if !s.signs.contains_key(&key) {
            if drawn < DRAWN_A_FRAME {
                drawn += 1;
                let (image, aspect) = picture(&key);
                let material = materials.add(StandardMaterial {
                    base_color_texture: Some(images.add(image)),
                    unlit: true,
                    fog_enabled: false,
                    alpha_mode: AlphaMode::Blend,
                    cull_mode: None,
                    ..default()
                });
                s.signs.insert(key.clone(), Sign { material, aspect, used: now });
            } else if let Some(last) = s.last.get(&m.who).filter(|k| s.signs.contains_key(k)) {
                key = last.clone();
            } else {
                continue;
            }
        }
        let Some(sign) = s.signs.get_mut(&key) else { continue };
        sign.used = now;
        let sign = sign.clone();
        s.last.insert(m.who, key);

        let height = m.dist * angle as f64;
        let lift = if m.air { LIFT_AIR } else { LIFT_GROUND } + height * LIFT_HEIGHTS;
        let at = m.at + DVec3::Y * lift;
        // Its front (+Z) towards the eye, upright.
        let away = (at - eye).as_vec3();
        let mut t = Transform::from_translation((at - origin.origin).as_vec3())
            .with_scale(Vec3::new(height as f32 * sign.aspect, height as f32, 1.0));
        if away.length_squared() > 1e-6 {
            t = t.looking_to(away, Vec3::Y);
        }
        let slot = s.slots.get(used).copied();
        used += 1;
        match slot.and_then(|e| q.get_mut(e).ok()) {
            Some((mut tf, mut gtf, mut vis, mut material)) => {
                *tf = t;
                *gtf = GlobalTransform::from(t);
                if material.0 != sign.material {
                    material.0 = sign.material;
                }
                vis.set_if_neq(Visibility::Visible);
            }
            None if slot.is_none() => {
                // Shown from the next frame, placed.
                let e = commands.spawn((
                    IconSlot,
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(sign.material),
                    t,
                    Visibility::Hidden,
                    // Only the eye cameras (not the targeting pod's or the recon cameras).
                    RenderLayers::layer(crate::camera::MAIN_LOD_LAYER),
                    NoFrustumCulling,
                    NotShadowCaster,
                ));
                s.slots.push(e.id());
            }
            None => {}
        }
    }
    for &e in s.slots.iter().skip(used) {
        if let Ok((_, _, mut vis, _)) = q.get_mut(e) {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
    // Pictures nobody shows any more.
    s.signs.retain(|_, sign| now - sign.used < KEEP_S);
}

/// What an icon is drawn of, in its box (-1..1, y down).
enum Part {
    /// A thick line: from, to, width.
    Bar([f32; 2], [f32; 2], f32),
    Disc([f32; 2], f32),
    Tri([[f32; 2]; 3]),
}

fn parts(shape: Shape) -> Vec<Part> {
    use Part::*;
    // A vehicle's hull and wheels or tracks.
    let hull =
        |y: f32| vec![Bar([-0.75, y], [0.75, y], 0.45), Bar([-0.6, y + 0.3], [0.6, y + 0.3], 0.3)];
    match shape {
        Shape::Jet => vec![
            Bar([0.0, -0.75], [0.0, 0.75], 0.26),
            Tri([[0.0, -0.95], [0.13, -0.7], [-0.13, -0.7]]),
            Tri([[0.0, -0.35], [0.95, 0.4], [-0.95, 0.4]]),
            Tri([[0.0, 0.35], [0.5, 0.9], [-0.5, 0.9]]),
        ],
        Shape::Helicopter => vec![
            Disc([0.0, -0.15], 0.33),
            Bar([0.0, 0.0], [0.0, 0.85], 0.18),
            Bar([-0.25, 0.8], [0.25, 0.8], 0.16),
            Bar([-0.75, -0.9], [0.75, 0.6], 0.14),
            Bar([0.75, -0.9], [-0.75, 0.6], 0.14),
        ],
        Shape::Drone => vec![
            Tri([[0.0, -0.7], [0.75, 0.6], [-0.75, 0.6]]),
            Bar([-0.75, 0.35], [-0.75, 0.75], 0.14),
            Bar([0.75, 0.35], [0.75, 0.75], 0.14),
        ],
        Shape::Tank => {
            let mut p = hull(0.3);
            p.push(Bar([-0.3, -0.15], [0.3, -0.15], 0.42));
            p.push(Bar([0.2, -0.2], [1.0, -0.35], 0.14));
            p
        }
        Shape::Carrier => {
            let mut p = hull(0.2);
            p.push(Bar([-0.15, -0.2], [0.15, -0.2], 0.3));
            p.push(Bar([0.1, -0.22], [0.65, -0.3], 0.1));
            p
        }
        Shape::Truck => vec![
            Bar([-0.55, -0.05], [0.25, -0.05], 0.7),
            Bar([0.55, 0.12], [0.75, 0.12], 0.45),
            Disc([-0.45, 0.45], 0.22),
            Disc([0.5, 0.45], 0.22),
        ],
        Shape::Gun => {
            let mut p = hull(0.4);
            p.push(Bar([-0.25, 0.05], [0.25, 0.05], 0.35));
            p.push(Bar([0.0, 0.0], [0.55, -0.85], 0.12));
            p.push(Bar([0.25, 0.1], [0.8, -0.75], 0.12));
            p
        }
        Shape::Sam => {
            let mut p = hull(0.5);
            p.push(Bar([-0.55, 0.2], [0.35, -0.6], 0.24));
            p.push(Tri([[0.65, -0.88], [0.45, -0.47], [0.23, -0.72]]));
            p
        }
        Shape::Infantry => vec![
            Disc([0.0, -0.6], 0.24),
            Bar([0.0, -0.25], [0.0, 0.3], 0.4),
            Bar([-0.05, 0.3], [-0.25, 0.9], 0.18),
            Bar([0.05, 0.3], [0.25, 0.9], 0.18),
            Bar([-0.45, 0.1], [0.65, -0.6], 0.16),
        ],
        Shape::Ship => vec![
            Tri([[-0.95, 0.2], [0.98, 0.2], [0.65, 0.65]]),
            Tri([[-0.95, 0.2], [0.65, 0.65], [-0.8, 0.65]]),
            Bar([-0.45, 0.0], [0.3, 0.0], 0.4),
            Bar([-0.1, -0.2], [-0.1, -0.75], 0.14),
        ],
    }
}

/// The icon over its line of text, dark outlined, and its width per height.
fn picture(key: &Key) -> (Image, f32) {
    // Drawing units to texels.
    let k = key.px as f32 * FINE as f32 / HEIGHT;
    let text_w = stroke_width(&key.text, TEXT);
    let w = (text_w.max(ICON) + 4.0 * PAD) * key.px as f32 / HEIGHT;
    let (tw, th) = (w.ceil() as usize, key.px as usize);
    let mut c = Canvas::new(tw * FINE, th * FINE);
    let mid = Vec2::new(tw as f32 * FINE as f32 / 2.0, (PAD + ICON / 2.0 + 1.0) * k);
    let r = ICON / 2.0 * k;
    let at = |p: [f32; 2]| mid + Vec2::from(p) * r;
    for (ink, grow) in [(SHADE, OUTLINE * k), (INK, 0.0)] {
        for part in parts(key.shape) {
            match part {
                Part::Bar(a, b, width) => c.stroke(at(a), at(b), width * r + 2.0 * grow, ink),
                Part::Disc(o, radius) => {
                    let o = at(o);
                    c.circle(o.x, o.y, radius * r + grow, ink);
                }
                Part::Tri(p) => {
                    let p = p.map(at);
                    c.triangle(p, ink);
                    if grow > 0.0 {
                        c.polyline(&[p[0], p[1], p[2], p[0]], 2.0 * grow, ink);
                    }
                }
            }
        }
    }
    let y = (HEIGHT - PAD - TEXT / 2.0 - 1.0) * k;
    let pen = (TEXT * 0.17 * k, (TEXT * 0.17 + 2.0 * OUTLINE) * k);
    stroke_text_at(&mut c, mid.x, y, &key.text, TEXT * k, pen.1, SHADE, Align::Centre);
    stroke_text_at(&mut c, mid.x, y, &key.text, TEXT * k, pen.0, INK, Align::Centre);

    // Averaged down to the picture.
    let ink = if key.blue { BLUE } else { RED };
    let mut data = Vec::with_capacity(tw * th * 4);
    for y in 0..th {
        for x in 0..tw {
            let (mut sum, mut n) = ([0u32; 3], 0u32);
            for sy in 0..FINE {
                for sx in 0..FINE {
                    let colour = match c.get((x * FINE + sx) as i32, (y * FINE + sy) as i32) {
                        SHADE => DARK,
                        INK => ink,
                        _ => continue,
                    };
                    n += 1;
                    for (s, v) in sum.iter_mut().zip(colour) {
                        *s += v as u32;
                    }
                }
            }
            data.extend(sum.map(|v| (v / n.max(1)) as u8));
            data.push((n * 240 / (FINE * FINE) as u32) as u8);
        }
    }
    let size = Extent3d { width: tw as u32, height: th as u32, depth_or_array_layers: 1 };
    let mut image =
        Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, default());
    image.sampler = ImageSampler::linear();
    (image, tw as f32 / th as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon has its side's colour in the middle and nothing cut off at its edges.
    #[test]
    fn icons_fit_their_picture() {
        use Shape::*;
        for shape in [Jet, Helicopter, Drone, Tank, Carrier, Truck, Gun, Sam, Infantry, Ship] {
            for blue in [true, false] {
                let key = Key { shape, blue, text: "T-90 2.4".into(), px: 64 };
                let (image, aspect) = picture(&key);
                let (w, h) = (image.width() as usize, image.height() as usize);
                assert!((aspect - w as f32 / h as f32).abs() < 1e-6);
                let data = image.data.as_ref().unwrap();
                let texel = |x: usize, y: usize| &data[(y * w + x) * 4..][..4];
                let ink = if blue { BLUE } else { RED };
                let full = (0..w * h).filter(|&i| data[i * 4..][..3] == ink).count();
                assert!(full > 150, "{shape:?} {full}");
                for x in 0..w {
                    assert_eq!((texel(x, 0)[3], texel(x, h - 1)[3]), (0, 0), "{shape:?}");
                }
                for y in 0..h {
                    assert_eq!((texel(0, y)[3], texel(w - 1, y)[3]), (0, 0), "{shape:?}");
                }
            }
        }
    }

    #[test]
    fn far_distances_come_in_steps() {
        assert_eq!(distance_text(2_440.0), "2.4");
        assert_eq!(distance_text(12_300.0), "12");
    }
}
