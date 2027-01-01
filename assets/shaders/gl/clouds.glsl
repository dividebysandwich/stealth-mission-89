// The volumetric clouds for the OpenGL headset renderer (src/glvr), as bevy_fast_clouds'
// hull_cloud.wgsl (its comments explain the march): each cloud's box rasterised, marched through
// one of the baked shapes into a reduced-resolution image of both eyes (premultiplied colour and
// coverage, and the view distance of the cloud seen, the nearest kept), composited over the eyes'
// image later (COMPOSITE: that distance as the depth, so nearer geometry hides them). The march
// isn't clipped by the scene's depth (it isn't drawn yet). Compiled with VERTEX or FRAGMENT;
// MARCH_STEPS, RELIEF, FINE, DITHER, RES_SCALE, COLUMNS, ROWS, TURNS, SLOT, NOISE_SIZE as in the WGSL.

#ifdef COMPOSITE
uniform sampler2DArray u_clouds;
uniform sampler2DArray u_distance;
// Near plane (reversed depth: depth = near / view distance).
uniform float u_near;
// The goggles' tube (`CloudShading::goggles`, cloud_composite.wgsl `goggles`): x > 0 with it,
// z the daylight their gain follows, w the light the clouds keep outside it.
uniform vec4 u_goggles;
// Whether to even out the march's jitter.
uniform float u_smooth;
// Only the depth of the nearly opaque clouds is written.
uniform float u_solid;

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
out vec2 v_uv;

void main() {
    // One triangle over the view.
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
#endif

#ifdef FRAGMENT
in vec2 v_uv;
layout(location = 0) out vec4 o_colour;

void main() {
    vec4 c;
    if (u_smooth > 0.0) {
        // The jitter evens out over 3x3 pixels: averaged over about as many.
        vec2 d = 0.6 / vec2(textureSize(u_clouds, 0).xy);
        float eye = float(VIEW);
        c = 0.25 * (textureLod(u_clouds, vec3(v_uv + d, eye), 0.0)
            + textureLod(u_clouds, vec3(v_uv - d, eye), 0.0)
            + textureLod(u_clouds, vec3(v_uv + vec2(d.x, -d.y), eye), 0.0)
            + textureLod(u_clouds, vec3(v_uv + vec2(-d.x, d.y), eye), 0.0));
    } else {
        c = textureLod(u_clouds, vec3(v_uv, float(VIEW)), 0.0);
    }
    if (c.a <= mix(0.002, 0.7, u_solid)) { discard; }
    // The nearest distance of the low resolution texels around (one texel alone would cut the
    // soft edges into steps where it is empty); past all of them the edge's last fringe lies far
    // off, but in front of the sky.
    vec4 around = textureGather(u_distance, vec3(v_uv, float(VIEW)), 0);
    float d = min(min(around.x, around.y), min(around.z, around.w));
    gl_FragDepth = clamp(u_near / max(d, u_near), 0.0, 1.0);
    // The goggles' tube: the clouds (shaded unseen by them) seen through them inside it, a
    // green phosphor picture, and in the night's light round it.
    if (u_goggles.x > 0.0) {
        if (!in_tube(gl_FragCoord.xy)) {
            c.rgb *= u_goggles.w;
        } else {
            float lum = dot(c.rgb / max(c.a, 1e-4), vec3(0.2126, 0.7152, 0.0722));
            float gain = mix(14.0, 2.5, clamp(u_goggles.z, 0.0, 1.0));
            float v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * gain)));
            vec3 p = mix(vec3(0.0, 0.04, 0.01), vec3(0.3, 0.85, 0.2), v) + vec3(0.5, 0.15, 0.4) * v * v * v;
            c.rgb = pow(min(p, vec3(1.0)), vec3(2.2)) * c.a;
        }
    }
    o_colour = c;
}
#endif
#else
struct GpuVolume {
    // The slot's box (world), the cloud's radius and height.
    vec3 box_min;
    float radius;
    vec3 box_max;
    float height;
    // Slot, camera inside, storm, which way round.
    uvec4 misc;
    // Fill, darken, world units per unit of the stored distance, noise offset.
    vec4 fill;
    // The two clouds standing in its sun: centre (world) and strength, half axes; with those how
    // far the cloud's top leans over, x and z; for an anvil the cosine and sine of its veer.
    vec4 shade[4];
};

