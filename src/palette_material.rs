//! The palette material: every model polygon, line and dot is drawn with one of these
//! (shader: assets/shaders/palette.wgsl). Shared state (live palette, sky/ground band tables)
//! lives in one buffer referenced by all materials (`globals_bind_group!`).

use bevy::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, VertexFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;

const SHADER: &str = "shaders/palette.wgsl";
const PREPASS_SHADER: &str = "shaders/palette_prepass.wgsl";

/// Colour word of each vertex of a mesh of several palette colours (a scenery block's in one
/// draw), drawn with `Palette::per_vertex`.
pub const ATTRIBUTE_PALETTE_WORD: MeshVertexAttribute =
    MeshVertexAttribute::new("PaletteWord", 0x7D07_0002, VertexFormat::Uint32);
/// An aircraft's face on its livery's texture (x, y) and the light baked into its palette
/// colour (z, linear; 0: no paint on it): a mesh with it is drawn with `PaletteMaterial::livery`
/// (src/livery).
pub const ATTRIBUTE_LIVERY: MeshVertexAttribute =
    MeshVertexAttribute::new("Livery", 0x7D07_0003, VertexFormat::Float32x3);
/// `PaletteParams::word` of the material whose meshes carry their words per vertex.
pub const WORD_PER_VERTEX: u32 = u32::MAX;

