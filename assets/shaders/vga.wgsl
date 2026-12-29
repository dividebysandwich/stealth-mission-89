// VGA colours (vga.rs): the picture in the 256 colours a VGA card shows at a time, each pixel in
// the nearest of them, no dither between them: soft shading falls into flat steps.
//
// The search is done once per set of colours, not per pixel: the first pass (NEAREST) draws a
// table of the nearest colour to each of the card's 64 x 64 x 64, the second looks the
// picture's pixels up in it.
//
// The HUD, the signs over the units and the other pilots' aircraft keep their own colours: thin,
// half see-through strokes over the whole picture's colours, they fell apart into pixels of several
// of the 256. They are told by the alpha they leave in the picture (hud_glass.rs, signs.rs).

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

// The table's picture: 8 x 8 squares, one per step of blue, of 64 x 64 texels, red across and
// green down.
const STEPS: u32 = 64u;
const ACROSS: u32 = 8u;

#ifdef NEAREST
struct Colours {
    // The 256 colours in Oklab, and as linear RGB.
    lab: array<vec4<f32>, 256>,
    rgb: array<vec4<f32>, 256>,
};

// How much a difference in hue counts against one in lightness: with less, the clouds' cool
// greys fall into warm ones and the HUD's green over a cloud into yellow.
const HUE: f32 = 2.0;

@group(0) @binding(0) var<uniform> colours: Colours;

fn linear(s: vec3<f32>) -> vec3<f32> {
    return select(pow((s + 0.055) / 1.055, vec3<f32>(2.4)), s / 12.92, s <= vec3<f32>(0.04045));
}

// Linear RGB to Oklab (Björn Ottosson's), as Bevy's `Oklaba`.
fn oklab(c: vec3<f32>) -> vec3<f32> {
    let lms = pow(vec3<f32>(
        dot(c, vec3<f32>(0.4122214708, 0.5363325363, 0.0514459929)),
        dot(c, vec3<f32>(0.2119034982, 0.6806995451, 0.1073969566)),
        dot(c, vec3<f32>(0.0883024619, 0.2817188376, 0.6299787005)),
    ), vec3<f32>(1.0 / 3.0));
    return vec3<f32>(
        dot(lms, vec3<f32>(0.2104542553, 0.7936177850, -0.0040720468)),
        dot(lms, vec3<f32>(1.9779984951, -2.4285922050, 0.4505937099)),
        dot(lms, vec3<f32>(0.0259040371, 0.7827717662, -0.8086757660)),
    );
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<u32>(in.position.xy);
    let square = p / STEPS;
    let c = vec3<u32>(p % STEPS, square.x + ACROSS * square.y);
    let lab = oklab(linear(vec3<f32>(c) / f32(STEPS - 1u)));
    var best = 0u;
    var least = 1.0e9;
    for (var i = 0u; i < 256u; i++) {
        let d = (colours.lab[i].xyz - lab) * vec3<f32>(1.0, HUE, HUE);
        let d2 = dot(d, d);
        if (d2 < least) {
            least = d2;
            best = i;
        }
    }
    return colours.rgb[best];
}
#else
// The picture's alpha: under this it is the HUD's (1 - its ink's share of the pixel) or a sign's,
// from this to 0.95 what Pixelize leaves sharp of the cockpit (cockpit.wgsl `SHARP_ALPHA`), over
// that anything else's.
const OWN: f32 = 0.87;
// And under this a sign's, which draws 0 (the HUD never quite, hud_glass.wgsl `ink`).
const SIGN: f32 = 0.006;
#ifdef HUD_BLOCKS
// The cockpit's own (cockpit.wgsl `SHARP_ALPHA`), and pixelize.wgsl's.
const COCKPIT: f32 = 0.9;
const KEPT: f32 = 0.95;
#endif

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var table: texture_2d<f32>;

fn srgb(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3<f32>(0.0031308));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureLoad(picture, vec2<i32>(in.position.xy), 0);
    let s = srgb(clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0)));
    let i = vec3<u32>(round(s * f32(STEPS - 1u)));
    let square = vec2<u32>(i.b % ACROSS, i.b / ACROSS);
    var rgb = textureLoad(table, vec2<i32>(i.rg + STEPS * square), 0).rgb;
    var alpha = c.a;
    if (c.a < OWN) {
        rgb = c.rgb;
    }
#ifdef HUD_BLOCKS
    // Pixelize, which leaves the pixels under its alpha as they are, takes the HUD's, its
    // symbols' faint edges too.
    if (c.a >= SIGN && c.a < KEPT && abs(c.a - COCKPIT) > 1.5 / 255.0) {
        alpha = 1.0;
    }
#endif
#ifdef SCANLINES
    // As palette.wgsl `retro`, which leaves them to this pass: dimmed first, their colours
    // would be looked up too.
    let period = max(floor(f32(textureDimensions(picture).y) / 300.0), 2.0);
    rgb *= select(1.0, 0.6, fract(in.position.y / period) >= 0.5);
#endif
    // The alpha: the parts Pixelize's pass, after this one, leaves sharp.
    return vec4<f32>(rgb, alpha);
}
#endif
