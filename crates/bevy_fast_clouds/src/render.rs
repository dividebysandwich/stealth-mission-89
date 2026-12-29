//! The clouds one by one: each [`CloudVolume`]'s box rasterised, a march through its baked shape
//! ([`crate::library`]) in it.
//!
//! Drawn for every view with a [`CloudCamera`] (both eyes in VR) between the opaque and the
//! transparent pass, into the view's (multisampled) colour target: opaque geometry clips the
//! march through the depth buffer, transparent geometry (glass, smoke, lights) is drawn over the
//! clouds afterwards. The march goes into a texture per view (smaller with a resolution scale
//! above 1) with the distance at which the clouds turn opaque; it is upsampled over the view
//! and that distance written into the view's depth, so transparent geometry behind the clouds
//! is hidden.

use std::collections::HashMap;

use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{
        Core3dSystems, FullscreenShader,
        core_3d::CORE_3D_DEPTH_FORMAT,
        core_3d::{main_opaque_pass_3d, main_transparent_pass_3d},
        schedule::Core3d,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{
            binding_types::{
                sampler, storage_buffer_read_only, texture_2d, texture_3d, texture_depth_2d,
                texture_depth_2d_multisampled, uniform_buffer,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{
            ExtractedView, Msaa, ViewDepthTexture, ViewTarget, ViewUniform, ViewUniformOffset,
            ViewUniforms,
        },
    },
    shader::ShaderDefVal,
};

use crate::{
    layered::noise,
    library::{self, LIGHTS, SLOT, SLOTS},
    lod::CloudRenderSettings,
    volume::{CloudVolume, MAX_VOLUMES, SHADERS, Shade, Shading, shaders},
};

/// A 3D camera that draws the clouds. The first one also tells whether the viewpoint is inside
/// a volume.
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
pub struct CloudCamera;

/// Light and colour of the clouds (set by the application, e.g. by time of day).
#[derive(Resource, Clone, Copy, Debug)]
pub struct CloudShading {
    /// Direction towards the sun.
    pub sun_dir: Vec3,
    /// Shade ramp, linear RGB: entry 0 is sunlit cloud (and the colour distant clouds haze
    /// into), entry 15 the darkest shadow.
    pub ramp: [Vec4; 16],
    /// Distance (world units) at which clouds have hazed all the way down the ramp to entry
    /// 0; 0 for no haze.
    pub haze_distance: f32,
    /// Height (render y) up to which the haze lies: above it the air is clear.
    pub haze_top: f32,
    /// Light added to every lit sample (a lightning flash), linear RGB.
    pub flash: Vec3,
    /// A line light (a lightning channel): one end and intensity, the other end and reach
    /// (world units), and its linear colour.
    pub line_a: Vec4,
    pub line_b: Vec4,
    pub line_color: Vec3,
    /// Fog over the clouds (inside another cloud): colour, amount 0..1.
    pub fog: Vec4,
    /// The sunlit side's colour, linear RGB: the ramp's entry 0 in the sun's colour (orange
    /// at sunset); and how warm it is 0..1 (distant clouds towards the sun haze into it).
    pub sun_color: Vec4,
    /// Night vision goggles that see only inside a circle of the view: its radius (x, a share
    /// of the view's height; 0: none) and its centre's distance below the view's top (y, the
    /// same); the daylight 0..1 their gain follows (z), and the light the clouds keep outside
    /// the circle (w). Inside it the clouds' colours (the ramp's, unseen by the goggles) are
    /// seen through them, a green phosphor picture.
    pub goggles: Vec4,
    /// The alpha opaque clouds leave in the view's picture (1; thinner ones mix it with what is
    /// there by their coverage). Another tells a later pass of the application where they are.
    pub alpha: f32,
    /// The side, in view pixels, of the square blocks a later pass of the application draws the
    /// picture in (0: none). The clouds then have hard edges and a few flat shades
    /// (pixels.wgsl): in their soft ones the blocks would hardly show.
    pub blocks: f32,
}

impl Default for CloudShading {
    fn default() -> Self {
        Self {
            sun_dir: Vec3::new(0.35, 1.0, 0.2).normalize(),
            ramp: std::array::from_fn(|i| Vec3::splat(0.9 - 0.045 * i as f32).extend(1.0)),
            haze_distance: 0.0,
            haze_top: 1e9,
            flash: Vec3::ZERO,
            line_a: Vec4::ZERO,
            line_b: Vec4::ZERO,
            line_color: Vec3::ONE,
            fog: Vec4::ZERO,
            sun_color: Vec4::new(0.9, 0.9, 0.9, 0.0),
            goggles: Vec4::ZERO,
            alpha: 1.0,
            blocks: 0.0,
        }
    }
}

/// Per frame constants shared by all views (hull_cloud.wgsl).
#[derive(Clone, Copy, ShaderType, Default)]
pub struct CloudGlobals {
    /// Direction to the sun, haze distance.
    pub sun: Vec4,
    /// Resolution scale, frame counter, `CloudShading::haze_top`, whether the composite evens
    /// out the march's jitter.
    pub params: Vec4,
    /// `CloudShading::goggles`.
    pub goggles: Vec4,
    /// `CloudShading::flash`, `CloudShading::blocks`.
    pub flash: Vec4,
    pub line_a: Vec4,
    pub line_b: Vec4,
    pub line_color: Vec4,
    pub fog: Vec4,
    pub sun_color: Vec4,
    pub ramp: [Vec4; 16],
}

/// A cloud (hull_cloud.wgsl).
#[derive(Clone, Copy, ShaderType, Default, Debug)]
pub struct GpuVolume {
    pub box_min: Vec3,
    pub radius: f32,
    pub box_max: Vec3,
    pub height: f32,
    /// Slot, camera inside, storm, which way round (`library::turned`).
    pub misc: UVec4,
    /// Fill, darken, world units per unit of the stored distance, noise offset.
    pub fill: Vec4,
    /// The clouds standing in its sun: centre and strength, half axes, for each.
    pub shade: [Vec4; 2 * SHADERS],
}

impl GpuVolume {
    /// Its 8 texels in `CloudData::Texture`, and in the OpenGL renderer's buffer.
    pub fn words(&self) -> [[u32; 4]; VOLUME_TEXELS] {
        let bits = |v: Vec4| v.to_array().map(f32::to_bits);
        let mut out = [[0; 4]; VOLUME_TEXELS];
        out[0] = bits(self.box_min.extend(self.radius));
        out[1] = bits(self.box_max.extend(self.height));
        out[2] = self.misc.to_array();
        out[3] = bits(self.fill);
        for (o, s) in out[4..].iter_mut().zip(self.shade) {
            *o = bits(s);
        }
        out
    }
}

/// Everything the draw needs from the main world: volumes sorted far to near, those the camera
/// is inside of last, and the two batches (from outside, from inside: `(first, count)`).
#[derive(Resource, Clone, Default, ExtractResource)]
pub struct CloudFrame {
    pub globals: CloudGlobals,
    pub volumes: Vec<GpuVolume>,
    pub batches: [UVec2; 2],
    /// The light baked into the shapes so far.
    pub light: library::Light,
    pub steps: u32,
    pub relief: bool,
    pub fine: bool,
    pub dither: bool,
    pub resolution_scale: u32,
    /// `CloudShading::alpha`.
    pub alpha: f32,
}

impl CloudFrame {
    /// Drops the storm cells, the rest staying in order.
    pub(crate) fn leave_storms(&mut self) {
        self.volumes.retain(|v| v.misc.z == 0);
        let outside = self.volumes.iter().filter(|v| v.misc.y == 0).count() as u32;
        let all = self.volumes.len() as u32;
        self.batches = [UVec2::new(0, outside), UVec2::new(outside, all - outside)];
    }
}

#[derive(Resource)]
struct CloudBuffers {
    globals: UniformBuffer<CloudGlobals>,
    data: CloudData,
}

/// The volumes: a storage buffer, or where there are none (WebGL2) a texture of
/// `CLOUD_DATA_WIDTH` texels a row, `VOLUME_TEXELS` each.
enum CloudData {
    Storage(StorageBuffer<Vec<GpuVolume>>),
    Texture(Texture, TextureView),
}

const CLOUD_DATA_WIDTH: u32 = 1024;
pub const VOLUME_TEXELS: usize = 4 + 2 * SHADERS;

pub(crate) fn storage_buffers(render_device: &RenderDevice) -> bool {
    render_device.limits().max_storage_buffers_per_shader_stage > 0
}

/// `SM89_CLOUD_SHADERS=<dir>`: the shaders found there replace the built-in ones (tuning them
/// without building).
#[cfg(not(target_arch = "wasm32"))]
fn shaders_from_disk(app: &mut App) {
    use bevy::asset::io::embedded::EmbeddedAssetRegistry;
    let Some(dir) = std::env::var_os("SM89_CLOUD_SHADERS") else { return };
    let Ok(files) = std::fs::read_dir(&dir) else {
        warn!("no cloud shaders in {}", dir.display());
        return;
    };
    let registry = app.world_mut().resource_mut::<EmbeddedAssetRegistry>();
    for path in files.flatten().map(|f| f.path()) {
        if let (Some(name), Ok(text)) = (path.file_name(), std::fs::read(&path)) {
            let asset = std::path::Path::new("bevy_fast_clouds/shaders").join(name);
            registry.insert_asset(path, &asset, text);
        }
    }
}

pub(crate) fn build_render(app: &mut App) {
    embedded_asset!(app, "shaders/hull_cloud.wgsl");
    embedded_asset!(app, "shaders/cloud_composite.wgsl");
    embedded_asset!(app, "shaders/pixels.wgsl");
    embedded_asset!(app, "shaders/blast.wgsl");
    embedded_asset!(app, "shaders/blast_composite.wgsl");
    embedded_asset!(app, "shaders/layered_common.wgsl");
    embedded_asset!(app, "shaders/layered_maps.wgsl");
    embedded_asset!(app, "shaders/layered_cloud.wgsl");
    embedded_asset!(app, "shaders/layered_resolve.wgsl");
    embedded_asset!(app, "shaders/layered_composite.wgsl");
    #[cfg(not(target_arch = "wasm32"))]
    shaders_from_disk(app);
    crate::layered::build_render(app);
    app.init_resource::<CloudShading>()
        .init_resource::<CloudFrame>()
        .add_plugins((
            ExtractComponentPlugin::<CloudCamera>::default(),
            ExtractResourcePlugin::<CloudFrame>::default(),
        ))
        .add_systems(
            PostUpdate,
            upload_cloud_frame
                .in_set(crate::CloudSystems)
                .after(bevy::transform::TransformSystems::Propagate),
        );

    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app.add_systems(RenderStartup, init_cloud_pipeline);
    render_app.add_systems(
        Render,
        (
            (prepare_cloud_buffers, prepare_cloud_targets, prepare_cloud_textures)
                .in_set(RenderSystems::PrepareResources),
            queue_cloud_pipelines.in_set(RenderSystems::Prepare),
        ),
    );
    render_app.add_systems(
        Core3d,
        draw_cloud_hulls
            .in_set(crate::CloudPass)
            // The cumulus over the deck and the storms, and cut off where those (their depth is
            // in the view's) stand in front.
            .after(crate::layered::LayeredPass)
            .after(main_opaque_pass_3d)
            .before(main_transparent_pass_3d)
            .in_set(Core3dSystems::MainPass),
    );
}

fn aabb_contains(min: Vec3, max: Vec3, p: Vec3) -> bool {
    p.cmpge(min).all() && p.cmple(max).all()
}

/// Which clouds shade which, worked out again only when the clouds or the light change.
#[derive(Default)]
pub(crate) struct ShadeCache {
    sun: Vec3,
    clouds: Vec<(Entity, u32)>,
    shaders: Vec<[Shade; SHADERS]>,
}

pub(crate) fn upload_cloud_frame(
    cameras: Query<&GlobalTransform, With<CloudCamera>>,
    volumes: Query<(Entity, &CloudVolume, &GlobalTransform, &InheritedVisibility)>,
    settings: Res<CloudRenderSettings>,
    shading: Res<CloudShading>,
    mut frame: ResMut<CloudFrame>,
    mut relighter: Local<library::Relighter>,
    mut cache: Local<ShadeCache>,
    mut counter: Local<u32>,
) {
    let frame = frame.as_mut();
    frame.volumes.clear();
    frame.batches = [UVec2::ZERO; 2];
    let Some(cam_tf) = cameras.iter().next() else {
        return;
    };
    let mut clouds: Vec<(Entity, &CloudVolume, Vec3)> = volumes
        .iter()
        .filter(|(_, v, _, visible)| visible.get() && v.fill > 0.0)
        .map(|(e, v, tf, _)| (e, v, tf.translation()))
        .collect();
    if clouds.is_empty() {
        return;
    }
    // The shapes and the noise are made on threads; until they are there nothing is drawn.
    library::start();
    noise::start();
    let s = &shading;
    let sun = s.sun_dir.normalize_or(Vec3::Y);
    let (light, ready) = relighter.update(sun);
    frame.light = light.clone();
    if !ready || !noise::ready() {
        return;
    }
    let cam = cam_tf.translation();
    *counter = counter.wrapping_add(1);
    frame.globals = CloudGlobals {
        sun: sun.extend(s.haze_distance),
        params: Vec4::new(
            settings.resolution_scale.max(1) as f32,
            (*counter % 4096) as f32,
            s.haze_top,
            if settings.dither { 0.0 } else { 1.0 },
        ),
        goggles: s.goggles,
        flash: s.flash.extend(s.blocks),
        line_a: s.line_a,
        line_b: s.line_b,
        line_color: s.line_color.extend(0.0),
        fog: s.fog,
        sun_color: s.sun_color,
        ramp: s.ramp,
    };
    frame.alpha = s.alpha;
    frame.steps = settings.step_count.max(4);
    frame.relief = settings.relief;
    frame.fine = settings.fine;
    frame.dither = settings.dither;
    frame.resolution_scale = settings.resolution_scale.max(1);

    // Which clouds stand in each other's sun (their places relative to each other are fixed).
    clouds.sort_by_key(|c| c.0);
    let key = clouds.iter().map(|(e, v, _)| (*e, (v.fill * 16.0) as u32));
    if cache.sun.dot(sun) < 0.9999 || !key.clone().eq(cache.clouds.iter().copied()) {
        let all: Vec<Shading> = clouds
            .iter()
            .map(|(_, v, base)| Shading {
                base: *base,
                radius: v.radius,
                height: v.height,
                storm: v.storm,
                fill: v.fill,
            })
            .collect();
        *cache = ShadeCache { sun, clouds: key.collect(), shaders: shaders(&all, sun) };
    }

    let mut packed: Vec<(bool, f32, GpuVolume)> = clouds
        .iter()
        .zip(&cache.shaders)
        .map(|((_, v, base), shade)| {
            let (lo, hi) = library::slot_box(v.storm, v.radius, v.height, v.seed);
            let (box_min, box_max) = (*base + lo, *base + hi);
            let aspect = v.height / v.radius.max(1.0);
            let slot = library::pick(v.storm, aspect, v.seed);
            let interior = aabb_contains(box_min, box_max, cam);
            let mut gpu = GpuVolume {
                box_min,
                radius: v.radius,
                box_max,
                height: v.height,
                misc: UVec4::new(
                    slot as u32,
                    interior as u32,
                    v.storm as u32,
                    library::turn(v.seed) as u32,
                ),
                fill: Vec4::new(
                    v.fill.min(1.0),
                    v.darken,
                    library::distance_scale(slot, v.radius, v.height, v.seed),
                    (v.seed % 1024) as f32 / 1024.0,
                ),
                shade: [Vec4::ZERO; 2 * SHADERS],
            };
            for (k, s) in shade.iter().enumerate() {
                gpu.shade[2 * k] = (*base + s.centre).extend(s.strength);
                gpu.shade[2 * k + 1] = s.radii.max(Vec3::ONE).extend(0.0);
            }
            // Sorted by their middles: the boxes of neighbours overlap.
            let middle = *base + Vec3::Y * 0.4 * v.height;
            (interior, cam.distance_squared(middle), gpu)
        })
        .collect();
    // Nearest first when there are too many; then far to near.
    packed.sort_by(|a, b| a.1.total_cmp(&b.1));
    packed.truncate(MAX_VOLUMES);
    packed.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    let outside = packed.iter().filter(|p| !p.0).count() as u32;
    frame.batches = [UVec2::new(0, outside), UVec2::new(outside, packed.len() as u32 - outside)];
    frame.volumes.extend(packed.into_iter().map(|p| p.2));
}

/// Formats of the cloud textures: premultiplied colour and coverage, and the view depth (view
/// z, world units) at which a cloud turns opaque.
const CLOUD_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
const DISTANCE_FORMAT: TextureFormat = TextureFormat::R16Float;
/// Cloud distance where no cloud is opaque (the largest half float).
const NO_CLOUD: f32 = 65504.0;

/// Hull pipelines per look and depth, for hulls seen from outside and from inside.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct PipelineKey {
    depth_multisampled: bool,
    steps: u32,
    relief: bool,
    fine: bool,
    dither: bool,
    scale: u32,
}