pub const FLAG_BACKGROUND: u32 = 1;
pub const FLAG_LINE: u32 = 2;
/// Background drawn as the FLIR camera sees it: flat sky 0x88, flat ground 0x7C.
pub const FLAG_FLIR: u32 = 4;
/// Cloud surface: grey ramp by face orientation, hazed per pixel (weather.rs).
pub const FLAG_CLOUD: u32 = 8;
/// Smoke plumes: alpha blended (soft edges in modern mode; classic mode dithers).
pub const FLAG_CLOUD_SOFT: u32 = 16;
/// Dot lights: drawn in the transparent pass (after all opaque geometry, depth tested but not
/// written; see dots.rs).
pub const FLAG_DOT: u32 = 128;
/// Line in a scenery colour (rivers, roads, shores), not a light: a moonless night darkens it
/// like the ground (`Palette::line_flags`).
pub const FLAG_NIGHT_DIM: u32 = 64;
/// Polygon in a water colour (sea and lakes): a faint grid of dots low over it shows the
/// height (the shader's `water_dots`).
pub const FLAG_WATER: u32 = 256;
/// The waves' mesh round the viewpoint (`ocean::grid`): placed and displaced by the vertex
/// shader (`OCEAN_GRID`).
pub const FLAG_OCEAN: u32 = 512;
/// With `FLAG_DOT`: the towns' glowing lamps (`Effects::city_lights`): soft points whose size
/// and brightness fall off with the distance, added to what is behind them (premultiplied,
/// alpha 0), so they need no drawing order. Their dot batch carries a packed word per lamp
/// (`dots::glow_word`).
pub const FLAG_GLOW: u32 = 1024;
/// With `FLAG_DOT`: an aircraft's lights and spotting dot while the water mirrors the picture
/// (`water_ssr::active`): their depth written, so the mirror sees them in front of the sky
/// (else, drawn without, they show in the water where the sky beyond them would).
pub const FLAG_DOT_DEPTH: u32 = 2048;
/// With `FLAG_CLOUD`: the stratus sheet's solid part, opaque: the volumetric clouds stop at it.
pub const FLAG_DECK_SOLID: u32 = 4096;
/// With `FLAG_CLOUD`: its thin parts, blended over whatever is behind them, the volumetric
/// clouds too, after those are drawn.
pub const FLAG_DECK_THIN: u32 = 8192;
/// With `FLAG_CLOUD` and `FLAG_DECK_THIN`: the cirrus sheet seen from above it (from below the
/// background draws it, behind all other clouds).
pub const FLAG_CIRRUS: u32 = 16384;
/// With `FLAG_CLOUD`: polygon clouds, opaque faces each in one shade of the cloud ramp
/// (weather/polygon.rs; the vertices' words give the shade added).
pub const FLAG_CLOUD_FACETS: u32 = 32768;
/// Mesh tag bit of warm objects (aircraft, vehicles, buildings, fires): lighter than the cold
/// ground in the FLIR picture.
pub const TAG_WARM: u32 = 1 << 11;
/// With `TAG_WARM`: hot, near white in the FLIR picture (aircraft, vehicles, guns and MANPADS
/// teams, missiles, fires), so they stand out from the merely warm buildings round them. Not
/// with `TAG_SMOKE`, `TAG_DOT_SPOT` or `TAG_DOT`, whose bits 16.. carry other things.
pub const TAG_HOT: u32 = 1 << 17;
/// Mesh tag bit of dim dot lights (runway edge, threshold and taxiway lamps): they fade out at
/// a shorter range than the others (the shader's `DOT_NEAR`).
pub const TAG_DOT_NEAR: u32 = 1 << 12;
/// Mesh tag bit of smoke plume volumes: the shader ray-marches the plume inside its proxy
/// mesh; bits 16.. carry the plume's noise offset.
pub const TAG_SMOKE: u32 = 1 << 13;
/// Smoke plume over a fire: its base glows.
pub const TAG_SMOKE_FIRE: u32 = 1 << 14;
/// Mesh tag bit of an aircraft's spotting dot: drawn only while the aircraft is too small on
/// screen to make out (the shader's `SPOT_PIXELS`), a little in front of it. Bits 16.. carry
/// the aircraft's size in metres (`spot_size`).
pub const TAG_DOT_SPOT: u32 = 1 << 15;
/// Mesh tag bits of a spotting dot on an aircraft of this size (metres, 1..255).
pub fn spot_size(metres: f32) -> u32 {
    TAG_DOT_SPOT | ((metres.round().clamp(1.0, 255.0) as u32) << 16)
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct PaletteParams {
    pub word: u32,
    pub flags: u32,
    /// The lighting options that are on (`LIGHT_SHADOWS` | `LIGHT_LOCAL`): the shader variant
    /// with sun shadows and/or local lights (kept in sync by `sync_lighting`).
    pub lit: u32,
    /// The atmosphere effects compiled in (`FX_*`, kept in sync by `sync_lighting`).
    pub fx: u32,
}

#[derive(Asset, TypePath, Clone, Debug, Default)]
pub struct PaletteMaterial {
    pub params: PaletteParams,
    pub globals: Handle<ShaderBuffer>,
    /// The aircraft's livery (src/livery), on meshes with `ATTRIBUTE_LIVERY`.
    pub livery: Option<Handle<Image>>,
}

/// The livery of a material of any kind (for `globals_bind_group!`).
pub(crate) fn livery_of(material: &dyn std::any::Any) -> Option<&Handle<Image>> {
    material.downcast_ref::<PaletteMaterial>()?.livery.as_ref()
}

/// `AsBindGroup` for a material of a uniform (binding 0, the field named) and the shared
/// `Globals` (binding 1, its `globals` field): a storage buffer, or a uniform buffer where
/// there are none (the WebGL2 build). The shaders pick theirs with
/// `#if AVAILABLE_STORAGE_BUFFER_BINDINGS > 0`. (The derive only binds a buffer asset as
/// storage.) The third argument is the bind group data, made `From<&Self>`; with `stars` the
/// star cells' texture is binding 2 (`stars::STAR_GRID`).
macro_rules! globals_bind_group {
    ($ty:ty, $params:ident) => {
        $crate::palette_material::globals_bind_group!($ty, $params, (), |_| (), false);
    };
    ($ty:ty, $params:ident, $data:ty) => {
        $crate::palette_material::globals_bind_group!($ty, $params, $data, <$data>::from, false);
    };
    ($ty:ty, $params:ident, $data:ty, stars) => {
        $crate::palette_material::globals_bind_group!($ty, $params, $data, <$data>::from, true);
    };
    ($ty:ty, $params:ident, $data:ty, $make:expr, $stars:literal) => {
        impl bevy::render::render_resource::AsBindGroup for $ty {
            type Data = $data;
            type Param = (
                bevy::ecs::system::lifetimeless::SRes<
                    bevy::render::render_asset::RenderAssets<
                        bevy::render::storage::GpuShaderBuffer,
                    >,
                >,
                bevy::ecs::system::lifetimeless::SRes<
                    bevy::render::render_asset::RenderAssets<bevy::render::texture::GpuImage>,
                >,
            );

            fn label() -> &'static str {
                stringify!($ty)
            }

            fn unprepared_bind_group(
                &self,
                _: &bevy::render::render_resource::BindGroupLayout,
                render_device: &bevy::render::renderer::RenderDevice,
                (buffers, images): &mut bevy::ecs::system::SystemParamItem<'_, '_, Self::Param>,
                _: bool,
            ) -> Result<
                bevy::render::render_resource::UnpreparedBindGroup,
                bevy::render::render_resource::AsBindGroupError,
            > {
                use bevy::render::render_resource::*;
                let mut params = encase::UniformBuffer::new(Vec::new());
                params.write(&self.$params).unwrap();
                let params = render_device.create_buffer_with_data(&BufferInitDescriptor {
                    label: None,
                    usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
                    contents: params.as_ref(),
                });
                let globals = buffers
                    .get(&self.globals)
                    .ok_or(AsBindGroupError::RetryNextUpdate)?
                    .buffer
                    .clone();
                let mut bindings = vec![
                    (0, OwnedBindingResource::Buffer(params)),
                    (1, OwnedBindingResource::Buffer(globals)),
                ];
                if $stars {
                    let grid = images
                        .get(&$crate::stars::STAR_GRID)
                        .ok_or(AsBindGroupError::RetryNextUpdate)?;
                    bindings.push((
                        2,
                        OwnedBindingResource::TextureView(
                            TextureViewDimension::D2,
                            grid.texture_view.clone(),
                        ),
                    ));
                    // The ocean's textures (`ocean`): 3 and 4 the cascades, 5 their sampler
                    // (repeating), 6 the open water mask, 7 its sampler. Then the sheet clouds'
                    // patterns and their sampler (`weather::sheets`).
                    let get = |h: &bevy::prelude::Handle<bevy::prelude::Image>| {
                        images.get(h).ok_or(AsBindGroupError::RetryNextUpdate)
                    };
                    let disp = get(&$crate::ocean::OCEAN_DISP)?;
                    let deriv = get(&$crate::ocean::OCEAN_DERIV)?;
                    // (An aircraft's livery in the mask's place.)
                    let livery = $crate::palette_material::livery_of(self);
                    let mask = get(livery.unwrap_or(&$crate::ocean::OCEAN_MASK))?;
                    let sheets = get(&$crate::weather::sheets::CLOUD_SHEETS)?;
                    bindings.extend([
                        (
                            3,
                            OwnedBindingResource::TextureView(
                                TextureViewDimension::D2Array,
                                disp.texture_view.clone(),
                            ),
                        ),
                        (
                            4,
                            OwnedBindingResource::TextureView(
                                TextureViewDimension::D2Array,
                                deriv.texture_view.clone(),
                            ),
                        ),
                        (
                            5,
                            OwnedBindingResource::Sampler(
                                SamplerBindingType::Filtering,
                                disp.sampler.clone(),
                            ),
                        ),
                        (
                            6,
                            OwnedBindingResource::TextureView(
                                TextureViewDimension::D2,
                                mask.texture_view.clone(),
                            ),
                        ),
                        (
                            7,
                            OwnedBindingResource::Sampler(
                                SamplerBindingType::Filtering,
                                mask.sampler.clone(),
                            ),
                        ),
                        (
                            8,
                            OwnedBindingResource::TextureView(
                                TextureViewDimension::D2Array,
                                sheets.texture_view.clone(),
                            ),
                        ),
                        (
                            9,
                            OwnedBindingResource::Sampler(
                                SamplerBindingType::Filtering,
                                sheets.sampler.clone(),
                            ),
                        ),
                    ]);
                }
                Ok(UnpreparedBindGroup { bindings: BindingResources(bindings) })
            }

            #[allow(clippy::redundant_closure_call)]
            fn bind_group_data(&self) -> Self::Data {
                ($make)(self)
            }

            fn bind_group_layout_entries(
                render_device: &bevy::render::renderer::RenderDevice,
                _: bool,
            ) -> Vec<bevy::render::render_resource::BindGroupLayoutEntry> {
                use bevy::render::render_resource::*;
                let globals = if render_device.limits().max_storage_buffers_per_shader_stage > 0 {
                    BufferBindingType::Storage { read_only: true }
                } else {
                    BufferBindingType::Uniform
                };
                let mut entries: Vec<_> = [BufferBindingType::Uniform, globals]
                    .into_iter()
                    .enumerate()
                    .map(|(binding, ty)| BindGroupLayoutEntry {
                        binding: binding as u32,
                        visibility: ShaderStages::VERTEX_FRAGMENT,
                        ty: BindingType::Buffer {
                            ty,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    })
                    .collect();
                if $stars {
                    entries.push(BindGroupLayoutEntry {
                        binding: 2,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Texture {
                            sample_type: TextureSampleType::Float { filterable: false },
                            view_dimension: TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    });
                    let texture = |binding, view_dimension| BindGroupLayoutEntry {
                        binding,
                        visibility: ShaderStages::VERTEX_FRAGMENT,
                        ty: BindingType::Texture {
                            sample_type: TextureSampleType::Float { filterable: true },
                            view_dimension,
                            multisampled: false,
                        },
                        count: None,
                    };
                    let sampler = |binding| BindGroupLayoutEntry {
                        binding,
                        visibility: ShaderStages::VERTEX_FRAGMENT,
                        ty: BindingType::Sampler(SamplerBindingType::Filtering),
                        count: None,
                    };
                    entries.extend([
                        texture(3, TextureViewDimension::D2Array),
                        texture(4, TextureViewDimension::D2Array),
                        sampler(5),
                        texture(6, TextureViewDimension::D2),
                        sampler(7),
                        texture(8, TextureViewDimension::D2Array),
                        sampler(9),
                    ]);
                }
                entries
            }
        }
    };
}
pub(crate) use globals_bind_group;

globals_bind_group!(PaletteMaterial, params, PaletteKey, stars);

/// The shader variant of a material: objects (polygons, lines, dots), the background sphere,
/// or clouds and smoke.
#[repr(C)]
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct PaletteKey {
    kind: u8,
    lit: u8,
    fx: u16,
    depth: bool,
    /// `FX_SKY_MARK` on a thin cloud sheet (`FLAG_DECK_THIN`): no other material's pipeline
    /// changes with it.
    sky_mark: bool,
}

const KIND_OBJECT: u8 = 0;
const KIND_BACKGROUND: u8 = 1;
const KIND_CLOUD: u8 = 2;
const KIND_OCEAN: u8 = 3;

impl From<&PaletteMaterial> for PaletteKey {
    fn from(m: &PaletteMaterial) -> Self {
        let f = m.params.flags;
        let kind = if f & FLAG_OCEAN != 0 {
            KIND_OCEAN
        } else if f & FLAG_CLOUD != 0 {
            KIND_CLOUD
        } else if f & FLAG_BACKGROUND != 0 {
            KIND_BACKGROUND
        } else {
            KIND_OBJECT
        };
        Self {
            kind,
            lit: m.params.lit as u8,
            fx: (m.params.fx & !FX_SKY_MARK) as u16,
            depth: f & FLAG_DOT_DEPTH != 0,
            sky_mark: f & FLAG_DECK_THIN != 0 && m.params.fx & FX_SKY_MARK != 0,
        }
    }
}

impl Material for PaletteMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    // The prepass pipeline is only used for the shadow maps (no camera has a depth prepass):
    // world geometry casts sun shadows when the shadows option is on.
    fn alpha_mode(&self) -> AlphaMode {
        if self.params.flags & FLAG_GLOW != 0 {
            AlphaMode::Add
        } else if self.params.flags & (FLAG_CLOUD_SOFT | FLAG_DOT | FLAG_DECK_THIN) != 0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }

    // The thin sheet is the farthest thing blended: its centre is over the eye, but smoke, lights
    // and tracers are mostly nearer than the part of it behind them. (Only sorts.)
    fn depth_bias(&self) -> f32 {
        if self.params.flags & FLAG_DECK_THIN != 0 { -1.0e7 } else { 0.0 }
    }

    fn enable_prepass() -> bool {
        true
    }

    fn enable_shadows() -> bool {
        true
    }

    fn prepass_vertex_shader() -> ShaderRef {
        PREPASS_SHADER.into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        ShaderRef::Default
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            match key.bind_group_data.kind {
                KIND_BACKGROUND => fragment.shader_defs.push("PALETTE_BACKGROUND".into()),
                KIND_CLOUD => fragment.shader_defs.push("PALETTE_CLOUD".into()),
                KIND_OCEAN => fragment.shader_defs.push("OCEAN_GRID".into()),
                _ => {}
            }
            // Each option compiled in only when it is on (the local light loop's registers slow
            // down every pixel on the Steam Frame).
            let lit = key.bind_group_data.lit as u32;
            if lit != 0 {
                fragment.shader_defs.push("PALETTE_LIT".into());
            }
            if lit & LIGHT_SHADOWS != 0 {
                fragment.shader_defs.push("PALETTE_SHADOWS".into());
            }
            if lit & LIGHT_LOCAL != 0 {
                fragment.shader_defs.push("PALETTE_LOCAL".into());
            }
            // Likewise the atmosphere effects that can show in this flight: even skipped at
            // run time, their code costs registers (fewer waves in flight on the Steam Frame).
            let fx = key.bind_group_data.fx as u32;
            for (bit, def) in FX_DEFS {
                if fx & bit != 0 {
                    fragment.shader_defs.push(def.into());
                }
            }
        }
        if key.bind_group_data.sky_mark {
            crate::pixelize::mark_sky(descriptor);
        }
        // Only positions are used (models have no normals or UVs). Batched dot lights (scenery
        // lamps) also carry each vertex's quad corner as UV.
        let mut attributes = vec![Mesh::ATTRIBUTE_POSITION.at_shader_location(0)];
        if key.bind_group_data.kind == KIND_OCEAN {
            descriptor.vertex.shader_defs.push("OCEAN_GRID".into());
        }
        if layout.0.contains(Mesh::ATTRIBUTE_UV_0) {
            attributes.push(Mesh::ATTRIBUTE_UV_0.at_shader_location(1));
            descriptor.vertex.shader_defs.push("DOT_BATCH".into());
            // The goggles' halos round the dots.
            if let Some(fragment) = descriptor.fragment.as_mut() {
                fragment.shader_defs.push("DOT_BATCH".into());
            }
        }
        if layout.0.contains(crate::dots::ATTRIBUTE_DOT_COLOUR) {
            attributes.push(crate::dots::ATTRIBUTE_DOT_COLOUR.at_shader_location(2));
            descriptor.vertex.shader_defs.push("DOT_COLOUR".into());
            if let Some(fragment) = descriptor.fragment.as_mut() {
                fragment.shader_defs.push("DOT_COLOUR".into());
            }
        }
        if layout.0.contains(ATTRIBUTE_PALETTE_WORD) {
            attributes.push(ATTRIBUTE_PALETTE_WORD.at_shader_location(3));
            descriptor.vertex.shader_defs.push("VERTEX_WORD".into());
            if let Some(fragment) = descriptor.fragment.as_mut() {
                fragment.shader_defs.push("VERTEX_WORD".into());
            }
        }
        if layout.0.contains(ATTRIBUTE_LIVERY) {
            attributes.push(ATTRIBUTE_LIVERY.at_shader_location(4));
            descriptor.vertex.shader_defs.push("LIVERY".into());
            if let Some(fragment) = descriptor.fragment.as_mut() {
                fragment.shader_defs.push("LIVERY".into());
            }
        }
        let vertex_layout = layout.0.get_layout(&attributes)?;
        descriptor.vertex.buffers = vec![vertex_layout];
        if key.bind_group_data.depth {
            if let Some(depth) = descriptor.depth_stencil.as_mut() {
                depth.depth_write_enabled = Some(true);
            }
            if let Some(fragment) = descriptor.fragment.as_mut() {
                fragment.shader_defs.push("DOT_DEPTH".into());
            }
        }
        // Back faces are culled like the classic plane visibility test (the converter
        // winds polygons towards their plane's visible side; dot billboards face the camera).
        descriptor.primitive.cull_mode = Some(bevy::render::render_resource::Face::Back);
        Ok(())
    }
}

