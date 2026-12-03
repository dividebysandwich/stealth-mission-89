//! Right-MFD tracking camera: a second 3D camera at the aircraft looking at the locked target,
//! or along the camera direction keys (`/ , . m`) with the photo lens depression, rendered into
//! a small texture with the focal length 256 times the zoom over the 77x60 MFD rectangle.
//! The cockpit shows the texture behind the right MFD screen (the page's text is drawn over it);
//! it is rendered at the screen's resolution (2x the MFD's pixels for the classic panel, 6x for the
//! modern one's 231x180 display).

use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::ImageSampler;
use bevy::prelude::*;

use crate::camera::{View, ViewState};
use crate::combat::{Combat, CombatSystems, map_wu, remote_motion, unit_position};
use crate::flight::{Aircraft, Player, bam};
use crate::mfd::{CamDir, MfdState, TrackCam};
use crate::settings::{AppState, SetupSet};
use crate::world::{WorldPos, bevy_to_wu, wu_to_bevy};

pub struct TrackCamPlugin;

impl Plugin for TrackCamPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, flir_background.run_if(in_state(AppState::Flight)))
            .add_systems(OnEnter(AppState::Flight), spawn_camera.in_set(SetupSet::Spawn))
            .add_systems(OnExit(AppState::Flight), despawn_camera)
            .add_systems(
                Update,
                update_camera.after(CombatSystems).run_if(in_state(AppState::Flight)),
            );
    }
}

/// Render scale over the classic MFD pixels (77x60).
fn scale(settings: &crate::settings::Settings) -> u32 {
    if settings.hires_displays() { 6 } else { 2 }
}
/// Photo lens depression below the nose (0x6EF BAM).
const LENS_DEPRESSION: f32 = 0x6EF as f32;

#[derive(Component)]
pub struct TrackCamera;

/// The texture the tracking camera renders into.
#[derive(Resource, Clone)]
pub struct TrackCamImage(pub Handle<Image>);

/// The texture it renders into at a drone command center (`WIDE`).
#[derive(Resource, Clone)]
pub struct TrackCamWide(pub Handle<Image>);

/// Projection shared by the rendered image and the analytic nose/window mask. This avoids
/// rendering the model's opaque decorative sensor windows in front of their own cameras.
#[derive(Debug, Clone)]
pub struct IradsView {
    pub sensor: crate::irads::Sensor,
    pub body_from_camera: Quat,
    pub tan_half: Vec2,
}

impl IradsView {
    pub fn visible(&self, uv: Vec2) -> bool {
        let ray = self.body_from_camera
            * Vec3::new(
                (uv.x * 2.0 - 1.0) * self.tan_half.x,
                (1.0 - uv.y * 2.0) * self.tan_half.y,
                -1.0,
            );
        self.sensor.visible(ray.to_array())
    }
}

fn create_image(images: &mut Assets<Image>, scale: u32) -> Handle<Image> {
    let mut image = crate::camera::offscreen_target(77 * scale, 60 * scale);
    image.sampler = ImageSampler::nearest();
    images.add(image)
}

/// The drone command center's wide picture (`station::drone`): its size in pixels at f = 256,
/// square pixels.
pub const WIDE: (f32, f32) = (180.0, 76.0);

/// The wide picture's projection for zoom step z: f = 256 times its magnification in pixels.
fn wide_projection(z: u8) -> PerspectiveProjection {
    let f = 256.0 * crate::mfd::cam_magnification(z);
    let (half_w, half_h) = (WIDE.0 / 2.0 / f, WIDE.1 / 2.0 / f);
    PerspectiveProjection {
        fov: 2.0 * half_h.atan(),
        aspect_ratio: half_w / half_h,
        near: 20.0,
        far: 600_000.0,
        ..default()
    }
}

/// Projection for zoom step z: f = 256 times its magnification in pixels, vertical 0.75 f,
/// 77x60 viewport.
fn projection(z: u8) -> PerspectiveProjection {
    let f = 256.0 * crate::mfd::cam_magnification(z);
    let half_h = 30.0 / (0.75 * f);
    let half_w = 38.5 / f;
    PerspectiveProjection {
        fov: 2.0 * half_h.atan(),
        aspect_ratio: half_w / half_h,
        near: 20.0,
        far: 600_000.0,
        ..default()
    }
}

