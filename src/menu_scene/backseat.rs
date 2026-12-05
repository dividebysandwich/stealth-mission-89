//! The scenes from the other seat: the A-6's bombardier/navigator at his radar, his look going
//! over to the pilot's displays (`Shot::Intruder`); the F-14's radar intercept officer taking
//! aircraft into single target track (`Shot::RioRadar`) and locking the LANTIRN on a vehicle
//! (`Shot::RioLantirn`); the Tornado's weapon systems officer low over the land, the terrain
//! page before him (`Shot::Wso`). Their displays are the flight's own, drawn from the scene's
//! made-up flight.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;

use super::cockpits::{Cabin, eye_camera, spawn_cabin};
use super::comanche::screen_aim;
use super::director::{Shot, shot_on};
use super::pod::{self, PodCamera};
use super::stage::{self, Camera, Head, Rolls, Stage, Weave, enu};
use super::{SceneCamera, SceneFov, ShotEntity, ShotSet};
use crate::aa_radar::Target;
use crate::aircraft::AircraftKind;
use crate::awg9::{Awg9, Awg9Controls, Mode};
use crate::cockpit3d::scene::{SceneScreens, Screen, Seat};
use crate::ground_radar::{Candidate, GroundRadar, RadarTarget};
use crate::mfd::{ContactRef, MfdSide};
use crate::tomcat::avionics::{Cursor, Cursors, TomcatScene};
use crate::tomcat::{self, TomcatPanel};
use crate::world::WorldPos;

pub(super) fn build(app: &mut App) {
    app.add_systems(
        Update,
        (
            intruder.run_if(shot_on(Shot::Intruder)),
            rio_radar.run_if(shot_on(Shot::RioRadar)),
            rio_lantirn.run_if(shot_on(Shot::RioLantirn)),
            wso.run_if(shot_on(Shot::Wso)),
        )
            .in_set(ShotSet),
    );
}

/// The scenes' cabins, to fly.
type Cabins<'w, 's, F> = Query<
    'w,
    's,
    (&'static Cabin, &'static mut WorldPos, &'static mut Transform, &'static GlobalTransform),
    F,
>;

/// An attitude's heading (rad clockwise from north), pitch and roll (right wing down positive).
fn angles(rot: Quat) -> (f32, f32, f32) {
    let (f, r) = (rot * Vec3::NEG_Z, rot * Vec3::X);
    (f.x.atan2(-f.z), f.y.clamp(-1.0, 1.0).asin(), (-r.y).clamp(-1.0, 1.0).asin())
}

/// Metres east and north of a place (Bevy metres).
fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, -p.z)
}

// ---------------------------------------------------------------------------------------------
// The A-6's bombardier/navigator.

/// The A-6's flight and the point its computer steers to.
#[derive(Component)]
struct IntruderRun {
    flight: Weave,
    target: DVec3,
}

/// The radars' pictures, kept between frames.
#[derive(Default)]
struct IntruderRadars {
    search: GroundRadar,
    terrain: crate::intruder::terrain::TerrainScan,
    stream: crate::intruder::vdi::Stream,
    /// Seconds of the search radar's sweep still to be made up for (`FIRST_PASS`).
    owed: f32,
}

/// The search radar's first pass across its scan (s of its sweep), made in the scene's first
/// frames in steps of `FIRST_PASS_STEP` s, no more of them a frame than fit `FIRST_PASS_BUDGET`.
const FIRST_PASS: f32 = 2.0;
const FIRST_PASS_STEP: f32 = 1.0 / 30.0;
const FIRST_PASS_BUDGET: std::time::Duration = std::time::Duration::from_millis(4);

/// The sensor scope's picture (pixels) and the pod's field of view (rad).
const SENSOR: (u32, u32) = (320, 240);
const SENSOR_FOV: f32 = 0.07;
/// The A-6's height over the ground (m) and speed (m/s), how far out it starts (m).
const INTRUDER_AGL: f64 = 450.0;
const INTRUDER_SPEED: f32 = 215.0;
const INTRUDER_OUT: f64 = 13_000.0;

/// What the search radar paints brightly round `own` (metres east, north): the theater's
/// airfields and the enemy's sites.
fn landmarks(stage: &Stage, own: DVec2, range: f64) -> Vec<Candidate> {
    let places = stage.places();
    let sams = places.sams.iter().map(|&(p, _)| (p, 18.0));
    let fields = places.airfields.iter().map(|&p| (p, 30.0));
    sams.chain(fields)
        .filter(|(p, _)| p.distance(own) < range)
        .enumerate()
        .map(|(i, (p, rcs))| Candidate {
            east: p.x,
            north: p.y,
            height: 8.0,
            rcs,
            target: RadarTarget::Object(i + 1),
        })
        .collect()
}