/// Shared shader data (must match `Globals` in palette.wgsl).
#[derive(Clone, ShaderType)]
pub struct Globals {
    pub palette: [Vec4; 256],
    pub sky_ring: [Vec4; 4],
    pub ground_g: [Vec4; 4],
    /// x: haze enabled, y: metres per world unit, z: FLIR (tracking camera), w: modern mode
    pub params: Vec4,
    /// Direction to the sun (xyz) and its strength (w) for the lighting options.
    pub sun: Vec4,
    /// Ambient light (rgb); w: lighting flags (`LIGHT_SHADOWS` | `LIGHT_LOCAL`).
    pub ambient: Vec4,
    /// x: number of local lights, y: daylight 0 (night) .. 1 (day), z: night vision goggles.
    pub light_info: Vec4,
    /// x: XR dot angular size in radians (0 = flat screen; see dots.rs), y: animation clock
    /// in seconds (wraps every hour), zw: the tracking camera's picture size in pixels (the
    /// view drawn in FLIR when `params.z` is set).
    pub dots: Vec4,
    /// Local lights, two entries each: (position, range), (linear colour * intensity, unused).
    pub local_lights: [Vec4; 2 * MAX_LOCAL_LIGHTS],
    /// Deck base / top (metres), deck present (z), whiteout 0..1 (w).
    pub clouds: Vec4,
    /// x: haze distance scale, y: lightning flash 0..1, z: visibility under clouds (metres),
    /// w: gloom 0..1.
    pub weather: Vec4,
    /// Cloud texture: floating origin (x, z) modulo the noise period, seed (z); stratus
    /// layer coverage 0..1 (w).
    pub noise: Vec4,
    /// Stratus coverage: threshold 0..1, noise seed, floating origin x / z.
    pub stratus: Vec4,
    /// Lightning channel as a line light: end (xyz) and intensity (w), other end (xyz) and
    /// reach in metres (w).
    pub bolt_a: Vec4,
    pub bolt_b: Vec4,
    /// Direction to the sun (xyz); w: 2 with the continuous time of day, 1 for the sun and
    /// moon over the classic palette, 0 neither.
    pub sky_sun: Vec4,
    /// Direction to the moon (xyz), star visibility 0..1 (w).
    pub sky_moon: Vec4,
    /// x: darkness of a night without moonlight 0..1 (0 under night vision goggles), y: the
    /// strength of its red horizon glow, zw: the recon cameras' picture size (`recon.rs`).
    pub sky_night: Vec4,
    /// The recon cameras' palette (linear RGB): the day's, as in the near infrared.
    pub recon_palette: [Vec4; 256],
    /// Direction to the moon (xyz) and its light's strength (w), for modern shading.
    pub moon: Vec4,
    /// The key light's shadow maps: number of cascades (y, 0 without shadows), normal bias (z)
    /// and depth bias (w).
    pub shadow: Vec4,
    /// The cascades' far bounds (metres from the eye; unused ones huge).
    pub shadow_bounds: Vec4,
    /// The cascades' light space projections (`clip_from_world`) and texel sizes, the
    /// direction to the light (`palette::shadow_cascades`).
    pub shadow_cascades: [Mat4; 4],
    pub shadow_texel: Vec4,
    pub shadow_light: Vec4,
    /// Storm haze under an overcast: strength 0..1 (x), visibility in metres (y); the deck
    /// drawn by the layered clouds (z, `WeatherState::deck_volumetric`); the range (metres) of
    /// the aircraft's spotting dots and lights in the tracking camera's picture (w, 0: the shader's
    /// `DOT_RANGE`; `station::SPOT_RANGE` at an air defence console).
    pub storm_haze: Vec4,
    /// Combat flash (flashes.rs) as a point light: position (xyz) and intensity (w), linear
    /// colour (xyz) and reach in metres (w).
    pub burst: Vec4,
    pub burst_colour: Vec4,
    /// Ground mist's strength 0..1 (x), depth (y, metres) and the ground it lies on (w,
    /// metres); cloud shadows' strength (z) (`Effects::mist`, `Effects::cloud_shadows`).
    pub atmos: Vec4,
    /// Cloud shadows (`weather::CloudShadows`): the grid's corner x, z, square size and the
    /// cumulus base height; cumulus shadows on (x), the stratus shadows' strength (y), the
    /// average shade past the grid (z).
    pub shadow_grid: Vec4,
    pub shadow_far: Vec4,
    /// Night sky extras (`Effects::night_sky`): aurora strength (x), shooting stars (y),
    /// twinkling near the horizon (z); specks on the desert theaters' ground gradient (w).
    pub sky_fx: Vec4,
    /// Retro output (never in VR): VGA colours (x), scanlines (y), where no pass draws them
    /// (`palette::view_retro`); the main view's size while it is pixelized (zw; 0 when not),
    /// below 0 but for its sky and clouds, marked in the alpha (`pixelize::SKY_ALPHA`).
    pub retro: Vec4,
    /// The cloud shadow grid's squares (up to four cloud numbers each) and the cloud discs.
    pub shadow_cells: [Vec4; crate::weather::SHADOW_GRID * crate::weather::SHADOW_GRID],
    pub shadow_clouds: [Vec4; crate::weather::SHADOW_CLOUDS],
    /// The stars: the columns of the rotation from Bevy's frame to the star catalogue's
    /// (`stars::frame`).
    pub star_frame: [Vec4; 3],
    /// The sea (`weather::WeatherState::sea`): sea state 0..8 (x), downwind direction in the
    /// Bevy x / z plane (y, z), whitecaps 0..1 (w).
    pub sea: Vec4,
    /// The simulated ocean (`ocean::Ocean::globals`): on (x), the waves' rise in the mesh
    /// (y), the mesh drawn (z); the open water mask's corner (x, z from the floating origin),
    /// span (z) and whether there is one (w); each mesh level's centre, two a vec4.
    pub ocean: Vec4,
    pub ocean_mask: Vec4,
    pub ocean_levels: [Vec4; 4],
    /// Aircraft stirring the water (`rotor_blur::Downwash`, with the ocean-waves effect): each
    /// rotor's hub or jet's centre (xyz, the render world) and radius or half span (w; 0:
    /// none), and its velocity (xyz, m/s; w 1 for a rotor).
    pub downwash: [Vec4; 2],
    pub wash_vel: [Vec4; 2],
    /// The cirrus (`weather::WeatherState::cirrus`): how much of it 0..1 (x, 0: none), its
    /// height (y, render metres), where its pattern starts (zw: the floating origin, the
    /// weather's own shift added, modulo `weather::CIRRUS_PERIOD`).
    pub cirrus: Vec4,
    /// World lighting (`FX_WORLD_LIGHT`): the ambient light's colour from the sky above (rgb;
    /// w 1 while on) and from the ground below (rgb), linear, their mean over the sphere about
    /// the ambient light's brightness (lighting.rs `hemisphere`).
    pub world_sky: Vec4,
    pub world_ground: Vec4,
    /// The ground detail (`FX_DETAIL`): x 1 when drawn, yz the floating origin's x and z modulo
    /// `DETAIL_PERIOD`.
    /// The towns' lights (`FX_CITY`): x the lit windows' strength 0..1 (0: none), y the range
    /// (metres) inside which the buildings' walls show their windows, so the window lamps of
    /// the lights tier only show beyond it; z 1 while the walls show their windows (their
    /// panes by day).
    pub city: Vec4,
    /// The floating origin (xyz, metres): absolute heights and the windows' pattern, even
    /// with city lights off. Sea level in render space is minus its y.
    pub city_origin: Vec4,
    /// The stratus sheet's species (`weather::WeatherState::deck`): its field's three lattice
    /// sizes (map units) and how many times it is drawn out (w); the first two lattices' weights
    /// (the third has the rest) and the direction it is drawn out along (zw); its genus' number,
    /// the height of its relief (m), the light coming through it and how dark its underside is;
    /// the way its pattern is turned (xy, whole numbers) and set off (zw, in tiles).
    pub deck_cells: Vec4,
    pub deck_weights: Vec4,
    pub deck_look: Vec4,
    pub deck_grain: Vec4,
    /// The high clouds' genus (`weather::WeatherState::high`): the share of ripples and of an even
    /// veil, the way the wind draws them out (zw).
    pub high: Vec4,
    pub ground_detail: Vec4,
    /// Reflections (`FX_GLASS`, `FX_WATER`): x 1 on glass, y 1 on water; zw the main view's
    /// size while its water mirrors the picture (water_ssr.rs; 0 when not). Must stay the last
    /// field (glvr reads it from the end of the bytes).
    pub reflections: Vec4,
}

