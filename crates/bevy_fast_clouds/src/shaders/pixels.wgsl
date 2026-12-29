// Clouds for a picture an application then draws in big square pixels (render.rs
// `CloudShading::blocks`), shared by the composites. So soft are a cloud's edges and shades that
// one block hardly differs from the next: the edges are made hard, the shades a few flat ones,
// the detail as small as the blocks stronger so that wide clouds are not left without any.
#define_import_path bevy_fast_clouds::pixels

// How far round a point its detail is told from, in blocks, and how much stronger it gets.
const DETAIL_REACH: f32 = 3.5;
const DETAIL: f32 = 0.8;
// Points looked at round it (`round_about`).
const AROUND: u32 = 8u;

fn round_about(i: u32) -> vec2<f32> {
    let a = f32(i) * 6.2831853 / f32(AROUND);
    return vec2<f32>(cos(a), sin(a));
}

// The flat shade of a cloud's colour `rgb`: `near` is the clouds' round it (premultiplied, any
// sum of coverages), `lit` the sunlit side's, `shades` how many there are from black to it. The
// brightness is stepped as the screen shows it (gamma), the hue kept.
fn flat_shade(rgb: vec3<f32>, near: vec4<f32>, lit: vec3<f32>, shades: f32) -> vec3<f32> {
    let luma = vec3<f32>(0.2126, 0.7152, 0.0722);
    let own = max(dot(rgb, luma), 1e-6);
    let mean = select(own, dot(near.rgb, luma) / near.a, near.a > 1e-3);
    let sharp = clamp(own + DETAIL * (own - mean), 0.5 * own, 1.6 * own);
    let shade = pow(sharp / max(dot(lit, luma), 1e-5), 1.0 / 2.2);
    let flat_one = max(round(shade * shades), 1.0) / shades;
    let c = rgb * (pow(flat_one, 2.2) * max(dot(lit, luma), 1e-5) / own);
    // As a whole, or a coloured one would turn white channel by channel.
    return c / max(max(c.r, max(c.g, c.b)), 1.0);
}
