// Upsamples the marched clouds (premultiplied colour and coverage) over the view, and writes
// the depth at which they turn opaque into the view's depth buffer (`depth`).

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::View
#import bevy_fast_clouds::pixels::{AROUND, DETAIL_REACH, flat_shade, round_about}
#import bevy_fast_clouds::scene_edge::{coverage_around, one_surface, texel_weight}

struct CloudGlobals {
    sun: vec4<f32>,
    // Resolution scale (view pixels per cloud pixel); w: whether to even out the jitter.
    params: vec4<f32>,
    // Night vision goggles' circle (render.rs `CloudShading::goggles`).
    goggles: vec4<f32>,
    // w: the side of the blocks the picture is drawn in (render.rs `CloudShading::blocks`).
    flash: vec4<f32>,
    line_a: vec4<f32>,
    line_b: vec4<f32>,
    line_color: vec4<f32>,
    fog: vec4<f32>,
    sun_color: vec4<f32>,
}

@group(0) @binding(0) var clouds: texture_2d<f32>;
@group(0) @binding(1) var clouds_sampler: sampler;
@group(0) @binding(2) var<uniform> view: View;
@group(0) @binding(3) var<uniform> globals: CloudGlobals;
@group(0) @binding(4) var distance: texture_2d<f32>;
// (Not bound for `depth`, which writes it.)
#ifdef MULTISAMPLED
@group(0) @binding(5) var depth_texture: texture_depth_multisampled_2d;
#else ifdef WEBGL2
@group(0) @binding(5) var depth_texture: texture_2d<f32>;
#else
@group(0) @binding(5) var depth_texture: texture_depth_2d;
#endif
@group(0) @binding(6) var depth_sampler: sampler;
// The layered clouds' depths (layered_cloud.wgsl), at the same scale; a black texel without them.
@group(0) @binding(7) var deck: texture_2d<f32>;

const NO_CLOUD: f32 = 65504.0;
// The clouds' flat shades in a picture drawn in blocks.
const SHADES: f32 = 8.0;
// With the dithered look all the scene beyond this (view units) counts as the sky.
const FAR_DITHERED: f32 = 2000.0;

struct DepthOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// Reverse infinite z: depth = near / view z. Of the colour only the alpha is written: the
// clouds' (render.rs `CloudShading::alpha`), whatever shows through them.
@fragment
fn depth(in: FullscreenVertexOutput) -> DepthOut {
    let texel = vec2<i32>((in.position.xy - view.viewport.xy) / globals.params.x);
    let z = textureLoad(distance, texel, 0).r;
    if (z >= NO_CLOUD) { discard; }
    let near = view.clip_from_view[3][2];
    var out: DepthOut;
    out.color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.depth = near / max(z, near);
    return out;
}

struct ColourOut {
    @location(0) color: vec4<f32>,
#ifdef MULTISAMPLED
    @builtin(sample_mask) samples: u32,
#endif
}

// The scene's depth `d` at the pixel `p`, 0 for the layered clouds' in it (they are no edge, what
// shows beside the cumulus before them is cloud too) and for what is too far: the sky's
// background, with the dithered look the sheets of cloud drawn as a screen door.
fn scene_only(d: f32, p: vec2<i32>) -> f32 {
    let t = (p - vec2<i32>(view.viewport.xy)) / i32(globals.params.x);
    let z = textureLoad(deck, clamp(t, vec2<i32>(0), vec2<i32>(textureDimensions(deck)) - 1), 0).z;
    let near = view.clip_from_view[3][2];
    let cloud = z > 0.0 && abs(d * z - near) < 1e-4 * near;
    let far = select(NO_CLOUD, FAR_DITHERED, globals.params.w == 0.0);
    return select(d, 0.0, cloud || d * far < near);
}

fn scene_depth(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth_texture));
    let q = clamp(p, vec2<i32>(0), size - 1);
#ifdef WEBGL2
    let uv = (vec2<f32>(q) + 0.5) / vec2<f32>(size);
    return scene_only(textureSampleLevel(depth_texture, depth_sampler, uv, 0.0).x, q);
#else
    return scene_only(textureLoad(depth_texture, q, 0), q);
#endif
}

// The scene's depth a cloud texel was marched up to (hull_cloud.wgsl `scene_depth_at`).
fn marched_depth(texel: vec2<i32>, scale: i32) -> f32 {
    let p = vec2<i32>(view.viewport.xy) + texel * scale;
    let q = p + (scale - 1);
    return max(
        max(scene_depth(p), scene_depth(vec2(q.x, p.y))),
        max(scene_depth(vec2(p.x, q.y)), scene_depth(q)),
    );
}

