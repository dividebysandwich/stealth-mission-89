//! Fire and smoke of explosions ([`Blasts`], filled by the application): each blast's box
//! rasterised, a march through its lobes in it (shaders/blast.wgsl).
//!
//! Drawn for every view with a [`BlastCamera`] after the clouds, whichever way those are drawn,
//! and before the transparent pass. As the clouds' ([`crate::render`]): the scene's depth ends
//! the march, a smaller texture per view is upsampled over it (from the texels of about the
//! pixel's own depth, so that trees stand cleanly before the smoke), and the distance at which a
//! blast turns opaque goes into the view's depth.

use std::collections::HashMap;

use bevy::{
    asset::load_embedded_asset,
    core_pipeline::{
        Core3dSystems, FullscreenShader,
        core_3d::{CORE_3D_DEPTH_FORMAT, main_opaque_pass_3d, main_transparent_pass_3d},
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
                sampler, texture_2d, texture_3d, texture_depth_2d, texture_depth_2d_multisampled,
                uniform_buffer,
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
    render::{CloudShading, PREMULTIPLIED_OVER, storage_buffers},
};

/// Lobes of a blast at most, and blasts marched at once.
pub const LOBES: usize = 12;
pub const MAX_BLASTS: usize = 12;

/// A camera that draws the marched blasts.
#[derive(Component, Clone, Copy, Default, ExtractComponent, PartialEq, Debug)]
pub enum BlastCamera {
    /// An eye: through the goggles' circle where there is one (`CloudShading::goggles`).
    #[default]
    Eye,
    /// A camera's picture.
    Picture,
    /// A thermal picture: fire white, smoke grey.
    Flir,
}

/// One lobe of a blast: a ball of fire and smoke turning in itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlastLobe {
    /// Its middle (render world) and radius.
    pub centre: Vec3,
    pub radius: f32,
    pub turn: Quat,
    /// 1 burning (more: white hot) .. 0 smoke.
    pub heat: f32,
    pub seed: f32,
}

/// A blast to march (render world, metres).
#[derive(Clone, Copy, Debug)]
pub struct BlastVolume {
    pub lobes: [BlastLobe; LOBES],
    /// Lobes in use.
    pub count: u32,
    /// The cloud's axis at its middle's height, and the place it went off at.
    pub centre: Vec3,
    pub foot: Vec3,
    /// The fireball's radius.
    pub size: f32,
    /// Nothing is drawn below this height.
    pub ground: f32,
    /// How much of it is left, 1..0.
    pub fade: f32,
    pub seed: f32,
    pub age: f32,
    /// The dust stem's radius, the height of its top and its density.
    pub stem: f32,
    pub stem_top: f32,
    pub stem_density: f32,
    /// The spray's radius on the water, its crown's height and its density.
    pub surge: f32,
    pub crown: f32,
    pub surge_density: f32,
}

/// How finely the blasts are marched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlastLevel {
    pub steps: u32,
    /// View pixels per marched pixel along each axis.
    pub scale: u32,
    /// Lobes at most.
    pub lobes: usize,
    /// Blasts at most.
    pub blasts: usize,
    /// The billows' own shade (a density towards the sun).
    pub relief: bool,
    /// A second, finer noise.
    pub fine: bool,
}

/// The blasts of this frame, and how to draw them. The application keeps it filled; `level` is
/// set as long as blasts could come (the noise and the pipelines are made ahead).
#[derive(Resource, Clone, Default, ExtractResource)]
pub struct Blasts {
    pub volumes: Vec<BlastVolume>,
    pub level: Option<BlastLevel>,
    /// The goggles see the whole view: their gain's daylight 0..1 (the clouds' ramp comes as
    /// they show it, the fire is shown through them here).
    pub goggles: Option<f32>,
    /// From [`CloudShading`] (`gather`).
    shading: BlastShading,
}

