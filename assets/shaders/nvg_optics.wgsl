// The goggles' optics (nvg_optics.rs): inside the tube's circle, what is near blurred (the
// objective is focused at infinity) and the saturated lights glaring. Four passes, each built
// from this file by its definition: BRIGHT (the picture's saturated pixels inside the tube, at
// a quarter of its size), BLUR (across with BLUR_X, then down: the halo), COMPOSITE (the
// picture, its near pixels blurred, the halo over it; outside the tube unchanged).

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Params {
    // The view's place in its picture (pixels).
    viewport: vec4<f32>,
    // The tube's circle (centre x, y, radius; pixels), the near plane.
    tube: vec4<f32>,
    // Glare from, full (linear luminance), the halo's strength, the clock (s).
    glare: vec4<f32>,
    // The blur circle's radius (pixels) of something one metre off, the most, the halo's
    // sigma (small pixels).
    focus: vec4<f32>,
    // The halo picture's size (small pixels), the picture's pixels per small pixel.
    small: vec4<f32>,
};

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

// The tube's circle: 0 at its centre, 1 on its edge.
fn tube_r2(p: vec2<f32>, params: Params) -> f32 {
    let d = (p - params.tube.xy) / params.tube.z;
    return dot(d, d);
}

fn hash(p: vec2<u32>, seed: u32) -> f32 {
    var h = p.x * 0x27d4eb2du ^ p.y * 0x165667b1u ^ seed * 0x9e3779b9u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = h ^ (h >> 13u);
    return f32(h >> 8u) / 16777216.0;
}

#ifdef BRIGHT
@group(0) @binding(0) var colour: texture_2d<f32>;
@group(0) @binding(1) var<uniform> params: Params;

// How much a small pixel's picture pixels glare (inside the tube).
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let n = i32(params.small.z);
    let base = params.viewport.xy + floor(in.position.xy) * params.small.z;
    let hi = vec2<i32>(params.viewport.xy + params.viewport.zw) - 1;
    var sum = 0.0;
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let p = base + vec2<f32>(f32(x), f32(y)) + 0.5;
            if (tube_r2(p, params) >= 1.0) { continue; }
            let c = textureLoad(colour, min(vec2<i32>(p), hi), 0).rgb;
            sum += smoothstep(params.glare.x, params.glare.y, dot(c, LUMA));
        }
    }
    let g = sum / f32(n * n);
    return vec4<f32>(g, g, g, 1.0);
}
#endif

#ifdef BLUR
@group(0) @binding(0) var halo: texture_2d<f32>;
@group(0) @binding(1) var halo_sampler: sampler;
@group(0) @binding(2) var<uniform> params: Params;

// A gaussian over 3 sigmas either side.
const TAPS: i32 = 12;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
#ifdef BLUR_X
    let dir = vec2<f32>(1.0 / params.small.x, 0.0);
#else
    let dir = vec2<f32>(0.0, 1.0 / params.small.y);
#endif
    let step = params.focus.z * 3.0 / f32(TAPS);
    var sum = 0.0;
    var total = 0.0;
    for (var k = -TAPS; k <= TAPS; k++) {
        let t = f32(k) * 3.0 / f32(TAPS);
        let w = exp(-0.5 * t * t);
        sum += w * textureSampleLevel(halo, halo_sampler, in.uv + dir * f32(k) * step, 0.0).r;
        total += w;
    }
    let g = sum / total;
    return vec4<f32>(g, g, g, 1.0);
}
#endif

#ifdef COMPOSITE
@group(0) @binding(0) var colour: texture_2d<f32>;
@group(0) @binding(1) var halo: texture_2d<f32>;
@group(0) @binding(2) var halo_sampler: sampler;
@group(0) @binding(3) var<uniform> params: Params;
#ifdef DEPTH
#ifdef MULTISAMPLED
@group(0) @binding(4) var depth: texture_depth_multisampled_2d;
#else
@group(0) @binding(4) var depth: texture_depth_2d;
#endif
#endif

