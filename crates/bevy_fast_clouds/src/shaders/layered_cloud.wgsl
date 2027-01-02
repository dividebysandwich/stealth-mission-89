// The layered clouds' march (layered/mod.rs): one fullscreen pass per view at a reduced
// resolution (RES_SCALE view pixels per marched pixel along each axis) through the deck (the
// cumulus and the storms are drawn one by one, hull_cloud.wgsl). MULTISAMPLED / WEBGL2 read the
// scene depth as the hull march does (hull_cloud.wgsl).
//
// Out: premultiplied colour and coverage, and depths (view z, view units): where the clouds
// start (x), the coverage-weighted mean (y, reprojection), where they turn opaque (z) and the scene
// they were marched up to (w).

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::View
#import bevy_fast_clouds::layered::{LayeredGlobals, NO_CLOUD}

#ifdef MULTISAMPLED
@group(0) @binding(0) var depth_texture: texture_depth_multisampled_2d;
#else ifdef WEBGL2
@group(0) @binding(0) var depth_texture: texture_2d<f32>;
#else
@group(0) @binding(0) var depth_texture: texture_depth_2d;
#endif
@group(0) @binding(1) var<uniform> view: View;
@group(0) @binding(2) var<uniform> globals: LayeredGlobals;
@group(0) @binding(3) var deck_map: texture_2d<f32>;
@group(0) @binding(4) var map_sampler: sampler;
@group(0) @binding(5) var shape_noise: texture_3d<f32>;
@group(0) @binding(6) var detail_noise: texture_3d<f32>;
@group(0) @binding(7) var noise_sampler: sampler;
@group(0) @binding(8) var depth_sampler: sampler;

const RES_SCALE: i32 = #{RES_SCALE};
const MAX_STEPS: i32 = #{MARCH_STEPS};
const PI: f32 = 3.141592653589793;

// Extinction per metre at density 1.
const SIGMA: f32 = 0.045;
// Shortest primary step (m): thin stretches take fewer steps.
const MIN_STEP: f32 = 30.0;
// The deck is marched this far (m) before its far part is drawn as one slab.
const DECK_RANGE: f32 = 40000.0;
// An overcast deck's far part lets through 1/e of the light over this (m).
const FAR_FADE: f32 = 1500.0;
// Scene depth beyond this (m) is the sky's background, not geometry.
const SKY_DEPTH: f32 = 400000.0;
// Noise tiles (m). Each must divide NOISE_PERIOD: positions wrap there, and a tile that
// doesn't fit leaves a straight seam through the clouds.
const NOISE_PERIOD: f32 = 24000.0;
const DECK_TILE: f32 = 8000.0;
const DETAIL_TILE: f32 = 800.0;

// The clouds' contrast (the same names in hull_cloud.wgsl).
// Brightness of direct sunlight on a lit edge.
const SUNLIT: f32 = 1.5;
// Light diffused through the cloud between, and how fast it falls with optical depth.
const DIFFUSED: f32 = 0.45;
const DIFFUSED_FALL: f32 = 0.10;
// How fast the shadow deepens with optical depth, and the sky's light left deep in it.
const SHADE_FALL: f32 = 0.05;
const SHADE_FLOOR: f32 = 0.55;
// The shaded sides take the sky's blue.
const SKY_TINT: vec3<f32> = vec3<f32>(0.68, 0.92, 1.3);

