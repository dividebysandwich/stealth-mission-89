// Lays the marched blasts (blast.wgsl) over the view: of the four texels round a pixel those
// marched to about the pixel's own depth count, so a tree before the smoke keeps clean edges
// (`fragment`); then the depth at which a blast is opaque into the view's (`depth`).

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::View

struct Shading {
    sun: vec4<f32>,
    // Resolution scale, height of the haze's top, goggles over the whole view.
    params: vec4<f32>,
    sun_color: vec4<f32>,
    haze: vec4<f32>,
    above: vec4<f32>,
    below: vec4<f32>,
    flash: vec4<f32>,
    fog: vec4<f32>,
    // The goggles' circle (render.rs `CloudShading::goggles`).
    goggles: vec4<f32>,
}

@group(0) @binding(0) var colours: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
// View depths: where the blast starts, where it is opaque, the scene the march ended at.
@group(0) @binding(2) var depths: texture_2d<f32>;
@group(0) @binding(3) var<uniform> view: View;
@group(0) @binding(4) var<uniform> shading: Shading;
@group(0) @binding(5) var<uniform> look: vec4<f32>;
#ifdef MULTISAMPLED
@group(0) @binding(6) var depth_texture: texture_depth_multisampled_2d;
#else ifdef WEBGL2
@group(0) @binding(6) var depth_texture: texture_2d<f32>;
#else
@group(0) @binding(6) var depth_texture: texture_depth_2d;
#endif
@group(0) @binding(7) var nearest_sampler: sampler;

const NONE: f32 = 65504.0;

fn scene_depth(p: vec2<i32>) -> f32 {
#ifdef WEBGL2
    let size = vec2<f32>(textureDimensions(depth_texture));
    return textureSampleLevel(depth_texture, nearest_sampler, (vec2<f32>(p) + 0.5) / size, 0.0).x;
#else
    return textureLoad(depth_texture, p, 0);
#endif
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.position.xy - view.viewport.xy) / shading.params.x;
    let size = vec2<f32>(textureDimensions(colours));
    var c = textureSampleLevel(colours, linear_sampler, at / size, 0.0);
#ifndef WEBGL2
    let d = scene_depth(vec2<i32>(in.position.xy));
    let near = view.clip_from_view[3][2];
    let scene_z = select(NONE, min(near / d, NONE), d > 0.0);
    if (shading.params.x > 1.0) {
        let last = vec2<i32>(textureDimensions(colours)) - 1;
        let corner = floor(at - 0.5);
        let f = at - 0.5 - corner;
        var sum = vec4<f32>(0.0);
        var weight = 0.0;
        var closest = 1e9;
        var best = vec4<f32>(0.0);
        for (var i = 0; i < 4; i++) {
            let o = vec2<i32>(i & 1, i >> 1u);
            let texel = clamp(vec2<i32>(corner) + o, vec2<i32>(0), last);
            let w2 = mix(1.0 - f, f, vec2<f32>(o));
            let marched = textureLoad(depths, texel, 0);
            let colour = textureLoad(colours, texel, 0);
            // Nothing drawn there: no depth known, and nothing to add.
            var off = 0.0;
            // Behind where the blast ends the scene's depth doesn't matter.
            if (marched.z < NONE && min(marched.z, scene_z) < marched.w) {
                off = abs(marched.z - scene_z) / max(min(marched.z, scene_z), 1e-3);
            }
            let w = w2.x * w2.y * exp(-min(off * 40.0, 30.0)) + 1e-6 * w2.x * w2.y;
            sum += colour * w;
            weight += w;
            if (off < closest) {
                closest = off;
                best = colour;
            }
        }
        c = select(best, sum / max(weight, 1e-9), weight > 1e-4);
    }
    // Before all of the blast: none of it.
    let first = textureLoad(depths, vec2<i32>(at), 0).x;
    if (first < NONE && scene_z < first * 0.995) { discard; }
#endif
    if (c.a <= 0.002) { discard; }
    if (look.x > 0.5) { return c; }
    return goggles(c, in.position.xy, shading.goggles, view.viewport);
}

// (cloud_composite.wgsl `goggles`.)
fn goggles(c: vec4<f32>, frag: vec2<f32>, g: vec4<f32>, viewport: vec4<f32>) -> vec4<f32> {
    if (g.x <= 0.0) { return c; }
    let d = (frag - viewport.xy - vec2<f32>(0.5 * viewport.z, g.y * viewport.w)) / (g.x * viewport.w);
    // (Fire needs no light: outside the circle only the smoke is dimmed, `blast.wgsl`.)
    if (dot(d, d) >= 1.0) { return c; }
    let lum = dot(c.rgb / max(c.a, 1e-4), vec3<f32>(0.2126, 0.7152, 0.0722));
    let gain = mix(14.0, 2.5, clamp(g.z, 0.0, 1.0));
    let v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * gain)));
    let p = mix(vec3<f32>(0.0, 0.04, 0.01), vec3<f32>(0.3, 0.85, 0.2), v) + vec3<f32>(0.5, 0.15, 0.4) * v * v * v;
    return vec4<f32>(pow(min(p, vec3<f32>(1.0)), vec3<f32>(2.2)) * c.a, c.a);
}

struct DepthOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// Reverse infinite z: depth = near / view z. Colour is not written.
@fragment
fn depth(in: FullscreenVertexOutput) -> DepthOut {
    let z = textureLoad(depths, vec2<i32>((in.position.xy - view.viewport.xy) / shading.params.x), 0).y;
    if (z >= NONE) { discard; }
    let near = view.clip_from_view[3][2];
    var out: DepthOut;
    out.color = vec4<f32>(0.0);
    out.depth = near / max(z, near);
    return out;
}