/// The bombardier/navigator's look: from his radar indicator (now and then from the sensor
/// scope first) across the panel to the pilot's displays, sometimes resting on the armament
/// panel between the seats on the way, and closing on one of the pilot's two displays at the
/// end. How long it rests where, how fast it turns and the line it takes are the scene's own.
fn intruder_head(roll: u32, dvri: Vec2, sensor: Vec2, vdi: Vec2, phd: Vec2) -> Head {
    let mut r = Rolls::new(roll, 0xA6);
    let deg = f32::to_radians;
    let scope_first = r.next() < 0.35;
    let mut head = Head::new(if scope_first { sensor } else { dvri }, deg(34.0), &mut r);
    if scope_first {
        let (at, turn) = (r.range(0.9, 1.4), r.range(0.6, 0.85));
        head.then(at, dvri, deg(r.range(28.0, 33.0)), turn, r.range(-0.02, 0.02));
    }
    let mut at = head.last() + r.range(1.5, 2.1);
    if r.next() < 0.4 {
        // The armament panel between the seats, a little lower.
        let mid = dvri.lerp(vdi, r.range(0.4, 0.6)) + Vec2::Y * r.range(-0.14, -0.05);
        head.then(at, mid, deg(r.range(34.0, 40.0)), r.range(0.7, 0.9), r.range(-0.03, 0.03));
        at += r.range(1.0, 1.4);
    }
    // The pilot's side: somewhere between his two displays, both in the view.
    let both = vdi.lerp(phd, r.range(0.3, 0.7)) + Vec2::new(r.range(-0.03, 0.03), 0.0);
    head.then(at, both, deg(r.range(38.0, 46.0)), r.range(1.1, 1.6), r.range(-0.06, 0.06));
    let close = if r.next() < 0.5 { vdi } else { phd };
    head.then(at + r.range(1.8, 2.3), close, deg(r.range(26.0, 31.0)), r.range(0.9, 1.3), 0.0);
    head
}