/// Lighting flags in `Globals.ambient.w`.
pub const LIGHT_SHADOWS: u32 = 1;
pub const LIGHT_LOCAL: u32 = 2;

/// Atmosphere effects compiled into the palette shader (`PaletteParams::fx`): ground mist,
/// cloud shadows, combat flashes' light, the night sky extras, the desert's specks, retro
/// output.
pub const FX_MIST: u32 = 1;
pub const FX_CLOUD_SHADOWS: u32 = 2;
pub const FX_BURST: u32 = 4;
pub const FX_SKY: u32 = 8;
pub const FX_SAND: u32 = 16;
pub const FX_RETRO: u32 = 32;
/// The background's variants for the sky now (`sky_bits`): with the stars, with the stratus
/// deck. Each draws as the one without while there are no stars or no deck, so switching
/// between them shows no change; twins of the sphere keep them all compiled
/// (`camera::spawn_background`), so the switch doesn't wait on a compile either.
pub const FX_STARS: u32 = 64;
pub const FX_STRATUS: u32 = 128;
/// Modern shading (`Settings::modern_shading`).
pub const FX_MODERN: u32 = 256;
/// The flat ground's surface detail up close (`Effects::ground_detail`, modern shading).
pub const FX_DETAIL: u32 = 512;
/// The sky and the sun mirrored in glass: canopies and windows (`Effects::glass`, modern
/// shading).
pub const FX_GLASS: u32 = 1024;
/// The sky mirrored in the water, waves and the sun's sparkle (`Effects::water`, modern
/// shading).
pub const FX_WATER: u32 = 2048;
/// The simulated open sea (`Effects::ocean`, with the water's reflections): its slopes and
/// foam on the water, the flat sea dropped under the waves' mesh.
pub const FX_OCEAN: u32 = 4096;
/// The towns' lights (`Effects::city_lights`, modern shading): lit windows on the buildings'
/// walls (`WORD_WINDOWS`).
pub const FX_CITY: u32 = 8192;
/// Outdoor lighting (`Effects::world_light`, modern shading): the sky's and the ground's
/// coloured fill, the sun's colour, the aircraft's paint glinting and mirroring the sky, the
/// hills shaded by the sun's real height, the haze glowing towards the sun.
pub const FX_WORLD_LIGHT: u32 = 16384;
/// The pixelize look is on but for the clouds and the sky (`Effects::sharp_sky`): the thin cloud
/// sheets leave the sky's mark in the picture's alpha (`pixelize::mark_sky`).
pub const FX_SKY_MARK: u32 = 32768;
pub const SKY_VARIANTS: [u32; 4] = [0, FX_STARS, FX_STRATUS, FX_STARS | FX_STRATUS];
const FX_DEFS: [(u32, &str); 15] = [
    (FX_MIST, "PALETTE_MIST"),
    (FX_CLOUD_SHADOWS, "PALETTE_CLOUD_SHADOWS"),
    (FX_BURST, "PALETTE_BURST"),
    (FX_SKY, "PALETTE_SKY_FX"),
    (FX_SAND, "PALETTE_SAND"),
    (FX_RETRO, "PALETTE_RETRO"),
    (FX_STARS, "PALETTE_STARS"),
    (FX_STRATUS, "PALETTE_STRATUS"),
    (FX_MODERN, "PALETTE_MODERN"),
    (FX_DETAIL, "PALETTE_DETAIL"),
    (FX_GLASS, "PALETTE_GLASS"),
    (FX_WATER, "PALETTE_WATER"),
    (FX_OCEAN, "PALETTE_OCEAN"),
    (FX_CITY, "PALETTE_CITY"),
    (FX_WORLD_LIGHT, "PALETTE_WORLD_LIGHT"),
];

