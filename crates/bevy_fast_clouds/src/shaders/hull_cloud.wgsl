// The clouds one by one: each a box with one of the baked shapes (library.rs) stretched over it,
// marched from its front to where it turns opaque. The stored distance skips the empty space, the
// billows are cut into the smooth body's edge by tiling noise, and the light is read from the
// shape's stored depth towards the sun.
//
// The modern look (without DITHER) cuts and lights them after "Nubis Cubed" and "Nubis" (A.
// Schneider, Guerrilla Games, SIGGRAPH 2023 and 2017), the body standing for their dimensional
// profile. Classic mode keeps its own noise and light: its ramp follows the luminance, tuned with
// them.
//
// MARCH_STEPS: samples in the cloud at most. RELIEF: a second density towards the sun, the
// billows' own shade. FINE: the noise folded once more near the eye. DITHER: whole ramp colours
// and screen-door coverage with a 4x4 ordered dither (classic). MULTISAMPLED / WEBGL2: how the
// scene's depth is read. RES_SCALE > 1 marches one pixel per RES_SCALE x RES_SCALE view pixels;
// COARSE: twice the clouds' own scale (cloud_refine.wgsl).

#import bevy_render::view::View

struct GpuVolume {
    // The slot's box (world), the cloud's radius and height.
    box_min: vec3<f32>,
    radius: f32,
    box_max: vec3<f32>,
    height: f32,
    // Slot, camera inside, 1 for a storm cell with its anvil and its texture times 2, which way
    // round.
    misc: vec4<u32>,
    // Fill, darken, world units per unit of the stored distance, noise offset.
    fill: vec4<f32>,
    // The two clouds standing in its sun: centre (world) and strength, half axes; with those how
    // far the cloud's top leans over, x and z; for an anvil the cosine and sine of its veer.
    shade: array<vec4<f32>, 4>,
}

struct CloudGlobals {
    // Direction to the sun, haze distance.
    sun: vec4<f32>,
    // Resolution scale, frame counter, height up to which the haze lies.
    params: vec4<f32>,
    // Night vision goggles' circle (render.rs `CloudShading::goggles`; cloud_composite.wgsl).
    goggles: vec4<f32>,
    // w: the side of the blocks the picture is drawn in (render.rs `CloudShading::blocks`).
    flash: vec4<f32>,
    // Line light: one end and intensity, the other end and reach, colour.
    line_a: vec4<f32>,
    line_b: vec4<f32>,
    line_color: vec4<f32>,
    // Fog over the clouds: colour, amount.
    fog: vec4<f32>,
    // The sunlit side's colour, how warm it is.
    sun_color: vec4<f32>,
    // Shade ramp: 0 sunlit (and the haze colour) .. 15 darkest.
    ramp: array<vec4<f32>, 16>,
}

struct FragOut {
    // Premultiplied colour and coverage.
    @location(0) color: vec4<f32>,
#ifndef WEBGL2
    // View depth (view units) where the cloud turns opaque: what it hides behind it. (WebGL2
    // can't blend it differently from the colour: left out.)
    @location(1) distance: f32,
#endif
}

// No opaque cloud (the largest half float).
const NO_CLOUD: f32 = 65504.0;
// What a cloud farther than that is stored as: still in front of all that lies beyond it.
const FARTHEST: f32 = 65472.0;
const NEVER: f32 = 1e9;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) volume_index: u32,
}

#ifdef MULTISAMPLED
@group(0) @binding(0) var depth_texture: texture_depth_multisampled_2d;
#else ifdef WEBGL2
// WebGL2: the depth bound as a float texture, read through a nearest sampler (GLSL can't load
// from a depth texture, and unsampled, wgpu leaves it filtered: incomplete, reading 0).
@group(0) @binding(0) var depth_texture: texture_2d<f32>;
@group(0) @binding(8) var depth_sampler: sampler;
#else
@group(0) @binding(0) var depth_texture: texture_depth_2d;
#endif
@group(0) @binding(1) var<uniform> view: View;
@group(0) @binding(2) var<uniform> globals: CloudGlobals;
@group(0) @binding(4) var shape_atlas: texture_3d<f32>;
@group(0) @binding(5) var light_atlas: texture_3d<f32>;
@group(0) @binding(6) var noise: texture_3d<f32>;
// Repeating, trilinear.
@group(0) @binding(7) var smooth_sampler: sampler;

fn depth(p: vec2<i32>) -> f32 {
#ifdef WEBGL2
    let size = vec2<f32>(textureDimensions(depth_texture));
    return textureSampleLevel(depth_texture, depth_sampler, (vec2<f32>(p) + 0.5) / size, 0.0).x;
#else
    return textureLoad(depth_texture, p, 0);
#endif
}