/// The A-6 on its way in to a target, seen from the right seat: the search radar's ground map
/// on the direct view indicator, the pod's picture on the sensor scope, and the look going
/// over to the pilot's vertical and horizontal displays.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn intruder(
    mut stage: Stage,
    mut screens: SceneScreens,
    fonts: Res<crate::font::Fonts>,
    time: Res<Time>,
    run: Query<&IntruderRun>,
    mut cabins: Cabins<(Without<SceneCamera>, Without<PodCamera>)>,
    mut pods: pod::Pods,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
    mut flir: ResMut<super::SceneFlir>,
    mut radars: Local<IntruderRadars>,
) {
    use crate::intruder::{IntruderPanel, computer::Computer, scope, vdi};
    if stage.begin(&[]) {
        let target = stage.land();
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let back = stage::forward(heading);
        let start =
            target - enu(back.x as f64 * INTRUDER_OUT, -INTRUDER_AGL, back.y as f64 * INTRUDER_OUT);
        // Straight and level: a bomber on its run in.
        let flight = Weave {
            start,
            heading,
            speed: INTRUDER_SPEED,
            amp: 0.0,
            period: 10.0,
            phase: 0.0,
            climb: 0.0,
        };
        let cabin = spawn_cabin(&mut stage, Cabin::new(Seat::Crew(AircraftKind::A6), None));
        stage.commands.entity(cabin).insert(pod::WantsPod(SENSOR, SENSOR_FOV));
        stage.commands.spawn((ShotEntity, IntruderRun { flight, target }));
        *radars = IntruderRadars { owed: FIRST_PASS, ..default() };
        return;
    }
    let t = stage.director.t;
    let (Ok(r), Ok((cabin, mut wp, mut tf, gt))) = (run.single(), cabins.single_mut()) else {
        return;
    };
    let (mut p, rot, vel) = r.flight.at(t);
    p.y = p.y.max(stage.ground(p) + INTRUDER_AGL * 0.7);
    (wp.0, tf.rotation) = (p, rot);
    let (heading, pitch, roll) = angles(rot);
    let (own, alt) = (flat(p), p.y as f32);
    // The pod under the belly, on the target.
    pod::aim_pod(&mut pods, p + (rot * Vec3::new(0.0, -1.2, -1.0)).as_dvec3(), r.target);
    // The computer: the target's bearing, range and time, the bank that turns onto it.
    let to = flat(r.target) - own;
    let bearing = stage::angle_diff(to.x.atan2(to.y) as f32, heading);
    let range = to.length() as f32;
    let computer = Computer {
        on: true,
        target: Some(flat(r.target)),
        designated: true,
        bearing,
        range,
        time: range / INTRUDER_SPEED,
        steer: bearing,
        bank: (bearing * 2.0).clamp(-0.5, 0.5),
        ..default()
    };
    let panel = IntruderPanel::default();
    let dt = time.delta_secs().min(0.1);
    {
        let ground = stage.radar_ground();
        let reach = panel.search_range.miles() as f64 * 1852.0;
        let found = landmarks(&stage, own, reach);
        // The first pass in the scene's first moments, some milliseconds of it a frame (all at
        // once it held the scene's first frame for a quarter of a second): the tube's picture
        // is there before the eye has settled on it.
        let began = bevy::platform::time::Instant::now();
        while radars.owed > 0.0 && began.elapsed() < FIRST_PASS_BUDGET {
            radars.owed -= FIRST_PASS_STEP;
            radars.search.scan(FIRST_PASS_STEP, own, alt, heading, reach, &ground, &found);
            radars.terrain.scan(own, heading, &ground);
        }
        radars.search.scan(dt, own, alt, heading, reach, &ground, &found);
        radars.terrain.scan(own, heading, &ground);
        radars.terrain.on = true;
    }
    let height = (p.y - stage.ground(p)) as f32;
    radars.stream.advance(Vec2::new(vel.x, -vel.z), height, dt);
    if cabin.fitted.is_none() {
        return;
    }
    let scene = scope::Scene {
        own,
        heading,
        alt,
        climb: 0.0,
        computer: &computer,
        radar: &radars.search,
        scan: &radars.terrain,
        keyed: None,
    };
    if let Some(mut tex) = screens.canvas(Screen::Dvri) {
        scope::draw_dvri(&mut tex.canvas, &fonts, &panel, &scene);
        tex.dirty = true;
    }
    if let Some(mut tex) = screens.canvas(Screen::Phd) {
        scope::draw_phd(&mut tex.canvas, &fonts, &panel, &scene);
        tex.dirty = true;
    }
    if let Some(mut tex) = screens.canvas(Screen::Vdi) {
        let flight = vdi::Flight {
            heading,
            pitch,
            roll,
            drift: 0.0,
            climb: 0.0,
            height,
            alt,
            stream: radars.stream.0,
            blink: (t * 2.0) as i32 % 2 == 0,
        };
        vdi::draw(&mut tex.canvas, &fonts, &panel, &flight, &computer, &radars.terrain);
        tex.dirty = true;
    }
    // The pod sees in the infrared only.
    flir.0 = Some(SENSOR);
    screens.picture(MfdSide::Right, true);
    if let Some(mut tex) = screens.canvas(Screen::Sensor) {
        scope::draw_sensor(&mut tex.canvas, &fonts, &computer);
        tex.transparent = true;
        tex.dirty = true;
    }
    let aim = |s| screen_aim(&screens, cabin, gt, s);
    let (look, deg) =
        match (aim(Screen::Dvri), aim(Screen::Sensor), aim(Screen::Vdi), aim(Screen::Phd)) {
            (Some(dvri), Some(sensor), Some(vdi), Some(phd)) => {
                intruder_head(stage.director.roll, dvri, sensor, vdi, phd).at(t)
            }
            _ => (Vec2::new(0.0, -0.4), 0.6),
        };
    eye_camera(&mut cam, cabin, p, rot, look);
    fov.0 = deg;
}

// ---------------------------------------------------------------------------------------------
// The F-14's radar intercept officer.

/// The F-14's flight, and for the LANTIRN its target.
#[derive(Component)]
struct TomcatRun {
    weave: Weave,
    target: DVec3,
}

/// The AWG-9 of the scene, kept between frames.
#[derive(Default)]
struct RioRadar {
    radar: Awg9,
    warm: bool,
}

/// The radar scene's height (m above the sea) and speed (m/s).
const RIO_ALT: f64 = 7000.0;
const RIO_SPEED: f32 = 250.0;
/// The aircraft taken into single target track, one after the other (the bandits' numbers).
const RIO_LOCKS: [usize; 2] = [1, 3];
/// The radar scene's times (s): the first aircraft hooked and tracked, back to track while
/// scan, the second hooked and tracked.
const RIO_HOOK: [f32; 2] = [2.0, 6.2];
const RIO_TRACK: [f32; 2] = [2.9, 7.0];
const RIO_SCAN_AGAIN: f32 = 5.0;

/// The aircraft before the F-14 `t` seconds in: five bandits closing from 40 to 82 km across
/// the scan and a friendly flight going the same way, the scene's own pattern.
fn bandits(roll: u32, start: DVec3, heading: f32, t: f32) -> Vec<Target> {
    let mut r = Rolls::new(roll, 0xF14);
    let at = |az: f32, range: f32, alt: f32, course: f32, speed: f32| {
        let (s, c) = (heading + az).sin_cos();
        let (vs, vc) = course.sin_cos();
        let d = range as f64;
        DVec3::new(
            start.x + s as f64 * d + (vs * speed * t) as f64,
            -start.z + c as f64 * d + (vc * speed * t) as f64,
            alt as f64,
        )
    };
    let mut out: Vec<Target> = (0..5)
        .map(|i| {
            let az = (-28.0 + 14.0 * i as f32 + r.range(-4.0, 4.0)).to_radians();
            let range = r.range(40_000.0, 82_000.0);
            let course = heading + std::f32::consts::PI + r.range(-0.3, 0.3);
            Target {
                target: ContactRef::Unit(i),
                pos: at(az, range, r.range(4000.0, 9500.0), course, r.range(250.0, 310.0)),
                heading: course,
                friendly: Some(false),
                detect: 130_000.0,
                jam: false,
            }
        })
        .collect();
    out.push(Target {
        target: ContactRef::Unit(5),
        pos: at(0.55, 32_000.0, 8200.0, heading, 240.0),
        heading,
        friendly: Some(true),
        detect: 130_000.0,
        jam: false,
    });
    out
}

