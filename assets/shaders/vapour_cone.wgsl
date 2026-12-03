// Vapour cones (vapour_cone.rs): a bell-shaped shell round a jet near the speed of sound. Thin
// towards its apex behind the canopy, frayed there into streaks, densest just ahead of its
// sharp rim (the shock) aft of the wings. A shell of condensed vapour: seen edge-on it looks
// through more of it (brighter at its outline), and it boils (streaks drifting).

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
    params: vec4<f32>,
    sun: vec4<f32>,
    ambient: vec4<f32>,
    // y: daylight 0 (night) .. 1 (day), z: night vision goggles.
    light_info: vec4<f32>,
    // zw: tracking camera picture size (FLIR view).
    dots: vec4<f32>,
};

// Brightness at night (the trails').
const NIGHT: f32 = 0.22;
// The vapour's palette colour (the contrails' white).
const COLOUR: u32 = 15u;
// How thick the shell is looked through face-on (its density's scale), and the most it can
// be looked through edge-on (times face-on).
const THICKNESS: f32 = 1.1;
const EDGE_ON: f32 = 3.0;
// Streaks round the cone: coarse and fine.
const STREAKS: vec2<f32> = vec2<f32>(23.0, 61.0);

struct ConeMaterial {
    // x: density 0..1, y: seconds, z: seed.
    params: vec4<f32>,
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> material: ConeMaterial;
// Storage, or a uniform buffer where there are none (WebGL2: palette_material.rs).
#if AVAILABLE_STORAGE_BUFFER_BINDINGS > 0
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<storage, read> globals: Globals;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<uniform> globals: Globals;
#endif

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // x: 0 (apex) .. 1 (rim), y: 0..1 round the cone.
    @location(1) uv: vec2<f32>,
    @location(2) normal: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(v.position, 1.0)).xyz;
    var out: VertexOutput;
    out.clip_position = position_world_to_clip(world);
    out.world = world;
    out.normal = mesh_functions::mesh_normal_local_to_world(v.normal, v.instance_index);
    out.uv = v.uv;
    return out;
}

fn hash(n: f32) -> f32 {
    return fract(sin(n * 127.1 + 311.7) * 43758.5453);
}

// Value noise round the cone (`cells` cells, wrapping), boiling over time.
fn streak(u: f32, cells: f32, time: f32, seed: f32) -> f32 {
    let x = u * cells;
    let i = floor(x);
    let f = smoothstep(0.0, 1.0, x - i);
    let j = (i + 1.0) % cells;
    let k = floor(time);
    let s = smoothstep(0.0, 1.0, time - k);
    let at = vec4<f32>(i, j, i, j) + seed + vec4<f32>(k, k, k + 1.0, k + 1.0) * 17.0;
    let h = vec4<f32>(hash(at.x), hash(at.y), hash(at.z), hash(at.w));
    return mix(mix(h.x, h.y, f), mix(h.z, h.w, f), s);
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

// Night vision goggles (light_info.z): the trails' (trail.wgsl).
fn nvg(rgb: vec3<f32>, clip: vec4<f32>) -> vec3<f32> {
    if (!nvg_seen(clip.xy)) { return rgb; }
    let lum = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let gain = mix(14.0, 2.5, clamp(globals.light_info.y, 0.0, 1.0));
    var v = sqrt(1.0 - exp(-lum * gain));
    v = smoothstep(0.12, 0.95, v);
    let p = vec2<u32>(clip.xy);
    var h = p.x * 0x27d4eb2du ^ p.y * 0x165667b1u ^ u32(globals.dots.y * 60.0) * 0x9e3779b9u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    let grain = select(0.06, mix(0.16, 0.05, v), globals.light_info.z > 1.5);
    v = clamp(v + (f32(h >> 8u) / 16777216.0 - 0.5) * grain, 0.0, 1.0);
    let c = mix(vec3<f32>(0.0, 0.04, 0.01), vec3<f32>(0.3, 0.85, 0.2), v) + vec3<f32>(0.5, 0.15, 0.4) * v * v * v;
    return pow(min(c, vec3<f32>(1.0)), vec3<f32>(2.2));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = material.params;
    // FLIR (tracking camera): the vapour is as cold as the air round it.
    if (globals.params.z != 0.0 && all(abs(view.viewport.zw - globals.dots.zw) < vec2<f32>(0.5))) {
        discard;
    }
    let t = clamp(in.uv.x, 0.0, 1.0);
    let u = in.uv.y;
    let boil = p.y * 3.0;
    let coarse = streak(u, STREAKS.x, boil + t * 1.5, p.z);
    let fine = streak(u, STREAKS.y, boil * 1.7 - t * 2.5, p.z + 41.0);
    let s = smoothstep(0.25, 0.75, 0.55 * coarse + 0.45 * fine);
    // Frayed towards the apex (streaks reaching forward), densest ahead of the rim, cut off
    // sharply at the shock.
    let front = smoothstep(0.15, 0.75, t + (s - 0.5) * 0.5);
    let dense = front * (0.15 + 0.85 * t * t * t) * (1.0 - smoothstep(0.95, 1.0, t)) * (0.2 + 1.4 * s);
    let n = normalize(in.normal);
    let facing = abs(dot(n, normalize(view.world_position - in.world)));
    // Edge-on, through more of the shell, but soft at the outline (a shell of some depth).
    let through = min(1.0 / max(facing, 1e-3), EDGE_ON) * smoothstep(0.0, 0.35, facing);
    let a = (1.0 - exp(-THICKNESS * dense * through)) * clamp(p.x, 0.0, 1.0);
    if (a <= 0.003) {
        discard;
    }
    // Lit from outside: the side away from the sun a little grey (with the lighting options).
    let sun = globals.sun.xyz;
    let shade = select(1.0, 0.8 + 0.2 * dot(n, normalize(sun)), dot(sun, sun) > 1e-6);
    let light = mix(NIGHT, 1.0, clamp(globals.light_info.y, 0.0, 1.0)) * shade;
    return vec4<f32>(nvg(globals.palette[COLOUR].rgb * light, in.clip_position), a);
}