/// The blasts of a frame packed for a renderer of the application's own ([`Blasts::packed`]).
#[derive(Clone, Debug)]
pub struct PackedBlasts {
    pub level: BlastLevel,
    /// A uniform block (std140): the shading's nine `vec4`, then the blasts' (blast.wgsl's
    /// `Shading` and `Blast`), [`MAX_BLASTS`] of them.
    pub data: Vec<f32>,
    /// The boxes of the blasts there are, far to near.
    pub boxes: Vec<(Vec3, Vec3)>,
    /// `CloudShading::goggles`.
    pub goggles: Vec4,
}

impl Blasts {
    /// The blasts as a uniform block; None: none can come (`level`). With no blast in it the
    /// block is all zeros.
    pub fn packed(&self) -> Option<PackedBlasts> {
        let level = self.level?;
        let s = &self.shading;
        let mut data: Vec<Vec4> =
            vec![s.sun, s.params, s.sun_color, s.haze, s.above, s.below, s.flash, s.fog, s.goggles];
        let mut boxes = Vec::new();
        for i in 0..MAX_BLASTS {
            let b = self.volumes.get(i).map(GpuBlast::new).unwrap_or_default();
            if i < self.volumes.len() {
                boxes.push((b.box_min.truncate(), b.box_max.truncate()));
            }
            data.extend([b.box_min, b.box_max, b.centre, b.foot, b.misc, b.stem, b.surge]);
            data.extend(b.lobes.iter().flat_map(|l| [l.centre, l.turn, l.fire]));
        }
        Some(PackedBlasts {
            level,
            data: data.iter().flat_map(|v| v.to_array()).collect(),
            boxes,
            goggles: s.goggles,
        })
    }
}

#[derive(Clone, Copy, Default, ShaderType)]
struct BlastShading {
    /// Direction to the sun, haze distance.
    sun: Vec4,
    /// Resolution scale, height of the haze's top, the goggles over the whole view (0: none,
    /// else 1 + daylight).
    params: Vec4,
    /// The sunlit side's colour and warmth.
    sun_color: Vec4,
    /// The clouds' ramp at 0 (haze), 3 (sky above) and 12 (shade below).
    haze: Vec4,
    above: Vec4,
    below: Vec4,
    /// Lightning, and the fog inside a cloud.
    flash: Vec4,
    fog: Vec4,
    /// `CloudShading::goggles`.
    goggles: Vec4,
}

#[derive(Clone, Copy, Default, ShaderType)]
struct GpuLobe {
    centre: Vec4,
    turn: Vec4,
    /// Heat, seed.
    fire: Vec4,
}

#[derive(Clone, Copy, Default, ShaderType)]
struct GpuBlast {
    /// The box, the ground's height (min.w) and the seed (max.w).
    box_min: Vec4,
    box_max: Vec4,
    /// The axis and the fireball's radius.
    centre: Vec4,
    /// The place it went off at, and its age.
    foot: Vec4,
    /// Lobes, how much is left.
    misc: Vec4,
    /// Radius, top, density.
    stem: Vec4,
    /// Radius, crown, density.
    surge: Vec4,
    lobes: [GpuLobe; LOBES],
}

#[derive(Clone, Copy, ShaderType)]
struct GpuBlasts {
    blasts: [GpuBlast; MAX_BLASTS],
}

/// How far the billows stand out of a lobe (its radii).
const BILLOWS: f32 = 1.32;