// The clouds before the surface at `depth`, from the texels round `p` (in texels) marched up to
// it; where there are none, the texel marched up to the nearest depth.
fn clouds_before(p: vec2<f32>, depth: f32) -> vec4<f32> {
    let scale = i32(globals.params.x);
    let last = vec2<i32>(textureDimensions(clouds)) - 1;
    var sum = vec4<f32>(0.0);
    var weight = 0.0;
    var most = 0.0;
    var closest = vec4<f32>(0.0);
    var off = 1e9;
    for (var i = 0; i < 9; i++) {
        let t = clamp(vec2<i32>(p) + vec2<i32>(i % 3, i / 3) - 1, vec2<i32>(0), last);
        let c = textureLoad(clouds, t, 0);
        let marched = marched_depth(t, scale);
        if (!one_surface(marched, depth)) {
            if (weight == 0.0 && abs(marched - depth) < off) {
                off = abs(marched - depth);
                closest = c;
            }
            continue;
        }
        let w = texel_weight(p, t);
        sum += w * c;
        weight += w;
        if (w > most) {
            most = w;
            closest = c;
        }
    }
    // (The dithered look keeps its pixels whole.)
    return select(closest, sum / max(weight, 1e-6), weight > 0.0 && globals.params.w > 0.0);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> ColourOut {
    var out: ColourOut;
#ifdef MULTISAMPLED
    out.samples = 0xffffffffu;
#endif
    // (The cloud texture is rounded up: only part of it covers the view.)
    let p = (in.position.xy - view.viewport.xy) / globals.params.x;
    let uv = p / vec2<f32>(textureDimensions(clouds));
    let around = coverage_around(clouds, clouds_sampler, p);
    if (around.y <= 0.0) { discard; }
    if (around.x > 0.99) {
        out.color = smooth_clouds(uv, in.position.xy);
        return out;
    }
    let at = vec2<i32>(in.position.xy);
    // The pixel's nearest and farthest surfaces (reverse z), then with those round it.
    var near = scene_depth(at);
    var far = near;
#ifdef MULTISAMPLED
    let samples = i32(textureNumSamples(depth_texture));
    for (var s = 1; s < samples; s++) {
        let d = scene_only(textureLoad(depth_texture, at, s), at);
        near = max(near, d);
        far = min(far, d);
    }
#endif
    var nearest = near;
    var farthest = far;
    let reach = i32(ceil(1.1 * globals.params.x));
    for (var i = 0; i < 4; i++) {
        let d = scene_depth(at + reach * (2 * vec2<i32>(i & 1, i >> 1u) - 1));
        nearest = max(nearest, d);
        farthest = min(farthest, d);
    }
    if (one_surface(nearest, farthest)) {
        out.color = smooth_clouds(uv, in.position.xy);
        return out;
    }
    let c = clouds_before(p, far);
    if (c.a <= 0.0) { discard; }
#ifdef MULTISAMPLED
    // The samples of something nearer: only if there are clouds before that too.
    if (!one_surface(near, far) && clouds_before(p, near).a < 0.5 * c.a) {
        out.samples = 0u;
        for (var s = 0; s < samples; s++) {
            let d = scene_only(textureLoad(depth_texture, at, s), at);
            out.samples |= select(0u, 1u << u32(s), one_surface(d, far));
        }
    }
#endif
    out.color = finished(c, uv, in.position.xy);
    return out;
}

// Away from the scene's edges.
fn smooth_clouds(uv: vec2<f32>, frag: vec2<f32>) -> vec4<f32> {
    var c = textureSampleLevel(clouds, clouds_sampler, uv, 0.0);
    // The march's jitter evens out over 3x3 pixels: averaged over about as many.
    if (globals.params.w > 0.0) {
        let d = 0.6 / vec2<f32>(textureDimensions(clouds));
        c = 0.25 * (textureSampleLevel(clouds, clouds_sampler, uv + d, 0.0)
            + textureSampleLevel(clouds, clouds_sampler, uv - d, 0.0)
            + textureSampleLevel(clouds, clouds_sampler, uv + vec2<f32>(d.x, -d.y), 0.0)
            + textureSampleLevel(clouds, clouds_sampler, uv + vec2<f32>(-d.x, d.y), 0.0));
    }
    if (c.a <= 0.0) { discard; }
    return finished(c, uv, frag);
}

// The clouds `c` at `uv` in their texture as the view's pixel `frag` shows them.
fn finished(clouds_there: vec4<f32>, uv: vec2<f32>, frag: vec2<f32>) -> vec4<f32> {
    var c = clouds_there;
    if (globals.flash.w > 0.0) {
        // Cloud or none, in flat shades (pixels.wgsl).
        if (c.a < 0.5) { discard; }
        let size = vec2<f32>(textureDimensions(clouds));
        let reach = DETAIL_REACH * globals.flash.w / globals.params.x / size;
        var near = vec4<f32>(0.0);
        for (var i = 0u; i < AROUND; i++) {
            near += textureSampleLevel(clouds, clouds_sampler, uv + reach * round_about(i), 0.0);
        }
        c = vec4<f32>(flat_shade(c.rgb / c.a, near, globals.sun_color.rgb, SHADES), 1.0);
    }
    return goggles(c, frag, globals.goggles, view.viewport);
}

// Night vision goggles that see only inside a circle (render.rs `CloudShading::goggles`): the
// clouds (premultiplied `c`) at pixel `frag` as the goggles show them inside it, a green
// phosphor picture (the application's), and in the light they keep outside it.
fn goggles(c: vec4<f32>, frag: vec2<f32>, g: vec4<f32>, viewport: vec4<f32>) -> vec4<f32> {
    if (g.x <= 0.0) { return c; }
    let d = (frag - viewport.xy - vec2<f32>(0.5 * viewport.z, g.y * viewport.w)) / (g.x * viewport.w);
    if (dot(d, d) >= 1.0) { return vec4<f32>(c.rgb * g.w, c.a); }
    let lum = dot(c.rgb / max(c.a, 1e-4), vec3<f32>(0.2126, 0.7152, 0.0722));
    let gain = mix(14.0, 2.5, clamp(g.z, 0.0, 1.0));
    let v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * gain)));
    let p = mix(vec3<f32>(0.0, 0.04, 0.01), vec3<f32>(0.3, 0.85, 0.2), v) + vec3<f32>(0.5, 0.15, 0.4) * v * v * v;
    return vec4<f32>(pow(min(p, vec3<f32>(1.0)), vec3<f32>(2.2)) * c.a, c.a);
}