/// Whether material `m` draws with the palette whose globals are `globals`. A new theater's
/// palette has new globals: a material cached with the old ones keeps its colours frozen (and
/// keeps the old palette's buffer alive), so caches drop it and make it again.
pub fn current(
    materials: &Assets<PaletteMaterial>,
    m: &Handle<PaletteMaterial>,
    globals: &Handle<ShaderBuffer>,
) -> bool {
    materials.get(m).is_some_and(|m| m.globals.id() == globals.id())
}

/// The background's variant for the sky now (`FX_STARS`, `FX_STRATUS`).
pub fn sky_bits(sky: &crate::sky::Sky, weather: &crate::weather::WeatherState) -> u32 {
    let stars = (sky.on || sky.classic_bodies) && sky.stars > 0.0;
    bit(stars, FX_STARS) | bit(weather.drawn_deck().0 > 0.0, FX_STRATUS)
}

/// The atmosphere effects that can show with these settings in this theater: switched by
/// options (not by the time of day or the weather, which change in flight; a new variant
/// takes a moment to compile, the world missing meanwhile).
pub fn fx_bits(settings: &crate::settings::Settings, theater: &str) -> u32 {
    let e = &settings.effects;
    let modern = settings.modern_shading;
    let retro = crate::palette::retro(settings);
    bit(e.mist && modern, FX_MIST)
        | bit(e.cloud_shadows && modern, FX_CLOUD_SHADOWS)
        | bit(e.flashes, FX_BURST)
        | bit(e.night_sky, FX_SKY)
        | bit(crate::weather::dry_theater(theater) && !ground_detail(settings), FX_SAND)
        | bit(retro.x + retro.y > 0.0, FX_RETRO)
        | bit(modern, FX_MODERN)
        | bit(ground_detail(settings), FX_DETAIL)
        | bit(glass(settings), FX_GLASS)
        | bit(water(settings), FX_WATER)
        | bit(ocean(settings), FX_OCEAN)
        | bit(city_lights(settings), FX_CITY)
        | bit(world_light(settings), FX_WORLD_LIGHT)
        | bit(crate::palette::pixel_sharp(settings, crate::effects::ViewPart::Sky), FX_SKY_MARK)
}

