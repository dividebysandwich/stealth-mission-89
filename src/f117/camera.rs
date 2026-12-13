//! Physical aperture camera and matching image-space mask.
use super::sensor::IradsState;
use crate::mfd::TrackCam;
use crate::world::WorldPos;
use bevy::{math::DVec3, prelude::*};
#[derive(Debug, Clone)]
pub struct IradsView {
    pub sensor: super::aperture::Sensor,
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
fn irads_projection(z: u8) -> PerspectiveProjection {
    PerspectiveProjection { aspect_ratio: 77.0 / 60.0, ..crate::trackcam::projection(z) }
}
pub(crate) fn rotation(sensor: super::aperture::Sensor, aircraft: Quat, dir: Vec3) -> Quat {
    let up = (sensor == super::aperture::Sensor::Dlir).then_some(aircraft * Vec3::NEG_Z);
    camera_rotation(dir, up)
}
fn camera_rotation(dir: Vec3, up: Option<Vec3>) -> Quat {
    let up = up.unwrap_or(if dir.y.abs() > 0.99 { Vec3::NEG_Z } else { Vec3::Y });
    Transform::IDENTITY.looking_to(dir, up).rotation
}
fn wu_point(p: bevy::math::DVec3) -> (f64, f64) {
    let (east, north, _) = crate::world::bevy_to_wu(p);
    (east, north)
}

pub fn view(tgp: &IradsState, orientation: Quat, zoom: u8) -> IradsView {
    let dir = tgp.los.unwrap_or(orientation * Vec3::from_array(tgp.sensor.boresight()));
    let p = irads_projection(zoom);
    let half_h = (p.fov / 2.0).tan();
    IradsView {
        sensor: tgp.sensor,
        body_from_camera: orientation.inverse() * rotation(tgp.sensor, orientation, dir),
        tan_half: Vec2::new(half_h * p.aspect_ratio, half_h),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn aim(
    tgp: &IradsState,
    orientation: Quat,
    aircraft_pos: DVec3,
    manual_zoom: Option<u8>,
    tf: &mut Transform,
    pos: &mut WorldPos,
    proj: &mut Projection,
    info: &mut TrackCam,
) {
    let sensor = tgp.sensor;
    let eye = aircraft_pos + (orientation * tgp.origin()).as_dvec3();
    let dir = tgp.los.unwrap_or(orientation * Vec3::from_array(sensor.boresight()));
    let range = tgp.los_ground.map(|p| (p - eye).length() as f32);
    let zoom = manual_zoom.unwrap_or_else(|| {
        range.map_or(crate::mfd::CAM_ZOOM_DEFAULT, |r| {
            crate::combat::camera_zoom((r / (32.0 * crate::world::WU as f32)) as i32)
        })
    });
    tf.rotation = rotation(sensor, orientation, dir);
    if pos.0 != eye {
        pos.0 = eye;
    }
    // Match the render target's pixel aspect (also set by Bevy when it updates the
    // camera projection). The analytic mask must use the exact same frustum.
    let p = irads_projection(zoom);
    *proj = Projection::Perspective(p.clone());
    *info = TrackCam {
        live: true,
        name: [sensor.label().into(), String::new()],
        range_km: range.map(|r| r / 1000.0),
        zoom: zoom + 1,
        focus: tgp.los_ground.map(wu_point),
        ..default()
    };
}

/// Apply the centre display's phosphor to both the camera and its overlay.
pub(crate) fn tint(
    style: crate::cockpit3d::layout::PanelStyle,
    side: crate::mfd::MfdSide,
    material: &mut StandardMaterial,
) {
    if style != crate::cockpit3d::layout::PanelStyle::Modern || side != crate::mfd::MfdSide::Right {
        return;
    }
    let tint = Color::srgb(0.35, 1.0, 0.4);
    material.base_color = tint;
    let linear = tint.to_linear();
    material.emissive.red *= linear.red;
    material.emissive.green *= linear.green;
    material.emissive.blue *= linear.blue;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dlir_slew_projects_in_the_commanded_screen_direction_when_banked_and_zoomed() {
        use crate::avionics::Terrain;
        use crate::f117::aperture::{Sensor, SlewMode};
        use crate::f117::sensor::{IradsState, Mode, direction, step};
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
                let camera = rotation(Sensor::Dlir, aircraft, aircraft * body);
                for slew in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y, Vec2::ONE] {
                    for sensor_slew in [SlewMode::Area, SlewMode::Search] {
                        let mut wide_motion: Option<Vec2> = None;
                        for zoom in [0, 2, 5] {
                            let mut tgp = IradsState::default();
                            tgp.sensor = Sensor::Dlir;
                            tgp.sensor_slew = sensor_slew;
                            tgp.mode = Mode::Search(body);
                            step(&mut tgp, slew, 0.05, zoom, aircraft, eye, None, &ground);
                            let next = direction(&tgp, aircraft, eye).unwrap();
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
                sensor: crate::f117::aperture::Sensor::Flir,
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