impl GpuBlast {
    fn new(b: &BlastVolume) -> Self {
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        let mut grow = |c: Vec3, r: Vec3| {
            lo = lo.min(c - r);
            hi = hi.max(c + r);
        };
        let mut lobes = [GpuLobe::default(); LOBES];
        for (g, l) in lobes.iter_mut().zip(&b.lobes).take(b.count as usize) {
            grow(l.centre, Vec3::splat(l.radius * BILLOWS));
            *g = GpuLobe {
                centre: l.centre.extend(l.radius),
                turn: Vec4::from(l.turn),
                fire: Vec4::new(l.heat, l.seed, 0.0, 0.0),
            };
        }
        if b.stem_density > 0.0 {
            grow(b.foot, Vec3::splat(2.5 * b.stem));
        }
        if b.surge_density > 0.0 {
            grow(b.foot, Vec3::new(1.15 * b.surge, 1.7 * b.crown, 1.15 * b.surge));
        }
        lo.y = lo.y.max(b.ground);
        GpuBlast {
            box_min: lo.extend(b.ground),
            box_max: hi.extend(b.seed),
            centre: b.centre.extend(b.size),
            foot: b.foot.extend(b.age),
            misc: Vec4::new(b.count as f32, b.fade, 0.0, 0.0),
            stem: Vec4::new(b.stem, b.stem_top, b.stem_density, 0.0),
            surge: Vec4::new(b.surge, b.crown, b.surge_density, 0.0),
            lobes,
        }
    }
}

pub(crate) fn build(app: &mut App) {
    app.init_resource::<Blasts>()
        .add_plugins((
            ExtractComponentPlugin::<BlastCamera>::default(),
            ExtractResourcePlugin::<Blasts>::default(),
        ))
        .add_observer(depth_readable)
        .add_systems(PostUpdate, gather.in_set(crate::CloudSystems));
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .init_resource::<BlastBuffers>()
        .add_systems(RenderStartup, init)
        .add_systems(
            Render,
            (
                (prepare_buffers, prepare_noise).in_set(RenderSystems::PrepareResources),
                prepare_views.in_set(RenderSystems::PrepareResources),
            ),
        )
        .add_systems(
            Core3d,
            draw.after(main_opaque_pass_3d)
                .after(crate::CloudPass)
                .before(main_transparent_pass_3d)
                .in_set(Core3dSystems::MainPass),
        );
}

/// The march reads the view's depth: from the very frame the camera is marked, as a texture
/// without the usage stops the application (a system could run before the marking).
fn depth_readable(marked: On<Add, BlastCamera>, mut cameras: Query<&mut Camera3d>) {
    let Ok(mut c) = cameras.get_mut(marked.entity) else { return };
    let usages = TextureUsages::from(c.depth_texture_usages)
        | TextureUsages::TEXTURE_BINDING
        | TextureUsages::RENDER_ATTACHMENT;
    c.depth_texture_usages = usages.into();
}

fn gather(mut blasts: ResMut<Blasts>, s: Res<CloudShading>) {
    let Some(level) = blasts.level else { return };
    noise::start();
    if blasts.volumes.is_empty() {
        return;
    }
    let goggles = blasts.goggles.map_or(0.0, |d| 1.0 + d);
    blasts.shading = BlastShading {
        sun: s.sun_dir.normalize_or(Vec3::Y).extend(s.haze_distance),
        params: Vec4::new(level.scale.max(1) as f32, s.haze_top, goggles, 0.0),
        sun_color: s.sun_color,
        haze: s.ramp[0],
        above: s.ramp[3],
        below: s.ramp[12],
        flash: s.flash.extend(0.0),
        fog: s.fog,
        goggles: s.goggles,
    };
}

const COLOUR_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// View depths (view units): where a blast starts, where it is opaque, the scene the march
/// ended at.
const DEPTHS_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// Nothing there (the largest half float).
const NONE: f32 = 65504.0;

const NEAREST: BlendState = {
    let min = BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Min,
    };
    BlendState { color: min, alpha: min }
};

#[derive(Resource)]
struct BlastPipelines {
    /// Single sampled and multisampled depth.
    march_layouts: [BindGroupLayoutDescriptor; 2],
    composite_layouts: [BindGroupLayoutDescriptor; 2],
    depth_layout: BindGroupLayoutDescriptor,
    march_shader: Handle<Shader>,
    composite_shader: Handle<Shader>,
    fullscreen: FullscreenShader,
    webgl2: bool,
    march: HashMap<(bool, BlastLevel), CachedRenderPipelineId>,
    /// By the view's format and samples: colour, then depth.
    composite: HashMap<(TextureFormat, u32), Composite>,
    repeat: Sampler,
    linear: Sampler,
    nearest: Sampler,
}

