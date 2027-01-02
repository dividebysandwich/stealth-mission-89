//! The clouds one by one: each [`CloudVolume`]'s box rasterised, a march through its baked shape
//! ([`crate::library`]) in it.
//!
//! Drawn for every view with a [`CloudCamera`] (both eyes in VR) between the opaque and the
//! transparent pass, into the view's (multisampled) colour target: opaque geometry clips the
//! march through the depth buffer, transparent geometry (glass, smoke, lights) is drawn over the
//! clouds afterwards. The march goes into a texture per view (smaller with a resolution scale
//! above 1) with the distance at which the clouds turn opaque; it is upsampled over the view
//! (along the scene's edges from the same side only, scene_edge.wgsl) and that distance written
//! into the view's depth, so transparent geometry behind the clouds is hidden.
//!
//! The hulls are marched near to far, each under those before it, and between them the pixels
//! already opaque are marked (cloud_mask.wgsl) so that the clouds behind are not marched there.
//! The nearest ones are marched at half that resolution first: where their picture is smooth it
//! is taken over (cloud_refine.wgsl), only the rest is marched again.

use std::collections::HashMap;

use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    camera::{
        primitives::{Aabb, Frustum},
        visibility::VisibilitySystems,
    },
    core_pipeline::{
        Core3dSystems, FullscreenShader,
        core_3d::CORE_3D_DEPTH_FORMAT,
        core_3d::{main_opaque_pass_3d, main_transparent_pass_3d},
        schedule::Core3d,
    },
    math::Affine3A,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        diagnostic::RecordDiagnostics,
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

