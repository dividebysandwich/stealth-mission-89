//! The F-22's cockpit, close on its middle display: the radar's synthetic aperture picture of a
//! group of vehicles painted row by row, then again closer and closer (`Shot::Sar`). The
//! picture is the flight's own (`ground_radar`, `sar_scene`), made from the vehicles standing
//! there.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;

use super::cockpits::{Cabin, spawn_cabin};
use super::comanche::close_on;
use super::director::{Shot, shot_on};
use super::stage::{self, Camera, Rolls, Stage, Weave, enu};
use super::{SceneCamera, SceneFov, ShotEntity, ShotSet};
use crate::aircraft::AircraftKind;
use crate::avionics::{HsdView, SAR_SIDE_PX, SAR_SIDES_M};
use crate::cockpit3d::scene::{SceneScreens, Screen, Seat};
use crate::ground_radar::{Candidate, GroundRadar, RadarTarget};
use crate::world::{WU, WorldPos};

pub(super) fn build(app: &mut App) {
    app.add_systems(
        Update,
        (
            (sar, paint).chain().run_if(shot_on(Shot::Sar)),
            // The world round the patch streams in only while the scene is on.
            (|mut sites: ResMut<crate::world::StreamSites>| sites.sar = None)
                .run_if(not(shot_on(Shot::Sar)))
                .run_if(|sites: Res<crate::world::StreamSites>| sites.sar.is_some()),
        )
            .in_set(ShotSet),
    );
}

/// The scene: the jet's flight, the patch's middle and the vehicles on it (Bevy metres).
#[derive(Component)]
struct Run {
    weave: Weave,
    patch: DVec3,
    vehicles: Vec<DVec3>,
}

/// The radar's picture, kept between frames, with the zoom level it is of and the bearing up
/// it.
#[derive(Component, Default)]
struct Picture {
    radar: GroundRadar,
    level: u8,
    heading: f64,
}

/// When the picture goes to the second and the third zoom level (s): each a little after the
/// one before is painted (`avionics::SAR_SECONDS`).
const CLOSER: [f32; 2] = [1.7, 4.3];
/// The jet's height over the patch (m) and how far short of it and beside it it starts.
const ABOVE: f64 = 4200.0;
const SHORT: f32 = 8500.0;
const BESIDE: f32 = 2200.0;

