//! The night vision goggles' tube (`Effects::nvg`, desktop cockpit views and the OpenGL
//! headset renderer): the goggles' green picture only in a circle over the top of the view
//! (`TUBE_Y`, `TUBE_R`), the eye's own night round it and below it, where the pilot looks under
//! the goggles at the instruments. The shaders draw the goggles' picture inside the circle
//! (`light_info.z` 3, palette.rs; `night.y` in cockpit.wgsl) and the normal lighting outside it;
//! a soft dark ring just in front of the eye is the tube's rim over the seam. In the headset
//! (`--gl-vr` only, glvr/goggles.rs) the tube is a cone round each eye's axis, fixed to the
//! head (`VR_TUBE_UP`, `VR_TUBE_HALF`), its rim drawn by the optics pass; Bevy's own headset
//! renderer shows the whole view through the goggles.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::camera::{EyeCamera, ViewState};
use crate::settings::{AppState, Settings};

pub struct GogglesPlugin;

impl Plugin for GogglesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tube>().add_systems(
            PostUpdate,
            (
                tube_state.before(crate::lighting::LightingSystems),
                tube.after(crate::camera::RigSystems)
                    .before(bevy::transform::TransformSystems::Propagate)
                    .run_if(in_state(AppState::Flight)),
            ),
        );
    }
}

/// The tube's circle (the shaders' `TUBE_Y`, `TUBE_R`): its centre below the view's top edge and
/// its radius, as shares of the view's height (it spans the top 70 % of the view).
pub const TUBE_Y: f32 = 0.35;
pub const TUBE_R: f32 = 0.35;
/// The headset's tube (glvr): its axis this far above each eye's (radians), and its half angle
/// (real goggles see about 40 degrees across).
#[cfg(all(feature = "glvr", target_os = "linux"))]
pub const VR_TUBE_UP: f32 = 8.0 * std::f32::consts::PI / 180.0;
#[cfg(all(feature = "glvr", target_os = "linux"))]
pub const VR_TUBE_HALF: f32 = 20.0 * std::f32::consts::PI / 180.0;
/// The rim's distance in front of the eye (m; beyond the near plane, before the cockpit).
const DISTANCE: f32 = 0.08;
/// The rim's radii (shares of the tube's): clear, dark, clear again; and its darkness.
const RIM: [f32; 4] = [0.965, 0.995, 1.01, 1.05];
const RIM_ALPHA: f32 = 0.9;
const SIDES: usize = 96;

/// The goggles' picture only inside the tube's circle (the desktop cockpit views with the
/// goggles effect): the whole view through them otherwise.
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub struct Tube(pub bool);

#[derive(Component)]
struct Rim;

fn tube_state(
    settings: Res<Settings>,
    view: Option<Res<ViewState>>,
    hud: Option<Res<crate::hud::HudState>>,
    state: Option<Res<State<AppState>>>,
    mut tube: ResMut<Tube>,
) {
    let on = settings.effects.nvg
        && (!settings.vr || crate::weather::gl_vr())
        && state.is_some_and(|s| *s.get() == AppState::Flight)
        && view.is_some_and(|v| v.first_person() && v.view != crate::camera::View::Pilot)
        && hud.is_some_and(|h| h.nvg);
    tube.set_if_neq(Tube(on));
}

/// A unit ring: clear inside `RIM[0]` and outside `RIM[3]`, dark between `RIM[1]` and `RIM[2]`.
fn ring_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut colour = Vec::new();
    for (r, a) in [(RIM[0], 0.0), (RIM[1], RIM_ALPHA), (RIM[2], RIM_ALPHA), (RIM[3], 0.0)] {
        for s in 0..SIDES {
            let t = s as f32 / SIDES as f32 * std::f32::consts::TAU;
            pos.push([r * t.cos(), r * t.sin(), 0.0]);
            colour.push([0.0, 0.0, 0.0, a]);
        }
    }
    let mut idx = Vec::new();
    let n = SIDES as u32;
    for ring in 0..3 {
        for s in 0..n {
            let (a, b) = (ring * n + s, ring * n + (s + 1) % n);
            idx.extend_from_slice(&[a, b + n, b, a, a + n, b + n]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
        .with_inserted_indices(Indices::U32(idx))
}

fn tube(
    mut commands: Commands,
    tube: Res<Tube>,
    settings: Res<Settings>,
    cams: Query<(Entity, &Projection), With<EyeCamera>>,
    mut rims: Query<(&mut Transform, &mut Visibility), With<Rim>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // (The headset's rim is drawn by glvr's optics pass.)
    let on = tube.0 && !settings.vr;
    let Ok((cam, projection)) = cams.single() else { return };
    let Ok((mut tf, mut vis)) = rims.single_mut() else {
        if on {
            commands.entity(cam).with_child((
                Rim,
                Mesh3d(meshes.add(ring_mesh())),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::WHITE,
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    double_sided: true,
                    cull_mode: None,
                    // Drawn after every other see-through thing (sorted by the distance of
                    // their centres, the HUD's field is at the eye, a searchlight's beam may
                    // reach back past it): nothing shows on the rim.
                    depth_bias: 1.0e6,
                    ..default()
                })),
                Transform::default(),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
                bevy::camera::visibility::NoFrustumCulling,
                bevy::camera::visibility::RenderLayers::layer(crate::camera::MAIN_BACKGROUND_LAYER),
            ));
        }
        return;
    };
    vis.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    if !on {
        return;
    }
    // Round the tube's circle (it follows the zoom): the view's half height at the rim's
    // distance is `h`; the circle's centre `TUBE_Y` of the height below the top.
    let fov = match projection {
        Projection::Perspective(p) => p.fov,
        _ => 1.0,
    };
    let h = DISTANCE * (fov / 2.0).tan();
    let r = 2.0 * TUBE_R * h;
    let y = (1.0 - 2.0 * TUBE_Y) * h;
    *tf = Transform::from_xyz(0.0, y, -DISTANCE).with_scale(Vec3::new(r, r, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_is_closed() {
        let m = ring_mesh();
        let n = m.count_vertices();
        assert_eq!(n, 4 * SIDES);
        let Some(Indices::U32(idx)) = m.indices() else { panic!() };
        assert!(idx.iter().all(|&i| (i as usize) < n));
        assert_eq!(idx.len(), 3 * SIDES * 6);
    }
}