/// The F-14's own state for its displays, flying at `p` turned `rot`.
fn tomcat_own(p: DVec3, rot: Quat, speed: f32) -> crate::f14_scopes::Own {
    let (heading, pitch, roll) = angles(rot);
    crate::f14_scopes::Own {
        pos: DVec3::new(p.x, -p.z, p.y),
        heading,
        pitch,
        roll,
        knots: speed * 1.944,
    }
}

/// The F-14 high up, a raid coming at it, from the back seat: the AWG-9 in track while scan,
/// the hand controller's cursor going to a track on the tactical display, the hook, then the
/// single target track on it, twice; the look goes between the two displays as he works.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn rio_radar(
    mut stage: Stage,
    mut screens: SceneScreens,
    fonts: Res<crate::font::Fonts>,
    time: Res<Time>,
    run: Query<&TomcatRun>,
    mut cabins: Cabins<Without<SceneCamera>>,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
    mut panel: ResMut<TomcatPanel>,
    mut state: Local<RioRadar>,
) {
    if stage.begin(&[]) {
        let start = stage.land().with_y(RIO_ALT);
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let weave = Weave {
            start,
            heading,
            speed: RIO_SPEED,
            amp: Weave::amp_for(16.0, 6.0),
            period: 16.0,
            phase: 0.0,
            climb: 0.0,
        };
        spawn_cabin(&mut stage, Cabin::new(Seat::Crew(AircraftKind::F14), None));
        stage.commands.spawn((ShotEntity, TomcatRun { weave, target: start }));
        *state = default();
        return;
    }
    let t = stage.director.t;
    let (Ok(r), Ok((cabin, mut wp, mut tf, gt))) = (run.single(), cabins.single_mut()) else {
        return;
    };
    let (p, rot, _) = r.weave.at(t);
    (wp.0, tf.rotation) = (p, rot);
    let roll = stage.director.roll;
    // Which aircraft he works on, and how far he is with it.
    let k = (t >= RIO_SCAN_AGAIN) as usize;
    let lock = ContactRef::Unit(RIO_LOCKS[k]);
    let (hooked, tracked) = (t >= RIO_HOOK[k], t >= RIO_TRACK[k]);
    let mode = if tracked { Mode::PdStt } else { Mode::TwsAuto };
    let controls = Awg9Controls { mode, range: 50.0 * 1852.0, ..default() };
    // The panel's lights and knobs as he has them (the flight's own panel is set anew when a
    // flight starts).
    let wcs = if tracked { tomcat::WcsMode::PdStt } else { tomcat::WcsMode::TwsAuto };
    let want = TomcatPanel {
        wcs,
        tid_mode: tomcat::TidMode::AircraftStab,
        tid_range: tomcat::TidRange::Nm50,
        ddd_range: tomcat::DddRange::Nm50,
        ..panel.clone()
    };
    if *panel != want {
        *panel = want;
    }
    // The radar: its tracks built up before the scene's first frame.
    let own_at = |s: f32| {
        let (q, rot, _) = r.weave.at(s);
        (DVec3::new(q.x, -q.z, q.y), angles(rot).0)
    };
    let dt = time.delta_secs().min(0.1);
    let state = &mut *state;
    if !state.warm {
        state.warm = true;
        for i in (1..=200).rev() {
            let s = t - i as f32 * 0.05;
            let (own, heading) = own_at(s);
            let targets = bandits(roll, r.weave.start, r.weave.heading, s);
            state.radar.step(0.05, own, heading, &controls, &targets, None, |_, _| true);
        }
    }
    let (own, heading) = own_at(t);
    let targets = bandits(roll, r.weave.start, r.weave.heading, t);
    let locked = tracked.then_some(lock);
    state.radar.step(dt, own, heading, &controls, &targets, locked, |_, _| true);
    let radar = &mut state.radar;
    radar.hook = hooked.then_some(lock);
    radar.hooked =
        radar.hook.and_then(|h| radar.tracks.iter().find(|f| f.target == h).map(|f| f.number));
    if cabin.fitted.is_none() {
        return;
    }
    // The cursor: from where it rested (the last aircraft, the tube's side) to the next one.
    let own_state = tomcat_own(p, rot, RIO_SPEED);
    let stab = tomcat::avionics::tid_stab(&panel);
    let miles = panel.tid_range.miles() as f32;
    let spot = |n: usize| {
        let at = targets[n].pos;
        crate::f14_scopes::tid_spot(stab, &own_state, miles, DVec2::new(at.x, at.y))
    };
    let from = if k == 0 { Vec2::new(-0.35, -0.3) } else { spot(RIO_LOCKS[0]) };
    let (began, took) = if k == 0 { (0.5, RIO_HOOK[0] - 0.8) } else { (RIO_SCAN_AGAIN + 0.2, 0.8) };
    let u = ((t - began) / took).clamp(0.0, 1.0);
    let cursor = from.lerp(spot(RIO_LOCKS[k]), u * u * (3.0 - 2.0 * u));
    let scene = TomcatScene {
        own: own_state,
        cursor: Cursors { tid: cursor, active: Some(Cursor::Tid), ..default() },
        ..default()
    };
    let inputs = tomcat::displays::Inputs {
        fonts: &fonts,
        panel: &panel,
        scene: &scene,
        radar,
        controls: &controls,
        emitters: &[],
        t,
        hud: None,
    };
    if let Some(mut tex) = screens.canvas(Screen::Ddd) {
        tomcat::displays::draw_ddd(&mut tex.canvas, &inputs);
        tex.dirty = true;
    }
    if let Some(mut tex) = screens.canvas(Screen::Tid) {
        tomcat::displays::draw_tid(&mut tex.canvas, &inputs);
        tex.transparent = false;
        tex.dirty = true;
    }
    if let Some(mut tex) = screens.canvas(Screen::Ecmd) {
        tomcat::displays::draw_ecmd(&mut tex.canvas, &inputs);
        tex.dirty = true;
    }
    screens.picture(MfdSide::Right, false);
    // His look: both displays, then the tactical display for the hook and the radar's own for
    // the lock, each time; when and how closely is the scene's own.
    let aim = |s| screen_aim(&screens, cabin, gt, s);
    let (look, deg) = match (aim(Screen::Ddd), aim(Screen::Tid)) {
        (Some(ddd), Some(tid)) => {
            let mut rr = Rolls::new(roll, 0x210);
            let deg = f32::to_radians;
            let both = ddd.lerp(tid, rr.range(0.4, 0.6));
            let mut head = Head::new(both, deg(rr.range(38.0, 44.0)), &mut rr);
            for i in 0..2 {
                let (hook, track) = (RIO_HOOK[i], RIO_TRACK[i]);
                let at = hook - rr.range(0.9, 1.3);
                head.then(at, tid, deg(rr.range(24.0, 30.0)), rr.range(0.6, 0.8), 0.0);
                let at = track + rr.range(-0.2, 0.15);
                head.then(at, ddd, deg(rr.range(22.0, 27.0)), rr.range(0.5, 0.7), 0.0);
                if i == 0 {
                    let at = RIO_SCAN_AGAIN - rr.range(0.7, 0.9);
                    head.then(at, both, deg(rr.range(36.0, 42.0)), rr.range(0.5, 0.65), 0.0);
                }
            }
            head.at(t)
        }
        _ => (Vec2::new(0.0, -0.45), 0.7),
    };
    eye_camera(&mut cam, cabin, p, rot, look);
    fov.0 = deg;
}

