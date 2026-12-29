//! The goggles' optics (with their tube, goggles.rs `Tube`; shader: assets/shaders/nvg_optics.wgsl):
//! the tube's picture as night vision goggles show it, after the main passes. Their objective is
//! focused at infinity, so what is near (the cockpit, the canopy's frame, the stick) is out of
//! focus there: each pixel inside the tube's circle is blurred by how near it is (the depth
//! buffer; nothing on WebGL2, whose GLSL can't load a depth texture). And the intensifier
//! amplifies light sources to a glare: what saturates the tube (screens, lamps, the HUD, lights
//! on the ground) bleeds a halo round it. The halo is found at a quarter of the view's size:
//! the saturated pixels, blurred across and down, added back over the picture. Outside the
//! tube's circle the picture stays as it is; without the tube (the goggles effect off, VR, the
//! offscreen pictures) the pass does nothing and the goggles' picture is the plain green one.

use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::binding_types::{
    sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer,
};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::{ExtractedView, ViewDepthTexture, ViewTarget};
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};

const SHADER: &str = "shaders/nvg_optics.wgsl";

/// The halo's picture: this many times smaller than the view.
const SMALL: u32 = 4;
const GLARE_FORMAT: TextureFormat = TextureFormat::Rg11b10Ufloat;

/// How bright (linear luminance of the goggles' picture) a pixel starts to glare, and where it
/// glares fully: the phosphor's near white highlights (palette.wgsl `nvg`), where the tube
/// saturates.
pub const GLARE_FROM: f32 = 0.5;
pub const GLARE_FULL: f32 = 0.8;
/// The halo's spread (its gaussian's sigma, a share of the view's height), and its strength.
pub const HALO_SIGMA: f32 = 0.022;
pub const HALO_GAIN: f32 = 3.0;
/// The blur of what is near: the blur circle's radius, in shares of the view's height at the
/// standard zoom, of something one metre from the eye (it goes with 1 / distance), and the most
/// (gl/lit.glsl `NEAR_SHARE` is their ratio; the headset's pass, glvr/goggles.rs, uses them as
/// angles).
pub const DEFOCUS: f32 = 0.005;
pub const MAX_BLUR: f32 = 0.011;

/// On the eye camera: its picture through the goggles' tube gets their optics.
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
pub struct GogglesOptics;

/// Whether the tube is on, and the clock (the grain).
#[derive(Resource, Clone, Copy, Default, ExtractResource)]
struct OpticsFrame {
    on: bool,
    time: f32,
}

pub struct NvgOpticsPlugin;

impl Plugin for NvgOpticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<GogglesOptics>::default(),
            ExtractResourcePlugin::<OpticsFrame>::default(),
        ))
        .init_resource::<OpticsFrame>()
        .add_systems(PostUpdate, frame);
        if !crate::WEBGL2 {
            app.add_systems(PostUpdate, depth_readable);
        }
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_gpu_resource::<SpecializedRenderPipelines<OpticsPipeline>>()
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(
                Render,
                (
                    prepare_pipelines.in_set(RenderSystems::Prepare),
                    prepare_textures.in_set(RenderSystems::PrepareResources),
                ),
            )
            .add_systems(
                Core3d,
                optics
                    .in_set(OpticsPass)
                    .after(crate::water_ssr::MirrorPass)
                    .before(bevy::core_pipeline::tonemapping::tonemapping)
                    .in_set(Core3dSystems::PostProcess),
            );
    }
}

/// The goggles' pass (after the water's; the VGA colours and Pixelize come after it, vga.rs,
/// pixelize.rs).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OpticsPass;

/// The pass reads the view's depth.
fn depth_readable(mut cams: Query<&mut Camera3d, Added<GogglesOptics>>) {
    for mut c in &mut cams {
        let usages = TextureUsages::from(c.depth_texture_usages) | TextureUsages::TEXTURE_BINDING;
        c.depth_texture_usages = usages.into();
    }
}

fn frame(tube: Res<crate::goggles::Tube>, time: Res<Time>, mut f: ResMut<OpticsFrame>) {
    f.on = tube.0;
    f.time = (time.elapsed_secs_f64() % 3600.0) as f32;
}

