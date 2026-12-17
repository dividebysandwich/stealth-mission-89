//! The scenes from the cockpit: a random aircraft's forward view as it maneuvers
//! (`Shot::Cockpit`), and the ones closing in on a screen (`slam.rs`, `helmet.rs`, `comanche.rs`).
//! The cockpit's model comes from `cockpit3d::scene`; its screens show what the scene draws.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::director::{Shot, shot_on};
use super::stage::{Camera, Stage};
use super::{SceneFov, ShotEntity, ShotSet};
use crate::aircraft::AircraftKind;
use crate::cockpit3d::scene::{SceneCockpits, SceneScreens, Screen, Seat};
use crate::world::WorldPos;

pub(super) fn build(app: &mut App) {
    app.add_systems(
        Update,
        (
            (super::pod::fit_pods, fit_cockpits)
                .chain()
                .after(ShotSet)
                .run_if(resource_exists::<super::director::Director>),
            forward_view.in_set(ShotSet).run_if(shot_on(Shot::Cockpit)),
            scene_aircraft.after(ShotSet).run_if(resource_exists::<super::director::Director>),
        ),
    );
}

/// How the scene's cockpit's aircraft moved (`scene_aircraft`).
struct Motion {
    seat: Seat,
    pos: DVec3,
    /// Smoothed velocity and acceleration (m/s, m/s²).
    vel: Vec3,
    acc: Vec3,
    /// The made-up waypoint (for the HSI).
    to: DVec3,
    /// Frames seen: the first ones have no speed to go by.
    frames: u32,
}

/// The made-up waypoint: this far off the first heading (degrees) and this far ahead (m).
const WAYPOINT: (f32, f64) = (28.0, 42_000.0);

/// How fast the speed and the load follow the cabin's motion (1/s).
const MOTION_FOLLOW: f32 = 4.0;

/// The scene's cockpit's aircraft as it flies (`cockpit3d::SceneAircraft`, for its instruments
/// and night lighting): its speed, climb and load from how its cabin moves.
fn scene_aircraft(
    mut commands: Commands,
    cabins: Query<(&Cabin, &WorldPos, &Transform)>,
    director: Res<super::director::Director>,
    theater: Option<Res<crate::world::Theater>>,
    time: Res<Time>,
    mut last: Local<Option<Motion>>,
) {
    let Some((cabin, wp, tf)) = cabins.iter().find(|(c, _, _)| c.fitted.is_some()) else {
        if last.take().is_some() {
            commands.remove_resource::<crate::cockpit3d::SceneAircraft>();
        }
        return;
    };
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let rot = tf.rotation;
    let forward = rot * Vec3::NEG_Z;
    let m = match last.as_mut() {
        // The same aircraft (a jump of a kilometre is another scene's).
        Some(m) if m.seat == cabin.seat && (wp.0 - m.pos).length() < 1000.0 => m,
        _ => {
            let heading = forward.x.atan2(-forward.z).to_degrees() + WAYPOINT.0;
            let (s, c) = heading.to_radians().sin_cos();
            let to = wp.0 + DVec3::new(s as f64, 0.0, -c as f64) * WAYPOINT.1;
            last.insert(Motion {
                seat: cabin.seat,
                pos: wp.0,
                vel: Vec3::ZERO,
                acc: Vec3::ZERO,
                to,
                frames: 0,
            })
        }
    };
    let raw = ((wp.0 - m.pos) / dt as f64).as_vec3();
    m.pos = wp.0;
    m.frames += 1;
    let k = 1.0 - (-MOTION_FOLLOW * dt).exp();
    let vel = if m.frames <= 2 { raw } else { m.vel + (raw - m.vel) * k };
    if m.frames > 3 {
        m.acc += ((vel - m.vel) / dt - m.acc) * k;
    }
    m.vel = vel;

    let kind = match cabin.seat {
        Seat::Cockpit(k) | Seat::Crew(k) => k,
        Seat::Console(_) => AircraftKind::F16,
    };
    let flight = kind.spec().flight();
    let mut a = crate::flight::Aircraft::new_on_runway(flight.fuel * 0.65);
    let wu = crate::world::WU as f32;
    a.orientation = rot;
    let speed = m.vel.length();
    a.velocity = speed * 1.943_84 * 27.0;
    a.altitude = wp.0.y as f32 / wu;
    let (east, north, _) = crate::world::bevy_to_wu(wp.0);
    let ground = theater
        .map_or(0.0, |t| t.hills.ground_m(east * crate::world::WU, north * crate::world::WU));
    a.ground_altitude = ground.max(0.0) / wu;
    a.climb_rate = m.vel.y / wu;
    // The load: the acceleration and gravity along the aircraft's up.
    let up = rot * Vec3::Y;
    a.gees = ((m.acc + Vec3::Y * 9.81).dot(up) / 9.81).clamp(-3.0, 9.0) * 16.0;
    // The angle of attack: the flight path under the nose (as the trim gives it).
    let aoa = if speed > 20.0 {
        let body = rot.inverse() * (m.vel / speed);
        (-body.y).atan2(-body.z).to_degrees().clamp(-5.0, 20.0)
    } else {
        0.0
    };
    a.trim = aoa / 360.0 * 65536.0;
    let agl = (wp.0.y as f32 - ground).max(0.0);
    a.on_ground = speed < 40.0 && agl < 8.0;
    a.gear_down = a.on_ground;
    a.has_flown = true;
    (a.thrust, a.set_thrust) = (82.0, 82.0);
    if let Some(w) = flight.aero.swing_wing {
        let (_, sound) = crate::flight::modern::atmosphere(a.altitude);
        a.wing_sweep = w.scheduled(a.velocity / 16.0 / sound, false);
    }
    let off = m.to - wp.0;
    let bearing = (off.x.atan2(-off.z) as f32).to_degrees().rem_euclid(360.0);
    let range = (off.length() / 1000.0) as f32;
    commands.insert_resource(crate::cockpit3d::SceneAircraft {
        aircraft: a,
        seat: cabin.seat,
        clock: (director.look.hours * 3600.0) as f32 + director.t,
        waypoint: (bearing, range),
    });
}

