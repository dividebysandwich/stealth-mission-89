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
@group(0) @binding(5) var billows_noise: texture_3d<f32>;
@group(0) @binding(6) var noise_sampler: sampler;
@group(0) @binding(7) var depth_sampler: sampler;

const RES_SCALE: i32 = #{RES_SCALE};
const MAX_STEPS: i32 = #{MARCH_STEPS};
const NOISE_SIZE: f32 = #{NOISE_SIZE}.0;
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
// Nothing nearer than this (m) is veiled, the cockpit before all: with the eye in the deck the
// march finds its first metre of cloud only on the pixels its jitter reaches, noise over the
// instruments, and so little cloud would not show.
const CLEAR_NEAR: f32 = 5.0;
// Positions wrap at this (m): the noise's tile (`LayeredGlobals.deck_field` z) divides it, or
// there would be a straight seam through the clouds.
const NOISE_PERIOD: f32 = 24000.0;

// A sheet of one piece (x) and one of flakes, as an altocumulus (y; `flakes`): how wide the edge of
// its field is, in the field's values; from which coverage there is cloud, and from which all of
// it; how solid that is before the billows cut into it; its density.
const EDGE: vec2<f32> = vec2<f32>(0.22, 0.32);
const FROM: vec2<f32> = vec2<f32>(0.2, 0.2);
const FULL: vec2<f32> = vec2<f32>(0.85, 1.0);
const SOLID: vec2<f32> = vec2<f32>(1.0, 0.78);
const DENSITY: vec2<f32> = vec2<f32>(0.96, 0.48);
// How much the billow in front of a sample shades it.
const BILLOW_SHADE: vec2<f32> = vec2<f32>(2.0, 1.5);
// How much less light the creases between the billows get.
const CREASE: f32 = 0.75;
// How deep the billows cut into the sheet (times `deck_field` w), and how much of them is the
// fine noise at its edge and deep in it (hull_cloud.wgsl has the same).
const BILLOW_CUT: f32 = 0.8;
const FINE_EDGE: f32 = 0.6;
const FINE_CORE: f32 = 0.4;
// The fine noise folded into still finer billows: how much of it, and from which mip of the noise on
// there is none.
const FOLD_CUT: f32 = 0.18;
const FOLD_FAR: f32 = 1.2;
// Here and there the edge frays into wisps: how deep these cut, how soft what is left thins out,
// how contrasted they are and about which value.
const FRAY_CUT: f32 = 1.1;
const FRAY_SOFT: f32 = 0.3;
const FRAY_SHARP: f32 = 2.8;
const FRAY_MID: f32 = 0.7;
// The frayed patches: waves per tile of the noise (radians).
const FRAY_WAVES: f32 = 2.6;
// The noise's mip: a little sharper than the pixels.
const SHARPEN: f32 = 0.5;
// The noise is read from slices that rise and fall by this much (m) in long waves, or its tiles
// would line up in straight rows out to the horizon. (Bent sideways it would stretch into streaks.)
const LIFT: f32 = 600.0;
// A sheet in heaps (`map.w`): the broad billows, this many metres to their tile across
// (NOISE_PERIOD holds a whole number of them) and up (less: or a crease would stand as a groove
// down the sheet's sides), from this slice of the noise at the base; up to which value of
// the noise it is a crease between two heaps; how much lower its top lies there, how much of the
// coverage it takes at the sheet's edges, how much less light gets into it, and how much less
// the sides of the heaps get (their crowns all of it: a sheet seen from above would be white).
const CELL_TILE: f32 = 1600.0;
const CELL_RISE: f32 = 900.0;
const CELL_SLICE: f32 = 0.37;
const CELL_FULL: f32 = 0.55;
const CELL_SINK: f32 = 0.55;
const CELL_CUT: f32 = 0.35;
const CELL_SHADE: f32 = 1.0;
const CELL_DIM: f32 = 0.6;

