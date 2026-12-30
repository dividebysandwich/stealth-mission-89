// Marks the pixels the clouds drawn so far (near to far) already fill, in the march's own depth:
// the clouds behind them are not marched there (render.rs `draw_cloud_hulls`).

@group(0) @binding(0) var colour: texture_2d<f32>;

// Full to less than half a step of an 8 bit picture.
const FULL: f32 = 0.999;

@fragment
fn fragment(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {
    if (textureLoad(colour, vec2<i32>(p.xy), 0).a < FULL) {
        discard;
    }
    // The nearest depth (reverse z): every hull fails against it.
    return 1.0;
}