/// A scene's own aircraft seen from inside: where it flies (its root, without the outside
/// model) and the seat's model it wants (`fit_cockpits` puts it there), with the camera
/// pictures its screens show.
#[derive(Component)]
pub struct Cabin {
    pub seat: Seat,
    pub pod: Option<Handle<Image>>,
    /// The cockpit's root once it's there.
    pub fitted: Option<Entity>,
    /// The eye point (the aircraft's frame, m).
    pub eye: Vec3,
}

impl Cabin {
    pub fn new(seat: Seat, pod: Option<Handle<Image>>) -> Self {
        Cabin { seat, pod, fitted: None, eye: Vec3::ZERO }
    }
}

/// Spawns a root for the scene's own aircraft (its place set by the scene).
pub fn spawn_cabin(stage: &mut Stage, cabin: Cabin) -> Entity {
    stage
        .commands
        .spawn((
            ShotEntity,
            cabin,
            WorldPos::default(),
            Transform::default(),
            Visibility::default(),
        ))
        .id()
}

/// Fits the cockpits wanted, once their models are loaded.
fn fit_cockpits(
    mut commands: Commands,
    mut kit: SceneCockpits,
    mut cabins: Query<(
        Entity,
        &mut Cabin,
        Option<&super::pod::WantsPod>,
        Option<&super::pod::PodImage>,
    )>,
) {
    for (e, mut c, wants, pod) in &mut cabins {
        // Its camera picture first, if it shows one.
        if c.fitted.is_some() || (wants.is_some() && pod.is_none()) {
            continue;
        }
        if let Some(p) = pod {
            c.pod = Some(p.0.clone());
        }
        c.eye = kit.eye(c.seat);
        c.fitted = kit.spawn(&mut commands, e, c.seat, c.pod.clone());
    }
}

/// The camera at the eye of a cabin flying at `p` turned `rot`, looking `look` (yaw left,
/// pitch up, radians) from straight ahead.
pub fn eye_camera(cam: &mut Camera, cabin: &Cabin, p: DVec3, rot: Quat, look: Vec2) {
    let eye = p + (rot * cabin.eye).as_dvec3();
    if let Ok((mut wp, mut tf)) = cam.single_mut() {
        wp.0 = eye;
        tf.rotation = rot * Quat::from_euler(EulerRot::YXZ, look.x, look.y, 0.0);
    }
}

/// The aircraft that fly the forward view: the fast jets and the attack helicopters.
const FORWARD: [AircraftKind; 9] = [
    AircraftKind::F16,
    AircraftKind::F22,
    AircraftKind::FA18E,
    AircraftKind::F117,
    AircraftKind::Tornado,
    AircraftKind::A10,
    AircraftKind::AV8B,
    AircraftKind::AH64,
    AircraftKind::RAH66,
];