layout(std140) uniform CloudGlobals {
    // Direction to the sun, haze distance.
    vec4 sun;
    // Resolution scale, frame counter, height up to which the haze lies.
    vec4 params;
    vec4 goggles;
    vec4 flash;
    vec4 line_a;
    vec4 line_b;
    vec4 line_color;
    vec4 fog;
    vec4 sun_color;
    vec4 ramp[16];
} globals;

layout(std430, binding = 0) readonly buffer Volumes {
    GpuVolume volumes[];
};

uniform mat4 u_view_proj[2];
uniform vec3 u_eye[2];
uniform vec3 u_forward[2];
// The batch's first volume.
uniform uint u_first;

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
out vec3 v_world;
flat out uint v_volume;

const vec3 CUBE_UNIT[36] = vec3[36](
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
    vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 1.0), vec3(0.0, 0.0, 1.0)
);

void main() {
    uint inst = u_first + uint(gl_InstanceID);
    GpuVolume vol = volumes[inst];
    vec3 world = mix(vol.box_min, vol.box_max, CUBE_UNIT[gl_VertexID]);
    gl_Position = u_view_proj[VIEW] * vec4(world, 1.0);
    v_world = world;
    v_volume = inst;
}
#endif

#ifdef FRAGMENT
in vec3 v_world;
flat in uint v_volume;
layout(location = 0) out vec4 o_colour;
// View distance of the cloud seen (blended to the nearest).
layout(location = 1) out vec4 o_distance;

uniform vec2 u_viewport;
uniform float u_proj_y[2];
uniform sampler3D u_shapes;
uniform sampler3D u_light;
uniform sampler3D u_noise;

const float NO_CLOUD = 65504.0;
// The stored light's falloff (library.rs `LIGHT_K`).
const float LIGHT_K = 3.0;