/// The LANTIRN's picture (pixels, the pod's picture's shape in flight) and its wide and narrow
/// fields of view (rad).
const LANTIRN: (u32, u32) = (462, 360);
const LANTIRN_FOV: (f32, f32) = (0.10, 0.022);
/// The LANTIRN scene's times (s): the pod goes to its narrow field of view, comes to rest on
/// the vehicle and tracks it, the laser fires.
const LANTIRN_NARROW: f32 = 3.4;
const LANTIRN_ON: f32 = 4.4;
const LANTIRN_TRACK: f32 = 5.0;
const LANTIRN_LASE: f32 = 6.3;

/// The F-14 passing a column of vehicles, from the back seat: he looks about outside, then
/// down to the tactical display's pod picture; the pod's thermal picture wanders over the land
/// to a vehicle, closes in, tracks it and lases.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn rio_lantirn(
    mut stage: Stage,
    mut screens: SceneScreens,
    fonts: Res<crate::font::Fonts>,
    run: Query<&TomcatRun>,
    mut cabins: Cabins<(Without<SceneCamera>, Without<PodCamera>)>,
    mut pods: pod::Pods,
    mut lenses: Query<&mut Projection, With<PodCamera>>,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
    mut panel: ResMut<TomcatPanel>,
    mut flir: ResMut<super::SceneFlir>,
) {
    if stage.begin(&[stage::AAA]) {
        let target = stage.land();
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let (f, side) = (stage::forward(heading), stage::right(heading));
        for (i, name) in ["aaa_120", "aaa_117", "aaa_117", "aaa_110"].into_iter().enumerate() {
            let off = side * (i as f32 * 16.0) + f * (i as f32 * 3.0);
            let at = target + enu(off.x as f64, 0.0, off.y as f64);
            let at = at.with_y(stage.ground(at));
            if let Some(e) =
                stage.model(stage::AAA, name, 0.0, crate::models::ModelState::default())
            {
                stage.commands.entity(e).insert((
                    WorldPos(at),
                    Transform::from_rotation(Quat::from_rotation_y(-heading + 1.3)),
                ));
            }
        }
        // The jet a few kilometres short of them, passing them on its right.
        let off = -f * 6500.0 - side * 1800.0;
        let start = target + enu(off.x as f64, 3200.0, off.y as f64);
        let weave = Weave {
            start,
            heading,
            speed: 210.0,
            amp: Weave::amp_for(15.0, 8.0),
            period: 15.0,
            phase: 0.0,
            climb: 0.0,
        };
        let cabin = spawn_cabin(&mut stage, Cabin::new(Seat::Crew(AircraftKind::F14), None));
        stage.commands.entity(cabin).insert(pod::WantsPod(LANTIRN, LANTIRN_FOV.0));
        stage.commands.spawn((ShotEntity, TomcatRun { weave, target: target + DVec3::Y * 1.5 }));
        return;
    }
    let t = stage.director.t;
    let (Ok(r), Ok((cabin, mut wp, mut tf, gt))) = (run.single(), cabins.single_mut()) else {
        return;
    };
    let (p, rot, _) = r.weave.at(t);
    (wp.0, tf.rotation) = (p, rot);
    let roll = stage.director.roll;
    let mut rr = Rolls::new(roll, 0x1A7);
    // Where the pod looks: from a point some hundred metres off, in a curve that slows as it
    // comes to the vehicle; a small tremble until it tracks.
    let from = rr.range(0.0, std::f32::consts::TAU);
    let far = rr.range(500.0, 800.0);
    let u = (t / LANTIRN_ON).clamp(0.0, 1.0);
    let left = (1.0 - u) * (1.0 - u);
    let a = from + left * rr.range(1.2, 2.2);
    let tremble = if t < LANTIRN_TRACK { (1.0 - u * 0.8) * 2.5 } else { 0.0 };
    let off = Vec2::new(a.sin(), a.cos()) * far * left
        + Vec2::new((t * 5.1).sin(), (t * 4.3).cos()) * tremble;
    let aim = r.target + enu(off.x as f64, 0.0, off.y as f64);
    let aim = if t < LANTIRN_ON { aim.with_y(stage.ground(aim) + 1.0) } else { r.target };
    let lens = p + (rot * Vec3::new(1.0, -1.1, -2.0)).as_dvec3();
    pod::aim_pod(&mut pods, lens, aim);
    // The field of view: wide while it searches, then narrow.
    let narrow = t >= LANTIRN_NARROW;
    let zoom = ((t - LANTIRN_NARROW) / 0.25).clamp(0.0, 1.0);
    let want = LANTIRN_FOV.0 + (LANTIRN_FOV.1 - LANTIRN_FOV.0) * zoom;
    for mut lens in &mut lenses {
        if let Projection::Perspective(l) = &mut *lens
            && (l.fov - want).abs() > 1e-5
        {
            l.fov = want;
        }
    }
    let (tracking, lasing) = (t >= LANTIRN_TRACK, t >= LANTIRN_LASE);
    let want = TomcatPanel {
        tid_mode: tomcat::TidMode::Tv,
        lts_power: tomcat::Power::On,
        lts_lantirn: true,
        narrow,
        laser_armed: lasing,
        lts_oper: true,
        ..panel.clone()
    };
    if *panel != want {
        *panel = want;
    }
    if cabin.fitted.is_none() {
        return;
    }
    // The pod's thermal picture, by day too.
    flir.0 = Some(LANTIRN);
    // The pod's data.
    let own = tomcat_own(p, rot, r.weave.speed);
    let los = rot.inverse() * (aim - lens).as_vec3().normalize_or(Vec3::NEG_Z);
    let theater = stage.director.look.theater;
    let (lon0, lat0) = crate::world::geo_origin(theater);
    let lat = lat0 + -aim.z / 1000.0 / 111.2;
    let lantirn = crate::f14_scopes::Lantirn {
        lat,
        lon: lon0 + aim.x / 1000.0 / (111.2 * lat.to_radians().cos()),
        range_nm: ((aim - lens).length() / 1852.0) as f32,
        az: los.x.atan2(-los.z).to_degrees(),
        el: los.y.atan2(los.x.hypot(los.z)).to_degrees(),
        track: if tracking { "PNT" } else { "AREA" }.to_string(),
        alt_ft: (p.y * 3.280_84) as f32,
        ground_kt: own.knots,
        dive: -own.pitch.to_degrees(),
        heading: own.heading.to_degrees(),
        clock: (stage.director.look.hours * 3600.0) as f32 + t,
        laser_code: 1688,
        lasing,
        white_hot: true,
        flir: true,
        wide: !narrow,
        air: false,
    };
    let scene = TomcatScene { own, lantirn, ..default() };
    let (radar, controls) = (Awg9::default(), Awg9Controls { mode: Mode::Standby, ..default() });
    let inputs = tomcat::displays::Inputs {
        fonts: &fonts,
        panel: &panel,
        scene: &scene,
        radar: &radar,
        controls: &controls,
        emitters: &[],
        t,
        hud: None,
    };
    screens.picture(MfdSide::Right, true);
    if let Some(mut tex) = screens.canvas(Screen::Tid) {
        tomcat::displays::draw_tid(&mut tex.canvas, &inputs);
        tex.transparent = true;
        tex.dirty = true;
    }
    if let Some(mut tex) = screens.canvas(Screen::Ddd) {
        tomcat::displays::draw_ddd(&mut tex.canvas, &inputs);
        tex.dirty = true;
    }
    // His look: out of the canopy to one side, round to the front, then down to the display
    // and close on it.
    let (look, deg) = match screen_aim(&screens, cabin, gt, Screen::Tid) {
        Some(tid) => {
            let deg = f32::to_radians;
            let side = if rr.next() < 0.5 { 1.0 } else { -1.0 };
            let out = Vec2::new(side * rr.range(0.8, 1.25), rr.range(-0.12, 0.06));
            let mut head = Head::new(out, deg(rr.range(50.0, 56.0)), &mut rr);
            let round = Vec2::new(-side * rr.range(0.15, 0.5), rr.range(-0.2, -0.05));
            let at = rr.range(0.5, 0.8);
            head.then(at, round, deg(50.0), rr.range(1.1, 1.4), rr.range(-0.05, 0.08));
            let at = at + rr.range(1.4, 1.7);
            head.then(
                at,
                tid,
                deg(rr.range(30.0, 36.0)),
                rr.range(0.8, 1.1),
                rr.range(-0.04, 0.04),
            );
            let at = LANTIRN_NARROW + rr.range(0.1, 0.5);
            head.then(at, tid, deg(rr.range(21.0, 25.0)), rr.range(0.8, 1.2), 0.0);
            head.at(t)
        }
        None => (Vec2::new(0.0, -0.45), 0.7),
    };
    eye_camera(&mut cam, cabin, p, rot, look);
    fov.0 = deg;
}