#if AVAILABLE_STORAGE_BUFFER_BINDINGS > 0
@group(0) @binding(3) var<storage, read> volumes: array<GpuVolume>;

fn volume(i: u32) -> GpuVolume {
    return volumes[i];
}
#else
// No storage buffers (WebGL2): the volumes, 8 texels each, in one texture CLOUD_DATA_WIDTH
// texels wide (render.rs `CloudData`).
@group(0) @binding(3) var cloud_data: texture_2d<u32>;

fn texel(i: u32) -> vec4<u32> {
    return textureLoad(cloud_data, vec2<u32>(i % #{CLOUD_DATA_WIDTH}u, i / #{CLOUD_DATA_WIDTH}u), 0);
}

fn texel_f(i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(texel(i));
}

fn volume(i: u32) -> GpuVolume {
    let k = 8u * i;
    let a = texel_f(k);
    let b = texel_f(k + 1u);
    return GpuVolume(a.xyz, a.w, b.xyz, b.w, texel(k + 2u), texel_f(k + 3u),
        array<vec4<f32>, 4>(texel_f(k + 4u), texel_f(k + 5u), texel_f(k + 6u), texel_f(k + 7u)));
}
#endif

const MARCH_STEPS: i32 = #{MARCH_STEPS};
const RES_SCALE: i32 = #{RES_SCALE};
// The atlas (library.rs `COLUMNS`, `ROWS`, `TURNS`, `SLOT`) and the noise's texels (layered/noise.rs `SHAPE`).
const COLUMNS: f32 = #{COLUMNS}.0;
const ROWS: f32 = #{ROWS}.0;
const TURNS: f32 = #{TURNS}.0;
const SLOT: f32 = #{SLOT}.0;
const NOISE_SIZE: f32 = #{NOISE_SIZE}.0;
// The stored light's falloff (library.rs `LIGHT_K`).
const LIGHT_K: f32 = 3.0;

// --- The clouds' contrast (gl/clouds.glsl follows it) ---------------------------------------
// Optical depth of one cloud radius of cloud, and of a neighbour as thick as it is wide.
const DEPTH_TAU: f32 = 16.0;
const NEIGHBOUR_TAU: f32 = 9.0;
// How much less light the creases between the billows get.
const CREASE: f32 = 0.55;
#ifdef DITHER
// Brightness of direct sunlight on a lit edge.
const SUNLIT: f32 = 2.2;
// Light diffused through the cloud between, and how fast it falls with optical depth.
const DIFFUSED: f32 = 0.5;
const DIFFUSED_FALL: f32 = 0.16;
// Optical depth of the billow towards the sun.
const RELIEF_TAU: f32 = 2.6;
// How fast the shadow deepens with optical depth and the sky's light left deep in it, the shaded
// sides' blue.
const SHADE_FALL: f32 = 0.12;
const SHADE_FLOOR: f32 = 0.5;
const SKY_TINT: vec3<f32> = vec3<f32>(0.68, 0.92, 1.3);
const SUN_TINT: vec3<f32> = vec3<f32>(1.0, 1.0, 1.0);
const SUNLIT_BEHIND: f32 = SUNLIT;
const FLARE: f32 = 0.4;
const FLARE_FROM: f32 = 2.2;
const FLARE_AHEAD: f32 = FLARE_FROM;
const RELIEF_STEP: f32 = 0.07;
const CREASED: f32 = 1.0;
// The noise's mip for the billow towards the sun, over the billow's own.
const RELIEF_LEVEL: f32 = 0.5;
// How deep the noise cuts into the body's edge.
const ERODE: f32 = 0.78;
#else
// Brightness of the sunlight with the sun ahead and behind, and of what is diffused through the
// cloud between, which falls with the optical depth.
const SUNLIT: f32 = 1.8;
const SUNLIT_BEHIND: f32 = 1.5;
const DIFFUSED: f32 = 0.5;
const DIFFUSED_FALL: f32 = 0.16;
// Past this much light an edge flares up, the sooner the more it stands against the sun.
const FLARE: f32 = 0.45;
const FLARE_FROM: f32 = 2.2;
const FLARE_AHEAD: f32 = 1.7;
// Optical depth of the billow towards the sun, and how far off it is looked for (cloud radii).
const RELIEF_TAU: f32 = 4.0;
const RELIEF_STEP: f32 = 0.11;
// How fast the shadow deepens with the optical depth, and the sky's light left deep in it.
const SHADE_FALL: f32 = 0.22;
const SHADE_FLOOR: f32 = 0.32;
// How deep the creases are for the light.
const CREASED: f32 = 1.5;
// The sunlight's warmth and the shaded sides' blue.
const SUN_TINT: vec3<f32> = vec3<f32>(1.04, 0.98, 0.9);
const SKY_TINT: vec3<f32> = vec3<f32>(0.52, 0.83, 1.42);
// How deep wisps and billows cut into the body, and how much of them is the fine noise at the
// body's edge and deep in it.
const WISP_CUT: f32 = 0.6;
const BILLOW_CUT: f32 = 0.44;
const FINE_EDGE: f32 = 0.2;
const FINE_CORE: f32 = 0.42;
// From very close even the fine noise is too coarse: it is folded twice, all of it where a pixel
// is CLOSE_FROM of a noise tile, none from CLOSE_TO on.
const CLOSE_CUT: f32 = 0.35;
const CLOSE_FROM: f32 = 0.0008;
const CLOSE_TO: f32 = 0.002;
// Here and there the edge frays into wisps instead, some of them off on their own: how deep these
// cut, how soft what is left thins out, how contrasted they are and about which value, how much
// broad ones there are among the fine, and how much of it a storm cell shows.
const FRAY_CUT: f32 = 1.3;
const FRAY_SOFT: f32 = 0.3;
const FRAY_SHARP: f32 = 2.8;
const FRAY_MID: f32 = 0.7;
const FRAY_BROAD: f32 = 0.5;
const FRAY_STORM: f32 = 0.6;
// The frayed patches: waves per tile of the noise (radians), and from where on them it frays.
const FRAY_WAVES: f32 = 9.0;
const FRAY_FROM: f32 = -0.3;
const FRAY_TO: f32 = 0.4;
// Far off the wisps are lost between the pixels: none from FRAY_FAR on (a pixel, in noise tiles).
const FRAY_NEAR: f32 = 0.007;
const FRAY_FAR: f32 = 0.013;
// The noise's mip: a little sharper than the pixels, and softer for the billow towards the sun.
const SHARPEN: f32 = 0.5;
const RELIEF_LEVEL: f32 = 1.3;
#endif
// --------------------------------------------------------------------------------------------

// Extinction at full density, over the cloud's radius: an edge turns opaque in about a
// twentieth of it.
const EXTINCTION: f32 = 48.0;
// Clear air above the clouds (world units of haze distance).
const CLEAR_HAZE: f32 = 80000.0;

const CUBE_UNIT: array<vec3<f32>, 36> = array<vec3<f32>, 36>(
    vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 1.0), vec3(1.0, 1.0, 1.0),
    vec3(0.0, 0.0, 1.0), vec3(1.0, 1.0, 1.0), vec3(0.0, 1.0, 1.0),
    vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0),
    vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(1.0, 1.0, 0.0),
    vec3(1.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 1.0, 0.0),
    vec3(1.0, 0.0, 1.0), vec3(1.0, 1.0, 0.0), vec3(1.0, 1.0, 1.0),
    vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, 1.0, 1.0),
    vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 1.0), vec3(0.0, 1.0, 0.0),
    vec3(0.0, 1.0, 1.0), vec3(1.0, 1.0, 1.0), vec3(1.0, 1.0, 0.0),
    vec3(0.0, 1.0, 1.0), vec3(1.0, 1.0, 0.0), vec3(0.0, 1.0, 0.0),
    vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 1.0),
    vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 1.0), vec3(0.0, 0.0, 1.0),
);