/// The water mirrors the sky (`Effects::water`, modern shading only).
pub fn water(settings: &crate::settings::Settings) -> bool {
    settings.effects.water && settings.modern_shading
}

/// The open sea's waves are simulated (`Effects::ocean`, with the water's reflections).
pub fn ocean(settings: &crate::settings::Settings) -> bool {
    settings.effects.ocean && water(settings)
}

/// Glass mirrors the sky (`Effects::glass`, modern shading only).
pub fn glass(settings: &crate::settings::Settings) -> bool {
    settings.effects.glass && settings.modern_shading
}

/// The flat ground's surface detail is drawn (`Effects::ground_detail`, modern shading only).
pub fn ground_detail(settings: &crate::settings::Settings) -> bool {
    settings.effects.ground_detail && settings.modern_shading
}

/// The world is lit by the coloured sun and sky (`Effects::world_light`, modern shading only).
pub fn world_light(settings: &crate::settings::Settings) -> bool {
    settings.effects.world_light && settings.modern_shading
}

/// The towns' lights glow and the walls show their windows (`Effects::city_lights`, modern
/// shading only).
pub fn city_lights(settings: &crate::settings::Settings) -> bool {
    settings.effects.city_lights && settings.modern_shading
}

/// Period (metres) of the ground detail's patterns: `Globals::ground_detail` carries the
/// floating origin modulo this, so the patterns stay put when the origin moves.
pub const DETAIL_PERIOD: f64 = 1024.0;

