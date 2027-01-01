// The layered clouds over the view: upsampled (bilinear), kept off geometry nearer than where
// the clouds start (`fragment`); then where they are opaque, their depth into the view's depth
// buffer (`depth`), so transparent geometry behind them is hidden.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::View
#import bevy_fast_clouds::layered::{LayeredGlobals, NO_CLOUD, goggles}
#import bevy_fast_clouds::pixels::{AROUND, DETAIL_REACH, flat_shade, round_about}

@group(0) @binding(0) var clouds: texture_2d<f32>;
@group(0) @binding(1) var clouds_sampler: sampler;
@group(0) @binding(2) var depths: texture_2d<f32>;
@group(0) @binding(3) var<uniform> view: View;
@group(0) @binding(4) var<uniform> globals: LayeredGlobals;
#ifdef MULTISAMPLED
@group(0) @binding(5) var depth_texture: texture_depth_multisampled_2d;
#else ifdef WEBGL2
@group(0) @binding(5) var depth_texture: texture_2d<f32>;
#else
@group(0) @binding(5) var depth_texture: texture_depth_2d;
#endif
@group(0) @binding(6) var depth_sampler: sampler;

fn scene_depth(p: vec2<i32>) -> f32 {
#ifdef WEBGL2
    let size = vec2<f32>(textureDimensions(depth_texture));
    return textureSampleLevel(depth_texture, depth_sampler, (vec2<f32>(p) + 0.5) / size, 0.0).x;
#else
    return textureLoad(depth_texture, p, 0);
#endif
}

// Steps of coverage in a picture drawn in blocks: the veils keep some of their transparency.
const VEILS: f32 = 3.0;
// Their flat shades: more than the cumulus alone get, the decks are softer.
const SHADES: f32 = 12.0;

// Where the clouds start at a texel (view z). The picture is accumulated over frames, the depths
// are this frame's alone: along an edge, where its jittered ray found nothing, the nearest of the
// texels round it (else the edge is cut into a comb over the ground).
fn start_at(texel: vec2<i32>) -> f32 {
    var first = textureLoad(depths, texel, 0).x;
    if (first < NO_CLOUD) {
        return first;
    }
    let last = vec2<i32>(textureDimensions(depths)) - 1;
    for (var i = 0; i < 9; i++) {
        let at = clamp(texel + vec2<i32>(i % 3, i / 3) - 1, vec2<i32>(0), last);
        first = min(first, textureLoad(depths, at, 0).x);
    }
    return first;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let res = globals.params.y;
    let local = in.position.xy - view.viewport.xy;
    let size = vec2<f32>(textureDimensions(clouds));
    let uv = local / res / size;
    var c = textureSampleLevel(clouds, clouds_sampler, uv, 0.0);
    if (c.a <= 0.0) {
        discard;
    }
    let first = start_at(vec2<i32>(local / res));
    let d = scene_depth(vec2<i32>(in.position.xy));
    let near = view.clip_from_view[3][2];
    let scene_z = select(1e30, near / d, d > 0.0);
    if (scene_z < first * 0.97) {
        discard;
    }
    if (globals.flash.w > 0.0) {
        // Hard edges and flat shades (pixels.wgsl).
        let cover = round(c.a * VEILS) / VEILS;
        if (cover <= 0.0) {
            discard;
        }
        let reach = DETAIL_REACH * globals.flash.w / res / size;
        var near = vec4<f32>(0.0);
        for (var i = 0u; i < AROUND; i++) {
            near += textureSampleLevel(clouds, clouds_sampler, uv + reach * round_about(i), 0.0);
        }
        c = vec4<f32>(flat_shade(c.rgb / c.a, near, globals.sun_color.rgb, SHADES) * cover, cover);
    }
    return goggles(c, in.position.xy, globals.goggles, view.viewport);
}

struct DepthOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// Reverse infinite z: depth = near / view z. Of the colour only the alpha is written: the
// clouds' (render.rs `CloudShading::alpha`), whatever shows through them.
@fragment
fn depth(in: FullscreenVertexOutput) -> DepthOut {
    let res = globals.params.y;
    let texel = vec2<i32>((in.position.xy - view.viewport.xy) / res);
    let z = textureLoad(depths, texel, 0).z;
    if (z >= NO_CLOUD) { discard; }
    let near = view.clip_from_view[3][2];
    var out: DepthOut;
    out.color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.depth = near / max(z, near);
    return out;
}