/// Composite pipelines per (view format, samples): colour, then cloud depth.
type CompositeKey = (TextureFormat, u32);

#[derive(Resource)]
struct CloudPipelines {
    /// Single sampled and multisampled depth.
    layouts: [BindGroupLayoutDescriptor; 2],
    /// No storage buffers (WebGL2): the volumes in `CloudData::Texture`, the depth read as a
    /// float texture (through `nearest`), and no cloud distance (no independent blending for its target): lights
    /// and smoke behind the clouds show through.
    webgl2: bool,
    shader: Handle<Shader>,
    /// From outside, from inside.
    ids: HashMap<PipelineKey, [CachedRenderPipelineId; 2]>,
    composite_layout: BindGroupLayoutDescriptor,
    composite_shader: Handle<Shader>,
    /// Imported by the composites.
    _pixels: Handle<Shader>,
    fullscreen: FullscreenShader,
    composites: HashMap<CompositeKey, [CachedRenderPipelineId; 2]>,
    /// Trilinear, repeating (the noise and the shapes).
    smooth: Sampler,
    /// Bilinear upsampling; nearest for the dithered look (chunky pixels).
    linear: Sampler,
    nearest: Sampler,
}

/// The view's pipelines: hulls, then the composite's colour and depth.
#[derive(Component)]
struct ViewCloudPipelines([CachedRenderPipelineId; 2], [CachedRenderPipelineId; 2]);