// The clouds' contrast (the same names in hull_cloud.wgsl).
// Brightness of direct sunlight on a lit edge.
const SUNLIT: f32 = 1.25;
// Light diffused through the cloud between, and how fast it falls with optical depth.
const DIFFUSED: f32 = 0.45;
const DIFFUSED_FALL: f32 = 0.10;
// How fast the shadow deepens with optical depth, and the sky's light left deep in it.
const SHADE_FALL: f32 = 0.05;
const SHADE_FLOOR: f32 = 0.55;
// The shaded sides take the sky's blue, the sunlit ones are warm (hull_cloud.wgsl; classic mode
// keeps its own).
#ifdef DITHER
const SKY_TINT: vec3<f32> = vec3<f32>(0.68, 0.92, 1.3);
const SUN_TINT: vec3<f32> = vec3<f32>(1.0, 1.0, 1.0);
#else
const SKY_TINT: vec3<f32> = vec3<f32>(0.5, 0.8, 1.35);
const SUN_TINT: vec3<f32> = vec3<f32>(1.02, 0.99, 0.94);
#endif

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
    // (Whole numbers of waves in NOISE_PERIOD: no seam where the position wraps.)
    let k = 2.0 * PI / NOISE_PERIOD;
    let lift = 0.5 * LIFT * (sin(k * (4.0 * x + z)) + sin(k * (3.0 * z - x)));
    return vec3<f32>(x - NOISE_PERIOD * floor(x / NOISE_PERIOD), p.y + lift, z - NOISE_PERIOD * floor(z / NOISE_PERIOD));
}

fn map_uv(p: vec3<f32>) -> vec2<f32> {
    let rel = (p.xz - globals.map.xy) / (2.0 * globals.map.z);
    return vec2<f32>(0.5 + rel.x, 0.5 - rel.y);
}

// A sample of the clouds: density, height in its cloud 0..1, darkening, and how deep in its
// cloud's body it is 0..1 (the core: a little shaded in thick cloud).
struct Sample {
    density: f32,
    height: f32,
    darken: f32,
    core: f32,
    // How deep between the billows, 0..1.
    crease: f32,
}

// One of a constant's pair: the sheet's, or the flakes'.
fn flakes(pair: vec2<f32>) -> f32 {
    return mix(pair.x, pair.y, globals.deck.w);
}

// How far down in a crease between the heaps p is, 0..1.
fn cell_crease(p: vec3<f32>) -> f32 {
    if (globals.map.w <= 0.0) { return 0.0; }
    let np = noise_pos(p);
    let q = vec3<f32>(np.x / CELL_TILE, CELL_SLICE + (np.y - globals.deck.x) / CELL_RISE, np.z / CELL_TILE);
    let heap = textureSampleLevel(billows_noise, noise_sampler, q, 1.0).b;
    return globals.map.w * (1.0 - smoothstep(0.0, CELL_FULL, heap));
}

// The deck's own coverage 0..1 (x; 0.5 on the edge of its field), and how far p is past its map,
// where only the average is known (y).
fn deck_local(p: vec3<f32>) -> vec2<f32> {
    let uv = map_uv(p);
    let thr = globals.deck.z;
    let field = textureSampleLevel(deck_map, map_sampler, uv, 0.0).r;
    let off = max(abs(uv.x - 0.5), abs(uv.y - 0.5));
    return vec2<f32>(sat(0.5 + (field - thr) / flakes(EDGE)), smoothstep(0.42, 0.5, off));
}

// The sheet before the noise cuts into it, 0..1: a lens towards its edges, heaped up inside and
// lower in the creases between its heaps.
fn sheet_body(cover: f32, h: f32, crease: f32) -> f32 {
    let bottom = 0.22 * (1.0 - cover);
    let top = (0.4 + 0.6 * smoothstep(0.2, 0.9, cover)) * (1.0 - CELL_SINK * crease);
    let profile = smoothstep(bottom, bottom + 0.2, h) * (1.0 - smoothstep(top - 0.5, top, h));
    return flakes(SOLID) * smoothstep(flakes(FROM), flakes(FULL), cover) * profile;
}

