// Takes over the nearest clouds from their coarse march (half the resolution of the clouds'
// picture) where it is smooth, and marks those pixels: only the others, along edges and
// contrasts, are marched again (render.rs `draw_cloud_hulls`).

#import bevy_render::view::View

@group(0) @binding(0) var colour: texture_2d<f32>;
@group(0) @binding(1) var distance: texture_2d<f32>;
#ifdef MULTISAMPLED
@group(0) @binding(2) var scene: texture_depth_multisampled_2d;
#else
@group(0) @binding(2) var scene: texture_depth_2d;
#endif
@group(0) @binding(3) var smooth_sampler: sampler;
@group(0) @binding(4) var<uniform> view: View;

// View pixels per coarse one.
const COARSE: i32 = #{COARSE};
// The most coverage and colour may change around a pixel.
const COVERAGE: f32 = 0.4;
const COLOUR: f32 = 0.16;
// Geometry nearer than this times the cloud cuts into it.
const BEHIND: f32 = 1.5;
// The marks (render.rs `HULL_DEPTHS`): over the nearest clouds; over them all, the pixel full.
const TAKEN: f32 = 0.01 * #{TAKEN_PERCENT}.0;
const FULL: f32 = 0.999;
// No opaque cloud (hull_cloud.wgsl).
const NO_CLOUD: f32 = 65504.0;

struct Out {
    @location(0) colour: vec4<f32>,
    @location(1) distance: f32,
    @builtin(frag_depth) mark: f32,
}

@fragment
fn fragment(@builtin(position) p: vec4<f32>) -> Out {
    let q = vec2<i32>(p.xy) / 2;
    let size = textureDimensions(colour);
    let last = vec2<i32>(size) - 1;
    let last_scene = vec2<i32>(textureDimensions(scene)) - 1;
    var lo = vec4<f32>(1e9);
    var hi = vec4<f32>(-1e9);
    for (var i = 0; i < 9; i++) {
        let c = textureLoad(colour, clamp(q + vec2<i32>(i % 3, i / 3) - 1, vec2<i32>(0), last), 0);
        lo = min(lo, c);
        hi = max(hi, c);
    }
    if (hi.a == 0.0) {
        // Nothing there.
        return Out(vec4<f32>(0.0), NO_CLOUD, TAKEN);
    }
    let spread = hi - lo;
    if (spread.a > COVERAGE || max(spread.r, max(spread.g, spread.b)) > COLOUR) {
        discard;
    }
    // An edge of the scene, unless well behind full cloud. (Reversed: the nearest is the
    // greatest.)
    var cloud = 0.0;
    var far = 1.0;
    var near = 0.0;
    for (var i = 0; i < 9; i++) {
        let at = clamp(q + vec2<i32>(i % 3, i / 3) - 1, vec2<i32>(0), last);
        cloud = max(cloud, textureLoad(distance, at, 0).r);
        let d = textureLoad(scene, min(at * COARSE + COARSE / 2, last_scene), 0);
        far = min(far, d);
        near = max(near, d);
    }
    let nearest = view.clip_from_view[3][2] / max(near, 1e-9);
    if (near > 1.2 * far && !(lo.a >= FULL && nearest > BEHIND * cloud)) {
        discard;
    }
    var out: Out;
    out.colour = textureSampleLevel(colour, smooth_sampler, 0.5 * p.xy / vec2<f32>(size), 0.0);
    out.distance = textureLoad(distance, q, 0).r;
    out.mark = select(TAKEN, 1.0, out.colour.a >= FULL);
    return out;
}