/// The view's cloud textures: colour and distance.
#[derive(Component)]
struct ViewCloudTarget(CachedTexture, CachedTexture);

/// Premultiplied colour and coverage over what is there.
pub(crate) const PREMULTIPLIED_OVER: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
    alpha: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
};

/// `PREMULTIPLIED_OVER` for the view's picture: the clouds' alpha there is the pass's blend
/// constant (`CloudShading::alpha`) instead of 1.
pub(crate) const COMPOSITE: BlendState = BlendState {
    color: PREMULTIPLIED_OVER.color,
    alpha: BlendComponent {
        src_factor: BlendFactor::Constant,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
};

/// The nearest of overlapping clouds' distances.
const NEAREST: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Min,
    },
    alpha: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Min,
    },
};

fn hull_shader_defs(key: &PipelineKey) -> Vec<ShaderDefVal> {
    let mut defs = Vec::new();
    for (on, name) in [
        (key.relief, "RELIEF"),
        (key.fine, "FINE"),
        (key.depth_multisampled, "MULTISAMPLED"),
        (key.dither, "DITHER"),
    ] {
        if on {
            defs.push(name.into());
        }
    }
    defs.push(ShaderDefVal::Int("MARCH_STEPS".into(), key.steps as i32));
    defs.push(ShaderDefVal::Int("RES_SCALE".into(), key.scale as i32));
    defs.push(ShaderDefVal::UInt("COLUMNS".into(), library::COLUMNS as u32));
    defs.push(ShaderDefVal::UInt("ROWS".into(), library::ROWS as u32));
    defs.push(ShaderDefVal::UInt("TURNS".into(), library::TURNS as u32));
    defs.push(ShaderDefVal::UInt("SLOT".into(), SLOT as u32));
    defs.push(ShaderDefVal::UInt("NOISE_SIZE".into(), noise::SHAPE as u32));
    defs.push(ShaderDefVal::UInt("CLOUD_DATA_WIDTH".into(), CLOUD_DATA_WIDTH));
    defs
}