/// nvg_optics.wgsl `Params`.
#[derive(Clone, Copy, ShaderType)]
struct Params {
    /// The view's place in its picture (pixels: x, y, width, height).
    viewport: Vec4,
    /// The tube's circle (centre x, y and radius, pixels) and the near plane.
    tube: Vec4,
    /// Glare from, full, the halo's strength, the clock.
    glare: Vec4,
    /// The blur circle (pixels) one metre off, the most, the halo's sigma (small pixels).
    focus: Vec4,
    /// The halo picture's size (small pixels) and its scale.
    small: Vec4,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Depth {
    None,
    Single,
    Multi,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Pass {
    Bright,
    BlurX,
    BlurY,
    Composite(Depth),
}

#[derive(Resource)]
struct OpticsPipeline {
    /// The bright pass: the picture (loaded), the parameters.
    load: BindGroupLayoutDescriptor,
    /// The blur passes: the halo picture (filtered), the sampler, the parameters.
    blur: BindGroupLayoutDescriptor,
    /// The composite: the picture, the depth (by kind), the halo, the sampler, the parameters.
    composite: [BindGroupLayoutDescriptor; 3],
    sampler: Sampler,
    fullscreen: FullscreenShader,
    shader: Handle<Shader>,
}

fn composite_layout(depth: Depth) -> BindGroupLayoutDescriptor {
    let colour = texture_2d(TextureSampleType::Float { filterable: false });
    let halo = texture_2d(TextureSampleType::Float { filterable: true });
    let filter = sampler(SamplerBindingType::Filtering);
    let params = uniform_buffer::<Params>(false);
    let entries = match depth {
        Depth::None => BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (colour, halo, filter, params),
        )
        .to_vec(),
        Depth::Single => BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (colour, halo, filter, params, texture_depth_2d()),
        )
        .to_vec(),
        Depth::Multi => BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (colour, halo, filter, params, texture_depth_2d_multisampled()),
        )
        .to_vec(),
    };
    BindGroupLayoutDescriptor::new("nvg_optics_composite", &entries)
}

fn init_pipeline(
    mut commands: Commands,
    device: Res<RenderDevice>,
    fullscreen: Res<FullscreenShader>,
    server: Res<AssetServer>,
) {
    let load = BindGroupLayoutDescriptor::new(
        "nvg_optics_bright",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                uniform_buffer::<Params>(false),
            ),
        ),
    );
    let blur = BindGroupLayoutDescriptor::new(
        "nvg_optics_blur",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<Params>(false),
            ),
        ),
    );
    let sampler = device.create_sampler(&SamplerDescriptor {
        label: Some("nvg_optics"),
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..default()
    });
    commands.insert_resource(OpticsPipeline {
        load,
        blur,
        composite: [
            composite_layout(Depth::None),
            composite_layout(Depth::Single),
            composite_layout(Depth::Multi),
        ],
        sampler,
        fullscreen: fullscreen.clone(),
        shader: server.load(SHADER),
    });
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct OpticsKey {
    pass: Pass,
    format: TextureFormat,
}

impl SpecializedRenderPipeline for OpticsPipeline {
    type Key = OpticsKey;

