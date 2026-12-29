// Pixelize (pixelize.rs): the picture in square blocks of whole screen pixels, each block
// showing the pixel at its centre, like the 320x200 picture of an MS-DOS game blown up with
// nearest neighbour filtering.
//
// The parts of the cockpit view the player excludes (the HUD, the cockpit, the MFDs and
// gauges) stay sharp: their surfaces draw an alpha below 1 into the picture (cockpit.wgsl
// `sharp`, hud_glass.rs; every other surface leaves it at 1, the water's set back to 1 by its
// reflections' pass before this one, water_ssr.rs), and this pass leaves such pixels as they
// are; so do, always, the signs over the units and the other pilots' aircraft (signs.rs), there to
// be read. A block's pixels take the colour of its centre, or, with the centre kept, of the pixel
// nearest to it that is not.
//
// The clouds and the sky, excluded, draw an alpha a little under 1 (palette.wgsl `sky_alpha`, the
// clouds' `CloudShading::alpha`): they are left as they are, but for what stands in front of
// them, whose blocks reach over them.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Pixelize {
    // x: the side of a block, in screen pixels; y: 1 with the scanlines (palette.wgsl `retro`
    // leaves them to this pass, else the blocks would pick up only their dark or bright lines);
    // z: 1 to leave the clouds and the sky as they are.
    params: vec4<f32>,
};

const SCANLINE: f32 = 0.6;
// A pixel with an alpha below this is left as it is.
const KEPT: f32 = 0.95;
// From KEPT to this it is the clouds' or the sky's (248 / 255, pixelize.rs `SKY_ALPHA`; a
// little more under thin smoke), above it anything else's.
const SKY: f32 = 0.986;

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> settings: Pixelize;

fn is_sky(c: vec4<f32>) -> bool {
    return c.a >= KEPT && c.a < SKY;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(screen_texture));
    let last = size - 1.0;
    let block = max(settings.params.x, 1.0);
    let own = textureLoad(screen_texture, vec2<i32>(clamp(floor(in.position.xy), vec2<f32>(0.0), last)), 0);
    var c = own;
    if (own.a >= KEPT) {
        let origin = floor(in.position.xy / block) * block;
        let centre = origin + 0.5 * block;
        c = textureLoad(screen_texture, vec2<i32>(clamp(floor(centre), vec2<f32>(0.0), last)), 0);
        if (c.a < KEPT) {
            // The centre is a kept pixel: this block's pixel nearest to it that is not.
            c = own;
            var nearest = 1.0e9;
            let n = i32(block);
            for (var j = 0; j < n; j++) {
                for (var i = 0; i < n; i++) {
                    let p = origin + vec2<f32>(f32(i), f32(j)) + 0.5;
                    let t = textureLoad(screen_texture, vec2<i32>(clamp(floor(p), vec2<f32>(0.0), last)), 0);
                    let d = distance(p, centre);
                    if (t.a >= KEPT && d < nearest) {
                        nearest = d;
                        c = t;
                    }
                }
            }
        }
        if (settings.params.z > 0.0 && is_sky(c) && is_sky(own)) {
            c = own;
        }
    }
    if (settings.params.y > 0.0) {
        let period = max(floor(size.y / 300.0), 2.0);
        c = vec4<f32>(c.rgb * select(1.0, SCANLINE, fract(in.position.y / period) >= 0.5), c.a);
    }
    // Opaque again: nothing after this pass reads the alpha.
    return vec4<f32>(c.rgb, 1.0);
}
