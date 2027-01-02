//! Draws the world and the cockpit into the headset's images with OpenGL: both eyes in one
//! pass (GL_OVR_multiview2), multisampled in tile memory
//! (GL_OVR_multiview_multisampled_render_to_texture) so no multisampled image is stored, depth
//! invalidated at the end. That one pass a frame, straight into the runtime's image, is what
//! Valve's density map layers foveate where the eyes look.

use super::cloud_cover::{CloudCover, LEAST_SIZE};
use super::extract::{
    Clouds, DrawList, Effect, EffectItem, EguiView, GlassItem, Item, LitItem, ON_TOP, OWN_COLOURS,
    Offscreen,
};
use crate::palette_material::{
    FLAG_BACKGROUND, FLAG_CLOUD_SOFT, FLAG_DECK_THIN, FLAG_GLOW, FLAG_OCEAN, FLAG_WATER, FX_BURST,
    FX_CITY, FX_CLOUD_SHADOWS, FX_DETAIL, FX_GLASS, FX_MIST, FX_MODERN, FX_OCEAN, FX_SAND, FX_SKY,
    FX_STARS, FX_STRATUS, FX_WATER, SKY_VARIANTS, WORD_PER_VERTEX, WORD_WINDOWS,
};
use bevy::asset::AssetId;
use bevy::camera::primitives::Aabb;
use bevy::ecs::entity::Entity;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy_fast_clouds::{BlastLevel, PackedBlasts, blast, layered::noise, library};
use glow::HasContext;
use openxr as xr;
use std::collections::HashMap;
use std::ffi::c_void;

const PALETTE_SHADER: &str = include_str!("../../assets/shaders/gl/palette.glsl");
const LIT_SHADER: &str = include_str!("../../assets/shaders/gl/lit.glsl");
const GLASS_SHADER: &str = include_str!("../../assets/shaders/gl/glass.glsl");
const EFFECTS_SHADER: &str = include_str!("../../assets/shaders/gl/effects.glsl");
const EGUI_SHADER: &str = include_str!("../../assets/shaders/gl/egui.glsl");
const CLOUDS_SHADER: &str = include_str!("../../assets/shaders/gl/clouds.glsl");
const BLAST_SHADER: &str = include_str!("../../assets/shaders/gl/blast.glsl");
/// The night vision goggles' tube (goggles.rs `VR_TUBE_*`), in every program: where the goggles
/// see (palette.wgsl `nvg_seen`'s circle, a cone round each eye's axis in the headset).
const TUBE_GLSL: &str = r"
// The eye's tangents (left, right, down, up), per view.
uniform vec4 u_tube_fov[2];
// The tube's axis in the eye's space (y, z), the cosine of its half angle, 1 while it is on
// (0: the whole view through the goggles, as in the offscreen pictures).
uniform vec4 u_tube;
// The view's size (pixels), world units per metre.
uniform vec4 u_tube_px;

// The square of the angle of pixel `frag` off the tube's axis over its half angle (about).
float tube_r2(vec2 frag) {
    vec4 f = u_tube_fov[VIEW];
    vec2 t = mix(f.xz, f.yw, frag / u_tube_px.xy);
    float c = dot(normalize(vec3(t, -1.0)), vec3(0.0, u_tube.xy));
    return (1.0 - c) / (1.0 - u_tube.z);
}

bool in_tube(vec2 frag) {
    return u_tube.w == 0.0 || tube_r2(frag) < 1.0;
}
";
/// Near plane in the eye's space, as bevy_mod_xr's XR cameras (the rig's scale makes it more in
/// the world).
const NEAR: f32 = 0.1;
/// GL_LOWER_LEFT / GL_ZERO_TO_ONE (glClipControl, for reversed depth).
const LOWER_LEFT: u32 = 0x8CA1;
const ZERO_TO_ONE: u32 = 0x935F;
/// GL_TEXTURE_MAX_ANISOTROPY.
const MAX_ANISOTROPY: u32 = 0x84FE;
/// The texture unit holding the star catalogue's cells (`u_stars`) throughout: the others
/// use units 0 and 1.
const STAR_UNIT: u32 = 2;
/// The texture units of the ocean's displacement, derivatives and open water mask
/// (`u_ocean_disp`, `u_ocean_deriv`, `u_ocean_mask`) throughout.
const OCEAN_UNITS: [u32; 3] = [3, 4, 5];
/// The clouds' shapes, light and noise.
const CLOUD_UNITS: [u32; 3] = [6, 7, 8];
/// The sheet clouds' patterns (`u_cloud_sheets`) throughout.
const SHEET_UNIT: u32 = 9;
/// The blasts' uniform block's binding (the clouds' noise unit holds their noise too).
const BLAST_BLOCK: u32 = 2;

pub(super) type MultiviewFn = unsafe extern "system" fn(u32, u32, u32, i32, i32, i32);
pub(super) type MultisampleMultiviewFn =
    unsafe extern "system" fn(u32, u32, u32, i32, i32, i32, i32);
type ClipControlFn = unsafe extern "system" fn(u32, u32);

struct GpuMesh {
    vao: glow::VertexArray,
    buffers: Vec<glow::Buffer>,
    count: i32,
    indexed: Option<u32>,
    mode: u32,
    /// Carries a colour per vertex (batched dot lights).
    colours: bool,
    /// Among its vertices' colours are faces with holes (`holed`), walls with windows or glass
    /// (`walled`).
    holes: bool,
    walls: bool,
    /// The sides of the box round its vertices.
    size: Vec3,
}

/// A shader program and its uniforms (those it lacks are None).
pub(super) struct Program {
    pub(super) program: glow::Program,
    view_proj: Option<glow::UniformLocation>,
    eye: Option<glow::UniformLocation>,
    forward: Option<glow::UniformLocation>,
    model: Option<glow::UniformLocation>,
    word: Option<glow::UniformLocation>,
    flags: Option<glow::UniformLocation>,
    normal: Option<glow::UniformLocation>,
    base: Option<glow::UniformLocation>,
    emissive: Option<glow::UniformLocation>,
    cutoff: Option<glow::UniformLocation>,
    night: Option<glow::UniformLocation>,
    flood: Option<glow::UniformLocation>,
    gain: Option<glow::UniformLocation>,
    local: Option<glow::UniformLocation>,
    tint: Option<glow::UniformLocation>,
    proj: Option<glow::UniformLocation>,
    style: Option<glow::UniformLocation>,
    video_proj: Option<glow::UniformLocation>,
    viewport: Option<glow::UniformLocation>,
    proj_y: Option<glow::UniformLocation>,
    dot_colour: Option<glow::UniformLocation>,
    right: Option<glow::UniformLocation>,
    up: Option<glow::UniformLocation>,
    raw: Option<glow::UniformLocation>,
    screen: Option<glow::UniformLocation>,
    first: Option<glow::UniformLocation>,
    straight: Option<glow::UniformLocation>,
    tube_fov: Option<glow::UniformLocation>,
    tube: Option<glow::UniformLocation>,
    tube_px: Option<glow::UniformLocation>,
}

/// What a program of the palette shader draws (palette.glsl).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Kind {
    /// Anything: water, faces with holes.
    Object,
    /// Neither water nor with holes.
    Solid,
    /// Solid, and neither with windows nor glass: most of the ground.
    Plain,
    /// An aircraft in a livery.
    Livery,
    Background,
    Cloud,
    Dot,
}

/// The lighting options are on (with the `FX_*` bits).
const FX_LIT: u32 = 1 << 31;

/// The effects a palette program is compiled with or without, as the shader names them.
const FEATURES: [(u32, &str); 14] = [
    (FX_MODERN, "MODERN"),
    (FX_LIT, "LIT"),
    (FX_MIST, "MIST"),
    (FX_CLOUD_SHADOWS, "CLOUD_SHADOWS"),
    (FX_BURST, "BURST"),
    (FX_SKY, "SKY_FX"),
    (FX_SAND, "SAND"),
    (FX_STARS, "STARS"),
    (FX_STRATUS, "STRATUS"),
    (FX_DETAIL, "DETAIL"),
    (FX_GLASS, "GLASS"),
    (FX_WATER, "WATER"),
    (FX_OCEAN, "OCEAN"),
    (FX_CITY, "CITY"),
];

impl Kind {
    fn defines(self) -> &'static str {
        match self {
            Kind::Object => "",
            Kind::Solid => "#define SOLID\n",
            Kind::Plain => "#define SOLID\n#define PLAIN\n",
            Kind::Livery => "#define LIVERY\n",
            Kind::Background => "#define BACKGROUND\n",
            Kind::Cloud => "#define CLOUD\n",
            Kind::Dot => "#define DOT\n",
        }
    }

    /// Those of the effects `fx` that make a difference to it.
    fn features(self, fx: u32) -> u32 {
        let all = FX_MODERN | FX_MIST | FX_CLOUD_SHADOWS | FX_BURST;
        let ground = all | FX_LIT | FX_DETAIL;
        fx & match self {
            Kind::Object => ground | FX_GLASS | FX_WATER | FX_OCEAN | FX_CITY,
            Kind::Solid | Kind::Livery => ground | FX_GLASS | FX_CITY,
            Kind::Plain => ground,
            Kind::Background => ground | FX_SKY | FX_SAND | FX_STARS | FX_STRATUS,
            Kind::Cloud | Kind::Dot => all,
        }
    }
}

/// The world's shader programs, for both eyes at once or for one view.
struct Programs {
    /// The palette shader's, by kind and effects (`Kind::features`), compiled when first wanted.
    palette: HashMap<(Kind, u32), Program>,
    /// Of those, the ones no frame was drawn with yet.
    fresh: Vec<(Kind, u32)>,
    effects: Vec<Program>,
    /// For one view (not both eyes).
    single: bool,
}

impl Programs {
    fn new(gl: &glow::Context, single: bool) -> Result<Self, String> {
        let one = if single { "#define SINGLE\n" } else { "" };
        let effects = ["PARTICLE", "TRAIL", "ROTOR", "BOLT", "FLAME", "BEAM", "CONE"]
            .iter()
            .map(|d| compile(gl, EFFECTS_SHADER, &format!("{one}#define {d}")))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Programs { palette: HashMap::default(), fresh: Vec::new(), effects, single })
    }

    /// Compiles what is missing to draw with the effects `fx`, all of it at once: nothing may wait
    /// for a compiler in flight. So also what comes and goes there: the lighting (the moon
    /// taking over from the sun switches it on), stars and stratus. The aircraft's with a livery
    /// only with `liveries`.
    fn want(&mut self, gl: &glow::Context, fx: u32, liveries: bool) -> Result<(), String> {
        let kinds = [Kind::Object, Kind::Solid, Kind::Plain, Kind::Cloud, Kind::Dot];
        let kinds = || kinds.into_iter().chain(liveries.then_some(Kind::Livery));
        let sky = SKY_VARIANTS.map(|v| fx & !(FX_STARS | FX_STRATUS) | v);
        for lit in [0, if fx & FX_MODERN != 0 { FX_LIT } else { 0 }] {
            let sky = sky.iter().map(|fx| (Kind::Background, *fx));
            for (kind, fx) in kinds().map(|k| (k, fx)).chain(sky) {
                let key = (kind, kind.features(fx ^ lit));
                if self.palette.contains_key(&key) {
                    continue;
                }
                let one = if self.single { "#define SINGLE\n" } else { "" };
                let mut defines = format!("{one}{}", kind.defines());
                for (bit, name) in FEATURES {
                    defines += &format!("const bool {name} = {};\n", key.1 & bit != 0);
                }
                self.palette.insert(key, compile(gl, PALETTE_SHADER, &defines)?);
                self.fresh.push(key);
            }
        }
        Ok(())
    }

    /// The program drawing `kind` with the effects `fx` (after `want`).
    fn get(&self, kind: Kind, fx: u32) -> Option<&Program> {
        self.palette.get(&(kind, kind.features(fx)))
    }

    fn all(&self) -> impl Iterator<Item = &Program> {
        self.palette.values().chain(&self.effects)
    }
}

/// A mesh's data for the render thread.
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Option<Vec<[f32; 3]>>,
    pub uvs: Option<Vec<[f32; 2]>>,
    /// Colour word per vertex of a mesh of several colours (`ATTRIBUTE_PALETTE_WORD`).
    pub words: Option<Vec<u32>>,
    /// Batched dot lights' palette colour per vertex (dots.rs `ATTRIBUTE_DOT_COLOUR`).
    pub colours: Option<Vec<u32>>,
    /// Effects' attributes: shader location, components, values.
    pub extra: Vec<(u32, i32, Vec<f32>)>,
    pub indices: Option<Indices>,
    pub topology: PrimitiveTopology,
}

/// An RGBA8 (or one-channel R8) image for the render thread: its mip levels' pixels one after
/// the other.
pub struct TextureData {
    pub size: (u32, u32),
    pub levels: u32,
    pub data: Vec<u8>,
    pub srgb: bool,
    /// R8: one byte a pixel.
    pub one_channel: bool,
    pub nearest: bool,
    pub anisotropy: u16,
}

/// Meshes and images coming and going, from the main thread.
pub enum AssetMsg {
    Mesh(AssetId<Mesh>, MeshData),
    ForgetMesh(AssetId<Mesh>),
    Texture(AssetId<Image>, TextureData),
    ForgetTexture(AssetId<Image>),
}

/// An eye in the world: world to clip, its position and view direction.
#[derive(Clone, Copy)]
pub struct EyeView {
    pub view_proj: Mat4,
    /// The projection's tangents: left, right, down, up.
    pub tan: Vec4,
    /// The eye's right and up directions.
    pub right: Vec3,
    pub up: Vec3,
    /// The projection's y scale.
    pub proj_y: f32,
    pub eye: Vec3,
    pub forward: Vec3,
    /// World units per view unit (the rig's scale in VR).
    pub scale: f32,
}