    fn specialize(&self, key: OpticsKey) -> RenderPipelineDescriptor {
        let mut defs: Vec<bevy::shader::ShaderDefVal> = Vec::new();
        // One pass's bindings and fragment shader each (by these definitions).
        let layout = match key.pass {
            Pass::Bright => {
                defs.push("BRIGHT".into());
                self.load.clone()
            }
            Pass::BlurX => {
                defs.extend(["BLUR".into(), "BLUR_X".into()]);
                self.blur.clone()
            }
            Pass::BlurY => {
                defs.push("BLUR".into());
                self.blur.clone()
            }
            Pass::Composite(depth) => {
                defs.push("COMPOSITE".into());
                match depth {
                    Depth::None => {}
                    Depth::Single => defs.push("DEPTH".into()),
                    Depth::Multi => {
                        defs.push("DEPTH".into());
                        defs.push("MULTISAMPLED".into());
                    }
                }
                self.composite[depth as usize].clone()
            }
        };
        RenderPipelineDescriptor {
            label: Some("nvg_optics".into()),
            layout: vec![layout],
            vertex: self.fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: defs,
                entry_point: None,
                targets: vec![Some(ColorTargetState {
                    format: key.format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            ..default()
        }
    }
}

/// A view's passes: bright, across, down, composite; the composite's depth kind.
#[derive(Component)]
struct ViewOptics {
    pipelines: [CachedRenderPipelineId; 4],
    depth: Depth,
}

/// The view's halo pictures (ping-pong).
#[derive(Component)]
struct OpticsTextures([CachedTexture; 2]);

fn prepare_pipelines(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<OpticsPipeline>>,
    pipeline: Res<OpticsPipeline>,
    frame: Res<OpticsFrame>,
    views: Query<(Entity, &ExtractedView, &Msaa), With<GogglesOptics>>,
) {
    if !frame.on {
        return;
    }
    for (e, view, msaa) in &views {
        // By the view's MSAA (water_ssr.rs `prepare_pipelines`).
        let depth = if crate::WEBGL2 {
            Depth::None
        } else if msaa.samples() > 1 {
            Depth::Multi
        } else {
            Depth::Single
        };
        let mut id =
            |pass, format| pipelines.specialize(&cache, &pipeline, OpticsKey { pass, format });
        let pipelines = [
            id(Pass::Bright, GLARE_FORMAT),
            id(Pass::BlurX, GLARE_FORMAT),
            id(Pass::BlurY, GLARE_FORMAT),
            id(Pass::Composite(depth), view.target_format),
        ];
        commands.entity(e).insert(ViewOptics { pipelines, depth });
    }
}

fn small_size(view: &ExtractedView) -> UVec2 {
    (view.viewport.zw() + (SMALL - 1)) / SMALL
}

fn prepare_textures(
    mut commands: Commands,
    mut textures: ResMut<TextureCache>,
    device: Res<RenderDevice>,
    frame: Res<OpticsFrame>,
    views: Query<(Entity, &ExtractedView), With<GogglesOptics>>,
) {
    if !frame.on {
        return;
    }
    for (e, view) in &views {
        let size = small_size(view).max(UVec2::ONE);
        let descriptor = TextureDescriptor {
            label: Some("nvg_optics_glare"),
            size: Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: GLARE_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        let a = textures.get(&device, descriptor.clone());
        let b = textures
            .get(&device, TextureDescriptor { label: Some("nvg_optics_blur"), ..descriptor });
        commands.entity(e).insert(OpticsTextures([a, b]));
    }
}

/// What the pass reads of a view.
type OpticsView = (
    &'static ViewTarget,
    &'static ViewDepthTexture,
    &'static ExtractedView,
    Option<&'static ViewOptics>,
    Option<&'static OpticsTextures>,
);

fn optics(
    view: ViewQuery<OpticsView>,
    pipeline: Res<OpticsPipeline>,
    cache: Res<PipelineCache>,
    frame: Res<OpticsFrame>,
    mut ctx: RenderContext,
) {
    let (target, depth, extracted, optics, textures) = view.into_inner();
    let (true, Some(optics), Some(textures)) = (frame.on, optics, textures) else { return };
    let multisampled = depth.texture.sample_count() > 1;
    // A frame of a switch the pipeline did not see yet.
    if optics.depth != Depth::None && multisampled != (optics.depth == Depth::Multi) {
        return;
    }
    let mut render = [None; 4];
    for (r, id) in render.iter_mut().zip(optics.pipelines) {
        *r = cache.get_render_pipeline(id);
    }
    let [Some(bright), Some(blur_x), Some(blur_y), Some(composite)] = render else { return };

    let vp = extracted.viewport.as_vec4();
    let small = small_size(extracted).as_vec2();
    let h = vp.w;
    // The blur circles go with the zoom (the projection's y scale; 1.0 at 90 degrees).
    let zoom = extracted.clip_from_view.y_axis.y;
    let params = Params {
        viewport: vp,
        tube: Vec4::new(
            vp.x + 0.5 * vp.z,
            vp.y + crate::goggles::TUBE_Y * h,
            crate::goggles::TUBE_R * h,
            extracted.clip_from_view.w_axis.z,
        ),
        glare: Vec4::new(GLARE_FROM, GLARE_FULL, HALO_GAIN, frame.time),
        focus: Vec4::new(
            DEFOCUS * h * zoom,
            MAX_BLUR * h * zoom.max(1.0),
            HALO_SIGMA * h / SMALL as f32,
            0.0,
        ),
        small: Vec4::new(small.x, small.y, SMALL as f32, 0.0),
    };
    let mut bytes = encase::UniformBuffer::new(Vec::<u8>::new());
    if bytes.write(&params).is_err() {
        return;
    }
    let device = ctx.render_device().clone();
    let buffer = device.create_buffer_with_data(&BufferInitDescriptor {
        label: Some("nvg_optics"),
        contents: bytes.as_ref(),
        usage: BufferUsages::UNIFORM,
    });
    let [a, b] = &textures.0;
    let bright_group = device.create_bind_group(
        Some("nvg_optics_bright"),
        &cache.get_bind_group_layout(&pipeline.load),
        &BindGroupEntries::sequential((target.main_texture_view(), buffer.as_entire_binding())),
    );
    let blur_group = |from: &CachedTexture| {
        device.create_bind_group(
            Some("nvg_optics_blur"),
            &cache.get_bind_group_layout(&pipeline.blur),
            &BindGroupEntries::sequential((
                &from.default_view,
                &pipeline.sampler,
                buffer.as_entire_binding(),
            )),
        )
    };
    let (across, down) = (blur_group(a), blur_group(b));
    let small_passes = [(bright, &bright_group, a), (blur_x, &across, b), (blur_y, &down, a)];
    let encoder = ctx.command_encoder();
    encoder.push_debug_group("nvg_optics");
    for (render_pipeline, group, into) in small_passes {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("nvg_optics_glare"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &into.default_view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(render_pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
    let post = target.post_process_write();
    let layout = cache.get_bind_group_layout(&pipeline.composite[optics.depth as usize]);
    let halo = &a.default_view;
    let group = match optics.depth {
        Depth::None => device.create_bind_group(
            Some("nvg_optics_composite"),
            &layout,
            &BindGroupEntries::sequential((
                post.source,
                halo,
                &pipeline.sampler,
                buffer.as_entire_binding(),
            )),
        ),
        _ => device.create_bind_group(
            Some("nvg_optics_composite"),
            &layout,
            &BindGroupEntries::sequential((
                post.source,
                halo,
                &pipeline.sampler,
                buffer.as_entire_binding(),
                depth.view(),
            )),
        ),
    };
    let encoder = ctx.command_encoder();
    {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("nvg_optics"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(composite);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    encoder.pop_debug_group();
}
