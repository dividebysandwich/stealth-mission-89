// Explosion particles (explosions.rs): camera-facing quads batched into one mesh, each vertex
// pushed out along the view's right / up axes in the vertex shader so the quads face whichever
// view draws them (main view, XR eyes, tracking camera). Soft round puffs with a little noise:
// fireballs glow, smoke and dust take the daylight. In cloud mode (`params.x`, the billboard
// clouds: weather/billboard.rs) the puffs come shaded from the cloud ramp, fade into the haze
// far out and away right in front of the eye.

#import bevy_pbr::{
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
}

// Leading part of the shared palette globals (palette_material.rs `Globals`).
struct Globals {
    palette: array<vec4<f32>, 256>,
    sky_ring: array<vec4<f32>, 4>,
    ground_g: array<vec4<f32>, 4>,
    // w: modern shading.
    params: vec4<f32>,
    sun: vec4<f32>,
    ambient: vec4<f32>,
    // y: daylight 0 (night) .. 1 (day), z: night vision goggles.
    light_info: vec4<f32>,
    // zw: tracking camera picture size (FLIR view).
    dots: vec4<f32>,
};

// Brightness of unlit smoke at night.
const NIGHT: f32 = 0.18;

// x: cloud mode (2: with hard edges and flat shades, Pixelize), y: haze distance (metres), z:
// lightning flash, w: with the goggles' tube 1 + the light the clouds keep outside it
// (`ParticleMaterial::params`, billboard.rs).
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> params: vec4<f32>;
// Storage, or a uniform buffer where there are none (WebGL2: palette_material.rs).
#if AVAILABLE_STORAGE_BUFFER_BINDINGS > 0
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<storage, read> globals: Globals;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<uniform> globals: Globals;
#endif

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    // Particle centre.
    @location(0) position: vec3<f32>,
    // xy: corner (-1 .. 1), z: radius (metres), w: rotation (radians).
    @location(1) corner: vec4<f32>,
    // Linear colour and alpha.
    @location(2) colour: vec4<f32>,
    // x: glow 0 (lit by daylight) .. 1 (emissive), y: noise seed.
    @location(3) look: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    @location(2) look: vec2<f32>,
    // Cloud mode: the puff's fade with distance.
    @location(3) fade: f32,
};

// Lightning colour on the clouds (`BOLT_COLOR` in palette.wgsl).
const BOLT_COLOR: vec3<f32> = vec3<f32>(0.55, 0.58, 0.75);

// Cloud mode: a puff `d` metres from the eye, of radius `r`, fades into the haze far out and
// away right in front of the eye (flying through a cloud).
fn cloud_fade(d: f32, r: f32) -> f32 {
    let haze = 1.0 - smoothstep(0.3 * params.y, params.y, d);
    return haze * smoothstep(0.25 * r, 1.1 * r, d);
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let centre = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(v.position, 1.0)).xyz;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let c = cos(v.corner.w);
    let s = sin(v.corner.w);
    let k = vec2<f32>(v.corner.x * c - v.corner.y * s, v.corner.x * s + v.corner.y * c) * v.corner.z;
    var out: VertexOutput;
    out.clip_position = position_world_to_clip(centre + right * k.x + up * k.y);
    out.uv = v.corner.xy;
    out.colour = v.colour;
    out.look = v.look;
    out.fade = 1.0;
    if (params.x > 0.0) {
        out.fade = cloud_fade(distance(centre, view.world_position), v.corner.z);
    }
    return out;
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// Whether the goggles see pixel `frag` (palette.wgsl `nvg_seen`): with their tube (light_info.z
// 3) only inside its circle (goggles.rs `TUBE_Y`, `TUBE_R`), the tracking camera's picture
// whole.
fn nvg_seen(frag: vec2<f32>) -> bool {
    let z = globals.light_info.z;
    if (z < 2.5) { return z != 0.0; }
    let vp = view.viewport;
    if (all(abs(vp.zw - globals.dots.zw) < vec2<f32>(0.5))) { return true; }
    let d = (frag - vp.xy - vec2<f32>(0.5 * vp.z, 0.35 * vp.w)) / (0.35 * vp.w);
    return dot(d, d) < 1.0;
}