fn hull_pipeline(
    pipelines: &CloudPipelines,
    pipeline_cache: &PipelineCache,
    key: &PipelineKey,
    interior: bool,
) -> CachedRenderPipelineId {
    let mut defs = hull_shader_defs(key);
    if pipelines.webgl2 {
        defs.push("WEBGL2".into());
    }
    let layout = pipelines.layouts[key.depth_multisampled as usize].clone();
    let shader = pipelines.shader.clone();
    let kind = if interior { "interior" } else { "exterior" };
    pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some(format!("cloud_hull_{kind}").into()),
        layout: vec![layout],
        vertex: VertexState {
            shader: shader.clone(),
            shader_defs: defs.clone(),
            buffers: vec![],
            ..default()
        },
        primitive: PrimitiveState {
            topology: PrimitiveTopology::TriangleList,
            cull_mode: Some(if interior { Face::Front } else { Face::Back }),
            ..default()
        },
        fragment: Some(FragmentState {
            shader,
            shader_defs: defs,
            targets: [
                Some(ColorTargetState {
                    format: CLOUD_FORMAT,
                    blend: Some(PREMULTIPLIED_OVER),
                    write_mask: ColorWrites::ALL,
                }),
                Some(ColorTargetState {
                    format: DISTANCE_FORMAT,
                    blend: Some(NEAREST),
                    write_mask: ColorWrites::RED,
                }),
            ][..if pipelines.webgl2 { 1 } else { 2 }]
                .to_vec(),
            ..default()
        }),
        ..default()
    })
}