/// The vehicles: a column on the move, an air defence battery (its radar, launchers round it)
/// and guns standing off, within the closest picture's 400 m; each model's name, its place
/// from the patch's middle (m right, ahead) and the way it faces (rad).
fn vehicles(roll: u32) -> Vec<(&'static str, Vec2, f32)> {
    let mut r = Rolls::new(roll, 0x5A2);
    let mut out = Vec::new();
    // The column, along a line through the patch.
    let line = r.range(0.0, std::f32::consts::PI);
    let along = Vec2::new(line.sin(), line.cos());
    let from = Vec2::new(r.range(-60.0, -20.0), r.range(-110.0, -70.0));
    for (i, name) in
        ["aaa_120", "aaa_120", "aaa_117", "aaa_117", "aaa_120", "aaa_117"].into_iter().enumerate()
    {
        out.push((name, from + along * (i as f32 * r.range(20.0, 27.0)), line));
    }
    // The battery.
    let site = Vec2::new(r.range(40.0, 90.0), r.range(30.0, 90.0));
    out.push(("aaa_112", site, r.range(0.0, 6.0)));
    for i in 0..3 {
        let a = i as f32 * 2.1 + r.range(0.0, 0.6);
        out.push(("aaa_110", site + Vec2::new(a.sin(), a.cos()) * r.range(34.0, 46.0), a));
    }
    out.push(("aaa_111", site + Vec2::new(-18.0, -24.0), r.range(0.0, 6.0)));
    // Guns off to the side.
    for _ in 0..2 {
        let at = Vec2::new(r.range(-150.0, -60.0), r.range(20.0, 140.0));
        out.push(("aaa_115", at, r.range(0.0, 6.0)));
    }
    out
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sar(
    mut stage: Stage,
    mut screens: SceneScreens,
    hud: super::cockpits::HudKit,
    fonts: Res<crate::font::Fonts>,
    run: Query<(&Run, &Picture)>,
    mut cabins: Query<
        (&Cabin, &mut WorldPos, &mut Transform, &GlobalTransform),
        Without<SceneCamera>,
    >,
    mut cam: Camera,
    mut fov: ResMut<SceneFov>,
) {
    if stage.begin(&[stage::AAA]) {
        let patch = stage.land();
        let heading = (stage.director.roll % 628) as f32 * 0.01;
        let (f, side) = (stage::forward(heading), stage::right(heading));
        let mut at = Vec::new();
        for (name, off, facing) in vehicles(stage.director.roll) {
            let off = side * off.x + f * off.y;
            let p = patch + enu(off.x as f64, 0.0, off.y as f64);
            let p = p.with_y(stage.ground(p));
            // (Not into a wood or a house at the patch's edge.)
            if !stage.clear(p, 6.0) {
                continue;
            }
            if let Some(e) =
                stage.model(stage::AAA, name, 0.0, crate::models::ModelState::default())
            {
                stage.commands.entity(e).insert((
                    WorldPos(p),
                    Transform::from_rotation(Quat::from_rotation_y(-heading - facing)),
                ));
                at.push(p);
            }
        }
        let off = -f * SHORT + side * BESIDE;
        let weave = Weave {
            start: patch + enu(off.x as f64, ABOVE, off.y as f64),
            heading,
            speed: 230.0,
            amp: Weave::amp_for(14.0, 10.0),
            period: 14.0,
            phase: 0.0,
            climb: 0.0,
        };
        spawn_cabin(&mut stage, Cabin::new(Seat::Cockpit(AircraftKind::F22), None));
        stage.commands.spawn((ShotEntity, Run { weave, patch, vehicles: at }, Picture::default()));
        return;
    }
    let t = stage.director.t;
    let (Ok((r, picture)), Ok((cabin, mut wp, mut tf, gt))) = (run.single(), cabins.single_mut())
    else {
        return;
    };
    let (p, rot, vel) = r.weave.at(t);
    (wp.0, tf.rotation) = (p, rot);
    let (level, heading) = (picture.level.max(1), picture.heading);
    let centre = DVec2::new(r.patch.x, -r.patch.z);
    if cabin.fitted.is_none() {
        return;
    }
    // The other displays' pages and the HUD; the ground map's page over the middle one.
    let (f, speed) = (rot * Vec3::NEG_Z, vel.length());
    let flight =
        super::pages::Flight { heading: f.x.atan2(-f.z), speed, kind: AircraftKind::F22, t };
    super::cockpits::draw_pages(&mut screens, &fonts, &flight, stage.director.roll);
    let alt = (p.y - stage.ground(p)) as f32;
    hud.draw(&mut screens, AircraftKind::F22, rot, vel, alt, crate::hud::HudMode::Gnd, None, t);
    if let Some(mut tex) = screens.canvas(Screen::Right) {
        let tex = &mut *tex;
        let c = &mut tex.canvas;
        c.reset_clip();
        c.clear(0);
        let view = HsdView {
            own: centre / WU,
            heading,
            origin: Vec2::new(c.w as f32 / 2.0, c.h as f32 / 2.0),
            scale: SAR_SIDE_PX as f64 / (SAR_SIDES_M[level as usize - 1] / WU),
            radius: SAR_SIDE_PX / 2.0,
        };
        crate::avionics::sar_frame(c, view, level, picture.radar.sar_progress(), false);
        super::pages::labels(
            c,
            &["GM", "SAR", "", "", "SWAP"],
            &["SMS", "HSD", "GM", "TGP", "DCLT"],
            "SAR",
        );
        // The picture under the page's symbols.
        let (pw, ph, scale) = (c.pw(), c.ph(), c.scale as f32);
        let mut pic = crate::canvas::Picture { w: pw, h: ph, rgba: vec![0; pw * ph * 4] };
        picture.radar.draw_sar(&view, scale, &mut pic);
        tex.backdrop = Some(std::sync::Arc::new(pic));
        tex.transparent = false;
        tex.dirty = true;
    }
    // Closing in on the display as the picture does on the vehicles.
    let k = (t / Shot::Sar.seconds()).clamp(0.0, 1.0);
    let deg = 27.0 - 8.0 * k * k * (3.0 - 2.0 * k);
    close_on(&mut cam, &mut fov, &screens, cabin, gt, p, rot, Screen::Right, deg);
}

/// The radar's work: the picture's zoom level by the scene's time, its rows painted from what
/// stands on the patch (`sar_scene`), the world there streamed in.
fn paint(
    stage: Stage,
    time: Res<Time>,
    world: crate::sar_scene::SarScene,
    mut run: Query<(&Run, &mut Picture)>,
    mut sites: ResMut<crate::world::StreamSites>,
) {
    let Ok((r, mut picture)) = run.single_mut() else { return };
    let t = stage.director.t;
    let (p, _, _) = r.weave.at(t);
    // The picture: its level by the time, the radar's line of sight up it as it was when the
    // level was switched to.
    let level = 1 + CLOSER.iter().filter(|&&at| t >= at).count() as u8;
    let (own, centre) = (DVec2::new(p.x, -p.z), DVec2::new(r.patch.x, -r.patch.z));
    if picture.level != level {
        let d = centre - own;
        (picture.level, picture.heading) = (level, d.x.atan2(d.y));
    }
    let heading = picture.heading;
    if sites.sar != Some(r.patch) {
        sites.sar = Some(r.patch);
    }
    {
        let ground = stage.radar_ground();
        let targets: Vec<Candidate> = r
            .vehicles
            .iter()
            .enumerate()
            .map(|(k, v)| Candidate {
                east: v.x,
                north: -v.z,
                height: 3.0,
                rcs: 12.0,
                target: RadarTarget::Unit(k),
            })
            .collect();
        let radar = &mut picture.radar;
        radar.on = true;
        let dt = time.delta_secs().min(0.1);
        let sar = Some((level, centre, heading));
        let alt = p.y as f32;
        radar.sar_step(dt, sar, own, alt, &ground, &targets, |patch| {
            Some(world.overhead(patch, &ground))
        });
    }
}