@vertex
fn vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) inst: u32) -> VsOut {
    let vol = volume(inst);
    let world = mix(vol.box_min, vol.box_max, CUBE_UNIT[vid]);
    var out: VsOut;
    out.clip = view.clip_from_world * vec4(world, 1.0);
    out.world = world;
    out.volume_index = inst;
    return out;
}

fn sat(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

fn ramp(k: f32) -> vec3<f32> {
    let f = clamp(k, 0.0, 15.0);
    let i = u32(floor(f));
    return mix(globals.ramp[i].rgb, globals.ramp[min(i + 1u, 15u)].rgb, fract(f));
}

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// 4x4 ordered dither threshold.
fn bayer4(p: vec2<u32>) -> f32 {
    var m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[(p.y & 3u) * 4u + (p.x & 3u)] + 0.5) / 16.0;
}

// Interleaved gradient noise, the same every frame: hides the last of the steps' banding.
fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

// Henyey-Greenstein, 1 for isotropic scattering.
fn hg(c: f32, g: f32) -> f32 {
    let g2 = g * g;
    return (1.0 - g2) / max(pow(1.0 + g2 - 2.0 * g * c, 1.5), 1e-3);
}

fn phase(c: f32, k: f32) -> f32 {
    return mix(hg(c, 0.75 * k), hg(c, -0.3 * k), 0.5);
}

