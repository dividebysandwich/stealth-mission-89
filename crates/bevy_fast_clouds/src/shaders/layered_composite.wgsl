// The layered clouds over the view: upsampled (bilinear), kept off geometry nearer than where
// the clouds start (`fragment`); then where they are opaque, their depth into the view's depth
// buffer (`depth`), so transparent geometry behind them is hidden.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::View
#import bevy_fast_clouds::layered::{LayeredGlobals, NO_CLOUD, goggles}
#import bevy_fast_clouds::pixels::{AROUND, DETAIL_REACH, flat_shade, round_about}
#import bevy_fast_clouds::scene_edge::{coverage_around, one_surface, texel_weight}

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

struct ColourOut {
    @location(0) color: vec4<f32>,
#ifdef MULTISAMPLED
    @builtin(sample_mask) samples: u32,
#endif
}

// View z of a (reversed) scene depth, as far as the march's textures hold.
fn view_z(d: f32) -> f32 {
    let near = view.clip_from_view[3][2];
    return select(NO_CLOUD, min(near / d, NO_CLOUD), d > 0.0);
}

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
fn fragment(in: FullscreenVertexOutput) -> ColourOut {
    let res = globals.params.y;
    let local = in.position.xy - view.viewport.xy;
    let at = vec2<i32>(in.position.xy);
    let size = vec2<f32>(textureDimensions(clouds));
    let uv = local / res / size;
    let last = vec2<i32>(size) - 1;
    let own = min(vec2<i32>(local / res), last);
    let around = coverage_around(clouds, clouds_sampler, local / res);
    if (around.y <= 0.0) { discard; }
    // The pixel's nearest and farthest surfaces, then with those round it.
    var near = view_z(scene_depth(at));
    var far = near;
    var edge = false;
#ifdef MULTISAMPLED
    let samples = i32(textureNumSamples(depth_texture));
#endif
    if (around.x < 0.99) {
#ifdef MULTISAMPLED
        for (var s = 1; s < samples; s++) {
            let z = view_z(textureLoad(depth_texture, at, s));
            near = min(near, z);
            far = max(far, z);
        }
#endif
        var nearest = near;
        var farthest = far;
        let reach = i32(ceil(0.5 * res)) + 1;
        let last_pixel = vec2<i32>(textureDimensions(depth_texture)) - 1;
        for (var i = 0; i < 4; i++) {
            let q = at + reach * (2 * vec2<i32>(i & 1, i >> 1u) - 1);
            let z = view_z(scene_depth(clamp(q, vec2<i32>(0), last_pixel)));
            nearest = min(nearest, z);
            farthest = max(farthest, z);
        }
        edge = !one_surface(nearest, farthest);
    }
    var first = start_at(own);
    var c = textureSampleLevel(clouds, clouds_sampler, uv, 0.0);
    if (edge) {
        // An edge: the texels marched up to the farthest surface.
        var sum = vec4<f32>(0.0);
        var weight = 0.0;
        var start = NO_CLOUD;
        for (var i = 0; i < 9; i++) {
            let t = clamp(own + vec2<i32>(i % 3, i / 3) - 1, vec2<i32>(0), last);
            let marched = textureLoad(depths, t, 0);
            if (!one_surface(marched.w, far)) { continue; }
            let w = texel_weight(local / res, t);
            sum += w * textureLoad(clouds, t, 0);
            weight += w;
            start = min(start, marched.x);
        }
        if (weight > 0.0) {
            c = sum / weight;
            first = start;
        } else {
            c = textureLoad(clouds, own, 0);
        }
    }
    // Nothing before something nearer than where the clouds start.
    if (c.a <= 0.0 || far < first * 0.97) {
        discard;
    }
    var out: ColourOut;
#ifdef MULTISAMPLED
    out.samples = 0xffffffffu;
    if (near < first * 0.97) {
        out.samples = 0u;
        for (var s = 0; s < samples; s++) {
            let z = view_z(textureLoad(depth_texture, at, s));
            out.samples |= select(0u, 1u << u32(s), z >= first * 0.97);
        }
    }
#endif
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
    out.color = goggles(c, in.position.xy, globals.goggles, view.viewport);
    return out;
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
