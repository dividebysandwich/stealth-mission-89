//! Fights seen from the cockpit: the F-35C's, the panoramic display first, then the head
//! turned to an enemy fighter off the nose with the helmet's virtual HUD left where the nose
//! is, and a missile at it (`Shot::Lightning`); the Rafale's, a missile at a fighter ahead while
//! the pilot's head moves from side to side, the middle display's picture (collimated through
//! its lens) staying where the horizon is (`Shot::Rafale`).

use bevy::math::DVec3;
use bevy::prelude::*;

use super::cockpits::{Cabin, spawn_cabin};
use super::director::{Shot, shot_on};
use super::flyers::Flyer;
use super::fx::{self, Aim, Airborne, Missile};
use super::pages::{Flight, Page};
use super::stage::{self, Camera, Head, Stage, Weave, enu};
use super::{SceneCamera, SceneFov, ShotEntity, ShotSet};
use crate::aircraft::AircraftKind;
use crate::cockpit3d::scene::{SceneScreens, Screen, Seat};
use crate::explosions::Blast;
use crate::hud::HudMode;
use crate::rafale::pages::SceneTrack;
use crate::world::WorldPos;

pub(super) fn build(app: &mut App) {
    app.add_systems(
        Update,
        (duel, fit_visor)
            .chain()
            .in_set(ShotSet)
            .run_if(shot_on(Shot::Lightning).or_else(shot_on(Shot::Rafale))),
    );
}

/// The height the fight is at and its speed (m, m/s).
const HEIGHT: f64 = 3200.0;
const SPEED: f32 = 230.0;
/// When the missile goes (s).
const FIRE_AT: f32 = 3.0;
/// The enemy: the F-35's off to the right, the Rafale's ahead (m right, up, ahead).
const OFF_NOSE: DVec3 = DVec3::new(520.0, 90.0, 620.0);
const AHEAD: DVec3 = DVec3::new(60.0, 55.0, 850.0);
/// Where the missiles leave from: the F-35's bay, the Rafale's wingtip (the aircraft's frame, m).
const BAY: Vec3 = Vec3::new(1.0, -1.4, 0.0);
const WINGTIP: Vec3 = Vec3::new(5.3, -0.1, 1.0);
/// The Rafale pilot's head: how far it goes to each side (m), and how long there and back (s).
const LEAN: f32 = 0.10;
const LEAN_PERIOD: f32 = 4.6;

/// The fight: our flight, the enemy, the missile and where it was seen last, the visor, the
/// head's turn from the panel to the enemy (`look`).
#[derive(Component)]
struct Run {
    weave: Weave,
    enemy: Entity,
    missile: Option<Entity>,
    visor: Option<Entity>,
    look: Option<Vec2>,
}