// Depth of the scene under a cloud pixel: at reduced resolution the nearest of its block's
// corners, so clouds never spread over the edges of nearer geometry.
fn scene_depth_at(pixel: vec2<i32>) -> f32 {
    if (RES_SCALE == 1) {
        return depth(pixel);
    }
    let last = vec2<i32>(textureDimensions(depth_texture)) - 1;
    let p = pixel * RES_SCALE;
    let q = min(p + (RES_SCALE - 1), last);
    return max(
        max(depth(min(p, last)), depth(vec2(q.x, p.y))),
        max(depth(vec2(p.x, q.y)), depth(q)),
    );
}

fn ray_box(ro: vec3<f32>, rd: vec3<f32>, bmin: vec3<f32>, bmax: vec3<f32>) -> vec2<f32> {
    let inv = 1.0 / rd;
    let t0 = (bmin - ro) * inv;
    let t1 = (bmax - ro) * inv;
    let lo = min(t0, t1);
    let hi = max(t0, t1);
    return vec2<f32>(max(max(lo.x, lo.y), lo.z), min(min(hi.x, hi.y), hi.z));
}

// A point of an anvil from its box's middle, x along the wind (or one of the other axes: the
// quarter turns are `turned`'s).
fn along_wind(vol: GpuVolume, p: vec3<f32>) -> vec3<f32> {
    let d = p - 0.5 * (vol.box_min + vol.box_max);
    let c = vol.shade[1].w;
    let s = vol.shade[3].w;
    return vec3<f32>(c * d.x + s * d.z, d.y, c * d.z - s * d.x);
}

// Where a point of the box is in the atlas. The shape leans over and stands one of four ways
// round (library.rs `turned`).
fn atlas_uvw(vol: GpuVolume, p_world: vec3<f32>) -> vec3<f32> {
    var p = p_world;
    var lean = vec3<f32>(vol.shade[1].w, 0.0, vol.shade[3].w);
    if (cloud_texture(vol) == TEXTURE_FIBROUS) {
        // Turned to lie along the wind (library.rs `veer`).
        p = 0.5 * (vol.box_min + vol.box_max) + along_wind(vol, p);
        lean = vec3<f32>(0.0);
    }
    let size = vol.box_max - vol.box_min - abs(lean);
    let foot = vol.box_min - min(lean, vec3<f32>(0.0));
    let up = (p.y - foot.y) / size.y;
    let at = clamp((p - foot - lean * up) / size, vec3<f32>(0.5 / SLOT), vec3<f32>(1.0 - 0.5 / SLOT));
    let q = select(at, at.zyx, (vol.misc.w & 1u) != 0u);
    let uvw = select(q, vec3<f32>(1.0 - q.x, q.y, 1.0 - q.z), (vol.misc.w & 2u) != 0u);
    let slot = f32(vol.misc.x);
    let corner = vec2<f32>(slot - COLUMNS * floor(slot / COLUMNS), floor(slot / COLUMNS));
    return vec3<f32>((uvw.xy + corner) / vec2<f32>(COLUMNS, ROWS), uvw.z);
}

// The same place in the light's atlas, one slot deep for each way round.
fn light_uvw(vol: GpuVolume, uvw: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(uvw.xy, (uvw.z + f32(vol.misc.w)) / TURNS);
}

// Where p is in the noise (tiles).
fn noise_uvw(vol: GpuVolume, p: vec3<f32>) -> vec3<f32> {
    // Billows in proportion to the cloud, from a few hundred metres down to a few dozen.
    var q = p - vol.box_min;
    if (cloud_texture(vol) == TEXTURE_FIBROUS) {
        // Streaks along the wind.
        let d = along_wind(vol, p);
        q = select(d, d.zyx, (vol.misc.w & 1u) != 0u) * STREAK;
    }
    return q / noise_tile(vol) + vol.fill.w;
}

// How much the noise takes from the body's edge at p, 0..1: little at the billows' middles, all
// in the creases between them. `body`: the body there, `h` how high up the cloud; `level`: the
// noise's mip; `near`: how much of the noise folded over near the eye. In y, what it takes where
// the edge frays (`frayed`).
fn erosion(vol: GpuVolume, p: vec3<f32>, body: f32, h: f32, level: f32, near: f32) -> vec2<f32> {
    let n = textureSampleLevel(noise, smooth_sampler, noise_uvw(vol, p), level);
#ifdef DITHER
    let billow = n.g * 0.55 + n.b * 0.3 + n.a * 0.15;
    var e = sat((0.72 - billow) / 0.5);
#ifdef FINE
    let fold = abs(abs(n.a * 2.0 - 1.0) * 2.0 - 1.0);
    e = sat(e + near * 0.32 * (fold * fold - 0.4));
#endif
    return vec2<f32>(e, 0.0);
#else
    let wisps = mix(n.r, n.g, 0.5 * body);
    let billows = mix(n.b, n.a, mix(FINE_EDGE, FINE_CORE, body));
    var e = 1.0 - mix(wisps, billows, billowy(vol, h));
#ifdef FINE
    let fold = abs(abs(n.a * 2.0 - 1.0) * 2.0 - 1.0);
    e += CLOSE_CUT * near * (fold * fold - 0.35);
#endif
    let wisp = sat(0.5 - FRAY_SHARP * (mix(n.g, n.r, FRAY_BROAD) - FRAY_MID));
    return vec2<f32>(sat(e), wisp);
#endif
}