/// Upsampling the clouds over the view (depth tested always, not written), then their depth
/// where they are opaque (tested, so nearer geometry keeps its own; of the colour only the
/// alpha is written, `CloudShading::alpha`).
fn composite_pipeline(
    pipelines: &CloudPipelines,
    pipeline_cache: &PipelineCache,
    (format, samples): CompositeKey,
    depth_write: bool,
) -> CachedRenderPipelineId {
    pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some(if depth_write { "cloud_depth" } else { "cloud_composite" }.into()),
        layout: vec![pipelines.composite_layout.clone()],
        vertex: pipelines.fullscreen.to_vertex_state(),
        depth_stencil: Some(DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(depth_write),
            depth_compare: Some(if depth_write {
                CompareFunction::GreaterEqual
            } else {
                CompareFunction::Always
            }),
            stencil: default(),
            bias: default(),
        }),
        multisample: MultisampleState { count: samples, ..default() },
        fragment: Some(FragmentState {
            shader: pipelines.composite_shader.clone(),
            entry_point: Some(if depth_write { "depth" } else { "fragment" }.into()),
            targets: vec![Some(ColorTargetState {
                format,
                blend: Some(COMPOSITE),
                write_mask: if depth_write { ColorWrites::ALPHA } else { ColorWrites::ALL },
            })],
            ..default()
        }),
        ..default()
    })
}