fn sat(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

fn remap(v: f32, lo: f32, hi: f32) -> f32 {
    return (v - lo) / max(hi - lo, 1e-4);
}

fn depth(p: vec2<i32>) -> f32 {
#ifdef WEBGL2
    let size = vec2<f32>(textureDimensions(depth_texture));
    return textureSampleLevel(depth_texture, depth_sampler, (vec2<f32>(p) + 0.5) / size, 0.0).x;
#else
    return textureLoad(depth_texture, p, 0);
#endif
}

// The farthest scene depth of a marched pixel's block (the composite keeps the clouds off
// nearer geometry, by where they start).
fn scene_depth_at(pixel: vec2<i32>) -> f32 {
    let base = vec2<i32>(view.viewport.xy);
    if (RES_SCALE == 1) {
        return depth(base + pixel);
    }
    let last = vec2<i32>(textureDimensions(depth_texture)) - 1;
    let p = base + pixel * RES_SCALE;
    let q = min(p + (RES_SCALE - 1), last);
    return min(
        min(depth(min(p, last)), depth(vec2(q.x, p.y))),
        min(depth(vec2(p.x, q.y)), depth(q)),
    );
}

fn ramp(k: f32) -> vec3<f32> {
    let f = clamp(k, 0.0, 15.0);
    let i = u32(floor(f));
    return mix(globals.ramp[i].rgb, globals.ramp[min(i + 1u, 15u)].rgb, fract(f));
}

// Interleaved gradient noise, moving each frame: the march's start offset.
fn ign(p: vec2<f32>) -> f32 {
    let q = p + 5.588238 * f32(u32(globals.params.x) % 64u);
    return fract(52.9829189 * fract(dot(q, vec2<f32>(0.06711056, 0.00583715))));
}

// Henyey-Greenstein, 1 for isotropic scattering.
fn hg(c: f32, g: f32) -> f32 {
    let g2 = g * g;
    return (1.0 - g2) / max(pow(1.0 + g2 - 2.0 * g * c, 1.5), 1e-3);
}

fn phase(c: f32, k: f32) -> f32 {
    return mix(hg(c, 0.8 * k), hg(c, -0.3 * k), 0.5);
}

// What distant clouds haze into: the sunlit cloud colour, at sunset warmer towards the sun
// (as the sky is there).
fn haze_color(cos_t: f32) -> vec3<f32> {
    let towards = sat(cos_t);
    let w = globals.sun_color.w * (0.5 + 0.5 * towards);
    return mix(globals.ramp[0].rgb, globals.sun_color.rgb * (0.8 + 0.6 * towards * towards), w);
}

// Noise position of a render position.
fn noise_pos(p: vec3<f32>) -> vec3<f32> {
    let x = p.x + globals.noise.x;
    let z = p.z + globals.noise.y;
    return vec3<f32>(x - NOISE_PERIOD * floor(x / NOISE_PERIOD), p.y, z - NOISE_PERIOD * floor(z / NOISE_PERIOD));
}

fn map_uv(p: vec3<f32>) -> vec2<f32> {
    let rel = (p.xz - globals.map.xy) / (2.0 * globals.map.z);
    return vec2<f32>(0.5 + rel.x, 0.5 - rel.y);
}

fn shape_at(np: vec3<f32>, tile: f32) -> vec4<f32> {
    return textureSampleLevel(shape_noise, noise_sampler, np / tile, 0.0);
}

fn detail_at(np: vec3<f32>) -> f32 {
    let d = textureSampleLevel(detail_noise, noise_sampler, np / DETAIL_TILE, 0.0);
    return d.r * 0.625 + d.g * 0.25 + d.b * 0.125;
}

fn shape_fbm(s: vec4<f32>) -> f32 {
    return s.g * 0.625 + s.b * 0.25 + s.a * 0.125;
}

// A sample of the clouds: density, height in its cloud 0..1, darkening, and how deep in its
// cloud's body it is 0..1 (the core: a little shaded in thick cloud).
struct Sample {
    density: f32,
    height: f32,
    darken: f32,
    core: f32,
}

// The deck's coverage 0..1 at a render position (its field over the threshold, soft edged).
fn deck_cover(p: vec3<f32>) -> f32 {
    return deck_cover_edge(p).x;
}

// The deck's own coverage 0..1 (x), and how far p is past its map, where only the average is
// known (y).
fn deck_local(p: vec3<f32>) -> vec2<f32> {
    let uv = map_uv(p);
    let thr = globals.deck.z;
    let field = textureSampleLevel(deck_map, map_sampler, uv, 0.0).r;
    // A wide transition: the deck thins out over a few hundred metres either side of its edge.
    // Its density follows the cube of this (even thin cloud is opaque seen edge on), so the
    // visible edge stays near the threshold and frays out past it. Narrower far away, where the
    // thinnest cloud in the gaps would be a sprinkling of dots.
    let wide = mix(0.3, 0.1, smoothstep(9000.0, 24000.0, distance(p.xz, view.world_position.xz)));
    let off = max(abs(uv.x - 0.5), abs(uv.y - 0.5));
    return vec2<f32>(smoothstep(thr - wide, thr + wide, field), smoothstep(0.42, 0.5, off));
}

// The deck's coverage (x) and how much of its density is left at its edges (y).
fn deck_cover_edge(p: vec3<f32>) -> vec2<f32> {
    let own = deck_local(p);
    let mean = globals.deck_field.x;
    return vec2<f32>(mix(own.x, mean, own.y), mix(own.x * own.x * own.x, smoothstep(0.0, 0.85, mean), own.y));
}

fn density(p: vec3<f32>, detail: bool) -> Sample {
    let np = noise_pos(p);
    var s = Sample(0.0, 0.0, globals.deck_field.y, 0.0);
    let h = (p.y - globals.deck.x) / max(globals.deck.y - globals.deck.x, 1.0);
    if (h < 0.0 || h > 1.0) { return s; }
    let own = deck_local(p);
    let cover = own.x;
    if (cover <= 0.001 && own.y <= 0.0) { return s; }
    let n = shape_at(np, DECK_TILE);
    let fbm = shape_fbm(n);
    // A lumpy base and a top heaped where the noise is, thinning at the edges of the field.
    let bottom = 0.18 * (1.0 - n.b);
    let top = 0.55 + 0.45 * n.g;
    let profile = smoothstep(bottom, bottom + 0.12, h) * (1.0 - smoothstep(top - 0.3, top, h));
    let shape = sat(remap(n.r * 0.6 + fbm * 0.4, 0.1, 0.8)) * profile;
    var d = sat(remap(shape, 1.0 - cover, 1.0)) * cover;
    if (detail && d > 0.0) {
        // The edges fray more than the body.
        let e = detail_at(np);
        let fray = mix(1.0, 0.3, smoothstep(0.4, 0.95, cover));
        d = sat(remap(d, mix(e, 1.0 - e, sat(h * 3.0)) * fray, 1.0));
    }
    // Thin towards the edges: soft outlines rather than hard ones. Past the map an even haze as
    // thick as the average (the slab that goes on from there): the noise repeats, and its peaks
    // alone would show as rows of dots.
    let mean = globals.deck_field.x;
    let even = mix(mean / (FAR_FADE * SIGMA), 1.2, smoothstep(0.7, 1.0, mean));
    s.density = mix(d * 1.2 * cover * cover * cover, even, own.y);
    s.height = h;
    s.core = cover * smoothstep(0.1, 0.6, h) * (1.0 - smoothstep(0.7, 1.0, h));
    return s;
}

// Optical depth towards the sun: a short march (exponential steps) and the deck's shade from
// above.
const LIGHT_STEPS: array<f32, 6> = array<f32, 6>(20.0, 40.0, 80.0, 160.0, 320.0, 640.0);

fn light_depth(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    var od = 0.0;
    var t = 0.0;
    for (var i = 0; i < 6; i++) {
        let len = LIGHT_STEPS[i];
        let q = p + sun * (t + 0.5 * len);
        od += density(q, false).density * len;
        t += len;
    }
    // Two far samples: a dense deck shades its core. Moderate weights, so where they leave the
    // cloud the shade doesn't jump.
    od += density(p + sun * (t + 300.0), false).density * 500.0;
    od += density(p + sun * (t + 1800.0), false).density * 700.0;
    return od * SIGMA;
}

// Light of the line light (a lightning channel) at p.
fn line_glow(p: vec3<f32>) -> f32 {
    let i = globals.line_a.w;
    if (i <= 0.0) { return 0.0; }
    let a = globals.line_a.xyz;
    let ab = globals.line_b.xyz - a;
    let t = sat(dot(p - a, ab) / max(dot(ab, ab), 1e-3));
    let d = length(a + ab * t - p);
    let reach = globals.line_b.w;
    let core = d / (reach * 0.06);
    let halo = d / (reach * 0.25);
    let fade = 1.0 - smoothstep(0.5 * reach, 1.5 * reach, d);
    return i * fade * (1.6 / (1.0 + core * core) + 2.0 / (1.0 + halo * halo));
}

struct March {
    light: vec3<f32>,
    transmittance: f32,
    // Coverage-weighted distance and the weights' sum.
    t_sum: f32,
    w_sum: f32,
    t_first: f32,
    t_opaque: f32,
    // How far the march got (the deck past it is drawn as a slab).
    reached: f32,
}

fn slab(y: f32, dy: f32, lo: f32, hi: f32) -> vec2<f32> {
    if (abs(dy) < 1e-5) {
        return select(vec2<f32>(1e20, -1e20), vec2<f32>(0.0, 1e20), y >= lo && y <= hi);
    }
    let a = (lo - y) / dy;
    let b = (hi - y) / dy;
    return vec2<f32>(max(min(a, b), 0.0), max(a, b));
}

// Whether there may be cloud at p (no noise read): within the deck where its field covers.
fn occupied(p: vec3<f32>) -> bool {
    return p.y >= globals.deck.x && p.y <= globals.deck.y && deck_cover(p) > 0.001;
}

// Ambient occlusion: coarse cloud above p (the sky's light comes from there), so valleys between
// billows and folds in thick cloud shade, seen from above too.
fn occlusion(p: vec3<f32>) -> f32 {
    var od = density(p + vec3<f32>(60.0, 130.0, 40.0), false).density * 250.0;
    od += density(p + vec3<f32>(-120.0, 420.0, -90.0), false).density * 350.0;
    return od * SIGMA;
}

// Clear air above the clouds (m of haze distance).
const CLEAR_HAZE: f32 = 80000.0;

// How far a point at distance t (m) has hazed out, 0..1: the weather's visibility on the part of
// the way under and among the cloud bases, clear air above (tall clouds stand out of the haze).
fn haze_amount(cam: vec3<f32>, p: vec3<f32>, t: f32) -> f32 {
    let haze = globals.sun.w;
    if (haze <= 0.0) { return 0.0; }
    let lo = min(cam.y, p.y);
    let hi = max(cam.y, p.y);
    let low = sat((globals.layer.x - lo) / max(hi - lo, 1.0));
    return sat(t / 1.5 * mix(1.0 / max(haze, CLEAR_HAZE), 1.0 / haze, low));
}

// Primary step length at distance t (m): fine near the eye, longer far out.
fn step_at(t: f32) -> f32 {
    return clamp(MIN_STEP + 0.012 * t, MIN_STEP, 500.0);
}

fn march(m: ptr<function, March>, cam: vec3<f32>, rd: vec3<f32>, t0: f32, t1: f32, jitter: f32) {
    if (t1 <= t0) { return; }
    let sun = globals.sun.xyz;
    let cos_t = dot(rd, sun);
    let haze_col = haze_color(cos_t);
    var t = t0 + jitter * step_at(t0);
    var taken = 0;
    var skipped = false;
    var backed = false;
    var tau = 0.0;
    var ao = 1.0;
    // Long stretches (looking down across the whole band from high up) take longer steps, so
    // the budget lasts to the far end.
    let least = (t1 - t0) / f32(3 * MAX_STEPS);
    for (var i = 0; i < 8 * MAX_STEPS; i++) {
        if (t >= t1 || (*m).transmittance < 0.01 || taken >= 2 * MAX_STEPS) { break; }
        let ds = max(step_at(t), least * smoothstep(4000.0, 12000.0, t));
        let p = cam + rd * t;
        // Empty space: long strides until something may be there.
        if (!occupied(p)) {
            t += 3.0 * ds;
            skipped = true;
            continue;
        }
        // Coming out of a stride: back up to where the cloud may begin (once).
        if (skipped && !backed) {
            t = max(t - 2.0 * ds, t0);
            skipped = false;
            backed = true;
            continue;
        }
        skipped = false;
        backed = false;
        let s = density(p, true);
        if (s.density <= 0.0) {
            t += ds;
            continue;
        }
        // The budget counts the samples with cloud (their light march is the cost); empty
        // ones inside the layers' reach only cost the density.
        taken += 1;
        let sigma = s.density * SIGMA;
        let step_t = exp(-sigma * ds);
        // Sunlight: three multiple scattering octaves of a two-lobe phase, Beer's law along
        // the light march, a powder term darkening the sunward edges seen from the sun's side,
        // and light diffused through the cloud above (thinner parts glow).
        // The two light reads are the cost: every other sample uses its neighbour's.
        if ((taken & 1) == 1) {
            tau = light_depth(p, sun);
            ao = exp(-0.12 * occlusion(p));
        }
        var scatter = 0.0;
        var a = 1.0;
        var b = 1.0;
        var c = 1.0;
        for (var o = 0; o < 3; o++) {
            scatter += a * exp(-tau * b) * phase(cos_t, c);
            a *= 0.5;
            b *= 0.4;
            c *= 0.5;
        }
        let powder = mix(1.0, 1.0 - exp(-s.density * 6.0), 0.6 * sat(0.5 - 0.5 * cos_t));
        // Light diffused through the cloud between: gone deep in dense cloud.
        let energy = SUNLIT * scatter * powder + DIFFUSED * exp(-DIFFUSED_FALL * tau);
        // Soft saturation: sunlit tops keep their gradients (powder edges, billows' shade)
        // instead of all clipping to the brightest colour.
        let sunlit = 1.0 - exp(-energy);
        // How deep in shadow the sample is, 0 at the lit edge.
        let deep = 1.0 - exp(-SHADE_FALL * tau);
        // Ambient: the sky above, the ground below.
        // At sunset the sky's light is warm too, and so is the light off the sea and land
        // under a cloud: the shaded sides and the bases take on the sun's colour.
        let sky_light = mix(ramp(4.0) * SKY_TINT, globals.sun_color.rgb * 0.5, 0.6 * globals.sun_color.w);
        let ground_light = mix(ramp(14.0) * SKY_TINT, globals.sun_color.rgb * 0.3, 0.6 * globals.sun_color.w);
        var ambient = mix(ground_light, sky_light, sat(s.height * 1.4) * mix(0.25, 1.0, ao));
        ambient *= mix(1.0, SHADE_FLOOR, deep);
        // Dark clouds (storms) only darken where they are in shadow: their lit edges stay as
        // bright as any cloud's.
        ambient *= 1.0 - s.darken * deep * (0.5 + 0.5 * s.core);
        let through = globals.sun_color.rgb
            * mix(vec3<f32>(1.0), SKY_TINT, deep * (1.0 - globals.sun_color.w));
        var light = mix(ambient, through, sunlit)
            + globals.sun_color.rgb * min(max(energy - 1.8, 0.0), 1.0) * mix(0.2, 0.6, globals.sun_color.w);
        // A warm (sunset) colour past 1 would clip channel by channel into white: scale it as a
        // whole.
        if (globals.sun_color.w > 0.0) {
            light /= max(max(light.r, max(light.g, light.b)), 1.0);
        }
        light += globals.flash.rgb + globals.line_color.rgb * line_glow(p);
        // Haze: towards the sunlit cloud colour with distance.
        light = mix(light, haze_col, haze_amount(cam, p, t));
        let w = (*m).transmittance * (1.0 - step_t);
        (*m).light += light * w;
        (*m).t_sum += t * w;
        (*m).w_sum += w;
        if ((*m).t_first >= 1e19) {
            (*m).t_first = max(t - ds, 0.0);
        }
        (*m).transmittance *= step_t;
        if ((*m).transmittance < 0.5 && (*m).t_opaque >= 1e19) {
            (*m).t_opaque = t;
        }
        t += ds;
    }
    (*m).reached = max((*m).reached, min(t, t1));
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) depths: vec4<f32>,
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> FragOut {
    let pixel = vec2<i32>(in.position.xy);
    // The ray through the middle of the block of view pixels.
    let full = (vec2<f32>(pixel) + 0.5) * f32(RES_SCALE);
    let ndc = vec2<f32>(full.x / view.viewport.z * 2.0 - 1.0, 1.0 - full.y / view.viewport.w * 2.0);
    // The ray in view space, then turned into the world: the near plane's point minus the
    // camera would lose the direction to rounding with the camera far from the render origin.
    let v = view.view_from_clip * vec4<f32>(ndc, 1.0, 1.0);
    let rd = normalize((view.world_from_view * vec4<f32>(v.xyz / v.w, 0.0)).xyz);
    let cam = view.world_position;
    let scale = length(view.world_from_view[2].xyz);
    let forward = -view.world_from_view[2].xyz / scale;
    let to_z = dot(rd, forward) / scale;

    let scene_depth = scene_depth_at(pixel);
    let near = view.clip_from_view[3][2];
    var t_scene = select(1e9, near / scene_depth * scale / max(dot(rd, forward), 1e-4), scene_depth > 0.0);
    // The sky's background sphere (hundreds of km away) is not in front of the clouds: past
    // SKY_DEPTH the scene is open sky (else the deck stops short of the horizon).
    if (t_scene > SKY_DEPTH) {
        t_scene = 1e9;
    }

    var m = March(vec3<f32>(0.0), 1.0, 0.0, 0.0, 1e20, 1e20, 0.0);
    let jitter = ign(in.position.xy);
    // Marched for DECK_RANGE from where the ray enters it (from high above, that is far away).
    let deck_span = slab(cam.y, rd.y, globals.deck.x, globals.deck.y);
    let t_end = min(min(deck_span.y, deck_span.x + DECK_RANGE), t_scene);
    march(&m, cam, rd, deck_span.x, t_end, jitter);

    // The deck past the march: one slab at its average coverage, lit as a flat sheet.
    if (m.transmittance > 0.01) {
        // From where the march stopped (its range, or its step budget) to the deck's far side.
        let f0 = max(deck_span.x, min(t_end, m.reached));
        // To the horizon: a ray just off level meets the deck very far away.
        let f1 = min(deck_span.y, t_scene);
        if (f1 > f0) {
            let cover = globals.deck_field.x;
            let alpha = 1.0 - exp(-(f1 - f0) * cover / FAR_FADE);
            let from_above = cam.y > globals.deck.y;
            let sun_up = max(globals.sun.y, 0.0);
            // As the marched deck looks there: hazed alike, so the two meet without a seam.
            var c = select(ramp(8.0), mix(ramp(3.0), globals.sun_color.rgb, 0.5 * sun_up), from_above)
                * (1.0 - globals.deck_field.y);
            c = mix(c, haze_color(dot(rd, globals.sun.xyz)), haze_amount(cam, cam + rd * f0, f0));
            let w = m.transmittance * alpha;
            m.light += c * w;
            m.t_sum += f0 * w;
            m.w_sum += w;
            if (m.t_first >= 1e19) {
                m.t_first = f0;
            }
            m.transmittance *= 1.0 - alpha;
            if (m.transmittance < 0.5 && m.t_opaque >= 1e19) {
                m.t_opaque = f0;
            }
        }
    }

    var out: FragOut;
    // Nearly opaque is opaque: the last few percent would let bright things behind (the sea's
    // glitter) show through thick cloud.
    var alpha = 1.0 - m.transmittance;
    var rgb = m.light;
    if (m.transmittance < 0.03) {
        rgb /= max(alpha, 1e-3);
        alpha = 1.0;
    }
    rgb = mix(rgb, globals.fog.rgb * alpha, globals.fog.a);
    out.color = vec4<f32>(rgb, alpha);
    // Where nothing was drawn, reprojection takes the start of the layers (or the sky).
    var t_mean = select(min(deck_span.x, 1e5), m.t_sum / max(m.w_sum, 1e-6), m.w_sum > 1e-4);
    t_mean = min(t_mean, 1e5);
    out.depths = vec4<f32>(
        select(min(m.t_first * to_z, NO_CLOUD), NO_CLOUD, m.t_first >= 1e19),
        min(t_mean * to_z, NO_CLOUD),
        select(min(m.t_opaque * to_z, NO_CLOUD), NO_CLOUD, m.t_opaque >= 1e19),
        select(NO_CLOUD, min(near / scene_depth, NO_CLOUD), scene_depth > 0.0),
    );
    return out;
}