/// On a [`CloudCamera`] whose own view isn't the one drawn from it (a headset's, where the head
/// turns on its own): no cloud is then left out for standing outside the view.
#[derive(Component, Clone, Copy, Default)]
pub struct ViewElsewhere;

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
    /// Slot, camera inside, 1 for a storm cell with its anvil and `Form::texture` times 2, which
    /// way round (`library::turned`).
    pub misc: UVec4,
    /// Fill, darken, world units per unit of the stored distance, noise offset.
    pub fill: Vec4,
    /// The clouds standing in its sun: centre and strength, half axes, for each. With the half
    /// axes how far the cloud's top leans over (x, then z), or `library::veer` for an anvil.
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
    embedded_asset!(app, "shaders/cloud_mask.wgsl");
    embedded_asset!(app, "shaders/cloud_refine.wgsl");
    embedded_asset!(app, "shaders/pixels.wgsl");
    embedded_asset!(app, "shaders/scene_edge.wgsl");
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
                .after(bevy::transform::TransformSystems::Propagate)
                .after(VisibilitySystems::UpdateFrusta),
        );

    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app.add_systems(RenderStartup, init_cloud_pipeline);
    render_app.add_systems(
        Render,
        (
            (
                prepare_cloud_buffers,
                prepare_cloud_targets,
                prepare_cloud_textures,
                prepare_cloud_noise,
            )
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

/// How much farther round than the view clouds are kept, by their distance: the view may still
/// turn a little before the picture.
const VIEW_MARGIN: f32 = 0.1;

/// Whether the box from `min` to `max` reaches into one of `views`, as seen from `eye`. Without
/// views, everything does.
fn in_view(views: &[&Frustum], min: Vec3, max: Vec3, eye: Vec3) -> bool {
    let margin = Vec3::splat(VIEW_MARGIN * eye.distance(0.5 * (min + max)));
    let aabb = Aabb::from_min_max(min - margin, max + margin);
    views.is_empty()
        || views.iter().any(|f| f.intersects_obb(&aabb, &Affine3A::IDENTITY, true, false))
}

/// Keeps `most` of the clouds (around the eye, distance squared, size squared, the cloud): those
/// that look the largest, so that a storm far off stays among many small clouds near by. Then
/// puts those outside before those around the eye, each far to near.
fn pick_drawn<T>(clouds: &mut Vec<(bool, f32, f32, T)>, most: usize) {
    if clouds.len() > most {
        clouds.sort_by(|a, b| (a.1 / a.2).total_cmp(&(b.1 / b.2)));
        clouds.truncate(most);
    }
    clouds.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
}

/// The cameras that draw the clouds: where they are and what they see.
type Views<'w, 's> = Query<
    'w,
    's,
    (&'static GlobalTransform, Option<&'static Frustum>, Has<ViewElsewhere>),
    With<CloudCamera>,
>;

pub(crate) fn upload_cloud_frame(
    cameras: Views,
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
    let Some((cam_tf, ..)) = cameras.iter().next() else {
        return;
    };
    let mut used = [false; LIGHTS];
    let mut clouds: Vec<(Entity, &CloudVolume, Vec3, usize, usize)> = volumes
        .iter()
        .filter(|(_, v, _, visible)| visible.get() && v.fill > 0.0)
        .map(|(e, v, tf, _)| {
            let (slot, turn) =
                (library::pick(v.form, v.seed), library::turn(v.form, v.seed, v.lean));
            used[turn * SLOTS + slot] = true;
            (e, v, tf.translation(), slot, turn)
        })
        .collect();
    if clouds.is_empty() {
        return;
    }
    // The shapes, their light and the noise are made on threads; a cloud is drawn once its own
    // are there.
    library::start();
    noise::start();
    let s = &shading;
    let sun = s.sun_dir.normalize_or(Vec3::Y);
    frame.light = relighter.update(sun, &used).clone();
    if !noise::ready() {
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
    let key = clouds.iter().map(|(e, v, ..)| (*e, (v.fill * 16.0) as u32));
    if cache.sun.dot(sun) < 0.9999 || !key.clone().eq(cache.clouds.iter().copied()) {
        let all: Vec<Shading> = clouds
            .iter()
            .map(|(_, v, base, ..)| Shading {
                base: *base,
                radius: v.radius,
                height: v.height,
                form: v.form,
                fill: v.fill,
            })
            .collect();
        *cache = ShadeCache { sun, clouds: key.collect(), shaders: shaders(&all, sun) };
    }

    // The views to leave clouds out by: none if one of them can't be told.
    let views: Vec<&Frustum> = if cameras.iter().any(|(_, f, elsewhere)| elsewhere || f.is_none()) {
        Vec::new()
    } else {
        cameras.iter().filter_map(|(_, f, _)| f).collect()
    };

    let mut packed: Vec<(bool, f32, f32, GpuVolume)> = clouds
        .iter()
        .zip(&cache.shaders)
        .filter(|((.., slot, turn), _)| {
            frame.light.slots.get(turn * SLOTS + slot).is_some_and(Option::is_some)
        })
        .filter_map(|((_, v, base, slot, turn), shade)| {
            let (lo, hi) = library::slot_box(v.form, v.radius, v.height, v.seed, v.lean);
            let (box_min, box_max) = (*base + lo, *base + hi);
            if !in_view(&views, box_min, box_max, cam) {
                return None;
            }
            let interior = aabb_contains(box_min, box_max, cam);
            let mut gpu = GpuVolume {
                box_min,
                radius: v.radius,
                box_max,
                height: v.height,
                misc: UVec4::new(
                    *slot as u32,
                    interior as u32,
                    v.form.has_anvil() as u32 | v.form.texture() << 1,
                    *turn as u32,
                ),
                fill: Vec4::new(
                    v.fill.min(1.0),
                    v.darken,
                    library::distance_scale(v.form, v.radius, v.height, v.seed, v.lean),
                    (v.seed % 1024) as f32 / 1024.0,
                ),
                shade: [Vec4::ZERO; 2 * SHADERS],
            };
            let lean = match v.form {
                library::Form::Anvil => library::veer(v.seed, v.lean),
                _ => v.lean,
            };
            for ((k, s), lean) in shade.iter().enumerate().zip(lean.to_array()) {
                gpu.shade[2 * k] = (*base + s.centre).extend(s.strength);
                gpu.shade[2 * k + 1] = s.radii.max(Vec3::ONE).extend(lean);
            }
            // Sorted by their middles: the boxes of neighbours overlap.
            let middle = *base + Vec3::Y * 0.4 * v.height;
            let size = box_min.distance_squared(box_max);
            Some((interior, cam.distance_squared(middle), size, gpu))
        })
        .collect();
    pick_drawn(&mut packed, MAX_VOLUMES);
    let outside = packed.iter().filter(|p| !p.0).count() as u32;
    frame.batches = [UVec2::new(0, outside), UVec2::new(outside, packed.len() as u32 - outside)];
    frame.volumes.extend(packed.into_iter().map(|p| p.3));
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
    /// The nearest clouds' first march, at twice the clouds' own scale.
    coarse: bool,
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
    /// Single sampled and multisampled depth, as `layouts`; none for writing the clouds' depth.
    composite_layouts: [BindGroupLayoutDescriptor; 2],
    composite_depth_layout: BindGroupLayoutDescriptor,
    /// For the composite, without layered clouds: a black texel.
    no_deck: TextureView,
    composite_shader: Handle<Shader>,
    /// Imported by the composites.
    _pixels: Handle<Shader>,
    fullscreen: FullscreenShader,
    composites: HashMap<CompositeKey, [CachedRenderPipelineId; 2]>,
    mask_layout: BindGroupLayoutDescriptor,
    mask: CachedRenderPipelineId,
    /// Single sampled and multisampled depth, as `layouts`.
    refine_layouts: [BindGroupLayoutDescriptor; 2],
    refine_shader: Handle<Shader>,
    /// Per multisampled depth and resolution scale.
    refines: HashMap<(bool, u32), CachedRenderPipelineId>,
    /// Trilinear, repeating (the noise and the shapes).
    smooth: Sampler,
    /// Bilinear upsampling; nearest for the dithered look (chunky pixels).
    linear: Sampler,
    nearest: Sampler,
}

/// The view's pipelines: hulls, the composite's colour and depth, and for the nearest clouds
/// the coarse hulls and what takes their picture over.
#[derive(Component)]
struct ViewCloudPipelines(
    [CachedRenderPipelineId; 2],
    [CachedRenderPipelineId; 2],
    Option<([CachedRenderPipelineId; 2], CachedRenderPipelineId)>,
);

/// The view's cloud textures: colour and distance, and the depth marking the opaque pixels; the
/// same at half their size for the nearest clouds' coarse march (none in classic mode or WebGL2).
#[derive(Component)]
struct ViewCloudTarget([CachedTexture; 3], Option<[CachedTexture; 3]>);

/// The depths the nearest clouds' hulls are drawn at, and the others': a pixel marked `TAKEN`,
/// between them, has the nearest clouds already (cloud_refine.wgsl), one marked 1 is full.
const HULL_DEPTHS: [(f32, f32); 2] = [(0.0, 0.25), (0.5, 0.75)];
const TAKEN: f32 = 0.4;

/// The hulls seen from outside drawn before each marking of the opaque pixels: the nearest cover
/// the most, later ones are worth a pass only in greater numbers.
const MASK_AFTER: [u32; 3] = [6, 24, 96];

/// Premultiplied colour and coverage under what is there.
const PREMULTIPLIED_UNDER: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::OneMinusDstAlpha,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    },
    alpha: BlendComponent {
        src_factor: BlendFactor::OneMinusDstAlpha,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    },
};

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
        (key.coarse, "COARSE"),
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
                    blend: Some(PREMULTIPLIED_UNDER),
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
        // Tested against the marked pixels only (the scene's depth is read in the shader).
        depth_stencil: Some(DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: default(),
            bias: default(),
        }),
        ..default()
    })
}