// Samples gathered for the blur of what is near (spread over the largest blur circle).
const SAMPLES: i32 = 40;
const GOLDEN: f32 = 2.39996323;
// The halo's colour: the phosphor's green, a little whiter at its core.
const HALO: vec3<f32> = vec3<f32>(0.25, 0.75, 0.12);
// The blur takes the grain away (it was in the picture before): this much is put back.
const GRAIN: f32 = 0.18;
// The tube's optics darken towards its edge.
const VIGNETTE: f32 = 0.3;

#ifdef DEPTH
// The distance along the view of a (reversed, infinite) depth.
fn view_depth(px: vec2<i32>) -> f32 {
    let d = textureLoad(depth, px, 0);
    return params.tube.w / max(d, 1e-7);
}
#endif

// The radius (pixels) of the blur circle of something `z` metres off.
fn blur_circle(z: f32) -> f32 {
    return clamp(params.focus.x / z - 0.5, 0.0, params.focus.y);
}

// A point pulled inside the tube's circle (the eye's night outside it is no part of its
// picture).
fn in_tube(p: vec2<f32>) -> vec2<f32> {
    let d = p - params.tube.xy;
    let r = length(d);
    let edge = params.tube.z * 0.97;
    return select(p, params.tube.xy + d * (edge / r), r > edge);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = in.position.xy;
    let px = vec2<i32>(p);
    let src = textureLoad(colour, px, 0);
    let r2 = tube_r2(p, params);
    if (r2 >= 1.0) { return src; }
    var c = src.rgb;
    var blurred = 0.0;
#ifdef DEPTH
    // Gathered from round the pixel: a sample adds where its own blur circle reaches this
    // pixel; one farther off than this pixel at most with twice this pixel's circle (what is
    // in focus behind a blurred edge stays sharp but where the edge spreads over it).
    let lo = vec2<i32>(params.viewport.xy);
    let hi = vec2<i32>(params.viewport.xy + params.viewport.zw) - 1;
    let z0 = view_depth(px);
    let own = blur_circle(z0);
    let reach = params.focus.y;
    // Interleaved gradient noise turns the pattern from pixel to pixel (smoother than white
    // noise).
    let turn = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715)))) * 6.2831853;
    var total = 1.0;
    for (var i = 0; i < SAMPLES; i++) {
        let r = reach * sqrt((f32(i) + 0.5) / f32(SAMPLES));
        let a = f32(i) * GOLDEN + turn;
        let q = clamp(vec2<i32>(in_tube(p + vec2<f32>(cos(a), sin(a)) * r)), lo, hi);
        let z = view_depth(q);
        var circle = blur_circle(z);
        if (z > z0) { circle = min(circle, own * 2.0); }
        let m = smoothstep(r - 1.0, r + 1.0, circle);
        c += mix(c / total, textureLoad(colour, q, 0).rgb, m);
        total += 1.0;
        blurred += m;
    }
    c /= total;
    blurred = clamp(blurred / f32(SAMPLES) * 4.0, 0.0, 1.0);
#endif
    // The tube's grain again over the blur (the picture's was averaged away).
    let n = hash(vec2<u32>(px), u32(params.glare.w * 60.0) + 7u) - 0.5;
    c *= 1.0 + n * GRAIN * blurred;
    // The saturated lights' halo.
    let uv = (p - params.viewport.xy) / (params.small.xy * params.small.z);
    let g = textureSampleLevel(halo, halo_sampler, uv, 0.0).r * params.glare.z;
    c += HALO * g + vec3<f32>(0.4, 0.3, 0.3) * g * g;
    c *= 1.0 - VIGNETTE * smoothstep(0.45, 1.0, r2);
    return vec4<f32>(min(c, vec3<f32>(1.0)), src.a);
}
#endif