#[derive(Resource, Default)]
struct BlastBuffers {
    blasts: UniformBuffer<GpuBlasts>,
    shading: UniformBuffer<BlastShading>,
    looks: DynamicUniformBuffer<Vec4>,
}

impl Default for GpuBlasts {
    fn default() -> Self {
        GpuBlasts { blasts: [GpuBlast::default(); MAX_BLASTS] }
    }
}

#[derive(Resource)]
struct BlastNoise(TextureView);

/// The colour's pipeline and the depth's (none on WebGL2).
type Composite = (CachedRenderPipelineId, Option<CachedRenderPipelineId>);

#[derive(Component)]
struct ViewBlasts {
    march: CachedRenderPipelineId,
    composite: Composite,
    look: u32,
    /// Colour and depths, while there are blasts.
    textures: Option<(CachedTexture, CachedTexture)>,
}

fn init(
    mut commands: Commands,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    device: Res<RenderDevice>,
) {
    let webgl2 = !storage_buffers(&device);
    let depth = |ms: bool| {
        if ms {
            texture_depth_2d_multisampled()
        } else if webgl2 {
            texture_2d(TextureSampleType::Float { filterable: false })
        } else {
            texture_depth_2d()
        }
    };
    let march = |label: &'static str, ms: bool| {
        BindGroupLayoutDescriptor::new(
            label,
            &BindGroupLayoutEntries::sequential(
                ShaderStages::VERTEX_FRAGMENT,
                (
                    depth(ms),
                    uniform_buffer::<ViewUniform>(true),
                    uniform_buffer::<BlastShading>(false),
                    uniform_buffer::<GpuBlasts>(false),
                    uniform_buffer::<Vec4>(true),
                    texture_3d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    sampler(SamplerBindingType::NonFiltering),
                ),
            ),
        )
    };
    let composite = |label: &'static str, ms: bool| {
        BindGroupLayoutDescriptor::new(
            label,
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    texture_2d(TextureSampleType::Float { filterable: false }),
                    uniform_buffer::<ViewUniform>(true),
                    uniform_buffer::<BlastShading>(false),
                    uniform_buffer::<Vec4>(true),
                    depth(ms),
                    sampler(SamplerBindingType::NonFiltering),
                ),
            ),
        )
    };
    let make = |label, address: AddressMode, filter: FilterMode| {
        device.create_sampler(&SamplerDescriptor {
            label: Some(label),
            address_mode_u: address,
            address_mode_v: address,
            address_mode_w: address,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: if filter == FilterMode::Linear {
                MipmapFilterMode::Linear
            } else {
                MipmapFilterMode::Nearest
            },
            ..default()
        })
    };
    commands.insert_resource(BlastPipelines {
        march_layouts: [march("blast_march", false), march("blast_march_msaa", true)],
        composite_layouts: [
            composite("blast_composite", false),
            composite("blast_composite_msaa", true),
        ],
        depth_layout: BindGroupLayoutDescriptor::new(
            "blast_depth",
            &BindGroupLayoutEntries::with_indices(
                ShaderStages::FRAGMENT,
                (
                    (2, texture_2d(TextureSampleType::Float { filterable: false })),
                    (3, uniform_buffer::<ViewUniform>(true)),
                    (4, uniform_buffer::<BlastShading>(false)),
                ),
            ),
        ),
        march_shader: load_embedded_asset!(assets.as_ref(), "shaders/blast.wgsl"),
        composite_shader: load_embedded_asset!(assets.as_ref(), "shaders/blast_composite.wgsl"),
        fullscreen: fullscreen.clone(),
        webgl2,
        march: HashMap::new(),
        composite: HashMap::new(),
        repeat: make("blast_noise", AddressMode::Repeat, FilterMode::Linear),
        linear: make("blast_linear", AddressMode::ClampToEdge, FilterMode::Linear),
        nearest: make("blast_nearest", AddressMode::ClampToEdge, FilterMode::Nearest),
    });
}