fn init_cloud_pipeline(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    render_device: Res<RenderDevice>,
) {
    let storage = storage_buffers(&render_device);
    let layout = |label: &'static str, multisampled: bool| {
        let depth = if multisampled {
            texture_depth_2d_multisampled()
        } else if storage {
            texture_depth_2d()
        } else {
            texture_2d(TextureSampleType::Float { filterable: false })
        };
        let entries =
            (depth, uniform_buffer::<ViewUniform>(true), uniform_buffer::<CloudGlobals>(false));
        let entries = if storage {
            BindGroupLayoutEntries::sequential(
                ShaderStages::VERTEX_FRAGMENT,
                (
                    entries.0,
                    entries.1,
                    entries.2,
                    storage_buffer_read_only::<Vec<GpuVolume>>(false),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                ),
            )
            .to_vec()
        } else {
            BindGroupLayoutEntries::sequential(
                ShaderStages::VERTEX_FRAGMENT,
                (
                    entries.0,
                    entries.1,
                    entries.2,
                    texture_2d(TextureSampleType::Uint),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    sampler(SamplerBindingType::NonFiltering),
                ),
            )
            .to_vec()
        };
        BindGroupLayoutDescriptor::new(label, &entries)
    };
    commands.insert_resource(CloudPipelines {
        layouts: [
            layout("cloud_hull_bind_group_layout", false),
            layout("cloud_hull_bind_group_layout_msaa", true),
        ],
        webgl2: !storage,
        shader: load_embedded_asset!(asset_server.as_ref(), "shaders/hull_cloud.wgsl"),
        ids: HashMap::new(),
        composite_layout: BindGroupLayoutDescriptor::new(
            "cloud_composite_bind_group_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    uniform_buffer::<ViewUniform>(true),
                    uniform_buffer::<CloudGlobals>(false),
                    texture_2d(TextureSampleType::Float { filterable: false }),
                ),
            ),
        ),
        composite_shader: load_embedded_asset!(
            asset_server.as_ref(),
            "shaders/cloud_composite.wgsl"
        ),
        _pixels: load_embedded_asset!(asset_server.as_ref(), "shaders/pixels.wgsl"),
        fullscreen: fullscreen.clone(),
        composites: HashMap::new(),
        smooth: render_device.create_sampler(&SamplerDescriptor {
            label: Some("cloud_smooth"),
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            address_mode_w: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..default()
        }),
        linear: render_device.create_sampler(&SamplerDescriptor {
            label: Some("cloud_composite_linear"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        nearest: render_device.create_sampler(&SamplerDescriptor {
            label: Some("cloud_composite_nearest"),
            ..default()
        }),
    });
    let data = if storage {
        CloudData::Storage(StorageBuffer::from(vec![GpuVolume::default()]))
    } else {
        let texture = render_device.create_texture(&TextureDescriptor {
            label: Some("cloud_data"),
            size: Extent3d {
                width: CLOUD_DATA_WIDTH,
                height: ((MAX_VOLUMES * VOLUME_TEXELS) as u32).div_ceil(CLOUD_DATA_WIDTH),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba32Uint,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&TextureViewDescriptor::default());
        CloudData::Texture(texture, view)
    };
    commands.insert_resource(CloudBuffers { globals: UniformBuffer::default(), data });
}

fn queue_cloud_pipelines(
    mut commands: Commands,
    views: Query<(Entity, &ViewTarget, &Msaa), With<CloudCamera>>,
    frame: Res<CloudFrame>,
    mut pipelines: ResMut<CloudPipelines>,
    pipeline_cache: Res<PipelineCache>,
) {
    for (entity, target, msaa) in &views {
        let key = PipelineKey {
            depth_multisampled: msaa.samples() > 1,
            steps: frame.steps,
            dither: frame.dither,
            relief: frame.relief,
            fine: frame.fine,
            scale: frame.resolution_scale,
        };
        let ids = match pipelines.ids.get(&key) {
            Some(ids) => *ids,
            None => {
                let p = &*pipelines;
                let ids =
                    [false, true].map(|inside| hull_pipeline(p, &pipeline_cache, &key, inside));
                pipelines.ids.insert(key, ids);
                ids
            }
        };
        let key = (target.main_texture_format(), msaa.samples());
        let composite = match pipelines.composites.get(&key) {
            Some(ids) => *ids,
            None => {
                let p = &*pipelines;
                let ids = [false, true].map(|d| composite_pipeline(p, &pipeline_cache, key, d));
                pipelines.composites.insert(key, ids);
                ids
            }
        };
        commands.entity(entity).insert(ViewCloudPipelines(ids, composite));
    }
}

/// The cloud textures of each view (a reduced resolution with a resolution scale above 1).
fn prepare_cloud_targets(
    mut commands: Commands,
    views: Query<(Entity, &ExtractedView), With<CloudCamera>>,
    frame: Res<CloudFrame>,
    mut cache: ResMut<TextureCache>,
    render_device: Res<RenderDevice>,
) {
    let scale = frame.resolution_scale.max(1);
    for (entity, view) in &views {
        let size = ((view.viewport.zw() + (scale - 1)) / scale).max(UVec2::ONE);
        let mut texture = |label, format| {
            cache.get(
                &render_device,
                TextureDescriptor {
                    label: Some(label),
                    size: Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
            )
        };
        let target = ViewCloudTarget(
            texture("cloud_colour", CLOUD_FORMAT),
            texture("cloud_distance", DISTANCE_FORMAT),
        );
        commands.entity(entity).insert(target);
    }
}

fn prepare_cloud_buffers(
    frame: Res<CloudFrame>,
    mut buffers: ResMut<CloudBuffers>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
) {
    if frame.volumes.is_empty() {
        return;
    }
    buffers.globals.set(frame.globals);
    buffers.globals.write_buffer(&render_device, &render_queue);
    match &mut buffers.data {
        CloudData::Storage(volumes) => {
            volumes.set(frame.volumes.clone());
            volumes.write_buffer(&render_device, &render_queue);
        }
        CloudData::Texture(texture, _) => {
            let mut texels: Vec<[u32; 4]> = frame.volumes.iter().flat_map(|v| v.words()).collect();
            // In whole rows.
            let rows = (texels.len() as u32).div_ceil(CLOUD_DATA_WIDTH);
            texels.resize((rows * CLOUD_DATA_WIDTH) as usize, [0; 4]);
            let bytes: Vec<u8> = texels.iter().flatten().flat_map(|w| w.to_ne_bytes()).collect();
            render_queue.write_texture(
                texture.as_image_copy(),
                &bytes,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(CLOUD_DATA_WIDTH * 16),
                    rows_per_image: None,
                },
                Extent3d { width: CLOUD_DATA_WIDTH, height: rows, depth_or_array_layers: 1 },
            );
        }
    }
}

/// The baked shapes, their light and the noise on the GPU.
#[derive(Resource)]
struct CloudTextures {
    shape: TextureView,
    light: Texture,
    light_view: TextureView,
    noise: TextureView,
    /// Which bake of the light each of its slots holds.
    lit: [u32; LIGHTS],
}

fn prepare_cloud_textures(
    mut commands: Commands,
    frame: Res<CloudFrame>,
    textures: Option<ResMut<CloudTextures>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    if frame.volumes.is_empty() {
        return;
    }
    let slot_size =
        Extent3d { width: SLOT as u32, height: SLOT as u32, depth_or_array_layers: SLOT as u32 };
    let write_slot = |texture: &Texture, (x, y, z): (u32, u32, u32), texel: u32, data: &[u8]| {
        queue.write_texture(
            TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: Origin3d { x, y, z },
                aspect: TextureAspect::All,
            },
            data,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SLOT as u32 * texel),
                rows_per_image: Some(SLOT as u32),
            },
            slot_size,
        );
    };
    let mut fresh;
    let (textures, uploads) = match textures {
        Some(t) => (t.into_inner(), library::LIGHT_UPLOADS),
        None => {
            let (Some(shapes), Some(noise)) = (library::get(), noise::get()) else { return };
            let make = |label, size: Extent3d, mips: u32, format| {
                device.create_texture(&TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: mips,
                    sample_count: 1,
                    dimension: TextureDimension::D3,
                    format,
                    usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                    view_formats: &[],
                })
            };
            let atlas = Extent3d {
                width: (library::COLUMNS * SLOT) as u32,
                height: (library::ROWS * SLOT) as u32,
                depth_or_array_layers: SLOT as u32,
            };
            let lights =
                Extent3d { depth_or_array_layers: (library::TURNS * SLOT) as u32, ..atlas };
            let shape = make("cloud_shapes", atlas, 1, TextureFormat::Rgba8Unorm);
            for slot in 0..SLOTS {
                let (x, y) = library::corner(slot);
                write_slot(&shape, (x, y, 0), 4, shapes.shape(slot));
            }
            let light = make("cloud_light", lights, 1, TextureFormat::R8Unorm);
            let n = noise::SHAPE as u32;
            let cube = |n: u32| Extent3d { width: n, height: n, depth_or_array_layers: n };
            let mips = noise::mips(&noise.shape, noise::SHAPE);
            let texture =
                make("cloud_noise", cube(n), 1 + mips.len() as u32, TextureFormat::Rgba8Unorm);
            for (level, data) in std::iter::once(&noise.shape).chain(&mips).enumerate() {
                let n = n >> level;
                queue.write_texture(
                    TexelCopyTextureInfo { mip_level: level as u32, ..texture.as_image_copy() },
                    data,
                    TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * n),
                        rows_per_image: Some(n),
                    },
                    cube(n),
                );
            }
            let view = |t: &Texture| t.create_view(&TextureViewDescriptor::default());
            fresh = CloudTextures {
                shape: view(&shape),
                light_view: view(&light),
                light,
                noise: view(&texture),
                lit: [0; LIGHTS],
            };
            (&mut fresh, LIGHTS)
        }
    };
    let mut left = uploads;
    for (slot, light) in frame.light.slots.iter().enumerate() {
        if let Some((generation, texels)) = light
            && left > 0
            && textures.lit[slot] != *generation
        {
            write_slot(&textures.light, library::light_corner(slot), 1, texels);
            textures.lit[slot] = *generation;
            left -= 1;
        }
    }
    if uploads == LIGHTS {
        let CloudTextures { shape, light, light_view, noise, lit } = textures;
        commands.insert_resource(CloudTextures {
            shape: shape.clone(),
            light: light.clone(),
            light_view: light_view.clone(),
            noise: noise.clone(),
            lit: *lit,
        });
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_cloud_hulls(
    view: ViewQuery<(
        &ExtractedCamera,
        &ViewTarget,
        &ViewDepthTexture,
        &ViewUniformOffset,
        &ViewCloudPipelines,
        &Msaa,
        &ViewCloudTarget,
    )>,
    frame: Res<CloudFrame>,
    pipelines: Option<Res<CloudPipelines>>,
    buffers: Option<Res<CloudBuffers>>,
    textures: Option<Res<CloudTextures>>,
    pipeline_cache: Res<PipelineCache>,
    view_uniforms: Res<ViewUniforms>,
    mut ctx: RenderContext,
) {
    let (Some(pipelines), Some(buffers), Some(textures)) = (pipelines, buffers, textures) else {
        return;
    };
    if frame.volumes.is_empty() {
        return;
    }
    let (camera, target, depth, view_offset, ids, msaa, clouds) = view.into_inner();
    let mut hulls = [None; 2];
    for (hull, id) in hulls.iter_mut().zip(ids.0) {
        *hull = pipeline_cache.get_render_pipeline(id);
        if hull.is_none() {
            return;
        }
    }
    let (Some(composite), Some(depth_write)) = (
        pipeline_cache.get_render_pipeline(ids.1[0]),
        pipeline_cache.get_render_pipeline(ids.1[1]),
    ) else {
        return;
    };
    let (Some(view_binding), Some(globals)) =
        (view_uniforms.uniforms.binding(), buffers.globals.binding())
    else {
        return;
    };

    // March into the cloud textures (the scene's depth is read here).
    let layout =
        pipeline_cache.get_bind_group_layout(&pipelines.layouts[(msaa.samples() > 1) as usize]);
    let entries = (depth.view(), view_binding.clone(), globals.clone());
    let shapes = (&textures.shape, &textures.light_view, &textures.noise);
    let bind_group = match &buffers.data {
        CloudData::Storage(volumes) => {
            let Some(volumes) = volumes.binding() else { return };
            ctx.render_device().create_bind_group(
                "cloud_hull_bind_group",
                &layout,
                &BindGroupEntries::sequential((
                    entries.0,
                    entries.1,
                    entries.2,
                    volumes,
                    shapes.0,
                    shapes.1,
                    shapes.2,
                    &pipelines.smooth,
                )),
            )
        }
        CloudData::Texture(_, view) => ctx.render_device().create_bind_group(
            "cloud_hull_bind_group",
            &layout,
            &BindGroupEntries::sequential((
                entries.0,
                entries.1,
                entries.2,
                view,
                shapes.0,
                shapes.1,
                shapes.2,
                &pipelines.smooth,
                &pipelines.nearest,
            )),
        ),
    };
    let cleared = |view, clear| RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations { load: LoadOp::Clear(clear), store: StoreOp::Store },
    };
    let no_cloud = LinearRgba::gray(NO_CLOUD).into();
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("cloud_hull_pass"),
        color_attachments: &[
            Some(cleared(&clouds.0.default_view, LinearRgba::NONE.into())),
            Some(cleared(&clouds.1.default_view, no_cloud)),
        ][..if pipelines.webgl2 { 1 } else { 2 }],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_bind_group(0, &bind_group, &[view_offset.offset]);
    for (batch, range) in frame.batches.iter().enumerate() {
        if range.y == 0 {
            continue;
        }
        pass.set_render_pipeline(hulls[batch].unwrap());
        pass.draw(0..36, range.x..(range.x + range.y));
    }
    drop(pass);

    // Over the view, then into its depth buffer: transparent geometry behind the clouds (light
    // dots, smoke) is hidden by them.
    let bind_group = ctx.render_device().create_bind_group(
        "cloud_composite_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipelines.composite_layout),
        &BindGroupEntries::sequential((
            &clouds.0.default_view,
            if frame.dither { &pipelines.nearest } else { &pipelines.linear },
            view_binding,
            globals,
            &clouds.1.default_view,
        )),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("cloud_composite_pass"),
        color_attachments: &[Some(target.get_color_attachment())],
        depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    if let Some(viewport) = camera.viewport.as_ref() {
        pass.set_camera_viewport(viewport);
    }
    pass.set_bind_group(0, &bind_group, &[view_offset.offset]);
    pass.set_render_pipeline(composite);
    pass.set_blend_constant(LinearRgba::new(0.0, 0.0, 0.0, frame.alpha));
    pass.draw(0..3, 0..1);
    if !pipelines.webgl2 {
        pass.set_render_pipeline(depth_write);
        pass.draw(0..3, 0..1);
    }
}