// What the noise at p takes from the sheet's edge, 0..1: little in the middle of a billow, all
// in the creases between them (x); and where the edge frays into wisps (y).
fn erosion(np: vec3<f32>, body: f32, level: f32) -> vec2<f32> {
    let n = textureSampleLevel(billows_noise, noise_sampler, np / globals.deck_field.z, level);
    var e = 1.0 - mix(n.b, n.a, mix(FINE_EDGE, FINE_CORE, body));
    let fold = abs(abs(n.a * 2.0 - 1.0) * 2.0 - 1.0);
    e = sat(e + FOLD_CUT * sat(1.0 - level / FOLD_FAR) * (fold * fold - 0.35));
    return vec2<f32>(e, sat(0.5 - FRAY_SHARP * (0.5 * (n.g + n.r) - FRAY_MID)));
}

// How much the edge frays at p, 0..1: in patches broader than the billows.
fn frayed(np: vec3<f32>) -> f32 {
    let q = np.xz * (6.2831853 * round(FRAY_WAVES * NOISE_PERIOD / (6.2831853 * globals.deck_field.z)) / NOISE_PERIOD);
    return smoothstep(-0.45, 0.45, sin(q.x + 1.5 * sin(q.y)) * sin(q.y + 1.5 * sin(q.x)));
}

// The sheet's density where it is `body` and the noise takes `e` (`erosion`).
fn eroded(body: f32, e: vec2<f32>, fray: f32) -> f32 {
    let cut = globals.deck_field.w * mix(BILLOW_CUT * e.x, FRAY_CUT * e.y, fray);
    let d = max(sat((body - cut) / max(1.0 - cut, FRAY_SOFT)), smoothstep(0.6, 0.95, body) * fray);
    return mix(sqrt(d), d, fray);
}

// Past the map an even haze as thick as the average (the slab that goes on from there): the noise
// repeats, and its peaks alone would show as rows of dots.
fn even_haze() -> f32 {
    let mean = globals.deck_field.x;
    return mix(mean / (FAR_FADE * SIGMA), 1.2, smoothstep(0.7, 1.0, mean));
}

fn deck_h(y: f32) -> f32 {
    return (y - globals.deck.x) / max(globals.deck.y - globals.deck.x, 1.0);
}

// The clouds at p, where the deck is `own` (`deck_local`), the noise's mip `level`, frayed by `fray`.
fn density(p: vec3<f32>, own: vec2<f32>, level: f32, fray: f32) -> Sample {
    var s = Sample(0.0, 0.0, globals.deck_field.y, 0.0, 0.0);
    let h = deck_h(p.y);
    if (h < 0.0 || h > 1.0) { return s; }
    var body = sheet_body(own.x, h, 0.0);
    var d = 0.0;
    if (body > 0.0) {
        // (The creases only take away: looked for where there is cloud without them.)
        let crease = cell_crease(p);
        if (crease > 0.0) {
            // (Only thin cloud parts there: a crease through the middle would stand as a wall.)
            let cover = sat(own.x - CELL_CUT * crease * (1.0 - smoothstep(0.6, 1.0, own.x)));
            body = sheet_body(cover, h, crease);
        }
        if (body > 0.0) {
            let e = erosion(noise_pos(p), body, level);
            d = eroded(body, e, fray);
            s.crease = max(e.x * (1.0 - fray), CELL_SHADE * crease);
        }
    }
    s.density = mix(flakes(DENSITY) * d, even_haze(), own.y);
    s.height = h;
    s.core = own.x * smoothstep(0.1, 0.6, h) * (1.0 - smoothstep(0.7, 1.0, h));
    return s;
}

// The same as a rule, without the noise: what it leaves of the sheet on average.
fn broad(p: vec3<f32>) -> f32 {
    let h = deck_h(p.y);
    if (h < 0.0 || h > 1.0) { return 0.0; }
    let own = deck_local(p);
    // (Without the creases: the light reads are the cost.)
    let body = sheet_body(own.x, h, 0.0);
    let left = smoothstep(flakes(vec2<f32>(0.1, 0.3)), flakes(vec2<f32>(0.8, 0.9)), body);
    return mix(flakes(vec2<f32>(1.0, 0.75)) * flakes(DENSITY) * left, even_haze(), own.y);
}