// Night vision goggles (light_info.z), as in trail.wgsl.
fn nvg(rgb: vec3<f32>, clip: vec4<f32>) -> vec3<f32> {
    if (!nvg_seen(clip.xy)) { return rgb; }
    let lum = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let gain = mix(14.0, 2.5, clamp(globals.light_info.y, 0.0, 1.0));
    let v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * gain)));
    let c = mix(vec3<f32>(0.0, 0.04, 0.01), vec3<f32>(0.3, 0.85, 0.2), v) + vec3<f32>(0.5, 0.15, 0.4) * v * v * v;
    return pow(min(c, vec3<f32>(1.0)), vec3<f32>(2.2));
}

// Billboard clouds in big square pixels: steps of a puff's coverage, one of its shades.
const PUFF_STEPS: f32 = 3.0;
const PUFF_SHADE: f32 = 0.09;

// 4x4 ordered dither threshold (classic mode), as in palette.wgsl.
fn bayer4(p: vec2<u32>) -> f32 {
    var m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[(p.y & 3u) * 4u + (p.x & 3u)] + 0.5) / 16.0;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r >= 1.0) {
        discard;
    }
    // Lumpy edge: the radius at which the puff fades varies with the angle and the seed.
    let n = noise(in.uv * 2.6 + vec2<f32>(in.look.y * 17.0, in.look.y * 31.0));
    let edge = 0.55 + 0.45 * n;
    var a = in.colour.a * in.fade * (1.0 - smoothstep(edge * 0.55, edge, r));
    if (a <= 0.004) {
        discard;
    }
    let glow = in.look.x;
    if (params.x > 0.0) {
        // Billboard cloud: the ramp's shade from the CPU, a little lumpiness, the lightning.
        var lumps = 0.86 + 0.24 * n + 0.08 * in.uv.y;
        let blocks = params.x > 1.5;
        if (blocks) {
            // In big square pixels (pixelize.rs `cloud_block`): the puff whole up to its edge,
            // its share of the haze in steps, a few flat shades.
            if (r > 0.78 * edge) { discard; }
            a = round(min(1.25 * in.colour.a * in.fade, 1.0) * PUFF_STEPS) / PUFF_STEPS;
            if (a <= 0.0) { discard; }
            lumps = round(lumps / PUFF_SHADE) * PUFF_SHADE;
        }
        var c = in.colour.rgb * lumps + BOLT_COLOR * params.z;
        if (globals.params.z != 0.0 && all(abs(view.viewport.zw - globals.dots.zw) < vec2<f32>(0.5))) {
            c = vec3<f32>(0.2);
        } else if (params.w > 0.0) {
            // The goggles' tube: shaded unseen by them (weather.rs `shade_clouds`), seen
            // through them inside it, in the night's light round it.
            c = select(c * (params.w - 1.0), nvg(c, in.clip_position), nvg_seen(in.clip_position.xy));
        }
        if (globals.params.w == 0.0) {
            // (A dither in blocks would be a grid of holes.)
            if (a < select(bayer4(vec2<u32>(in.clip_position.xy) + vec2<u32>(1u, 3u)), 0.5, blocks)) {
                discard;
            }
            a = 1.0;
        }
        return vec4<f32>(c, a);
    }
    // Fireballs are hotter (whiter) in the middle.
    var rgb = in.colour.rgb * (1.0 + glow * (1.0 - r) * 0.9);
    // Lit puffs: darker underside / noisy shading, dimmed at night.
    let light = mix(NIGHT, 1.0, clamp(globals.light_info.y, 0.0, 1.0));
    rgb = mix(rgb * light * (0.8 + 0.35 * n + 0.15 * in.uv.y), rgb, glow);
    // FLIR (tracking camera): hot fire white, smoke a cool grey.
    if (globals.params.z != 0.0 && all(abs(view.viewport.zw - globals.dots.zw) < vec2<f32>(0.5))) {
        rgb = mix(vec3<f32>(0.12), vec3<f32>(1.0), glow);
    } else {
        rgb = nvg(rgb, in.clip_position);
    }
    // Classic shading: no blending, an ordered dither of the coverage like the plumes.
    if (globals.params.w == 0.0) {
        if (a < bayer4(vec2<u32>(in.clip_position.xy) + vec2<u32>(1u, 3u))) {
            discard;
        }
        a = 1.0;
    }
    return vec4<f32>(rgb, a);
}
