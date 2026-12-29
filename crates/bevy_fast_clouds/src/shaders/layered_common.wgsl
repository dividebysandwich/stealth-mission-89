// Shared by the layered clouds' passes (layered/mod.rs `LayeredGlobals`, render.rs).
#define_import_path bevy_fast_clouds::layered

struct LayeredGlobals {
    // Direction to the sun, haze distance.
    sun: vec4<f32>,
    // w: the side of the blocks the picture is drawn in (render.rs `CloudShading::blocks`).
    flash: vec4<f32>,
    // Line light: one end and intensity, the other end and reach, colour.
    line_a: vec4<f32>,
    line_b: vec4<f32>,
    line_color: vec4<f32>,
    // Fog over the clouds (inside a cloud): colour, amount.
    fog: vec4<f32>,
    // Shade ramp: 0 sunlit (and the haze colour) .. 15 darkest.
    ramp: array<vec4<f32>, 16>,
    // Deck: base and top (render y), threshold, present.
    deck: vec4<f32>,
    // Deck: mean coverage, darkening, field seed, field unit (metres).
    deck_field: vec4<f32>,
    deck_cells: vec4<f32>,
    deck_weights: vec4<f32>,
    // Convective clouds: lowest base and highest top (render y), present, storm darkening.
    band: vec4<f32>,
    // Maps: centre x and z (render), half span (m), cumulus darkening.
    map: vec4<f32>,
    // Noise offset (render position + this, modulo NOISE_PERIOD).
    noise: vec4<f32>,
    // Frame counter, resolution scale, primary steps, render y of the world's zero.
    params: vec4<f32>,
    // Cumulus coverage 0..1, downwind direction (render x, z).
    layer: vec4<f32>,
    // The cumulus layer: base and top (render y), present.
    cumulus: vec4<f32>,
    // The sunlit side's colour (the ramp's entry 0 in the sun's colour), its warmth 0..1.
    sun_color: vec4<f32>,
    // Night vision goggles' circle (render.rs `CloudShading::goggles`; `goggles`).
    goggles: vec4<f32>,
}

// Per view: the previous frame's projection, the floating origin's move since (xyz) and
// whether there is a history (w).
struct LayeredView {
    prev_clip_from_world: mat4x4<f32>,
    shift: vec4<f32>,
}

// No cloud (the largest half float).
const NO_CLOUD: f32 = 65504.0;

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