#ifndef DITHER
// How much the edge frays at p, 0..1: in patches far broader than the billows. Not a lens, nor what
// is all wisps already.
fn frayed(vol: GpuVolume, p: vec3<f32>) -> f32 {
    let q = noise_uvw(vol, p) * FRAY_WAVES;
    let w = sin(q + 1.5 * sin(0.65 * q.yzx));
    return by_texture(vol, FRAY_STORM, 0.0, 0.0, 0.0, 1.0)
        * smoothstep(FRAY_FROM, FRAY_TO, w.x * w.z + 0.5 * w.y);
}

// Billows (1) where the cloud builds up, wisps (0) where it thins out: at its foot, all through
// a shred or an anvil.
fn billowy(vol: GpuVolume, h: f32) -> f32 {
    return by_texture(vol, 1.0, 1.0, 0.0, 0.0, 0.95) * mix(0.35, 1.0, smoothstep(0.03, 0.3, h));
}

// A cloud flatter than wide has smaller heads: finer billows, and its body grows faster upwards.
fn flatness(vol: GpuVolume) -> f32 {
    return clamp(vol.height / vol.radius, 0.45, 1.0);
}
#endif

// How the noise cuts into a cloud (library.rs `Form::texture`): billows, hardly at all (a lens),
// right through it (a shred), or in streaks (an anvil).
const TEXTURE_SMOOTH: u32 = 1u;
const TEXTURE_RAGGED: u32 = 2u;
const TEXTURE_FIBROUS: u32 = 3u;
// How the streaks' noise is drawn out: along the wind, upwards, across it.
const STREAK: vec3<f32> = vec3<f32>(0.2, 1.4, 1.0);

fn cloud_texture(vol: GpuVolume) -> u32 {
    return vol.misc.z >> 1u;
}

// For a storm cell, a lens, a shred, an anvil, any other cloud.
fn by_texture(vol: GpuVolume, storm: f32, smooth_one: f32, ragged: f32, fibrous: f32, other: f32) -> f32 {
    let t = cloud_texture(vol);
    let plain = select(other, storm, (vol.misc.z & 1u) != 0u);
    let thin = select(plain, fibrous, t == TEXTURE_FIBROUS);
    return select(select(thin, ragged, t == TEXTURE_RAGGED), smooth_one, t == TEXTURE_SMOOTH);
}

fn noise_tile(vol: GpuVolume) -> f32 {
#ifdef DITHER
    let heap = 1.0;
#else
    let heap = flatness(vol);
#endif
    return by_texture(vol, 1.7, 2.6, 0.8, 1.2, heap) * sqrt(vol.radius * 900.0);
}

// The density where the body is `body` and the noise takes `e` (`erosion`), `h` up the cloud and the
// edge frayed by `fray`.
fn eroded(vol: GpuVolume, body: f32, e: vec2<f32>, h: f32, fray: f32) -> f32 {
    // A cloud building up or thinning out: less body, more holes.
    let b = body - 0.8 * (1.0 - vol.fill.x);
#ifdef DITHER
    // The base is a little smoother than the rest (but a shred's and an anvil's).
    let low = by_texture(vol, 0.75, 0.45, 1.0, 1.0, 0.8);
    let cut = ERODE * by_texture(vol, 0.7, 0.14, 1.15, 1.05, 1.0) * e.x * mix(low, 1.0, smoothstep(0.02, 0.22, h));
    let d = sat((b - cut) / (1.0 - cut));
    // Firm close behind the edge.
    return sqrt(sqrt(d) * d);
#else
    let deep = mix(mix(WISP_CUT, BILLOW_CUT, billowy(vol, h)), FRAY_CUT, fray);
    let cut = deep * by_texture(vol, 0.85, 0.14, 1.15, 1.05, 1.0) * mix(e.x, e.y, fray);
    // The wisps cut right through the edge, but not into the solid inside.
    let d = max(sat((b - cut) / max(1.0 - cut, FRAY_SOFT)), smoothstep(0.55, 0.9, b) * fray);
    return mix(sqrt(d), d, fray);
#endif
}

