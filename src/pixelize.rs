//! Pixelize (`Effects::pixelize`, OPTIONS > GRAPHICS > Retro, desktop): the 3D view drawn in
//! big square pixels, as on an MS-DOS PC (shader: assets/shaders/pixelize.wgsl).
//!
//! A fullscreen pass on the eye camera (the menus' scene camera and `--freecam`'s too), after the
//! cockpit, the terrain, the aircraft and the sky are drawn, after the water's reflections,
//! the goggles' optics and the VGA colours, and before Bevy's UI pass: the interface (the menus,
//! the tooltips) is drawn over it, sharp. The pass keeps one pixel of each square block of the
//! picture, so edges stay hard: the anti-aliasing is switched off while it is on
//! (`palette::apply_msaa`).
//!
//! The clouds are so soft that plain blocks would hardly show in them: while the look is on they
//! are drawn with hard edges and a few flat shades (`cloud_block`; bevy_fast_clouds' pixels.wgsl,
//! `cloud_blocks` in palette.wgsl, particle.wgsl), in the same blocks as the rest.
//!
//! With `Effects::sharp_sky` the clouds and the sky are left as they are, told from the rest by
//! their alpha (`SKY_ALPHA`). The palette shader writes it for the sky, the solid cloud decks and
//! the polygon clouds, the volumetric clouds' composite for them (`CloudShading::alpha`), and the
//! clouds drawn among the transparent things (the billboards, the decks' thin edges, the cirrus)
//! blend towards it (`mark_sky`).

use bevy::core_pipeline::core_3d::{Transparent3d, TransparentSortingInfo3d};
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::schedule::Core3dSystems;
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::prelude::*;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_phase::{
    Draw, DrawError, DrawFunctions, PhaseItemExtraIndex, TrackedRenderPass, ViewSortedRenderPhases,
};
use bevy::render::render_resource::{
    BlendComponent, BlendFactor, BlendOperation, CachedRenderPipelineId, RenderPipelineDescriptor,
    ShaderType,
};
use bevy::render::sync_world::MainEntity;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::ShaderRef;

use crate::camera::EyeCamera;
use crate::effects::ViewPart;
use crate::freecam::FreeCam;
use crate::menu_scene::SceneCamera;
use crate::settings::Settings;

/// The alpha the clouds and the sky leave in the picture while the look is on but for them, just
/// under the 1 of what is solid and well over what is kept sharp (pixelize.wgsl, palette.wgsl,
/// water_ssr.wgsl).
pub const SKY_ALPHA: f32 = 248.0 / 255.0;

pub struct PixelizePlugin;

impl Plugin for PixelizePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<Pixelize>::default())
            .add_systems(PostUpdate, sync);
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, |draws: Res<DrawFunctions<Transparent3d>>| {
                draws.write().add(SetSkyAlpha);
            })
            .add_systems(
                Render,
                queue_sky_alpha.in_set(RenderSystems::Queue).after(RenderSystems::QueueMeshes),
            );
    }
}

/// Makes a blended cloud's pipeline leave `SKY_ALPHA` in the picture where it is opaque, as the
/// volumetric clouds' composite does: the alpha it blends towards is the pass's blend constant
/// (`SetSkyAlpha`).
pub fn mark_sky(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(fragment) = descriptor.fragment.as_mut() {
        for blend in fragment.targets.iter_mut().flatten().filter_map(|t| t.blend.as_mut()) {
            blend.alpha = BlendComponent {
                src_factor: BlendFactor::Constant,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            };
        }
    }
}

/// Sets the blend constant of a view's transparent pass for the pipelines of `mark_sky`.
struct SetSkyAlpha;

impl Draw<Transparent3d> for SetSkyAlpha {
    fn draw<'w>(
        &mut self,
        _world: &'w World,
        pass: &mut TrackedRenderPass<'w>,
        _view: Entity,
        _item: &Transparent3d,
    ) -> Result<(), DrawError> {
        pass.set_blend_constant(LinearRgba::new(0.0, 0.0, 0.0, SKY_ALPHA));
        Ok(())
    }
}

/// Puts `SetSkyAlpha` ahead of all that a view draws blended. With the look off too: a pipeline
/// of `mark_sky` without its constant stops the game, and a cloud may still have one in the
/// frame that switches the look.
fn queue_sky_alpha(
    draws: Res<DrawFunctions<Transparent3d>>,
    mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>,
) {
    let draw_function = draws.read().id::<SetSkyAlpha>();
    for phase in phases.values_mut().filter(|p| !p.items.is_empty()) {
        phase.add_transient(Transparent3d {
            sorting_info: TransparentSortingInfo3d::Sorted {
                mesh_center: Vec3::ZERO,
                depth_bias: f32::NEG_INFINITY,
            },
            distance: f32::NEG_INFINITY,
            pipeline: CachedRenderPipelineId::INVALID,
            entity: (Entity::PLACEHOLDER, MainEntity::from(Entity::PLACEHOLDER)),
            draw_function,
            batch_range: 0..1,
            extra_index: PhaseItemExtraIndex::None,
            indexed: false,
        });
    }
}

/// On a camera: its picture is pixelized.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
pub struct Pixelize {
    /// x: the side of a block in screen pixels, y: 1 with the scanlines (drawn here over the
    /// blocks, `palette::retro`), z: 1 to leave the clouds and the sky as they are (the pad
    /// fills the 16 bytes WebGL2 wants a uniform to be).
    params: Vec4,
}

impl Pixelize {
    fn new(block: u32, scanlines: bool, sharp_sky: bool) -> Self {
        let on = |b: bool| b as u32 as f32;
        Self { params: Vec4::new(block as f32, on(scanlines), on(sharp_sky), 0.0) }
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

/// The side of a block in screen pixels; 0 with the look off.
fn block(settings: &Settings) -> u32 {
    let sizes = crate::effects::PIXEL_BLOCKS;
    let on = crate::palette::pixelized(settings) as u32;
    on * settings.effects.pixel_block.clamp(*sizes.start(), *sizes.end())
}

/// The side of the blocks the clouds are drawn for; 0 with the look off or but for them.
pub fn cloud_block(settings: &Settings) -> u32 {
    if settings.effects.sharp(ViewPart::Sky) { 0 } else { block(settings) }
}

/// The cameras drawing the 3D view.
type ViewCameras = Or<(With<EyeCamera>, With<SceneCamera>, With<FreeCam>)>;

/// Puts the pass on the cameras while the option is on (`palette::pixelized`), with the
/// chosen block size.
fn sync(
    mut commands: Commands,
    settings: Res<Settings>,
    mut cameras: Query<(Entity, Option<&mut Pixelize>), ViewCameras>,
) {
    let want = crate::palette::pixelized(&settings).then(|| {
        Pixelize::new(
            block(&settings),
            settings.effects.scanlines,
            settings.effects.sharp(ViewPart::Sky),
        )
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
