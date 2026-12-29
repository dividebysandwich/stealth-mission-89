// The fire and smoke of explosions (blast.rs): each blast's box, marched through its lobes. A
// lobe is a ball whose surface billows with noise fixed to it: as the lobe turns (the cloud
// rolls up as a vortex ring) its billows turn with it. Its heat makes it white, yellow and
// orange fire, the crust between the billows' cracks dark first; cold it is smoke in the sun.
// A stem of dust under it, a disc and a crown of spray round it on the water.
//
// The Steam Frame's renderer has its own copy: assets/shaders/gl/blast.glsl (change both).
//
// MARCH_STEPS: samples at most. RES_SCALE: view pixels per marched pixel. RELIEF: a density
// towards the sun. FINE: a second, finer noise. MULTISAMPLED / WEBGL2: how the depth is read.

#import bevy_render::view::View

struct Lobe {
    // Middle, radius.
    centre: vec4<f32>,
    turn: vec4<f32>,
    // Heat, seed.
    fire: vec4<f32>,
}

struct Blast {
    // The ground's height (w).
    box_min: vec4<f32>,
    // A seed (w).
    box_max: vec4<f32>,
    // The cloud's axis, the fireball's radius.
    centre: vec4<f32>,
    // Where it went off, its age.
    foot: vec4<f32>,
    // Lobes, how much is left.
    misc: vec4<f32>,
    // Radius, height of its top, density.
    stem: vec4<f32>,
    // Radius, crown's height, density.
    surge: vec4<f32>,
    lobes: array<Lobe, #{LOBES}>,
}

struct Blasts {
    blasts: array<Blast, #{MAX_BLASTS}>,
}

struct Shading {
    // Direction to the sun, haze distance.
    sun: vec4<f32>,
    // Resolution scale, height of the haze's top, the goggles over the whole view (1 + daylight).
    params: vec4<f32>,
    sun_color: vec4<f32>,
    haze: vec4<f32>,
    above: vec4<f32>,
    below: vec4<f32>,
    flash: vec4<f32>,
    fog: vec4<f32>,
    goggles: vec4<f32>,
}

#ifdef MULTISAMPLED
@group(0) @binding(0) var depth_texture: texture_depth_multisampled_2d;
#else ifdef WEBGL2
@group(0) @binding(0) var depth_texture: texture_2d<f32>;
#else
@group(0) @binding(0) var depth_texture: texture_depth_2d;
#endif
@group(0) @binding(1) var<uniform> view: View;
@group(0) @binding(2) var<uniform> shading: Shading;
@group(0) @binding(3) var<uniform> data: Blasts;
// x: 0 an eye, 1 a camera's picture, 2 thermal.
@group(0) @binding(4) var<uniform> look: vec4<f32>;
@group(0) @binding(5) var noise: texture_3d<f32>;
@group(0) @binding(6) var repeat_sampler: sampler;
@group(0) @binding(7) var nearest_sampler: sampler;

const MARCH_STEPS: i32 = #{MARCH_STEPS};
const RES_SCALE: i32 = #{RES_SCALE};
const NONE: f32 = 65504.0;

// --- The look -------------------------------------------------------------------------------
// How far the billows stand out of a lobe (its radii; blast.rs `BILLOWS`), and lobes merge.
const BILLOW: f32 = 0.95;
const MERGE: f32 = 0.34;
// Extinction over the fireball's radius.
const EXTINCTION: f32 = 46.0;
// Smoke's own colour, lit and in the shade; the dust's and the spray's.
const SMOKE: vec3<f32> = vec3<f32>(0.050, 0.041, 0.033);
const DUST: vec3<f32> = vec3<f32>(0.50, 0.40, 0.28);
const SPRAY: vec3<f32> = vec3<f32>(0.92, 0.95, 1.0);
// --------------------------------------------------------------------------------------------

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) index: u32,
}