// Optical depth of the clouds standing between p and the sun (volume.rs `shaders`): the ray's
// way through their ellipsoids, thinning out softly at their edges.
fn neighbours(vol: GpuVolume, p: vec3<f32>, sun: vec3<f32>) -> f32 {
    var tau = 0.0;
    for (var i = 0; i < 2; i++) {
        let c = vol.shade[2 * i];
        if (c.w <= 0.0) { continue; }
        let r = vol.shade[2 * i + 1].xyz;
        let o = (p - c.xyz) / r;
        let d = sun / r;
        let a = dot(d, d);
        let b = dot(o, d);
        let disc = b * b - a * (dot(o, o) - 1.0);
        if (disc <= 0.0) { continue; }
        let q = sqrt(disc);
        // Of the ray's longest way through (2 / sqrt(a)).
        let chord = max(q - b, 0.0) - max(-q - b, 0.0);
        tau += c.w * NEIGHBOUR_TAU * 0.5 * chord / sqrt(a);
    }
    return tau;
}

// Light of the line light at p: a bright core around the channel, and the cloud facing it lit out
// to its reach.
fn line_glow(p: vec3<f32>, body: f32) -> f32 {
    let i = globals.line_a.w;
    if (i <= 0.0) { return 0.0; }
    let a = globals.line_a.xyz;
    let ab = globals.line_b.xyz - a;
    let t = sat(dot(p - a, ab) / max(dot(ab, ab), 1e-3));
    let d = length(a + ab * t - p);
    let reach = globals.line_b.w;
    let core = d / (reach * 0.06);
    let halo = d / (reach * 0.25);
    let fade = 1.0 - smoothstep(0.5 * reach, 1.5 * reach, d);
    let lit = 1.0 - 0.5 * body;
    return i * fade * (1.6 / (1.0 + core * core) + 2.0 * lit / (1.0 + halo * halo));
}

// How far a point at distance t has hazed out, 0..1: the weather's visibility on the part of the
// way under and among the cloud bases, clear air above (tall clouds stand out of the haze).
fn haze_amount(cam: vec3<f32>, p: vec3<f32>, t: f32) -> f32 {
    let haze = globals.sun.w;
    if (haze <= 0.0) { return 0.0; }
    let lo = min(cam.y, p.y);
    let hi = max(cam.y, p.y);
    let low = sat((globals.params.z - lo) / max(hi - lo, 1.0));
    return sat(t / 1.5 * mix(1.0 / max(haze, CLEAR_HAZE), 1.0 / haze, low));
}

// What distant clouds haze into: the sunlit cloud colour, at sunset warmer towards the sun.
fn haze_color(cos_t: f32) -> vec3<f32> {
    let towards = sat(cos_t);
    let w = globals.sun_color.w * (0.5 + 0.5 * towards);
    return mix(globals.ramp[0].rgb, globals.sun_color.rgb * (0.8 + 0.6 * towards * towards), w);
}

// Colour of a sample: `tau` optical depth to the sun, `sky` how much of the sky it sees, `crease`
// how far down between the billows, `h` how high in the cloud.
fn shade(vol: GpuVolume, tau: f32, sky: f32, crease: f32, h: f32, cos_t: f32) -> vec3<f32> {
    // Three multiple scattering octaves of a two-lobe phase, and light diffused through the
    // cloud between, gone deep in it.
    let scatter = exp(-tau) * phase(cos_t, 1.0) + 0.5 * exp(-0.4 * tau) * phase(cos_t, 0.5)
        + 0.25 * exp(-0.16 * tau) * phase(cos_t, 0.25);
    let sunlight = mix(SUNLIT_BEHIND, SUNLIT, smoothstep(-0.4, 0.3, cos_t));
    let energy = sunlight * scatter + DIFFUSED * exp(-DIFFUSED_FALL * tau) * (1.0 - CREASE * crease);
    // Soft saturation: lit billows keep their gradients.
    let sunlit = 1.0 - exp(-energy);
    // How deep in shadow it is: 0 at the lit edge. Dark clouds (storms) only darken there, their
    // lit edges stay as bright as any cloud's.
    let deep = 1.0 - exp(-SHADE_FALL * tau);
    let warm = 0.6 * globals.sun_color.w;
    let above = mix(ramp(3.0) * SKY_TINT, globals.sun_color.rgb * 0.5, warm);
    let below = mix(ramp(15.0) * SKY_TINT, globals.sun_color.rgb * 0.3, warm);
    var ambient = mix(below, above, sat(1.3 * h) * mix(0.15, 1.0, sky));
    ambient *= mix(1.0, SHADE_FLOOR, deep) * (1.0 - vol.fill.y * deep) * (1.0 - CREASE * crease);
    // What comes through the cloud has turned to the shade's colour.
    let through = globals.sun_color.rgb * mix(vec3<f32>(1.0), SKY_TINT, deep * (1.0 - globals.sun_color.w));
    var light = mix(ambient, through * SUN_TINT, sunlit);
    // Rims towards the sun flare up.
    let flare_from = mix(FLARE_FROM, FLARE_AHEAD, sat(2.0 * cos_t));
    light += globals.sun_color.rgb * min(max(energy - flare_from, 0.0), 1.0) * FLARE;
    // A warm (sunset) colour past 1 would clip channel by channel into white: scaled as a whole.
    if (globals.sun_color.w > 0.0) {
        light /= max(max(light.r, max(light.g, light.b)), 1.0);
    }
    return light;
}