/// Upsampling the clouds over the view (the scene's depth read in the shader), then their depth
/// where they are opaque (tested, so nearer geometry keeps its own; of the colour only the
/// alpha is written, `CloudShading::alpha`).
fn composite_pipeline(
    pipelines: &CloudPipelines,
    pipeline_cache: &PipelineCache,
    (format, samples): CompositeKey,
    depth_write: bool,
) -> CachedRenderPipelineId {
    let multisampled = samples > 1;
    let mut defs = Vec::new();
    if multisampled {
        defs.push("MULTISAMPLED".into());
    } else if pipelines.webgl2 {
        defs.push("WEBGL2".into());
    }
    let layout = if depth_write {
        &pipelines.composite_depth_layout
    } else {
        &pipelines.composite_layouts[multisampled as usize]
    };
    pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some(if depth_write { "cloud_depth" } else { "cloud_composite" }.into()),
        layout: vec![layout.clone()],
        vertex: pipelines.fullscreen.to_vertex_state(),
        depth_stencil: depth_write.then(|| DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: default(),
            bias: default(),
        }),
        multisample: MultisampleState { count: samples, ..default() },
        fragment: Some(FragmentState {
            shader: pipelines.composite_shader.clone(),
            shader_defs: defs,
            entry_point: Some(if depth_write { "depth" } else { "fragment" }.into()),
            targets: vec![Some(ColorTargetState {
                format,
                blend: Some(COMPOSITE),
                write_mask: if depth_write { ColorWrites::ALPHA } else { ColorWrites::ALL },
            })],
        }),
        ..default()
    })
}