/// The F-35's visor on the scene camera, once there is a run.
fn fit_visor(
    mut commands: Commands,
    mut runs: Query<&mut Run>,
    director: Res<super::director::Director>,
    cams: Query<Entity, With<SceneCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<crate::cockpit3d::hud_glass::HmdMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Ok(mut r), Ok(cam)) = (runs.single_mut(), cams.single()) else { return };
    if r.visor.is_some() || director.shot != Shot::Lightning {
        return;
    }
    let v =
        crate::hmd::spawn_scene_visor(&mut commands, cam, &mut meshes, &mut materials, &mut images);
    commands.entity(v).insert(ShotEntity);
    r.visor = Some(v);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn duel(
    mut stage: Stage,
    mut screens: SceneScreens,
    (hud, fonts, settings): (
        super::cockpits::HudKit,
        Res<crate::font::Fonts>,
        Res<crate::settings::Settings>,
    ),
    mut run: Query<&mut Run>,
    flyers: Query<(Entity, &Flyer)>,
    mut cabins: Query<(&Cabin, &mut WorldPos, &mut Transform), Without<SceneCamera>>,
    things: Query<&WorldPos, (Without<Cabin>, Without<SceneCamera>)>,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
    time: Res<Time>,
) {
    let f35 = stage.director.shot == Shot::Lightning;
    let kind = if f35 { AircraftKind::F35C } else { AircraftKind::Rafale };
    if stage.begin(&[stage::AIRCRAFT]) {
        let start = stage.land() + DVec3::Y * HEIGHT;
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let weave = Weave {
            start,
            heading,
            speed: SPEED,
            amp: Weave::amp_for(13.0, 16.0),
            period: 13.0,
            phase: 0.0,
            climb: 0.0,
        };
        let o = if f35 { OFF_NOSE } else { AHEAD };
        let off = stage::right(heading) * o.x as f32 + stage::forward(heading) * o.z as f32;
        let enemy = Weave {
            start: start + enu(off.x as f64, o.y, off.y as f64),
            amp: Weave::amp_for(8.0, 40.0),
            period: 8.0,
            phase: 1.0,
            ..weave
        };
        // A Flanker.
        let Some(m) = stage.model(stage::AIRCRAFT, "aircraft_022", 0.0, stage::flying()) else {
            return;
        };
        let (_, _, v) = enemy.at(0.0);
        stage.commands.entity(m).insert((Flyer::other(enemy, None), Airborne(v)));
        spawn_cabin(&mut stage, Cabin::new(Seat::Cockpit(kind), None));
        stage
            .commands
            .spawn((ShotEntity, Run { weave, enemy: m, missile: None, visor: None, look: None }));
        return;
    }
    let t = stage.director.t;
    let (Ok(mut r), Ok((cabin, mut wp, mut tf))) = (run.single_mut(), cabins.single_mut()) else {
        return;
    };
    let (p, rot, vel) = r.weave.at(t);
    (wp.0, tf.rotation) = (p, rot);
    // The enemy flies its weave (gone once the missile breaks it up).
    let mut enemy = None;
    for (e, f) in &flyers {
        let (mp, mr, _) = f.weave.at(t);
        stage.commands.entity(e).try_insert((WorldPos(mp), Transform::from_rotation(mr)));
        enemy = Some((mp, mr));
    }
    if t >= FIRE_AT && r.missile.is_none() {
        let m = Missile {
            vel,
            accel: 320.0,
            top: 950.0,
            turn: 3.5,
            straight: 0.25,
            aim: Aim::Thing(r.enemy),
            blast: Blast::Kill,
            age: 0.0,
        };
        // (The AMRAAM out of the bay; the MICA off the wingtip rail.)
        let (name, from) = if f35 { ("aircraft_051", BAY) } else { ("aircraft_050", WINGTIP) };
        let at = p + (rot * from).as_dvec3();
        r.missile = fx::launch(&mut stage, name, at, vel, m).or(Some(Entity::PLACEHOLDER));
    }
    let eye = p + (rot * cabin.eye).as_dvec3();
    let to_enemy = enemy.map(|(m, _)| (m - eye).as_vec3().normalize_or(Vec3::NEG_Z));
    // Where things are for the displays: km right and ahead of the aircraft.
    let f = rot * Vec3::NEG_Z;
    let heading = f.x.atan2(-f.z);
    let plan = |at: DVec3| {
        let d = (at - p).as_vec3() / 1000.0;
        let d = Vec2::new(d.x, -d.z);
        Vec2::new(d.dot(stage::right(heading)), d.dot(stage::forward(heading)))
    };
    let missile = r.missile.and_then(|m| things.get(m).ok()).map(|m| plan(m.0));
    let hostile = enemy.map(|(m, mr)| {
        let hf = mr * Vec3::NEG_Z;
        (plan(m), stage::angle_diff(hf.x.atan2(-hf.z), heading))
    });
    let knots = vel.length() * 1.944;
    let alt = HEIGHT as f32;
    let left = if t < FIRE_AT { 4 } else { 3 };
    let weapon = Some((left, if f35 { "AIM-120" } else { "MICA" }));
    let flight = Flight { heading, speed: vel.length(), kind, t };
    if !f35 {
        // The head from side to side, always looking the same way: the panel moves past the
        // eye, the collimated picture stays with the world outside.
        let lean = (t * std::f32::consts::TAU / LEAN_PERIOD).sin() * LEAN;
        let at = eye + (rot * Vec3::new(lean, lean.abs() * -0.05, 0.0)).as_dvec3();
        if let Ok((mut wp, mut tf)) = cam.single_mut() {
            wp.0 = at;
            tf.rotation = rot * Quat::from_rotation_x(-0.27);
        }
        fov.0 = 46f32.to_radians();
        if cabin.fitted.is_none() {
            return;
        }
        hud.draw(&mut screens, kind, rot, vel, alt, HudMode::Air, weapon, t);
        for (side, page, format) in [
            (Screen::Left, Page::Engines, crate::avionics::Format::Eng),
            (Screen::Right, Page::Radar, crate::avionics::Format::Fcr),
        ] {
            let Some(mut tex) = screens.canvas(side) else { continue };
            super::pages::draw(&mut tex.canvas, &fonts, page, &flight);
            crate::rafale::pages::chrome(&mut tex.canvas, format, false);
            tex.transparent = false;
            tex.dirty = true;
        }
        if let Some(mut tex) = screens.canvas(Screen::Third) {
            // The fight's own fighter (its range drawn out, to stand clear of the aircraft's
            // mark), its wingman further off, ours on the left.
            let mut tracks = vec![
                SceneTrack { at: Vec2::new(-7.0, 27.0 - t * 0.25), heading: 2.9, friendly: false },
                SceneTrack { at: Vec2::new(-9.0, -4.0), heading: 0.1, friendly: true },
            ];
            let spread = 14.0;
            if let Some((at, h)) = hostile {
                tracks.push(SceneTrack { at: at * spread, heading: h, friendly: false });
            }
            let missile = missile.map(|m| m * spread);
            crate::rafale::pages::tac_scene(
                &mut tex.canvas,
                heading as f64,
                knots,
                &tracks,
                (Vec2::new(17.0, 22.0), 12.0),
                missile,
                (-0.35, 31.0),
            );
            tex.transparent = false;
            tex.dirty = true;
        }
        return;
    }
    // The panel first, then the head follows the enemy.
    let mut head = Head::new(
        Vec2::new(0.0, -0.36),
        58f32.to_radians(),
        &mut stage::Rolls::new(stage.director.roll, 0x35),
    );
    let to = to_enemy.map(|d| {
        let d = rot.inverse() * d;
        Vec2::new((-d.x).atan2(-d.z).clamp(-1.6, 1.6), d.y.atan2(d.xz().length()))
    });
    let dt = time.delta_secs().min(0.1);
    let aim = match (r.look, to) {
        (Some(l), Some(w)) => l + (w - l) * (dt * 4.0).min(1.0),
        (None, Some(w)) => w,
        (l, None) => l.unwrap_or(Vec2::ZERO),
    };
    r.look = Some(aim);
    head.then(1.5, aim, 50f32.to_radians(), 1.0, 0.0);
    let (look, view) = head.at(t);
    super::cockpits::eye_camera(&mut cam, cabin, p, rot, look);
    *fov = SceneFov(view, true);
    if cabin.fitted.is_some()
        && let Some(mut tex) = screens.canvas(Screen::Pcd)
    {
        let state = crate::f35::pcd::PcdState {
            joined: [true, false],
            windowed: [false; 4],
            ..Default::default()
        };
        let bar = (heading, knots, left, t as u32 + 754);
        crate::f35::pcd::draw_scene(&mut tex.canvas, &state, bar, |pos, c| {
            let page = match pos {
                0 | 1 => Page::Radar,
                2 => Page::Signature,
                _ => Page::Stores,
            };
            super::pages::draw(c, &fonts, page, &flight);
        });
        tex.transparent = false;
        tex.dirty = true;
    }
    let alive = things.contains(r.enemy);
    let Some(mut tex) = r.visor.and_then(|v| screens.canvas_of(v)) else { return };
    let head = rot * Quat::from_euler(EulerRot::YXZ, look.x, look.y, 0.0);
    let locked = to_enemy.filter(|_| alive);
    let nose_in_view = (head * Vec3::NEG_Z).dot(f) > 0.978;
    tex.canvas.clear(0);
    crate::hmd::draw_scene(
        &mut tex.canvas,
        head,
        rot,
        locked.map(|d| rot.inverse() * d),
        None,
        Some(format!("AIM-120 {left}{}", if t < FIRE_AT { "  SHOOT" } else { "" })),
        knots,
        alt * 3.281,
        (time.elapsed_secs() * 3.0) as i32 % 2 == 0,
        !nose_in_view,
    );
    let frame = super::cockpits::hud_frame(&settings, kind, rot, vel, alt, HudMode::Air, weapon, t);
    crate::hmd::draw_nose_hud(&mut tex.canvas, frame, head.inverse() * rot);
    tex.dirty = true;
}