/// A random aircraft's forward view, low over the land and pulling through hard turns.
#[allow(clippy::too_many_arguments)]
fn forward_view(
    mut stage: Stage,
    mut screens: SceneScreens,
    (art, fonts, settings): (
        Res<crate::cockpit::CockpitArt>,
        Res<crate::font::Fonts>,
        Res<crate::settings::Settings>,
    ),
    mut cabins: Query<(&Cabin, &mut WorldPos, &mut Transform), Without<super::SceneCamera>>,
    mut flight: Local<Option<super::stage::Maneuver>>,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
) {
    let kind = FORWARD[stage.director.pick(FORWARD.len())];
    let heli = kind.spec().helicopter;
    if stage.begin(&[]) {
        let start = stage.land() + DVec3::Y * if heli { 60.0 } else { 300.0 };
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let speed = if heli { 60.0 } else { 220.0 };
        let agile = !heli && kind != AircraftKind::F117;
        let long = super::director::SHOT_SECONDS + 1.0;
        *flight = Some(super::stage::Maneuver::random(
            stage.director.roll,
            start,
            heading,
            speed,
            agile,
            long,
        ));
        spawn_cabin(&mut stage, Cabin::new(Seat::Cockpit(kind), None));
        return;
    }
    let Some(w) = flight.as_ref() else { return };
    let (mut p, rot, vel) = w.at(stage.director.t);
    // Over the hills, never into them.
    p.y = p.y.max(stage.ground(p) + if heli { 40.0 } else { 150.0 });
    let Ok((cabin, mut wp, mut tf)) = cabins.single_mut() else { return };
    wp.0 = p;
    tf.rotation = rot;
    eye_camera(&mut cam, cabin, p, rot, Vec2::new(0.0, -0.02));
    fov.0 = 50f32.to_radians();
    if cabin.fitted.is_some() {
        let t = stage.director.t;
        let f = rot * Vec3::NEG_Z;
        let flight =
            super::pages::Flight { heading: f.x.atan2(-f.z), speed: vel.length(), kind, t };
        draw_pages(&mut screens, &fonts, &flight, stage.director.roll);
        let alt = (p.y - stage.ground(p)) as f32;
        let mode = crate::hud::HudMode::Nav;
        draw_hud(&mut screens, &art, &fonts, &settings, kind, rot, vel, alt, mode, None, t);
    }
}

/// Engines running at cruise power (the engine page's), `t` seconds into the scene.
pub fn cruise_engines(kind: AircraftKind, t: f32) -> crate::eng_page::Eng {
    let n = match kind {
        AircraftKind::F16 | AircraftKind::F117 | AircraftKind::AV8B => 1,
        AircraftKind::C5 | AircraftKind::AC130 => 4,
        _ => 2,
    };
    let wob = (t * 1.3).sin() * 0.4;
    let mut e = crate::eng_page::Eng {
        engines: n,
        nr: 100.0,
        flow: 6400.0,
        fuel: 7200.0,
        bingo: 2000.0,
        ..Default::default()
    };
    for i in 0..n {
        e.core[i] = 91.0 + wob + i as f32 * 0.3;
        e.fan[i] = 88.0 + wob;
        e.temp[i] = 735.0 + wob * 6.0;
        e.oil[i] = 42.0;
        e.oil_t[i] = 88.0;
        e.nozzle[i] = 35.0;
        e.tq[i] = 72.0 + wob;
    }
    e
}

/// The MFDs, each a different page, the scene's pick.
pub fn draw_pages(
    screens: &mut SceneScreens,
    fonts: &crate::font::Fonts,
    flight: &super::pages::Flight,
    seed: u32,
) {
    let sides = [Screen::Left, Screen::Right, Screen::Third, Screen::Fourth];
    let pages = super::pages::pick(flight.kind, sides.len(), seed);
    for (side, page) in sides.into_iter().zip(pages) {
        if let Some(mut tex) = screens.canvas(side) {
            super::pages::draw(&mut tex.canvas, fonts, page, flight);
            tex.transparent = false;
            tex.dirty = true;
        }
    }
}