/// The eyes of `views` (local space) in the world, from the rig's tracking root `rig` (the eye
/// camera, at the cockpit's eye point and the recentring offset); their fields of view
/// `widen`ed.
pub fn eye_views(rig: Mat4, views: &[xr::View], widen: f32) -> Vec<EyeView> {
    views
        .iter()
        .take(2)
        .map(|v| {
            let (p, q) = pose(v);
            let world_from_eye = rig * Transform::from_translation(p).with_rotation(q).to_matrix();
            let proj = projection(v.fov, widen);
            let f = v.fov;
            let tan = Vec4::new(f.angle_left, f.angle_right, f.angle_down, f.angle_up)
                .to_array()
                .map(|a| a.tan() * widen);
            EyeView {
                view_proj: proj * world_from_eye.inverse(),
                tan: Vec4::from_array(tan),
                right: world_from_eye.x_axis.truncate().normalize(),
                up: world_from_eye.y_axis.truncate().normalize(),
                proj_y: proj.y_axis.y,
                eye: world_from_eye.w_axis.truncate(),
                forward: -world_from_eye.z_axis.truncate().normalize(),
                scale: world_from_eye.z_axis.truncate().length(),
            }
        })
        .collect()
}

/// The view of a camera at `world_from_view` with a perspective projection (vertical field of
/// view `fov`, `aspect`, `near`).
pub fn camera_view(world_from_view: Mat4, fov: f32, aspect: f32, near: f32) -> EyeView {
    let t = (fov * 0.5).tan();
    let proj = projection_tan(-t * aspect, t * aspect, -t, t, near);
    EyeView {
        view_proj: proj * world_from_view.inverse(),
        tan: Vec4::new(-t * aspect, t * aspect, -t, t),
        proj_y: proj.y_axis.y,
        right: world_from_view.x_axis.truncate().normalize(),
        up: world_from_view.y_axis.truncate().normalize(),
        eye: world_from_view.w_axis.truncate(),
        forward: -world_from_view.z_axis.truncate().normalize(),
        scale: world_from_view.z_axis.truncate().length(),
    }
}

/// A view's pose as position and rotation.
pub fn pose(v: &xr::View) -> (Vec3, Quat) {
    let p = v.pose.position;
    let o = v.pose.orientation;
    (Vec3::new(p.x, p.y, p.z), Quat::from_xyzw(o.x, o.y, o.z, o.w))
}

/// Per-frame counts for the log.
#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub draws: u32,
    pub culled: u32,
    /// Distinct meshes among the world's and the dots' draws (what instancing would draw).
    pub meshes: u32,
    /// GPU time of a frame drawn a few frames ago (timestamps before and after its pass).
    pub gpu_ms: Option<f32>,
}

/// Byte offsets of `Globals.params.w` (modern shading) and `Globals.ambient.w` (the lighting
/// flags): after the palette and the sky and ground bands; sun between them.
const PARAMS_W: usize = 264 * 16 + 12;
const AMBIENT_W: usize = 266 * 16 + 12;
/// Byte offsets from the end of `Globals.reflections` (x: on glass, y: on water), the last vec4,
/// and of `Globals.ground_detail.x` (the ground detail on), before it.
const REFLECTIONS_FROM_END: usize = 16;
const GROUND_DETAIL_FROM_END: usize = 32;

/// The effects to draw with: `fx` (`DrawList::fx`), and by `globals` those that also change with
/// the view (a preview has globals of its own).
fn features(globals: &[u8], fx: u32) -> u32 {
    let on = |at: Option<usize>| {
        at.and_then(|at| globals.get(at..at + 4))
            .is_some_and(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]) != 0.0)
    };
    let end = |from: usize| globals.len().checked_sub(from);
    [
        (FX_MODERN, on(Some(PARAMS_W))),
        (FX_LIT, on(Some(AMBIENT_W))),
        (FX_DETAIL, on(end(GROUND_DETAIL_FROM_END))),
        (FX_GLASS, on(end(REFLECTIONS_FROM_END))),
        (FX_WATER, on(end(REFLECTIONS_FROM_END - 4))),
    ]
    .into_iter()
    .fold(fx, |fx, (bit, on)| if on { fx | bit } else { fx & !bit })
}

/// Words (4 bytes) of an instance in the instance buffer: the model matrix and the mesh tag.
const INSTANCE_WORDS: usize = 17;

/// Palette meshes of one mesh and material: their instances' place in the instance buffer.
struct Group {
    mesh: AssetId<Mesh>,
    word: u32,
    flags: u32,
    livery: Option<AssetId<Image>>,
    first: usize,
    count: usize,
    /// Square of the nearest instance's distance.
    near: f32,
}

/// Whether a colour word's face has holes (0xFB hidden, 0xFC checker; palette.rs `Fill`).
fn holed(word: u32) -> bool {
    matches!(word >> 8 & 0xFF, 0xFB | 0xFC)
}

/// Whether a vertex's colour word is a wall's with windows, or glass (palette.glsl `WALLS`).
fn walled(word: u32) -> bool {
    word & WORD_WINDOWS != 0 || matches!(word & 0xFFFF, 0xFF90 | 0xFF91)
}

/// `items` grouped by mesh and material, their instances appended to `instances`.
fn groups<'a>(items: impl Iterator<Item = &'a Item>, instances: &mut Vec<u32>) -> Vec<Group> {
    let mut items: Vec<&Item> = items.collect();
    items.sort_unstable_by_key(|i| (i.livery, i.mesh, i.word, i.flags));
    let mut out: Vec<Group> = Vec::new();
    for i in items {
        let first = instances.len() / INSTANCE_WORDS;
        instances.extend(i.model.to_cols_array().map(f32::to_bits));
        instances.push(i.tag);
        match out.last_mut() {
            Some(g)
                if (g.livery, g.mesh, g.word, g.flags) == (i.livery, i.mesh, i.word, i.flags) =>
            {
                g.count += 1
            }
            _ => out.push(Group {
                mesh: i.mesh,
                word: i.word,
                flags: i.flags,
                livery: i.livery,
                first,
                count: 1,
                near: 0.0,
            }),
        }
    }
    out
}

/// Frames of GPU timestamps in flight: read back this many frames after they were taken.
const TIMERS: usize = 4;

/// `SM89_GL_TIMER=1`: GPU timestamps around each frame's pass, for the log's GPU time. Off by
/// default: on the Steam Frame (Zink on Turnip) the CP's writes into their query pools fault
/// (kernel "gpu fault ... source=CP" every few seconds) and now and then lose the device.
fn timers_wanted() -> bool {
    std::env::var("SM89_GL_TIMER").is_ok_and(|v| v == "1")
}

/// The clouds' march's target: colour, distance and depth (closed where the cockpit hides them),
/// the framebuffer, the size.
#[derive(Clone, Copy)]
struct CloudTarget {
    colour: glow::Texture,
    distance: glow::Texture,
    depth: glow::Texture,
    fb: glow::Framebuffer,
    size: (u32, u32),
}

/// What a march left to composite over the eyes' image.
#[derive(Clone, Copy)]
struct March {
    target: CloudTarget,
    /// World units per view unit of the eyes it was marched for.
    scale: f32,
    /// The goggles' tube (`Clouds::goggles`).
    goggles: Vec4,
    /// Whether to even out the march's jitter.
    smooth: bool,
    /// The part of the image there can be any of it in (corner, size); None: all.
    area: Option<(IVec2, IVec2)>,
}

pub struct Renderer {
    pub gl: glow::Context,
    /// The world's programs for both eyes, and for the offscreen views.
    eyes: Programs,
    single: Programs,
    lit: Program,
    glass: Program,
    /// egui's program, its vertex array and buffers, and a white texture for its untextured
    /// meshes.
    egui: (Program, glow::VertexArray, glow::Buffer, glow::Buffer, glow::Texture),
    /// The clouds: programs by (march steps, scale, relief, fine, dither), their globals and
    /// volumes, and an empty vertex array (the boxes are made in the shader).
    cloud_programs: std::cell::RefCell<HashMap<(u32, u32, bool, bool, bool), Program>>,
    cloud_buffers: [glow::Buffer; 2],
    cloud_vao: glow::VertexArray,
    /// Their shapes, light, and classic mode's and the modern look's noise, made with the first
    /// clouds; which light each slot holds.
    cloud_textures: Option<([glow::Texture; 4], [u32; library::LIGHTS])>,
    /// The march's target (both eyes' layers) and the composite's program.
    cloud_target: Option<CloudTarget>,
    cloud_composite: Program,
    /// What the cockpit hides of them.
    cloud_cover: CloudCover,
    /// The goggles' tube's optics over the eyes' images (goggles.rs).
    goggles: super::goggles::GogglesPass,
    /// The VGA colours over the eyes' images (vga.rs).
    vga: super::vga::VgaPass,
    /// The big explosions: programs by detail (None: it doesn't compile), their uniform block,
    /// noise and target.
    blast_programs: HashMap<BlastLevel, Option<Program>>,
    blast_buffer: glow::Buffer,
    blast_noise: Option<glow::Texture>,
    blast_target: Option<CloudTarget>,
    /// The offscreen views' targets by image: a depth buffer and a framebuffer (the colour
    /// texture is in `textures`).
    targets: HashMap<AssetId<Image>, (glow::Renderbuffer, glow::Framebuffer, (u32, u32))>,
    globals: glow::Buffer,
    /// What was last uploaded into the ocean's textures (bound on `OCEAN_UNITS` for good).
    ocean_uploaded: (usize, usize),
    /// The palette meshes' instances of this frame: model matrix and mesh tag each.
    instances: glow::Buffer,
    meshes: HashMap<AssetId<Mesh>, GpuMesh>,
    textures: HashMap<AssetId<Image>, (glow::Texture, (u32, u32), u32)>,
    depth: Option<(glow::Texture, (u32, u32))>,
    framebuffers: HashMap<u32, glow::Framebuffer>,
    multiview: MultiviewFn,
    multisample: Option<MultisampleMultiviewFn>,
    samples: i32,
    pub stats: Stats,
    /// Images read back this frame (`DrawList::readbacks`): the entity and the pixels.
    pub readouts: Vec<(Entity, Vec<u8>)>,
    /// Timestamps before and after each frame's pass, a ring of `TIMERS` (none unless
    /// `timers_wanted`).
    timers: Vec<(glow::Query, glow::Query)>,
    frame: usize,
}

/// `shader` from the folder `SM89_GL_SHADERS` if that is set (development: no rebuild to change
/// one).
fn dev_source(shader: &str) -> std::borrow::Cow<'_, str> {
    // (Compared, not matched: a pattern may only be 100,000 bytes long.)
    let names = [
        (PALETTE_SHADER, "palette.glsl"),
        (CLOUDS_SHADER, "clouds.glsl"),
        (BLAST_SHADER, "blast.glsl"),
        (super::cloud_cover::SHADER, "cloud_cover.glsl"),
    ];
    let Some((_, name)) = names.into_iter().find(|(s, _)| *s == shader) else {
        return shader.into();
    };
    let file = std::env::var_os("SM89_GL_SHADERS").map(|dir| std::path::Path::new(&dir).join(name));
    match file.map(std::fs::read_to_string) {
        Some(Ok(source)) => source.into(),
        Some(Err(e)) => {
            warn!("glvr: {name}: {e}");
            shader.into()
        }
        None => shader.into(),
    }
}

pub(super) fn compile(gl: &glow::Context, shader: &str, defines: &str) -> Result<Program, String> {
    let shader = dev_source(shader);
    // SAFETY: the context is current; the shaders are this module's.
    unsafe {
        let program = gl.create_program()?;
        let mut shaders = Vec::new();
        for (kind, stage) in [(glow::VERTEX_SHADER, "VERTEX"), (glow::FRAGMENT_SHADER, "FRAGMENT")]
        {
            let s = gl.create_shader(kind)?;
            let views = if defines.contains("SINGLE") {
                "#define VIEW 0u\n"
            } else {
                "#extension GL_OVR_multiview2 : require\n#define VIEW gl_ViewID_OVR\n"
            };
            let source = format!(
                "#version 450 core\n{views}#define {stage}\n{defines}\n{TUBE_GLSL}\n{shader}"
            );
            gl.shader_source(s, &source);
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                return Err(format!("{stage} {defines}: {}", gl.get_shader_info_log(s)));
            }
            gl.attach_shader(program, s);
            shaders.push(s);
        }
        // (The shaders give their attributes' locations.)
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            return Err(format!("linking {defines}: {}", gl.get_program_info_log(program)));
        }
        for s in shaders {
            gl.delete_shader(s);
        }
        if let Some(index) = gl.get_uniform_block_index(program, "Globals") {
            gl.uniform_block_binding(program, index, 0);
        }
        if let Some(index) = gl.get_uniform_block_index(program, "CloudGlobals") {
            gl.uniform_block_binding(program, index, 1);
        }
        if let Some(index) = gl.get_uniform_block_index(program, "Blasts") {
            gl.uniform_block_binding(program, index, BLAST_BLOCK);
        }
        let at = |name: &str| gl.get_uniform_location(program, name);
        gl.use_program(Some(program));
        gl.uniform_1_i32(at("u_base_tex").as_ref(), 0);
        gl.uniform_1_i32(at("u_emissive_tex").as_ref(), 1);
        gl.uniform_1_i32(at("u_livery").as_ref(), 0);
        gl.uniform_1_i32(at("u_video_tex").as_ref(), 1);
        gl.uniform_1_i32(at("u_stars").as_ref(), STAR_UNIT as i32);
        gl.uniform_1_i32(at("u_cloud_sheets").as_ref(), SHEET_UNIT as i32);
        for (name, unit) in
            ["u_ocean_disp", "u_ocean_deriv", "u_ocean_mask"].iter().zip(OCEAN_UNITS)
        {
            gl.uniform_1_i32(at(name).as_ref(), unit as i32);
        }
        Ok(Program {
            program,
            view_proj: at("u_view_proj"),
            eye: at("u_eye"),
            forward: at("u_forward"),
            model: at("u_model"),
            word: at("u_word"),
            flags: at("u_flags"),
            normal: at("u_normal"),
            base: at("u_base"),
            emissive: at("u_emissive"),
            cutoff: at("u_cutoff"),
            night: at("u_night"),
            flood: at("u_flood"),
            gain: at("u_gain"),
            local: at("u_local"),
            tint: at("u_tint"),
            proj: at("u_proj"),
            style: at("u_style"),
            video_proj: at("u_video_proj"),
            viewport: at("u_viewport"),
            proj_y: at("u_proj_y"),
            dot_colour: at("u_dot_colour"),
            right: at("u_right"),
            up: at("u_up"),
            raw: at("u_raw"),
            screen: at("u_screen"),
            first: at("u_first"),
            straight: at("u_straight"),
            tube_fov: at("u_tube_fov"),
            tube: at("u_tube"),
            tube_px: at("u_tube_px"),
        })
    }
}