/// Square render-target pixels; shared by the F-117 picture and its aperture mask.
fn irads_projection(z: u8) -> PerspectiveProjection {
    PerspectiveProjection { aspect_ratio: 77.0 / 60.0, ..projection(z) }
}

/// Shared by rendering and cursor slewing: both use the same picture's right/up axes.
/// The ventral picture keeps the aircraft's nose at the top through an overflight.
pub(crate) fn irads_rotation(sensor: crate::irads::Sensor, aircraft: Quat, dir: Vec3) -> Quat {
    let up = (sensor == crate::irads::Sensor::Dlir).then_some(aircraft * Vec3::NEG_Z);
    camera_rotation(dir, up)
}

fn spawn_camera(
    mut commands: Commands,
    image: Option<Res<TrackCamImage>>,
    wide: Option<Res<TrackCamWide>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Option<Res<crate::palette::Palette>>,
    settings: Res<crate::settings::Settings>,
) {
    let scale = scale(&settings);
    let image =
        match image.filter(|i| images.get(&i.0).is_some_and(|img| img.width() == 77 * scale)) {
            Some(i) => i.0.clone(),
            None => {
                let h = create_image(&mut images, scale);
                commands.insert_resource(TrackCamImage(h.clone()));
                h
            }
        };
    let (ww, wh) = (WIDE.0 as u32 * scale, WIDE.1 as u32 * scale);
    if wide.is_none_or(|i| images.get(&i.0).is_none_or(|img| img.width() != ww)) {
        let mut img = crate::camera::offscreen_target(ww, wh);
        img.sampler = ImageSampler::nearest();
        commands.insert_resource(TrackCamWide(images.add(img)));
    }
    let cam = commands
        .spawn((
            TrackCamera,
            crate::camera::OffscreenCamera,
            Camera3d::default(),
            Camera {
                order: -1,
                is_active: false,
                clear_color: ClearColorConfig::Custom(Color::BLACK),
                ..default()
            },
            RenderTarget::Image(image.into()),
            Projection::Perspective(projection(0)),
            Tonemapping::None,
            Msaa::Off,
            WorldPos::default(),
            Transform::default(),
        ))
        .id();
    if let Some(palette) = palette {
        let sphere = crate::camera::spawn_background(
            &mut commands,
            cam,
            &mut meshes,
            &palette,
            crate::camera::TRACKCAM_BACKGROUND_LAYER,
        );
        commands.entity(sphere).insert(TrackCamBackground);
        commands.entity(cam).insert(bevy::camera::visibility::RenderLayers::from_layers(&[
            0,
            crate::camera::TRACKCAM_BACKGROUND_LAYER,
            crate::camera::TRACKCAM_LOD_LAYER,
        ]));
    }
}