fn prepare_buffers(
    blasts: Res<Blasts>,
    mut buffers: ResMut<BlastBuffers>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    if blasts.volumes.is_empty() {
        return;
    }
    let mut all = GpuBlasts::default();
    for (g, b) in all.blasts.iter_mut().zip(&blasts.volumes) {
        *g = GpuBlast::new(b);
    }
    buffers.blasts.set(all);
    buffers.blasts.write_buffer(&device, &queue);
    buffers.shading.set(blasts.shading);
    buffers.shading.write_buffer(&device, &queue);
}

/// The clouds' shape noise, half its size: made ahead of the first blast.
fn prepare_noise(
    mut commands: Commands,
    blasts: Res<Blasts>,
    there: Option<Res<BlastNoise>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    if blasts.level.is_none() || there.is_some() {
        return;
    }
    let Some(set) = noise::get() else { return };
    let mut levels = noise::mips(&set.shape, noise::SHAPE);
    let mut n = noise::SHAPE / 2;
    if n < 64 {
        levels.insert(0, set.shape.clone());
        n = noise::SHAPE;
    }
    let cube =
        |n: usize| Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: n as u32 };
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("blast_noise"),
        size: cube(n),
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: TextureDimension::D3,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (level, data) in levels.iter().enumerate() {
        let n = n >> level;
        queue.write_texture(
            TexelCopyTextureInfo { mip_level: level as u32, ..texture.as_image_copy() },
            data,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * n as u32),
                rows_per_image: Some(n as u32),
            },
            cube(n),
        );
    }
    commands.insert_resource(BlastNoise(texture.create_view(&TextureViewDescriptor::default())));
}

fn queue_march(
    p: &BlastPipelines,
    cache: &PipelineCache,
    ms: bool,
    level: &BlastLevel,
) -> CachedRenderPipelineId {
    let mut defs: Vec<ShaderDefVal> = vec![
        ShaderDefVal::Int("MARCH_STEPS".into(), level.steps as i32),
        ShaderDefVal::Int("RES_SCALE".into(), level.scale.max(1) as i32),
        ShaderDefVal::UInt("LOBES".into(), LOBES as u32),
        ShaderDefVal::UInt("MAX_BLASTS".into(), MAX_BLASTS as u32),
    ];
    for (on, name) in
        [(ms, "MULTISAMPLED"), (p.webgl2, "WEBGL2"), (level.relief, "RELIEF"), (level.fine, "FINE")]
    {
        if on {
            defs.push(name.into());
        }
    }
    let targets = [
        Some(ColorTargetState {
            format: COLOUR_FORMAT,
            blend: Some(PREMULTIPLIED_OVER),
            write_mask: ColorWrites::ALL,
        }),
        Some(ColorTargetState {
            format: DEPTHS_FORMAT,
            blend: Some(NEAREST),
            write_mask: ColorWrites::ALL,
        }),
    ];
    cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("blast_march".into()),
        layout: vec![p.march_layouts[ms as usize].clone()],
        vertex: VertexState {
            shader: p.march_shader.clone(),
            shader_defs: defs.clone(),
            buffers: vec![],
            ..default()
        },
        // The box's far side: there from outside and from inside it.
        primitive: PrimitiveState { cull_mode: Some(Face::Front), ..default() },
        fragment: Some(FragmentState {
            shader: p.march_shader.clone(),
            shader_defs: defs,
            targets: targets[..if p.webgl2 { 1 } else { 2 }].to_vec(),
            ..default()
        }),
        ..default()
    })
}