/// The signature page with radars round the aircraft (`mpd::threat_fixture`), its bloom
/// pulsing.
pub fn draw_rcs(c: &mut crate::canvas::Canvas, t: f32) {
    let (emitters, emv, history) = crate::mpd::threat_fixture();
    let th = crate::mpd::Threats {
        emitters: &emitters,
        emv: &emv,
        history: &history,
        bay_open: false,
        gear_down: false,
        pitch: 0.05,
        roll: (t * 1.2).sin() * 0.5,
    };
    crate::avionics::draw_rcs(c, &th, 1, (t * 2.0) as i32 % 2 == 0);
}

/// What drawing a scene's HUD takes.
#[derive(bevy::ecs::system::SystemParam)]
pub struct HudKit<'w> {
    art: Res<'w, crate::cockpit::CockpitArt>,
    fonts: Res<'w, crate::font::Fonts>,
    settings: Res<'w, crate::settings::Settings>,
}

impl HudKit<'_> {
    /// Draws the HUD (`draw_hud`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        screens: &mut SceneScreens,
        kind: AircraftKind,
        rot: Quat,
        vel: Vec3,
        alt: f32,
        mode: crate::hud::HudMode,
        weapon: Option<(u32, &str)>,
        t: f32,
    ) {
        let (art, fonts, settings) = (&*self.art, &*self.fonts, &*self.settings);
        draw_hud(screens, art, fonts, settings, kind, rot, vel, alt, mode, weapon, t);
    }
}

/// The HUD of a scene's cockpit: flying `rot` at `vel` (Bevy m/s), `alt` metres up, in the
/// HUD's `mode` (its weapon `weapon`), drawn as the cockpit's own (classic or modern).
#[allow(clippy::too_many_arguments)]
pub fn draw_hud(
    screens: &mut SceneScreens,
    art: &crate::cockpit::CockpitArt,
    fonts: &crate::font::Fonts,
    settings: &crate::settings::Settings,
    kind: AircraftKind,
    rot: Quat,
    vel: Vec3,
    alt: f32,
    mode: crate::hud::HudMode,
    weapon: Option<(u32, &str)>,
    t: f32,
) {
    let Some(mut tex) = screens.canvas(Screen::Hud) else { return };
    let frame = hud_frame(settings, kind, rot, vel, alt, mode, weapon, t);
    tex.canvas.px.fill(0);
    if tex.canvas.w == 320 {
        crate::hud::draw(&mut tex.canvas, art, fonts, &frame);
    } else {
        crate::hud::modern::draw(&mut tex.canvas, &frame);
    }
    tex.dirty = true;
}

/// What a scene's HUD shows (`draw_hud`), the F-14's VDI too.
#[allow(clippy::too_many_arguments)]
pub fn hud_frame(
    settings: &crate::settings::Settings,
    kind: AircraftKind,
    rot: Quat,
    vel: Vec3,
    alt: f32,
    mode: crate::hud::HudMode,
    weapon: Option<(u32, &str)>,
    t: f32,
) -> crate::hud::HudFrame {
    let bam = |a: f32| (a / std::f32::consts::TAU * 65536.0).round() as i32;
    let f = rot * Vec3::NEG_Z;
    let r = rot * Vec3::X;
    let heading = f.x.atan2(-f.z).rem_euclid(std::f32::consts::TAU);
    let pitch = f.y.clamp(-1.0, 1.0).asin();
    let roll = (-r.y).clamp(-1.0, 1.0).asin();
    let s = crate::settings::Settings { aircraft: kind, ..settings.clone() };
    let speed = vel.length();
    crate::hud::HudFrame {
        scale: s.hud_scale(),
        classic_scale: s.classic_hud_scale(),
        state: crate::hud::HudState { mode, ..Default::default() },
        knots: (speed * 1.944) as i32,
        alt: (alt * 3.281) as i32,
        heading: bam(heading) as u16,
        pitch: bam(pitch) as i16,
        roll: bam(roll) as i16,
        gees: (16.0 / roll.cos().max(0.3)) as i32,
        stall_knots: 120,
        blink: (t * 2.0) as i32 % 2 == 0,
        weapon: weapon.map(|(n, w)| (n, w.to_string())),
        weapon_air_to_air: mode == crate::hud::HudMode::Air,
        orientation: rot,
        path_dir: vel.normalize_or(f),
        mach: speed / 340.0,
        aoa: 4.0,
        radar_alt: alt * 3.281,
        ..Default::default()
    }
}