fn bit(on: bool, bit: u32) -> u32 {
    if on { bit } else { 0 }
}
/// The shadow maps are the moon's (it is brighter than the sun).
pub const LIGHT_MOON_KEY: u32 = 4;
/// Local lights handed to the world shader (must match palette.wgsl).
pub const MAX_LOCAL_LIGHTS: usize = 32;

impl Default for Globals {
    fn default() -> Self {
        Self {
            palette: [Vec4::ONE; 256],
            sky_ring: [Vec4::ZERO; 4],
            ground_g: [Vec4::ZERO; 4],
            params: Vec4::ZERO,
            sun: Vec4::ZERO,
            ambient: Vec4::ZERO,
            light_info: Vec4::ZERO,
            dots: Vec4::ZERO,
            local_lights: [Vec4::ZERO; 2 * MAX_LOCAL_LIGHTS],
            clouds: Vec4::ZERO,
            weather: Vec4::new(1.0, 0.0, 20_000.0, 0.0),
            noise: Vec4::ZERO,
            stratus: Vec4::ZERO,
            bolt_a: Vec4::ZERO,
            bolt_b: Vec4::ZERO,
            sky_sun: Vec4::ZERO,
            sky_moon: Vec4::ZERO,
            sky_night: Vec4::ZERO,
            recon_palette: [Vec4::ONE; 256],
            moon: Vec4::ZERO,
            shadow: Vec4::ZERO,
            shadow_bounds: Vec4::ZERO,
            shadow_cascades: [Mat4::ZERO; 4],
            shadow_texel: Vec4::ZERO,
            shadow_light: Vec4::ZERO,
            storm_haze: Vec4::ZERO,
            burst: Vec4::ZERO,
            burst_colour: Vec4::ZERO,
            atmos: Vec4::ZERO,
            shadow_grid: Vec4::ZERO,
            shadow_far: Vec4::new(0.0, 1.0, 0.0, 0.0),
            sky_fx: Vec4::ZERO,
            retro: Vec4::ZERO,
            shadow_cells: [Vec4::ZERO; crate::weather::SHADOW_GRID * crate::weather::SHADOW_GRID],
            shadow_clouds: [Vec4::ZERO; crate::weather::SHADOW_CLOUDS],
            star_frame: [Vec4::ZERO; 3],
            sea: Vec4::new(2.0, 0.8, 0.6, 0.0),
            ocean: Vec4::ZERO,
            ocean_mask: Vec4::ZERO,
            ocean_levels: [Vec4::ZERO; 4],
            downwash: [Vec4::ZERO; 2],
            wash_vel: [Vec4::ZERO; 2],
            cirrus: Vec4::ZERO,
            world_sky: Vec4::ZERO,
            world_ground: Vec4::ZERO,
            city: Vec4::ZERO,
            city_origin: Vec4::ZERO,
            deck_cells: Vec4::ONE,
            deck_weights: Vec4::new(1.0, 0.0, 1.0, 0.0),
            deck_look: Vec4::ZERO,
            deck_grain: Vec4::new(2.0, 1.0, 0.0, 0.0),
            high: Vec4::new(0.0, 0.0, 2.0, 1.0),
            ground_detail: Vec4::ZERO,
            reflections: Vec4::ZERO,
        }
    }
}