// --- The clouds' contrast (as in hull_cloud.wgsl) ---------------------------------------------
// Optical depth of one cloud radius of cloud, and of a neighbour as thick as it is wide.
const float DEPTH_TAU = 16.0;
const float NEIGHBOUR_TAU = 9.0;
// How much less light the creases between the billows get.
const float CREASE = 0.55;
#ifdef DITHER
// Brightness of direct sunlight on a lit edge.
const float SUNLIT = 2.2;
// Light diffused through the cloud between, and how fast it falls with optical depth.
const float DIFFUSED = 0.5;
const float DIFFUSED_FALL = 0.16;
// Optical depth of the billow towards the sun.
const float RELIEF_TAU = 2.6;
// How fast the shadow deepens with optical depth and the sky's light left deep in it, the shaded
// sides' blue.
const float SHADE_FALL = 0.12;
const float SHADE_FLOOR = 0.5;
const vec3 SKY_TINT = vec3(0.68, 0.92, 1.3);
const vec3 SUN_TINT = vec3(1.0, 1.0, 1.0);
const float SUNLIT_BEHIND = SUNLIT;
const float FLARE = 0.4;
const float FLARE_FROM = 2.2;
const float FLARE_AHEAD = FLARE_FROM;
const float RELIEF_STEP = 0.07;
const float CREASED = 1.0;
// The noise's mip for the billow towards the sun, over the billow's own.
const float RELIEF_LEVEL = 0.5;
// How deep the noise cuts into the body's edge.
const float ERODE = 0.78;
#else
// Brightness of the sunlight with the sun ahead and behind, and of what is diffused through the
// cloud between, which falls with the optical depth.
const float SUNLIT = 1.8;
const float SUNLIT_BEHIND = 1.5;
const float DIFFUSED = 0.5;
const float DIFFUSED_FALL = 0.16;
// Past this much light an edge flares up, the sooner the more it stands against the sun.
const float FLARE = 0.45;
const float FLARE_FROM = 2.2;
const float FLARE_AHEAD = 1.7;
// Optical depth of the billow towards the sun, and how far off it is looked for (cloud radii).
const float RELIEF_TAU = 4.0;
const float RELIEF_STEP = 0.11;
// How fast the shadow deepens with the optical depth, and the sky's light left deep in it.
const float SHADE_FALL = 0.22;
const float SHADE_FLOOR = 0.32;
// How deep the creases are for the light.
const float CREASED = 1.5;
// The sunlight's warmth and the shaded sides' blue.
const vec3 SUN_TINT = vec3(1.04, 0.98, 0.9);
const vec3 SKY_TINT = vec3(0.52, 0.83, 1.42);
// How deep wisps and billows cut into the body, and how much of them is the fine noise at the
// body's edge and deep in it.
const float WISP_CUT = 0.6;
const float BILLOW_CUT = 0.44;
const float FINE_EDGE = 0.2;
const float FINE_CORE = 0.42;
// From very close even the fine noise is too coarse: it is folded twice, all of it where a pixel
// is CLOSE_FROM of a noise tile, none from CLOSE_TO on.
const float CLOSE_CUT = 0.35;
const float CLOSE_FROM = 0.0008;
const float CLOSE_TO = 0.002;
// Here and there the edge frays into wisps instead, some of them off on their own: how deep these
// cut, how soft what is left thins out, how contrasted they are and about which value, how much
// broad ones there are among the fine, and how much of it a storm cell shows.
const float FRAY_CUT = 1.3;
const float FRAY_SOFT = 0.3;
const float FRAY_SHARP = 2.8;
const float FRAY_MID = 0.7;
const float FRAY_BROAD = 0.5;
const float FRAY_STORM = 0.6;
// The frayed patches: waves per tile of the noise (radians), and from where on them it frays.
const float FRAY_WAVES = 9.0;
const float FRAY_FROM = -0.3;
const float FRAY_TO = 0.4;
// Far off the wisps are lost between the pixels: none from FRAY_FAR on (a pixel, in noise tiles).
const float FRAY_NEAR = 0.007;
const float FRAY_FAR = 0.013;
// The noise's mip: a little sharper than the pixels, and softer for the billow towards the sun.
const float SHARPEN = 0.5;
const float RELIEF_LEVEL = 1.3;
#endif
// --------------------------------------------------------------------------------------------

// Extinction at full density, over the cloud's radius: an edge turns opaque in about a
// twentieth of it.
const float EXTINCTION = 48.0;
// Clear air above the clouds (world units of haze distance).
const float CLEAR_HAZE = 80000.0;

float sat(float x) {
    return clamp(x, 0.0, 1.0);
}

vec3 ramp(float k) {
    float f = clamp(k, 0.0, 15.0);
    uint i = uint(floor(f));
    return mix(globals.ramp[i].rgb, globals.ramp[min(i + 1u, 15u)].rgb, fract(f));
}