@vertex
fn vertex(@builtin(vertex_index) vid: u32, @builtin(instance_index) inst: u32) -> VsOut {
    // Two triangles a side, wound outwards.
    var corners = array<vec3<f32>, 36>(
        vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 1.0), vec3(1.0, 1.0, 1.0),
        vec3(0.0, 0.0, 1.0), vec3(1.0, 1.0, 1.0), vec3(0.0, 1.0, 1.0),
        vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0),
        vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(1.0, 1.0, 0.0),
        vec3(1.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 1.0, 0.0),
        vec3(1.0, 0.0, 1.0), vec3(1.0, 1.0, 0.0), vec3(1.0, 1.0, 1.0),
        vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, 1.0, 1.0),
        vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 1.0), vec3(0.0, 1.0, 0.0),
        vec3(0.0, 1.0, 1.0), vec3(1.0, 1.0, 1.0), vec3(1.0, 1.0, 0.0),
        vec3(0.0, 1.0, 1.0), vec3(1.0, 1.0, 0.0), vec3(0.0, 1.0, 0.0),
        vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 1.0),
        vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 1.0), vec3(0.0, 0.0, 1.0),
    );
    let world = mix(data.blasts[inst].box_min.xyz, data.blasts[inst].box_max.xyz, corners[vid]);
    var out: VsOut;
    out.clip = view.clip_from_world * vec4(world, 1.0);
    out.world = world;
    out.index = inst;
    return out;
}