/// The projection of an eye with field of view `fov` (its tangents times `widen`): reversed
/// depth, infinitely far.
fn projection(fov: xr::Fovf, widen: f32) -> Mat4 {
    let (l, r) = (fov.angle_left.tan() * widen, fov.angle_right.tan() * widen);
    let (d, u) = (fov.angle_down.tan() * widen, fov.angle_up.tan() * widen);
    projection_tan(l, r, d, u, NEAR)
}

/// The projection with the edges' tangents l, r, d, u: reversed depth, infinitely far.
fn projection_tan(l: f32, r: f32, d: f32, u: f32, near: f32) -> Mat4 {
    let (w, h) = (r - l, u - d);
    Mat4::from_cols(
        Vec4::new(2.0 / w, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 2.0 / h, 0.0, 0.0),
        Vec4::new((r + l) / w, (u + d) / h, 0.0, -1.0),
        Vec4::new(0.0, 0.0, near, 0.0),
    )
}

/// The six planes of the frustum of `m` (world to clip, reversed depth), each as
/// (normal, distance) with the inside positive; the far plane is left out.
pub fn planes(m: Mat4) -> [Vec4; 5] {
    let r = |i: usize| m.row(i);
    [r(3) + r(0), r(3) - r(0), r(3) + r(1), r(3) - r(1), r(3) - r(2)]
}

/// Whether the box `aabb` in the space of `t` is at least partly inside `planes`.
pub fn inside(planes: &[Vec4; 5], t: &GlobalTransform, aabb: &Aabb) -> bool {
    let m = t.affine();
    let centre = m.transform_point3a(aabb.center);
    let he = aabb.half_extents;
    let (x, y, z) = (m.matrix3.x_axis.abs(), m.matrix3.y_axis.abs(), m.matrix3.z_axis.abs());
    let extent = x * he.x + y * he.y + z * he.z;
    planes.iter().all(|p| {
        let n = bevy::math::Vec3A::from(p.truncate());
        n.dot(centre) + n.abs().dot(extent) + p.w >= 0.0
    })
}

/// The second longest side of a box with sides `size` as `model` scales it.
fn second_side(size: Vec3, model: &Mat4) -> f32 {
    let scale = |k: usize| model.col(k).truncate().length();
    let mut sides = [size.x * scale(0), size.y * scale(1), size.z * scale(2)];
    sides.sort_by(f32::total_cmp);
    sides[1]
}

/// The part of the eyes' views (0..1 from the lower left) the blasts' boxes cover in either;
/// None: none of them is in view.
fn blast_bounds(b: &PackedBlasts, eyes: &[EyeView]) -> Option<(Vec2, Vec2)> {
    let mut all: Option<(Vec2, Vec2)> = None;
    for e in eyes {
        for &(min, max) in &b.boxes {
            let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
            let mut behind = 0;
            for k in 0..8 {
                let at = Vec3::new(
                    if k & 1 == 0 { min.x } else { max.x },
                    if k & 2 == 0 { min.y } else { max.y },
                    if k & 4 == 0 { min.z } else { max.z },
                );
                let p = e.view_proj * at.extend(1.0);
                if p.w <= 1e-4 {
                    behind += 1;
                    continue;
                }
                let p = p.truncate().truncate() / p.w * 0.5 + 0.5;
                (lo, hi) = (lo.min(p), hi.max(p));
            }
            if behind == 8 {
                continue;
            }
            // Reaching behind the eye: it may be anywhere.
            if behind > 0 {
                (lo, hi) = (Vec2::ZERO, Vec2::ONE);
            }
            (lo, hi) = (lo.max(Vec2::ZERO), hi.min(Vec2::ONE));
            if lo.x < hi.x && lo.y < hi.y {
                let (a, z) = all.unwrap_or((lo, hi));
                all = Some((a.min(lo), z.max(hi)));
            }
        }
    }
    all
}

/// Words of a cloud in `Clouds::volumes` (its box's corners in the first and fifth to seventh).
const CLOUD_WORDS: usize = 4 * bevy_fast_clouds::render::VOLUME_TEXELS;

/// The clouds whose box reaches into the view of either eye, however little of it, in their order
/// (those outside, then those around the eye), and the two batches. None: no cloud in view.
fn clouds_in_view(c: &Clouds, eyes: &[EyeView]) -> Option<(Vec<u32>, [(u32, u32); 2])> {
    let views: Vec<[Vec4; 5]> = eyes.iter().map(|e| planes(e.view_proj)).collect();
    let mut out = Vec::with_capacity(c.volumes.len());
    let batches = c.batches.map(|(first, count)| {
        let start = out.len() / CLOUD_WORDS;
        let words = first as usize * CLOUD_WORDS..(first + count) as usize * CLOUD_WORDS;
        for v in c.volumes[words].chunks_exact(CLOUD_WORDS) {
            let at = |k: usize| Vec3::from_array(std::array::from_fn(|i| f32::from_bits(v[k + i])));
            let aabb = Aabb::from_min_max(at(0), at(4));
            if views.iter().any(|f| inside(f, &GlobalTransform::IDENTITY, &aabb)) {
                out.extend_from_slice(v);
            }
        }
        (start as u32, (out.len() / CLOUD_WORDS - start) as u32)
    });
    (!out.is_empty()).then_some((out, batches))
}

impl Renderer {
    pub fn new(
        gl: glow::Context,
        get: impl Fn(&str) -> *const c_void,
        samples: i32,
    ) -> Result<Self, String> {
        let exts = gl.supported_extensions();
        if !exts.contains("GL_OVR_multiview2") {
            return Err("OpenGL has no GL_OVR_multiview2".into());
        }
        // SAFETY: the context is current.
        let (renderer, version) = unsafe {
            (gl.get_parameter_string(glow::RENDERER), gl.get_parameter_string(glow::VERSION))
        };
        let msrtt = exts.contains("GL_OVR_multiview_multisampled_render_to_texture");
        info!("glvr: {renderer}, OpenGL {version}; multiview MSRTT {msrtt}");
        let load = |name: &str| {
            let f = get(name);
            (!f.is_null()).then_some(f)
        };
        // SAFETY: the extensions' entry points, with their signatures.
        let (multiview, multisample, clip_control) = unsafe {
            (
                std::mem::transmute::<*const c_void, MultiviewFn>(
                    load("glFramebufferTextureMultiviewOVR")
                        .ok_or("no glFramebufferTextureMultiviewOVR")?,
                ),
                load("glFramebufferTextureMultisampleMultiviewOVR")
                    .filter(|_| msrtt)
                    .map(|f| std::mem::transmute::<*const c_void, MultisampleMultiviewFn>(f)),
                std::mem::transmute::<*const c_void, ClipControlFn>(
                    load("glClipControl").ok_or("no glClipControl")?,
                ),
            )
        };
        // SAFETY: as above.
        unsafe { clip_control(LOWER_LEFT, ZERO_TO_ONE) };
        let eyes = Programs::new(&gl, false)?;
        let single = Programs::new(&gl, true)?;
        let lit_defines = format!("#define MIP_BIAS {:.3}", crate::camera::VR_MIP_BIAS);
        let lit = compile(&gl, LIT_SHADER, &lit_defines)?;
        let glass = compile(&gl, GLASS_SHADER, "")?;
        let egui = Self::egui_setup(&gl)?;
        let cloud_composite = compile(&gl, CLOUDS_SHADER, "#define COMPOSITE")?;
        let cloud_cover = CloudCover::new(&gl)?;
        let goggles = super::goggles::GogglesPass::new(&gl)?;
        let vga = super::vga::VgaPass::new(&gl)?;
        // SAFETY: the context is current.
        let (cloud_buffers, cloud_vao) =
            unsafe { ([gl.create_buffer()?, gl.create_buffer()?], gl.create_vertex_array()?) };

        // SAFETY: the context is current.
        let (globals, instances, blast_buffer) =
            unsafe { (gl.create_buffer()?, gl.create_buffer()?, gl.create_buffer()?) };
        Self::star_grid(&gl)?;
        Self::cloud_sheets(&gl)?;
        Self::ocean_textures(&gl)?;
        let samples = if multisample.is_some() { samples } else { 0 };
        // SAFETY: the context is current.
        let timers = unsafe {
            (0..if timers_wanted() { TIMERS } else { 0 })
                .map(|_| Ok((gl.create_query()?, gl.create_query()?)))
                .collect::<Result<Vec<_>, String>>()?
        };
        Ok(Renderer {
            gl,
            eyes,
            single,
            lit,
            glass,
            egui,
            cloud_programs: Default::default(),
            cloud_buffers,
            cloud_vao,
            cloud_textures: None,
            cloud_cover,
            cloud_target: None,
            cloud_composite,
            goggles,
            vga,
            blast_programs: HashMap::new(),
            blast_buffer,
            blast_noise: None,
            blast_target: None,
            targets: HashMap::new(),
            globals,
            ocean_uploaded: (0, 0),
            instances,
            meshes: HashMap::new(),
            textures: HashMap::new(),
            depth: None,
            framebuffers: HashMap::new(),
            multiview,
            multisample,
            samples,
            stats: Stats::default(),
            readouts: Vec::new(),
            timers,
            frame: 0,
        })
    }

    /// Takes a mesh or an image from the main thread, or drops one.
    pub fn apply(&mut self, msg: AssetMsg) {
        match msg {
            AssetMsg::Mesh(id, data) => {
                self.drop_mesh(id);
                if let Some(gpu) = Self::upload(&self.gl, &data) {
                    self.meshes.insert(id, gpu);
                }
            }
            AssetMsg::ForgetMesh(id) => self.drop_mesh(id),
            AssetMsg::Texture(id, data) => self.upload_texture(id, &data),
            AssetMsg::ForgetTexture(id) => {
                if let Some((t, _, _)) = self.textures.remove(&id) {
                    // SAFETY: the context is current; the texture is this renderer's.
                    unsafe { self.gl.delete_texture(t) };
                }
            }
        }
    }

    fn drop_mesh(&mut self, id: AssetId<Mesh>) {
        if let Some(m) = self.meshes.remove(&id) {
            // SAFETY: the context is current; the objects are this renderer's.
            unsafe {
                self.gl.delete_vertex_array(m.vao);
                for b in m.buffers {
                    self.gl.delete_buffer(b);
                }
            }
        }
    }