/// Packs 16 values into 4 vec4s.
pub fn pack16(v: [f32; 16]) -> [Vec4; 4] {
    [
        Vec4::new(v[0], v[1], v[2], v[3]),
        Vec4::new(v[4], v[5], v[6], v[7]),
        Vec4::new(v[8], v[9], v[10], v[11]),
        Vec4::new(v[12], v[13], v[14], v[15]),
    ]
}

/// Mesh tag layout for per-object haze: bits 0..2 level code (0..4 = LOD0..4, 5 = aircraft),
/// bits 3..5 size class (model attr & 7), bit 6 = no haze, bit 7 = dot billboard (`TAG_DOT`),
/// bits 8..10 dot size multiplier, bit 12 short-range dot (`TAG_DOT_NEAR`).
pub const fn mesh_tag(level: u32, size_class: u32, no_fog: bool) -> u32 {
    (level & 7) | ((size_class & 7) << 3) | ((no_fog as u32) << 6)
}

pub const LEVEL_AIRCRAFT: u32 = 5;
/// Mesh tag bit of dot lights: the shader expands the unit quad around the object origin to a
/// constant pixel size in each view.
pub const TAG_DOT: u32 = 1 << 7;
/// Dot size in tenths of the plain dot's (1..127) in mesh tag bits 24..30; overrides the
/// multiplier in bits 8..10.
pub fn dot_size_tenths(tenths: u32) -> u32 {
    tenths.clamp(1, 127) << 24
}

/// Mesh tag bit of a dot only drawn far away (the shader's `DOT_FAR_MIN`): gun rounds, whose
/// tracer lines show them up close.
pub const TAG_DOT_FAR: u32 = 1 << 31;
/// Mesh tag bit of the rolling hills' ground (`scenery::skin`): shaded by its slope in the
/// classic look too, which otherwise draws faces in their flat colours. Not with `TAG_SMOKE`,
/// `TAG_DOT_SPOT` or `TAG_DOT`.
pub const TAG_HILLS: u32 = 1 << 16;
/// Bits of a per-vertex colour word: a field's crop rows run east-west (`WORD_FURROW_X`) or
/// north-south (`WORD_FURROW_Z`), for the ground detail (`scenery::geom::FURROW_X`). With
/// `WORD_WINDOWS`, `WORD_FURROW_X` marks a house's few windows (`scenery::geom::FEW_WINDOWS`).
pub const WORD_FURROW_X: u32 = 1 << 17;
pub const WORD_FURROW_Z: u32 = 1 << 18;
/// Bit of a per-vertex colour word: the scenery's ground (laid on the hills too), which takes
/// the ground detail at any height (elsewhere only the hills and what lies at the flat world's
/// level take it, not a ship's deck).
pub const WORD_GROUND: u32 = 1 << 19;
/// With `WORD_GROUND`: the ground surface's drawing key (`scenery::projection`) from this bit up.
pub const WORD_KEY_SHIFT: u32 = 21;
/// Bit of a per-vertex colour word: a building's wall with windows, lit at night
/// (`FX_CITY`; `scenery::geom::WINDOWS`).
pub const WORD_WINDOWS: u32 = 1 << 20;
/// With `WORD_WINDOWS`: the wall's outward direction from this bit up
/// (`scenery::geom::WALL_ANGLES` steps of the angle from x towards z).
pub const WORD_WALL_ANGLE: u32 = 21;
/// Bit of a per-vertex colour word (`ATTRIBUTE_PALETTE_WORD`, above the word itself): the
/// vertex is lit as flat ground whatever its face's slope (the hills' skirts, which only show in
/// the cracks between their chunks, in their chunk's mesh).
pub const WORD_FLAT_LIT: u32 = 1 << 16;
/// Mesh tag bit of meshes too big for one haze level (the coarse scenery blocks): each vertex
/// hazes by its own depth instead of the object origin's. Not with `TAG_SMOKE`,
/// `TAG_DOT_SPOT` or `TAG_DOT`, whose bits 16.. carry other things.
pub const TAG_VERTEX_HAZE: u32 = 1 << 30;

/// Switches every palette material to the shader variant with or without the lighting options
/// (also materials created later).
#[allow(clippy::too_many_arguments)]
pub fn sync_lighting(
    settings: Res<crate::settings::Settings>,
    scene: Option<Res<crate::menu_scene::MenuScene>>,
    theater: Option<Res<crate::world::Theater>>,
    palette: Option<Res<crate::palette::Palette>>,
    sky: Res<crate::sky::Sky>,
    weather: Res<crate::weather::WeatherState>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
) {
    // The scene behind the menu always has shadows.
    let shadows = settings.shadows || scene.is_some();
    let lit = (shadows as u32 * LIGHT_SHADOWS) | (settings.local_lights as u32 * LIGHT_LOCAL);
    let fx = fx_bits(&settings, theater.as_ref().map_or("", |t| t.id.as_str()));
    // The sky's own bits: the live background's by the sky now, its twins' fixed.
    let mut sky_variant = Vec::new();
    if let Some(p) = &palette {
        sky_variant.push((p.background.id(), sky_bits(&sky, &weather)));
        sky_variant.extend(p.background_twins.iter().map(|h| h.id()).zip(SKY_VARIANTS));
    }
    let want = |id: AssetId<PaletteMaterial>| {
        fx | sky_variant.iter().find(|(s, _)| *s == id).map_or(0, |(_, b)| *b)
    };
    let stale: Vec<_> = materials
        .iter()
        .filter(|(id, m)| m.params.lit != lit || m.params.fx != want(*id))
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut m) = materials.get_mut(id) {
            m.params.lit = lit;
            m.params.fx = want(id);
        }
    }
}
