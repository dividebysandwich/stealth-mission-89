// Edges of the scene in the clouds' composites. The clouds are marched at a reduced resolution and
// for one surface per pixel: along an edge, the next texels may have been marched up to another
// surface (none of the sky's clouds before a cockpit's frame), and a multisampled pixel shows two.
// There the composites take the texels of their own surface only, and cover the samples they
// belong to.
#define_import_path bevy_fast_clouds::scene_edge

// Depths further apart than this are two surfaces.
const APART: f32 = 1.25;

// Whether two depths (view z, or both reversed) are of one surface.
fn one_surface(a: f32, b: f32) -> bool {
    return max(a, b) <= APART * min(a, b);
}

// The least and the most coverage in the 3x3 texels round the point `p` (in texels): only where it
// differs can an edge show, elsewhere the scene's depth needn't be read.
fn coverage_around(clouds: texture_2d<f32>, clouds_sampler: sampler, p: vec2<f32>) -> vec2<f32> {
    let size = vec2<f32>(textureDimensions(clouds));
    var around = vec2<f32>(1.0, 0.0);
#ifdef WEBGL2
    // (No gathers there.)
    for (var i = 0; i < 9; i++) {
        let t = vec2<i32>(p) + vec2<i32>(i % 3, i / 3) - 1;
        let a = textureLoad(clouds, clamp(t, vec2<i32>(0), vec2<i32>(size) - 1), 0).a;
        around = vec2<f32>(min(around.x, a), max(around.y, a));
    }
#else
    // 2x2 texels towards each corner.
    for (var i = 0; i < 4; i++) {
        let corner = vec2<f32>(vec2<i32>(i & 1, i >> 1u)) * 1.5 - 0.75;
        let a = textureGather(3, clouds, clouds_sampler, (p + corner) / size);
        around.x = min(around.x, min(min(a.x, a.y), min(a.z, a.w)));
        around.y = max(around.y, max(max(a.x, a.y), max(a.z, a.w)));
    }
#endif
    return around;
}

// How much the texel `t` counts for a picture's point `p` (both in texels): over 3x3 of them.
fn texel_weight(p: vec2<f32>, t: vec2<i32>) -> f32 {
    let w = max(1.5 - abs(p - vec2<f32>(t) - 0.5), vec2<f32>(0.0));
    return w.x * w.y;
}