/// Over the view (reading its depth), then the depth of what is opaque into it.
fn queue_composite(
    p: &BlastPipelines,
    cache: &PipelineCache,
    (format, samples): (TextureFormat, u32),
    depth: bool,
) -> CachedRenderPipelineId {
    let ms = samples > 1;
    let mut defs: Vec<ShaderDefVal> = Vec::new();
    for (on, name) in [(p.webgl2, "WEBGL2"), (ms, "MULTISAMPLED")] {
        if on {
            defs.push(name.into());
        }
    }
    let layout = if depth { &p.depth_layout } else { &p.composite_layouts[ms as usize] };
    cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some(if depth { "blast_depth" } else { "blast_composite" }.into()),
        layout: vec![layout.clone()],
        vertex: p.fullscreen.to_vertex_state(),
        depth_stencil: depth.then(|| DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: default(),
            bias: default(),
        }),
        multisample: MultisampleState { count: samples, ..default() },
        fragment: Some(FragmentState {
            shader: p.composite_shader.clone(),
            shader_defs: defs,
            entry_point: Some(if depth { "depth" } else { "fragment" }.into()),
            targets: vec![Some(ColorTargetState {
                format,
                blend: Some(PREMULTIPLIED_OVER),
                write_mask: if depth { ColorWrites::empty() } else { ColorWrites::ALL },
            })],
            ..default()
        }),
        ..default()
    })
}