fn sat(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

fn depth(p: vec2<i32>) -> f32 {
#ifdef WEBGL2
    let size = vec2<f32>(textureDimensions(depth_texture));
    return textureSampleLevel(depth_texture, nearest_sampler, (vec2<f32>(p) + 0.5) / size, 0.0).x;
#else
    return textureLoad(depth_texture, p, 0);
#endif
}

fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

// p turned back by the quaternion q.
fn unturn(q: vec4<f32>, p: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(-q.xyz, p);
    return p + q.w * t + cross(-q.xyz, t);
}

// The lobes round a point: the two nearest, how much the second counts (0..0.5), the distance
// to their joined smooth surface (m, inside negative), the heat's glow there.
struct Near {
    d: f32,
    i: i32,
    j: i32,
    w: f32,
    glow: f32,
}

fn nearest_lobes(b: u32, p: vec3<f32>) -> Near {
    var n: Near;
    n.d = 1e6;
    var second = 1e6;
    let count = i32(data.blasts[b].misc.x);
    for (var k = 0; k < count; k++) {
        let c = data.blasts[b].lobes[k].centre;
        let o = p - c.xyz;
        let l2 = dot(o, o);
        let d = sqrt(l2) - c.w;
        n.glow += data.blasts[b].lobes[k].fire.x * c.w * c.w / (0.8 * c.w * c.w + l2);
        if (d < n.d) {
            second = n.d;
            n.j = n.i;
            n.d = d;
            n.i = k;
        } else if (d < second) {
            second = d;
            n.j = k;
        }
    }
    let k = MERGE * data.blasts[b].centre.w;
    let h = max(k - (second - n.d), 0.0) / k;
    n.w = 0.5 * h;
    n.d -= h * h * k * 0.25;
    return n;
}

// The noise at p in lobe k's turning frame: x how far its billows stand out (0..1), y the cracks
// between them, z a coarser mottling.
fn billows(b: u32, k: i32, p: vec3<f32>, pixel: f32) -> vec3<f32> {
    let c = data.blasts[b].lobes[k].centre;
    let fire = data.blasts[b].lobes[k].fire;
    let tile = 2.6 * c.w;
    let q = unturn(data.blasts[b].lobes[k].turn, p - c.xyz) / tile + fire.y * vec3<f32>(3.1, 7.7, 5.3);
    let level = log2(max(pixel * f32(textureDimensions(noise).x) / tile, 1.0));
    let n = textureSampleLevel(noise, repeat_sampler, q, level);
    var out = vec3<f32>(n.g * 0.72 + n.b * 0.28, n.b, n.r);
#ifdef FINE
    let m = textureSampleLevel(noise, repeat_sampler, q * 2.7 + 0.37, level + 1.43);
    out = vec3<f32>(n.g * 0.52 + n.b * 0.18 + m.g * 0.20 + m.b * 0.10, mix(n.b, m.g, 0.5), n.r);
#endif
    // Round heads with deep folds between them.
    out.x = smoothstep(0.24, 0.78, out.x);
    return out;
}

struct Smoke {
    // Distance to the billowing surface (m, inside negative).
    d: f32,
    n: vec3<f32>,
    heat: f32,
    radius: f32,
}

fn smoke_at(b: u32, p: vec3<f32>, near: Near, pixel: f32) -> Smoke {
    var s: Smoke;
    let ci = data.blasts[b].lobes[near.i].centre.w;
    s.n = billows(b, near.i, p, pixel);
    s.heat = data.blasts[b].lobes[near.i].fire.x;
    s.radius = ci;
    if (near.w > 0.02) {
        s.n = mix(s.n, billows(b, near.j, p, pixel), near.w);
        s.heat = mix(s.heat, data.blasts[b].lobes[near.j].fire.x, near.w);
        s.radius = mix(ci, data.blasts[b].lobes[near.j].centre.w, near.w);
    }
    // Thinning out it is eaten from its edges and its cracks.
    let gone = 1.0 - data.blasts[b].misc.y;
    s.d = near.d + s.radius * (BILLOW * (0.55 - 0.85 * s.n.x) + gone * (0.10 + 0.45 * (1.0 - s.n.z)));
    return s;
}

// The fire's colour by its temperature (1 white hot .. 0 out).
fn fire_colour(t: f32) -> vec3<f32> {
    var c = mix(vec3<f32>(0.0), vec3<f32>(0.42, 0.055, 0.004), smoothstep(0.02, 0.22, t));
    c = mix(c, vec3<f32>(1.0, 0.24, 0.018), smoothstep(0.18, 0.42, t));
    c = mix(c, vec3<f32>(1.25, 0.62, 0.085), smoothstep(0.42, 0.72, t));
    c = mix(c, vec3<f32>(1.35, 1.05, 0.46), smoothstep(0.72, 1.0, t));
    return mix(c, vec3<f32>(1.5, 1.42, 1.15), smoothstep(1.0, 1.3, t));
}

// The spray at p: density. A low disc running out over the water, its rim ragged, and round the
// blast a crown of jets.
fn spray(b: u32, p: vec3<f32>, pixel: f32) -> f32 {
    let foot = data.blasts[b].foot;
    let surge = data.blasts[b].surge;
    let o = p.xz - foot.xz;
    let a = length(o);
    let h = p.y - foot.y;
    if (a > 1.15 * surge.x || h > 1.7 * surge.y) { return 0.0; }
    let dir = o / max(a, 1e-3);
    let x = a / surge.x;
    let seed = data.blasts[b].box_max.w;
    let tile = 0.34 * surge.x;
    let level = log2(max(pixel * f32(textureDimensions(noise).x) / tile, 1.0));
    let grain = textureSampleLevel(noise, repeat_sampler,
        vec3<f32>(p.x, p.y * 0.8 - foot.w * 2.5, p.z) / tile + seed, level);
    // The crown: many jets thrown up and outwards, each as high as its own noise says, a
    // second row of low ones outside it.
    let q = vec3<f32>(dir.x * 1.5, 0.05 * x - 0.02 * foot.w, dir.y * 1.5) + seed;
    let jets = textureSampleLevel(noise, repeat_sampler, q, 1.0);
    let jet = smoothstep(0.30, 0.72, jets.g * 0.55 + jets.b * 0.45);
    let lean = x - 0.55 * h / surge.x;
    let k = (lean - 0.15) / 0.075;
    let k2 = (lean - 0.27) / 0.09;
    let crown = surge.y * (0.15 + 1.25 * jet * jet)
        * max(exp(-k * k), 0.42 * exp(-k2 * k2) * (0.4 + jets.a));
    // The disc: thin, driven outwards in streaks, its rim ragged and breaking up.
    let streak = textureSampleLevel(noise, repeat_sampler,
        vec3<f32>(dir.x * 2.2, x * 0.55 - 0.05 * foot.w, dir.y * 2.2) + seed * 2.0, 1.0);
    let ragged = x + 0.16 * (0.6 - streak.g) + 0.10 * (0.55 - grain.b);
    let rim = 1.0 - smoothstep(0.90, 1.03, ragged);
    let disc = surge.x * (0.012 + 0.05 * grain.g * streak.g + 0.03 * smoothstep(0.75, 0.98, x)) * rim;
    let jetted = crown > disc;
    let top = max(crown, disc);
    let soft = select(0.6 * top + 0.002 * surge.x, 0.35 * top + 0.02 * surge.y, jetted);
    // Drops, not a wall: torn by the grain, the more the higher; the disc thins out in streaks.
    let torn = select(
        0.25 + 0.95 * smoothstep(0.30, 0.62, streak.g * 0.55 + grain.b * 0.45),
        sat(0.15 + 2.6 * (grain.b * 0.6 + grain.a * 0.4 - 0.34) - 0.25 * h / max(top, 1.0)),
        jetted,
    );
    return sat((top - h) / soft) * torn * surge.z;
}

fn stem_dust(b: u32, p: vec3<f32>, pixel: f32) -> f32 {
    let stem = data.blasts[b].stem;
    let foot = data.blasts[b].foot;
    let up = (p.y - foot.y) / max(stem.y - foot.y, 1.0);
    if (up > 1.0) { return 0.0; }
    let axis = mix(foot.xz, data.blasts[b].centre.xz, up * up);
    // Flared at the ground, drawn in, wider into the cap.
    let r = stem.x * (0.75 + 1.5 * exp(-7.0 * up) + 0.7 * up * up);
    let d = length(p.xz - axis) / r;
    if (d > 1.6) { return 0.0; }
    let n = textureSampleLevel(noise, repeat_sampler,
        vec3<f32>(p.x - axis.x, (p.y - foot.y) * 0.6 - foot.w * 5.0, p.z - axis.y) / (6.0 * stem.x) + data.blasts[b].box_max.w, 0.0);
    return sat((1.0 - d + 2.4 * (n.g - 0.60)) * 1.3) * stem.z * mix(0.7, 0.35, up);
}

fn hg(c: f32, g: f32) -> f32 {
    let g2 = g * g;
    return (1.0 - g2) / pow(max(1.0 + g2 - 2.0 * g * c, 1e-3), 1.5);
}

struct FragOut {
    // Premultiplied colour and coverage.
    @location(0) color: vec4<f32>,
#ifndef WEBGL2
    // View depths: where it starts, where it is opaque, the scene the march ended at, where
    // it ends.
    @location(1) depths: vec4<f32>,
#endif
}

@fragment
fn fragment(in: VsOut) -> FragOut {
    let b = in.index;
    let cam = view.world_position;
    let to = in.world - cam;
    let rd = to / max(length(to), 1e-5);
    let near = view.clip_from_view[3][2];
    let scale = length(view.world_from_view[2].xyz);
    let forward = -view.world_from_view[2].xyz / scale;
    // (The middle of the marched pixel's block; blast_composite.wgsl sorts out the edges.)
    let last = vec2<i32>(textureDimensions(depth_texture)) - 1;
    let scene = depth(min(vec2<i32>(in.clip.xy) * RES_SCALE + RES_SCALE / 2 + vec2<i32>(view.viewport.xy), last));
    let along = max(dot(rd, forward), 1e-4);
    let scene_z = select(NONE, min(near / max(scene, 1e-12), NONE), scene > 0.0);
    let t_scene = select(scene_z * scale / along, 1e9, scene_z >= NONE);

    let lo = data.blasts[b].box_min.xyz;
    let hi = data.blasts[b].box_max.xyz;
    let inv = 1.0 / rd;
    let ta = (lo - cam) * inv;
    let tb = (hi - cam) * inv;
    let tmin = min(ta, tb);
    let tmax = max(ta, tb);
    var t = max(max(max(tmin.x, tmin.y), tmin.z), 0.0);
    let t1 = min(min(min(tmax.x, tmax.y), tmax.z), t_scene);
    if (t1 <= t) { discard; }

    let size = data.blasts[b].centre.w;
    let sigma = EXTINCTION / size;
    let pixel = 2.0 * f32(RES_SCALE) / (view.clip_from_view[1][1] * view.viewport.w);
    let sun = shading.sun.xyz;
    let cos_t = dot(rd, sun);
    let phase = 0.65 + 0.5 * hg(cos_t, 0.55);
    let jitter = ign(in.clip.xy);
    let has_stem = data.blasts[b].stem.z > 0.0;
    let has_spray = data.blasts[b].surge.z > 0.0;
    let foot = data.blasts[b].foot;
    // (Thin old smoke has no crisp edges: longer steps.)
    let coarse = 1.0 + 1.4 * smoothstep(0.1, 0.7, 1.0 - data.blasts[b].misc.y);
    let least = coarse * max((t1 - t) / f32(4 * MARCH_STEPS), max(1.9 * size / f32(MARCH_STEPS), pixel * t));

    var trans = 1.0;
    var light = vec3<f32>(0.0);
    // How hot what is seen is (for the thermal picture).
    var hot = 0.0;
    var t_first = NONE;
    var t_opaque = NONE;
    var t_sum = 0.0;
    var t_last = 0.0;
    t += jitter * least * 0.5;
    for (var s = 0; s < 2 * MARCH_STEPS; s++) {
        if (t >= t1 || trans < 0.02) { break; }
        let p = cam + rd * t;
        let px = pixel * t;
        let n = nearest_lobes(b, p);
        // The billows stand out of the smooth surface by a third of a lobe at most.
        let r_near = data.blasts[b].lobes[n.i].centre.w;
        var skip = n.d - 0.34 * r_near;
        if (has_stem) {
            let axis = mix(foot.xz, data.blasts[b].centre.xz, 0.5);
            skip = min(skip, max(length(p.xz - axis) - 2.6 * data.blasts[b].stem.x
                - 0.5 * length(data.blasts[b].centre.xz - foot.xz), p.y - data.blasts[b].stem.y));
        }
        if (has_spray) {
            let x = length(p.xz - foot.xz);
            let g = data.blasts[b].surge;
            let tall = select(0.08 * g.x, 1.7 * g.y, x < 0.45 * g.x);
            skip = min(skip, max(x - 1.15 * g.x, p.y - foot.y - tall));
        }
        if (skip > least) {
            t += skip;
            continue;
        }
        var ds = least;
        var dens = 0.0;
        var c = vec3<f32>(0.0);
        var heat = 0.0;
        // Fire's light round the hot lobes.
        let glow = select(vec3<f32>(1.0, 0.36, 0.07), vec3<f32>(0.25, 0.75, 0.16), shading.params.z > 0.0)
            * min(n.glow, 1.6);
        if (n.d < 0.36 * r_near) {
            let m = smoke_at(b, p, n, px);
            // Shorter steps close to the surface.
            if (m.d > 0.0) {
                ds = clamp(0.7 * m.d, 0.3 * least, least);
            } else {
                ds = 0.55 * least;
                // Crisp when young, then ever softer and thinner until it is a haze.
                let left = data.blasts[b].misc.y;
                let edge = mix(0.75, 0.10, left * left) * m.radius;
                let a = sat(-m.d / edge) * left * left * left;
                // Hottest inside and in the cracks, the crust cools first, in patches.
                let inside = sat(-m.d / (0.45 * m.radius));
                let hold = 0.62 * (m.n.x - 0.5) + 0.8 * (m.n.y - 0.5) + 0.8 * (m.n.z - 0.62) - 0.25 * inside;
                heat = m.heat * 1.12 - (1.0 - 0.45 * sat(m.heat - 0.6)) * max(hold + 0.14, -0.35);
                heat = select(heat, 0.0, m.heat <= 0.0) * smoothstep(0.0, 0.12, m.heat);
                let burning = smoothstep(0.04, 0.24, heat);
                var tau = 2.6 * inside + 0.8 * (1.0 - m.n.x);
#ifdef RELIEF
                let q = p + sun * 0.20 * m.radius;
                let nq = nearest_lobes(b, q);
                tau += 2.6 * sat(-smoke_at(b, q, nq, px * 2.0).d / (0.22 * m.radius));
                let far = nearest_lobes(b, p + sun * 0.9 * size);
                tau += 1.3 * sat(-far.d / (0.4 * size));
#else
                let out = (p - data.blasts[b].lobes[n.i].centre.xyz) / r_near;
                tau += 1.6 * sat(0.6 - dot(out, sun));
#endif
                let open = sat(0.10 + 1.0 * m.n.x) * (1.0 - 0.6 * inside);
                let up = sat(0.5 + 0.5 * (p.y - data.blasts[b].centre.y) / size);
                let lit = shading.sun_color.rgb * 1.9 * phase * (exp(-tau) + 0.18 * exp(-0.3 * tau))
                    + mix(shading.below.rgb, shading.above.rgb, up) * (0.12 + 0.88 * open);
                // Older smoke is mixed with air and dust: lighter.
                let albedo = SMOKE * (0.8 + 0.10 * min(foot.w, 14.0));
                var smoke = albedo * lit + glow * 0.16 * open;
                c = mix(smoke, fire_colour(heat), burning) * a;
                dens = a;
                heat *= a;
            }
        }
        if (has_stem && p.y < data.blasts[b].stem.y) {
            let d = 0.35 * stem_dust(b, p, px);
            let side = 0.55 + 0.45 * dot(normalize(p.xz - foot.xz + vec2<f32>(1e-3)), sun.xz);
            let lit = shading.sun_color.rgb * 0.85 * phase * side + 0.45 * shading.above.rgb;
            c += (DUST * lit + 0.12 * glow) * d;
            dens += d;
        }
        if (has_spray) {
            let d = 0.8 * spray(b, p, px);
            // White in the sun, orange round the fire.
            let h = sat((p.y - foot.y) / size);
            let lit = shading.sun_color.rgb * (0.42 + 0.25 * h + 0.45 * sat(1.4 * d)) * phase
                + (0.35 + 0.3 * h) * shading.above.rgb;
            c += (SPRAY * min(lit, vec3<f32>(1.0)) * mix(0.82, 1.0, h) + 1.1 * glow * 0.75) * d;
            dens += d;
        }
        if (dens > 0.003) {
            let a = 1.0 - exp(-sigma * dens * ds);
            let w = trans * a;
            light += c / dens * w;
            hot += w * sat(heat / dens * 1.6);
            t_sum += t * w;
            t_last = t + ds;
            trans *= 1.0 - a;
            if (t_first >= NONE && trans < 0.97) { t_first = t; }
            if (t_opaque >= NONE && trans < 0.35) { t_opaque = t; }
        }
        t += ds;
    }
    var alpha = 1.0 - trans;
    if (alpha <= 0.004) { discard; }
    var rgb = light / alpha;
    let t_mean = t_sum / alpha;
    if (trans < 0.03) { alpha = 1.0; }
    if (look.x > 1.5) {
        // Thermal: fire white, smoke a cool grey, still a little warm when young.
        rgb = mix(vec3<f32>(0.10 + 0.25 * exp(-0.35 * foot.w)), vec3<f32>(1.0), sat(1.3 * hot / alpha));
    } else {
        // The goggles over the whole view: the smoke's colours come as they show it.
        if (shading.params.z > 0.0) {
            let lum = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
            let v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * mix(14.0, 2.5, shading.params.z - 1.0))));
            let seen = mix(vec3<f32>(0.0, 0.04, 0.01), vec3<f32>(0.3, 0.85, 0.2), v) + vec3<f32>(0.5, 0.15, 0.4) * v * v * v;
            rgb = mix(rgb, seen * seen, sat(6.0 * hot / alpha));
        }
        // Hot past white keeps its hue.
        let peak = max(rgb.r, max(rgb.g, rgb.b));
        rgb = select(rgb, mix(rgb / peak, min(rgb, vec3<f32>(1.0)), 0.6), peak > 1.0);
        rgb += shading.flash.rgb * 0.4;
        let haze = shading.sun.w;
        if (haze > 0.0) {
            let low = sat((shading.params.y - min(cam.y, foot.y)) / max(abs(cam.y - foot.y), 1.0));
            rgb = mix(rgb, shading.haze.rgb, sat(t_mean / 1.5 * mix(1.0 / max(haze, 80000.0), 1.0 / haze, low)));
        }
        rgb = mix(rgb, shading.fog.rgb, shading.fog.a);
    }
    var out: FragOut;
    out.color = vec4<f32>(rgb * alpha, alpha);
#ifndef WEBGL2
    let to_z = along / scale;
    out.depths = vec4<f32>(
        select(t_first * to_z, NONE, t_first >= NONE),
        select(t_opaque * to_z, NONE, t_opaque >= NONE),
        scene_z,
        t_last * to_z,
    );
#endif
    return out;
}