    fn upload(gl: &glow::Context, mesh: &MeshData) -> Option<GpuMesh> {
        let positions = &mesh.positions;
        let corner = |least: fn(Vec3, Vec3) -> Vec3| {
            positions.iter().map(|p| Vec3::from_array(*p)).reduce(least).unwrap_or_default()
        };
        let size = corner(Vec3::max) - corner(Vec3::min);
        let mode = match mesh.topology {
            PrimitiveTopology::TriangleList => glow::TRIANGLES,
            PrimitiveTopology::TriangleStrip => glow::TRIANGLE_STRIP,
            PrimitiveTopology::LineList => glow::LINES,
            PrimitiveTopology::LineStrip => glow::LINE_STRIP,
            PrimitiveTopology::PointList => glow::POINTS,
        };
        // SAFETY: the context is current; the data outlives the calls.
        unsafe {
            let vao = gl.create_vertex_array().ok()?;
            gl.bind_vertex_array(Some(vao));
            let mut buffers = Vec::new();
            let mut attribute = |location: u32, components: i32, bytes: &[u8]| -> Option<()> {
                let vbo = gl.create_buffer().ok()?;
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(location, components, glow::FLOAT, false, 0, 0);
                buffers.push(vbo);
                Some(())
            };
            let bytes =
                |v: &[f32]| std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), v.len() * 4);
            attribute(0, 3, bytes(positions.as_flattened()))?;
            if let Some(n) = &mesh.normals {
                attribute(1, 3, bytes(n.as_flattened()))?;
            }
            if let Some(uv) = &mesh.uvs {
                attribute(2, 2, bytes(uv.as_flattened()))?;
            }
            for (location, n, values) in &mesh.extra {
                attribute(*location, *n, bytes(values))?;
            }
            if let Some(c) = &mesh.colours {
                let vbo = gl.create_buffer().ok()?;
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
                let b = std::slice::from_raw_parts(c.as_ptr().cast::<u8>(), c.len() * 4);
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, b, glow::STATIC_DRAW);
                gl.enable_vertex_attrib_array(3);
                gl.vertex_attrib_pointer_i32(3, 1, glow::UNSIGNED_INT, 0, 0);
                buffers.push(vbo);
            }
            if let Some(w) = &mesh.words {
                let vbo = gl.create_buffer().ok()?;
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
                let b = std::slice::from_raw_parts(w.as_ptr().cast::<u8>(), w.len() * 4);
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, b, glow::STATIC_DRAW);
                gl.enable_vertex_attrib_array(9);
                gl.vertex_attrib_pointer_i32(9, 1, glow::UNSIGNED_INT, 0, 0);
                buffers.push(vbo);
            }
            let (count, indexed) = match &mesh.indices {
                Some(indices) => {
                    let ebo = gl.create_buffer().ok()?;
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
                    buffers.push(ebo);
                    match indices {
                        Indices::U16(i) => {
                            let b =
                                std::slice::from_raw_parts(i.as_ptr().cast::<u8>(), i.len() * 2);
                            gl.buffer_data_u8_slice(
                                glow::ELEMENT_ARRAY_BUFFER,
                                b,
                                glow::STATIC_DRAW,
                            );
                            (i.len() as i32, Some(glow::UNSIGNED_SHORT))
                        }
                        Indices::U32(i) => {
                            let b =
                                std::slice::from_raw_parts(i.as_ptr().cast::<u8>(), i.len() * 4);
                            gl.buffer_data_u8_slice(
                                glow::ELEMENT_ARRAY_BUFFER,
                                b,
                                glow::STATIC_DRAW,
                            );
                            (i.len() as i32, Some(glow::UNSIGNED_INT))
                        }
                    }
                }
                None => (positions.len() as i32, None),
            };
            gl.bind_vertex_array(None);
            Some(GpuMesh {
                vao,
                buffers,
                count,
                indexed,
                mode,
                colours: mesh.colours.is_some(),
                holes: mesh.words.as_ref().is_some_and(|w| w.iter().any(|w| holed(*w))),
                walls: mesh.words.as_ref().is_some_and(|w| w.iter().any(|w| walled(*w))),
                size,
            })
        }
    }

    /// The ocean's textures: the cascades' arrays with their mip levels, and the
    /// open water mask, on `OCEAN_UNITS` for good (filled by `upload_ocean`).
    fn ocean_textures(gl: &glow::Context) -> Result<(), String> {
        use crate::ocean::{mask, spectrum::CASCADE_LENGTHS, worker};
        // SAFETY: the context is current.
        unsafe {
            for (i, unit) in OCEAN_UNITS.into_iter().enumerate() {
                let t = gl.create_texture()?;
                gl.active_texture(glow::TEXTURE0 + unit);
                let (target, wrap, min) = if i < 2 {
                    gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
                    gl.tex_storage_3d(
                        glow::TEXTURE_2D_ARRAY,
                        worker::MIPS as i32,
                        glow::RGBA16F,
                        worker::N as i32,
                        worker::N as i32,
                        CASCADE_LENGTHS.len() as i32,
                    );
                    (glow::TEXTURE_2D_ARRAY, glow::REPEAT, glow::LINEAR_MIPMAP_LINEAR)
                } else {
                    gl.bind_texture(glow::TEXTURE_2D, Some(t));
                    let s = mask::SIZE as i32;
                    gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, s, s);
                    (glow::TEXTURE_2D, glow::CLAMP_TO_EDGE, glow::LINEAR)
                };
                for (param, value) in [
                    (glow::TEXTURE_MIN_FILTER, min),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, wrap),
                    (glow::TEXTURE_WRAP_T, wrap),
                ] {
                    gl.tex_parameter_i32(target, param, value as i32);
                }
            }
            gl.active_texture(glow::TEXTURE0);
            Ok(())
        }
    }

    /// The ocean's new surface and mask into its textures (each once).
    fn upload_ocean(&mut self, list: &DrawList) {
        use crate::ocean::{mask, spectrum::CASCADE_LENGTHS};
        let Some((textures, mask_now)) = &list.ocean else { return };
        let gl = &self.gl;
        let layers = CASCADE_LENGTHS.len() as i32;
        let tex_id = std::sync::Arc::as_ptr(textures) as usize;
        let mask_id = mask_now.as_ref().map_or(0, |m| std::sync::Arc::as_ptr(m) as usize);
        // SAFETY: the context is current; the textures are this renderer's, the bytes sized
        // by `worker::pack` (every level's layers in turn, RGBA16F).
        unsafe {
            if tex_id != self.ocean_uploaded.0 {
                for (unit, bytes) in OCEAN_UNITS.iter().zip([&textures.disp, &textures.deriv]) {
                    gl.active_texture(glow::TEXTURE0 + unit);
                    let mut at = 0;
                    let mut level = 0;
                    let mut s = crate::ocean::worker::N as i32;
                    while s >= 1 {
                        let len = (s * s * 8 * layers) as usize;
                        let Some(data) = bytes.get(at..at + len) else { break };
                        gl.tex_sub_image_3d(
                            glow::TEXTURE_2D_ARRAY,
                            level,
                            0,
                            0,
                            0,
                            s,
                            s,
                            layers,
                            glow::RGBA,
                            glow::HALF_FLOAT,
                            glow::PixelUnpackData::Slice(Some(data)),
                        );
                        at += len;
                        level += 1;
                        s /= 2;
                    }
                }
                self.ocean_uploaded.0 = tex_id;
            }
            if let Some(m) = mask_now
                && mask_id != self.ocean_uploaded.1
            {
                gl.active_texture(glow::TEXTURE0 + OCEAN_UNITS[2]);
                let s = mask::SIZE as i32;
                gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    0,
                    s,
                    s,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(&m.rgba)),
                );
                self.ocean_uploaded.1 = mask_id;
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    /// The star catalogue's cells (`stars::grid`) on texture unit `STAR_UNIT`, for good.
    fn star_grid(gl: &glow::Context) -> Result<(), String> {
        use crate::stars::{ROWS, WIDTH};
        // SAFETY: the context is current; the grid is WIDTH x ROWS RGBA8 texels.
        unsafe {
            let t = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + STAR_UNIT);
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, WIDTH as i32, ROWS as i32);
            for (param, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
                (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, param, value as i32);
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                WIDTH as i32,
                ROWS as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&crate::stars::grid().0)),
            );
            gl.active_texture(glow::TEXTURE0);
        }
        Ok(())
    }

    /// The sheet clouds' patterns (`weather::sheets`) on texture unit `SHEET_UNIT`, for good.
    fn cloud_sheets(gl: &glow::Context) -> Result<(), String> {
        use crate::weather::sheets::{ANISOTROPY, LAYERS, MIPS, SIZE, texels};
        let target = glow::TEXTURE_2D_ARRAY;
        // SAFETY: the context is current; `texels` holds every level of every layer, RGBA8.
        unsafe {
            let t = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + SHEET_UNIT);
            gl.bind_texture(target, Some(t));
            let size = SIZE as i32;
            gl.tex_storage_3d(target, MIPS as i32, glow::RGBA8, size, size, LAYERS as i32);
            for (param, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::REPEAT),
                (glow::TEXTURE_WRAP_T, glow::REPEAT),
            ] {
                gl.tex_parameter_i32(target, param, value as i32);
            }
            gl.tex_parameter_f32(target, MAX_ANISOTROPY, ANISOTROPY as f32);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let texels = texels();
            let mut left = &texels[..];
            for layer in 0..LAYERS as i32 {
                for level in 0..MIPS {
                    let size = SIZE >> level;
                    let (level_texels, rest) = left.split_at((size * size * 4) as usize);
                    left = rest;
                    let (level, size) = (level as i32, size as i32);
                    gl.tex_sub_image_3d(
                        target,
                        level,
                        0,
                        0,
                        layer,
                        size,
                        size,
                        1,
                        glow::RGBA,
                        glow::UNSIGNED_BYTE,
                        glow::PixelUnpackData::Slice(Some(level_texels)),
                    );
                }
            }
            gl.active_texture(glow::TEXTURE0);
        }
        Ok(())
    }

    /// Uploads image `id` (all its mip levels): into the texture it has if it is the same
    /// size, else a new one.
    fn upload_texture(&mut self, id: AssetId<Image>, data: &TextureData) {
        let gl = &self.gl;
        let (w, h) = data.size;
        let (internal, format, bytes) = match (data.one_channel, data.srgb) {
            (true, _) => (glow::R8, glow::RED, 1),
            (false, true) => (glow::SRGB8_ALPHA8, glow::RGBA, 4),
            (false, false) => (glow::RGBA8, glow::RGBA, 4),
        };
        // SAFETY: the context is current; the data covers the levels read.
        unsafe {
            let texture = match self.textures.get(&id) {
                Some(&(t, size, levels)) if size == data.size && levels == data.levels => t,
                old => {
                    if let Some(&(t, _, _)) = old {
                        gl.delete_texture(t);
                    }
                    let Ok(t) = gl.create_texture() else { return };
                    gl.bind_texture(glow::TEXTURE_2D, Some(t));
                    gl.tex_storage_2d(
                        glow::TEXTURE_2D,
                        data.levels as i32,
                        internal,
                        w as i32,
                        h as i32,
                    );
                    let (min, mag) = match (data.nearest, data.levels > 1) {
                        (true, true) => (glow::NEAREST_MIPMAP_NEAREST, glow::NEAREST),
                        (true, false) => (glow::NEAREST, glow::NEAREST),
                        (false, true) => (glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR),
                        (false, false) => (glow::LINEAR, glow::LINEAR),
                    };
                    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, min as i32);
                    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, mag as i32);
                    gl.tex_parameter_i32(
                        glow::TEXTURE_2D,
                        glow::TEXTURE_WRAP_S,
                        glow::CLAMP_TO_EDGE as i32,
                    );
                    gl.tex_parameter_i32(
                        glow::TEXTURE_2D,
                        glow::TEXTURE_WRAP_T,
                        glow::CLAMP_TO_EDGE as i32,
                    );
                    if data.anisotropy > 1 {
                        gl.tex_parameter_f32(
                            glow::TEXTURE_2D,
                            MAX_ANISOTROPY,
                            data.anisotropy as f32,
                        );
                    }
                    self.textures.insert(id, (t, data.size, data.levels));
                    t
                }
            };
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let (mut lw, mut lh, mut offset, mut uploaded) = (w as usize, h as usize, 0, 0);
            for level in 0..data.levels {
                let len = lw * lh * bytes;
                let Some(pixels) = data.data.get(offset..offset + len) else { break };
                uploaded += 1;
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    level as i32,
                    0,
                    0,
                    lw as i32,
                    lh as i32,
                    format,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(pixels)),
                );
                offset += len;
                (lw, lh) = ((lw / 2).max(1), (lh / 2).max(1));
            }
            // Levels the image doesn't carry are made from the first.
            if uploaded > 0 && uploaded < data.levels {
                gl.generate_mipmap(glow::TEXTURE_2D);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    /// The framebuffer drawing into image `texture` (both layers), multisampled in tile memory.
    fn framebuffer(
        &mut self,
        texture: glow::Texture,
        size: (u32, u32),
    ) -> Result<glow::Framebuffer, String> {
        let gl = &self.gl;
        if self.depth.is_none_or(|(_, s)| s != size) {
            // SAFETY: the context is current.
            unsafe {
                let depth = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(depth));
                gl.tex_storage_3d(
                    glow::TEXTURE_2D_ARRAY,
                    1,
                    glow::DEPTH_COMPONENT32F,
                    size.0 as i32,
                    size.1 as i32,
                    2,
                );
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
                self.depth = Some((depth, size));
            }
            self.framebuffers.clear();
        }
        let key = texture.0.get();
        if let Some(&fb) = self.framebuffers.get(&key) {
            return Ok(fb);
        }
        let depth = self.depth.expect("the depth").0;
        // SAFETY: the context is current; both textures have two layers.
        unsafe {
            let fb = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            for (attachment, tex) in
                [(glow::COLOR_ATTACHMENT0, texture), (glow::DEPTH_ATTACHMENT, depth)]
            {
                match self.multisample {
                    Some(ms) if self.samples > 0 => {
                        ms(glow::FRAMEBUFFER, attachment, tex.0.get(), 0, self.samples, 0, 2)
                    }
                    _ => (self.multiview)(glow::FRAMEBUFFER, attachment, tex.0.get(), 0, 0, 2),
                }
            }
            let complete =
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if !complete {
                gl.delete_framebuffer(fb);
                return Err("OpenGL can't draw into the headset's images".into());
            }
            self.framebuffers.insert(key, fb);
            Ok(fb)
        }
    }

    /// Draws `list` seen by the eyes `views` into image `texture`, `size` big: first the
    /// offscreen views (the tracking camera) into their images.
    pub fn draw(
        &mut self,
        list: &DrawList,
        views: &[xr::View],
        texture: glow::Texture,
        size: (u32, u32),
        srgb: bool,
    ) -> Result<(), String> {
        let fb = self.framebuffer(texture, size)?;
        self.upload_ocean(list);
        let timer = self.timers.get(self.frame % TIMERS).copied();
        let mut gpu_ms = None;
        // SAFETY: the context is current; the queries and buffers are this renderer's.
        unsafe {
            let gl = &self.gl;
            if let Some(timer) = timer {
                if self.frame >= TIMERS
                    && gl.get_query_parameter_u32(timer.1, glow::QUERY_RESULT_AVAILABLE) != 0
                {
                    let start = gl.get_query_parameter_u64(timer.0, glow::QUERY_RESULT);
                    let end = gl.get_query_parameter_u64(timer.1, glow::QUERY_RESULT);
                    gpu_ms = Some(end.saturating_sub(start) as f32 / 1e6);
                }
                gl.query_counter(timer.0, glow::TIMESTAMP);
            }
            if !list.globals.is_empty() {
                gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.globals));
                gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, &list.globals, glow::DYNAMIC_DRAW);
                gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(self.globals));
            }
            // (The offscreen images are sRGB.)
            gl.enable(glow::FRAMEBUFFER_SRGB);
        }
        let liveried = |l: &DrawList| l.items.iter().any(|i| i.livery.is_some());
        let eyes_fx = features(&list.globals, list.fx);
        self.eyes.want(&self.gl, eyes_fx, liveried(list))?;
        // (Also before the first camera's picture is up.)
        self.single.want(&self.gl, eyes_fx, false)?;
        for off in &list.offscreen {
            let globals = if off.globals.is_empty() { &list.globals } else { &off.globals };
            self.single.want(&self.gl, features(globals, list.fx), liveried(&off.list))?;
        }
        let mut stats = Stats { culled: list.culled, ..default() };
        for view in &list.egui {
            self.draw_egui(view)?;
        }
        for off in &list.offscreen {
            self.draw_offscreen(off, &list.globals, list.fx, &mut stats)?;
        }
        for &(entity, image) in &list.readbacks {
            if let Some(pixels) = self.read_target(image) {
                self.readouts.push((entity, pixels));
            }
        }
        if !srgb {
            // SAFETY: the context is current.
            unsafe { self.gl.disable(glow::FRAMEBUFFER_SRGB) };
        }
        let eyes = eye_views(list.rig, views, 1.0);
        // The clouds' march first, at reduced resolution, into its own target; composited in
        // the eyes' pass (one pass: switching targets within it would split it).
        let clouds = match &list.volumetric {
            Some(c) => self.march_clouds(c, &list.lit, &eyes, size, &mut stats)?,
            None => None,
        };
        // The big explosions' as well, over the clouds.
        let blasts = match &list.blasts {
            Some(b) => self.march_blasts(b, &eyes, size, &mut stats)?,
            None => None,
        };
        let marched: Vec<March> = clouds.into_iter().chain(blasts).collect();
        let programs = [&self.lit, &self.glass, &self.cloud_composite];
        // SAFETY: the context is current.
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            self.gl.viewport(0, 0, size.0 as i32, size.1 as i32);
        }
        self.clear(Vec4::new(0.0, 0.0, 0.0, 1.0));
        let tube = if list.tube { super::goggles::tube_uniform() } else { Vec4::ZERO };
        self.set_views(self.eyes.all().chain(programs), &eyes, size, tube);
        let distinct: std::collections::HashSet<_> =
            list.items.iter().chain(&list.dots).map(|i| (i.mesh, i.word, i.flags)).collect();
        stats.meshes = distinct.len() as u32;
        // Opaque first: the cockpit (it hides much of the world), the world, the background
        // sphere behind them; then what blends, far to near.
        self.use_program(&self.lit);
        for item in list.lit.iter().filter(|i| !i.blend) {
            self.draw_lit(item);
            stats.draws += 1;
        }
        let eye = eyes.first().map_or(Vec3::ZERO, |e| e.eye);
        self.draw_world(&self.eyes, list, eyes_fx, eye, &marched, &mut stats);
        // Each new program once, with a triangle of no size: what the driver still leaves to a
        // program's first draw is done now, not when the first star comes out.
        for key in std::mem::take(&mut self.eyes.fresh) {
            let Some(p) = self.eyes.palette.get(&key) else { continue };
            // SAFETY: the context is current; the vertex array is empty.
            unsafe {
                self.gl.bind_vertex_array(Some(self.cloud_vao));
                self.gl.use_program(Some(p.program));
                self.gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
        }
        // The HUD and the signs take the eye images' alpha away where they draw, for the VGA
        // colours' pass to leave them theirs (vga.glsl `OWN`; it sets the alpha back to 1). Not
        // with the goggles' tube, whose pass comes first and reads the alpha as nearness: there
        // they are in the 256 colours, a quarter of them the tube's greens.
        let own_colours = !list.vga.is_empty() && !list.tube;
        let mut blended: Vec<&LitItem> =
            list.lit.iter().filter(|i| i.blend && i.flags & ON_TOP == 0).collect();
        blended.sort_by(|a, b| {
            let d = |i: &LitItem| i.model.w_axis.truncate().distance_squared(eye);
            d(b).total_cmp(&d(a))
        });
        if !blended.is_empty() {
            // SAFETY: the context is current.
            unsafe {
                self.gl.enable(glow::BLEND);
                self.gl.depth_mask(false);
            }
            self.use_program(&self.lit);
            for item in blended {
                self.blend(own_colours && item.flags & OWN_COLOURS != 0);
                self.draw_lit(item);
                stats.draws += 1;
            }
        }
        // The HUD glass and the helmet display last, over everything behind them.
        if !list.glass.is_empty() {
            // SAFETY: the context is current.
            unsafe {
                self.gl.enable(glow::BLEND);
                self.gl.depth_mask(false);
                self.gl.disable(glow::CULL_FACE);
            }
            self.blend(own_colours);
            self.use_program(&self.glass);
            for item in &list.glass {
                self.draw_glass(item);
                stats.draws += 1;
            }
            // SAFETY: the context is current.
            unsafe { self.gl.enable(glow::CULL_FACE) };
        }
        // Over everything (the tooltip's screen): not depth tested.
        let on_top: Vec<&LitItem> = list.lit.iter().filter(|i| i.flags & ON_TOP != 0).collect();
        if !on_top.is_empty() {
            // SAFETY: the context is current.
            unsafe {
                self.gl.enable(glow::BLEND);
                self.gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                self.gl.depth_mask(false);
                self.gl.disable(glow::DEPTH_TEST);
            }
            self.use_program(&self.lit);
            for item in on_top {
                self.draw_lit(item);
                stats.draws += 1;
            }
            // SAFETY: the context is current.
            unsafe { self.gl.enable(glow::DEPTH_TEST) };
        }
        let gl = &self.gl;
        // SAFETY: the context is current.
        unsafe {
            gl.disable(glow::BLEND);
            gl.depth_mask(true);
            gl.bind_vertex_array(None);
            gl.invalidate_framebuffer(glow::FRAMEBUFFER, &[glow::DEPTH_ATTACHMENT]);
            gl.depth_func(glow::GREATER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
        // The goggles' optics over their tube (it also sets back the alpha the cockpit left
        // there, lit.glsl).
        if list.tube
            && let Err(e) = self.goggles.run(&self.gl, self.multiview, texture, size, &eyes, srgb)
        {
            warn!("glvr: the goggles' optics: {e}");
        }
        if !list.vga.is_empty()
            && let Err(e) = self.vga.run(&self.gl, self.multiview, texture, size, &list.vga, srgb)
        {
            warn!("glvr: the VGA colours: {e}");
        }
        let gl = &self.gl;
        // SAFETY: the context is current.
        unsafe {
            if let Some(timer) = timer {
                gl.query_counter(timer.1, glow::TIMESTAMP);
            }
            gl.flush();
        }
        self.frame += 1;
        stats.gpu_ms = gpu_ms;
        self.stats = stats;
        Ok(())
    }

    /// What is drawn blended over the eyes' images: their alpha kept, or with `mark` its share
    /// taken away (vga.glsl `OWN`).
    fn blend(&self, mark: bool) {
        let kept = if mark { glow::ONE_MINUS_SRC_ALPHA } else { glow::ONE };
        // SAFETY: the context is current.
        unsafe {
            self.gl.blend_func_separate(
                glow::SRC_ALPHA,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ZERO,
                kept,
            );
        }
    }

    /// Clears the framebuffer bound to `colour` and the far depth, with the state the world's
    /// opaque meshes are drawn with.
    fn clear(&self, colour: Vec4) {
        let gl = &self.gl;
        // SAFETY: the context is current.
        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::GREATER);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);
            gl.clear_color(colour.x, colour.y, colour.z, colour.w);
            gl.clear_depth_f32(0.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// The views' uniforms of `programs`: `eyes` (one or two), the image `size`.
    fn set_views<'a>(
        &self,
        programs: impl Iterator<Item = &'a Program>,
        eyes: &[EyeView],
        size: (u32, u32),
        tube: Vec4,
    ) {
        let flat: Vec<f32> = eyes.iter().flat_map(|e| e.view_proj.to_cols_array()).collect();
        let tan: Vec<f32> = eyes.iter().flat_map(|e| e.tan.to_array()).collect();
        let scale = eyes.first().map_or(1.0, |e| e.scale);
        let pos: Vec<f32> = eyes.iter().flat_map(|e| e.eye.to_array()).collect();
        let fwd: Vec<f32> = eyes.iter().flat_map(|e| e.forward.to_array()).collect();
        let proj_y: Vec<f32> = eyes.iter().map(|e| e.proj_y).collect();
        let right: Vec<f32> = eyes.iter().flat_map(|e| e.right.to_array()).collect();
        let up: Vec<f32> = eyes.iter().flat_map(|e| e.up.to_array()).collect();
        let gl = &self.gl;
        for p in programs {
            // SAFETY: the context is current; the program is this renderer's.
            unsafe {
                gl.use_program(Some(p.program));
                gl.uniform_2_f32(p.viewport.as_ref(), size.0 as f32, size.1 as f32);
                gl.uniform_1_f32_slice(p.proj_y.as_ref(), &proj_y);
                gl.uniform_matrix_4_f32_slice(p.view_proj.as_ref(), false, &flat);
                gl.uniform_3_f32_slice(p.eye.as_ref(), &pos);
                gl.uniform_3_f32_slice(p.forward.as_ref(), &fwd);
                gl.uniform_3_f32_slice(p.right.as_ref(), &right);
                gl.uniform_3_f32_slice(p.up.as_ref(), &up);
                gl.uniform_4_f32_slice(p.tube_fov.as_ref(), &tan);
                gl.uniform_4_f32_slice(p.tube.as_ref(), &tube.to_array());
                gl.uniform_4_f32(p.tube_px.as_ref(), size.0 as f32, size.1 as f32, scale, 0.0);
            }
        }
    }

    /// The framebuffer drawing into image `image` (`size` big): its texture (in `textures`,
    /// where the screens showing it find it, filtered `linear` or nearest) and a depth buffer,
    /// made the first time.
    fn target(
        &mut self,
        image: AssetId<Image>,
        size: (u32, u32),
        linear: bool,
    ) -> Result<glow::Framebuffer, String> {
        let (w, h) = size;
        if self.targets.get(&image).is_none_or(|t| t.2 != size) {
            let gl = &self.gl;
            // SAFETY: the context is current; the objects are this renderer's.
            unsafe {
                if let Some((depth, fb, _)) = self.targets.remove(&image) {
                    gl.delete_renderbuffer(depth);
                    gl.delete_framebuffer(fb);
                }
                if let Some((t, _, _)) = self.textures.remove(&image) {
                    gl.delete_texture(t);
                }
                let colour = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(colour));
                gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::SRGB8_ALPHA8, w as i32, h as i32);
                let filter = if linear { glow::LINEAR } else { glow::NEAREST };
                for (k, v) in [
                    (glow::TEXTURE_MIN_FILTER, filter),
                    (glow::TEXTURE_MAG_FILTER, filter),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
                }
                let depth = gl.create_renderbuffer()?;
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth));
                gl.renderbuffer_storage(
                    glow::RENDERBUFFER,
                    glow::DEPTH_COMPONENT32F,
                    w as i32,
                    h as i32,
                );
                let fb = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    glow::TEXTURE_2D,
                    Some(colour),
                    0,
                );
                gl.framebuffer_renderbuffer(
                    glow::FRAMEBUFFER,
                    glow::DEPTH_ATTACHMENT,
                    glow::RENDERBUFFER,
                    Some(depth),
                );
                let complete =
                    gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                if !complete {
                    return Err("OpenGL can't draw into an offscreen image".into());
                }
                self.targets.insert(image, (depth, fb, size));
                // The screens showing the image sample this texture.
                self.textures.insert(image, (colour, size, 1));
            }
        }
        Ok(self.targets[&image].1)
    }

    /// The pixels of offscreen image `image` (RGBA, rows top down as the image's), waited for.
    fn read_target(&self, image: AssetId<Image>) -> Option<Vec<u8>> {
        let &(_, fb, (w, h)) = self.targets.get(&image)?;
        let mut pixels = vec![0u8; w as usize * h as usize * 4];
        // SAFETY: the context is current; `pixels` holds the whole image.
        unsafe {
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb));
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(
                0,
                0,
                w as i32,
                h as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut pixels)),
            );
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        }
        Some(pixels)
    }

    fn egui_setup(
        gl: &glow::Context,
    ) -> Result<(Program, glow::VertexArray, glow::Buffer, glow::Buffer, glow::Texture), String>
    {
        let program = compile(gl, EGUI_SHADER, "#define SINGLE")?;
        // SAFETY: the context is current.
        unsafe {
            let vao = gl.create_vertex_array()?;
            let (vbo, ebo) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
            // epaint's Vertex: pos (2 f32), uv (2 f32), colour (4 u8), 20 bytes.
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 20, 0);
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, 20, 8);
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, true, 20, 16);
            gl.bind_vertex_array(None);
            let white = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(white));
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::SRGB8_ALPHA8, 1, 1);
            gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                1,
                1,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&[255; 4])),
            );
            gl.bind_texture(glow::TEXTURE_2D, None);
            Ok((program, vao, vbo, ebo, white))
        }
    }

    /// Draws egui `view`'s meshes into its image, in gamma space as egui blends.
    fn draw_egui(&mut self, view: &EguiView) -> Result<(), String> {
        let fb = self.target(view.image, view.size, true)?;
        let (program, vao, vbo, ebo, white) = &self.egui;
        let gl = &self.gl;
        let (w, h) = (view.size.0 as f32, view.size.1 as f32);
        let ppp = view.ppp;
        // SAFETY: the context is current; the objects are this renderer's; the meshes' data
        // outlives the calls.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.viewport(0, 0, w as i32, h as i32);
            gl.disable(glow::FRAMEBUFFER_SRGB);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::SCISSOR_TEST);
            let c = view.clear;
            gl.clear_color(c.x, c.y, c.z, c.w);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.enable(glow::BLEND);
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE_MINUS_DST_ALPHA,
                glow::ONE,
            );
            gl.enable(glow::SCISSOR_TEST);
            gl.use_program(Some(program.program));
            gl.uniform_2_f32(program.screen.as_ref(), w / ppp, h / ppp);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(Some(*vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(*vbo));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(*ebo));
            for job in &view.jobs {
                if job.indices.is_empty() {
                    continue;
                }
                // (The image's rows go top down: so do the scissor's, here.)
                let [x0, y0, x1, y1] = job.clip.map(|v| v * ppp);
                let (x0, y0) = (x0.clamp(0.0, w), y0.clamp(0.0, h));
                let (x1, y1) = (x1.clamp(x0, w), y1.clamp(y0, h));
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                gl.scissor(x0 as i32, y0 as i32, (x1 - x0).ceil() as i32, (y1 - y0).ceil() as i32);
                let texture =
                    job.texture.and_then(|t| self.textures.get(&t)).map_or(*white, |t| t.0);
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                gl.uniform_1_i32(program.straight.as_ref(), job.straight as i32);
                let v = &job.vertices;
                let bytes = std::slice::from_raw_parts(
                    v.as_ptr().cast::<u8>(),
                    std::mem::size_of_val(&v[..]),
                );
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
                let i = &job.indices;
                let bytes = std::slice::from_raw_parts(i.as_ptr().cast::<u8>(), i.len() * 4);
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
                gl.draw_elements(glow::TRIANGLES, i.len() as i32, glow::UNSIGNED_INT, 0);
            }
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.enable(glow::FRAMEBUFFER_SRGB);
            gl.bind_vertex_array(None);
        }
        Ok(())
    }

    /// Draws offscreen view `off` into its image's texture (with its own globals if it has any,
    /// the scene's `globals` bound again after).
    fn draw_offscreen(
        &mut self,
        off: &Offscreen,
        globals: &[u8],
        fx: u32,
        stats: &mut Stats,
    ) -> Result<(), String> {
        let own = !off.globals.is_empty();
        if own {
            // SAFETY: the context is current; the buffer is this renderer's.
            unsafe {
                self.gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.globals));
                self.gl.buffer_data_u8_slice(
                    glow::UNIFORM_BUFFER,
                    &off.globals,
                    glow::DYNAMIC_DRAW,
                );
            }
        }
        let (w, h) = off.size;
        // (The tracking camera's picture is sampled nearest, as its image says.)
        let fb = self.target(off.image, off.size, false)?;
        // SAFETY: the context is current.
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            self.gl.viewport(0, 0, w as i32, h as i32);
        }
        self.clear(off.clear);
        // Drawn upside down: the image's rows go top down (as Bevy's, how the screens showing
        // it sample it), OpenGL's bottom up. The winding turns with it.
        let view = EyeView {
            view_proj: Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0)) * off.view.view_proj,
            ..off.view
        };
        // SAFETY: the context is current.
        unsafe { self.gl.front_face(glow::CW) };
        self.set_views(self.single.all(), std::slice::from_ref(&view), off.size, Vec4::ZERO);
        // (The programs `draw` had compiled for this view: by its own globals.)
        let fx = features(if own { &off.globals } else { globals }, fx);
        self.draw_world(&self.single, &off.list, fx, off.view.eye, &[], stats);
        // SAFETY: the context is current.
        unsafe {
            self.gl.disable(glow::BLEND);
            self.gl.depth_mask(true);
            self.gl.front_face(glow::CCW);
            // (The depth is not invalidated: with new ocean textures the Steam Frame's driver
            // then loses it in the middle of the pass, and what is drawn after the ground, the
            // water and the sky, is missing or full of streaks.)
            if own && !globals.is_empty() {
                self.gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.globals));
                self.gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, globals, glow::DYNAMIC_DRAW);
            }
        }
        Ok(())
    }

    /// Draws `list`'s world (palette meshes, the background sphere, dot lights, effects) with
    /// `programs`, the blended ones sorted from `eye`; the framebuffer cleared before.
    fn draw_world(
        &self,
        programs: &Programs,
        list: &DrawList,
        fx: u32,
        eye: Vec3,
        marched: &[March],
        stats: &mut Stats,
    ) {
        // The palette meshes, instanced by mesh and material.
        let mut instances = Vec::new();
        // (A livery still on its way: the plain model.)
        let liveried = |i: &&Item| i.livery.is_some_and(|l| self.textures.contains_key(&l));
        let objects = || list.items.iter().filter(|i| i.flags & FLAG_BACKGROUND == 0);
        let mut world = groups(objects().filter(|i| !liveried(i)), &mut instances);
        let painted = groups(objects().filter(liveried), &mut instances);
        let background =
            groups(list.items.iter().filter(|i| i.flags & FLAG_BACKGROUND != 0), &mut instances);
        let dots = groups(list.dots.iter(), &mut instances);
        let kind = |i: &&Item| match i.flags {
            f if f & FLAG_CLOUD_SOFT != 0 => 2,
            f if f & FLAG_DECK_THIN != 0 => 1,
            _ => 0,
        };
        let clouds: [Vec<Group>; 3] = std::array::from_fn(|k| {
            groups(list.clouds.iter().filter(|i| kind(i) == k), &mut instances)
        });
        // SAFETY: the context is current; the buffer is this renderer's.
        unsafe {
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instances));
            let bytes =
                std::slice::from_raw_parts(instances.as_ptr().cast::<u8>(), instances.len() * 4);
            self.gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
        }
        // Opaque: the world, nearest first (what it hides costs little then), the cloud surfaces
        // (the stratus sheet's solid part), the background sphere behind them.
        for g in &mut world {
            g.near = (g.first..g.first + g.count)
                .map(|i| {
                    let at = |k: usize| f32::from_bits(instances[i * INSTANCE_WORDS + 12 + k]);
                    Vec3::new(at(0), at(1), at(2)).distance_squared(eye)
                })
                .fold(f32::MAX, f32::min);
        }
        world.sort_unstable_by(|a, b| a.near.total_cmp(&b.near));
        let (mut plain, mut solid, mut other) = (Vec::new(), Vec::new(), Vec::new());
        for g in world {
            let per_vertex = g.word == WORD_PER_VERTEX;
            let mesh = self.meshes.get(&g.mesh);
            let holes = g.flags & (FLAG_WATER | FLAG_OCEAN) != 0
                || if per_vertex { mesh.is_none_or(|m| m.holes) } else { holed(g.word) };
            let walls = if per_vertex { mesh.is_none_or(|m| m.walls) } else { walled(g.word) };
            if holes {
                other.push(g);
            } else if walls {
                solid.push(g);
            } else {
                plain.push(g);
            }
        }
        for (kind, groups) in [
            (Kind::Plain, &plain),
            (Kind::Solid, &solid),
            (Kind::Object, &other),
            (Kind::Cloud, &clouds[0]),
            (Kind::Background, &background),
        ] {
            let Some(p) = programs.get(kind, fx) else { continue };
            if groups.is_empty() {
                continue;
            }
            self.use_program(p);
            for g in groups {
                self.draw_group(p, g);
                stats.draws += 1;
            }
        }
        // The aircraft in their liveries, on texture unit 0.
        if let Some(p) = programs.get(Kind::Livery, fx)
            && !painted.is_empty()
        {
            self.use_program(p);
            for g in &painted {
                let texture = g.livery.and_then(|l| self.textures.get(&l)).map(|t| t.0);
                // SAFETY: the context is current; the texture is this renderer's.
                unsafe {
                    self.gl.active_texture(glow::TEXTURE0);
                    self.gl.bind_texture(glow::TEXTURE_2D, texture);
                }
                self.draw_group(p, g);
                stats.draws += 1;
            }
        }
        for m in marched {
            self.composite(m);
            stats.draws += 1;
        }
        // The stratus sheet's thin parts, then smoke plumes, blended (the plumes' proxies have
        // both windings, back faces culled).
        if let Some(p) = programs.get(Kind::Cloud, fx)
            && (!clouds[1].is_empty() || !clouds[2].is_empty())
        {
            // SAFETY: the context is current.
            unsafe {
                self.gl.enable(glow::BLEND);
                self.gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                self.gl.depth_mask(false);
            }
            self.use_program(p);
            for g in clouds[1].iter().chain(&clouds[2]) {
                self.draw_group(p, g);
                stats.draws += 1;
            }
        }
        // Dot lights: depth tested, not written (dots.rs).
        if let Some(p) = programs.get(Kind::Dot, fx)
            && !dots.is_empty()
        {
            // SAFETY: the context is current.
            unsafe {
                self.gl.enable(glow::BLEND);
                self.gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                self.gl.depth_mask(false);
            }
            self.use_program(p);
            let mut glowing = false;
            for g in &dots {
                // The towns' glowing lamps are premultiplied with alpha 0: added to what is
                // behind them, the eye image's alpha kept.
                let glow = g.flags & FLAG_GLOW != 0;
                if glow != glowing {
                    glowing = glow;
                    let src = if glow { glow::ONE } else { glow::SRC_ALPHA };
                    // SAFETY: the context is current.
                    unsafe {
                        self.gl.blend_func_separate(
                            src,
                            glow::ONE_MINUS_SRC_ALPHA,
                            glow::ZERO,
                            glow::ONE,
                        )
                    };
                }
                if let Some(m) = self.meshes.get(&g.mesh) {
                    // SAFETY: the context is current.
                    unsafe { self.gl.uniform_1_u32(p.dot_colour.as_ref(), m.colours as u32) };
                }
                self.draw_group(p, g);
                stats.draws += 1;
            }
        }
        // Effects, far to near: alpha blended, lightning and the afterburner adding their light.
        if !list.effects.is_empty() {
            let mut effects: Vec<&EffectItem> = list.effects.iter().collect();
            effects.sort_by(|a, b| {
                let d = |i: &EffectItem| i.model.w_axis.truncate().distance_squared(eye);
                d(b).total_cmp(&d(a))
            });
            // SAFETY: the context is current.
            unsafe {
                self.gl.enable(glow::BLEND);
                self.gl.depth_mask(false);
                self.gl.disable(glow::CULL_FACE);
            }
            let mut current = None;
            for item in effects {
                let i = Effect::ALL.iter().position(|e| *e == item.effect).unwrap_or(0);
                let p = &programs.effects[i];
                if current != Some(i) {
                    self.use_program(p);
                    // SAFETY: the context is current.
                    unsafe {
                        if matches!(item.effect, Effect::Bolt | Effect::Flame | Effect::Beam) {
                            self.gl.blend_func_separate(
                                glow::SRC_ALPHA,
                                glow::ONE,
                                glow::ONE,
                                glow::ONE_MINUS_SRC_ALPHA,
                            );
                        } else {
                            // The eye image's alpha stays opaque: the headset's compositor
                            // shows black through where it drops (dark rims round the
                            // billboard clouds' puffs).
                            self.gl.blend_func_separate(
                                glow::SRC_ALPHA,
                                glow::ONE_MINUS_SRC_ALPHA,
                                glow::ZERO,
                                glow::ONE,
                            );
                        }
                    }
                    current = Some(i);
                }
                self.draw_effect(p, item);
                stats.draws += 1;
            }
            // SAFETY: the context is current.
            unsafe { self.gl.enable(glow::CULL_FACE) };
        }
    }

    /// The clouds' shapes and noise (made with the first clouds), and what has been baked of the
    /// light since, a few slots a frame. Whether they are there.
    fn cloud_textures(&mut self, c: &Clouds) -> Result<bool, String> {
        let gl = &self.gl;
        let slot = library::SLOT as i32;
        // SAFETY: the context is current; the texture bound is a 3D atlas, `texels` a whole slot.
        let write_slot = |(x, y, z): (u32, u32, u32), format: u32, texels: &[u8]| unsafe {
            gl.tex_sub_image_3d(
                glow::TEXTURE_3D,
                0,
                x as i32,
                y as i32,
                z as i32,
                slot,
                slot,
                slot,
                format,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(texels)),
            );
        };
        if self.cloud_textures.is_none() {
            let (Some(shapes), Some(noise)) = (library::get(), noise::get()) else {
                return Ok(false);
            };
            // SAFETY: the context is current.
            unsafe { gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1) };
            let make = |levels: usize, format, [wide, high, deep]: [usize; 3]| unsafe {
                // SAFETY: the context is current.
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_3D, Some(t));
                let (w, h, d) = (wide as i32, high as i32, deep as i32);
                gl.tex_storage_3d(glow::TEXTURE_3D, levels as i32, format, w, h, d);
                let min = if levels > 1 { glow::LINEAR_MIPMAP_LINEAR } else { glow::LINEAR };
                for (k, v) in [
                    (glow::TEXTURE_MIN_FILTER, min),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, glow::REPEAT),
                    (glow::TEXTURE_WRAP_T, glow::REPEAT),
                    (glow::TEXTURE_WRAP_R, glow::REPEAT),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_3D, k, v as i32);
                }
                Ok::<_, String>(t)
            };
            let atlas = [library::COLUMNS, library::ROWS, 1].map(|n| n * library::SLOT);
            let shape = make(1, glow::RGBA8, atlas)?;
            for k in 0..library::SLOTS {
                let (x, y) = library::corner(k);
                write_slot((x, y, 0), glow::RGBA, shapes.shape(k));
            }
            let light = make(1, glow::R8, [atlas[0], atlas[1], library::TURNS * atlas[2]])?;
            let tiling = |texels: &Vec<u8>| {
                let mips = noise::mips(texels, noise::SHAPE);
                let texture = make(1 + mips.len(), glow::RGBA8, [noise::SHAPE; 3])?;
                for (level, data) in std::iter::once(texels).chain(&mips).enumerate() {
                    let n = (noise::SHAPE >> level) as i32;
                    // SAFETY: the context is current; `data` is the whole level.
                    unsafe {
                        gl.tex_sub_image_3d(
                            glow::TEXTURE_3D,
                            level as i32,
                            0,
                            0,
                            0,
                            n,
                            n,
                            n,
                            glow::RGBA,
                            glow::UNSIGNED_BYTE,
                            glow::PixelUnpackData::Slice(Some(data)),
                        );
                    }
                }
                Ok::<_, String>(texture)
            };
            let textures = [shape, light, tiling(&noise.shape)?, tiling(&noise.billows)?];
            self.cloud_textures = Some((textures, [0; library::LIGHTS]));
        }
        let Some((textures, lit)) = &mut self.cloud_textures else { return Ok(false) };
        // SAFETY: the context is current.
        unsafe { gl.bind_texture(glow::TEXTURE_3D, Some(textures[1])) };
        for (k, texels) in library::light_uploads(&c.light, lit) {
            write_slot(library::light_corner(k), glow::RED, texels);
        }
        // SAFETY: the context is current.
        unsafe { gl.bind_texture(glow::TEXTURE_3D, None) };
        Ok(true)
    }

    /// The clouds' textures for the march's program `p` (current), in classic mode or not.
    fn bind_cloud_textures(&self, p: &Program, dither: bool) {
        let Some(([shapes, light, noise @ ..], _)) = &self.cloud_textures else { return };
        let textures = [shapes, light, &noise[!dither as usize]];
        let gl = &self.gl;
        // SAFETY: the context is current; the objects are this renderer's.
        unsafe {
            for ((name, unit), t) in
                ["u_shapes", "u_light", "u_noise"].iter().zip(CLOUD_UNITS).zip(textures)
            {
                gl.uniform_1_i32(gl.get_uniform_location(p.program, name).as_ref(), unit as i32);
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_3D, Some(*t));
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    /// A march's target `size` big, in place of `old`.
    fn march_target(
        &self,
        size: (u32, u32),
        old: Option<CloudTarget>,
    ) -> Result<CloudTarget, String> {
        let gl = &self.gl;
        // SAFETY: the context is current; the objects are this renderer's.
        unsafe {
            if let Some(t) = old {
                for t in [t.colour, t.distance, t.depth] {
                    gl.delete_texture(t);
                }
                gl.delete_framebuffer(t.fb);
            }
            let layered = |format: u32, filter: u32| -> Result<glow::Texture, String> {
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
                let (w, h) = (size.0 as i32, size.1 as i32);
                gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, 1, format, w, h, 2);
                for (k, v) in [
                    (glow::TEXTURE_MIN_FILTER, filter),
                    (glow::TEXTURE_MAG_FILTER, filter),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, k, v as i32);
                }
                Ok(t)
            };
            // Colour upsampled smoothly; the distance nearest (never blended across edges).
            let colour = layered(glow::RGBA16F, glow::LINEAR)?;
            let distance = layered(glow::R32F, glow::NEAREST)?;
            let depth = layered(glow::DEPTH_COMPONENT16, glow::NEAREST)?;
            let fb = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            for (attachment, t) in [
                (glow::DEPTH_ATTACHMENT, depth),
                (glow::COLOR_ATTACHMENT0, colour),
                (glow::COLOR_ATTACHMENT1, distance),
            ] {
                (self.multiview)(glow::FRAMEBUFFER, attachment, t.0.get(), 0, 0, 2);
            }
            gl.draw_buffers(&[glow::COLOR_ATTACHMENT0, glow::COLOR_ATTACHMENT1]);
            let complete =
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if !complete {
                return Err("OpenGL can't draw the clouds' target".into());
            }
            Ok(CloudTarget { colour, distance, depth, fb, size })
        }
    }

    /// The big explosions' march into its own reduced-resolution target (both eyes' layers), as
    /// `march_clouds`. What to composite of it; None: no blast in view.
    fn march_blasts(
        &mut self,
        b: &PackedBlasts,
        eyes: &[EyeView],
        size: (u32, u32),
        stats: &mut Stats,
    ) -> Result<Option<March>, String> {
        let fresh = !self.blast_programs.contains_key(&b.level);
        if fresh {
            // As soon as there can be blasts, not with the first one.
            let mut defines = format!(
                "#define MARCH_STEPS {}\n#define RES_SCALE {}\n#define LOBES {}\n\
                 #define MAX_BLASTS {}\n",
                b.level.steps.max(1),
                b.level.scale.max(1),
                blast::LOBES,
                blast::MAX_BLASTS
            );
            for (on, name) in [(b.level.relief, "RELIEF"), (b.level.fine, "FINE")] {
                if on {
                    defines += &format!("#define {name}\n");
                }
            }
            let p = match compile(&self.gl, BLAST_SHADER, &defines) {
                Ok(p) => Some(p),
                Err(e) => {
                    warn!("glvr: the blasts' shader: {e}");
                    None
                }
            };
            self.blast_programs.insert(b.level, p);
        }
        if self.blast_noise.is_none() {
            self.blast_noise = self.make_blast_noise()?;
        }
        let bounds = blast_bounds(b, eyes);
        if (bounds.is_none() && !fresh) || self.blast_noise.is_none() {
            return Ok(None);
        }
        let scale = b.level.scale.max(1);
        let small = (size.0.div_ceil(scale), size.1.div_ceil(scale));
        if self.blast_target.is_none_or(|t| t.size != small) {
            self.blast_target = Some(self.march_target(small, self.blast_target)?);
        }
        let target = self.blast_target.expect("the blasts' target");
        let Some(Some(p)) = self.blast_programs.get(&b.level) else { return Ok(None) };
        self.set_views(std::iter::once(p), eyes, small, Vec4::ZERO);
        // SAFETY: the context is current; the objects are this renderer's, `data` plain floats.
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target.fb));
            gl.viewport(0, 0, small.0 as i32, small.1 as i32);
            // (No depth: nothing of the scene is drawn yet; the composite tests it.)
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(false);
            gl.clear_buffer_f32_slice(glow::COLOR, 0, &[0.0; 4]);
            gl.clear_buffer_f32_slice(glow::COLOR, 1, &[65504.0; 4]);
            gl.enable(glow::BLEND);
            gl.blend_func_draw_buffer(0, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.blend_equation_draw_buffer(0, glow::FUNC_ADD);
            gl.blend_func_draw_buffer(1, glow::ONE, glow::ONE);
            gl.blend_equation_draw_buffer(1, glow::MIN);
            let bytes = std::slice::from_raw_parts(b.data.as_ptr().cast::<u8>(), b.data.len() * 4);
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.blast_buffer));
            gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, bytes, glow::STREAM_DRAW);
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, BLAST_BLOCK, Some(self.blast_buffer));
            gl.use_program(Some(p.program));
            gl.uniform_1_i32(
                gl.get_uniform_location(p.program, "u_noise").as_ref(),
                CLOUD_UNITS[2] as i32,
            );
            gl.active_texture(glow::TEXTURE0 + CLOUD_UNITS[2]);
            gl.bind_texture(glow::TEXTURE_3D, self.blast_noise);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(Some(self.cloud_vao));
            // The boxes' far sides, so that the eye may be inside one. (With none yet: an empty
            // box, for what the driver leaves to a program's first draw.)
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::FRONT);
            gl.draw_arrays_instanced(glow::TRIANGLES, 0, 36, b.boxes.len().max(1) as i32);
            gl.cull_face(glow::BACK);
            gl.bind_vertex_array(None);
            gl.blend_equation(glow::FUNC_ADD);
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
        }
        stats.draws += 1;
        // In the eyes' pixels, a little wider (the composite reads the texels around).
        Ok(bounds.map(|(lo, hi)| {
            let full = Vec2::new(size.0 as f32, size.1 as f32);
            let margin = Vec2::splat(2.0 * scale as f32);
            let lo = (lo * full - margin).max(Vec2::ZERO);
            let hi = (hi * full + margin).min(full);
            March {
                target,
                scale: eyes.first().map_or(1.0, |e| e.scale),
                goggles: b.goggles,
                smooth: true,
                area: Some((lo.as_ivec2(), (hi - lo).ceil().as_ivec2())),
            }
        }))
    }

    /// The blasts' tiling noise with its smaller levels, at half the clouds' size as on the
    /// desktop (blast.rs); None: not made yet.
    fn make_blast_noise(&self) -> Result<Option<glow::Texture>, String> {
        let Some(noise) = noise::get() else { return Ok(None) };
        let gl = &self.gl;
        let mips = noise::mips(&noise.shape, noise::SHAPE);
        // SAFETY: the context is current; each level's data is the whole level.
        unsafe {
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let t = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_3D, Some(t));
            let side = |level: usize| (noise::SHAPE >> (level + 1)) as i32;
            let n = side(0);
            gl.tex_storage_3d(glow::TEXTURE_3D, mips.len() as i32, glow::RGBA8, n, n, n);
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::REPEAT),
                (glow::TEXTURE_WRAP_T, glow::REPEAT),
                (glow::TEXTURE_WRAP_R, glow::REPEAT),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_3D, k, v as i32);
            }
            for (level, data) in mips.iter().enumerate() {
                let n = side(level);
                gl.tex_sub_image_3d(
                    glow::TEXTURE_3D,
                    level as i32,
                    0,
                    0,
                    0,
                    n,
                    n,
                    n,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(data)),
                );
            }
            gl.bind_texture(glow::TEXTURE_3D, None);
            Ok(Some(t))
        }
    }

    /// The volumetric clouds' march into their reduced-resolution target (both eyes' layers):
    /// each batch's boxes, premultiplied over each other, the nearest distance kept; from
    /// inside a box its far side. What to composite of it; None: no cloud in view.
    fn march_clouds(
        &mut self,
        c: &Clouds,
        cockpit: &[LitItem],
        eyes: &[EyeView],
        size: (u32, u32),
        stats: &mut Stats,
    ) -> Result<Option<March>, String> {
        if !self.cloud_textures(c)? {
            return Ok(None);
        }
        let Some((volumes, batches)) = clouds_in_view(c, eyes) else { return Ok(None) };
        let small = (size.0.div_ceil(c.scale), size.1.div_ceil(c.scale));
        if self.cloud_target.is_none_or(|t| t.size != small) {
            self.cloud_target = Some(self.march_target(small, self.cloud_target)?);
        }
        let cover = self.cloud_cover.on();
        if cover {
            self.cover_clouds(cockpit, eyes, small, stats)?;
        }
        let target = self.cloud_target.expect("the clouds' target");
        let fb = target.fb;
        // SAFETY: the context is current.
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.viewport(0, 0, small.0 as i32, small.1 as i32);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.clear_buffer_f32_slice(glow::DEPTH, 0, &[0.0]);
            gl.clear_buffer_f32_slice(glow::COLOR, 0, &[0.0; 4]);
            gl.clear_buffer_f32_slice(glow::COLOR, 1, &[65504.0; 4]);
            gl.enable(glow::BLEND);
            gl.blend_func_draw_buffer(0, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.blend_equation_draw_buffer(0, glow::FUNC_ADD);
            gl.blend_func_draw_buffer(1, glow::ONE, glow::ONE);
            gl.blend_equation_draw_buffer(1, glow::MIN);
        }
        if cover {
            self.cloud_cover.close(&self.gl, self.cloud_vao);
            stats.draws += 1;
        }
        // SAFETY: the context is current.
        // (Equal passes: far clouds' depths round to 0, what the open pixels hold.)
        unsafe {
            self.gl.depth_mask(false);
            self.gl.depth_func(glow::GEQUAL);
        }
        self.draw_clouds(c, &volumes, batches, eyes, small, stats);
        // SAFETY: the context is current.
        unsafe {
            let gl = &self.gl;
            gl.invalidate_framebuffer(glow::FRAMEBUFFER, &[glow::DEPTH_ATTACHMENT]);
            gl.blend_equation(glow::FUNC_ADD);
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
        }
        Ok(Some(March {
            target,
            scale: eyes.first().map_or(1.0, |e| e.scale),
            goggles: c.goggles,
            smooth: !c.dither,
            area: None,
        }))
    }

    /// Draws the cockpit's larger opaque parts into the mask of what they hide of the clouds
    /// (`CloudCover`), `size` big.
    fn cover_clouds(
        &mut self,
        cockpit: &[LitItem],
        eyes: &[EyeView],
        size: (u32, u32),
        stats: &mut Stats,
    ) -> Result<(), String> {
        self.cloud_cover.begin(&self.gl, self.multiview, self.multisample, size)?;
        let p = self.cloud_cover.program();
        self.set_views(std::iter::once(p), eyes, size, Vec4::ZERO);
        let least = LEAST_SIZE * eyes.first().map_or(1.0, |e| e.scale);
        // (16: alpha tested, may have holes. A texture still on its way: not drawn, `draw_lit`.)
        let hides = |i: &&LitItem| {
            !i.blend
                && i.flags & (ON_TOP | 16) == 0
                && self.meshes.get(&i.mesh).is_some_and(|m| second_side(m.size, &i.model) > least)
                && i.base_texture.is_none_or(|t| self.textures.contains_key(&t))
        };
        for item in cockpit.iter().filter(hides) {
            let Some(m) = self.bind_mesh(item.mesh) else { continue };
            // SAFETY: the context is current; the program is the mask's.
            unsafe {
                let model = item.model.to_cols_array();
                self.gl.uniform_matrix_4_f32_slice(p.model.as_ref(), false, &model);
                if item.double_sided {
                    self.gl.disable(glow::CULL_FACE);
                }
            }
            self.submit(m);
            stats.draws += 1;
            if item.double_sided {
                // SAFETY: the context is current.
                unsafe { self.gl.enable(glow::CULL_FACE) };
            }
        }
        Ok(())
    }

    /// The clouds (or blasts) over the eyes' image (the framebuffer bound): their distance as the depth,
    /// tested (nearer geometry hides them), written where they are nearly opaque.
    fn composite(&self, m: &March) {
        let CloudTarget { colour, distance, .. } = m.target;
        let p = &self.cloud_composite;
        let gl = &self.gl;
        // SAFETY: the context is current; the objects are this renderer's.
        unsafe {
            gl.use_program(Some(p.program));
            gl.uniform_1_i32(gl.get_uniform_location(p.program, "u_clouds").as_ref(), 0);
            gl.uniform_1_i32(gl.get_uniform_location(p.program, "u_distance").as_ref(), 1);
            // The distances are in world units, the depth in the (scaled) eyes' units.
            let near = NEAR * m.scale;
            gl.uniform_1_f32(gl.get_uniform_location(p.program, "u_near").as_ref(), near);
            let goggles = gl.get_uniform_location(p.program, "u_goggles");
            gl.uniform_4_f32_slice(goggles.as_ref(), &m.goggles.to_array());
            let smooth = gl.get_uniform_location(p.program, "u_smooth");
            gl.uniform_1_f32(smooth.as_ref(), m.smooth as u32 as f32);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(colour));
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(distance));
            gl.active_texture(glow::TEXTURE0);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.depth_mask(false);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.cloud_vao));
            if let Some((at, size)) = m.area {
                gl.enable(glow::SCISSOR_TEST);
                gl.scissor(at.x, at.y, size.x, size.y);
            }
            let solid = gl.get_uniform_location(p.program, "u_solid");
            gl.uniform_1_f32(solid.as_ref(), 0.0);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            // Then the depth of what is nearly opaque: it hides smoke, lights and the stratus
            // sheet's thin parts behind it.
            gl.uniform_1_f32(solid.as_ref(), 1.0);
            gl.depth_mask(true);
            gl.color_mask(false, false, false, false);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.color_mask(true, true, true, true);
            gl.disable(glow::SCISSOR_TEST);
            gl.bind_vertex_array(None);
            gl.enable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
        }
    }

    /// The clouds' boxes (`march_clouds`).
    fn draw_clouds(
        &self,
        c: &Clouds,
        volumes: &[u32],
        batches: [(u32, u32); 2],
        eyes: &[EyeView],
        size: (u32, u32),
        stats: &mut Stats,
    ) {
        let gl = &self.gl;
        let as_bytes = |v: &[f32]| {
            // SAFETY: plain floats.
            unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), v.len() * 4) }
        };
        let words = |v: &[u32]| {
            // SAFETY: plain words.
            unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), v.len() * 4) }
        };
        // SAFETY: the context is current; the buffers are this renderer's.
        unsafe {
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.cloud_buffers[0]));
            gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, as_bytes(&c.globals), glow::STREAM_DRAW);
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 1, Some(self.cloud_buffers[0]));
            gl.bind_buffer(glow::SHADER_STORAGE_BUFFER, Some(self.cloud_buffers[1]));
            gl.buffer_data_u8_slice(glow::SHADER_STORAGE_BUFFER, words(volumes), glow::STREAM_DRAW);
            gl.bind_buffer_base(glow::SHADER_STORAGE_BUFFER, 0, Some(self.cloud_buffers[1]));
            gl.bind_vertex_array(Some(self.cloud_vao));
            gl.enable(glow::CULL_FACE);
        }
        let key = (c.steps.max(1), c.scale, c.relief, c.fine, c.dither);
        let mut programs = self.cloud_programs.borrow_mut();
        let p = match programs.get(&key) {
            Some(p) => p,
            None => {
                let mut defines = format!(
                    "#define MARCH_STEPS {}\n#define RES_SCALE {}\n#define COLUMNS {}.0\n\
                     #define ROWS {}.0\n#define TURNS {}.0\n#define SLOT {}.0\n#define NOISE_SIZE {}.0\n",
                    key.0,
                    key.1,
                    library::COLUMNS,
                    library::ROWS,
                    library::TURNS,
                    library::SLOT,
                    noise::SHAPE
                );
                for (on, name) in [(key.2, "RELIEF"), (key.3, "FINE"), (key.4, "DITHER")] {
                    if on {
                        defines += &format!("#define {name}\n");
                    }
                }
                match compile(gl, CLOUDS_SHADER, &defines) {
                    Ok(p) => programs.entry(key).or_insert(p),
                    Err(e) => {
                        warn!("glvr: the clouds' shader: {e}");
                        return;
                    }
                }
            }
        };
        self.set_views(std::iter::once(p), eyes, size, Vec4::ZERO);
        self.bind_cloud_textures(p, key.4);
        for (batch, &(first, count)) in batches.iter().enumerate() {
            if count == 0 {
                continue;
            }
            // SAFETY: the context is current; the program is this renderer's.
            unsafe {
                gl.use_program(Some(p.program));
                gl.cull_face(if batch == 1 { glow::FRONT } else { glow::BACK });
                gl.uniform_1_u32(p.first.as_ref(), first);
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 36, count as i32);
            }
            stats.draws += 1;
        }
        // SAFETY: the context is current.
        unsafe {
            gl.cull_face(glow::BACK);
            gl.bind_vertex_array(None);
        }
    }

    /// A fence after everything asked of the GPU so far: the image just drawn is released to
    /// the runtime only once it has passed (`wait`). The runtime may show an image as soon as
    /// it is released, and one half drawn showed its last contents (a frame of a few frames
    /// ago, in one eye or both).
    pub fn fence(&self) -> Option<glow::Fence> {
        // SAFETY: the context is current.
        unsafe {
            let fence = self.gl.fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE, 0).ok();
            // Submitted now: Zink's glFlush leaves the frame's work queued (it started only when
            // the image was released, or waited for); a wait that flushes and doesn't wait
            // sends it.
            if let Some(f) = fence {
                self.gl.client_wait_sync(f, glow::SYNC_FLUSH_COMMANDS_BIT, 0);
            }
            fence
        }
    }

    /// Waits for `fence` (`fence`).
    pub fn wait(&self, fence: glow::Fence) {
        // SAFETY: the context is current; the fence is this renderer's.
        unsafe {
            self.gl.client_wait_sync(fence, glow::SYNC_FLUSH_COMMANDS_BIT, 100_000_000);
            self.gl.delete_sync(fence);
        }
    }

    fn use_program(&self, p: &Program) {
        // SAFETY: the context is current.
        unsafe { self.gl.use_program(Some(p.program)) };
    }

    /// Saves both eyes of image `texture` as `xr-eye0.png` and `xr-eye1.png` (as `SM89_XR_SHOT`
    /// does for Bevy's headset images): what the headset is given, foveation and all.
    pub fn save(&self, texture: glow::Texture, size: (u32, u32)) -> Result<(), String> {
        let gl = &self.gl;
        let (w, h) = (size.0 as usize, size.1 as usize);
        for layer in 0..2 {
            let mut pixels = vec![0u8; w * h * 4];
            // SAFETY: the context is current; `pixels` holds the whole layer.
            unsafe {
                let fb = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb));
                gl.framebuffer_texture_layer(
                    glow::READ_FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    Some(texture),
                    0,
                    layer,
                );
                gl.read_pixels(
                    0,
                    0,
                    size.0 as i32,
                    size.1 as i32,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut pixels)),
                );
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
                gl.delete_framebuffer(fb);
            }
            // OpenGL's rows go bottom up.
            let rows: Vec<u8> = pixels.chunks_exact(w * 4).rev().flatten().copied().collect();
            let path = format!("xr-eye{layer}.png");
            image::save_buffer(&path, &rows, size.0, size.1, image::ColorType::Rgba8)
                .map_err(|e| format!("{path}: {e}"))?;
            info!("glvr: saved {path}");
        }
        Ok(())
    }

    fn bind_mesh(&self, id: AssetId<Mesh>) -> Option<&GpuMesh> {
        let m = self.meshes.get(&id)?;
        // SAFETY: the context is current; the vertex array is this renderer's.
        unsafe { self.gl.bind_vertex_array(Some(m.vao)) };
        Some(m)
    }

    fn submit(&self, m: &GpuMesh) {
        // SAFETY: the context is current; the mesh's vertex array is bound.
        unsafe {
            match m.indexed {
                Some(kind) => self.gl.draw_elements(m.mode, m.count, kind, 0),
                None => self.gl.draw_arrays(m.mode, 0, m.count),
            }
        }
    }

    /// Draws group `g`'s instances (in the instance buffer).
    fn draw_group(&self, p: &Program, g: &Group) {
        let Some(m) = self.bind_mesh(g.mesh) else { return };
        let gl = &self.gl;
        let stride = INSTANCE_WORDS as i32 * 4;
        let base = (g.first * INSTANCE_WORDS * 4) as i32;
        // SAFETY: the context is current; the mesh's vertex array is bound and the instance
        // buffer holds the group's instances.
        unsafe {
            gl.uniform_1_u32(p.word.as_ref(), g.word);
            gl.uniform_1_u32(p.flags.as_ref(), g.flags);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instances));
            for c in 0..4 {
                gl.enable_vertex_attrib_array(4 + c);
                gl.vertex_attrib_pointer_f32(
                    4 + c,
                    4,
                    glow::FLOAT,
                    false,
                    stride,
                    base + c as i32 * 16,
                );
                gl.vertex_attrib_divisor(4 + c, 1);
            }
            gl.enable_vertex_attrib_array(8);
            gl.vertex_attrib_pointer_i32(8, 1, glow::UNSIGNED_INT, stride, base + 64);
            gl.vertex_attrib_divisor(8, 1);
            let n = g.count as i32;
            match m.indexed {
                Some(kind) => gl.draw_elements_instanced(m.mode, m.count, kind, 0, n),
                None => gl.draw_arrays_instanced(m.mode, 0, m.count, n),
            }
        }
    }

    fn draw_effect(&self, p: &Program, item: &EffectItem) {
        let gl = &self.gl;
        // SAFETY: the context is current.
        unsafe {
            gl.uniform_matrix_4_f32_slice(p.model.as_ref(), false, &item.model.to_cols_array());
            gl.uniform_4_u32_slice(p.raw.as_ref(), &item.raw);
        }
        if let Some(m) = self.bind_mesh(item.mesh) {
            self.submit(m);
        }
    }

    fn draw_glass(&self, item: &GlassItem) {
        let Some(&(texture, _, _)) = self.textures.get(&item.texture) else { return };
        // The picture under the blank texels, if it is drawn yet (else the tint: `style.w` 0).
        let video = item.video.and_then(|(id, proj)| Some((self.textures.get(&id)?.0, proj)));
        let mut style = item.style;
        style.w = if video.is_some() { 1.0 } else { 0.0 };
        let p = &self.glass;
        let gl = &self.gl;
        // SAFETY: the context is current; the texture is this renderer's.
        unsafe {
            gl.uniform_matrix_4_f32_slice(p.model.as_ref(), false, &item.model.to_cols_array());
            gl.uniform_matrix_4_f32_slice(
                p.local.as_ref(),
                false,
                &item.model.inverse().to_cols_array(),
            );
            gl.uniform_4_f32_slice(p.tint.as_ref(), &item.tint.to_array());
            gl.uniform_4_f32_slice(p.proj.as_ref(), &item.proj.to_array());
            gl.uniform_4_f32_slice(p.style.as_ref(), &style.to_array());
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            if let Some((video, proj)) = video {
                gl.uniform_4_f32_slice(p.video_proj.as_ref(), &proj.to_array());
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(glow::TEXTURE_2D, Some(video));
            }
        }
        if let Some(m) = self.bind_mesh(item.mesh) {
            self.submit(m);
        }
    }

    fn draw_lit(&self, item: &LitItem) {
        let p = &self.lit;
        let gl = &self.gl;
        let base_tex = item.base_texture.and_then(|id| self.textures.get(&id)).map(|t| t.0);
        let emissive_tex = item.emissive_texture.and_then(|id| self.textures.get(&id)).map(|t| t.0);
        // A texture still on its way: not drawn yet.
        if item.base_texture.is_some() && base_tex.is_none() {
            return;
        }
        // 1024: blended (its alpha is its own; lit.glsl `near_alpha`).
        let flags = item.flags
            | base_tex.map_or(0, |_| 1)
            | emissive_tex.map_or(0, |_| 2)
            | if item.blend { 1024 } else { 0 };
        let normal = Mat3::from_mat4(item.model).inverse().transpose();
        // SAFETY: the context is current; the textures are this renderer's.
        unsafe {
            gl.uniform_matrix_4_f32_slice(p.model.as_ref(), false, &item.model.to_cols_array());
            gl.uniform_matrix_3_f32_slice(p.normal.as_ref(), false, &normal.to_cols_array());
            gl.uniform_4_f32_slice(p.base.as_ref(), &item.base.to_array());
            gl.uniform_4_f32_slice(p.emissive.as_ref(), &item.emissive.to_array());
            gl.uniform_1_u32(p.flags.as_ref(), flags);
            gl.uniform_1_f32(p.cutoff.as_ref(), item.cutoff);
            gl.uniform_4_f32_slice(p.night.as_ref(), &item.night.to_array());
            gl.uniform_4_f32_slice(p.flood.as_ref(), &item.flood.to_array());
            gl.uniform_1_f32(p.gain.as_ref(), item.gain);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, base_tex);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, emissive_tex);
            if item.double_sided {
                gl.disable(glow::CULL_FACE);
            }
        }
        if let Some(m) = self.bind_mesh(item.mesh) {
            self.submit(m);
        }
        if item.double_sided {
            // SAFETY: the context is current.
            unsafe { gl.enable(glow::CULL_FACE) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cloud 100 m across at each of `at`, seen from the origin along -z.
    fn clouds(at: &[Vec3]) -> Clouds {
        let volumes = at.iter().flat_map(|p| {
            let mut v = [0u32; CLOUD_WORDS];
            for i in 0..3 {
                v[i] = (p[i] - 50.0).to_bits();
                v[4 + i] = (p[i] + 50.0).to_bits();
            }
            v
        });
        Clouds {
            globals: Vec::new(),
            volumes: volumes.collect(),
            batches: [(0, at.len() as u32 - 1), (at.len() as u32 - 1, 1)],
            light: Default::default(),
            steps: 16,
            relief: false,
            fine: false,
            dither: false,
            scale: 3,
            goggles: Vec4::ZERO,
        }
    }

    #[test]
    fn only_clouds_wholly_out_of_both_views_are_left_out() {
        // 45 degrees to each side; the second eye turned 90 degrees to the right.
        let eye = |turn: f32| {
            let world_from_eye = Mat4::from_rotation_y(turn);
            EyeView {
                view_proj: projection_tan(-1.0, 1.0, -1.0, 1.0, NEAR) * world_from_eye.inverse(),
                tan: Vec4::ONE,
                right: Vec3::X,
                up: Vec3::Y,
                proj_y: 1.0,
                eye: Vec3::ZERO,
                forward: Vec3::NEG_Z,
                scale: 1.0,
            }
        };
        let c = clouds(&[
            // Ahead; behind; its middle left of the view but its corner in it; left of it.
            Vec3::new(0.0, 0.0, -1000.0),
            Vec3::new(0.0, 0.0, 1000.0),
            Vec3::new(-1090.0, 0.0, -1000.0),
            Vec3::new(-1110.0, 0.0, -1000.0),
            // To the right; around the eye.
            Vec3::new(1000.0, 0.0, 0.0),
            Vec3::ZERO,
        ]);
        let seen = |eyes: &[EyeView]| {
            let (v, b) = clouds_in_view(&c, eyes).unwrap();
            assert_eq!(v.len(), (b[0].1 + b[1].1) as usize * CLOUD_WORDS);
            assert_eq!(b[1], (b[0].1, 1), "the cloud around the eye stays the last");
            b[0].1
        };
        assert_eq!(seen(&[eye(0.0)]), 2);
        assert_eq!(seen(&[eye(0.0), eye(-std::f32::consts::FRAC_PI_2)]), 3);
    }
}