#[allow(clippy::too_many_arguments)]
fn prepare_views(
    mut commands: Commands,
    views: Query<(Entity, &ExtractedView, &ViewTarget, &Msaa, &BlastCamera)>,
    blasts: Res<Blasts>,
    p: Option<ResMut<BlastPipelines>>,
    mut buffers: ResMut<BlastBuffers>,
    pipeline_cache: Res<PipelineCache>,
    mut textures: ResMut<TextureCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let (Some(mut p), Some(level)) = (p, blasts.level) else { return };
    buffers.looks.clear();
    for (entity, view, target, msaa, camera) in &views {
        let ms = msaa.samples() > 1;
        let march = match p.march.get(&(ms, level)) {
            Some(id) => *id,
            None => {
                let id = queue_march(&p, &pipeline_cache, ms, &level);
                p.march.insert((ms, level), id);
                id
            }
        };
        let key = (target.main_texture_format(), msaa.samples());
        let composite = match p.composite.get(&key) {
            Some(ids) => *ids,
            None => {
                let depth = !p.webgl2;
                let ids = (
                    queue_composite(&p, &pipeline_cache, key, false),
                    depth.then(|| queue_composite(&p, &pipeline_cache, key, true)),
                );
                p.composite.insert(key, ids);
                ids
            }
        };
        let look = match camera {
            BlastCamera::Eye => 0.0,
            BlastCamera::Picture => 1.0,
            BlastCamera::Flir => 2.0,
        };
        let look = buffers.looks.push(&Vec4::new(look, 0.0, 0.0, 0.0));
        let scale = level.scale.max(1);
        let size = ((view.viewport.zw() + (scale - 1)) / scale).max(UVec2::ONE);
        let mut texture = |label, format| {
            textures.get(
                &device,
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
        let textures = (!blasts.volumes.is_empty()).then(|| {
            (texture("blast_colour", COLOUR_FORMAT), texture("blast_depths", DEPTHS_FORMAT))
        });
        commands.entity(entity).insert(ViewBlasts { march, composite, look, textures });
    }
    buffers.looks.write_buffer(&device, &queue);
}

#[allow(clippy::too_many_arguments)]
fn draw(
    view: ViewQuery<(
        &ExtractedCamera,
        &ViewTarget,
        &ViewDepthTexture,
        &ViewUniformOffset,
        &ViewBlasts,
        &Msaa,
    )>,
    blasts: Res<Blasts>,
    p: Option<Res<BlastPipelines>>,
    buffers: Res<BlastBuffers>,
    noise: Option<Res<BlastNoise>>,
    pipeline_cache: Res<PipelineCache>,
    view_uniforms: Res<ViewUniforms>,
    mut ctx: RenderContext,
) {
    let (Some(p), Some(noise)) = (p, noise) else { return };
    if blasts.level.is_none() || blasts.volumes.is_empty() {
        return;
    }
    let (camera, target, depth, view_offset, blast, msaa) = view.into_inner();
    let Some((colour, depths)) = &blast.textures else { return };
    let get = |id| pipeline_cache.get_render_pipeline(id);
    let (Some(march), Some(composite)) = (get(blast.march), get(blast.composite.0)) else {
        return;
    };
    // (WebGL2 can't blend the depths differently from the colour: none known there.)
    let depth_write = blast.composite.1.and_then(get);
    if depth_write.is_none() && !p.webgl2 {
        return;
    }
    let (Some(view_binding), Some(shading), Some(data), Some(looks)) = (
        view_uniforms.uniforms.binding(),
        buffers.shading.binding(),
        buffers.blasts.binding(),
        buffers.looks.binding(),
    ) else {
        return;
    };
    let ms = (msaa.samples() > 1) as usize;
    let device = ctx.render_device().clone();
    let bind_group = device.create_bind_group(
        "blast_march",
        &pipeline_cache.get_bind_group_layout(&p.march_layouts[ms]),
        &BindGroupEntries::sequential((
            depth.view(),
            view_binding.clone(),
            shading.clone(),
            data,
            looks.clone(),
            &noise.0,
            &p.repeat,
            &p.nearest,
        )),
    );
    let cleared = |view, clear| RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations { load: LoadOp::Clear(clear), store: StoreOp::Store },
    };
    {
        let far = Color::from(LinearRgba::new(NONE, NONE, NONE, NONE)).to_linear().into();
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("blast_march"),
            color_attachments: &[
                Some(cleared(&colour.default_view, LinearRgba::NONE.into())),
                Some(cleared(&depths.default_view, far)),
            ][..if p.webgl2 { 1 } else { 2 }],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_render_pipeline(march);
        pass.set_bind_group(0, &bind_group, &[view_offset.offset, blast.look]);
        pass.draw(0..36, 0..blasts.volumes.len().min(MAX_BLASTS) as u32);
    }
    let bind_group = device.create_bind_group(
        "blast_composite",
        &pipeline_cache.get_bind_group_layout(&p.composite_layouts[ms]),
        &BindGroupEntries::sequential((
            &colour.default_view,
            &p.linear,
            &depths.default_view,
            view_binding.clone(),
            shading.clone(),
            looks,
            depth.view(),
            &p.nearest,
        )),
    );
    {
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("blast_composite"),
            color_attachments: &[Some(target.get_color_attachment())],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if let Some(viewport) = camera.viewport.as_ref() {
            pass.set_camera_viewport(viewport);
        }
        pass.set_bind_group(0, &bind_group, &[view_offset.offset, blast.look]);
        pass.set_render_pipeline(composite);
        pass.draw(0..3, 0..1);
    }
    let Some(depth_write) = depth_write else { return };
    let bind_group = device.create_bind_group(
        "blast_depth",
        &pipeline_cache.get_bind_group_layout(&p.depth_layout),
        &BindGroupEntries::with_indices((
            (2, &depths.default_view),
            (3, view_binding),
            (4, shading),
        )),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("blast_depth"),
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
    pass.set_render_pipeline(depth_write);
    pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blasts_fit_a_webgl2_uniform_buffer() {
        assert!(GpuBlasts::min_size().get() <= 16 * 1024, "{}", GpuBlasts::min_size());
    }

    /// A camera marked at the end of a frame has a readable depth in that same frame (one
    /// without stopped the game when recon photos began while a blast burned).
    #[test]
    fn a_marked_cameras_depth_is_readable_at_once() {
        fn mark(mut commands: Commands, cams: Query<Entity, Added<Camera3d>>) {
            for e in &cams {
                commands.entity(e).insert(BlastCamera::Picture);
            }
        }
        let mut app = App::new();
        build(&mut app);
        app.init_resource::<CloudShading>().add_systems(Last, mark);
        let cam = app.world_mut().spawn(Camera3d::default()).id();
        app.update();
        let usages = app.world().get::<Camera3d>(cam).unwrap().depth_texture_usages;
        assert!(TextureUsages::from(usages).contains(TextureUsages::TEXTURE_BINDING));
    }
}