float luminance(vec3 c) {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// 4x4 ordered dither threshold.
float bayer4(uvec2 p) {
    const float m[16] = float[16](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[(p.y & 3u) * 4u + (p.x & 3u)] + 0.5) / 16.0;
}

// Interleaved gradient noise, the same every frame: hides the last of the steps' banding.
float ign(vec2 p) {
    return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
}

// Henyey-Greenstein, 1 for isotropic scattering.
float hg(float c, float g) {
    float g2 = g * g;
    return (1.0 - g2) / max(pow(1.0 + g2 - 2.0 * g * c, 1.5), 1e-3);
}

float phase(float c, float k) {
    return mix(hg(c, 0.75 * k), hg(c, -0.3 * k), 0.5);
}

vec2 ray_box(vec3 ro, vec3 rd, vec3 bmin, vec3 bmax) {
    vec3 inv = 1.0 / rd;
    vec3 t0 = (bmin - ro) * inv;
    vec3 t1 = (bmax - ro) * inv;
    vec3 lo = min(t0, t1);
    vec3 hi = max(t0, t1);
    return vec2(max(max(lo.x, lo.y), lo.z), min(min(hi.x, hi.y), hi.z));
}

const uint TEXTURE_SMOOTH = 1u;
const uint TEXTURE_RAGGED = 2u;
const uint TEXTURE_FIBROUS = 3u;
const vec3 STREAK = vec3(0.2, 1.4, 1.0);

// A point of an anvil from its box's middle, x along the wind (or one of the other axes).
vec3 along_wind(GpuVolume vol, vec3 p) {
    vec3 d = p - 0.5 * (vol.box_min + vol.box_max);
    float c = vol.shade[1].w;
    float s = vol.shade[3].w;
    return vec3(c * d.x + s * d.z, d.y, c * d.z - s * d.x);
}

// Where a point of the box is in the atlas (the shape one of four ways round, library.rs
// `turned`).
vec3 atlas_uvw(GpuVolume vol, vec3 p) {
    vec3 lean = vec3(vol.shade[1].w, 0.0, vol.shade[3].w);
    if ((vol.misc.z >> 1u) == TEXTURE_FIBROUS) {
        p = 0.5 * (vol.box_min + vol.box_max) + along_wind(vol, p);
        lean = vec3(0.0);
    }
    vec3 size = vol.box_max - vol.box_min - abs(lean);
    vec3 foot = vol.box_min - min(lean, vec3(0.0));
    float up = (p.y - foot.y) / size.y;
    vec3 at = clamp((p - foot - lean * up) / size, vec3(0.5 / SLOT), vec3(1.0 - 0.5 / SLOT));
    vec3 q = (vol.misc.w & 1u) != 0u ? at.zyx : at;
    vec3 uvw = (vol.misc.w & 2u) != 0u ? vec3(1.0 - q.x, q.y, 1.0 - q.z) : q;
    float slot = float(vol.misc.x);
    vec2 corner = vec2(slot - COLUMNS * floor(slot / COLUMNS), floor(slot / COLUMNS));
    return vec3((uvw.xy + corner) / vec2(COLUMNS, ROWS), uvw.z);
}

// The same place in the light's atlas, one slot deep for each way round.
vec3 light_uvw(GpuVolume vol, vec3 uvw) {
    return vec3(uvw.xy, (uvw.z + float(vol.misc.w)) / TURNS);
}

// For a storm cell, a lens, a shred, an anvil, any other cloud.
float by_texture(GpuVolume vol, float storm, float smooth_one, float ragged, float fibrous, float other) {
    uint t = vol.misc.z >> 1u;
    return t == TEXTURE_SMOOTH ? smooth_one : t == TEXTURE_RAGGED ? ragged : t == TEXTURE_FIBROUS ? fibrous : (vol.misc.z & 1u) != 0u ? storm : other;
}

#ifndef DITHER
// Billows (1) where the cloud builds up, wisps (0) where it thins out: at its foot, all through
// a shred or an anvil.
float billowy(GpuVolume vol, float h) {
    return by_texture(vol, 1.0, 1.0, 0.0, 0.0, 0.95) * mix(0.35, 1.0, smoothstep(0.03, 0.3, h));
}

// A cloud flatter than wide has smaller heads: finer billows, and its body grows faster upwards.
float flatness(GpuVolume vol) {
    return clamp(vol.height / vol.radius, 0.45, 1.0);
}
#endif

float noise_tile(GpuVolume vol) {
#ifdef DITHER
    float heap = 1.0;
#else
    float heap = flatness(vol);
#endif
    return by_texture(vol, 1.7, 2.6, 0.8, 1.2, heap) * sqrt(vol.radius * 900.0);
}

// Where p is in the noise (tiles).
vec3 noise_uvw(GpuVolume vol, vec3 p) {
    // Billows in proportion to the cloud, from a few hundred metres down to a few dozen.
    vec3 q = p - vol.box_min;
    if ((vol.misc.z >> 1u) == TEXTURE_FIBROUS) {
        // Streaks along the wind.
        vec3 d = along_wind(vol, p);
        q = ((vol.misc.w & 1u) != 0u ? d.zyx : d) * STREAK;
    }
    return q / noise_tile(vol) + vol.fill.w;
}

#ifndef DITHER
// How much the edge frays at p, 0..1: in patches far broader than the billows. Not a lens, nor what
// is all wisps already.
float frayed(GpuVolume vol, vec3 p) {
    vec3 q = noise_uvw(vol, p) * FRAY_WAVES;
    vec3 w = sin(q + 1.5 * sin(0.65 * q.yzx));
    return by_texture(vol, FRAY_STORM, 0.0, 0.0, 0.0, 1.0)
        * smoothstep(FRAY_FROM, FRAY_TO, w.x * w.z + 0.5 * w.y);
}
#endif

// How much the noise takes from the body's edge at p, 0..1: little at the billows' middles, all
// in the creases between them. `body`: the body there, `h` how high up the cloud; `level`: the
// noise's mip; `near`: how much of the noise folded over near the eye. In y, what it takes where
// the edge frays (`frayed`).
vec2 erosion(GpuVolume vol, vec3 p, float body, float h, float level, float near) {
    vec4 n = textureLod(u_noise, noise_uvw(vol, p), level);
#ifdef DITHER
    float billow = n.g * 0.55 + n.b * 0.3 + n.a * 0.15;
    float e = sat((0.72 - billow) / 0.5);
#ifdef FINE
    float fold = abs(abs(n.a * 2.0 - 1.0) * 2.0 - 1.0);
    e = sat(e + near * 0.32 * (fold * fold - 0.4));
#endif
    return vec2(e, 0.0);
#else
    float wisps = mix(n.r, n.g, 0.5 * body);
    float billows = mix(n.b, n.a, mix(FINE_EDGE, FINE_CORE, body));
    float e = 1.0 - mix(wisps, billows, billowy(vol, h));
#ifdef FINE
    float fold = abs(abs(n.a * 2.0 - 1.0) * 2.0 - 1.0);
    e += CLOSE_CUT * near * (fold * fold - 0.35);
#endif
    float wisp = sat(0.5 - FRAY_SHARP * (mix(n.g, n.r, FRAY_BROAD) - FRAY_MID));
    return vec2(sat(e), wisp);
#endif
}

// The density where the body is `body` and the noise takes `e` (`erosion`), `h` up the cloud and the
// edge frayed by `fray`.
float eroded(GpuVolume vol, float body, vec2 e, float h, float fray) {
    // A cloud building up or thinning out: less body, more holes.
    float b = body - 0.8 * (1.0 - vol.fill.x);
#ifdef DITHER
    // The base is a little smoother than the rest (but a shred's and an anvil's).
    float low = by_texture(vol, 0.75, 0.45, 1.0, 1.0, 0.8);
    float cut = ERODE * by_texture(vol, 0.7, 0.14, 1.15, 1.05, 1.0) * e.x * mix(low, 1.0, smoothstep(0.02, 0.22, h));
    float d = sat((b - cut) / (1.0 - cut));
    // Firm close behind the edge.
    return sqrt(sqrt(d) * d);
#else
    float deep = mix(mix(WISP_CUT, BILLOW_CUT, billowy(vol, h)), FRAY_CUT, fray);
    float cut = deep * by_texture(vol, 0.85, 0.14, 1.15, 1.05, 1.0) * mix(e.x, e.y, fray);
    // The wisps cut right through the edge, but not into the solid inside.
    float d = max(sat((b - cut) / max(1.0 - cut, FRAY_SOFT)), smoothstep(0.55, 0.9, b) * fray);
    return mix(sqrt(d), d, fray);
#endif
}

// Optical depth of the clouds standing between p and the sun (volume.rs `shaders`): the ray's
// way through their ellipsoids, thinning out softly at their edges.
float neighbours(GpuVolume vol, vec3 p, vec3 sun) {
    float tau = 0.0;
    for (int i = 0; i < 2; i++) {
        vec4 c = vol.shade[2 * i];
        if (c.w <= 0.0) { continue; }
        vec3 r = vol.shade[2 * i + 1].xyz;
        vec3 o = (p - c.xyz) / r;
        vec3 d = sun / r;
        float a = dot(d, d);
        float b = dot(o, d);
        float disc = b * b - a * (dot(o, o) - 1.0);
        if (disc <= 0.0) { continue; }
        float q = sqrt(disc);
        // Of the ray's longest way through (2 / sqrt(a)).
        float chord = max(q - b, 0.0) - max(-q - b, 0.0);
        tau += c.w * NEIGHBOUR_TAU * 0.5 * chord / sqrt(a);
    }
    return tau;
}

// Light of the line light at p: a bright core around the channel, and the cloud facing it lit out
// to its reach.
float line_glow(vec3 p, float body) {
    float i = globals.line_a.w;
    if (i <= 0.0) { return 0.0; }
    vec3 a = globals.line_a.xyz;
    vec3 ab = globals.line_b.xyz - a;
    float t = sat(dot(p - a, ab) / max(dot(ab, ab), 1e-3));
    float d = length(a + ab * t - p);
    float reach = globals.line_b.w;
    float core = d / (reach * 0.06);
    float halo = d / (reach * 0.25);
    float fade = 1.0 - smoothstep(0.5 * reach, 1.5 * reach, d);
    float lit = 1.0 - 0.5 * body;
    return i * fade * (1.6 / (1.0 + core * core) + 2.0 * lit / (1.0 + halo * halo));
}

// How far a point at distance t has hazed out, 0..1: the weather's visibility on the part of the
// way under and among the cloud bases, clear air above (tall clouds stand out of the haze).
float haze_amount(vec3 cam, vec3 p, float t) {
    float haze = globals.sun.w;
    if (haze <= 0.0) { return 0.0; }
    float lo = min(cam.y, p.y);
    float hi = max(cam.y, p.y);
    float low = sat((globals.params.z - lo) / max(hi - lo, 1.0));
    return sat(t / 1.5 * mix(1.0 / max(haze, CLEAR_HAZE), 1.0 / haze, low));
}

// What distant clouds haze into: the sunlit cloud colour, at sunset warmer towards the sun.
vec3 haze_color(float cos_t) {
    float towards = sat(cos_t);
    float w = globals.sun_color.w * (0.5 + 0.5 * towards);
    return mix(globals.ramp[0].rgb, globals.sun_color.rgb * (0.8 + 0.6 * towards * towards), w);
}

// Colour of a sample: `tau` optical depth to the sun, `sky` how much of the sky it sees, `crease`
// how far down between the billows, `h` how high in the cloud.
vec3 shade(GpuVolume vol, float tau, float sky, float crease, float h, float cos_t) {
    // Three multiple scattering octaves of a two-lobe phase, and light diffused through the
    // cloud between, gone deep in it.
    float scatter = exp(-tau) * phase(cos_t, 1.0) + 0.5 * exp(-0.4 * tau) * phase(cos_t, 0.5)
        + 0.25 * exp(-0.16 * tau) * phase(cos_t, 0.25);
    float sunlight = mix(SUNLIT_BEHIND, SUNLIT, smoothstep(-0.4, 0.3, cos_t));
    float energy = sunlight * scatter + DIFFUSED * exp(-DIFFUSED_FALL * tau) * (1.0 - CREASE * crease);
    // Soft saturation: lit billows keep their gradients.
    float sunlit = 1.0 - exp(-energy);
    // How deep in shadow it is: 0 at the lit edge. Dark clouds (storms) only darken there, their
    // lit edges stay as bright as any cloud's.
    float deep = 1.0 - exp(-SHADE_FALL * tau);
    float warm = 0.6 * globals.sun_color.w;
    vec3 above = mix(ramp(3.0) * SKY_TINT, globals.sun_color.rgb * 0.5, warm);
    vec3 below = mix(ramp(15.0) * SKY_TINT, globals.sun_color.rgb * 0.3, warm);
    vec3 ambient = mix(below, above, sat(1.3 * h) * mix(0.15, 1.0, sky));
    ambient *= mix(1.0, SHADE_FLOOR, deep) * (1.0 - vol.fill.y * deep) * (1.0 - CREASE * crease);
    // What comes through the cloud has turned to the shade's colour.
    vec3 through = globals.sun_color.rgb * mix(vec3(1.0), SKY_TINT, deep * (1.0 - globals.sun_color.w));
    vec3 light = mix(ambient, through * SUN_TINT, sunlit);
    // Rims towards the sun flare up.
    float flare_from = mix(FLARE_FROM, FLARE_AHEAD, sat(2.0 * cos_t));
    light += globals.sun_color.rgb * min(max(energy - flare_from, 0.0), 1.0) * FLARE;
    // A warm (sunset) colour past 1 would clip channel by channel into white: scaled as a whole.
    if (globals.sun_color.w > 0.0) {
        light /= max(max(light.r, max(light.g, light.b)), 1.0);
    }
    return light;
}

void main() {
    GpuVolume vol = volumes[v_volume];
    vec3 cam = u_eye[VIEW];
    vec3 to_hull = v_world - cam;
    vec3 rd = to_hull / max(length(to_hull), 1e-5);
    vec2 hull = ray_box(cam, rd, vol.box_min, vol.box_max);
    float t1 = hull.y;
    float t = max(hull.x, 0.0);
    if (t1 <= t) { discard; }

    uvec2 p_px = uvec2(gl_FragCoord.xy);
#ifdef DITHER
    float jitter = bayer4(p_px + uvec2(1u, 2u));
#else
    float jitter = ign(gl_FragCoord.xy);
#endif
    // Width of a marched pixel at distance 1.
    float pixel = 2.0 * float(RES_SCALE) / (u_proj_y[VIEW] * u_viewport.y);
    vec3 sun = globals.sun.xyz;
    float cos_t = dot(rd, sun);
    float tile = noise_tile(vol);
    float sigma = EXTINCTION * by_texture(vol, 1.0, 0.8, 0.4, 0.6, 1.0) / vol.radius;
    // An anvil is thin for its width.
    float thin = by_texture(vol, 1.0, 1.0, 1.0, 0.4, 1.0);
#ifdef FINE
    float fine_step = 0.016 * thin * vol.radius;
#else
    float fine_step = 0.022 * thin * vol.radius;
#endif
    // Far off nothing smaller than a pixel matters.
    float least = max(fine_step, 1.5 * pixel * t);

    float transmittance = 1.0;
    vec3 light = vec3(0.0);
    float weight = 0.0;
    float t_sum = 0.0;
    bool started = false;
    int taken = 0;
    // Short steps left after backing up to an edge; the last step's length if it found nothing.
    int close_in = 0;
    float empty = 0.0;
    for (int s = 0; s < 3 * MARCH_STEPS; s++) {
        if (t >= t1 || transmittance < 0.03 || taken >= MARCH_STEPS) { break; }
        vec3 p = cam + rd * t;
        vec3 uvw = atlas_uvw(vol, p);
        vec4 shape = textureLod(u_shapes, uvw, 0.0);
        if (shape.r <= 0.002) {
            // Outside the body: as far as the stored distance says there is nothing.
            t += max(shape.g * vol.fill.z, least);
            started = false;
            empty = 0.0;
            continue;
        }
        if (!started) {
            // The steps start a little apart from pixel to pixel.
            started = true;
            t += (jitter - 0.5) * least;
        }
        taken += 1;
        // Short steps through the edge, longer ones in the solid inside, longer the more of them
        // were needed (a ray along the edge).
        float ds = least * (1.0 + 2.0 * shape.r) * (1.0 + 2.0 * float(taken) / float(MARCH_STEPS));
        if (close_in > 0) {
            close_in -= 1;
            ds = 0.25 * ds;
        }
        float h = sat((p.y - vol.box_min.y) / (vol.box_max.y - vol.box_min.y));
#ifdef DITHER
        float level = log2(max(max(pixel * t, 0.35 * ds) * NOISE_SIZE / tile, 1.0));
        float close = 1.0 - smoothstep(0.004, 0.014, pixel * t / tile);
#else
        float level = max(log2(max(pixel * t, 0.35 * ds) * NOISE_SIZE / tile) - SHARPEN, 0.0);
        float close = 1.0 - smoothstep(CLOSE_FROM, CLOSE_TO, pixel * t / tile);
#endif
        float dens = 1.0;
        float crease = 0.0;
        float fray = 0.0;
        if (shape.r < 0.98 || vol.fill.x < 1.0) {
            vec2 e = erosion(vol, p, shape.r, h, level, close);
            crease = e.x;
#ifndef DITHER
            fray = frayed(vol, p) * (1.0 - smoothstep(FRAY_NEAR, FRAY_FAR, pixel * t / tile));
#endif
            dens = eroded(vol, shape.r, e, h, fray);
        }
        if (dens <= 0.004) {
            t += ds;
            empty = ds;
            continue;
        }
#ifdef RELIEF
        // Stepped into a billow: back up and feel for its edge, or every pixel would find it
        // at another depth (grain). Wisps are soft: no need there.
        if (empty > 0.0 && close_in == 0 && transmittance > 0.3 && fray < 0.5) {
            t -= 0.8 * empty;
            empty = 0.0;
            close_in = 5;
            continue;
        }
#endif
        empty = 0.0;
        float a = 1.0 - exp(-sigma * dens * ds);
        float w = transmittance * a;
        // Cloud towards the sun: stored for the smooth body, plus the neighbours'.
        float stored = textureLod(u_light, light_uvw(vol, uvw), 0.0).r;
        float tau = -log(max(stored, 0.004)) / LIGHT_K * DEPTH_TAU + neighbours(vol, p, sun);
#ifdef RELIEF
        // The billow in front of the sample.
        vec3 q = p + sun * RELIEF_STEP * thin * vol.radius;
        float body = textureLod(u_shapes, atlas_uvw(vol, q), 0.0).r;
        tau += RELIEF_TAU * eroded(vol, body, erosion(vol, q, body, h, level + RELIEF_LEVEL, 0.0), h, fray);
#endif
        vec3 c = shade(vol, tau, shape.b, sat(CREASED * crease), h, cos_t);
        c += globals.line_color.rgb * line_glow(p, shape.r);
        light += c * w;
        weight += w;
        t_sum += t * w;
        transmittance *= 1.0 - a;
        t += ds;
    }

    float alpha = 1.0 - transmittance;
    if (alpha <= 0.004) { discard; }
    vec3 rgb = light / weight;
    // Nearly opaque is opaque: nothing bright behind shows through thick cloud.
    if (transmittance < 0.03) {
        alpha = 1.0;
    }
#ifdef DITHER
    // Screen door coverage and whole ramp entries, as classic mode draws its dithered fills.
    if (alpha < bayer4(p_px)) { discard; }
    float k = 12.0 * sat(1.1 - 1.1 * luminance(rgb) / max(luminance(globals.sun_color.rgb), 1e-3));
    rgb = globals.ramp[uint(clamp(floor(k + bayer4(p_px + uvec2(2u, 3u))), 0.0, 15.0))].rgb;
    alpha = 1.0;
#endif
    float t_mean = t_sum / weight;
    rgb += globals.flash.rgb;
    rgb = mix(rgb, haze_color(cos_t), haze_amount(cam, cam + rd * t_mean, t_mean));
    rgb = mix(rgb, globals.fog.rgb, globals.fog.a);
    // What lies nearer than the cloud seen hides it.
    o_distance = vec4(min(max(t_mean, 5.0) * max(dot(rd, u_forward[VIEW]), 1e-4), NO_CLOUD));
    o_colour = vec4(rgb * alpha, alpha);
}
#endif
#endif