@fragment
fn fragment(in: VsOut) -> FragOut {
    let vol = volume(in.volume_index);
    let cam = view.world_position;
    let to_hull = in.world - cam;
    let rd = to_hull / max(length(to_hull), 1e-5);

    // Distance to the opaque scene along the ray (reverse infinite z: depth = near / view z).
    // The view may be scaled (an XR rig scaled to the cockpit): view units are `scale` world
    // units.
    let scene_depth = scene_depth_at(vec2<i32>(in.clip.xy));
    let near = view.clip_from_view[3][2];
    let scale = length(view.world_from_view[2].xyz);
    let forward = -view.world_from_view[2].xyz / scale;
    let t_scene =
        select(1e9, near / scene_depth * scale / max(dot(rd, forward), 1e-4), scene_depth > 0.0);

    let hull = ray_box(cam, rd, vol.box_min, vol.box_max);
    let t1 = min(hull.y, t_scene);
    var t = max(hull.x, 0.0);
    if (t1 <= t) { discard; }

    let p_px = vec2<u32>(in.clip.xy);
#ifdef DITHER
    let jitter = select(bayer4(p_px + vec2<u32>(1u, 2u)), 0.5, globals.flash.w > 0.0);
#else
    let jitter = ign(in.clip.xy);
#endif
    // Width of a marched pixel at distance 1.
    let pixel = 2.0 * f32(RES_SCALE) / (view.clip_from_view[1][1] * view.viewport.w);
#ifdef COARSE
    // The coarse march draws the same cloud: the noise as the clouds' own pixels take it.
    let detail = 0.5 * pixel;
#else
    let detail = pixel;
#endif
    let sun = globals.sun.xyz;
    let cos_t = dot(rd, sun);
    let tile = noise_tile(vol);
    let sigma = EXTINCTION * by_texture(vol, 1.0, 0.8, 0.4, 0.6, 1.0) / vol.radius;
    // An anvil is thin for its width.
    let thin = by_texture(vol, 1.0, 1.0, 1.0, 0.4, 1.0);
#ifdef FINE
    let fine_step = 0.016 * thin * vol.radius;
#else
    let fine_step = 0.022 * thin * vol.radius;
#endif
    // Far off nothing smaller than a pixel matters.
    let least = max(fine_step, 1.5 * pixel * t);

    var transmittance = 1.0;
    var t_opaque = NEVER;
    var light = vec3<f32>(0.0);
    var weight = 0.0;
    var t_sum = 0.0;
    var started = false;
    var taken = 0;
    // Short steps left after backing up to an edge; the last step's length if it found nothing.
    var close_in = 0;
    var empty = 0.0;
    for (var s = 0; s < 3 * MARCH_STEPS; s++) {
        if (t >= t1 || transmittance < 0.03 || taken >= MARCH_STEPS) { break; }
        let at = t;
        let p = cam + rd * at;
        let uvw = atlas_uvw(vol, p);
        let shape = textureSampleLevel(shape_atlas, smooth_sampler, uvw, 0.0);
        if (shape.r <= 0.002) {
            // Outside the body: as far as the stored distance says there is nothing.
            t += max(shape.g * vol.fill.z, least);
            started = false;
            empty = 0.0;
            continue;
        }
        if (!started) {
            // The steps start a little apart from pixel to pixel.
            started = true;
            t += (jitter - 0.5) * least;
        }
        taken += 1;
        // Short steps through the edge, longer ones in the solid inside, longer the more of them
        // were needed (a ray along the edge).
        var ds = least * (1.0 + 2.0 * shape.r) * (1.0 + 2.0 * f32(taken) / f32(MARCH_STEPS));
        if (close_in > 0) {
            close_in -= 1;
            ds = 0.25 * ds;
        }
        let h = sat((p.y - vol.box_min.y) / (vol.box_max.y - vol.box_min.y));
#ifdef DITHER
        let level = log2(max(max(pixel * t, 0.35 * ds) * NOISE_SIZE / tile, 1.0));
        let close = 1.0 - smoothstep(0.004, 0.014, pixel * t / tile);
#else
        let level = max(log2(max(detail * t, 0.35 * ds) * NOISE_SIZE / tile) - SHARPEN, 0.0);
        let close = 1.0 - smoothstep(CLOSE_FROM, CLOSE_TO, detail * t / tile);
#endif
        var dens = 1.0;
        var crease = 0.0;
        var fray = 0.0;
        if (shape.r < 0.98 || vol.fill.x < 1.0) {
            let e = erosion(vol, p, shape.r, h, level, close);
            crease = e.x;
#ifndef DITHER
            fray = frayed(vol, p) * (1.0 - smoothstep(FRAY_NEAR, FRAY_FAR, detail * t / tile));
#endif
            dens = eroded(vol, shape.r, e, h, fray);
        }
        if (dens <= 0.004) {
            t += ds;
            empty = ds;
            continue;
        }
#ifdef RELIEF
        // Stepped into a billow: back up and feel for its edge, or every pixel would find it
        // at another depth (grain). Wisps are soft: no need there.
        if (empty > 0.0 && close_in == 0 && transmittance > 0.3 && fray < 0.5) {
            t -= 0.8 * empty;
            empty = 0.0;
            close_in = 5;
            continue;
        }
#endif
        empty = 0.0;
        // No cloud counts past the scene: with the eye in one, a whole step (tens of metres)
        // would lie over the cockpit, less than a metre off.
        let a = 1.0 - exp(-sigma * dens * min(ds, t_scene - at));
        let w = transmittance * a;
        // Cloud towards the sun: stored for the smooth body, plus the neighbours'.
        let stored = textureSampleLevel(light_atlas, smooth_sampler, light_uvw(vol, uvw), 0.0).r;
        var tau = -log(max(stored, 0.004)) / LIGHT_K * DEPTH_TAU + neighbours(vol, p, sun);
#ifdef RELIEF
        // The billow in front of the sample.
        let q = p + sun * RELIEF_STEP * thin * vol.radius;
        let body = textureSampleLevel(shape_atlas, smooth_sampler, atlas_uvw(vol, q), 0.0).r;
        tau += RELIEF_TAU * eroded(vol, body, erosion(vol, q, body, h, level + RELIEF_LEVEL, 0.0), h, fray);
#endif
        var c = shade(vol, tau, shape.b, sat(CREASED * crease), h, cos_t);
        c += globals.line_color.rgb * line_glow(p, shape.r);
        light += c * w;
        weight += w;
        t_sum += t * w;
        transmittance *= 1.0 - a;
        if (transmittance < 0.5 && t_opaque == NEVER) {
            t_opaque = t;
        }
        t += ds;
    }

    var alpha = 1.0 - transmittance;
    if (alpha <= 0.004) { discard; }
    var rgb = light / weight;
    // Nearly opaque is opaque: nothing bright behind shows through thick cloud.
    if (transmittance < 0.03) {
        alpha = 1.0;
    }
#ifdef DITHER
    // Screen door coverage and whole ramp entries, as classic mode draws its dithered fills.
    let k = 12.0 * sat(1.1 - 1.1 * luminance(rgb) / max(luminance(globals.sun_color.rgb), 1e-3));
    if (globals.flash.w > 0.0) {
        // In a picture drawn in blocks a dither would be a grid of holes: the ramp unbroken and
        // the coverage as it is, for the composite to make flat and hard (pixels.wgsl).
        let whole = u32(floor(k));
        rgb = mix(globals.ramp[whole].rgb, globals.ramp[whole + 1u].rgb, fract(k));
    } else {
        if (alpha < bayer4(p_px)) { discard; }
        rgb = globals.ramp[u32(clamp(floor(k + bayer4(p_px + vec2<u32>(2u, 3u))), 0.0, 15.0))].rgb;
        alpha = 1.0;
    }
#endif
    let t_mean = t_sum / weight;
    rgb += globals.flash.rgb;
    rgb = mix(rgb, haze_color(cos_t), haze_amount(cam, cam + rd * t_mean, t_mean));
    rgb = mix(rgb, globals.fog.rgb, globals.fog.a);
    var out: FragOut;
#ifndef WEBGL2
    let z = min(t_opaque * dot(rd, forward) / scale, FARTHEST);
    out.distance = select(z, NO_CLOUD, t_opaque == NEVER);
#endif
    out.color = vec4<f32>(rgb * alpha, alpha);
    return out;
}