fn despawn_camera(mut commands: Commands, q: Query<Entity, With<TrackCamera>>) {
    for e in &q {
        commands.entity(e).try_despawn();
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
/// A console camera looking ahead streams the ground this far ahead of it in detail (m).
const CONSOLE_AHEAD: f64 = 1200.0;

pub(crate) fn update_camera(
    combat: Option<Res<Combat>>,
    mfd: Res<MfdState>,
    view: Res<ViewState>,
    settings: Res<crate::settings::Settings>,
    mut info: ResMut<TrackCam>,
    papi: Res<crate::scenery::PapiSites>,
    mut sites: ResMut<crate::world::StreamSites>,
    player: Query<(&Aircraft, &WorldPos), (With<Player>, Without<TrackCamera>)>,
    mut cam: Query<
        (&mut Camera, &mut Projection, &mut WorldPos, &mut Transform, &mut RenderTarget),
        With<TrackCamera>,
    >,
    console: Option<Res<crate::station::ConsoleEo>>,
    (image, wide_image): (Option<Res<TrackCamImage>>, Option<Res<TrackCamWide>>),
    theater: Option<Res<crate::world::Theater>>,
    external: Res<crate::cockpit3d::physical::ExternalScreens>,
) {
    let Ok((mut camera, mut proj, mut pos, mut tf, mut target)) = cam.single_mut() else {
        return;
    };
    // The drone command center's wide picture into its own image, else the MFD's.
    let wide = console.as_deref().is_some_and(|c| c.wide);
    if let (Some(normal), Some(wide_image)) = (image, wide_image) {
        let want = if wide { &wide_image.0 } else { &normal.0 };
        if !matches!(&*target, RenderTarget::Image(t) if t.handle == *want) {
            *target = RenderTarget::Image(want.clone().into());
        }
    }
    // An air defence console's camera on its mast (`station`).
    if let Some(eo) = console {
        let want = view.view == View::Cockpit && !eo.idle;
        if camera.is_active != want {
            camera.is_active = want;
        }
        info.live = false;
        aim(&mut tf, &mut pos, &mut proj, eo.dir, eo.up, eo.eye, eo.zoom, eo.wide);
        // The ground it looks at is streamed in in detail; looking ahead (a drone's forward
        // camera), the ground ahead of it.
        let flat = Vec3::new(eo.dir.x, 0.0, eo.dir.z).normalize_or_zero().as_dvec3();
        let site = eo.target.or_else(|| (!eo.idle).then(|| eo.eye + flat * CONSOLE_AHEAD));
        return stream_footprint(&mut sites, site, pos.0, tf.rotation, &proj);
    }
    let ac = player.single().ok();
    // (In every view while an MFD panel's own screen shows the picture, `mfd_windows`.)
    let seen = view.view == View::Cockpit || external.wants_pod(&mfd);
    let want = mfd.camera_shown() && seen && combat.is_some() && ac.is_some();
    if camera.is_active != want {
        camera.is_active = want;
    }
    info.live = want;
    if info.focus.is_some() {
        info.focus = None;
    }
    // The ground looked at is streamed in like around the aircraft, so far-away targets show up.
    let mut look = None;
    // Nothing looked at: nothing streamed for the camera.
    let unsite = |sites: &mut crate::world::StreamSites| {
        if !sites.pod.is_empty() {
            sites.pod.clear();
        }
    };
    let (Some(combat), Some((a, apos))) = (combat, ac) else { return unsite(&mut sites) };
    if !want {
        return unsite(&mut sites);
    }
    // A SLAM-ER's seeker: the camera rides the missile, looking along its nose, wings level.
    if let Some(r) = mfd.av.slam.picture().filter(|_| mfd.slam_picture())
        && let Some((at, rot)) = crate::sim_render::projectile_pose(&combat, r.slot)
    {
        let dir = (rot * Vec3::NEG_Z).normalize_or_zero();
        let zoom = mfd.cam_zoom.unwrap_or(SLAM_ZOOM);
        *info = TrackCam {
            live: true,
            name: ["SLAM-ER".into(), String::new()],
            range_km: r.range_m.map(|m| m / 1000.0),
            bearing: None,
            zoom: zoom + 1,
            ..default()
        };
        aim(&mut tf, &mut pos, &mut proj, dir, None, at, zoom, false);
        // The ground ahead of it streamed in in detail.
        let ahead = at + dir.as_dvec3() * r.range_m.map_or(CONSOLE_AHEAD, |m| m as f64);
        return stream_footprint(&mut sites, Some(ahead), pos.0, tf.rotation, &proj);
    }
    // The F-14's TCS: the camera under the nose, along the radar's track.
    if let Some((at, dir, zoom)) = mfd.tcs {
        let eye = apos.0 + (a.orientation * at).as_dvec3();
        *info = TrackCam { live: true, zoom: zoom + 1, ..default() };
        aim(&mut tf, &mut pos, &mut proj, dir, None, eye, zoom, false);
        return unsite(&mut sites);
    }
    // Both F-117 apertures use the constrained optical direction, including while ILS is
    // selected. No target/steerpoint shortcut may turn this camera through the airframe.
    if let Some(sensor) = mfd.av.tgp.sensor {
        let eye = apos.0 + (a.orientation * mfd.av.pod_origin()).as_dvec3();
        let tgp = &mfd.av.tgp;
        let dir = tgp.los.unwrap_or(a.orientation * Vec3::from_array(sensor.boresight()));
        let range = tgp.los_ground.map(|p| (p - eye).length() as f32);
        let zoom = mfd.cam_zoom.unwrap_or_else(|| {
            range.map_or(crate::mfd::CAM_ZOOM_DEFAULT, |r| {
                crate::combat::camera_zoom((r / (32.0 * crate::world::WU as f32)) as i32)
            })
        });
        tf.rotation = irads_rotation(sensor, a.orientation, dir);
        if pos.0 != eye {
            pos.0 = eye;
        }
        // Match the render target's pixel aspect (also set by Bevy when it updates the
        // camera projection). The analytic mask must use the exact same frustum.
        let p = irads_projection(zoom);
        *proj = Projection::Perspective(p.clone());
        let half_h = (p.fov / 2.0).tan();
        *info = TrackCam {
            live: true,
            irads: Some(IradsView {
                sensor,
                body_from_camera: a.orientation.inverse() * tf.rotation,
                tan_half: Vec2::new(half_h * p.aspect_ratio, half_h),
            }),
            name: [sensor.label().into(), String::new()],
            range_km: range.map(|r| r / 1000.0),
            zoom: zoom + 1,
            focus: tgp.los_ground.map(wu_point),
            ..default()
        };
        return stream_footprint(&mut sites, tgp.los_ground, pos.0, tf.rotation, &proj);
    }
    // The camera looks from the mast-mounted sight above the rotor where there is one.
    let eye = apos.0 + (a.orientation * settings.aircraft.spec().pod_origin()).as_dvec3();
    if mfd.ils {
        // ILS: the runway ahead with its PAPI, zoomed just enough to read the lights.
        let (h, _, _) = a.euler();
        match ils_view(&papi.0, eye, h) {
            Some(v) => {
                tf.rotation = Transform::IDENTITY.looking_to(v.dir, Vec3::Y).rotation;
                if pos.0 != eye {
                    pos.0 = eye;
                }
                if let Projection::Perspective(p) = proj.as_mut() {
                    *p = view_projection(v.tan_half_w);
                }
                let magnification = BASE_TAN_HALF_W / v.tan_half_w;
                *info = TrackCam {
                    live: true,
                    name: ["ILS".into(), format!("RWY {:02}", v.runway)],
                    range_km: Some(v.range_m / 1000.0),
                    bearing: None,
                    zoom: crate::mfd::cam_zoom_for(magnification) + 1,
                    focus: Some(wu_point(eye + v.dir.as_dvec3() * v.range_m as f64)),
                    ..default()
                };
                return unsite(&mut sites);
            }
            None => info.name = ["ILS".into(), "NO APPROACH".into()],
        }
    }
    // Modern avionics: the targeting pod in area or point track.
    if mfd.modern
        && let Some(dir) = crate::avionics::pod_direction(&mfd.av.tgp, a.orientation, eye)
    {
        let range_m = mfd.av.tgp.los_ground.map(|g| (g - eye).length() as f32);
        // AUTO: by the range to a point track or the lock the pod follows (combat set its
        // zoom), else 4X.
        let targeted = match mfd.av.tgp.mode {
            crate::avionics::TgpMode::Point(_) => true,
            crate::avionics::TgpMode::Slaved => info.zoom > 0,
            _ => false,
        };
        let zoom = mfd.cam_zoom.unwrap_or_else(|| match range_m.filter(|_| targeted) {
            Some(r) => crate::combat::camera_zoom((r / (32.0 * crate::world::WU as f32)) as i32),
            None => crate::mfd::CAM_ZOOM_DEFAULT,
        });
        *info = TrackCam {
            live: true,
            name: [
                match mfd.av.tgp.mode {
                    crate::avionics::TgpMode::Point(_) => "POINT",
                    crate::avionics::TgpMode::Snowplow => "SNOWPLOW",
                    _ => "AREA",
                }
                .into(),
                String::new(),
            ],
            range_km: range_m.map(|r| r / 1000.0),
            bearing: None,
            zoom: zoom + 1,
            ..default()
        };
        aim(&mut tf, &mut pos, &mut proj, dir, None, eye, zoom, false);
        return stream_footprint(&mut sites, mfd.av.tgp.los_ground, pos.0, tf.rotation, &proj);
    }
    let sim = &combat.sim;
    let t = sim.targeting();
    let target = if let Some(o) = t.ground.and_then(|g| sim.objects().get(g)) {
        let (e, n) = map_wu(o.x, o.y);
        // On the ground where it is drawn: the rolling hills there.
        let p = wu_to_bevy(e + 16.0, n - 16.0, 0.0);
        look = Some(theater.as_ref().map_or(p, |t| crate::sim_render::on_ground(&t.hills, p)));
        look
    } else if let Some((i, u)) = t.air.and_then(|i| sim.flights().get(i).map(|u| (i, *u))) {
        let (e, n, z) = unit_position(combat.prev_flights.get(i), &u, combat.alpha);
        Some(wu_to_bevy(e, n, z))
    } else if let Some(((e, n, z), _, _)) = t.pilot.and_then(|k| remote_motion(&combat, k)) {
        Some(wu_to_bevy(e, n, z))
    } else {
        None
    };
    let dir = match target {
        Some(p) if (p - eye).length() > 1.0 => (p - eye).as_vec3().normalize(),
        // The gunship's slaved pod: along its sight.
        _ if let Some(d) = mfd.av.tgp.los.filter(|_| settings.aircraft.spec().slaved_pod()) => d,
        _ => {
            let (h, _, _) = a.euler();
            let d = match mfd.cam_dir {
                CamDir::Ahead => 0.0,
                CamDir::Right => 0.25,
                CamDir::Rear => 0.5,
                CamDir::Left => 0.75,
            } * std::f32::consts::TAU;
            let p = -bam(LENS_DEPRESSION);
            let yaw = h + d;
            Vec3::new(yaw.sin() * p.cos(), p.sin(), -yaw.cos() * p.cos())
        }
    };
    // A manual zoom; AUTO with nothing locked: 4X.
    if let Some(z) = mfd.cam_zoom {
        info.zoom = z + 1;
    } else if target.is_none() {
        info.zoom = crate::mfd::CAM_ZOOM_DEFAULT + 1;
    }
    // Only a target (or the runway on approach) is what the picture shows; bare terrain is not.
    info.focus = target.map(wu_point);
    aim(&mut tf, &mut pos, &mut proj, dir, None, eye, info.zoom.saturating_sub(1), false);
    stream_footprint(&mut sites, look, pos.0, tf.rotation, &proj);
}

/// Spacing of the stream sites over the picture's ground (metres): a site streams the
/// ground within `scenery::SITE_RADIUS` of it, so sites at the centres of cells this size cover
/// the cells whole.
const FOOTPRINT_CELL: f64 = 2000.0;
/// At most this many sites over the picture (the nearest to the point looked at).
const FOOTPRINT_SITES: usize = 32;
/// Rays cast across and down the picture to find the ground it shows.
const FOOTPRINT_RAYS: (i32, i32) = (5, 48);

/// Streams the ground the camera at `eye` (turned by `rot`, with `proj`) shows round the
/// point it looks at (`aim`; None: nothing). At a shallow angle the zoomed picture spans many
/// kilometres of ground along its line of sight, so not just the point but the ground the
/// whole picture covers is streamed: at the centres of the `FOOTPRINT_CELL` cells it shows.
fn stream_footprint(
    sites: &mut crate::world::StreamSites,
    aim: Option<bevy::math::DVec3>,
    eye: bevy::math::DVec3,
    rot: Quat,
    proj: &Projection,
) {
    use bevy::math::{DVec2, DVec3};
    let want = match (aim, proj) {
        (Some(aim), Projection::Perspective(p)) => {
            let tan_h = (p.fov * 0.5).tan() as f64;
            let tan_w = tan_h * p.aspect_ratio as f64;
            let (fwd, right, up) = (
                (rot * Vec3::NEG_Z).as_dvec3(),
                (rot * Vec3::X).as_dvec3(),
                (rot * Vec3::Y).as_dvec3(),
            );
            // The ground as the plane through the point looked at; not much past it.
            let range = (aim - eye).length();
            let max = range * 1.5 + FOOTPRINT_CELL;
            let cell = |p: DVec3| (DVec2::new(p.x, p.z) / FOOTPRINT_CELL).floor();
            let mut cells = vec![cell(aim)];
            let (nx, ny) = FOOTPRINT_RAYS;
            for j in 0..ny {
                let v = (j as f64 / (ny - 1) as f64) * 2.0 - 1.0;
                for i in 0..nx {
                    let u = (i as f64 / (nx - 1) as f64) * 2.0 - 1.0;
                    let d = fwd + right * (u * tan_w) + up * (v * tan_h);
                    if d.y > -1e-6 {
                        continue;
                    }
                    let t = (aim.y - eye.y) / d.y;
                    let hit = eye + d * t;
                    if t > 0.0 && (hit - eye).length() <= max {
                        let c = cell(hit);
                        if !cells.contains(&c) {
                            cells.push(c);
                        }
                    }
                }
            }
            let centre = |c: DVec2| {
                let m = (c + 0.5) * FOOTPRINT_CELL;
                DVec3::new(m.x, aim.y, m.y)
            };
            // The point itself first, then the cells nearest to it (its own among them).
            let mut sites: Vec<DVec3> = cells.iter().map(|&c| centre(c)).collect();
            sites.sort_by(|a, b| a.distance(aim).total_cmp(&b.distance(aim)));
            sites.truncate(FOOTPRINT_SITES - 1);
            sites.insert(0, aim);
            sites
        }
        (Some(aim), _) => vec![aim],
        (None, _) => Vec::new(),
    };
    if sites.pod != want {
        sites.pod = want;
    }
}

/// A point in Bevy metres as world units east and north.
fn wu_point(p: bevy::math::DVec3) -> (f64, f64) {
    let (east, north, _) = bevy_to_wu(p);
    (east, north)
}

/// Points the camera from `eye` along `dir` (rolled to put `up` at the top) with zoom step `z`.
#[allow(clippy::too_many_arguments)]
fn aim(
    tf: &mut Transform,
    pos: &mut WorldPos,
    proj: &mut Projection,
    dir: Vec3,
    up: Option<Vec3>,
    eye: bevy::math::DVec3,
    z: u8,
    wide: bool,
) {
    tf.rotation = camera_rotation(dir, up);
    if pos.0 != eye {
        pos.0 = eye;
    }
    let want_proj = if wide { wide_projection(z) } else { projection(z) };
    if let Projection::Perspective(p) = proj
        && (p.fov - want_proj.fov).abs() > 1e-6
    {
        *p = want_proj;
    }
}

fn camera_rotation(dir: Vec3, up: Option<Vec3>) -> Quat {
    let up = up.unwrap_or(if dir.y.abs() > 0.99 { Vec3::NEG_Z } else { Vec3::Y });
    Transform::IDENTITY.looking_to(dir, up).rotation
}

/// The SLAM-ER seeker's zoom step (2X) unless the pilot picks another.
const SLAM_ZOOM: u8 = 1;

/// Half width (tangent) of the unzoomed camera: 38.5 pixels at f = 256.
const BASE_TAN_HALF_W: f32 = 38.5 / 256.0;
/// Widest ILS view (about 30 degrees each side).
const MAX_TAN_HALF_W: f32 = 0.58;

/// Projection with a given half-width tangent, keeping the MFD's 77x60 picture shape.
fn view_projection(tan_half_w: f32) -> PerspectiveProjection {
    let tan_half_h = tan_half_w * (30.0 / 0.75) / 38.5;
    PerspectiveProjection {
        fov: 2.0 * tan_half_h.atan(),
        aspect_ratio: tan_half_w / tan_half_h,
        near: 20.0,
        far: 600_000.0,
        ..default()
    }
}

struct IlsView {
    dir: Vec3,
    tan_half_w: f32,
    range_m: f32,
    /// Runway number (landing heading / 10).
    runway: u32,
}

/// The nearest runway end the aircraft is approaching (ahead, within 25 km and the approach
/// cone): the camera looks at the runway centreline abeam its PAPI, as wide as the PAPI needs.
fn ils_view(
    sites: &[crate::scenery::PapiSite],
    eye: bevy::math::DVec3,
    heading: f32,
) -> Option<IlsView> {
    let (site, _, _) =
        crate::scenery::approach_to(sites, bevy::math::DVec2::new(eye.x, -eye.z), heading)?;
    let aim = bevy::math::DVec3::new(site.aim.x, 1.0, -site.aim.y);
    let d = aim - eye;
    let range = d.length();
    let landing = -site.toward;
    let deg = (landing.x.atan2(landing.y).to_degrees() + 360.0) % 360.0;
    let runway = match (deg / 10.0).round() as u32 {
        0 => 36,
        n => n,
    };
    Some(IlsView {
        dir: d.as_vec3().normalize(),
        // Zoomed in far out, widening on short final so the PAPI stays in the picture.
        tan_half_w: ((site.half_width / range) as f32)
            .clamp(BASE_TAN_HALF_W * 0.05, MAX_TAN_HALF_W),
        range_m: range as f32,
        runway,
    })
}

#[derive(Component)]
struct TrackCamBackground;

/// FLIR: the camera's sky and ground become flat (sky 0x88, ground 0x7C).
fn flir_background(
    mfd: Res<MfdState>,
    palette: Option<Res<crate::palette::Palette>>,
    mut q: Query<
        &mut MeshMaterial3d<crate::palette_material::PaletteMaterial>,
        With<TrackCamBackground>,
    >,
) {
    let Some(palette) = palette else { return };
    let want = if mfd.flir_on() { &palette.background_flir } else { &palette.background };
    for mut m in &mut q {
        if m.0 != *want {
            m.0 = want.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dlir_slew_projects_in_the_commanded_screen_direction_when_banked_and_zoomed() {
        use crate::avionics::{Terrain, TgpMode, TgpState, pod_direction, pod_step};
        use crate::irads::{Sensor, SlewMode};
        let eye = bevy::math::DVec3::Y * 3000.0;
        let ground = Terrain::flat(0.0);
        for aircraft in [
            Quat::IDENTITY,
            Quat::from_euler(EulerRot::YXZ, 1.0, 0.25, 1.2),
            Quat::from_euler(EulerRot::YXZ, -2.0, -0.15, -1.2),
        ] {
            // Ahead, nadir and behind; also off to either side of the aircraft.
            for body in [
                Vec3::new(-0.4, -1.0, -0.4).normalize(),
                Vec3::NEG_Y,
                Vec3::new(0.5, -1.0, 0.4).normalize(),
            ] {
                let camera = irads_rotation(Sensor::Dlir, aircraft, aircraft * body);
                for slew in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y, Vec2::ONE] {
                    for sensor_slew in [SlewMode::Area, SlewMode::Search] {
                        let mut wide_motion: Option<Vec2> = None;
                        for zoom in [0, 2, 5] {
                            let mut tgp = TgpState::default();
                            tgp.sensor = Some(Sensor::Dlir);
                            tgp.sensor_slew = sensor_slew;
                            tgp.mode = TgpMode::Search(body);
                            pod_step(&mut tgp, slew, 0.05, zoom, aircraft, eye, None, &ground);
                            let next = pod_direction(&tgp, aircraft, eye).unwrap();
                            // Project the new line of sight into the picture before the input.
                            // Its offset must follow the keys, regardless of aircraft/world axes.
                            let local = camera.inverse() * next;
                            let p = irads_projection(zoom);
                            let tan = (p.fov / 2.0).tan();
                            let screen =
                                Vec2::new(local.x / p.aspect_ratio, local.y) / (-local.z * tan);
                            for (input, output) in [(slew.x, screen.x), (slew.y, screen.y)] {
                                if input == 0.0 {
                                    assert!(output.abs() < 1e-4, "{slew} moved off-axis: {screen}");
                                } else {
                                    assert!(
                                        input * output > 0.0,
                                        "{slew} moved the wrong way: {screen}"
                                    );
                                }
                            }
                            if let Some(wide) = wide_motion {
                                assert!(
                                    (screen - wide).length() < 1e-3,
                                    "zoom changed slew sensitivity"
                                );
                            } else {
                                wide_motion = Some(screen);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dlir_picture_does_not_flip_when_passing_over_the_aim_point() {
        let before =
            Transform::IDENTITY.looking_to(Vec3::new(0.0, -1.0, -0.1).normalize(), Vec3::NEG_Z);
        let after =
            Transform::IDENTITY.looking_to(Vec3::new(0.0, -1.0, 0.1).normalize(), Vec3::NEG_Z);
        assert!(before.rotation.dot(after.rotation).abs() > 0.99);
        assert!(before.up().as_vec3().dot(after.up().as_vec3()) > 0.97);
    }

    #[test]
    fn irads_mask_uses_the_rendered_projection_and_stabilized_attitude() {
        let camera = Quat::from_rotation_x(-18_f32.to_radians());
        let view = |zoom| {
            let p = irads_projection(zoom);
            let half = (p.fov / 2.0).tan();
            IradsView {
                sensor: crate::irads::Sensor::Flir,
                body_from_camera: camera,
                tan_half: Vec2::new(half * p.aspect_ratio, half),
            }
        };
        let wide = view(0);
        assert!(wide.visible(Vec2::splat(0.5)));
        assert!(wide.visible(Vec2::new(0.5, 0.0)));
        assert!(!wide.visible(Vec2::new(0.5, 1.0)), "nose covers the lower edge");
        assert!(view(5).visible(Vec2::new(0.5, 1.0)), "zoom crops out the edge");
        // The stabilized world camera stays still while the aircraft pitches up.
        let aircraft = Quat::from_rotation_x(15_f32.to_radians());
        let turned = IradsView { body_from_camera: aircraft.inverse() * camera, ..wide };
        assert!(!turned.visible(Vec2::splat(0.5)));
    }
}
