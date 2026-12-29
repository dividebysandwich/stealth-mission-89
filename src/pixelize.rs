//! Pixelize (`Effects::pixelize`, OPTIONS > GRAPHICS > Retro, desktop): the 3D view drawn in
//! big square pixels, as on an MS-DOS PC (shader: assets/shaders/pixelize.wgsl).
//!
//! A fullscreen pass on the eye camera (the menus' scene camera too), after the cockpit, the
//! terrain, the aircraft and the sky are drawn, after the water's reflections, the goggles'
//! optics and the VGA colours, and before Bevy's UI pass: the interface (the menus, the
//! tooltips) is drawn over it, sharp. The pass keeps one pixel of each square block of the
//! picture, so edges stay hard: the anti-aliasing is switched off while it is on
//! (`palette::apply_msaa`).

use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::schedule::Core3dSystems;
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::prelude::*;
use bevy::render::{extract_component::ExtractComponent, render_resource::ShaderType};
use bevy::shader::ShaderRef;

use crate::camera::EyeCamera;
use crate::menu_scene::SceneCamera;
use crate::settings::Settings;

pub struct PixelizePlugin;

impl Plugin for PixelizePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<Pixelize>::default())
            .add_systems(PostUpdate, sync);
    }
}

/// On a camera: its picture is pixelized.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
pub struct Pixelize {
    /// x: the side of a block in screen pixels, y: 1 with the scanlines (drawn here over the
    /// blocks, `palette::retro`; the pad fills the 16 bytes WebGL2 wants a uniform to be).
    params: Vec4,
}

impl Pixelize {
    fn new(block: u32, scanlines: bool) -> Self {
        Self { params: Vec4::new(block as f32, scanlines as u32 as f32, 0.0, 0.0) }
    }
}

impl FullscreenMaterial for Pixelize {
    fn fragment_shader() -> ShaderRef {
        "shaders/pixelize.wgsl".into()
    }

    /// After the water's, the goggles' and the VGA colours' passes (water_ssr.rs, nvg_optics.rs,
    /// vga.rs), which switch the view's picture too (`post_process_write`). Unordered, two such
    /// passes may run in either order on the CPU while their GPU work goes in the schedule's:
    /// one then draws from the last frame's picture, and the window shows the same picture for
    /// seconds while the game runs on.
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system
            .in_set(Core3dSystems::PostProcess)
            .after(crate::water_ssr::MirrorPass)
            .after(crate::nvg_optics::OpticsPass)
            .after(crate::vga::VgaPass)
            .before(tonemapping)
    }
}

/// The cameras drawing the 3D view.
type ViewCameras = Or<(With<EyeCamera>, With<SceneCamera>)>;

/// Puts the pass on the cameras while the option is on (`palette::pixelized`), with the
/// chosen block size.
fn sync(
    mut commands: Commands,
    settings: Res<Settings>,
    mut cameras: Query<(Entity, Option<&mut Pixelize>), ViewCameras>,
) {
    let want = crate::palette::pixelized(&settings).then(|| {
        let blocks = crate::effects::PIXEL_BLOCKS;
        let block = settings.effects.pixel_block.clamp(*blocks.start(), *blocks.end());
        Pixelize::new(block, settings.effects.scanlines)
    });
    for (camera, has) in &mut cameras {
        match (want, has) {
            (Some(want), None) => {
                commands.entity(camera).insert(want);
            }
            (Some(want), Some(mut has)) => {
                if has.params != want.params {
                    *has = want;
                }
            }
            (None, Some(_)) => {
                commands.entity(camera).remove::<Pixelize>();
            }
            (None, None) => {}
        }
    }
}