// ---------------------------------------------------------------------------------------------
// The Tornado's weapon systems officer.

/// The Tornado's flight and its route (metres east, north).
#[derive(Component)]
struct TornadoRun {
    weave: Weave,
    route: Vec<DVec2>,
}

/// The Tornado's height over the ground (m) and speed (m/s).
const WSO_AGL: f64 = 65.0;
const WSO_SPEED: f32 = 230.0;

/// The height (m above the sea) the terrain following holds at a place: over the ground there
/// and what comes in the next moments on `heading`.
fn following(stage: &Stage, p: DVec3, heading: f32) -> f64 {
    let f = stage::forward(heading);
    [0.0f32, 120.0, 260.0, 420.0]
        .into_iter()
        .map(|d| {
            let ahead = f * d;
            // (What is further off counts for less: the aircraft has time to climb over it.)
            stage.ground(p + enu(ahead.x as f64, 0.0, ahead.y as f64)) - d as f64 * 0.04
        })
        .fold(f64::MIN, f64::max)
        + WSO_AGL
}

/// The Tornado following the terrain at speed, from the back seat: the terrain page on the
/// middle display (the radar's view of the ridges ahead over the route's profile), the other
/// displays' pages round it, the land rushing past the canopy.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn wso(
    mut stage: Stage,
    mut screens: SceneScreens,
    fonts: Res<crate::font::Fonts>,
    time: Res<Time>,
    run: Query<&TornadoRun>,
    mut cabins: Cabins<Without<SceneCamera>>,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
    // The flight path angle and the height, eased.
    mut path: Local<Option<(f32, f64)>>,
) {
    if stage.begin(&[]) {
        let mid = stage.land();
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let f = stage::forward(heading);
        let back = f * WSO_SPEED * Shot::Wso.seconds() * 0.5;
        let start = mid - enu(back.x as f64, 0.0, back.y as f64);
        let weave = Weave {
            start,
            heading,
            speed: WSO_SPEED,
            amp: Weave::amp_for(9.0, 14.0),
            period: 9.0,
            phase: 0.0,
            climb: 0.0,
        };
        // The route: from behind through the land ahead, a turn at each point.
        let mut rr = Rolls::new(stage.director.roll, 0x70);
        let mut at = flat(start) - f.as_dvec2() * 9000.0;
        let mut course = heading;
        let mut route = vec![at];
        for leg in [15_000.0, 9000.0, 11_000.0, 8000.0] {
            at += stage::forward(course).as_dvec2() * leg;
            route.push(at);
            course += rr.range(-0.5, 0.5);
        }
        spawn_cabin(&mut stage, Cabin::new(Seat::Crew(AircraftKind::Tornado), None));
        stage.commands.spawn((ShotEntity, TornadoRun { weave, route }));
        *path = None;
        return;
    }
    let t = stage.director.t;
    let (Ok(r), Ok((cabin, mut wp, mut tf, gt))) = (run.single(), cabins.single_mut()) else {
        return;
    };
    let (mut p, level, _) = r.weave.at(t);
    let (heading, _, bank) = angles(level);
    // Over the ground as the terrain following flies it: the height eased, the nose along
    // the path.
    let want = following(&stage, p, heading);
    let dt = time.delta_secs().clamp(1e-3, 0.1);
    let (mut gamma, mut height) = path.unwrap_or((0.0, want));
    let k = (dt * 2.5).min(1.0) as f64;
    let before = height;
    height += (want - height) * k;
    // (Never into the ground, whatever the easing.)
    height = height.max(stage.ground(p) + WSO_AGL * 0.5);
    let climb = ((height - before) / dt as f64) as f32;
    gamma += ((climb / WSO_SPEED).atan().clamp(-0.3, 0.3) - gamma) * (dt * 4.0).min(1.0);
    *path = Some((gamma, height));
    p.y = height;
    let rot = stage::attitude(heading, gamma + 0.02, -bank);
    (wp.0, tf.rotation) = (p, rot);
    if cabin.fitted.is_none() {
        return;
    }
    // The pages: the terrain's in the middle, the situation, the stores and the engines round
    // it.
    let own = flat(p);
    let ground = |q: DVec2| stage.ground(enu(q.x, 0.0, q.y)).max(0.0) as f32;
    let current = (1..r.route.len())
        .find(|&i| {
            let leg = r.route[i] - r.route[i - 1];
            (own - r.route[i]).dot(leg) < 0.0
        })
        .unwrap_or(r.route.len() - 1);
    let last = r.route.len() - 1;
    let page = crate::tf_page::Scene {
        at: own,
        alt: p.y as f32,
        heading,
        gamma,
        route: &r.route,
        current,
        targets: [Some(last - 1), Some(last)],
        ground: &ground,
        following: true,
    };
    if let Some(mut tex) = screens.canvas(Screen::Third) {
        crate::tf_page::draw_scene(&mut tex.canvas, &page);
        tex.transparent = false;
        tex.dirty = true;
    }
    let flight = super::pages::Flight { heading, speed: WSO_SPEED, kind: AircraftKind::Tornado, t };
    use super::pages::Page;
    for (screen, page) in
        [(Screen::Left, Page::Hsi), (Screen::Right, Page::Stores), (Screen::Fourth, Page::Engines)]
    {
        if let Some(mut tex) = screens.canvas(screen) {
            super::pages::draw(&mut tex.canvas, &fonts, page, &flight);
            tex.transparent = false;
            tex.dirty = true;
        }
    }
    // His look: the middle display and the canopy over it, closing in on the page; a glance
    // at the land going by now and then is the scene's own.
    let (look, deg) = match screen_aim(&screens, cabin, gt, Screen::Third) {
        Some(tf_page) => {
            let mut rr = Rolls::new(stage.director.roll, 0x650);
            let deg = f32::to_radians;
            let up = Vec2::Y * rr.range(0.10, 0.18);
            let mut head = Head::new(tf_page + up, deg(rr.range(52.0, 58.0)), &mut rr);
            let mut at = rr.range(0.8, 1.3);
            if rr.next() < 0.5 {
                let side = if rr.next() < 0.5 { 1.0 } else { -1.0 };
                let out = Vec2::new(side * rr.range(0.5, 0.8), rr.range(0.05, 0.15));
                head.then(at, out, deg(54.0), rr.range(0.7, 0.9), rr.range(-0.03, 0.05));
                at += rr.range(1.2, 1.5);
            }
            head.then(at, tf_page, deg(rr.range(34.0, 40.0)), rr.range(1.0, 1.4), 0.0);
            head.then(at + rr.range(2.2, 2.8), tf_page, deg(rr.range(25.0, 29.0)), 1.6, 0.0);
            head.at(t)
        }
        None => (Vec2::new(0.0, -0.4), 0.8),
    };
    eye_camera(&mut cam, cabin, p, rot, look);
    fov.0 = deg;
}
