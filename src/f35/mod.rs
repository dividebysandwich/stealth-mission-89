//! The F-35C Lightning II's avionics: the panoramic cockpit display (`pcd`), a touchscreen
//! across the panel split into portals, each showing a format (`pages`, the stores' `sms`), with
//! its top bar; the square standby flight display (`isfd`).

use bevy::prelude::*;

pub mod isfd;
pub mod pages;
pub mod pcd;
pub mod rcs;
pub mod sms;

use crate::input::ActionEvent;
use crate::mfd::{MfdCmd, MfdCommand, MfdState, OsbFn};

pub struct F35Plugin;

impl Plugin for F35Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<pcd::PcdState>()
            .init_resource::<pcd::TouchMap>()
            .add_message::<pcd::PcdTouch>()
            .add_systems(
                Update,
                (touches, gm_page, pcd_trackcam)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// The quad behind the panoramic display showing the targeting pod's picture (where a portal
/// shows it).
#[derive(Component)]
pub struct PcdTrackCam;

/// Touches on the panoramic display (the cockpit's, an external screen's, a script's): what the
/// frame drawn last has there, its effects on the display and on the avionics.
fn touches(
    mut taps: MessageReader<pcd::PcdTouch>,
    mut state: ResMut<pcd::PcdState>,
    map: Res<pcd::TouchMap>,
    mfd: Res<MfdState>,
    time: Res<Time>,
    mut cmds: MessageWriter<MfdCommand>,
    mut actions: MessageWriter<ActionEvent>,
    (mut select, mut hud, stores): (
        MessageWriter<crate::combat::SelectStation>,
        ResMut<crate::hud::HudState>,
        Res<crate::hud::Stores>,
    ),
) {
    for tap in taps.read() {
        let at = Vec2::new(tap.uv.x * pcd::UNITS.0 as f32, tap.uv.y * pcd::UNITS.1 as f32);
        let Some(t) = map.at(at) else { continue };
        for e in pcd::touch(t, &mut state, &mfd.av, time.elapsed_secs()) {
            match e {
                pcd::Effect::Osb(side, slot) => {
                    match crate::mfd::osb(side, slot, &mfd).map(|o| o.1) {
                        Some(OsbFn::Cmd(c)) => {
                            cmds.write(MfdCommand(c));
                        }
                        Some(OsbFn::Action(a)) => {
                            actions.write(ActionEvent(a));
                        }
                        _ => {}
                    }
                }
                pcd::Effect::Format(side, f) => {
                    cmds.write(MfdCommand(MfdCmd::Format(side, f)));
                }
                // Selective jettison: the touch chooses the station to jettison.
                pcd::Effect::Select(station) if mfd.av.sms_jett => {
                    if station != stealth_sim::SELECT_GUN {
                        cmds.write(MfdCommand(MfdCmd::JettStation(station)));
                    }
                }
                pcd::Effect::Select(station) => {
                    // The HUD goes to the weapon's mode (the gun's: A-A from NAV), where the
                    // modern avionics let it be selected.
                    use crate::hud::HudMode;
                    let mode = if station == stealth_sim::SELECT_GUN {
                        (hud.mode == HudMode::Nav).then_some(HudMode::Air)
                    } else {
                        stores
                            .stations
                            .get(station as usize)
                            .and_then(|&(bay, _)| stores.bays.get(bay?))
                            .map(|b| if b.air_to_air { HudMode::Air } else { HudMode::Gnd })
                    };
                    if let Some(m) = mode.filter(|&m| m != hud.mode) {
                        hud.mode = m;
                    }
                    select.write(crate::combat::SelectStation(station));
                }
                pcd::Effect::Action(a) => {
                    actions.write(ActionEvent(a));
                }
            }
        }
    }
}

/// The ground map's page: the portal showing it, which its picture fills; the Typhoon's square
/// MHDD (`avionics::draw_fill`).
fn gm_page(pcd: Res<pcd::PcdState>, mut mfd: ResMut<MfdState>) {
    let page = if mfd.av.f35() {
        pcd::gm_page(&pcd, &mfd.av)
    } else if mfd.av.typhoon() && mfd.modern {
        Some(Vec2::splat(crate::avionics::TYPHOON_PAGE as f32))
    } else {
        None
    };
    if mfd.av.gm_page != page {
        mfd.av.gm_page = page;
    }
}

/// The pod's picture behind the panoramic display where a portal shows it: the quad's
/// texture coordinates moved so the picture fills that portal's page (the rest of the quad is
/// behind the display's opaque texels), its shape kept (cropped to the portal's); hidden while
/// no portal shows it.
#[allow(clippy::type_complexity)]
fn pcd_trackcam(
    pcd: Res<pcd::PcdState>,
    mfd: Res<MfdState>,
    cam: Res<crate::mfd::TrackCam>,
    pod: Option<Res<crate::trackcam::TrackCamImage>>,
    images: Res<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut quads: Query<(&Mesh3d, &mut Visibility), With<PcdTrackCam>>,
    mut original: Local<std::collections::HashMap<AssetId<Mesh>, Vec<[f32; 2]>>>,
    mut placed: Local<Option<(Rect, f32)>>,
) {
    use bevy::mesh::VertexAttributeValues;
    let area = pcd::pod_area(&pcd, &mfd).filter(|_| cam.live);
    let image = pod.as_ref().and_then(|p| images.get(&p.0)).map(|i| i.size_f32());
    for (mesh, mut vis) in &mut quads {
        vis.set_if_neq(if area.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        let (Some(area), Some(image)) = (area, image) else { continue };
        // The portal's shape against the picture's (the display's texels are square).
        let shape = area.width() * pcd::TEXELS.0 as f32 / (area.height() * pcd::TEXELS.1 as f32);
        let k = shape / (image.x / image.y.max(1.0));
        if *placed == Some((area, k)) && original.contains_key(&mesh.0.id()) {
            continue;
        }
        let Some(mut m) = meshes.get_mut(&mesh.0) else { continue };
        let Some(VertexAttributeValues::Float32x2(uvs)) = m.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        else {
            continue;
        };
        let first = original.entry(mesh.0.id()).or_insert_with(|| uvs.clone());
        for (uv, &[u0, v0]) in uvs.iter_mut().zip(first.iter()) {
            let mut u = (u0 - area.min.x) / area.width();
            let mut v = (v0 - area.min.y) / area.height();
            if k < 1.0 {
                u = 0.5 + (u - 0.5) * k;
            } else {
                v = 0.5 + (v - 0.5) / k;
            }
            *uv = [u, v];
        }
        *placed = Some((area, k));
    }
}
