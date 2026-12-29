// Upsamples the marched clouds (premultiplied colour and coverage) over the view, and writes
// the depth at which they turn opaque into the view's depth buffer (`depth`).

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::View
#import bevy_fast_clouds::pixels::{AROUND, DETAIL_REACH, flat_shade, round_about}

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

const NO_CLOUD: f32 = 65504.0;
// The clouds' flat shades in a picture drawn in blocks.
const SHADES: f32 = 8.0;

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

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // The cloud texture is rounded up: only part of it covers the view.
    let used = view.viewport.zw / globals.params.x;
    let size = vec2<f32>(textureDimensions(clouds));
    let uv = in.uv * used / size;
    var c = textureSampleLevel(clouds, clouds_sampler, uv, 0.0);
    // The march's jitter evens out over 3x3 pixels: averaged over about as many.
    if (globals.params.w > 0.0) {
        let d = 0.6 / size;
        c = 0.25 * (textureSampleLevel(clouds, clouds_sampler, uv + d, 0.0)
            + textureSampleLevel(clouds, clouds_sampler, uv - d, 0.0)
            + textureSampleLevel(clouds, clouds_sampler, uv + vec2<f32>(d.x, -d.y), 0.0)
            + textureSampleLevel(clouds, clouds_sampler, uv + vec2<f32>(-d.x, d.y), 0.0));
    }
    if (c.a <= 0.0) { discard; }
    if (globals.flash.w > 0.0) {
        // Cloud or none, in flat shades (pixels.wgsl).
        if (c.a < 0.5) { discard; }
        let reach = DETAIL_REACH * globals.flash.w / globals.params.x / size;
        var near = vec4<f32>(0.0);
        for (var i = 0u; i < AROUND; i++) {
            near += textureSampleLevel(clouds, clouds_sampler, uv + reach * round_about(i), 0.0);
        }
        c = vec4<f32>(flat_shade(c.rgb / c.a, near, globals.sun_color.rgb, SHADES), 1.0);
    }
    return goggles(c, in.position.xy, globals.goggles, view.viewport);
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