// Optical depth towards the sun: the billow in front of the sample, then exponential steps
// through the sheet as a whole (no noise read).
const LIGHT_STEPS: array<f32, 3> = array<f32, 3>(160.0, 360.0, 760.0);

fn light_depth(p: vec3<f32>, sun: vec3<f32>, level: f32, fray: f32) -> f32 {
    let near = 0.05 * globals.deck_field.z;
    let q = p + 0.6 * near * sun;
    var od = density(q, deck_local(q), level + 1.6, fray).density * flakes(BILLOW_SHADE) * near;
    var t = 1.5 * near;
    for (var i = 0; i < 3; i++) {
        let len = LIGHT_STEPS[i];
        od += broad(p + sun * (t + 0.5 * len)) * len;
        t += len;
    }
    // A dense deck shades its core.
    od += broad(p + sun * (t + 1200.0)) * 700.0;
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

// Ambient occlusion: coarse cloud above p (the sky's light comes from there), so valleys between
// billows and folds in thick cloud shade, seen from above too.
fn occlusion(p: vec3<f32>) -> f32 {
    let od = broad(p + vec3<f32>(60.0, 130.0, 40.0)) * 250.0
        + broad(p + vec3<f32>(-120.0, 420.0, -90.0)) * 350.0;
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

fn march(m: ptr<function, March>, cam: vec3<f32>, rd: vec3<f32>, t0: f32, t1: f32, jitter: f32, pixel: f32) {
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
        var own = vec2<f32>(0.0);
        if (p.y >= globals.deck.x && p.y <= globals.deck.y) {
            own = deck_local(p);
        }
        if (own.x <= flakes(FROM) && own.y <= 0.0) {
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
        let level = max(log2(max(pixel * t, 0.2 * ds) * NOISE_SIZE / globals.deck_field.z) - SHARPEN, 0.0);
        let fray = frayed(noise_pos(p));
        let s = density(p, own, level, fray);
        if (s.density <= 0.004) {
            t += ds;
            continue;
        }
        // The budget counts the samples with cloud (their light march is the cost); empty
        // ones inside the layers' reach only cost the density.
        taken += 1;
        let sigma = s.density * SIGMA;
        // (No farther than the march goes: the cockpit a metre ahead, with the eye in the deck,
        // would take a whole step of cloud, and show dots.)
        let step_t = exp(-sigma * min(ds, t1 - t));
        // Sunlight: three multiple scattering octaves of a two-lobe phase, Beer's law along
        // the light march, a powder term darkening the sunward edges seen from the sun's side,
        // and light diffused through the cloud above (thinner parts glow).
        // The light reads are the cost: two samples of three use their neighbour's.
        if (taken % 3 == 1) {
            tau = light_depth(p, sun, level, fray);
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
        let energy = (SUNLIT * scatter * powder + DIFFUSED * exp(-DIFFUSED_FALL * tau))
            * (1.0 - CREASE * s.crease);
        // Soft saturation: sunlit tops keep their gradients (powder edges, billows' shade)
        // instead of all clipping to the brightest colour.
        let dim = CELL_DIM * globals.map.w * (1.0 - s.height * s.height);
        let sunlit = 1.0 - exp(-energy * (1.0 - dim));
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
        var light = mix(ambient, through * SUN_TINT, sunlit)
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
    if (t_scene < CLEAR_NEAR) {
        t_scene = 0.0;
    }

    var m = March(vec3<f32>(0.0), 1.0, 0.0, 0.0, 1e20, 1e20, 0.0);
    let jitter = ign(in.position.xy);
    // Marched for DECK_RANGE from where the ray enters it (from high above, that is far away).
    let deck_span = slab(cam.y, rd.y, globals.deck.x, globals.deck.y);
    let t_end = min(min(deck_span.y, deck_span.x + DECK_RANGE), t_scene);
    march(&m, cam, rd, deck_span.x, t_end, jitter, 2.0 * f32(RES_SCALE) / (view.clip_from_view[1][1] * view.viewport.w));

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