/// Takes the nearest clouds over from their coarse march (cloud_refine.wgsl).
fn refine_pipeline(
    pipelines: &CloudPipelines,
    pipeline_cache: &PipelineCache,
    (multisampled, scale): (bool, u32),
) -> CachedRenderPipelineId {
    let mut defs = vec![
        ShaderDefVal::Int("COARSE".into(), 2 * scale as i32),
        // (No fractions among the shader's definitions.)
        ShaderDefVal::Int("TAKEN_PERCENT".into(), (100.0 * TAKEN) as i32),
    ];
    if multisampled {
        defs.push("MULTISAMPLED".into());
    }
    pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("cloud_refine".into()),
        layout: vec![pipelines.refine_layouts[multisampled as usize].clone()],
        vertex: pipelines.fullscreen.to_vertex_state(),
        depth_stencil: Some(DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::Always),
            stencil: default(),
            bias: default(),
        }),
        fragment: Some(FragmentState {
            shader: pipelines.refine_shader.clone(),
            shader_defs: defs,
            targets: [CLOUD_FORMAT, DISTANCE_FORMAT].map(|f| Some(f.into())).to_vec(),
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
    pipeline_cache: Res<PipelineCache>,
) {
    let mask_layout = BindGroupLayoutDescriptor::new(
        "cloud_mask_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (texture_2d(TextureSampleType::Float { filterable: false }),),
        ),
    );
    let mask = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("cloud_mask".into()),
        layout: vec![mask_layout.clone()],
        vertex: fullscreen.to_vertex_state(),
        depth_stencil: Some(DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::Always),
            stencil: default(),
            bias: default(),
        }),
        fragment: Some(FragmentState {
            shader: load_embedded_asset!(asset_server.as_ref(), "shaders/cloud_mask.wgsl"),
            targets: vec![],
            ..default()
        }),
        ..default()
    });
    let storage = storage_buffers(&render_device);
    let scene_depth = |multisampled: bool| {
        if multisampled {
            texture_depth_2d_multisampled()
        } else if storage {
            texture_depth_2d()
        } else {
            texture_2d(TextureSampleType::Float { filterable: false })
        }
    };
    let layout = |label: &'static str, multisampled: bool| {
        let depth = scene_depth(multisampled);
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
    let composite_entries = (
        texture_2d(TextureSampleType::Float { filterable: true }),
        sampler(SamplerBindingType::Filtering),
        uniform_buffer::<ViewUniform>(true),
        uniform_buffer::<CloudGlobals>(false),
        texture_2d(TextureSampleType::Float { filterable: false }),
    );
    let composite_layout = |label: &'static str, multisampled: bool| {
        let (clouds, smooth, view, globals, distance) = composite_entries;
        BindGroupLayoutDescriptor::new(
            label,
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    clouds,
                    smooth,
                    view,
                    globals,
                    distance,
                    scene_depth(multisampled),
                    sampler(SamplerBindingType::NonFiltering),
                    texture_2d(TextureSampleType::Float { filterable: false }),
                ),
            ),
        )
    };
    let refine_layout = |label: &'static str, multisampled: bool| {
        BindGroupLayoutDescriptor::new(
            label,
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    texture_2d(TextureSampleType::Float { filterable: false }),
                    if multisampled { texture_depth_2d_multisampled() } else { texture_depth_2d() },
                    sampler(SamplerBindingType::Filtering),
                    uniform_buffer::<ViewUniform>(true),
                ),
            ),
        )
    };
    commands.insert_resource(CloudPipelines {
        layouts: [
            layout("cloud_hull_bind_group_layout", false),
            layout("cloud_hull_bind_group_layout_msaa", true),
        ],
        webgl2: !storage,
        shader: load_embedded_asset!(asset_server.as_ref(), "shaders/hull_cloud.wgsl"),
        ids: HashMap::new(),
        composite_layouts: [
            composite_layout("cloud_composite_bind_group_layout", false),
            composite_layout("cloud_composite_bind_group_layout_msaa", true),
        ],
        composite_depth_layout: BindGroupLayoutDescriptor::new(
            "cloud_depth_bind_group_layout",
            &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, composite_entries),
        ),
        no_deck: render_device
            .create_texture(&TextureDescriptor {
                label: Some("cloud_no_deck"),
                size: Extent3d::default(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: CLOUD_FORMAT,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&TextureViewDescriptor::default()),
        composite_shader: load_embedded_asset!(
            asset_server.as_ref(),
            "shaders/cloud_composite.wgsl"
        ),
        _pixels: load_embedded_asset!(asset_server.as_ref(), "shaders/pixels.wgsl"),
        fullscreen: fullscreen.clone(),
        composites: HashMap::new(),
        mask_layout,
        mask,
        refine_layouts: [
            refine_layout("cloud_refine_bind_group_layout", false),
            refine_layout("cloud_refine_bind_group_layout_msaa", true),
        ],
        refine_shader: load_embedded_asset!(asset_server.as_ref(), "shaders/cloud_refine.wgsl"),
        refines: HashMap::new(),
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
    render_device: Res<RenderDevice>,
) {
    for (entity, target, msaa) in &views {
        let key = PipelineKey {
            depth_multisampled: msaa.samples() > 1,
            steps: frame.steps,
            dither: frame.dither,
            relief: frame.relief,
            fine: frame.fine,
            scale: frame.resolution_scale,
            coarse: false,
        };
        let mut hulls = |key: PipelineKey| match pipelines.ids.get(&key) {
            Some(ids) => *ids,
            None => {
                let p = &*pipelines;
                let ids =
                    [false, true].map(|inside| hull_pipeline(p, &pipeline_cache, &key, inside));
                pipelines.ids.insert(key, ids);
                ids
            }
        };
        let ids = hulls(key);
        let coarse = (!key.dither && storage_buffers(&render_device))
            .then(|| hulls(PipelineKey { scale: 2 * key.scale, coarse: true, ..key }));
        let coarse = coarse.map(|hulls| {
            let key = (key.depth_multisampled, key.scale);
            let refine = match pipelines.refines.get(&key) {
                Some(id) => *id,
                None => {
                    let id = refine_pipeline(&pipelines, &pipeline_cache, key);
                    pipelines.refines.insert(key, id);
                    id
                }
            };
            (hulls, refine)
        });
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
        commands.entity(entity).insert(ViewCloudPipelines(ids, composite, coarse));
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
        let mut textures = |labels: [&'static str; 3], scale: u32| {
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
            [
                texture(labels[0], CLOUD_FORMAT),
                texture(labels[1], DISTANCE_FORMAT),
                texture(labels[2], CORE_3D_DEPTH_FORMAT),
            ]
        };
        let target = ViewCloudTarget(
            textures(["cloud_colour", "cloud_distance", "cloud_mask"], scale),
            (!frame.dither && storage_buffers(&render_device)).then(|| {
                let labels = ["cloud_coarse_colour", "cloud_coarse_distance", "cloud_coarse_mask"];
                textures(labels, 2 * scale)
            }),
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
    // The frame's volumes are far to near (the OpenGL renderer draws them so); here near to far,
    // those the camera is inside of first.
    let near_to_far = frame.volumes.iter().rev();
    match &mut buffers.data {
        CloudData::Storage(volumes) => {
            volumes.set(near_to_far.copied().collect());
            volumes.write_buffer(&render_device, &render_queue);
        }
        CloudData::Texture(texture, _) => {
            let mut texels: Vec<[u32; 4]> = near_to_far.flat_map(|v| v.words()).collect();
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
    /// Which bake of the light each of its slots holds.
    lit: [u32; LIGHTS],
}

/// What cuts the billows into the clouds, on the GPU: classic mode's noise, and the modern look's
/// and the deck's (`NoiseSet::billows`).
#[derive(Resource)]
pub(crate) struct CloudNoise(pub(crate) [TextureView; 2]);

/// Uploads the noise once it is made and there is a cloud to cut.
pub(crate) fn prepare_cloud_noise(
    mut commands: Commands,
    frame: Res<CloudFrame>,
    layered: Res<crate::layered::LayeredFrame>,
    ready: Option<Res<CloudNoise>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    if ready.is_some() || (frame.volumes.is_empty() && !layered.on) {
        return;
    }
    let Some(set) = noise::get() else { return };
    let cube = |n: u32| Extent3d { width: n, height: n, depth_or_array_layers: n };
    commands.insert_resource(CloudNoise([&set.shape, &set.billows].map(|texels| {
        let mips = noise::mips(texels, noise::SHAPE);
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("cloud_noise"),
            size: cube(noise::SHAPE as u32),
            mip_level_count: 1 + mips.len() as u32,
            sample_count: 1,
            dimension: TextureDimension::D3,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (level, data) in std::iter::once(texels).chain(&mips).enumerate() {
            let n = noise::SHAPE as u32 >> level;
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
        texture.create_view(&TextureViewDescriptor::default())
    })));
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
    let mut fresh = None;
    let textures = match textures {
        Some(t) => t.into_inner(),
        None => {
            let Some(shapes) = library::get() else { return };
            let make = |label, size: Extent3d, format| {
                device.create_texture(&TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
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
            let shape = make("cloud_shapes", atlas, TextureFormat::Rgba8Unorm);
            for slot in 0..SLOTS {
                let (x, y) = library::corner(slot);
                write_slot(&shape, (x, y, 0), 4, shapes.shape(slot));
            }
            let light = make("cloud_light", lights, TextureFormat::R8Unorm);
            let view = |t: &Texture| t.create_view(&TextureViewDescriptor::default());
            fresh.insert(CloudTextures {
                shape: view(&shape),
                light_view: view(&light),
                light,
                lit: [0; LIGHTS],
            })
        }
    };
    for (slot, texels) in library::light_uploads(&frame.light, &mut textures.lit) {
        write_slot(&textures.light, library::light_corner(slot), 1, texels);
    }
    if let Some(fresh) = fresh {
        commands.insert_resource(fresh);
    }
}

/// How many texels of a cloud's noise a pixel of the coarse march may cover at most: from there
/// on hardly any of its picture is smooth enough to be taken over (cloud_refine.wgsl).
const COARSE_TEXELS: f32 = 8.0;

/// How many of the frame's clouds, near to far, are near enough to be marched coarsely first
/// (none in classic mode, whose dither is drawn pixel by pixel).
fn near_clouds(frame: &CloudFrame, view: &ExtractedView) -> u32 {
    if frame.dither {
        return 0;
    }
    let cam = view.world_from_view.translation();
    // Width of a coarse pixel at distance 1.
    let pixel = 4.0 * frame.resolution_scale as f32
        / (view.clip_from_view.y_axis.y * view.viewport.w as f32);
    let near = |v: &&GpuVolume| {
        let away = cam.distance(cam.clamp(v.box_min, v.box_max));
        // (As in hull_cloud.wgsl `noise_tile`.)
        let texel = (v.radius * 900.0).sqrt() / noise::SHAPE as f32;
        pixel * away < COARSE_TEXELS * texel
    };
    frame.volumes.iter().rev().take_while(near).count() as u32
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_cloud_hulls(
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        &ViewDepthTexture,
        &ViewUniformOffset,
        &ViewCloudPipelines,
        &Msaa,
        &ViewCloudTarget,
        Option<&crate::layered::ViewLayered>,
    )>,
    frame: Res<CloudFrame>,
    pipelines: Option<Res<CloudPipelines>>,
    buffers: Option<Res<CloudBuffers>>,
    textures: (Option<Res<CloudTextures>>, Option<Res<CloudNoise>>),
    pipeline_cache: Res<PipelineCache>,
    view_uniforms: Res<ViewUniforms>,
    mut ctx: RenderContext,
) {
    let (Some(pipelines), Some(buffers), (Some(textures), Some(noise))) =
        (pipelines, buffers, textures)
    else {
        return;
    };
    if frame.volumes.is_empty() {
        return;
    }
    let (camera, extracted, target, depth, view_offset, ids, msaa, clouds, layered) =
        view.into_inner();
    let hulls_of = |ids: [CachedRenderPipelineId; 2]| {
        let [outside, inside] = ids.map(|id| pipeline_cache.get_render_pipeline(id));
        Some([outside?, inside?])
    };
    let Some(hulls) = hulls_of(ids.0) else { return };
    let (Some(composite), Some(depth_write), Some(mask)) = (
        pipeline_cache.get_render_pipeline(ids.1[0]),
        pipeline_cache.get_render_pipeline(ids.1[1]),
        pipeline_cache.get_render_pipeline(pipelines.mask),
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
    let shapes = (&textures.shape, &textures.light_view, &noise.0[!frame.dither as usize]);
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
    let attachment = |view, load| RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations { load, store: StoreOp::Store },
    };
    let no_cloud = LinearRgba::gray(NO_CLOUD).into();
    // The passes' GPU time (the application's profile).
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();

    // The instances are near to far: the hulls the camera is inside of, then the others. The
    // nearest are marched coarsely first, then again where that isn't good enough.
    let inside = frame.batches[1].y;
    let all = frame.volumes.len() as u32;
    let near = near_clouds(&frame, extracted);
    let coarse = ids.2.zip(clouds.1.as_ref()).filter(|_| near > 0);
    let coarse = coarse.and_then(|((hulls, refine), textures)| {
        Some((hulls_of(hulls)?, pipeline_cache.get_render_pipeline(refine)?, textures))
    });
    let near = if coarse.is_some() { near } else { 0 };
    let marches = coarse
        .as_ref()
        .map(|(hulls, _, textures)| (*hulls, *textures, near, None))
        .into_iter()
        .chain([(hulls, &clouds.0, all, coarse.as_ref())]);
    for (hulls, [colour, distance, marks], all, coarse) in marches {
        let mask_group = ctx.render_device().create_bind_group(
            "cloud_mask_bind_group",
            &pipeline_cache.get_bind_group_layout(&pipelines.mask_layout),
            &BindGroupEntries::sequential((&colour.default_view,)),
        );
        let refine_group = coarse.map(|(.., [colour, distance, _])| {
            ctx.render_device().create_bind_group(
                "cloud_refine_bind_group",
                &pipeline_cache.get_bind_group_layout(
                    &pipelines.refine_layouts[(msaa.samples() > 1) as usize],
                ),
                &BindGroupEntries::sequential((
                    &colour.default_view,
                    &distance.default_view,
                    depth.view(),
                    &pipelines.linear,
                    view_binding.clone(),
                )),
            )
        });
        let size = colour.texture.size();
        // In growing groups, the opaque pixels marked before each.
        let mut groups = vec![0];
        groups.extend(MASK_AFTER.iter().map(|&n| inside + n).take_while(|&n| n < all));
        groups.push(all);
        for (i, group) in groups.windows(2).enumerate() {
            let first = i == 0;
            if !first {
                let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                    label: Some("cloud_mask_pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                        view: &marks.default_view,
                        depth_ops: Some(Operations { load: LoadOp::Load, store: StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                let span = diagnostics.pass_span(&mut pass, "cloud_mask_pass");
                pass.set_render_pipeline(mask);
                pass.set_bind_group(0, &mask_group, &[]);
                pass.draw(0..3, 0..1);
                span.end(&mut pass);
            }
            let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some("cloud_hull_pass"),
                color_attachments: &[
                    Some(attachment(
                        &colour.default_view,
                        if first { LoadOp::Clear(LinearRgba::NONE.into()) } else { LoadOp::Load },
                    )),
                    Some(attachment(
                        &distance.default_view,
                        if first { LoadOp::Clear(no_cloud) } else { LoadOp::Load },
                    )),
                ][..if pipelines.webgl2 { 1 } else { 2 }],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &marks.default_view,
                    depth_ops: Some(Operations {
                        load: if first { LoadOp::Clear(0.0) } else { LoadOp::Load },
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let span = diagnostics.pass_span(&mut pass, "cloud_hull_pass");
            if let Some((group, (_, refine, _))) =
                refine_group.as_ref().zip(coarse).filter(|_| first)
            {
                pass.set_render_pipeline(refine);
                pass.set_bind_group(0, group, &[view_offset.offset]);
                pass.draw(0..3, 0..1);
            }
            pass.set_bind_group(0, &bind_group, &[view_offset.offset]);
            // (Seen from inside: the second pipeline.)
            let mut cuts = [group[0], inside, near, group[1]].map(|n| n.clamp(group[0], group[1]));
            cuts.sort_unstable();
            for range in cuts.windows(2).map(|c| c[0]..c[1]).filter(|r| !r.is_empty()) {
                let (from, to) = HULL_DEPTHS[(range.start >= near) as usize];
                pass.set_viewport(0.0, 0.0, size.width as f32, size.height as f32, from, to);
                pass.set_render_pipeline(hulls[(range.start < inside) as usize]);
                pass.draw(0..36, range);
            }
            span.end(&mut pass);
        }
    }

    // Over the view, then into its depth buffer: transparent geometry behind the clouds (light
    // dots, smoke) is hidden by them.
    let smooth = if frame.dither { &pipelines.nearest } else { &pipelines.linear };
    let bind_group = ctx.render_device().create_bind_group(
        "cloud_composite_bind_group",
        &pipeline_cache
            .get_bind_group_layout(&pipelines.composite_layouts[(msaa.samples() > 1) as usize]),
        &BindGroupEntries::sequential((
            &clouds.0[0].default_view,
            smooth,
            view_binding.clone(),
            globals.clone(),
            &clouds.0[1].default_view,
            depth.view(),
            &pipelines.nearest,
            layered.map_or(&pipelines.no_deck, |l| &l.depths.default_view),
        )),
    );
    {
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("cloud_composite_pass"),
            color_attachments: &[Some(target.get_color_attachment())],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let span = diagnostics.pass_span(&mut pass, "cloud_composite_pass");
        if let Some(viewport) = camera.viewport.as_ref() {
            pass.set_camera_viewport(viewport);
        }
        pass.set_bind_group(0, &bind_group, &[view_offset.offset]);
        pass.set_render_pipeline(composite);
        pass.set_blend_constant(LinearRgba::new(0.0, 0.0, 0.0, frame.alpha));
        pass.draw(0..3, 0..1);
        span.end(&mut pass);
    }
    if pipelines.webgl2 {
        return;
    }
    let bind_group = ctx.render_device().create_bind_group(
        "cloud_depth_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipelines.composite_depth_layout),
        &BindGroupEntries::sequential((
            &clouds.0[0].default_view,
            smooth,
            view_binding,
            globals,
            &clouds.0[1].default_view,
        )),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("cloud_depth_pass"),
        color_attachments: &[Some(target.get_color_attachment())],
        depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let span = diagnostics.pass_span(&mut pass, "cloud_depth_pass");
    if let Some(viewport) = camera.viewport.as_ref() {
        pass.set_camera_viewport(viewport);
    }
    pass.set_bind_group(0, &bind_group, &[view_offset.offset]);
    pass.set_render_pipeline(depth_write);
    pass.set_blend_constant(LinearRgba::new(0.0, 0.0, 0.0, frame.alpha));
    pass.draw(0..3, 0..1);
    span.end(&mut pass);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::CameraProjection;

    #[test]
    fn clouds_outside_the_view_are_left_out() {
        // Looking along -z.
        let view = PerspectiveProjection::default().compute_frustum(&GlobalTransform::IDENTITY);
        let seen = |at: Vec3, views: &[&Frustum]| {
            in_view(views, at - Vec3::splat(500.0), at + Vec3::splat(500.0), Vec3::ZERO)
        };
        assert!(seen(Vec3::new(0.0, 0.0, -20_000.0), &[&view]));
        assert!(!seen(Vec3::new(0.0, 0.0, 20_000.0), &[&view]));
        assert!(!seen(Vec3::new(30_000.0, 0.0, 0.0), &[&view]));
        // Around the eye.
        assert!(seen(Vec3::ZERO, &[&view]));
        // No view to go by.
        assert!(seen(Vec3::new(0.0, 0.0, 20_000.0), &[]));
    }

    #[test]
    fn a_storm_far_off_stays_among_many_small_clouds() {
        // Eight small clouds from 10 to 17 km, a storm at 60 km.
        let small = |k: i32| (false, (10_000.0 + 1000.0 * k as f32).powi(2), 800.0f32.powi(2), k);
        let mut clouds: Vec<_> = (0..8).map(small).collect();
        clouds.push((false, 60_000.0f32.powi(2), 20_000.0f32.powi(2), 100));
        pick_drawn(&mut clouds, 4);
        let kept: Vec<i32> = clouds.iter().map(|c| c.3).collect();
        // Far to near: the storm, then the nearest small ones.
        assert_eq!(kept, [100, 2, 1, 0]);
    }
}
